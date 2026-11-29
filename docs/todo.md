# Soulband development plan

This file is the one place that says what to build and in what order. Designs live in the docs
listed below; each item here links to its doc instead of repeating it. When something is
finished, move it to "Done" and describe it in its doc.

## Where things are

- `docs/design.md`: the whole game: town and economy, bonfires, combat, character progression,
  death and the death tax, saving and loading, time magic, run statistics, shrines, wizard mode,
  lighting, stretch goals, and the open questions.
- `docs/levelgen.md`: the level generator (phases 1 to 6), level types, secret doors and traps.
- `docs/biomes.md`: level themes, themed areas (orc pits, graveyards) and the reference games.
- `docs/monsters.md`: how monsters work now, and the plans for summoning, escorts, speech and
  the monster browser.
- `docs/roster.md`: every candidate monster, unique and hero, with the hero and villain pairings
  and unique coverage by depth.
- `docs/interactions.md`: combat feel, stealth, disarming, stealing, gear damage, item
  interactions.
- `docs/quests.md`: quests, alignment, gods, heroes and quest givers, the final boss.
- `docs/learning.md`: reading guides for the code (the level generator, the ECS).
- `docs/ideas/`: ideas that were considered and set aside, with why, in case they come back
  (refitting armour).
- `docs/devlog/devlog.md`: the development log.

## Done

- Two crates: `soulband-core` (game logic, no windowing) and `soulband-gui` (macroquad and
  egui). Command line options `--seed` and `--wizard`; `cargo debug` runs under rust-gdb.
- Level generation phase 1: Brogue-style accretion with rectangle rooms, halls, loops and doors
  (`docs/levelgen.md`).
- The map drawn in ASCII or tiles and fitted to the window, a menu bar, and numpad and arrow
  movement blocked by walls and monsters.
- A pinned random number generator: a seed gives the same game on every machine
  (`crates/soulband-core/src/rng.rs`).
- Wizard mode: F5 regenerates the level, and the wizard window places, smites and repopulates
  monsters and shows the kill log.
- Spec 1, monster foundations (below).

## Spec roadmap

Big features are built one spec at a time, in this order. Each spec also adds its own wizard
commands (the wish list is under "Debug/Wizard Mode" in `docs/design.md`) and its own run
statistics counters.

1. **Monster foundations** (done): ECS, monster and item data, bodies built from parts, gear and
   slots from body parts, feats (Titan's Grip), footprints,
   placement, kill log, wizard tools, bestiary report. See `docs/monsters.md`.
2. **Turns and energy**: Angband-style speed and energy with an explicit turn queue, so the same
   seed always gives the same game. A wait/rest key (numpad 5 does nothing yet). Record every
   player action in an action log (seed plus actions), which saves, replays and rewinding time
   will all build on.
3. **Stairs and persistent levels**: up and down stairs that line up between levels, one seed per
   depth, every visited level kept (each with its own monsters), cheap catch-up for the time you
   were away, and monsters next to you following you down. See "Dungeon Persistence & Corpse
   Runs" in `docs/design.md` for the decision and what the five reference games do.
4. **Combat core**: to-hit, damage, armour, poise and stagger, telegraphed heavy attacks,
   knockback (`docs/interactions.md`, "Combat feel"; `docs/design.md`, "Combat & Resources").
   The player gets HP and a status line, and dying ends the game until spec 8 adds the death
   tax. The message log arrives here: a scrollable history of combat and other events, colour
   by kind, and unhandled keys and wizard messages shown there instead of on stdout. Replaces
   the placeholder reference curve in `balance.rs`, and settles how long fights last and how
   much each monster turn hurts (`docs/design.md`, "Few, hard, varied monsters").
5. **Items and inventory**: items on the floor; monsters drop what they carry when they die
   (today it vanishes with them); picking up and dropping; an inventory screen; wielding and
   wearing in the slots each body has, with the item kinds the empty slots still need (launchers and
   ammo, rings, amulets, lights); drinking potions; a carrying limit. See "Loot & Equipment" in
   `docs/design.md`.
6. **Sight and stealth**: the player's field of view and remembered map (today the whole map is
   visible), then sleep, noticing, backstabs and advantage, vanishing and hide-in-plain-sight
   (`docs/interactions.md`, "Stealth as a real mechanic"). Placement switches from "8 tiles from
   the player" to "out of view".
