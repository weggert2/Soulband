//! Balance: a reference player for each depth, and how each species measures up against it
//!
//! The reference player is a placeholder until the combat spec decides how damage and armour
//! really work; the point is to see the shape of the roster now (Angband-style trash, uniques
//! that die in one hit) rather than after hundreds of monsters exist. Armour is ignored and
//! every attack is assumed to hit.
//!
//! For each species the report takes the middle of its depth range and asks two questions:
//! how many turns the reference player needs to kill it (its listed HP divided by the player's
//! damage per turn) and how many turns it needs to kill the reference player (the player's HP
//! divided by its expected damage per turn). Rows outside the bands are flagged. The bands are
//! starting points, to be tuned with the combat spec:
//!
//! - regulars: 1 to 6 turns to kill, at least 4 turns to die (fights mean something but don't
//!   drag, and no single regular is a death sentence)
//! - uniques: 4 to 15 turns to kill, at least 3 turns to die (a real fight, still winnable)
//!
//! # Rules
//!
//! - `reference_curve_increases_with_depth`  The reference player's HP and damage per turn both
//!                                           grow with depth.
//! - `expected_damage_weighs_gear_chances`   Expected damage per turn counts every natural attack
//!                                           on a part that never holds anything, counts a hand's
//!                                           own attack only for the share of monsters whose hand
//!                                           is empty (a two-handed weapon fills both hands), and
//!                                           adds wielded weapons weighted by their gear chance.
//! - `roster_fits_reference_curve`           Every shipped species is inside its band.
//! - `every_depth_has_a_unique`              Every depth from 1 to `MAX_DEPTH` has at least one
//!                                           unique whose range covers it, so placement can put a
//!                                           unique on every level.
//! - `every_depth_has_regulars`              Every depth from 1 to `MAX_DEPTH` has at least
//!                                           `MIN_REGULAR_SPECIES` regular species, so no level is
//!                                           short of ordinary monsters and an out-of-depth pick
//!                                           always finds one.

use crate::body::{GearSlot, PartRef, Slot};
use crate::data::{Bestiary, ItemCatalogue, ItemKind, Species, SpeciesId};
use crate::depth::MAX_DEPTH;
use crate::populate::regulars_at;

/// The placeholder player the roster is measured against
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ReferencePlayer {
    /// Hit points
    pub hp: f64,
    /// Damage dealt per turn
    pub damage_per_turn: f64,
}

/// HP of the reference player on depth 1 (about an Angband level 1 warrior)
const BASE_HP: f64 = 15.0;
/// HP gained per level of depth
const HP_PER_DEPTH: f64 = 8.0;
/// Damage per turn on depth 1 (a dagger)
const BASE_DAMAGE: f64 = 4.0;
/// Damage per turn gained per level of depth
const DAMAGE_PER_DEPTH: f64 = 1.0;

/// Returns the reference player for `depth` (provisional: a straight line until combat exists)
///
/// * `depth` (`i32`) - Dungeon depth, 1 to `MAX_DEPTH`
pub fn reference_player(depth: i32) -> ReferencePlayer {
    let levels = (depth - 1) as f64;
    ReferencePlayer {
        hp: BASE_HP + HP_PER_DEPTH * levels,
        damage_per_turn: BASE_DAMAGE + DAMAGE_PER_DEPTH * levels,
    }
}

/// The acceptable range for one kind of monster
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Band {
    /// Fewest turns the reference player should need to kill it
    pub min_turns_to_kill: f64,
    /// Most turns the reference player should need to kill it
    pub max_turns_to_kill: f64,
    /// Fewest turns it should need to kill the reference player
    pub min_turns_to_die: f64,
}

/// Band for regular monsters
pub const REGULAR_BAND: Band = Band {
    min_turns_to_kill: 1.0,
    max_turns_to_kill: 6.0,
    min_turns_to_die: 4.0,
};

/// Band for uniques
pub const UNIQUE_BAND: Band = Band {
    min_turns_to_kill: 4.0,
    max_turns_to_kill: 15.0,
    min_turns_to_die: 3.0,
};

/// Fewest regular species every depth must have. Variety is the point: with fewer, a level is
/// the same few monsters over and over. It also guarantees an out-of-depth pick (up to
/// `MAX_OUT_OF_DEPTH` levels down, never past the last level) always finds something.
pub const MIN_REGULAR_SPECIES: usize = 4;

/// One species measured against the reference player
#[derive(Clone, PartialEq, Debug)]
pub struct BalanceRow {
    /// The species
    pub species: SpeciesId,
    /// The depth it was measured at (the middle of its range)
    pub depth: i32,
    /// Its expected damage per turn
    pub damage_per_turn: f64,
    /// Turns the reference player needs to kill it
    pub turns_to_kill: f64,
    /// Turns it needs to kill the reference player (infinite if it does no damage)
    pub turns_to_die: f64,
    /// Why it is outside its band; empty if it fits
    pub flags: Vec<String>,
}

