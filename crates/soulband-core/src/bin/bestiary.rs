//! `bestiary`: prints the game's monster species
//!
//! Usage:
//!
//! - `cargo run -p soulband-core --bin bestiary` (or `cargo bestiary`) lists every species with
//!   its family, depth range, HP and footprint, and the balance report: how it measures up
//!   against the reference player, flagged when it is outside its band, how many regular species
//!   can appear on each depth, which depths have too few, and which depths have no unique
//!   (`soulband_core::balance`).
//! - `cargo run -p soulband-core --bin bestiary -- --sample <id> [n]` spawns `n` (default 10)
//!   individuals of one species and prints what each rolled: HP, temperament, gear and carried
//!   items. The rolls use a fixed seed, so the output is the same every run.
//! - `cargo run -p soulband-core --bin bestiary -- --check <file.toml>...` loads only the given
//!   files from disk, with the shipped item files, and prints the balance rows of their species.
//!   A file whose path contains `items/` is read as an item file, any other as a monster file.
//!   It fails if a file doesn't load or a species is outside its band. Use it to work on new or
//!   changed data files before they are added to the game's file lists; it doesn't check them
//!   against the other monster files (species ids from two files can still clash).
//!
//! Without `--check`, the data is the same compiled-in data the game uses
//! (`soulband_core::data`). The tool reads files only for `--check`; the library never does.

use std::process::ExitCode;

use rand::SeedableRng;
use soulband_core::balance;
use soulband_core::components::{Equipment, Health, Inventory, Item, Temperament};
use soulband_core::data::{Bestiary, SpeciesId, ITEM_FILES};
use soulband_core::depth::MAX_DEPTH;
use soulband_core::populate;
use soulband_core::pos::Pos;
use soulband_core::rng::GameRng;
use soulband_core::spawn;

/// Seed for `--sample`, fixed so the output can be compared between runs
const SAMPLE_SEED: u64 = 1;

/// How many individuals `--sample` rolls when no count is given
const DEFAULT_SAMPLE_COUNT: usize = 10;

/// Parses the command line and prints the requested table
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // `--check` must not touch the compiled-in data: another file may be mid-edit.
    if let [flag, files @ ..] = args.as_slice() {
        if flag == "--check" && !files.is_empty() {
            return check(files);
        }
    }
    let bestiary = Bestiary::builtin();
    match args.as_slice() {
        [] => {
            print_species(bestiary);
            ExitCode::SUCCESS
        }
        [flag, id, rest @ ..] if flag == "--sample" && rest.len() <= 1 => {
            let Some(species) = bestiary.id(id) else {
                eprintln!("unknown species \"{id}\"");
                return ExitCode::FAILURE;
            };
            let count = match rest.first().map(|n| n.parse::<usize>()) {
                None => DEFAULT_SAMPLE_COUNT,
                Some(Ok(n)) => n,
                Some(Err(_)) => {
                    eprintln!("the count must be a whole number");
                    return ExitCode::FAILURE;
                }
            };
            print_sample(bestiary, species, count);
            ExitCode::SUCCESS
        }
        _ => {
            eprintln!("usage: bestiary [--sample <species id> [count]] [--check <file.toml>...]");
            ExitCode::FAILURE
        }
    }
}

/// Loads the given data files from disk with the shipped item files, prints the balance rows of
/// their species, and fails if a file doesn't load or a species is outside its band
///
/// * `paths` (`&[String]`) - Data files; a path containing `items/` is an item file
fn check(paths: &[String]) -> ExitCode {
    let mut texts: Vec<(String, String)> = Vec::new();
    for path in paths {
        match std::fs::read_to_string(path) {
            Ok(text) => texts.push((path.clone(), text)),
            Err(e) => {
                eprintln!("can't read {path}: {e}");
                return ExitCode::FAILURE;
            }
        }
    }
    let is_items = |path: &str| path.contains("items/");
    let mut item_files: Vec<(&str, &str)> = ITEM_FILES.to_vec();
    item_files.extend(
        texts
            .iter()
            .filter(|(path, _)| is_items(path))
            .map(|(path, text)| (path.as_str(), text.as_str())),
    );
    let monster_files: Vec<(&str, &str)> = texts
        .iter()
        .filter(|(path, _)| !is_items(path))
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let bestiary = match Bestiary::from_sources(&monster_files, &item_files) {
        Ok(bestiary) => bestiary,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };
    print_rows(&bestiary);
    let flagged = balance::report(&bestiary)
        .iter()
        .filter(|row| !row.flags.is_empty())
        .count();
    if flagged > 0 {
        eprintln!("{flagged} species outside their band");
        return ExitCode::FAILURE;
    }
    println!(
        "All {} species load and are inside their bands.",
        bestiary.iter().count()
    );
    ExitCode::SUCCESS
}

