# Soulband - Design Document

A roguelike combining the dungeon crawling of Angband with the risk/reward mechanics of Dark Souls.

## Core Concept
Merge the deep dungeon exploration and mythology of Angband with the deliberate combat and resource management of Souls games.

---

## Confirmed Features

### Town & Economy
- **Top-level town** serves as safe hub
- **Traditional Angband shops**: General Store, Armory, Weaponsmith, Temple, Alchemy, Magic Shop, Black Market
- **Unified currency (Gold)** used for:
  - Purchasing items from shops
  - Leveling up stats at bonfire/rest point
  - Paying the death tax (see Death & the Death Tax)
- Carried gold drops at your corpse when you die and must be retrieved
- **Gems** - high-value loot that's only useful once you get it back to town
  - Must be sold in town to become gold; can't be spent or used to pay the death tax in the dungeon
  - Dropped at your corpse on death along with your gold
  - **The only way to bank wealth**: gold can't be stored at home, but gems can
    - Stockpile gems at home as insurance, then sell them to buy back lost stats or rebuild after a bad death
    - Bringing a gem home safely is the payoff; finding one deep in the dungeon should be exciting and nerve-wracking
  - No town jeweler: gold can never be converted into gems. The more you carry, the more you
    stand to lose (the classic "oh no, I'm at a boss with too many souls" tension)

**Late-Game Gold Sinks:**
- **High-tier consumables** - powerful potions/elixirs that scale with character power
  - Greater healing potions, mana elixirs, temporary stat buffs
  - Prices scale to remain relevant at high levels
- **Enchantment services** - guaranteed stat bonuses or special effects added to equipment
  - Elemental damage types (fire, ice, lightning, poison)
  - Stat increases (strength, dexterity, etc.)
  - Special properties (life steal, critical chance, magic find)
  - **Exponential cost scaling**: Each enhancement level costs dramatically more
    - Early levels (+1 to +5): affordable
    - Mid levels (+10 to +15): expensive
    - High levels (+20 to +21): ludicrously expensive
  - Forces strategic choice: spread enchantments across items or max out one piece?
  - **Depth-gated**: maximum enchantment level is capped by your progress marker
    (see Progression Gating), so gold farmed on shallow levels can't buy deep-game power
- **Vault keys** - expensive keys purchased in town
  - Guarantee access to artifact vaults in the dungeon
  - High gold cost but reliable way to find powerful items
- **Black Market ultra-rares** - absurdly expensive unique items
  - Legendary artifacts at 50K+ gold prices
  - Creates tension: save for safety or splurge on power?
  - Always optional but very tempting

### World & Mythology
- **The dungeon is 50 levels deep** to start, with at least one unique monster per level
- **The first few levels are forest**, RPG style: animals, bandits, goblins and small threats,
  before caves and built dungeon below. Themed areas (orc pits, graveyards, goblin warrens,
  bandit camps, lich lairs) and level themes are planned in `docs/biomes.md`
- **Mixed mythology** monsters (full candidate list in `docs/roster.md`):
  - Tolkien creatures (orcs, trolls, balrogs, dragons, Azog, Smaug, etc.)
  - D&D (beholders, mind flayers, Tiamat, Asmodeus and the lords of the Nine Hells)
  - Norse (draugr, jotnar, Fenrir, Jormungandr, Grendel)
  - Egyptian (mummies, Ammit, Apep, Set)
  - Christian / Abrahamic (angel choirs, archangels Michael and Gabriel, Lucifer, Legion,
    Leviathan, Behemoth)
  - Chinese and wider Asian (jiangshi, kitsune, oni, nagas, rakshasas, Musashi)
  - American and Native (wendigo, thunderbird, Quetzalcoatl, the Jersey Devil)
  - Greek mythology (hydras, minotaurs, medusa, etc.)
  - Alice in Wonderland creatures
  - Others: Celtic, Slavic, Mesopotamian, African, Lovecraft
- **Alignment matters**: killing angels costs lawful standing, killing demon lords costs chaotic
  standing (see `docs/quests.md`)
- **Heroes and villains, from either side**: every mythology has heroes as well as monsters.
  A good character meets Gandalf, Aragorn and the hobbits as friends and quest givers; an evil
  one can kill them and takes quests from Saruman, Lilith or Asmodeus instead (`docs/quests.md`,
  "Heroes, villains and quest givers")
- **The final boss waits alone on depth 50**, in its own citadel. Morgoth for now; later it will
  depend on your choices: Lucifer for a good character, Gabriel for an evil one, others through
  quests (`docs/quests.md`, "The final boss")
- Monster system: `docs/monsters.md`; combat, stealth and item ideas: `docs/interactions.md`

### Dungeon Design

**Level Generation System (Angband-inspired):**
- **Randomly generated dungeons** for each run
- **Multi-phase generation algorithm**:
  1. **Basic room placement**: Place rooms of varying sizes throughout the level
  2. **Corridor connections**: Connect rooms with hallways
  3. **Special room placement**: Place vaults, monster pits, and themed rooms
  4. **Feature population**: Add doors, stairs, bonfires, and other features
  5. **Monster spawning**: Populate rooms and corridors with enemies
  6. **Loot placement**: Distribute items, gold, and artifacts

**Room Types:**
- **Standard rooms**: Rectangular rooms of various sizes (small, medium, large)
- **Irregular rooms**: Non-rectangular shapes for variety
- **Corridors**: Connecting passages between rooms
  - Not just straight lines or L-shapes
  - Minor width variations (1-2 tiles wide, occasionally 3)
  - Twists and turns for organic feel
  - Occasional wider junctions or small alcoves
- **Monster rooms**: Large chambers with significant enemy encounters
- **Treasure rooms**: Small rooms with loot-heavy spawns
- **Empty rooms**: Atmospheric but sparse (not every room has content)

**Special Room Types:**

**Vaults (Angband Tradition):**
- **Handcrafted layouts** defined in ASCII art text files
- **Tiered by difficulty**:
  - Lesser vaults: small, moderate danger, decent loot
  - Greater vaults: medium-large, high danger, excellent loot
  - Artifact vaults: rare, very dangerous, guaranteed artifacts
- **Vault characteristics**:
  - Usually have thick walls or special perimeter walls
  - May require vault keys (purchased in town) to access
  - Dense monster population
  - High-value treasure and equipment
  - Often contain unique or rare enemies
  - Can have internal structure (pillars, sub-rooms, mazes)
- **ASCII art format example**:
  ```
  ############
  #..........#
  #.##....##.#
  #.#......#.#
  #.#..$$..#.#    Legend:
  #.#......#.#    # = wall
  #.##....##.#    . = floor
  #..........#    $ = treasure
  #+########+#    + = door
  ```
- **Vault templates contain**:
  - Visual layout (walls, floors, doors, features)
  - Treasure density markers
  - Monster spawn markers (specific or themed)
  - Special terrain (water, lava, chasms)
  - Metadata: minimum depth, rarity, required keys

**Monster Pits (Themed Encounters):**
- **Thematic groups of enemies** in a contained area
- **ASCII art layouts** similar to vaults but typically:
  - Less structured/fortified (no thick walls)
  - More organic shapes
  - Focused on enemy composition over loot
  - Can be open pits or enclosed chambers
- **Pit themes examples**:
  - **Orc pit**: Various orc types (warriors, shamans, chieftains)
  - **Undead pit**: Skeletons, zombies, wraiths
  - **Dragon nest**: Multiple dragons and drakes
  - **Demon pit**: Various demonic entities
  - **Troll cave**: Different troll variants
  - **Spider den**: Spiders of all sizes
  - **Hydra pool**: Water-themed with hydras
- **Pit characteristics**:
  - Enemies all share a theme or creature type
  - Higher monster density than normal rooms
  - Loot appropriate to enemy type
  - Often positioned in high-risk areas
  - May have environmental hazards matching theme
- **Pit template format**:
  ```
  ##########
  #........####
  #o.o......o.#
  ##o....o....#
  #..oo.o.....#    o = orc spawn marker
  #.o.........#    Other metadata:
  ##.........##    - theme: orcs
  ###.....###      - min_depth: 5
    #######        - spawn_count: 8-12
  ```