7. **Character and bonfires**: character creation; stats (the list is still open), weapon
   requirements and scaling; gold drops; levelling up with gold at bonfires, with exponential
   costs; resting at a bonfire (heal, respawn the regulars); lighting bonfires and travelling
   between them. See "Character Progression" and "Combat & Resources" in `docs/design.md`.
8. **Death and corpse runs**: the death tax, paying with stats when gold runs short, your gold
   and gems left at your corpse, permadeath when the stats run out. See "Death & the Death Tax"
   in `docs/design.md`.
9. **Town and economy**: the town level with Angband's shops, selling, gems and home storage,
   return-to-town items and the late-game gold sinks. See "Town & Economy" in `docs/design.md`.
10. **Loot and artifacts**: random weapons and armour, artifacts, enchanting, vault keys, and
    the planned weapon kinds: versatile, thrown and bound (returning) weapons. See "Loot &
    Equipment" in `docs/design.md`.
11. **Saving and loading**: the seed plus the action log, with checkpoints, the File menu's Save
    and Load, and a title screen with New and Load. See "Saving and Loading" in
    `docs/design.md`.
12. **Monster speech**: uniques say lines at triggers: when you first meet them, when they die,
    when they kill you, when hurt, when fleeing, when one of their escort dies, and taunts during
    a fight. Needs the message log (spec 4) and sight (spec 6). See "Later: speech" in
    `docs/monsters.md`.
