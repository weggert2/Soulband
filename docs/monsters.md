# Monsters

How monsters, their bodies and their gear work, and why. The code lives in
`crates/soulband-core/src/` (`components.rs`, `body.rs`, `data/`, `spawn.rs`, `describe.rs`,
`populate.rs`, `kills.rs`, `balance.rs`); each module's top doc lists its rules and the tests that
check them. This file is the "why" and the long-term plan.

Related docs: `docs/roster.md` (the big list of candidate monsters), `docs/interactions.md`
(combat, stealth and item ideas for later), `docs/quests.md` (quests, alignment, gods),
`docs/biomes.md` (level themes, themed areas such as orc pits and graveyards, habitats).

## What exists now

Monsters can be placed, drawn and examined, and each new level is filled with them. They stand
still: turns, combat and AI come in later specs (see the roadmap in `docs/todo.md`). Everything
listed here is built so those specs only add behaviour, not new data.

## Storage: an ECS (hecs)

The player, every monster and every item is an *entity* in a `hecs::World`. An entity is just an
id; what it *is* comes from the *components* attached to it (`Position`, `Sprite`, `Footprint`,
`Health`, `Body`, `Equipment`, `Inventory`, ...). Code asks the world for "every entity that has
these components" (a *query*).

Why an ECS when all five reference games use plain structs (Brogue `creature`, Angband
`struct monster`, Crawl `monster`, NetHack `struct monst`, Umoria `Monster_t`):

- Learning it is a goal in itself.
- It fits the design: items move between the floor, a monster's hand and the player's pack, and
  bodies gain and lose parts. With components, "an item on the floor" is an item entity with a
  `Position`; "an item in a pack" is the same entity without one.
- One query draws everything on the map and one query answers "what is on this tile".

Determinism rule: the same `--seed` must give the same game. hecs iterates in a fixed order for a
fixed history of operations, but anything that consumes the RNG while looping over entities must
loop in an explicit order (sorted by position or by entity id), never in query order. Turns will
need an explicit turn queue for the same reason.

Reading guide: "ECS (hecs)" in `docs/learning.md`.

## Data: TOML files compiled into the game

Monster and item definitions are TOML files under `assets/data/`:

- `assets/data/monsters/<family>.toml` - one file per family (orcs, rodents, ...).
- `assets/data/items/weapons.toml`, `armour.toml`, `potions.toml`.

They are compiled in with `include_str!` (the file list is in `crates/soulband-core/src/data/mod.rs`),
so the game never fails to find them at runtime. A test loads and validates every shipped file, so
broken data fails `cargo test` instead of the game. Every table rejects unknown fields, so a typo
like `hp_max` is an error, not a silently ignored line. Errors name the file and the entry id.

Why TOML: it is readable, comment-friendly and well supported (`toml` + `serde`). YAML was
rejected because `serde_yaml` is deprecated; RON was fine technically but less familiar to edit.
`docs/design.md` used to plan `monsters.yaml`; that is now TOML.

### Families, tiers and uniques

A *family* defines what its members share: glyph, colour, tile, body, size, whether they use
items, intelligence, alignment, tags, mythology, preferred biomes and footprint. Each *tier* is
one species in the family with its own name, depth range, frequency, stats, attacks, gear and
description, like dragon ages (orc grunt -> orc veteran -> orc warlord). A tier can also set its
own glyph, colour, size and footprint (a tiger is a large, orange cat; dragons grow with age).
Angband has too much near-identical trash; the aim is Brogue's feel, where every fight means
something, so tiers should differ in how they play, not just in numbers.

A *unique* is a named individual, written the same way as a tier: it starts from its family and
lists its own depth, HP, attacks, gear and description (speed defaults to normal, 10, and armour
to 0). It has no `frequency`, because each level picks among its eligible uniques separately.

A unique can name the tier it is a named one of, as a label: `tier = "orc_warlord"` makes Azog an
orc warlord, and examining him shows "Azog the Defiler (unique orc warlord)". Nothing is copied
from the tier, so every entry reads on its own. Uniques that aren't one of a tier (Grendel,
Shelob, Farmer Maggot's dogs) leave it out. A family file may hold only uniques.