**Template System Implementation:**
- **File format**: TOML with embedded ASCII art
- **Template structure**:
  ```toml
  [vault]
  name = "Small Treasury"
  type = "lesser_vault"
  min_depth = 10
  max_depth = 30
  rarity = 15  # 1-100 scale
  requires_key = false
  
  layout = """
  ############
  #..........#
  #.$$$$$$$$.$#
  #+########+#
  """
  
  [vault.legend]
  '#' = "wall"
  '.' = "floor"
  '$' = "treasure_high"
  '+' = "door"
  
  [vault.monsters]
  count = "4-8"
  theme = "treasure_guardians"
  ```
- **Tile legend mapping**: Map ASCII characters to game tiles
- **Spawn markers**: Special characters indicate where to place entities
- **Rotation and mirroring**: Templates can be randomly rotated/mirrored for variety
- **Parameterization**: Templates can have variables (monster count, treasure amount)

**Placement & Configuration:**
- **Configurable spawn frequency**: Per-vault-type setting (0.0 to 1.0 scale)
  - 0.0 = never spawns
  - 1.0 = always spawns (guaranteed per level)
  - Adjustable per vault/pit template in config files
  - **Separate from depth**: Frequency controls if it spawns, depth controls which tier/rarity
  - Addresses Angband's problem of too-rare special rooms
- **Depth effects**:
  - Shallow depths: simple treasure rooms, lesser vaults, weak monster pits
  - Deep depths: artifact vaults, greater vaults, dangerous themed pits
  - Depth affects "specialness" and difficulty, not just spawn chance
- **Spacing**: Maintain minimum distance between special rooms
- **Accessibility**: Ensure all special rooms are reachable from main dungeon path
- **Typical frequency**: 0-2 vaults and 0-3 monster pits per level (configurable)

**Dungeon Persistence & Corpse Runs:**
- **All visited levels persist** (Brogue-style), not regenerated on each visit like Angband
  - An 80x30 level is ~2,400 tiles, so keeping every level in memory and in the save file is cheap
  - Persistence limits grinding: a level's loot and vaults are finite once looted
  - Monsters still respawn when you rest at a bonfire (see Resources)
- **Reality Warp scroll**: regenerates a level with a fresh layout, monsters, and loot
  - Escape hatch for a looted-out or badly generated level
  - (TBD: price/rarity, whether it can target a level holding your corpse or a lit bonfire)
- **Stairs and persistence, as built** (the stairs and persistent levels spec in `docs/todo.md`).
  What the reference games do (paths relative to `coderef/`):
  - NetHack saves each level to a file when you leave and reloads it on return
    (`NetHack/src/do.c:1661-1733`). Stairs link by destination level and you arrive on the
    matching stair (`src/stairs.c:63-77`). Monsters catch up only statistically: timers run
    down, HP heals, pets grow wild (`src/dog.c:636-734`). Adjacent pets and stalkers follow you
    (`keepdogs`, `src/dog.c:798-890`).
  - Crawl keeps levels as save chunks (`crawl/crawl-ref/source/files.cc:2087-2334`), with three
    up and three down stairs per level linked by number (`files.cc:1078-1092`). On return it
    really simulates up to 10 turns, then only heals and times out effects
    (`timed-effects.cc:616-679`). Followers within 3 tiles come along, at most 18, hostile ones
    only if adjacent and hunting you (`mon-transit.cc:441-528`).
  - Angband makes a new level every time; a unique left behind goes back into the pool
    (`angband/src/mon-make.c:599-601`). Persistent levels are an experimental birth option
    (`src/list-options.h:100-101`, `src/generate.c:1341-1501`), with stairs matched by
    position to stored neighbours (`generate.c:893-992`). No followers.
  - Brogue keeps every level in memory. Each level gets its own seed at game start, and the main
    generator is saved and restored around building it, so a level doesn't depend on what you
    did before reaching it (`BrogueCE/src/brogue/RogueMain.c:258-283, 674-738`). Stair positions
    are rolled ahead so each down stair sits where the next level's up stair is. On return the
    environment runs for up to 100 turns (`RogueMain.c:742-798`). Followers (allies, monsters
    tracking your scent) arrive later, delayed by their distance and speed
    (`RogueMain.c:576-627`, `Time.c:1944-1962`).
  - Umoria has no persistence: "You pass through a one-way door" (`umoria/src/game_run.cpp:2149-2178`).
- **Plan**: Brogue's seeds (one per depth, derived from the game seed) and lined-up stairs; every
  visited level kept with its own monsters, which don't act while you are away; catch-up kept
  short and deterministic (a function of the stored level, the turns away and that level's own
  generator), so the action log replays it exactly; followers as in NetHack and Crawl (adjacent
  hunters and allies), maybe with Brogue's delayed arrival. A unique left alive on a level stays
  there, so the "already alive" check in placement has to look at every stored level.
- **After death**, you respawn in town after paying the death tax (see Death & the Death Tax)
- **Corpse location**: Your remaining carried gold and all carried gems stay at the exact spot you died
- **Corpse run procedure**:
  1. Travel for free from town to any lit bonfire
  2. Navigate through respawned enemies to reach your corpse
  3. Retrieve corpse to recover the gold and gems
  4. Die again before retrieving it and that gold is gone for good (Dark Souls rule)
- **New levels** are generated when you first descend into them

### Loot & Equipment
- **Artifacts** - unique powerful items with fixed properties (Angband style)
- **Random armor/weapons** - procedurally generated with varying properties
  - Random stat requirements (STR, DEX, INT, FTH)
  - Random stat scaling bonuses (how much bonus damage from your stats)
  - Possible status effect buildup (bleed, poison, frost, etc.)
  - Elemental damage types (fire, ice, lightning, holy, dark)
  - Special properties and effects
- **Catalysts for magic**:
  - Staves for casting spells (INT-based)
  - Talismans/Idols for casting prayers (FTH-based)
  - May have their own stat requirements and scaling
- **Equipment determines build viability** - finding a great STR weapon early might push you toward a STR build

**Equipment slots** (`SlotKind` in `crates/soulband-core/src/body.rs`): a creature's slots come
from its body parts, so there is no fixed list. A humanoid gets Angband's twelve
(`lib/gamedata/body.txt`) plus a belt, with the shield slot folded into the offhand; a marilith's
six arms give a weapon hand, five offhands and six rings; growing or losing a part adds or removes
its slots. The rules are in "Equipment" in `docs/monsters.md`. The kinds of slot:

- hands: the weapon hand, and an offhand for each other hand (a shield, a second one-handed
  weapon, or later a wand or catalyst). Any hand can hold a shield, the weapon hand included, for
  a shield bash. A two-handed weapon fills the first offhand too, unless the creature has Titan's
  Grip.
- launcher: bow, sling or crossbow. It has its own slot, as in Angband, so shooting doesn't need a
  weapon swap (Crawl and Umoria wield the launcher in the weapon slot instead).
- rings (one per hand) and an amulet (one per head).
- light: a torch or lantern. Whether light comes from an item at all is still open: if the player
  gives off their own light instead (Brogue), this slot goes away. Settle it with the sight spec.
- body armour, cloak, belt, head, hands, feet.

For comparison: Umoria has the same list as Angband minus the launcher, plus a spare slot; NetHack
adds an undershirt, eyewear, a swap weapon and a quiver; Crawl has weapon, offhand, the armour
slots, a cloak, rings (two for most species), an amulet and a gizmo, and works out how many of
each the player has from species, mutations and form; Brogue has only weapon, armour and two
rings.

**Titan's Grip** is the first feat, and monsters have it: creatures of size large and up wield
two-handed weapons in one hand, and data can give it to smaller ones. The player will earn feats
like it (see "Feats, fighting styles and unlocks").

