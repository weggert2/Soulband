# Quests, alignment and gods

Ideas for the alignment, gods, NPC and quest specs (see the roadmap in `docs/todo.md`). Paths are
relative to `coderef/`. The kill log in `docs/monsters.md` is the first piece; it exists so these
checks have data from the first kill.

## Quest ideas

- **The Cat King.** A cat lord NPC deep in the dungeon. If you have never killed a cat, he rewards
  you; otherwise he fights you as a boss. This is ADOM's Cat Lord as remembered; ADOM is closed
  source and its wiki couldn't be fetched, so the details are unverified. Soulband's check: the
  kill log's count of kills with the `feline` tag. Open question: do ally kills count? (Probably
  yes for "your" side, but the kill log keeps them separate so either rule works.) The same
  pattern fits other "you never harmed X" tests: a dryad who remembers burned trees, a dwarf king
  who checks for dead dwarves.
- **Rescue.** Free a captive (Brogue: "X is being held captive", the "Free the captive?" prompt,
  `BrogueCE/src/brogue/Movement.c:957`, `freeCaptive` 513-545), or a lost companion (ADOM's puppy
  quest, unverified). Brogue's captive vault variants: two allies in chains, a kennel where you
  pick one or two cages, and a vampire lair where the captives are fodder
  (`src/variants/GlobalsBrogue.c:239-259`).
- **Sacrifice altar.** Lure a marked monster from elsewhere on the level onto the altar to open the
  reward (Brogue `GlobalsBrogue.c:486`, "Bring to me the marked sacrifice!"). A one-level
  mini-quest that uses movement and luring rather than killing.
- **Worthiness gates.** A quest giver who sends you away until you are ready: NetHack's quest needs
  experience level 14 and an alignment record of at least 20 (`NetHack/include/quest.h:43,45`).
  Too low and you are sent back and may return; change alignment at an altar and you are banished
  for good (`src/quest.c:153-175, 318-356`).
- **Timed areas.** A portal that closes after a few hundred turns, with sounds that tell you how
  long is left (Crawl's bazaar, sewer and ossuary, `dat/dlua/lm_timed.lua:12-28`,
  `dat/des/portals/sewer.des:28-48`). With carried gold at risk, a timed side area is a real
  gamble.
- **Toll areas.** Pay once to enter a treasure room (Crawl's Trove, `dat/des/portals/trove.des`).
  A gold sink that competes with the death tax.
- **Hidden optional areas.** NetHack's Fort Ludios (reached through a hidden portal in a vault,
  `dat/knox.lua`); Brogue's secret rooms.
- **Rule-bound puzzle levels.** Sokoban: break the rules and you lose luck (`src/trap.c:7080`).
- **Boss hunts tied to alignment.** Killing an archangel (Michael, Gabriel) costs lawful standing
  and pleases chaotic gods; killing a demon lord (Asmodeus, Baalzebub) does the reverse. Crawl
  ties this to the victim's holiness (`god-conduct.cc:551-566`).
- **The Engineer on your side, and Factorio quests (to design).** Some way for the Factorio
  Engineer (`assets/data/monsters/engineer.toml`) to become your ally instead of an enemy, and a
  line of Factorio-themed quests. Not designed yet.

## The final boss

The last level (depth 50) holds one final boss, alone. Which one should depend on how you
played:

- a good (lawful) character faces **Lucifer**, the fallen morning star;
- an evil (chaotic) character faces **Gabriel** (or Michael), heaven's champion;
- certain quest lines lead to other ends: a pact with Asmodeus, freeing Fenrir, siding with
  Ungoliant, and so on;
- Morgoth for everyone else, or as the default.

The choice locks in at some point (an alignment threshold, a quest choice, entering a level),
and from then on the chosen boss waits on depth 50. The final level is built for that boss
(Morgoth's citadel, Lucifer's hall in hell, the gate of heaven; see `docs/levelgen.md`).

For now the data has exactly one final boss, Morgoth, as a placeholder (`final_boss = true` in
`assets/data/monsters/morgoth.toml`). Making it a choice needs:

- several uniques marked as final-boss candidates;
- a small "endings" data file listing each candidate and the condition that picks it
  (alignment range, quest done);
- a decision on candidates who also appear earlier: Gabriel is a normal unique on depths
  41-45. Either a chosen final boss stops appearing earlier, or the earlier fight is a
  foreshadowing one where he leaves before dying;
- a change to the current data rule ("only the final boss can appear on depth 50") to "only
  final-boss candidates can".

## Alignment

NetHack's alignment record is the model (`src/attrib.c:1298-1316`):

