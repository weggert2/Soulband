//! The wizard window (wizard mode only): place monsters, repopulate or clear the level, smite
//! monsters, and read the kill log
//!
//! The window only lays out controls and reports what was asked for (as `UiAction::Wizard`,
//! applied after the egui pass by `apply`); the game rules (where a monster may go, what a kill
//! records) live in `soulband-core`. Map clicks go to `click`, which does whatever the chosen
//! click mode says.
//!
//! # Rules
//!
//! - `clicks_follow_the_mode`          In place mode a click spawns the chosen species with its
//!                                     top-left tile on the clicked tile, if there is room; in
//!                                     smite mode a click on any tile of a monster kills it as a
//!                                     player kill; in look mode clicks do nothing.
//! - `unique_status_is_alive_or_dead`  The kill log lists counts for regular species; each unique
//!                                     reads "alive" or "dead" with who killed it and where, never
//!                                     a count.

use egui_macroquad::egui;
use soulband_core::data::SpeciesId;
use soulband_core::depth::MAX_DEPTH;
use soulband_core::game_state::GameState;
use soulband_core::kills::Killer;
use soulband_core::pos::Pos;

/// What a click on the map does
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClickMode {
    /// Nothing (hovering still examines)
    Look,
    /// Spawn the chosen species at the clicked tile
    Place,
    /// Kill the monster under the click
    Smite,
}

/// The wizard window's settings, kept between frames
///
/// Only exists in wizard mode: the App holds an `Option<WizardState>` that is `None` otherwise.
#[derive(Clone, Debug)]
pub struct WizardState {
    /// Whether the window is shown (toggled from the Wizard menu)
    pub open: bool,
    /// What map clicks do
    pub mode: ClickMode,
    /// Species to place in place mode
    pub species: Option<SpeciesId>,
    /// Depth used by "Populate level"
    pub depth: i32,
}

impl Default for WizardState {
    /// Closed, in look mode, nothing chosen, depth 1
    fn default() -> Self {
        WizardState {
            open: false,
            mode: ClickMode::Look,
            species: None,
            depth: 1,
        }
    }
}

/// Something the window asks the game to do, applied after the egui pass (inside
/// `UiAction::Wizard`)
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WizardAction {
    /// Refill the level for this depth (like a bonfire rest)
    Populate(i32),
    /// Remove every monster
    Clear,
}

/// Lays out the wizard window and returns the actions its buttons asked for this frame
///
/// * `egui_ctx` (`&egui::Context`) - The frame's egui context
/// * `state` (`&mut WizardState`) - The window's settings
/// * `game` (`&GameState`) - The game, for the species list and kill log
pub fn window(
    egui_ctx: &egui::Context,
    state: &mut WizardState,
    game: &GameState,
) -> Vec<WizardAction> {
    let mut actions = Vec::new();
    let mut open = state.open;
    egui::Window::new("Wizard")
        .open(&mut open)
        .default_pos([12.0, 48.0])
        .default_width(260.0)
        .show(egui_ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Click:");
                ui.radio_value(&mut state.mode, ClickMode::Look, "Look");
                ui.radio_value(&mut state.mode, ClickMode::Place, "Place");
                ui.radio_value(&mut state.mode, ClickMode::Smite, "Smite");
            });

            ui.separator();
            ui.label("Species to place:");
            egui::ScrollArea::vertical()
                .id_salt("species")
                .max_height(220.0)
                .show(ui, |ui| {
                    for family in game.bestiary.families() {
                        ui.label(egui::RichText::new(&family.name).strong());
                        for &id in &family.species {
                            let s = game.bestiary.get(id);
                            let label = format!(
                                "{}{} ({}-{})",
                                s.name,
                                if s.unique { " *" } else { "" },
                                s.depth.min,
                                s.depth.max
                            );
                            if ui
                                .selectable_value(&mut state.species, Some(id), label)
                                .clicked()
                            {
                                state.mode = ClickMode::Place;
                            }
                        }
                    }
                });

            ui.separator();
            ui.horizontal(|ui| {
                ui.label(format!("Depth (now {}):", game.depth));
                ui.add(egui::DragValue::new(&mut state.depth).range(1..=MAX_DEPTH));
            });
            ui.horizontal(|ui| {
                if ui.button("Populate level").clicked() {
                    actions.push(WizardAction::Populate(state.depth));
                }
                if ui.button("Clear monsters").clicked() {
                    actions.push(WizardAction::Clear);
                }
            });

            ui.separator();
            ui.label(egui::RichText::new("Kill log").strong());
            let mut any = false;
            for (species, counts) in game.kills.iter() {
                any = true;
                ui.label(format!(
                    "{}: {} (you {}, allies {}, other {})",
                    game.bestiary.get(species).name,
                    counts.total(),
                    counts.get(Killer::Player),
                    counts.get(Killer::Ally),
                    counts.get(Killer::Other)
                ));
            }
            if !any {
                ui.label("No regular monsters killed yet.");
            }
            // Uniques have no count: each is alive or dead.
            egui::CollapsingHeader::new("Uniques").show(ui, |ui| {
                for (id, s) in game.bestiary.iter().filter(|(_, s)| s.unique) {
                    ui.label(format!("{}: {}", s.name, unique_status(game, id)));
                }
            });
        });
    state.open = open;
    actions
}