13. **Disarm, steal, sever and gear damage**: see `docs/interactions.md`. Severing includes
    regrowing parts (hydra heads that come back two for one unless burned, trolls' limbs) and
    severed parts as items; bodies are counts of parts, so both are a count changing.
14. **Status buildup**: bleed, poison, frost, wet, ... (`docs/design.md`, "Status Effects &
    Buildup System").
15. **Monster spells and visible consumable use** (monsters drinking that healing potion), and
    summoning, including summoners calling shallower uniques (`docs/monsters.md`, "Later:
    summoning"). Also stationary monsters (molds, quylthulgs, biter nests and egg rafts: a
    "never moves" flag, summoning and spawning; see "Stationary monsters" in `docs/roster.md`)
    and ranged attacks (spitters, the Engineer's guns).
16. **Player magic**: spells and prayers, catalysts (staves and talismans), attunement slots,
    summoned weapons, learning from scrolls and books. See "Magic System" and "Loot &
    Equipment" in `docs/design.md`.
17. **Signature tricks**: one per monster (hydra heads, acid, thieves, eels, bats).
18. **Placement and hordes**: groups and leaders, unique escorts (a unique's crew placed next to
    it: Herne the Hunter's hounds, Ulfang's sons; see "Later: escorts" in `docs/monsters.md`),
    captives, sleeping monsters, large monsters moving through corridors and frenzying, flow
    (Dijkstra) maps for pathing, habitats (some monsters spawn only in deep water, darkness or
    lava; see "Habitats" in `docs/roster.md`), and themed areas as data (orc pits, jelly pits,
    graveyards, goblin warrens, bandit camps, lich lairs) using the families' preferred biomes
    (`docs/biomes.md`).
19. **Alignment and gods**: `docs/quests.md`. Includes choosing the final boss from the player's
    alignment and quests (`docs/quests.md`, "The final boss"), monster attitude by alignment
    (heroes are friends to good characters and prey for evil ones; `docs/quests.md`, "Heroes,
    villains and quest givers"), and god altars and shrines (`docs/design.md`, "Interactive
    World Objects & Shrines").
20. **NPCs and quests**: the Cat King and friends, and patrons (quest givers) chosen by
    alignment, with quests from both sides of each hero and villain pairing in
    `docs/roster.md`. See `docs/quests.md`.
21. **Curses, engravings and item interactions**: `docs/interactions.md`.
22. **Tutorial and hints.**
23. **Feats, fighting styles and unlocks**: perks earned by deeds, quests, items and bonfires;
    fighting style trees; Pathfinder-style combat maneuvers and degrees of success (see "Feats,
    fighting styles and unlocks" in `docs/design.md`). Monsters already have feats from the same
    list (Titan's Grip); this spec gives them to the player. Combat maneuvers may move earlier,
    into the disarm and steal spec.
24. **Time magic**: stop time, and rewind time with an undo/redo stack built on the action log
    and checkpoints (see "Time Magic: Stop and Rewind" in `docs/design.md`). Wizard mode gets
    unlimited undo and redo.
25. **Run statistics**: the stats screen, the death and win screens, a text dump like Crawl's
    morgue file, and lifetime totals (see "Run Statistics" in `docs/design.md`). The counters
    themselves arrive with each spec (kills now, damage with combat, gold with the economy).

## Side tracks (any time)

Level generation (`docs/levelgen.md`):

- Phase 2: room shape variety (circles, crosses, caves, Angband shapes, depth-weighted).
- Phases 3 and 4: organic features (lakes, chasms, bridges, caverns), with water and chasm
  tiles, blended with built rooms.
- Phase 5: corridor flavour (wobble, width), if still wanted after accretion and loops.
- Phase 6: vaults, monster pits and set pieces. Decide secret doors and traps first ("Secret
  Doors and Traps" in `docs/levelgen.md` has the options and what the references do).
- Level themes: forest levels at the top of the dungeon, then caves, then built dungeon, with
  crypt and swamp patches (`docs/biomes.md`). Needs phases 3 and 4.
- Level types: many generators, not one: dungeon, cave, forest, town, graveyard, fortress, maze,
  swamp, lake, and hand-made levels; the final level is the final boss's citadel with a throne
  room. See "Level Types" in `docs/levelgen.md`.

Content:

- Grow `docs/roster.md` into real data, family by family, and rebalance with the bestiary report.
- Segmented monsters (worms, kraken arms, hydra necks) as chains of linked parts.
- Monster tiles: import Crawl's CC0 monster tiles (32x32, doubled to 64x64) into a monster sheet,
  and record the source and licence of `assets/tiles.png` (`docs/monsters.md`, "Art").

Graphics and interface:

- Cell backgrounds: each tile type gets a background colour, drawn before the glyphs (fixes the
  gaps between `#` walls). Then Brogue-style lighting, per-cell colour variation and shimmering
  water (`docs/design.md`, "Lighting & Living Colour").
- Camera and zoom, once levels are bigger than the window (80x30 fits today): edge scrolling
  (preferred) or centre lock, never showing past the map edge, a key to recentre on the player,
  zoom with +/- or the mouse wheel, and the interface scaling with it.
- A help menu listing the controls (numpad for 8 directions, arrows for 4, letters for
  commands), key rebinding saved to a config file, and Escape to close menus.
- An interface design doc: every screen and panel (HUD, inventory, character sheet, menus), the
  layout and visual style, and accessibility.
- An application icon for the window and taskbar.

Tools:

- Monster browser (GUI), with `cargo bestiary` alongside: see "Later: monster browser" in
  `docs/monsters.md`.
- Tile selector: mark tiles already used by the monster and item data (`assets/data/`), and show
  what uses the tile under the cursor, so a tile isn't assigned twice.

Learning:

- Read the level generator properly before building more on it (`docs/learning.md`).
- Threaded loading screen: decode the tileset on a background thread while the main thread
  animates "Loading...". The GPU upload has to stay on the main thread (OpenGL contexts are
  thread-local). Good practice for background saves later.

Much later: the stretch goals, themed adventures such as the Hells and the Abyss, invading the
Heavens, a wilderness journey, or conquering a world as an illithid (`docs/design.md`, "Stretch
Goals").

## Notes

- `cargo bestiary` prints the species list and balance report.
- Tileset: 8192x2048, 64x64 tiles, 128 tiles per row; `cargo run --bin tile_selector` browses it.
