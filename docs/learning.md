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

## ECS (hecs) - how entities work in Soulband

The player, monsters and items are entities in a `hecs::World` (`GameState::world`). Why an ECS
at all is in `docs/monsters.md`.

The three ideas:

- **Entity**: just an id (`hecs::Entity`). It has no fields and no type. `GameState::player` is
  the player's id.
- **Component**: any plain struct attached to an entity: `Position`, `Footprint`, `Sprite`,
  `Player` (an empty marker), and for monsters `Monster`, `Health`, `Body`, `Equipment`,
  `Inventory`, `Temperament`; items have `Item`. All in `crates/soulband-core/src/components.rs`
  (and `Sprite` in `sprite.rs`). An entity "is" whatever its components say.
- **Query**: "give me every entity that has these components". For example the renderer draws
  everything that is on the map:

  ```rust
  for (pos, footprint, sprite) in world.query::<(&Position, &Footprint, &Sprite)>().iter() {
      // draw it
  }
  ```

  Add `hecs::Entity` to the tuple to get the id too, `Option<&Player>` to check for a component
  without requiring it, and `&mut T` to change one (`query_mut` when you hold `&mut World`).

The everyday calls, all on `hecs::World`:

| Call | Does |
|---|---|
| `world.spawn((a, b, c))` | creates an entity with those components, returns its id |
| `world.get::<&T>(e)` / `get::<&mut T>(e)` | borrows one component of one entity |
| `world.insert_one(e, c)` / `remove_one::<T>(e)` | adds or removes a component |
| `world.despawn(e)` | deletes the entity and all its components |
| `world.query::<Q>().iter()` | loops over every entity matching `Q` |

How Soulband uses it, worth reading in this order:

1. `player.rs`: `spawn_player` is a single `world.spawn((Player, Position, Footprint, Sprite))`.
2. `game_state.rs`: `player_pos` / `set_player_pos` are `get::<&Position>` and
   `get::<&mut Position>` on the player's id.
3. `crates/soulband-gui/src/renderer.rs`, `draw_entities`: one query draws every entity; it sorts
   the results so the player is drawn last.
4. `spawn.rs`: a monster is one entity with many components, and its gear and carried items are
   *separate* item entities. The monster's `Equipment` and `Inventory` hold their ids. A carried
   item has no `Position`, which is exactly what keeps it off the map; dropping it later means
   adding a `Position`.
5. `game_state.rs`, `entity_at` and `kill_monster`: finding what covers a tile (a query over
   positions and footprints) and despawning a monster together with its items.

Things to watch for:

- A query borrows the world. You can't spawn or despawn while iterating; collect the ids into a
  `Vec` first, then change the world (`populate.rs` and `kill_monster` do this).
- hecs iterates in a fixed order for a fixed history of operations, but Soulband never relies on
  that for anything random: any loop that uses the RNG goes in an explicit order (sorted by
  position or entity id), so the same `--seed` always gives the same game.
- `get` returns a `Result`; a missing component is an error, not a panic.

What to read in the hecs docs (https://docs.rs/hecs/0.11.2/hecs/): the crate front page, then
`World` (`spawn`, `get`, `query`, `despawn`), `Query` (what can go in the tuple), and
`EntityBuilder` (building an entity from parts, handy when components depend on data). The hecs
README explains the design: archetypes, meaning entities with the same set of components are
stored together, which is why queries are fast.

Done when I can:

- explain why a carried item has no `Position`, and what dropping it would take
- write a query that lists every monster's name and HP
- say why `populate` collects entities into a `Vec` before despawning them
