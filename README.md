# Soulband

A roguelike combining the deep dungeon exploration of Angband with the risk/reward mechanics of Dark Souls.

## About

Soulband is a turn-based roguelike where every decision matters. Navigate procedurally generated dungeons filled with creatures from mixed mythologies (Tolkien, Greek myths, and more), manage scarce resources, and face the ultimate tension: spend your gold to get stronger, or hoard it to survive death.

### Key Features

- **Classless character system** - Build emerges from stat allocation and equipment found
- **Gold as dual currency** - Level up your stats *and* pay the death tax with the same resource
- **Death tax** - Every death costs gold. Can't pay? You pay with stats. Run out of stats and the character dies for good.
- **Corpse run mechanics** - Gold left over after the tax drops at your corpse; die again before retrieving it and it's gone.
- **Tactical turn-based combat** - Multi-tile entities, status effects, and deliberate positioning
- **Risk vs. reward** - Push deeper for better loot, or return to town and safety?

### Inspirations

- **Angband** - Dungeon structure, vaults, artifacts, town hub with traditional shops
- **Dark Souls** - Bonfire system, corpse runs, gold-based leveling with exponential costs
- **Traditional roguelikes** - Permadeath, procedural generation, turn-based combat

## Dependencies (Debian/Ubuntu)

### Install Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Install System Libraries
```bash
sudo apt-get update
sudo apt-get install libasound2-dev libx11-dev libxi-dev libgl1-mesa-dev pkg-config
```

## Building and Running

```bash
cargo run                # play the game
cargo run -- --seed 42   # play a specific seed; the seed is printed at startup
cargo run -- --wizard    # wizard mode
cargo debug              # debug build, started under rust-gdb
cargo bestiary           # monster species and the balance report
cargo bestiary --sample orc_grunt 10   # roll ten orc grunts and print what each got
```

### Monsters

Monster and item data lives in `assets/data/` as TOML (one file per monster family) and is
compiled into the game; `cargo test` rejects broken data. How it works: `docs/monsters.md`.
The big list of candidate monsters is `docs/roster.md`.

Hover the mouse over a monster to examine it. In wizard mode, the Wizard menu opens the wizard
window: pick a species and click the map to place it, repopulate the level for any depth from 1
to 50, clear all monsters, smite a monster by clicking it, and read the kill log. F5
regenerates the level.

## Project Layout

```
crates/
  soulband-core/   Game logic library: levels, entities, rules. No windowing, input, or rendering,
                   and macroquad is deliberately not a dependency, so the compiler keeps it that way.
                   Also builds the `bestiary` tool.
  soulband-gui/    macroquad frontend: window, input, rendering. Builds the `soulband` game binary
                   and the `tile_selector` tool.
assets/            Fonts, tileset, and monster and item data (assets/data/)
docs/              Design docs and the development plan (docs/todo.md), devlog
coderef/           Reference roguelikes (git submodules)
```

Run tests for every crate with `cargo test` from the root.

## Development

### VSCode Setup

If using VSCode with rust-analyzer and Claude Code, you may encounter crashes with rust-analyzer due to Claude's virtual filesystem. To prevent this, create `.vscode/settings.json` with:

```json
{
    "rust-analyzer.files.watcherExclude": [
        "**/_claude_fs_*/**"
    ],
    "files.watcherExclude": {
        "**/_claude_fs_*/**": true
    }
}
```

This excludes Claude Code's virtual files from file watching and prevents rust-analyzer crashes.

### Spritesheet navigation tool
```bash
cargo run --bin tile_selector
```