/// Returns a unique's kill log status for the window: "alive", or how it died
///
/// * `game` (`&GameState`) - The game (for the kill log)
/// * `species` (`SpeciesId`) - A unique species
pub fn unique_status(game: &GameState, species: SpeciesId) -> String {
    match game.kills.death_of(species) {
        None => "alive".to_string(),
        Some(death) => {
            let by = match death.killer {
                Killer::Player => "you",
                Killer::Ally => "an ally",
                Killer::Other => "something else",
            };
            format!("dead (killed by {by} on depth {})", death.depth)
        }
    }
}

/// Applies an action from the window to the game
///
/// * `action` (`WizardAction`) - What to do
/// * `game` (`&mut GameState`) - The game
pub fn apply(action: WizardAction, game: &mut GameState) {
    match action {
        WizardAction::Populate(depth) => {
            game.repopulate(depth);
            println!(
                "Populated depth {} with {} monsters",
                game.depth,
                game.monsters().len()
            );
        }
        WizardAction::Clear => game.clear_monsters(),
    }
}

/// Handles a click on map tile `tile` according to the click mode
///
/// Messages go to stdout until there is a message log.
///
/// * `state` (`&WizardState`) - The window's settings
/// * `game` (`&mut GameState`) - The game
/// * `tile` (`Pos`) - The clicked tile
pub fn click(state: &WizardState, game: &mut GameState, tile: Pos) {
    match state.mode {
        ClickMode::Look => {}
        ClickMode::Place => {
            let Some(species) = state.species else {
                println!("Choose a species to place first");
                return;
            };
            let name = &game.bestiary.get(species).name;
            match game.wizard_place_monster(species, tile) {
                Ok(_) => println!("Placed {name} at ({}, {})", tile.x, tile.y),
                Err(e) => println!("Can't place {name} at ({}, {}): {e:?}", tile.x, tile.y),
            }
        }
        ClickMode::Smite => {
            if let Some(monster) = game.monster_at(tile) {
                game.kill_monster(monster, Killer::Player);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soulband_core::data::Bestiary;

    #[test]
    fn clicks_follow_the_mode() {
        let mut game = GameState::new_game(4);
        game.clear_monsters();
        let rat = Bestiary::builtin().id("giant_rat").unwrap();
        // A floor tile away from the player, found the same way every run.
        let player = game.player_pos();
        let tile = game
            .level
            .positions()
            .find(|&p| p != player && game.level.is_passable(p))
            .unwrap();

        let mut state = WizardState {
            species: Some(rat),
            ..WizardState::default()
        };
        click(&state, &mut game, tile);
        assert!(game.monsters().is_empty(), "look mode places nothing");

        state.mode = ClickMode::Place;
        click(&state, &mut game, tile);
        assert!(game.monster_at(tile).is_some());
        click(&state, &mut game, tile);
        assert_eq!(game.monsters().len(), 1, "the tile is taken now");

        state.mode = ClickMode::Smite;
        click(&state, &mut game, tile);
        assert!(game.monsters().is_empty());
        assert_eq!(game.kills.kills(rat, Killer::Player), 1);
    }

    /// A unique reads "alive" until it dies, then says who killed it and where
    #[test]
    fn unique_status_is_alive_or_dead() {
        let mut game = GameState::new_game(4);
        game.depth = 12;
        let azog = Bestiary::builtin().id("azog").unwrap();
        assert_eq!(unique_status(&game, azog), "alive");
        game.kills.record(azog, true, game.depth, Killer::Player);
        assert_eq!(
            unique_status(&game, azog),
            "dead (killed by you on depth 12)"
        );
    }
}