/// Returns the average damage of the weapons in `one_of` (shields count as 0)
///
/// * `one_of` (`&[crate::data::ItemId]`) - The gear entry's choices
/// * `items` (`&ItemCatalogue`) - Item data
fn average_weapon_damage(one_of: &[crate::data::ItemId], items: &ItemCatalogue) -> f64 {
    let total: f64 = one_of
        .iter()
        .map(|&id| match items.get(id).kind {
            ItemKind::Weapon { damage, .. } => damage.average(),
            _ => 0.0,
        })
        .sum();
    total / one_of.len() as f64
}

/// Returns a species' expected damage per turn, averaged over its gear rolls
///
/// * `species` (`&Species`) - The species
/// * `items` (`&ItemCatalogue`) - Item data
pub fn expected_damage_per_turn(species: &Species, items: &ItemCatalogue) -> f64 {
    // Chance that each hand's gear entry is filled, and what it adds when it is.
    let slot_chance = |slot: GearSlot| -> f64 {
        species
            .gear
            .iter()
            .find(|g| g.slot == slot)
            .map_or(0.0, |g| g.chance as f64 / 100.0)
    };
    let mut total = 0.0;
    for gear in &species.gear {
        if matches!(gear.slot, GearSlot::Weapon | GearSlot::Offhand) {
            total += gear.chance as f64 / 100.0 * average_weapon_damage(&gear.one_of, items);
        }
    }
    // Share of monsters holding a weapon that needs both hands, which fills the offhand too.
    // Validation rules out such a weapon together with an offhand entry, so the shares just
    // add. With Titan's Grip no weapon needs two hands.
    let two_handed: f64 = species
        .gear
        .iter()
        .filter(|g| g.slot == GearSlot::Weapon)
        .map(|g| {
            let count = g
                .one_of
                .iter()
                .filter(|&&id| {
                    matches!(
                        items.get(id).kind,
                        ItemKind::Weapon { two_handed, .. } if species.hands_for(two_handed) == 2
                    )
                })
                .count();
            g.chance as f64 / 100.0 * count as f64 / g.one_of.len() as f64
        })
        .sum();
    let weapon_part = species.body.slot_part(Slot::WEAPON).map(PartRef::One);
    let offhand_part = species.body.slot_part(Slot::OFFHAND).map(PartRef::One);
    for attack in &species.attacks {
        // A hand's own attack is only used while it holds nothing; other hands (a marilith's
        // extra arms) never get gear, so their attacks always count.
        let busy = if Some(attack.part) == weapon_part {
            slot_chance(GearSlot::Weapon)
        } else if Some(attack.part) == offhand_part {
            slot_chance(GearSlot::Offhand) + two_handed
        } else {
            0.0
        };
        total += (1.0 - busy) * attack.damage.average();
    }
    total
}

/// Measures every species at the middle of its depth range and flags the ones outside their band
///
/// * `bestiary` (`&Bestiary`) - Species and item data
pub fn report(bestiary: &Bestiary) -> Vec<BalanceRow> {
    bestiary
        .iter()
        .map(|(id, s)| {
            let depth = s.depth.middle();
            let player = reference_player(depth);
            let damage_per_turn = expected_damage_per_turn(s, &bestiary.items);
            let turns_to_kill = s.hp as f64 / player.damage_per_turn;
            let turns_to_die = if damage_per_turn > 0.0 {
                player.hp / damage_per_turn
            } else {
                f64::INFINITY
            };
            let band = if s.unique { UNIQUE_BAND } else { REGULAR_BAND };
            let mut flags = Vec::new();
            if turns_to_kill < band.min_turns_to_kill {
                flags.push(format!("dies too fast (< {})", band.min_turns_to_kill));
            }
            if turns_to_kill > band.max_turns_to_kill {
                flags.push(format!("too tough (> {})", band.max_turns_to_kill));
            }
            if turns_to_die < band.min_turns_to_die {
                flags.push(format!("kills too fast (< {})", band.min_turns_to_die));
            }
            BalanceRow {
                species: id,
                depth,
                damage_per_turn,
                turns_to_kill,
                turns_to_die,
                flags,
            }
        })
        .collect()
}

/// Returns the depths (1 to `MAX_DEPTH`) that no unique's range covers
///
/// * `bestiary` (`&Bestiary`) - Species data
pub fn depths_without_unique(bestiary: &Bestiary) -> Vec<i32> {
    (1..=MAX_DEPTH)
        .filter(|&depth| {
            !bestiary
                .iter()
                .any(|(_, s)| s.unique && s.depth.contains(depth))
        })
        .collect()
}