Tiers and uniques can also override the family's glyph, colour, size, footprint, mythology and
other shared traits (Grip is Tolkien's, the dog family isn't).

### Shallow levels

The first levels need lots of small, ordinary threats, not just weak versions of big ones. The
top of the dungeon is meant to be forest (`docs/biomes.md`), so depths 1-8 have animals (jackals,
wolves, bears, boars, crows, hawks, adders, pythons, spiders, toads, a tiger), bandits, goblins,
vermin and the first undead, plus Tolkien and fairy-tale uniques (Farmer Maggot's dogs, Bill
Ferny, the Big Bad Wolf, Grishnakh). `cargo bestiary` prints how many regular species can appear
on each depth; `docs/biomes.md` compares that with the reference games.

Uniques get exactly their listed HP. Killed uniques never come back; regular monsters respawn when
a level is repopulated (a bonfire rest). This is Angband's `cur_num`/`max_num` model. Every depth
from 1 to 50 has at least one unique whose range covers it, and a test keeps it that way
(`every_depth_has_a_unique` in `balance.rs`). Deep uniques so far are a sampler from
`docs/roster.md`: Polyphemus, Durin's Bane, Shelob, Thrym, Tevildo, Uriel, Ungoliant, Azriel,
Gabriel, Beelzebub, Fenrir, Michael and Asmodeus.

Unique share in the references, for scale: Angband about 16% of species, Crawl about 14.5%, Brogue
none.

### Example

```toml
[family]
id = "orc"
name = "Orcs"
mythology = "tolkien"
glyph = "o"
color = "#8a9a5b"
tile = 0
body = "humanoid"
size = "medium"
uses_items = true
intelligence = "human"
alignment = -5
tags = ["orc", "humanoid"]
biomes = ["cave", "dungeon"]

[[tier]]
id = "orc_grunt"
name = "orc grunt"
depth = [2, 7]
frequency = 10
hp = 11
speed = 10
armour = 1
attacks = [{ part = "right_arm", verb = "punches", damage = "1d3" }]
gear = [
    { slot = "weapon", one_of = ["scimitar", "club"], chance = 90 },
    { slot = "body", one_of = ["leather_armour"], chance = 50 },
]
carry = [{ one_of = ["potion_of_healing"], chance = 10 }]
description = "..."
```

`speed` (10 is normal) and `armour` are stored now and used by the turns and combat specs.

## Variance: what is rolled and what is fixed

Rolled per individual, and all of it visible when you examine the monster (no hidden random
stats):