**Armour size** (decided for now): any armour the player finds fits them. Size only limits
monsters, in their data (a giant wears huge armour, so a giant drops a giant's cuirass, not a
man's). For the player, armour made for a bigger creature is heavier: a giant's cuirass is
excellent and eats the carrying limit (later perhaps speed and stealth too), so the trade-off is
made when you find it, with no trip to town. Magic that changes your size changes your gear with
it (D&D's Enlarge/Reduce does the same). None of the five reference games sizes items: Angband,
Umoria and Brogue have no sizes, NetHack bursts your armour when you polymorph into something
bigger (`polyself.c`, `break_armor`), and Crawl gives each armour type a range of sizes it fits
(`item-prop.cc`, `_fit_armour_size`). Refitting armour in town was considered and set aside; see
`docs/ideas/armour-refitting.md`.

**Weapon kinds** (planned, not built):

- **Versatile**: one-handed or two-handed, with different damage dice for each grip (a bastard
  sword hits harder in both hands, but then the offhand is empty).
- **Thrown**: daggers, spears and axes that are thrown and land on the floor to be picked up again.
- **Bound**: a thrown weapon that returns to the hand that threw it (Mjolnir).
- **Summoned**: conjured by a spell or prayer into the hand; it vanishes when dismissed, when the
  spell ends, or when it leaves the hand, and can't be dropped, sold or stolen.

**Loot Economy & Gold Sources:**
- **Frequent item drops** - enemies drop equipment and consumables regularly (Angband feel)
- **Low vendor value for most items** - equipment sells for very little or can't be sold at all
  - Prevents "hoover everything and sell for safety net" gameplay
  - Keeps loot exciting for build purposes without trivializing gold management
- **Carrying capacity limits** - limited weight or inventory slots
  - Forces strategic choices: "Do I take this sword to try, or keep room for valuable finds?"
  - Prevents collecting everything to sell
  - Makes town trips more deliberate
- **Primary gold sources**:
  - **Monster gold drops** - the main source; killing things should pay
    - Scales with monster level and depth
    - Soft limit (Angband XP-style): `gold = base_gold x monster_level / player_level`,
      so shallow monsters become nearly worthless as you level and farming them fades out
  - **Gems** - drop occasionally, exist purely to sell in town (various sizes/values); dropped at your corpse on death
  - **Vault treasures** - high-value items found in dangerous vaults
  - **Quest rewards** (if quests exist in the design)
- **Depth-based vendor value** - vendor prices scale with dungeon depth
  - Early dungeon items (levels 1-10): sell for 5-20 gold (almost worthless)
  - Mid dungeon items (levels 20-30): sell for 100-500 gold
  - Deep dungeon items (levels 40+): sell for 1,000+ gold
  - Scaling matches the leveling cost and death tax progression
  - Rewards risk-taking: going deep yields meaningful vendor income
  - Early grinding can't easily keep up with late-game death taxes

### Combat & Resources

**Combat System:**
- **Turn-based combat** (traditional roguelike style)
- **Multi-tile entities** (large monsters):
  - Entities can occupy multiple grid cells (width x height)
  - Player is always 1x1
  - Large creatures (2x1, 2x2, etc.) physically occupy multiple spaces
  - **Movement restrictions**: creatures can only move through spaces large enough to fit them
    - Large monsters blocked by narrow hallways (tactical advantage for player)
    - Creates defensive positioning opportunities
  - **Frenzy mechanics**: when large monsters can't path to player normally
    - Enter frenzy state and begin destroying walls/terrain to reach player
    - Creates tension: narrow spaces are temporary safety, not permanent
    - Player must keep moving as monster tears down defenses
- **Speed/Energy system** (Angband-style):
  - Creatures accumulate energy based on speed stat
  - Act when they have enough energy
  - Faster creatures get multiple actions before slower ones
  - Speed modified by stats, equipment, and effects
- **Armor Class (AC) system**:
  - All armor pieces (including shields) provide AC value
  - **AC reduces damage taken** (not chance to hit)
  - **Diminishing returns curve** (exact formula TBD)
  - High AC provides meaningful protection but can't make you invincible
  - More predictable than dodge-based systems, better for permadeath stakes
- **Equipment choices**:
  - Shield in offhand: more AC/defense
  - Weapon/wand/catalyst in offhand: more damage/magic output
  - Creates tactical tradeoff between offense and defense
- **No stamina system** - actions are free, limited only by turn economy and speed
- **Blocking mechanics** (future consideration, not MVP):
  - Potential "blocking mode" stance: increases AC but reduces speed
  - Tactical choice: turtle up for defense vs. maintain mobility
  - Could be shield-specific ability

**Resources:**
- **Limited health potions**
- **Limited mana potions**
- **Bonfire mechanics**:
  - Rest at bonfire to restore health/mana
  - Resting respawns monsters
  - Used for leveling up stats (spending gold)
  - **Bonfires exist in town and throughout dungeon levels**
  - **1-2 bonfires per dungeon level**, randomly placed
  - Bonfires are always active: resting at one lights it (level conquest is a separate, future idea; see Progression Gating)
- **Bonfire travel** (free):
  - Resting at a dungeon bonfire lights it; lit bonfires stay lit (levels persist)
  - From town or any lit bonfire, travel for free to town or any other lit bonfire
  - **Normally the only way back to town is through a bonfire**
  - Getting deep means you also have to find your way back out: finding the next bonfire is a goal in itself
- **Return-to-town items** (very rare or very expensive, like Dark Souls):
  - Dark Souls has two: the Homeward Bone (consumable, returns you to your last bonfire) and the
    Darksign (reusable, returns you to your last bonfire but you lose your carried souls).
    Elden Ring's equivalent of the Darksign is the Memory of Grace (lose all held runes)
  - Soulband options (TBD, could have one or both):
    - **Recall scroll**: return to town; very rare or very expensive
    - **Darksign-style item**: return to town from anywhere, but everything you're carrying is destroyed (gold and gems, no corpse)
  - An emergency escape with a real price, not a convenience
- Strategic resource management required

**Status Effects & Buildup System** (inspired by Dark Souls):
- **Buildup mechanics**: Multiple hits accumulate status until threshold is reached, then proc occurs
- **Status types**:
  - **Bleed** - builds up, then procs for large burst damage (% of max HP)
  - **Poison** - builds up, then procs for damage over time (moderate)
  - **Rot** - builds up, then procs for heavy damage over time (stronger than poison)
  - **Frost** - builds up, then procs for burst damage + stamina damage/slow effect
  - **Burn/Fire** - damage over time, possibly from fire-infused weapons
  - **Wet** - applied by water terrain, rain, water spells
    - Increases susceptibility to lightning damage (damage multiplier)
    - If hit by cold/frost while wet: chance to be frozen solid
    - Frozen creatures lose multiple turns (stunned/immobilized)
    - Wet status can extinguish burning status
  - Other status effects possible (sleep, madness, curse, etc.)
- **Weapons and spells** can have innate status buildup values
- **Light/fast weapons** build status quickly but deal less raw damage
- **Heavy/slow weapons** build status slowly but deal more raw damage
- Creates tactical choice: raw damage vs. status application
- **Environmental interaction**: Some statuses interact with terrain and each other (wet + lightning, wet + cold = freeze)

### Character Progression

**Classless System:**
- **No fixed classes** - build emerges from stat allocation
- **Free stat allocation** at bonfires (spend gold per level)
- **Respec possible** at any time (cost TBD)
- Your effectiveness with equipment/magic depends entirely on your stats

**Core Stats** (exact list TBD, inspired by Dark Souls):
- **Strength (STR)** - required for heavy weapons, increases physical damage
- **Dexterity (DEX)** - required for finesse weapons, increases attack speed/crit
- **Intelligence (INT)** - required for sorceries, increases spell power
- **Faith (FTH)** - required for prayers/miracles, increases prayer effectiveness
- **Vitality (VIT)** - increases HP
- **Endurance (END)** - increases stamina/equipment load
- **Attunement (ATN)** - increases spell/prayer slots
- Additional stats possible: Luck, Arcane, etc.

**Equipment Requirements:**
- **Weapons have stat requirements** - e.g., "Requires 24 STR, 12 DEX"
- Can't equip or use effectively without meeting requirements
- **Scaling bonuses** - weapons get damage bonuses from matching stats
  - Greatswords: high STR scaling
  - Rapiers: high DEX scaling
  - Magic weapons: INT scaling
  - Blessed weapons: FTH scaling

**Magic System:**
- **Spells (INT-based)** require:
  - Staff equipped (catalyst)
  - Sufficient INT stat
  - Spell learned from scroll/tome
  - Attunement slot available
- **Prayers/Miracles (FTH-based)** require:
  - Talisman/Idol equipped (catalyst)
  - Sufficient FTH stat
  - Prayer learned from prayer book
  - Attunement slot available

**Feats, fighting styles and unlocks (ideas, not designed yet):**

Soulband stays classless: stats decide what you can use, and there are no classes to pick.
Feats are the layer that gives a build its identity instead, and fighting styles are feat trees
for one way of fighting. What a feat is here: a permanent perk with a name and one clear rule
("Your shield blocks apply to attacks from behind", "Backstabs with daggers can't be resisted").

Where feats come from (all of these, not one):

- **Deeds**: doing something unlocks it. Kill 30 orcs and learn *Orcbane*; land 20 backstabs and
  learn *Assassin's Patience*; never wear body armour to depth 10 and earn *Unburdened*. Brogue
  has the opposite kind of feat, a "never did X" achievement (Paladin: never attacked an unaware
  or fleeing monster, `BrogueCE/src/brogue/Combat.c:358-365`); here they become rewards. The kill
  log already records what deed feats need (`docs/monsters.md`).
- **Quests**: the Cat King's reward, a god's gift, a freed captive teaching you a trick
  (`docs/quests.md`).
- **Items**: items that grant a feat or a spell while worn, like D&D magic items. D&D 5e limits
  these with attunement (at most 3 attuned items); Soulband could use the existing attunement
  stat for the same limit. Artifacts are the natural home for these.
- **Bonfires**: buy a feat with gold every few levels, so feats compete with stats for gold.
- **Monsters have feats too**, from the same list, written in their data (`feats = [...]`). The
  first is *Titan's Grip* (two-handed weapons in one hand), which every creature of size large
  and up has: a cave troll swings a greatsword in one hand. A player perk with the same name
  would let a human do it.

Fighting styles: a feat tree per way of fighting, entered through the weapon you use (two
weapons, sword and shield, two-handed, spear and reach, unarmed, thrown). Using a style's weapon
is the prerequisite, so a style follows your gear the way scaling does; nothing locks you in.

**Pathfinder ideas worth taking:**

- *Combat maneuvers* (Pathfinder 1e): trip, disarm, grapple, bull rush, sunder, steal, reposition,
  dirty trick, each rolled attack-versus-defence. This is almost exactly the planned disarm,
  steal, knockback and "break their armour" list (`docs/interactions.md`), with one shared rule.
- *Degrees of success* (Pathfinder 2e): beat the target by 10 for a critical success, miss by 10
  for a critical failure. This gives the three-outcome steal (success, stolen but broken,
  caught) a general rule, and works for disarm (weapon flies to your hand or to the floor).
- *Valued conditions* (2e): frightened 2, clumsy 1, slowed 1, ticking down each turn. A clean
  model for status buildup's results and for morale.
- *Multiple attack penalty* (2e): each extra attack in a turn is less accurate. Keeps dual
  wielding and fast monsters in check.
- *Feat chains* (1e): Power Attack -> Cleave -> Great Cleave. Prerequisites make fighting styles
  trees rather than lists.
- *Shield block* (2e): raise the shield to soak a hit; the shield takes damage and can break.
  Fits telegraphed heavy attacks and asymmetric gear damage.
- *Flanking* and *attacks of opportunity* (both editions): positional play for a turn-based game.
- *Mythic tiers* (1e Mythic Adventures): a second progression for beating legendary foes. Fits
  killing archangels, demon lords and gods (`docs/roster.md`).
- *Item runes* (2e): a weapon's fundamental runes (to-hit, damage dice) and property runes
  (flaming, holy) can be moved between items, much like Brogue's commutation altar and
  Soulband's enchantment services.
- *Traits* (1e): one or two small background perks at character creation.

Not taking: classes and archetypes (classless by design), full skill lists, and the spell slot
grid (Soulband uses attunement slots).

**Leveling Costs:**
- **Exponential scaling** (inspired by Dark Souls)
  - Early levels: relatively cheap (hundreds of gold)
  - Later levels: extremely expensive (tens of thousands of gold)
  - Each level grants 1 stat point to allocate
- **The Level-Up Dilemma**:
  - Each level makes you stronger
  - But raises the cost for future levels
  - AND increases the death tax
  - Over-leveling becomes a strategic risk

**Progression Gating (anti-grinding):**
- Goal: prevent "farm shallow levels for hours, buy everything, then dive"
- **Progress marker**: the deepest bonfire you've rested at
  - Not deepest depth visited, otherwise players stair-dive to unlock caps and then return to farm
    (chasm falls would also unlock caps by accident)
  - Alternative to consider: deepest boss killed
- **Readiness tracking** (post-MVP, maybe):
  - Hidden tracking of how long/how much you've actually played at a depth (turns spent, monsters killed)
  - Prevents dive -> find bonfire -> unlock caps; you should actually be ready for the level
  - Concern: might feel too anti-player, especially if hidden. Revisit after playtesting the basic version
- **Level conquest** (future consideration, possibly replaces hidden readiness tracking):
  - Lighting a bonfire and conquering a level are separate
    - **Lighting**: just rest at the bonfire; unlocks free travel to it
    - **Conquering**: an "I did it" marker for the level that drives the hard caps instead of bonfires
  - Conquest trigger TBD: a certain number of kills, a miniboss, or something else
  - Visible to the player, unlike hidden readiness tracking, so it's a goal to work toward rather than a hidden gate
- **Soft limit**: monster gold scales with `monster_level / player_level` (see Loot Economy),
  combined with exponential leveling costs, so shallow farming slows to a crawl on its own
- **Hard caps** tied to the progress marker:
  - Maximum enchantment level (e.g., +1 per 5 depth levels, exact ratio TBD)
  - Shop stock tiers (better items unlock as you go deeper)
  - Character level: soft limit first; add a hard cap only if playtesting shows it's needed

### Death & the Death Tax

Every death has a cost: the **death tax**. You pay it with gold if you can and with stats if you can't. The run only ends when your stats run out.

**On death:**
1. **Death tax is assessed** - exponential scaling tied to character level (formula TBD, similar curve to leveling costs)
2. **Paid from carried gold first**
3. **Remaining carried gold and all carried gems drop at your corpse** - retrieve them on a corpse run; die again first and they're gone
4. **Shortfall is paid in stats** - if carried gold doesn't cover the tax, the remainder is taken as stat points
   - Every stat point has a gold value (TBD: e.g., the price you paid for it, or the current level-up cost)
5. **Permadeath (D&D rule)** - if paying the tax would push any stat below zero, the character dies for good
6. **Respawn in town** - keep all equipment and inventory items (gold and gems stay with the corpse)

**What survives a normal death:**
- Equipment and inventory items
- Home storage (including any gems stored there)
- Lit bonfires and explored levels

**Restoring lost stats:**
- Lost stat points can be bought back at a bonfire
- (TBD: discount vs. buying them the first time? A discount softens a bad streak; full price keeps deaths painful)

**Permadeath (stats exhausted):**
- **Game Over** - the run ends
- **Lose everything** - all equipment, items, home storage, and character progress
- Start a completely new run from scratch

**Why this works:**
- Rarely an instant game over - a broke death costs stats, not the run
- But a string of broke deaths grinds your character down until it dies for real
- Starting stat values are a tuning lever: they set how many broke deaths a new character can absorb
- Leveling is still double-edged: more stats, but a bigger tax on every death

**Banking & Storage:**
- **Cannot bank gold** - all gold must be carried
- **No converting gold into gems** - there's no jeweler; wealth you carry is wealth at risk
- **Gems in home storage are the only banked wealth** - you have to find them and carry them home first
- **Home storage in town** - chest/stash in your home
  - Limited to **50-75 item slots** (exact number TBD)
  - Free to deposit and withdraw
  - Can store anything: artifacts, equipment, consumables, gems
  - Accessible anytime you're in town
- **Storage is per-run only** - completely wiped on permadeath
  - Does NOT protect against permadeath
  - Purely for inventory management within a single run
  - Useful for stashing artifacts you're not using yet, backup equipment, valuable gems before risky dives
- **Items have weight values** (for potential future weight-based mechanics)
  - Current storage limits by slot count, not weight
  - Weight may be used for carrying capacity or other mechanics later

**Strategic Implications:**
- Carrying gold is your buffer against stat loss, but carried gold is also what you lose on a failed corpse run
- Gems are at risk until you bring them home, then they're your only insurance: a stockpile at home lets you recover from a broke death
- The more you carry, the more you stand to lose: reaching a boss loaded with gold and gems is a real dilemma
- Recall is rare or costly, so every dive is also a search for the next bonfire
- **Leveling up is a double-edged sword**: stronger stats vs. a bigger death tax
- Equipment and artifacts don't raise the death tax, but progression gating keeps them from replacing leveling entirely
- **Late-game gold sinks create constant temptation**: vault key now, or keep enough gold to cover the tax?
- Black market ultra-rares are always optional but potentially game-changing
- Grinding shallow levels is slowed by the soft limit and capped by the hard caps (see Progression Gating)

---

## Future Features (Post-MVP)

### Saving and Loading

- **Approach**: Brogue-style, the seed plus the action log. Brogue's saves are recordings of
  every keystroke (`coderef/BrogueCE/src/brogue/Recordings.c`). State snapshots act as
  checkpoints so loading doesn't replay the whole game. The same log powers rewinding time
  (below). The random number generator is already pinned for this
  (`crates/soulband-core/src/rng.rs`).
- **To decide**:
  - what state a checkpoint holds: player, every stored level, inventory, kill log, quest and
    god state;
  - the serialization format (serde with RON, JSON, bincode, or a custom one);
  - one save or several slots, and where the files live;
  - what happens with a corrupted or missing save.
- **Menus**: File -> Save and File -> Load (placeholders in the menu bar today), and a title
  screen with New and Load instead of starting straight into a new game.

### Time Magic: Stop and Rewind

Two rare, powerful effects, from very rare items or top-tier spells.

**Stop time.** Everything except you freezes for a few turns. You can reposition, drink, flee or
line up attacks. D&D's Time Stop spell is the model: it lasts 1d4+1 turns and ends early if you
affect anyone else, so it is for escaping and setting up, not free kills. Soulband could copy
that rule or allow attacks at a cost.

**Rewind time.** Undo the last few turns: everything goes back to how it was, and you try again.
Used deliberately it is a "that was a mistake" button; as an item that triggers on death (an
hourglass that shatters) it is a way to avoid a death. It must stay rare or costly, because the
death tax and corpse runs are what make deaths matter.

Design choices:
- **The RNG rewinds too.** If you repeat exactly what you did, the same thing happens. To get a
  different outcome you have to play differently, so rewinding can't reroll bad luck. (The
  alternative, a fresh RNG after a rewind, invites rewinding until the dice are kind.)
- **How far back**: a fixed number of turns (for example 10), set by the item or the spell's
  power. Rewinding never crosses a level change, a bonfire rest or a save, which also keeps the
  history short.
- **Redo**: after rewinding, the undone turns can be replayed one at a time (handy for seeing
  exactly what went wrong) until you choose a different action. Choosing differently discards
  the redo history.
- **Limits**: charges, a long recharge, or the item crumbling after use. Possible extra costs:
  gold or carried gems, or a lingering "out of time" status.
- **Wizard mode**: unlimited undo and redo keys, which are also a debugging tool.

What the reference games do:
- None of the five has a rewind.
- NetHack's amulet of life saving is the classic one-time death save. When you would die: "But
  wait... Your medallion begins to glow! ... The medallion crumbles to dust!"
  (`NetHack/src/end.c:1084-1094`). It heals you instead of rewinding, and is used up.
- Crawl gives Felids extra lives: on death you lose a life and come back (`you.lives` and
  `pending_revival`, `crawl/crawl-ref/source/ouch.cc:1586-1594`).
- Brogue's saves and recordings are the seed plus every keystroke (`recordKeystroke`,
  `BrogueCE/src/brogue/Recordings.c:133`). Loading a game replays them. Playback can jump to a
  turn, but going backwards restarts and replays from the beginning ("there is no rewind, so start
  over at depth 1", `Recordings.c:727`). That is a rewind built from replay.
- Angband and Umoria have nothing like it.

Implementation (an undo/redo stack), three options:

1. **Snapshots**: copy the whole game state every turn into a ring buffer of the last N turns;
   rewinding swaps one back in. Simple, and a level is small (80x30 tiles plus its entities).
   `hecs::World` doesn't implement `Clone`, so snapshots would go through hecs's optional
   serialization (`column-serialize` / `row-serialize` features) or a copy of each component
   type (all Soulband components are `Clone`).
2. **Action log and replay** (Brogue's way): record the seed and every player action. To rewind
   k turns, rebuild the level from its start, or from the nearest checkpoint, and replay every
   action except the last k. The same log gives save files, replays and reproducible bug reports.
   It needs strict determinism, which is already a project rule: the same seed and actions must
   give the same game, and nothing random may depend on hash or query order.
3. **Inverse commands**: undo each change one by one. Fragile once actions have random and
   cascading effects (fire spreading, monsters reacting). Not recommended.

Recommended: the action log with checkpoints every few dozen turns. Snapshots bound the replay
cost, and the log is needed for saves anyway. Build the log with the turns spec. Its key test:
replaying a game's log from its seed reproduces the same state.

### Run Statistics

A record of everything that happened in a run, shown when you die, when the run ends for good,
when you win, and any time from a stats screen.

What to track (a starting list; more will come with each system):
- **Journey**: turns taken, real time played, deepest depth reached, levels visited, tiles
  walked, how much of each level you explored, bonfires lit, times rested.
- **Gold and loot**: gold collected and spent (levelling, shops, death tax), most gold carried
  at once, gems found and banked, gold lost on failed corpse runs, items found, artifacts found,
  items broken and repaired, items stolen from you and by you.
- **Combat**:
  - monsters killed by species, family and tag; uniques killed, with where and when
  - damage dealt, received and healed; biggest hit dealt and taken
  - kills per weapon; backstabs, disarms, staggers, knockbacks into hazards
- **Survival**: deaths, death tax paid in gold and in stats, corpse runs recovered and lost, near
  misses (dropping below 10% HP and living), potions drunk.
- **Magic**: spells cast by spell, prayers, scrolls read, wands zapped, times you stopped or
  rewound time.
- **Character**: feats and deeds unlocked, conducts kept (for example never used a shield).
- **Fun ones**:
  - favourite weapon (most kills) and nemesis (what killed you most)
  - deadliest level (most damage taken)
  - longest stretch without a fight
  - first kill, and what killed you

How to show it:
- **Death and win screens**: the summary plus a few highlights.
- **A stats screen**: from the character sheet at any time.
- **A text dump**, like Crawl's morgue file: written to disk on death and on a win, for sharing
  and for checking balance.
- **Lifetime totals across runs**: shown in the main menu, as Brogue does.
- **A timeline**: HP and gold over time, and the notable events, using turn numbers once turns
  exist.

What the reference games keep:
- Crawl's character dump ("morgue file") has kills by place, turns by place and counts of every
  action (`you.action_count`, `crawl/crawl-ref/source/player.h:406`; `_sdump_action_counts`,
  `_sdump_kills_by_place` and `_sdump_turns_by_place` in `chardump.cc`).
- NetHack lists "Vanquished creatures" on death (`list_vanquished`, `NetHack/src/insight.c:2790`)
  and writes a dump log (`dump_everything`, `src/end.c:545`).
- Brogue keeps lifetime stats across games: games, wins, win rate, deepest level, most gold,
  fewest turns to win, win streaks (`gameStats`, `BrogueCE/src/brogue/MainMenu.c:866-887`).
- Angband keeps a player history of notable events, such as uniques killed and artifacts found
  (`angband/src/player-history.h`), shown in the character dump.
- Umoria shows a tombstone on death (`umoria/src/game_death.cpp`).

How to build it:
- The kill log (`crates/soulband-core/src/kills.rs`) is the first piece.
- A run-statistics record sits next to it on the game state.
- Game events (a hit, a kill, gold picked up, a spell cast) update the counters. The message log,
  deeds and achievements can listen to the same events.
- Each system adds its own counters as it is built (the combat spec adds damage, the economy
  adds gold), so nothing has to be collected at the end.

### Interactive World Objects & Shrines (Crawl-inspired)

**Purpose**: Add risk/reward decisions and world interactivity beyond combat.

**Shrine Types**:

**Healing Shrines**
- Restore HP and/or mana when activated
- One-time use per shrine
- Common in dungeons
- Safe, predictable benefit

**Experience Shrines**
- Grant bonus experience or skill points
- Rare spawns
- Could require gold offering to activate
- High value, encourages exploration

**Blessing Shrines**
- Temporary buffs (increased stats, resistances, speed)
- Duration: 100-500 turns
- Stacks with other effects
- Risk: might attract nearby monsters when activated

**Curse Shrines**
- Negative effects (stat drain, bad status, spawn monsters)
- Look identical to blessing shrines until activated (unidentified)
- Can be identified with scroll/spell or by trial and error
- Knowledge persists: once identified, you know for rest of run

**Unidentified Shrines**
- Mixed bag: 50% positive, 50% negative
- Gambling on unknown effect
- Can be:
  - Major heal OR major curse
  - Gold reward OR gold drain
  - Artifact spawn OR dangerous monster spawn
- High risk, high reward
- Identification mechanics: scroll of identify, Intelligence-based check, or just activate and find out

**God Altars** (Crawl system - future consideration)
- Dedicate yourself to a god (one per run)
- Gain god-specific abilities and bonuses
- Requires worship actions (sacrifices, killing specific enemies)
- Gods can be angry if you displease them
- Major system - requires design doc

**Fountains**
- Drink for random effect
- Can be: healing, mana restore, stat boost, poison, confusion
- Limited uses (dry up after 2-5 drinks)
- Risky but tempting

**Gambling Shrines**
- Offer gold, receive random reward
- Reward scales with offering amount
- Can lose your gold for nothing
- Can win rare items or massive gold multiplier
- Tension with the death tax (spend the gold that would cover your next death for a potential gain?)

**Implementation Notes**:
- Shrines are world objects placed during level generation
- One-time use (mark as "depleted" after activation)
- Identification state tracked per shrine type
- Some shrines could have visible clues (decorative differences, auras)
- Could be theme-specific (healing shrines in temples, curse shrines in crypts)
- Wizard mode: spawn specific shrine types, reset shrine usage

**Placement**:
- In rooms (central feature)
- In alcoves off corridors
- In vaults (multiple shrines with themes)
- Rare: hidden behind secret doors

---

## Stretch Goals

Big ideas for much later, once the main game works.

### Themed Adventures

D&D-style campaigns layered on the dungeon: you pick (or stumble into) a journey with its own
levels, monsters, quests and ending.

- **Through the Hells and the Abyss**: descend the Nine Hells and the demon layers, bargaining
  with or killing the lords (Asmodeus, Baalzebub, Orcus, Demogorgon).
- **Invade the Heavens**: climb instead of descend, through the angel choirs, to face Michael.
- **A wilderness journey**: overland travel through forests, mountains and swamps, towns and
  roads, bandits and beasts, like an RPG road trip.
- **Conquer a world like an illithid**: play the villain: enslave minds, raise an army, take
  towns.
- Others: the Underdark, Ragnarok, the Odyssey home, the Labyrinth, the Lovecraft dreamlands.

Each adventure would need its own level types (`docs/levelgen.md`), themed areas
(`docs/biomes.md`), quests and final boss (`docs/quests.md`). Crawl's branches (the Abyss,
Pandemonium, the Hells) and NetHack's Gehennom and Planes are the nearest references.

## Open Questions

### Leveling & Death Tax Formulas
- **Confirmed**: Both leveling costs and the death tax use exponential scaling tied to character level
- What are the exact formulas?
  - Leveling cost formula? (inspired by Dark Souls curve)
  - Death tax formula? (should scale similarly to leveling costs)
- Should the death tax be a percentage of the current leveling cost, or an independent curve?
- Example target values needed:
  - Level 1-10: death tax range?
  - Level 20-30: death tax range?
  - Level 50+: death tax range?

### Death Tax & Stat Loss
- How is a stat point valued in gold? (price originally paid? current level-up cost?)
- Which stat pays the shortfall? Player's choice, random, or highest stat first?
- Does losing a stat point also lower character level? (That would lower the next death tax,
  making a broke-death spiral partly self-correcting)
- Do lost stats cost less to restore than buying them the first time?
- Starting stat values: how many broke deaths should a fresh character survive?

### Gems
- Gem sizes/values and how they scale with depth

### Return-to-Town Items
- Recall scroll, Darksign-style item, or both?
- How rare/expensive? Does the Darksign-style item forfeit gold only, or gold and gems?

### Level Conquest
- What conquers a level: kill count, miniboss, clearing an area, something else?
- Does conquest replace "deepest bonfire rested at" as the progress marker?

### Level Persistence & Reality Warp
- Reality Warp price and rarity
- Can Reality Warp target a level containing your corpse or a lit bonfire? What happens to them?
- Save file size and format once many levels persist

### Enchantment System
- **Confirmed**: Exponential cost scaling per enhancement level
- What is the exact cost formula?
  - Example: +1 costs 500g, +5 costs 5K, +10 costs 50K, +20 costs ???
- Is there a maximum enhancement level cap?
- Can items lose enhancement levels or break if they fail? (or always succeed?)
- Do different item types have different base costs?
- Can enchantments stack with inherent item properties?

### Meta-Progression
- Does anything unlock permanently across runs?
- Town upgrades?
- Shop inventory expansions?
- Recipe/crafting unlocks?
- Bestiary knowledge?

### Stats & Build System
- What is the exact stat list?
- Starting stats for a new character?
- Soft caps and hard caps on stats? (diminishing returns like Dark Souls?)
- Can you respec? If so, what's the cost?
- How does stat scaling work exactly on weapons?
  - Letter grades (S/A/B/C/D/E)?
  - Percentage bonuses?

### Enemy Stats & Combat
- **Confirmed**: Turn-based combat with speed/energy system, AC reduces damage with diminishing returns
- Do enemies have stats similar to the player?
- How do enemies scale as you go deeper in dungeons?
- Resistances and weaknesses based on enemy type?
- What is the exact AC damage reduction formula (diminishing returns curve)?

**Enemy Equipment (now part of the design):**
- Enemies wield and wear visible equipment that explains their stats ("orc wearing mithril
  shirt" telegraphs high AC), carry an inventory you can steal from, and drop their gear
- Built so far: monster gear, inventories and bodies built from parts (`docs/monsters.md`); disarm, steal and
  gear damage come later (`docs/interactions.md`)

**Future Consideration - Multi-Tile Targeting (not MVP):**
- For multi-tile entities, allow targeting specific tiles (regions) of the creature
- **Head/upper tile targeting**:
  - Higher damage multiplier
  - Lower hit chance
  - Possible status effects (stun, blind)
- **Body/lower tile targeting**:
  - More reliable hit chance
  - Lower damage (more armor)
  - Possible movement-impairing effects if damaged
- **Tactical depth**:
  - Risk/reward decision: reliable hits vs. high damage
  - Positional advantages (elevation) could affect targeting
  - Different weapon types might favor different targeting styles
- **Implementation considerations**:
  - Could be as simple as hit chance/damage modifiers per tile
  - Or as complex as per-tile health and armor values
  - Start simple, expand if it proves fun

**Future Consideration - Environmental Interactions (not MVP):**
Inspired by Brogue's emergent environmental gameplay:
- **Fire mechanics**:
  - Fire spreads through flammable terrain (grass, foliage, wooden structures)
  - Burns creatures standing in it (damage over time)
  - Creates smoke/obscurement
  - Fire spells and attacks can ignite terrain
  - Water extinguishes fire
- **Terrain transformation**:
  - Lava can be cooled (ice spells, water) to create walkable ground
  - Water can be frozen (ice spells) to create temporary walkable bridges
  - Ice can be melted back into water
  - Temporary bridges/platforms that may expire after time
- **Water terrain**:
  - Deep water is impassable without swimming/levitation
  - Shallow water slows movement
  - Fish or aquatic creatures inhabit water
  - Electric damage spreads through water (chain effects)
  - Can extinguish burning terrain or creatures
  - Can be frozen into walkable ice bridges
- **Gas/vapor clouds**:
  - Poison gas clouds deal damage and obscure vision
  - Flammable gases can be ignited for explosions
  - Clouds dissipate over time or blown by wind
  - Can be created by spells, items, or environment
- **Chasms and pits**:
  - **Falling into a chasm transports you to the next dungeon level** (forced descent)
  - Creates risk: unplanned descent may skip loot/bonfires
  - Can push/knock enemies into them (instant kill/removal)
  - Some creatures can fly over them
  - Bridges can be created or destroyed
  - Strategic implications: escape route vs. accidental descent
- **Tactical implications**:
  - Environmental damage affects both player and enemies
  - Creates emergent tactics (lure enemies into water, then zap with lightning)
  - Terrain can be weaponized (ignite grass between you and pursuing enemies)
  - Risk of friendly fire from environmental effects
  - Adds positioning strategy beyond simple melee range
- **Implementation note**: Start with basic floor/wall tiles, add environmental layers later

### Status Effects System
- **Confirmed**: Buildup system with proc effects (bleed, poison, rot, frost, burn)
- What are the exact buildup thresholds for each enemy type?
- How much does buildup decay over time?
- Can enemies apply status effects to the player?
- Are some enemies immune to certain status effects?
  - Undead immune to bleed/poison?
  - Fire creatures immune to burn?
- How does status buildup scale with weapon speed?
- Exact proc effects and damage values for each status?

### Progression Balance
- How to balance random loot variance with stat-based progression?
- Prevent overpowered RNG combinations?
- Ensure minimum viability (no unwinnable situations)?
- How to prevent stat-checking (where you just need X stat to win)?

---

## Debug/Wizard Mode

**Purpose**: Enable rapid testing and iteration without playing through the full game.

**Activation**: The `--wizard` / `-W` command-line flag (independent of the build profile). Wizard
mode currently shows the tile grid overlay and enables F5 (regenerate level). A config setting or
in-game toggle may come later.

**Core Debug Commands**:

**Level & World Manipulation:**
- `wizard_goto_depth <N>` - Jump to specific dungeon depth
- `wizard_regen_level` - Regenerate current dungeon level with new layout
- `wizard_reveal_map` - Reveal entire current level map
- `wizard_spawn_bonfire` - Place bonfire at current location or cursor
- `wizard_spawn_stairs` - Place up/down stairs
- `wizard_spawn_room <type>` - Generate specific room type (vault, monster pit, etc.)

**Entity Spawning:**
- `wizard_spawn_monster <name/id> [count]` - Spawn specific monster(s) at cursor
- `wizard_spawn_monster_random <depth>` - Spawn random monster for given depth
- `wizard_kill_monsters` - Kill all monsters on current level
- `wizard_kill_target` - Kill monster under cursor

**Item & Loot:**
- `wizard_spawn_item <name/id>` - Spawn specific item at cursor
- `wizard_spawn_artifact <name/id>` - Spawn specific artifact
- `wizard_spawn_gem <value>` - Spawn gem worth X gold
- `wizard_identify_all` - Identify all items in inventory
- `wizard_max_inventory` - Fill inventory with useful items

**Player Modification:**
- `wizard_give_gold <amount>` - Add gold to player
- `wizard_set_stat <stat> <value>` - Set specific stat (STR, DEX, INT, etc.)
- `wizard_set_level <N>` - Set player level
- `wizard_set_speed <N>` - Modify player speed stat
- `wizard_heal_full` - Restore full HP and mana
- `wizard_kill_player` - Instantly kill the player (test death mechanics)
- `wizard_set_death_tax <amount>` - Override the death tax (test gold vs. stat payment)
- `wizard_set_progress_depth <N>` - Set the progress marker (test hard caps)
- `wizard_toggle_immortal` - Toggle invulnerability

**Status Effects & Combat:**
- `wizard_apply_status <status> [target]` - Apply status effect to player or target
- `wizard_clear_status` - Clear all status effects from player
- `wizard_set_hp <amount>` - Set player HP to specific value
- `wizard_set_mana <amount>` - Set player mana to specific value

**Equipment & Build Testing:**
- `wizard_spawn_weapon <type> [+enhancement]` - Generate weapon with specific enhancement level
- `wizard_spawn_armor <type> [+enhancement]` - Generate armor piece
- `wizard_give_spell <name>` - Learn specific spell/prayer
- `wizard_respec` - Free stat respec

**Visualization & Diagnostics:**
- `wizard_show_pathfinding` - Visualize monster pathfinding on screen
- `wizard_show_ai_state` - Display AI state for all monsters
- `wizard_show_fov` - Show field-of-view calculations
- `wizard_log_combat` - Enable detailed combat calculation logging
- `wizard_show_stats` - Display detailed stats panel
- `wizard_show_spawns` - Highlight valid spawn locations for entities

**Game Speed & Time:**
- `wizard_set_gamespeed <multiplier>` - Speed up or slow down game time
- `wizard_step_turn` - Advance exactly one game turn (for precise testing)
- `wizard_pause_ai` - Freeze all monster AI

**Corpse Run & Death Testing:**
- `wizard_spawn_corpse <gold>` - Place test corpse with specific gold amount
- `wizard_force_death` - Trigger death sequence with current gold
- `wizard_drain_stats` - Drop all stats to the edge of permadeath (test the D&D rule)
- `wizard_clear_corpse` - Remove existing corpse
- `wizard_goto_last_bonfire` - Teleport to last rested bonfire

**Teleportation:**
- `wizard_teleport <x> <y>` - Teleport to specific coordinates
- `wizard_teleport_cursor` - Teleport to cursor location
- `wizard_goto_town` - Return to town

**Implementation Notes:**
- Commands can be accessed via:
  - Console/command line interface (press `:` or similar)
  - Quick-access menu (press `?` in wizard mode)
  - Keybindings for frequently used commands
- All commands should be clearly marked as debug/wizard mode in UI
- Consider logging all wizard commands to a debug log file
- Wizard mode should be disabled in release builds or gated behind flag
- Some commands might have shortened aliases (e.g., `wiz_goto`, `wiz_spawn`)

**Safety & Best Practices:**
- Wizard mode saves should be clearly marked (separate save slot?)
- Option to disable wizard mode saves from counting toward achievements (if meta-progression exists)
- Clear visual indicator when wizard mode is active (colored border, status text)

---

## Content Configuration & Implementation Approach

### Data-Driven Design (inspired by Angband)

**Philosophy**: All game content should be configurable via text files (TOML, compiled into the
game; YAML was dropped because `serde_yaml` is deprecated).

**Data files**:
- Monsters and items exist: `assets/data/monsters/<family>.toml` and
  `assets/data/items/*.toml`. See `docs/monsters.md` for the format and rules.
- Planned:
  - `artifacts` - Unique items with fixed properties
  - `item_templates` - Weapon/armor types, base stats, possible properties, scaling
  - `vaults` - ASCII art vault layouts with treasure/monster markers
  - `monster_pits` - Themed encounter definitions (orc pits, dragon nests, etc.)
  - `room_templates` - Standard dungeon room patterns
  - `spells` - Sorceries (INT-based) with costs, effects, requirements
  - `prayers` - Miracles (FTH-based) with costs, effects, requirements
  - `status_effects` - Buildup rates, proc effects, durations
  - `dungeon_profiles` - Per-depth generation settings (room frequency, vault probability, etc.)

**ASCII Art Template Format** (Angband-inspired):
- Visual layouts embedded in TOML files
- Rich symbol legend for dungeon features:
  - `#` = wall, `.` = floor, `+` = door (secret or normal)
  - `$` = gold/treasure, `&` = treasure or trap
  - `^` = trap, `:` = rubble, `` ` `` = lava, `/` = water
  - Numbers `0-9` = monster/loot markers with depth scaling
    - `1` = standard depth monster/item
    - `5` = 7 levels out-of-depth (OOD) treasure
    - `8` = 40 levels OOD monster + 20 levels OOD treasure (ultra rare)
  - Letters `a-z`, `A-Z` = specific monster types by symbol
- Metadata per template: `name`, `type`, `min_depth`, `max_depth`, `rarity`, `spawn_frequency` (0.0-1.0)
- Rotation/mirroring: Templates can be randomly transformed for variety

**Benefits**:
- Content addition without code changes
- Rapid balance iteration
- Community modding support
- Clear separation of data and logic
- Easy testing with wizard mode

**Implementation Priority**: Design content systems to load from config files from the start.

---

### Level Generation Implementation (Angband + Brogue Hybrid)

**Core Algorithm** (Angband approach):
1. Place rooms of various sizes
2. Connect rooms with corridors
3. Place special rooms (vaults, pits)
4. Add features (doors, stairs, bonfires)
5. Spawn monsters and loot

**Corridor Generation** (Brogue-inspired organic feel):
- Not just straight lines or L-shapes
- **Width variation**: 1-2 tiles wide, occasionally 3
- **Twists and turns**: Meandering paths using noise/randomness
- **Occasional features**:
  - Wider junctions where multiple corridors meet
  - Small alcoves (dead-ends, hiding spots)
  - Irregular shapes (less "grid-aligned" feel)
- **Algorithm considerations**:
  - Use pathfinding but add controlled randomness
  - Avoid perfect Manhattan distance paths
  - Add slight curves and bends
  - Occasionally branch corridors before reaching destination

**Special Room Placement**:
- Load vault/pit templates from the `vaults` and `monster_pits` data files
- Filter by depth: `min_depth <= current_depth <= max_depth`
- Roll for spawn using `spawn_frequency` (0.0 = never, 1.0 = always)
- Apply rarity weighting for multiple valid templates
- Ensure spacing between special rooms
- Guarantee accessibility from main dungeon path

---

### Environmental Systems (Future/Non-MVP - Brogue-inspired)

**Purpose**: Add emergent tactical depth and environmental storytelling.

**Fire & Spreading** (inspired by Brogue):
- Fire spreads through flammable terrain (grass, wooden structures, carpets)
- Burns creatures standing in fire (damage over time)
- Creates smoke/obscurement (blocks vision)
- Fire spells and attacks can ignite terrain
- Water extinguishes fire
- **Tactical use**: Weaponize environment, block enemy paths, create diversions

**Flooding & Water Systems**:
- Flood-fill algorithms for water spreading
- Deep water is impassable without swimming/levitation
- Shallow water slows movement
- Electric damage spreads through water (chain effects)
- Water can extinguish burning terrain/creatures
- Ice spells freeze water into walkable bridges (temporary)
- **Reference**: See `BrogueCE/src/brogue/Architect.c` for flood-fill implementation

**Gas & Vapor Clouds**:
- Poison gas clouds: damage over time, obscure vision
- Flammable gases: can be ignited for explosions
- Clouds dissipate over time or with wind effects
- Created by spells, items, traps, or environmental sources
- **Visibility**: Gases should be clearly visible (animated sprites, particles)

**Terrain Transformation**:
- Lava -> solid ground (via ice/water cooling)
- Water -> ice bridges (via frost spells)
- Ice -> water (via fire/heat)
- Walls -> rubble (via monster frenzy or destruction spells)
- **Temporary effects**: Bridges/platforms may expire after time or turns

**Chasms & Vertical Traversal**:
- Falling into chasm = forced descent to next level
- Risk: unplanned descent, skip loot/bonfires
- Push/knock enemies into chasms (instant kill)
- Flying creatures can pass over chasms
- Bridges can be created or destroyed

**Tactical Implications**:
- Environmental damage affects player AND enemies (no friendly fire immunity)
- Emergent combos: Wet + lightning, fire spreading to cut off pursuit
- Positioning matters beyond melee range
- Risk of backfire (your fire spreads to you, your explosion hits you)

**Implementation Notes**:
- Start with basic floor/wall tiles (MVP)
- Add environmental layers incrementally post-MVP
- Use cellular automata for spreading effects (fire, water, gas)
- Requires per-tile state tracking (burning, wet, frozen, etc.)
- Animation system for visible spreading (important for player feedback)
- **Reference implementations**: 
  - Brogue's `Architect.c` for organic generation and flooding
  - Brogue's fire/gas spreading mechanics

### Lighting & Living Colour (Future/Non-MVP - Brogue-inspired)

**Goal**: The dungeon should look like Brogue's: torches and glowing fungus cast coloured light
that falls off with distance, dark corners are actually dark, every wall and floor cell has a
slightly different shade so stone looks like stone, and water shimmers.

**How Brogue does it** (reference for when we build this):
- **Every cell has a background colour and a foreground glyph colour.** The SDL renderer paints
  all backgrounds first, then the glyphs on top (`BrogueCE/src/platform/tiles.c`,
  `updateScreen`). A wall is a near-black `#` on a lit stone background (`tileCatalog` in
  `BrogueCE/src/brogue/Globals.c`).
- **Colours are recipes, not fixed values.** A Brogue `color` (`Rogue.h`) is a base RGB plus a
  random range per channel, a shared random range, and a `colorDances` flag. Each cell keeps its
  own stored random values, so its shade is stable from frame to frame
  (`bakeTerrainColors`, `IO.c`).
- **Shimmer**: cells whose colours "dance" (water, lava, some fungus) have a share of their stored
  random values re-rolled every so often (`shuffleTerrainColors`, `IO.c`), and are redrawn. That
  small, constant colour noise is the shimmer.
- **Lighting**: every turn, `updateLighting` (`Light.c`) clears a per-cell RGB light buffer, then
  adds light from glowing terrain, from creatures that carry light, and from the player's own
  light (`paintLight`, limited to what the source can see, fading with distance). When a cell is
  drawn, its colours are multiplied by the light there (`colorMultiplierFromDungeonLight`).
- **Depth tint**: some base colours (walls, floors, water) blend from a "shallow" to a "deep"
  version as the player descends (`dynamicColorsBounds` in `Globals.c`, applied in
  `RogueMain.c`).
- **Cosmetic randomness doesn't touch the game RNG** (`assureCosmeticRNG`), so shimmer and colour
  variation never change what happens in the game.

**Groundwork to lay early** (so lighting and shimmer slot in later without a rewrite):
1. **Cell backgrounds now.** Give each tile a background colour as well as a glyph colour, and
   draw in two passes: all backgrounds, then all glyphs. This alone also fixes the gaps between
   ASCII `#` walls. In tile mode the tile image covers the cell, and light becomes a tint on the
   tile (macroquad's `draw_texture_ex` colour parameter multiplies, like Brogue's
   `SDL_SetTextureColorMod`).
2. **Describe appearance as data**, not as hard-coded colours in the renderer: per terrain type a
   glyph, a foreground and background colour, the colour variation, and whether it shimmers. It
   belongs in the core crate, next to the terrain definitions, so it can later move into data
   files with the rest of the content.
3. **One function decides how a cell looks.** Something like `cell_appearance(level, pos)` in the
   core returns the glyph and final colours after variation and lighting. The renderer only
   paints what it's told. That keeps the colour maths testable without a window, and means
   lighting is added in one place.
4. **Colour maths with headroom.** Lighting multiplies and adds colours, and bright lights push
   past 100% (Brogue's iron door colour is 500 on a 0-100 scale). Do the maths in `f32` (or a wide
   integer) and convert to 8-bit RGB only when drawing.
5. **A separate cosmetic RNG.** Per-cell shades and shimmer must use their own RNG, never the game
   RNG, so `--seed` runs stay reproducible no matter how long the player watches the water.
6. **Store per-cell cosmetic values on the level**, generated once with the level (Brogue's
   per-cell random values), so a wall's shade doesn't flicker unless it's meant to.

---

## Design Philosophy
- **Tactical combat** - every encounter matters
- **Risk vs. reward** - push deeper or return to safety?
- **Gold as dual currency** - simultaneously your progression path and your lifeline
- **Every death has a cost** - pay the death tax in gold, or pay it in stats
- **Exponential consequences** - leveling up makes you stronger but raises the death tax
- **No grinding your way to power** - soft limits slow shallow farming, depth-based hard caps stop it
- **Classless freedom** - your build emerges organically from stat choices and equipment found
- **Stat requirements create specialization** - can't use everything, must commit to a build
- **Vulnerable corpse runs** - the most dangerous moment is right after death
- **Resource scarcity** - potions and rests are precious
- **Build variety** - stats, equipment, and artifacts create unique playstyles
- **Spending vs. hoarding tension** - every purchase decision affects your safety net
- **Learning through death** - knowledge persists even if progress doesn't
- **Few, hard, varied monsters** - fight ten wildly different, dangerous monsters, not ten
  thousand trivial ones (see below)

### Few, hard, varied monsters

In Angband you fight thousands of monsters that die to a held-down attack key. Soulband wants the
opposite: a level holds a handful of monsters, and each one asks for a different answer.

- Variety over volume. The roster (`docs/roster.md`) pulls in every Angband monster from 3.0 to
  4.2, but near-identical colour swaps collapse into one distinct rung of a family, a pack, or a
  unique. Many kinds, few copies.
- Hard can be a pack. A pack of shard hounds all breathing at once is a deadly fight even though
  each hound is weak. A mixed pack, with fire, cold, light, dark, shard and nexus hounds together,
  is harder still: no single resistance covers it. Packs are built by the placement and hordes
  step in `docs/todo.md`.
- Dragon variety is a feature. Law, chaos, balance, ethereal, the great wyrms: each breath is a
  different problem to prepare for.
- Holding a key down should never be a safe way to fight. If fights are short, each monster turn
  has to hurt (as in Brogue); if they are long, the monster has to make you change plans mid-fight
  (as with Angband's uniques). Which one applies, and the numbers, are settled in the combat step
  of `docs/todo.md`; the current targets are in `crates/soulband-core/src/balance.rs`.