/// Returns (depth, count) for each depth (1 to `MAX_DEPTH`) with fewer than `min` regular
/// species that can be picked there
///
/// * `bestiary` (`&Bestiary`) - Species data
/// * `min` (`usize`) - The fewest regular species a depth should have
pub fn depths_short_of_regulars(bestiary: &Bestiary, min: usize) -> Vec<(i32, usize)> {
    (1..=MAX_DEPTH)
        .map(|depth| (depth, regulars_at(bestiary, depth).len()))
        .filter(|&(_, count)| count < min)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_curve_increases_with_depth() {
        for depth in 1..MAX_DEPTH {
            let here = reference_player(depth);
            let below = reference_player(depth + 1);
            assert!(below.hp > here.hp, "hp at {depth}");
            assert!(
                below.damage_per_turn > here.damage_per_turn,
                "damage at {depth}"
            );
        }
        assert!(reference_player(1).hp > 0.0 && reference_player(1).damage_per_turn > 0.0);
    }

    #[test]
    fn expected_damage_weighs_gear_chances() {
        let items = r##"
[[weapon]]
id = "two"
name = "two"
glyph = "|"
color = "#ffffff"
tile = 0
damage = "1d3"

[[weapon]]
id = "four"
name = "four"
glyph = "|"
color = "#ffffff"
tile = 0
damage = "1d7"

[[weapon]]
id = "big_four"
name = "big four"
glyph = "|"
color = "#ffffff"
tile = 0
damage = "1d7"
two_handed = true

[[armour]]
id = "shield"
name = "shield"
glyph = ")"
color = "#ffffff"
tile = 0
slot = "offhand"
armour = 1
size = "medium"
"##;
        let folk = r##"
[family]
id = "folk"
name = "Folk"
mythology = "common"
glyph = "p"
color = "#ffffff"
tile = 0
body = "humanoid"
size = "medium"
uses_items = true
intelligence = "human"
alignment = 0

[[tier]]
id = "fighter"
name = "fighter"
depth = [1, 5]
frequency = 1
hp = 10
attacks = [
    { part = "right_arm", verb = "punches", damage = "1d3" },
    { part = "left_arm", verb = "punches", damage = "1d3" },
    { part = "head", verb = "bites", damage = "1d5" },
]
gear = [
    { slot = "weapon", one_of = ["two", "four"], chance = 50 },
    { slot = "offhand", one_of = ["shield"], chance = 100 },
]
description = "test"

[[tier]]
id = "brute"
name = "brute"
depth = [1, 5]
frequency = 1
hp = 10
attacks = [
    { part = "right_arm", verb = "punches", damage = "1d3" },
    { part = "left_arm", verb = "punches", damage = "1d3" },
]
gear = [{ slot = "weapon", one_of = ["two", "big_four"], chance = 80 }]
description = "test"
"##;
        let bestiary =
            Bestiary::from_sources(&[("folk.toml", folk)], &[("items.toml", items)]).unwrap();
        let fighter = bestiary.get(bestiary.id("fighter").unwrap());
        // Weapon: 50% x average(2, 4) = 1.5. Right punch: 50% x 2 = 1. Left punch: the shield
        // is always there, so 0. Bite: always 3. Shield: no damage.
        let expected = 1.5 + 1.0 + 0.0 + 3.0;
        let got = expected_damage_per_turn(fighter, &bestiary.items);
        assert!((got - expected).abs() < 1e-9, "{got} != {expected}");

        // 80% carry a weapon, half of those (40%) two-handed: average weapon damage 0.8 x
        // average(2, 4) = 2.4; right punch 20% x 2 = 0.4; left punch (1 - 0.4) x 2 = 1.2.
        let brute = bestiary.get(bestiary.id("brute").unwrap());
        let expected = 2.4 + 0.4 + 1.2;
        let got = expected_damage_per_turn(brute, &bestiary.items);
        assert!((got - expected).abs() < 1e-9, "{got} != {expected}");
    }

    #[test]
    fn every_depth_has_a_unique() {
        let missing = depths_without_unique(Bestiary::builtin());
        assert!(missing.is_empty(), "depths with no unique: {missing:?}");
    }

    #[test]
    fn every_depth_has_regulars() {
        let short = depths_short_of_regulars(Bestiary::builtin(), MIN_REGULAR_SPECIES);
        assert!(
            short.is_empty(),
            "depths with fewer than {MIN_REGULAR_SPECIES} regular species (depth, count): {short:?}"
        );
    }

    #[test]
    fn roster_fits_reference_curve() {
        let bestiary = Bestiary::builtin();
        let flagged: Vec<String> = report(bestiary)
            .into_iter()
            .filter(|row| !row.flags.is_empty())
            .map(|row| format!("{}: {}", bestiary.get(row.species).id, row.flags.join(", ")))
            .collect();
        assert!(
            flagged.is_empty(),
            "outside their bands:\n{}",
            flagged.join("\n")
        );
    }
}
