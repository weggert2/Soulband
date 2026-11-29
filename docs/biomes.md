# Biomes, themed areas and habitats

Where monsters live, at three scales. Only the first piece exists in code: each monster family
lists the biomes it prefers (`biomes = ["forest"]` in `assets/data/monsters/*.toml`). Placement
doesn't use them yet; it still picks by depth alone (`docs/monsters.md`). The rest is the plan
for the level generation and the placement and hordes spec (`docs/todo.md`). Paths are relative
to `coderef/`.

## Three scales

- **Level theme (biome)**: what a whole level is. The first few levels are forest, RPG style:
  trees, clearings, roads, animals, bandits. Below that come caves, then built dungeon, with
  crypts, swamps and other themes mixed in. Decided per level from its depth.
- **Themed area**: a part of a level with its own population, like Angband's pits and nests: an
  orc pit, a jelly pit, a graveyard, a goblin warren, a bandit camp, a lich lair.
- **Habitat**: a hard terrain rule for one species. Eels only in deep water, Charybdis only in a
  lake, the grue only in darkness. Checked for every tile of the footprint. See "Habitats" in
  `docs/roster.md`.

A species' preferred biomes are soft: they raise its weight when the level or area has that
theme, they don't forbid it elsewhere. A habitat is hard. So a wolf prefers forest but can turn
up in a cave; an eel never leaves the water.

## What the reference games do

None of the five has forest levels inside the dungeon. Their outdoor flavour is the town
(Angband, Umoria) or a mid-depth animal branch (Crawl's Lair of Beasts). An early forest is new
to Soulband.

**How much variety on the first levels** (roughly the first 10% of each dungeon):

| Game | Cut-off | Species | Do shallow monsters stop appearing deeper? |
|---|---|---|---|
| Brogue | depths 1-3 of 26 | about 11 | yes, every horde has a max depth (`src/variants/GlobalsBrogue.c:744`) |
| Crawl | D:1-3 of 15 | 17 (12 on D:1) | yes, with a fading tail (`crawl-ref/source/mon-pick-data.h:62-91`) |
| NetHack | base level 0-2 | 47 | slowly; generation is by difficulty (`include/monst.h:273-274`) |
| Umoria | levels 1-5 of 50 | 65 | no (`src/monster_manager.cpp:129-155`) |
| Angband | depths 1-10 of 100 | 140, 10 of them uniques | no (`src/mon-make.c:239-246`) |

In all five, animals are 40-60% of the shallow monsters, humanoids 12-30%, and "other" (oozes,
fungi, vermin, eyes) the rest. Angband's shallow humans are a family of "persons" (cutpurse,
apprentice, soldier, scout, ruffian), the model for Soulband's bandits.

Soulband now has 7 regular species on depth 1 and about 20 on depths 3-6, plus 5 shallow
uniques (`cargo bestiary` prints the count per depth). That is between Crawl and Angband, and
keeps Brogue-style depth bands so shallow monsters retire.

**Themed areas**:

- Angband: pits and nests are data (`lib/gamedata/pit.txt`). Each entry has a rarity and the
  depth where it is most common, and picks members by monster base, flags or spells rather than
  by listing them: Orc (most common at 25), Jelly (icky things, jellies, molds and mushrooms,
  20), Animals (50), Undead (80), Ants (15), Kobolds (15), Creepy crawlies (20), Thieves (25),
  Lesser undead (40), Vampires (55). Pits are ordered rings of a few types; nests are mixed.
  They are allowed from level 5 (`lib/gamedata/dungeon_profile.txt:97-98`). Themed vaults add
  an orc hold (10-30, `vault.txt:2774`), orc town (10-40), zoo (15-40), spider nest (10-20),
  graveyard (20-60) and an ant nest from 3. Whole-level profiles include caverns from 15 and
  Moria-style levels full of orcs and trolls.
- Brogue: the goblin warren (depths 5-15, `GlobalsBrogue.c:264-273`): mud walls, hay and junk,
  5-8 goblins and a sleeping chieftain guarding the loot. Goblin war camps (5-13 and 10-17,
  lines 761 and 778), vampire lairs, kennels, flooded eel rooms.
- Crawl: the Lair of Beasts (an animal branch entered at D:8-11, `branch-data.h:66`), the Orcish
  Mines (D:9-12), and timed portal areas: Sewer (D:3-6), Ossuary, an early tomb (D:4-7), Bailey,
  a fort (D:7-10), Necropolis (D:5+).
- NetHack: special rooms gated by depth (`src/mklev.c:1352-1379`): throne room, leprechaun hall,
  zoo, temple, beehive, graveyard (from about DL 12), anthole, barracks, swamp, cockatrice nest.
  Its goblin town is Minetown in the Gnomish Mines.

## Plan

**Level themes**: the generator picks a theme per level from its depth, with some variety:

| Theme | Depths (first guess) | Look | Typical monsters |
|---|---|---|---|
| forest | 1-5 | trees, clearings, paths, streams | wolves, bears, boars, crows, snakes, spiders, bandits |
| cave | 4-20 | Brogue caverns, lakes, chasms | rats, bats, goblins, orcs, oozes, centipedes |
| dungeon | 8-50 | built rooms and corridors | orcs, trolls, humans, everything deeper |
| crypt | patches from 4 | barrows, tombs | skeletons, zombies, ghouls, wights |
| swamp | patches from 3 | bog, mud, shallow water | toads, snakes, Grendel, bog monsters |

**Themed areas** as data, like Angband's `pit.txt`: a file of area definitions, each with a
depth range, a rarity, a layout (pit: rings of a few kinds; nest: mixed; camp or town: a set
piece with huts and a leader) and a member filter by family, tag or biome instead of a fixed
list, so new monsters join automatically. First set, with starting depths taken from the
references:

| Area | Depths | Members | Reference |
|---|---|---|---|
| bandit camp | 2-8 | bandit family, a leader | Crawl Bailey (D:7-10), Angband thieves pit |
| wolf den | 2-7 | canines, a pack leader | |
| ant nest or kobold den | 3-14 | ants, kobolds | Angband (3 and 4-14) |
| goblin warren / goblin town | 5-15 | goblins, a sleeping chieftain | Brogue warren (5-15) |
| crypt or graveyard | 4-20 | `undead` tag | Crawl Ossuary (D:4-7), Angband graveyard (20-60) |
| jelly pit | 8-25 | `ooze` tag | Angband jelly nest (most common at 20) |
| orc pit / orc hold | 10-30 | orc family | Angband orc pit (25), orc hold (10-30), Crawl Mines (D:9-12) |
| spider nest | 10-20 | `spider` tag | Angband (10-20) |
| beast lair | 15-30 | `animal` tag, big ones | Crawl Lair (D:8-11), Angband animal nest (50) |
| lich lair | 30-50 | a lich, undead servants, a phylactery | Brogue phylactery |

Themed areas are also where monster groups come from: the hordes spec builds both.

**Preferred biomes** (in the data now): when placement picks a species for a level or area with
a theme, species that prefer it get extra weight. The numbers are for the placement spec to
decide.