- A signed record that moves with your actions. Kills change it (`src/mon.c:3690-3725`): your quest
  leader wipes it out and angers your god badly, a quest nemesis raises it, your pet costs 15 ("You
  hear the rumble of distant thunder..."), a peaceful costs 5, and every kill also adds the
  victim's alignment value (cross-aligned hostiles are worth a lot, `src/makemon.c` `set_malign`).
- The record is capped at `10 + turns / 200`, so the cap grows with play time; you can't bank a
  huge surplus early.
- A separate *abuse* counter only goes up. It draws punishing monsters (NetHack's Furies). Good
  deeds don't erase a history of bad ones.
- Luck is a separate stat. "You murderer!" (killing a peaceful human or elf when not chaotic):
  telepathy lost, Luck -2; killing a same-aligned unicorn: Luck -5 (`src/mon.c:3670-3685`).

Soulband species already carry a signed `alignment` (`docs/monsters.md`).

## Heroes, villains and quest givers

Every mythology in `docs/roster.md` has heroes (positive alignment, `hero` tag) as well as
villains. Which side is the enemy depends on the player: a good character fights Sauron with
Aragorn's help, an evil one can kill Gandalf, Legolas and the hobbits.

### What the reference games do

- NetHack: attitude comes from alignment, decided when the monster is made (`peace_minded`,
  `src/makemon.c:2268-2306`). In order: always-peaceful and always-hostile flags; your quest
  leader and guardians are peaceful and your nemesis hostile; races your race likes are
  peaceful and races it hates are hostile (`include/mondata.h:118-119`); then a monster whose
  alignment sign differs from yours is hostile. Minions of your god turn hostile once your
  record goes below 0, and even a co-aligned monster has a chance of being hostile, higher if
  you have strayed or it is only weakly aligned. Each role has its own quest leader and
  nemesis, and the leader tests your alignment record before giving the quest.
- Crawl: no alignment. Attitude comes from your god: Beogh's orcs join you
  (`beogh_follower_convert`, `attitude-change.cc:76`), Jiyva's slimes and Fedhas's plants turn
  neutral (`slime_convert`, 117; `_fedhas_neutralise_plant`, 246).
- Brogue: everything is hostile except captives you free and allies you make; no alignment and no
  quest givers.
- Angband and Umoria: every monster is hostile. The only "quests" are killing one fixed boss
  (Angband: Sauron then Morgoth, `lib/gamedata/quest.txt`; Umoria: the Balrog, the `CM_WIN` flag
  in `src/monster.cpp:1462`).

Soulband takes NetHack's idea (your alignment decides who is a friend) and Crawl's (a faction
can join you), but not NetHack's "every monster by sign" rule: most of the dungeon is evil
(orcs, goblins, bandits, undead), so that rule would leave an evil character with a mostly
peaceful dungeon.

### Attitude

- **Heroes** are peaceful to good characters (some become allies or quest givers) and hostile
  to evil ones. A neutral character finds them wary: peaceful, but they won't help, and they
  turn on you if you attack anyone peaceful in front of them.
- **Villains** stay hostile to everyone by default. An evil character makes some of them
  peaceful only through a pact with a quest giver: after joining Saruman, the Uruk-hai on later
  levels are peaceful (like Crawl's Beogh, but earned by a quest rather than by worship).
- Attitude is decided when the monster is placed, as in NetHack, and changes only through
  events (you attack it, break a pact, kill its ally). Switching alignment doesn't flip monsters
  that already exist.
- **Killing a peaceful** costs alignment (NetHack: -5) and luck for murder ("You murderer!":
  telepathy lost, Luck -2; see "Alignment" above). Killing your own quest giver is the worst
  act: the quest line closes and your patron's side becomes hostile.

Open question: should evil characters get as many peacefuls as good ones? With the rule above,
good characters gain about 80 hero uniques as friends, while evil characters gain the same
heroes as extra kills (experience and gear: Anduril, Glamdring, the mithril shirt). That seems a
fair trade, but it needs testing once combat exists.

### Quest givers by alignment

The quest giver (patron) depends on your alignment. Each patron offers quests along the
pairings in `docs/roster.md` ("Heroes and villains"), so every pairing works from both sides:
help Van Helsing kill Dracula, or bring Dracula Van Helsing's stakes.

| Alignment | Patrons | Example quests |
|---|---|---|
| good | Van Helsing, Elrond, Gandalf, Galadriel, Michael | kill the Witch-king; destroy Dracula's coffins; free a captive hero |
| evil | Saruman, the Mouth of Sauron, Lilith, Nyarlathotep, Asmodeus | kill Gandalf the Grey; bring Frodo's Ring; corrupt Boromir |
| neutral | Tom Bombadil, Nostradamus, Sun Wukong, Mordenkainen | fetch or steal for them; keep the balance by killing whoever is winning |

- Patrons are listed in order of depth, and a run moves from one to the next (Van Helsing at
  30-34 comes long before Michael at 46-49). The early levels need shallow patrons too: Bilbo,
  Beorn or Radagast for good characters, Bill Ferny or Wormtongue for evil ones.
- A patron could also live in the town hub (`docs/design.md`), like NetHack's quest leader in
  the quest home level, and send you down to the dungeon's pairs.
- Worthiness gates apply (see "Quest ideas"): Gandalf won't talk to a character with a low
  record. The last patron of a line decides the final boss (see "The final boss").

### Uniques that come back

Gandalf the Grey returns as Gandalf the White after he dies: in the roster the White can only
appear once the Grey is dead. If an evil character kills the Grey, the White hunts them later;
if a balrog kills him (paired monsters fight when they meet), the White returns as an ally for
a good character. Joan of Arc follows the same rule: burned, she returns holy.

### Data this needs

- A `hero` tag in the `Tag` enum (the roster uses it already), and heroes in the data files.
- A `quest_giver` flag on uniques, with the alignment range that may take their quests.
- A `returns_as` link from one unique to another (Gandalf the Grey -> Gandalf the White), and
  placement that only allows the second once the first is dead (the kill log has this now).
- The player's alignment record (see "Alignment") and an attitude rule at placement.
- Pacts per faction (family or tag) and per patron, saved with the game.
- An attitude per monster (hostile, peaceful, ally), with the kill log splitting kills of
  peacefuls from kills of hostiles.

## Gods

Crawl has the cleanest system (`crawl/crawl-ref/source/god-conduct.cc`):

- Each god has a table of *conducts* it likes (`divine_likes`, 681-950) and dislikes
  (`divine_peeves`, 260-420): killing holy beings, using evil magic, attacking allies, casting
  spells (Trog), hasting yourself (Cheibriados), attacking non-hostile orcs (Beogh, a per-monster
  genus check).
- `did_god_conduct(thing, level, known, victim)` (1003): the `known` flag means a god forgives an
  act you didn't know was wrong, once ("forgives your inadvertent evil act, just this once").
- Piety and penance (`religion.cc`), gifts, and themed wrath per god (`god-wrath.cc:1750`
  `divine_retribution`).
- Per-god player state: penance, worshipped, gift counts, max piety, one-time abilities
  (`player.h:284-309`).

NetHack adds prayer and sacrifice (`src/pray.c`):

- Prayer fixes your worst trouble if your god is pleased and the prayer timeout has run down (under
  200 in major trouble, under 100 in minor, 0 otherwise; `can_pray` 2124-2160). A Souls-style
  emergency button on a hidden cooldown.
- Crowning at a high record gives a powerful gift (`gcrownu` 805).
- Sacrificing corpses on altars lowers the timeout and can grant artifacts (`dosacrifice` 1854).
- Converting at a cross-aligned altar is permanent and closes the quest.

Brogue has no gods but has *feats*, flags cleared when broken: Paladin, "never attacked an unaware
or fleeing creature" (`src/brogue/Combat.c:358-365`). NetHack counts each break of a conduct
(vegan, pacifist, illiterate, ...) rather than storing yes/no (`include/you.h:147-166`).

`docs/design.md` already plans god altars ("God Altars (Crawl system)"); this is the material for
that design doc.

## What the player record must eventually hold

So these checks are possible, the game must record:

1. Kills per species, split by killer (player, ally, other). Done: the kill log.
2. Each unique alive or dead, with the depth and killer of its death. Done: the kill log.
3. Kills per tag (feline, holy, orc, ...). Done: computed from the kill log.
4. Harm short of killing: attacked a peaceful, an ally, an unaware or fleeing monster; whether you
   knew (Crawl's `known`).
5. Conduct counters that count every break, plus achievements and an event log.
6. Alignment record, its growing cap, the abuse counter, and luck.
7. Per-god state: piety, max piety, penance, worshipped, gifts, abilities used.
8. Quest and area state: met the leader, times refused, expelled, completed, timed portals seen or
   expired; your patrons, and pacts made and broken (see "Heroes, villains and quest givers").
9. Each monster's attitude (hostile, peaceful, ally), and kills of peacefuls kept apart from
   kills of hostiles.
10. Turn numbers on all of the above, once turns exist.

## Mythology roster

The full list of candidate monsters, gods' servants and bosses (Tolkien, D&D, Norse, Egyptian,
Abrahamic, Asian, American, Greek, Wonderland and more) is in `docs/roster.md`. Notes that matter
here:

- Old Angband (3.0.7, `git -C coderef/angband show c903bab9a:lib/edit/monster.txt`) had angels
  (Angel 26, Archangel 34, Cherub 39, Seraph 45, Uriel 61, Azriel 62, Gabriel 64), D&D demons
  (vrock, hezrou, marilith, pit fiend) and titans (Atlas, Kronos). Commit `7cef0aa79` (2011) turned
  the angels into Maiar. There was no Michael; Soulband adds him.
- NetHack's demon lords and princes: Juiblex, Yeenoghu, Orcus, Geryon, Dispater, Baalzebub,
  Asmodeus (`NetHack/include/monsters.h:3055-3120`), plus Medusa, Vlad the Impaler and the Riders.
- Tiamat is in none of the five; she comes from Babylonian myth and D&D.