/// Prints one line per species, grouped by family in file order, with how it measures up against
/// the reference player (`soulband_core::balance`), then the regular species per depth, the
/// depths short of regulars and the depths no unique covers
///
/// * `bestiary` (`&Bestiary`) - The data to list
fn print_species(bestiary: &Bestiary) {
    print_rows(bestiary);
    println!();
    println!("* = unique. dmg = expected damage per turn. kill = turns the reference player needs");
    println!(
        "to kill it, die = turns it needs to kill the reference player, both at the middle of"
    );
    println!("its depth range (soulband_core::balance; the reference player is a placeholder).");
    let counts: Vec<String> = (1..=MAX_DEPTH)
        .map(|depth| format!("{depth}:{}", populate::regulars_at(bestiary, depth).len()))
        .collect();
    println!("Regular species per depth (depth:count):");
    // Two rows of 25 so the line fits a terminal.
    for row in counts.chunks(25) {
        println!("  {}", row.join(" "));
    }
    let short = balance::depths_short_of_regulars(bestiary, balance::MIN_REGULAR_SPECIES);
    if short.is_empty() {
        println!(
            "Every depth has at least {} regular species.",
            balance::MIN_REGULAR_SPECIES
        );
    } else {
        let depths: Vec<i32> = short.iter().map(|&(depth, _)| depth).collect();
        println!(
            "Depths with fewer than {} regular species: {}",
            balance::MIN_REGULAR_SPECIES,
            ranges(&depths)
        );
    }
    let missing = balance::depths_without_unique(bestiary);
    if missing.is_empty() {
        println!("Every depth has a unique.");
    } else {
        println!(
            "Depths with no unique ({}): {}",
            missing.len(),
            ranges(&missing)
        );
    }
}

/// Writes sorted numbers as compact ranges, e.g. `1-4, 18-50`
///
/// * `numbers` (`&[i32]`) - Sorted, without duplicates
fn ranges(numbers: &[i32]) -> String {
    let mut parts: Vec<String> = Vec::new();
    let mut i = 0;
    while i < numbers.len() {
        let start = numbers[i];
        let mut end = start;
        while i + 1 < numbers.len() && numbers[i + 1] == end + 1 {
            i += 1;
            end = numbers[i];
        }
        parts.push(if start == end {
            start.to_string()
        } else {
            format!("{start}-{end}")
        });
        i += 1;
    }
    parts.join(", ")
}

/// Prints one line per species, grouped by family in file order: depth, HP, footprint and its
/// balance row (expected damage, turns to kill it, turns it needs to kill the reference player)
///
/// * `bestiary` (`&Bestiary`) - The data to list
fn print_rows(bestiary: &Bestiary) {
    let rows = balance::report(bestiary);
    println!(
        "{:<20} {:<28} {:<11} {:>6} {:>4} {:<5} {:>5} {:>6} {:>6}  flags",
        "id", "name", "family", "depth", "hp", "tiles", "dmg", "kill", "die"
    );
    for family in bestiary.families() {
        for &id in &family.species {
            let s = bestiary.get(id);
            let row = &rows[id.index()];
            let name = if s.unique {
                format!("{} *", s.name)
            } else {
                s.name.clone()
            };
            let flags = if row.flags.is_empty() {
                "ok".to_string()
            } else {
                row.flags.join(", ")
            };
            println!(
                "{:<20} {:<28} {:<11} {:>6} {:>4} {:<5} {:>5.1} {:>6.1} {:>6.1}  {}",
                s.id,
                name,
                s.family_id,
                format!("{}-{}", s.depth.min, s.depth.max),
                s.hp,
                format!("{}x{}", s.footprint.width, s.footprint.height),
                row.damage_per_turn,
                row.turns_to_kill,
                row.turns_to_die,
                flags
            );
        }
    }
}

/// Spawns `count` individuals of `species` and prints what each one rolled
///
/// * `bestiary` (`&Bestiary`) - Species and item data
/// * `species` (`SpeciesId`) - The species to sample
/// * `count` (`usize`) - How many to roll
fn print_sample(bestiary: &Bestiary, species: SpeciesId, count: usize) {
    let s = bestiary.get(species);
    println!("{} (listed HP {}), seed {SAMPLE_SEED}:", s.name, s.hp);
    let mut rng = GameRng::seed_from_u64(SAMPLE_SEED);
    let mut world = hecs::World::new();
    let item_name = |world: &hecs::World, item: hecs::Entity| -> String {
        let kind = world.get::<&Item>(item).expect("gear is an item").kind;
        bestiary.items.get(kind).name.clone()
    };
    for i in 1..=count {
        let e = spawn::spawn_monster(&mut world, bestiary, species, Pos::new(0, 0), &mut rng);
        let health = *world.get::<&Health>(e).expect("monsters have Health");
        let temperament = *world
            .get::<&Temperament>(e)
            .expect("monsters have a Temperament");
        let equipment = (*world.get::<&Equipment>(e).expect("monsters have Equipment")).clone();
        let inventory = (*world
            .get::<&Inventory>(e)
            .expect("monsters have an Inventory"))
        .clone();
        let gear: Vec<String> = equipment
            .slots
            .iter()
            .map(|(slot, &item)| format!("{}: {}", slot.name(), item_name(&world, item)))
            .collect();
        let carried: Vec<String> = inventory
            .items
            .iter()
            .map(|&item| item_name(&world, item))
            .collect();
        println!(
            "{i:>3}. hp {:>4}  {:<9} gear [{}]  carrying [{}]",
            health.max,
            format!("{temperament:?}").to_lowercase(),
            gear.join(", "),
            carried.join(", ")
        );
        spawn::despawn_with_items(&mut world, e);
    }
}
