# Learning: things to go back and read

Code that works and is tested, but that I haven't fully absorbed yet. Come back to these before
building on top of them.

## Level generation (`crates/soulband-core/src/levelgen/`) - read much more carefully

This was built quickly to move on. Read it slowly, in this order, until I could rewrite it from
memory and explain every rule.

1. `mod.rs` - the module docs list every rule the generator promises, each with the test that
   checks it. Then `generate`: the whole pipeline in one function (walls -> first room ->
   attach rooms -> add loops -> doors), and the size constants (`ROOM_WIDTH`,
   `LARGE_HALL_WIDTH`, `LOOP_MIN_DISTANCE`, ...).
2. `rooms.rs` - designing a candidate room on a scratch grid (Brogue's "hyperspace") before it
   touches the level: `design_candidate`, `attach_hallway`, `choose_door_sites`. What exactly is
   a door site, and why must the cells in front of it be closed?
3. `accretion.rs` - placing candidates on the real level: `carve_first_room`, `attach_rooms`,
   `fits_at`. How does a candidate get lined up with a door site, and why does the fit check
   look at the 8 cells around every open cell?
4. `loops.rs` - `add_loops` and `walking_distance`. Why open a wall only when its sides are far
   apart by walking? Why recheck a wall's neighbours after it opens (something Brogue doesn't
   do)? Why a breadth-first search capped at `LOOP_MIN_DISTANCE` instead of A*?
5. `tests.rs` - the property tests (random seeds) and the statistical ones (over seeds
   `0..100`). How do they show each rule from `mod.rs` holds?

Read alongside Brogue's version, `coderef/BrogueCE/src/brogue/Architect.c`:

| Soulband | Brogue |
|---|---|
| `generate` | `digDungeon`, `carveDungeon` |
| `design_candidate` | `designRandomRoom` |
| `attach_hallway` | `attachHallwayTo` |
| `fits_at` | `roomFitsAt` |
| `attach_rooms` | `attachRooms`, `insertRoomAt` |
| `add_loops` | `addLoops` |
| `finish_doorways` | `finishDoors` |

Done when I can:

- explain each rule in the `mod.rs` docs and point to the code that makes it true
- say what each phase hands to the next one
- explain where and why Soulband differs from Brogue
- generate a level with `cargo run -- --wizard --seed N` and say why it looks the way it does

See also `docs/levelgen.md` for the plan and the phases still to come.