- HP, using Crawl's roll (`coderef/crawl/crawl-ref/source/mon-util.cc:2251`): with
  `v = 33% of the listed average`, `hp = avg - v + random2avg(2v, 8)`, at least 1. The result is
  never more than a third away from the average and within 10% of it about 87% of the time
  (Crawl's comment says 95%; the measured figure for the formula is lower).
  Examine says "sturdy" or "frail" when the roll is 10% or more above or below the average.
  Crawl rounds `v` randomly; Soulband rounds it to the nearest whole number.
- Gear and carried items (each entry has a chance and a list to pick from).
- Temperament: steady, brave, cowardly or cunning. Morale will use it (brave monsters fight on,
  cowardly ones flee early, cunning ones fake fleeing or go for your items). Brainless monsters are
  always steady.

Fixed per species: intelligence (brainless, animal, human, genius), stats, attacks, alignment,
tags. Monster spells come with the monster spells spec; Brogue-style mutations (a "juggernaut"
or "explosive" variant of any monster) are a later idea.

## Bodies

A body is a count of each kind of part (`body.rs`): heads, horns, eyes (eyes on their own, like a
beholder's stalks; heads have eyes already), torsos, arms, tentacles, wings, legs, forelegs, hind
legs, fins, tails, coils (a serpent's body) and mass (an ooze). A body has at most one coils or
mass, since either is the whole creature; any other kind can repeat. Data writes it three ways:

```toml
body = "humanoid"                                     # a template from assets/data/bodies.toml
body = { template = "humanoid", heads = 2 }           # a template with some counts changed
body = { wings = 0 }                                  # change the family's body
```

Templates live in `assets/data/bodies.toml` and can build on each other: `winged_humanoid` is
`humanoid` with `wings = 2`, `dragon` is `quadruped` with wings, `centaur` is `quadruped` with
arms, `naga` is a torso and arms on coils. Counts set a number of parts (0 removes a kind); they
don't add to it. A table without a template changes the family's body (the wingless hezrou is
`{ wings = 0 }` in the winged demon family); a family's table is the whole body. Part changes
(`parts.<name>.can_hold`) come after the counts, since part names depend on them. There are no
fixed body plans, because they don't scale: some demons have wings and some don't, the glabrezu
has four arms, the ettin two heads, and Greek Geryon (three men joined at the waist) three torsos.
Crawl's list of body shapes shows where fixed plans lead (`mon-enum.h`: `HUMANOID_WINGED_TAILED`,
`QUADRUPED_WINGED`, ...).

Parts have names that follow how many of their kind the body has, so they read naturally:

| count | names | for players |
|---|---|---|
| 1 | `head` | head |
| 2 | `right_head`, `left_head` | right head, left head |
| 3 | `right_head`, `left_head`, `middle_head` | middle head |
| 4 or more | `head_1`, `head_2`, ... | first head, second head, ... |

The parts are kept grouped by kind in a fixed order, right before left, so the first arm is always
the weapon hand. A part's kind decides what it does:

- arms hold items; nothing else does;
- a head or an eye lets it see ("It has no eyes." otherwise) and wings let it fly ("It flies.");
- every kind but the torso and hind legs can carry a natural attack (bite, gore, claw, punch,
  slash, gaze).

There is no per-part HP; severing (later) will work as a buildup, like the status effects.

Item use is a separate flag (`uses_items`), as in Crawl: a gorilla has hands but doesn't wield
swords. Armour fits by size class (tiny, small, medium, large, huge, giant).

### Natural attacks and held items

A natural attack belongs to a part. An attack on a part that is holding something isn't used: an
orc punches only when its hand is empty. So a disarmed monster falls back to its fists or claws
(Crawl's disarm does the same, `monster.cc:6464-6500`), and a monster that picks a weapon back up
stops punching.

An attack can also name a whole group with the plural: `{ part = "forelegs", verb = "claws" }` is
one attack made by both forelegs, not one per leg. Arms can't be a group, because each hand's
attack depends on what that hand holds; name each arm instead (the marilith lists all six, `arm_1`
to `arm_6`). Each head can have its own attack: the ettin's right head gores with its horns and
its left head bites.

### Parts that can't hold

Any species, regular or unique, can stop an arm from holding with a `parts` table in its own
`[[tier]]` or `[[unique]]` entry, written as a dotted key:

```toml
parts.right_arm.can_hold = false
```

Only `can_hold = false` is allowed, and loading rejects a part the body doesn't have and a
change that changes nothing (`parts.head.can_hold = false`: a head can't hold anyway). The
glabrezu, a regular demon, has crab pincers for its first two arms (`arm_1` and `arm_2`): they
can't hold and pinch as natural attacks, so its weapon goes in its third hand. Azog's right arm
ends in a blade. The arm can't hold, and the blade is a plain natural attack on it (`slashes`,
2d5, a long sword's damage in Angband), so his mace goes in his left hand. Because the arm can
never hold, the slash is always used, and nothing he picks up later can go in that hand. Disarm
(later) takes *held items*: it can knock the mace loose, but the blade is an attack, not an item,
so only severing the arm takes it away. The blade itself is told in his description, not by a
body note. A monster that just always carries a knife is different: that is gear
(`chance = 100`), held in a hand that can hold, and disarm can take it.

Families have no `parts` table. A tier that changes its family's counts gets its parts rebuilt
and renamed (`right_arm` with two arms, `arm_1` with four), so a family's part change would be
dropped or name a part the tier doesn't have. If a whole family ever needs one (every member with
a blade arm), the family's changes can be re-applied after each tier's counts, with an error when
the part is gone; until then each tier lists its own.

None of the five reference games has per-limb holding (NetHack's `M1_NOHANDS` and Crawl's
item-use level cover the whole species).

Miyamoto Musashi is the opposite case: a katana in his weapon slot and a wakizashi in his off
hand, both items, both disarmable.

## Feats

Monsters can have feats, the same list the player will earn from later
(`docs/design.md`, "Feats, fighting styles and unlocks"). A family, tier or unique lists them
(`feats = ["titans_grip"]`), and a species has every feat its entries list. The only one so far:

- **Titan's Grip**: wields two-handed weapons in one hand, so a two-handed weapon can share the
  hands with a shield or a second weapon, or go in the offhand itself. Creatures of size large and
  up have it without listing it: cave trolls, titans and the bigger demons are big enough.

## Equipment

A creature's slots come from its parts (`Body::slot_count`), so there is no fixed list:

- a weapon hand for the first part that can hold, and an offhand for each other one (a marilith's
  six arms give a weapon hand and five offhands);
- a ring for each arm that can hold, and a pair of gloves for every two of them;
- a helmet and an amulet for each head (an ettin wears two helmets);
- body armour, a cloak, a belt and a light for each torso, and one launcher with a torso and a
  hand, however many torsos (a creature shoots one bow at a time);
- a pair of boots for every two legs (not forelegs or hind legs).

Gear entries name a slot: `weapon`, `offhand`, `launcher`, `ring`, `amulet`, `light`, `body`,
`cloak`, `belt`, `head`, `hands`, `feet`. That is Angband's twelve (`lib/gamedata/body.txt`) with
a belt added, the two ring slots folded into `ring`, and the shield slot folded into the offhand.
An entry can name the part it goes on, so an ettin's two heads wear different things:

```toml
gear = [{ slot = "head", part = "left_head", one_of = ["giants_helm"], chance = 75 }]
```

Hand items, helmets, amulets and the torso's slots go on the parts behind their slots (heads for
helmets and amulets, torsos for body armour, cloaks, belts and lights), and rings on arms that
can hold. Gloves, boots and the launcher aren't on one part. Entries that name a part are placed
first; every other entry takes the first free slot of its kind. Examine says which part a worn
item is on when the body has more than one ("dented giant's helm (left head)", "plate armour
(left torso)"). The reasons for the list are in "Loot & Equipment" in `docs/design.md`.

- The weapon goes in the first hand (the right hand for humanoids; Azog's left hand, because his
  right arm can't hold), and offhand entries fill the other hands in order.
- Any hand takes a weapon or a shield: a shield in the weapon hand is for bashing (shields have
  no damage yet). The offhand trade-off in `docs/design.md` (shield for defence, second weapon for
  damage) applies to every offhand.
- A two-handed weapon fills the first offhand too, so nothing can go there, unless the monster has
  Titan's Grip. A many-armed monster can still fill its further hands, with entries that name
  their part (`part = "middle_arm"`).
- Weapons, `[[shield]]` items and `[[armour]]` items exist so far. Armour can be made for body,
  cloak, belt, head, hands and feet; shields are their own kind of item because they have no slot
  of their own. Launchers, rings, amulets and lights will be their own kinds of item too, so their
  slots stay empty until then.
- Slots are what the body could wear; whether it wears anything at all is `uses_items`.
- Equipped items are item entities referenced from the monster's `Equipment`; carried items are
  item entities listed in its `Inventory`. Neither has a `Position` until it is dropped.

Crawl works out the player's slots the same way, as a switch over species, mutations and forms
(`player-equip.cc`, `get_player_equip_slot_count`: an extra pair of hands gives a second pair of
gloves, big horns take the helmet away). Here it falls out of the parts, so growing or losing a
part (later) adds or removes its slots.

What monsters do with carried items (drinking that healing potion) comes later and must be visible
to the player. Crawl removed monster potions and scrolls because their use was opaque and burned
loot (`crawl-ref/docs/changelog.txt:1662`); Soulband keeps them but makes them readable, and lets
you steal the potion first (see `docs/interactions.md`).

## Footprints: large monsters

A monster covers a rectangle of tiles, anchored at its top-left tile: `footprint = [w, h]`,
default `[1, 1]`, up to 4 in each direction. Placement, collision, hover/examine and smite all
work on every covered tile. It is drawn as one glyph (or tile) scaled to the footprint's shorter
side and centred, so Grendel (2x2) is a big `P`.

None of the five references has rigid multi-tile bodies. Angband, Umoria and Brogue are one tile
per monster. Crawl has size classes, but they only affect armour, constriction and similar rules;
its krakens and tentacles are chains of linked segment monsters (`mon-tentacle.cc`), and NetHack's
long worms are segments too (`worm.c`). Segmented monsters (worms, kraken arms, hydra necks you
can cut) are a separate later idea.

Later, with turns and AI: large monsters can't squeeze through corridors narrower than their
footprint, and a large monster that can't reach you frenzies and breaks walls (`docs/design.md`).

## Placement

When a level is generated (and when the wizard repopulates it), it is filled like Brogue does
(`coderef/BrogueCE/src/brogue/Monsters.c:1076-1080`):

- 6 regular monsters, plus one more each time a 60% roll succeeds, capped at 20 (Brogue doesn't
  cap the extra ones; the cap keeps a freak roll from flooding a level).
- A species can appear only inside its depth range, so shallow trash stops appearing deeper down
  (Brogue's horde depth bands; Angband instead lets shallow monsters appear forever).
- Out of depth: below depth 1, 10% of picks come from 1 to min(5, depth/2) levels deeper, capped at
  the bottom (Brogue `Monsters.c:788-789`). Angband uses 1 in 25 with a much larger jump.
- Picks are weighted by each species' `frequency` (0 means "never placed at random").
- Then the uniques. A unique is eligible if its range covers the level and it is neither dead
  nor already alive. One is always placed when any is eligible. A second has a chance that grows
  with depth, from 25% on depth 1 to 75% on depth 49, and each one after that is half as likely
  as the one before, so deep levels are harder partly because they hold more uniques. If the
  chosen one doesn't fit anywhere (a 3x3 boss on a cramped level), another is tried.
- The last level (depth 50) holds the final boss and no other unique. The data enforces it: one
  unique is marked `final_boss = true` with depth `[50, 50]`, and no other unique's range may
  reach 50. The final boss is Morgoth for now, as a placeholder; later it will depend on the
  player's choices (`docs/quests.md`, "The final boss").
- Monsters go on floor tiles only (not doors), every covered tile open and empty, and at least 8
  tiles (Chebyshev distance) from the player. Brogue keeps monsters out of view of the arrival
  stairs instead; that check replaces the distance rule in the stealth spec, along with Brogue's
  "75% start asleep".
- Groups (hordes, leaders with followers, captives) come with the placement and hordes spec,
  along with unique escorts ("Later: escorts" below) and habitats: some monsters spawn only in
  deep water (Charybdis in a lake), darkness (the grue) or lava, checked for every tile of the
  footprint (`docs/roster.md`, "Habitats").
- Families list preferred biomes (forest, cave, dungeon, crypt, swamp). Placement ignores them
  until levels have themes; then they will weight the picks, and themed areas (orc pits,
  graveyards, goblin warrens) will draw from them (`docs/biomes.md`).

The dungeon is 50 levels deep to start.

## Kill log

Kept from day one so later systems can ask about the past:

- kills per species, split by who did it: the player, an ally, or something else (Crawl's
  `KC_YOU`/`KC_FRIENDLY`/`KC_OTHER`, `kills.cc:92-94`). NetHack's `mvitals[].died` counts every
  death no matter the cause (`src/mon.c:3146`), so it can't answer "did *you* kill a cat?";
  Soulband doesn't copy that.
- kills per tag (feline, orc, holy, ...), computed from species tags, for the Cat King and god
  conduct (`docs/quests.md`).
- for each unique, alive or dead: no count, just its status, and for a dead one the depth and
  killer of its death. Wizard mode can place extra copies of a unique; only the first death
  counts, and population never places a unique that is dead or alive somewhere.

Turn numbers will be added when turns exist. The kill log is the first piece of the run
statistics planned in `docs/design.md` ("Run Statistics").

## Tags, alignment and mythology

- `tags`: typed categories (feline, orc, undead, holy, demon, ...). Gods, quests and slaying
  weapons will key off these.
- `alignment`: a signed number, negative for chaotic, positive for lawful, size for how much it
  matters (NetHack's `maligntyp`). Killing an archangel will cost lawful standing and please
  chaotic gods; killing a demon lord the reverse.
- `mythology`: where the monster comes from (tolkien, norse, abrahamic, ...), for browsing and for
  the monster browser (see below).

## Balancing

`balance.rs` defines a *reference player* for each depth (HP and damage per turn). It is a
placeholder formula until the combat spec; the point is to see the shape of the roster now. The
bestiary report (`cargo bestiary`, or `cargo run -p soulband-core --bin bestiary`) shows, for
each species at the middle
of its depth range, how many turns the reference player needs to kill it and how many turns it
needs to kill the reference player, and flags rows outside the starting bands:

- regulars: 1 to 6 turns to kill, at least 4 turns to die,
- uniques: 4 to 15 turns to kill, at least 3 turns to die.

Armour is ignored until combat exists. A test fails if any shipped species is flagged.
`cargo bestiary --sample <id> [n]` prints rolled individuals.

Within the bands, the roster aims lower: regulars die in about 2 to 4 of the reference player's
turns (the shallow ones in 1 to 3, the big ones such as giants and ancient dragons in 4) and
need about 6 to 17 turns to kill it. Every depth must also have at least 4 regular species
(`MIN_REGULAR_SPECIES`, test `every_depth_has_regulars`), so no level runs short of ordinary
monsters; the report prints the count for every depth.

### Depth from challenge rating

New regulars take their depth from their D&D 5e challenge rating (CR), using the SRD list
(<https://5thsrd.org/gamemaster_rules/monster_indexes/monsters_by_cr/>): the middle of the range
is about 2 x CR, and the range is about 7 or 8 levels wide (a hill giant, CR 5, is 10-16; a
vampire, CR 13, is 24-31; a pit fiend, CR 20, is 39-50). Where Tolkien or Angband put a monster
much deeper than its CR suggests, the depth moves towards theirs (barrow-wights and wraiths are
deeper than D&D's wight and wraith). Creatures D&D doesn't have (eldraks, titans, the bronze
automaton) are placed by feel between their neighbours.

## Wizard tools

With `--wizard`, the Wizard menu opens a window to:

- pick a species (grouped by family) and click the map to place it; anything goes, including
  ten Azogs or a unique that already died,
- choose a depth (1 to 50) and repopulate the level, or clear all monsters,
- smite: click any tile of a monster to kill it (counts as a player kill),
- read the kill log: counts for regular monsters, and alive or dead for each unique.

Hovering over any tile of a monster shows its examine panel. Keyboard look comes later with the
message log and targeting.

## Art

ASCII glyphs for now; each species has a `tile` id that reuses placeholder tiles from
`assets/tiles.png`. Later side task: import Crawl's monster tiles (`crawl-ref/source/rltiles/mon/`,
released under CC0 per `crawl-ref/docs/develop/tiles_creation.txt:465-468`), which are 32x32 and
need doubling to the sheet's 64x64. The source and licence of `assets/tiles.png` itself aren't
recorded yet.

## Later: summoning

When monsters can cast spells (the monster spells spec in `docs/todo.md`), summoners call help,
as Brogue's goblin conjurers do with spectral blades. Summoners should also be able to call
*uniques* from shallower depths: a demon lord summoning Durin's Bane, Morgoth calling Shelob.
The summoned unique is the real one: it must be neither dead nor alive elsewhere, killing it
counts in the kill log, and it doesn't come back. A summon list can name species, or pick by
tag or family ("any `demon` unique shallower than me").

## Later: escorts

Some uniques come with a crew, placed next to them: Herne the Hunter with his hounds, Ulfang the
Black with his sons Ulfast and Ulwarth, Ugluk with his Uruk-hai, Herbert West with the dead he
raised, Arachne with her brood, Castamir with his corsairs. This is part of the placement and
hordes spec (`docs/todo.md`). Paths below are relative to `coderef/`.

What the reference games do:

- **Crawl**: a table of bands by leader species (`bands_by_leader`,
  `crawl/crawl-ref/source/mon-place.cc:1849`). Grum, a hunter, brings 2-5 wolves (1890); Pikel
  brings lemures, which give no XP so that hunting the band isn't worth it (800-806); Duvessa
  and Dowan come as a pair. Followers go within 3 tiles of the leader and in its sight
  (930-955), and a follower that is a unique already generated is skipped (775-780).
- **Angband**: `friends:chance:XdY:name:role` lines in the data
  (`angband/lib/gamedata/monster.txt:170-186`). Ulfang brings his sons and Easterling champions
  as bodyguards (8158-8161); Golfimbul brings Bullroarer and Grishnakh (3364-3368). Friends that
  are uniques are skipped if dead or already alive, and groups shrink near their natural depth
  (`place_friends`, `angband/src/mon-make.c:1283-1342`). Roles: leader, servant, bodyguard,
  member; bodyguards stay near the leader.
- **Brogue**: hordes, a leader with up to five member types, each with a count range
  (`BrogueCE/src/brogue/Rogue.h:2235-2251`). Members go on the nearest reachable free cells
  (`spawnMinions`, `Monsters.c:694-757`). Flags: captive leader with guards, members that die
  with their leader, allied hordes. Followers stay within about 2 tiles of the leader.
- **NetHack**: groups of one species only (`m_initgrp`, `NetHack/src/makemon.c:79-145`); unique
  crews are placed by hand in the quest levels.
- **Umoria**: no groups.

Plan (Angband's data with Brogue's placement):

- An `escort` list on a unique: species (a tier or another unique, from any file), count range,
  chance, and later a role (bodyguard, servant).
- Placed right after the unique, nearest tiles first, spreading outward from its footprint over
  open floor up to about 3 tiles, checking each member's whole footprint. A member that doesn't
  fit is skipped; the unique stays.
- Uniques in an escort follow the unique rules (skipped if dead or already alive), and their own
  escorts aren't placed, so there are no chains. The final boss's escort has no uniques.
- Each member remembers its leader, for AI (stay close, avenge it) and speech ("Later: speech").
- Escorts don't count toward the level's regular monsters and may come from any depth.
- The wizard can place a unique with or without its escort.

## Later: speech

Uniques say lines at triggers: when you first meet them, when they die, and more. Part of the
monster speech spec (`docs/todo.md`); it needs the message log and sight. Paths below are
relative to `coderef/`.

What the reference games do:

- **Crawl** has the full system (`crawl/crawl-ref/source/mon-speak.cc`). Each turn an awake
  monster may speak: 1 in 21, 1 in 12 for uniques, rarer for allies and band followers, twice as
  often when fleeing or confused (`maybe_mons_speaks`, 340-423). Lines live in
  `dat/database/monspeak.txt`, keyed by name plus prefixes (hostile or friendly, fleeing, your
  god, the branch), falling back from the exact name to genus, glyph and body shape (621-795).
  A trigger is a key suffix: dying adds " killed" and always speaks ("Boris killed",
  monspeak.txt:2145, "I'll be back!"), killing the player adds " triumphant" (276-336).
  Alternatives have `w:` weights and can pull from shared tables; `VISUAL:` lines are silent
  actions. Monsters also shout when they notice you (`shout.cc`, `dat/database/shout.txt`).
- **NetHack** stages its quest nemesis: a first-meeting line, then "next", then "other", then
  random taunts 1 turn in 5 while fighting (`nemesis_speaks`, `NetHack/src/quest.c:403-422`),
  and a message once when it dies (109-111). The quest leader greets you once (321-326). Text is
  in `dat/quest.lua` with placeholders such as the player's name. The Wizard of Yendor taunts
  from two word lists and says "I shall return" at low HP (`src/wizard.c:824-883`).
- **Angband** makes insults and moans melee blows, defined in data
  (`angband/lib/gamedata/blow_methods.txt:167-195`): Farmer Maggot "asks if you have seen his
  dogs". One line per blow, picked at random.
- **Brogue** has no speech, only a death message and a summon message per monster
  (`BrogueCE/src/brogue/Rogue.h:2194-2201`). Its text choices use a separate cosmetic random
  generator, so messages never change the game for a seed.
- **Umoria**: an insult attack with a handful of strings (`umoria/src/monster.cpp:316-340`).

None greets you with a spoken line on first sight; NetHack's nemesis comes closest.

Plan:

- A `speech` table per unique, keyed by trigger, each a list of lines picked at random:
  - `meet`: the first time you see it (once per game)
  - `death`: when it dies
  - `kill`: when it kills you (Crawl's "triumphant")
  - `hurt`: the first time it drops below half HP
  - `flee`: when it starts to flee (the Wizard's "I shall return")
  - `follower_death`: when one of its escort dies; the line can name the follower
  - `taunt`: now and then during a fight (Crawl's 1 in 12, NetHack's 1 in 5)
- Later triggers: meeting its paired hero or villain (`docs/roster.md`, "Heroes and villains"),
  returning (Gandalf the White), summoning. Quest givers get NetHack-style staged lines: first
  meeting, next visits, then random.
- Lines are picked with a separate cosmetic random generator, as in Brogue, so adding or editing
  a line never changes a seeded game.
- Data checks: known triggers, no empty lines, only known placeholders (`{name}`, `{follower}`).
- Lines can quote their sources directly, Tolkien included (the game is private, never
  distributed): Goliath's "Am I a dog, that thou comest to me with staves?" (1 Samuel 17:43),
  Ugluk's "We are the fighting Uruk-hai!".
- Lines go to the message log.

## Later: monster browser

The main tool should be a GUI monster browser with filters: all monsters per mythology, all
uniques, all orcs, all monsters with breath attacks. The command line `cargo bestiary` stays as a
companion for quick checks and scripts. Today there is only the command line tool
(`crates/soulband-core/src/bin/bestiary.rs`), and it isn't good. The data already has the fields
the browser needs (family, tags, mythology, biomes, body, depth, unique); attack types such as
breath come with the monster spells spec.

How to build it:

- **A separate program**, like `tile_selector`: a binary in `soulband-gui` using macroquad and
  egui, which the game already depends on (`cargo run --bin monster_browser`, plus a cargo
  alias). egui's `Grid` is enough for a first table. `egui_extras` has sortable, resizable tables,
  but it would be a new dependency, pinned to the egui version in use (0.31.1).
- **Shared logic in `soulband-core`**: filtering, sorting, "what lives at depth N" and the
  balance numbers are plain functions on `Bestiary`. The GUI, the command line tool and the
  in-game wizard window all use them, and tests cover them without a window.
- **Later inside the game**: the same panel can open from the wizard window, next to the
  species picker.

What the browser shows:

- **Species list**: a table with sortable columns (name, family, depth, HP, size, footprint,
  damage, balance flag) and a name search box.
- **Filters** that combine: mythology, family, tag, biome, body parts, size, depth range,
  unique or regular, alignment range, uses items, and attack type once breath attacks and spells
  exist.
- **Detail pane** for the selected species:
  - its glyph in colour, drawn large, and its tile
  - description, family, mythology, tags, biomes and alignment
  - body parts, with parts that can't hold marked
  - attacks, and gear and carry entries with their chances and item names
  - footprint drawn as a grid, speed, armour
  - its balance row against the reference player, and the data file it comes from
- **Roll button**: spawn a few individuals and show what each rolled (HP, gear, carried items,
  temperament), like `--sample` today.
- **Depth view**: pick a depth and see every species that can appear there with its pick chance,
  the out-of-depth candidates and the eligible uniques. Also charts of species per depth and
  unique coverage for all 50 levels.
- **Balance view**: rows outside their band highlighted, with the bands explained.
- **Reload button**: re-read the TOML files from disk without restarting, so editing data and
  seeing the result is quick. Load errors show in the window (file, entry, message). This needs a
  way to load from files at runtime as well as the compiled-in copies (`Bestiary::from_sources`
  already takes any text).
- **Roster candidates**: optionally the not-yet-built monsters from `docs/roster.md`, marked as
  candidates. Best once the roster moves into a data file; parsing the Markdown tables would work
  but is brittle.

The command line companion: clap with `--help` (as the game uses, `crates/soulband-gui/src/args.rs`),
subcommands `list`, `show <id>`, `sample <id> [n]`, `depth <n>` and `report`, columns sized to the
data (long names like "Thrym, King of the Frost Giants" break the table today), a clearer balance
report with named columns, and `--format csv` for spreadsheets.
