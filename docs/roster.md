# Monster roster (candidates)

A big list of monsters to pick from. Entries marked `[in data]` are in the game's data
(`assets/data/monsters/`); the rest are candidates to browse, argue about, and turn into data
family by family. How monsters work
is in `docs/monsters.md`.

## How to read the tables

| Column | Meaning |
|---|---|
| Name | `[in data]` = in the game's data now; `(cut?)` = near-duplicate filler, probably not worth it |
| Kind | `tier (family)` = one rung of a family ladder; `regular` = a species on its own; `unique` = a named individual (never respawns) |
| Depth | Soulband levels, 1 to 50 |
| Body | body shorthand or parts; `(new)` means it needs a part kind that doesn't exist yet |
| Tags | categories gods, quests and slaying weapons will key off |
| Align | signed alignment: negative = chaotic (villains), positive = lawful (heroes), size = how much it matters (about -20 to +20) |
| Trick | the one thing that makes it play differently (`docs/interactions.md`) |
| Source | where it comes from; `Angband dN` = current Angband depth N, `Angband 3.0 dN` = old Angband (`git -C coderef/angband show c903bab9a:lib/edit/monster.txt`), `myth` = mythology or folklore |

Depth rule of thumb: Angband is 100 levels deep and Soulband 50, so an Angband monster at depth N
goes to about N/2 here.

The last level, depth 50, belongs to the final boss alone (Morgoth for now; later chosen by
the player's alignment and quests, see `docs/quests.md`). In the game's data no other unique may
reach depth 50; candidates below that still list 49-50 or 50 are final-boss candidates
(Lucifer, Sauron, Cthulhu, ...).

Goals for the roster, from the design discussion:

- Brogue feel: every fight should mean something. Fewer, more distinct monsters; Angband has a lot
  of near-identical trash (three colours of the same worm, ten kinds of kobold).
- At least one unique per level; the table at the end checks that.
- Regular monsters respawn when a level is repopulated; uniques stay dead.
- Families with tier ladders (like dragon ages) rather than unrelated look-alikes.

## Bodies the roster needs

Bodies are counts of parts (`docs/monsters.md`, "Bodies"), so most shapes the roster needs are
already tables of counts: a dragon is a quadruped with `wings = 2`, a centaur or taur is a torso
and arms on forelegs and hind legs, a lamia is a torso and arms on coils, and a hydra, Cerberus,
Orthrus or Yamata no Orochi just has more heads (each one severable later). What still needs new
part kinds or rules, roughly in order of how many monsters use them:

- **incorporeal**: ghosts, wraiths, shades (no body to sever, passes walls)
- **eye / orb**: beholders, floating eyes (no limbs, many eye-stalks: an eye part kind)
- **tentacled**: krakens, mind flayer faces, Cthulhu (a tentacle part kind; later segmented)
- **tree / plant**: Old Man Willow, huorns, ents (rooted or slow)
- **fish**: sharks, eels (fins; swim only)
- **swarm**: bat clouds, locusts (one creature that is many)

## Heroes and villains

Every mythology has its heroes as well as its monsters, and both are in the tables (heroes have
positive alignment and the `hero` tag). Who is an enemy depends on the player: a good character
meets heroes as allies and quest givers and fights the villains; an evil character can kill
Gandalf, Aragorn and the hobbits, and takes quests from the villains instead (see "Heroes,
villains and quest givers" in `docs/quests.md`).

Natural pairings, each a quest hook from both sides (kill the hero, or help the hero kill the
villain):

| Hero | Villain |
|---|---|
| Beowulf [in data] | Grendel, Grendel's Mother |
| David | Goliath |
| Eowyn, Merry | the Witch-King of Angmar |
| Gandalf the Grey, Glorfindel | Durin's Bane, the balrogs |
| Aragorn, Gandalf the White | Sauron |
| Earendil | Ancalagon the Black |
| Tyr [in data] | Fenrir |
| Thor [in data] | Jormungandr, the frost giants (Thrym, Hrungnir) |
| Baldur | Loki |
| Horus [in data] | Set |
| Ra | Apep |
| Saint George, Dobrynya Nikitich | dragons, Zmey Gorynych |
| Michael | Lucifer |
| Theseus [in data] | the Minotaur of Crete |
| Perseus | Medusa |
| Heracles [in data] | the Lernaean Hydra, the Nemean Lion, Cerberus |
| Odysseus | Polyphemus, Scylla and Charybdis |
| Jason | the dragon of the Golden Fleece |
| Rama | Ravana |
| Durga [in data] | Mahishasura |
| Minamoto no Raiko [in data] | Shuten-doji |
| Van Helsing | Dracula |
| Armitage | Wilbur Whateley |
| Jack the Giant Killer | Blunderbore |
| Vasilisa | Baba Yaga |
| Marduk | Tiamat |
| Rostam [in data] | Div-e Sepid, the White Demon |
| Fereydun, Kaveh the Blacksmith | Zahhak |
| King Arthur [in data] | Mordred |
| Sir Gawain [in data] | the Green Knight |
| Ilya Muromets [in data] | Nightingale the Robber |
| Alyosha Popovich | Tugarin Zmeyevich |
| Vainamoinen | Louhi |
| Kupe | Te Wheke-a-Muturangi |
| Macduff [in data] | Macbeth |
| Prospero, Ariel | Sycorax, Caliban |
| Peter Pan | Captain Hook |
| Morgiana | the Captain of the Forty Thieves |
| Rabbi Loew | the Golem of Prague (he can unmake it) |
| Aslan [in data] | Jadis, the White Witch |
| Ged | his Shadow |
| Conan | Thulsa Doom |
| Link [in data] | Ganon |

If both halves of a pair are alive, they fight each other when they meet.

## The first ten (the test roster)

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| giant rat [in data] | regular | 1-4 | quadruped | animal, rodent | 0 | breeds later (Angband's breeders, but capped) | Angband, Brogue |
| wildcat [in data] | regular | 1-5 | quadruped | animal, feline | 0 | the Cat King checks these kills | Angband |
| giant bat [in data] | regular | 2-7 | avian | animal, bat | 0 | flies and flits erratically (Brogue) | Brogue, Angband |
| green ooze [in data] | regular | 3-8 | ooze | ooze | 0 | brainless; acid later (corrodes weapons) | Angband, Brogue acid mound |
| orc grunt [in data] | tier (orcs) | 2-7 | humanoid | orc, humanoid | -5 | random scimitar or club, sometimes a potion | Tolkien |
| orc veteran [in data] | tier (orcs) | 5-11 | humanoid | orc, humanoid | -5 | carries a healing potion to steal | Tolkien |
| orc warlord [in data] | tier (orcs) | 9-16 | humanoid | orc, humanoid | -6 | heavy gear, shield | Tolkien |
| Azog the Defiler [in data] | unique | 10-14 | humanoid (right arm is a blade) | orc, humanoid | -8 | blade arm can't be disarmed, only severed | Tolkien (Jackson's films), Angband d23 |
| Grendel [in data] | unique | 5-9 | humanoid, 2x2 | giant, humanoid | -10 | big (2x2), no weapons, tears with claws | myth (Beowulf) |
| Miyamoto Musashi [in data] | unique | 13-17 | humanoid | human, humanoid | 0 | two swords, both disarmable | history / legend (Japan) |

Other disarmable swordsmen if Musashi gets swapped out: Sigurd with Gram (Norse), Drizzt
Do'Urden with Twinkle and Icingdeath (D&D), Turin with Gurthang (Tolkien).

## Family ladders

Families where tiers make sense, like dragon ages: same look and body, each rung plays a little
differently.

- **Orcs** (Tolkien): snaga 1-5 -> orc grunt 2-7 [in data] -> cave orc 4-9 -> black orc 6-12 -> orc
  veteran 5-11 [in data] -> uruk 10-18 [in data] -> orc warlord 9-16 [in data] -> orc captain 14-22
  [in data]. Cut the Angband colours that only change numbers; give each rung a role (snagas flee
  in groups, uruks don't fear sunlight, captains rally the others).
- **Goblins** (Brogue, Tolkien): goblin 2-6 [in data] -> goblin archer 3-8 -> goblin conjurer 4-10
  (summons spectral blades) -> goblin mystic 4-10 (shields allies) -> goblin war chief 8-14 (in
  data as the goblin chieftain, 4-9). Brogue's war band is the model: kill the support first.
- **Trolls** (Tolkien): forest troll 8-14 -> stone troll 12-20 (turns to stone in daylight) -> cave
  troll 14-22 -> olog-hai 20-30 -> eldrak 28-36, all [in data]. All regenerate; corpses revive
  unless burned.
- **Dragons by colour and age** (D&D, Angband): wyrmling 6-12 -> young 12-20 -> adult 20-30 ->
  mature 28-38 -> ancient 36-46 -> great wyrm 44-50, in red (fire), white (cold), blue
  (lightning), black (acid), green (poison), plus gold and silver as rare lawful ones. Each age
  grows a footprint: 1x1, 1x1, 2x2, 2x2, 3x3, 3x3. In data: every age of white, green and red
  [in data], from the wyrmlings (6-10, 7-11, 8-12) to the great wyrms (44-50, 45-50, 46-50), with
  depths on this ladder; inside an age the colours go white, black, green, blue, red, one level
  apart (young white 12-17, green 14-19, red 16-21). Blue, black, gold and silver wait for breath
  attacks, since breath is what sets the colours apart; so do Angband's great wyrms of law, chaos
  and balance and its great hell wyrm.
- **Undead ranks**: skeleton 3-10 -> zombie 4-10 -> ghoul 8-16 -> wight 14-22 -> wraith 18-28 ->
  vampire 22-34 -> lich 30-42 -> dracolich 40-50; all but the dracolich are [in data] (the wight
  as the barrow-wight), with vampire spawn, a vampire lord and a mummy lord. Draugr (Norse) and
  mummies (Egyptian) are regional branches.
- **Angel choirs** (Abrahamic, pseudo-Dionysius), lowest to highest: angel 20-28 -> archangel
  24-32 -> principality 26-34 -> power 28-36 -> virtue 30-38 -> dominion 32-40 -> throne (ophan)
  36-44 -> cherub 38-46 -> seraph 42-50 (angel, archangel, power, cherub and seraph [in data]). Old Angband
  had Angel 26, Archangel 34, Cherub 39, Seraph 45 (scaled: 13, 17, 20, 23); Soulband puts them
  deeper because they are holy bosses. All are lawful (+10 to +20); killing them costs lawful
  standing.
- **Demon ranks** (D&D, Angband 3.0, NetHack): imp 3-8 -> quasit 5-10 -> lemure 6-12 -> vrock 16-24
  -> hezrou 18-26 -> glabrezu 22-30 -> nalfeshnee 24-32 -> marilith 26-34 -> balor 34-44, and the
  devils of the Nine Hells (lemure, imp, bearded devil, barbed devil, bone devil, horned devil, ice
  devil, pit fiend 36-46). Vrock to balor and the pit fiend are [in data], at their challenge
  rating depths (12-18 to 39-50), and so are the devils from the lemure to the ice devil (6-12 to
  32-38).
- **Giants** (Norse, Greek, D&D): hill giant 10-16 -> stone giant 14-20 -> frost giant 18-26 ->
  fire giant 22-30 -> storm giant 28-36 -> titan 38-46, all [in data] with the cloud giant and the
  ettin, at their challenge rating depths (titan 42-50).
- **Spiders** (Tolkien, Brogue): giant spider 6-12 -> phase spider 12-18 -> spider of Mirkwood
  10-18 -> great spider (child of Ungoliant) 24-34.
- **Wolves** (Tolkien, Norse): wolf 2-6 [in data] -> warg 6-12 [in data] -> wolf of Sauron
  (werewolf) 14-22 -> hellhound 22-30 -> vargr of Fenrir's brood 30-40.
- **Hydras** (Greek): 2-headed 6-10, 3-headed 9-14, 5-headed 14-20, 7-headed 20-28, 9-headed 28-36
  (and the Lernaean Hydra unique). Heads are severable; fire cauterises the stumps.
- **Elementals**: lesser 12-20 [in data, as D&D's four elementals], greater 22-32, prince or lord
  34-44, in fire, water, earth, air.
- **Jellies and oozes** (Brogue): green ooze 3-8 [in data] -> acid mound 5-12 -> pink jelly 8-14
  (splits) -> black pudding 16-26 -> ochre jelly, gelatinous cube 12-20 (engulfs items).

## Tolkien

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| snaga [in data] | tier (orcs) | 1-5 | humanoid | orc, humanoid | -4 | flees in groups when one dies | Angband d6 |
| cave orc | tier (orcs) | 4-9 | humanoid | orc, humanoid | -5 | comes in big packs | Angband d7 |
| black orc | tier (orcs) | 6-12 | humanoid | orc, humanoid | -5 | archers among them | Angband d13 |
| uruk [in data] | tier (orcs) | 10-18 | humanoid | orc, humanoid | -6 | ignores sunlight, never flees | Angband d18 |
| orc captain [in data] | tier (orcs) | 14-22 | humanoid | orc, humanoid | -6 | rallies fleeing orcs | Angband |
| half-orc (cut?) | regular | 8-14 | humanoid | orc, humanoid | -4 | none distinct from orcs | Angband |
| goblin [in data] | tier (goblins) | 2-6 | humanoid | goblin, humanoid | -4 | spears hit two in a line | Brogue, Tolkien |
| warg [in data] | tier (wolves) | 8-14 | quadruped | animal, canine | -4 | packs surround you | Angband d16 |
| wolf of Sauron | tier (wolves) | 14-22 | quadruped | canine, demon | -8 | werewolf: shifts to man form to open doors | Tolkien |
| crebain | regular | 3-8 | avian | animal, bird | -2 | spies: wake monsters across the level | Tolkien |
| fell beast [in data] | regular | 30-38 | dragon (new) | monstrous | -10 | Nazgul mount, swoops and grabs | Tolkien |
| barrow-wight [in data] | regular | 12-18 | humanoid | undead | -10 | sleep-song paralyses; cold blade | Angband d24 |
| Mirkwood spider [in data] | tier (spiders) | 10-18 | arthropod | animal, spider | -6 | webs the corridor behind you | Angband d15 |
| huorn | regular | 16-24 | tree (new) | plant | 0 | trees that move when you aren't looking | Tolkien |
| ent [in data] | regular | 26-34 | tree (new), 2x2 | plant, giant | +5 | slow, hits like a siege ram; angry at axes and fire | Tolkien |
| olog-hai [in data] | tier (trolls) | 20-28 | humanoid | troll, giant | -8 | regenerates, immune to sunlight | Angband d35 |
| stone troll [in data] | tier (trolls) | 12-19 | humanoid | troll, giant | -7 | turns to stone in daylight | Angband d25 |
| watcher in the water | regular | 20-28 | tentacled (new), 3x3 | monstrous | -8 | grabs from deep water, many tentacles | Tolkien |
| balrog (lesser) [in data] | regular | 34-42 | winged humanoid, 2x2 | demon, maia | -15 | whip pulls you in, fire aura | Angband 3.0 d49 |
| dragon of the North | tier (dragons) | 20-46 | dragon (new) | dragon | -10 | breath; hoard on its level | Tolkien |
| Grip, Farmer Maggot's Dog [in data] | unique | 1-2 | quadruped | animal, canine | 0 | barks to wake the level | Angband d2 |
| Fang, Farmer Maggot's Dog [in data] | unique | 1-3 | quadruped | animal, canine | 0 | fast, bites and backs off | Angband d2 |
| Smeagol | unique | 1-4 | humanoid | humanoid | -2 | invisible-ish, steals a ring and flees; spares you if pitied | Angband d3 |
| Bill Ferny [in data] | unique | 1-3 | humanoid | human, humanoid | -3 | Saruman's spy in Bree: sells you out to the bandits nearby | Tolkien |
| Bullroarer the Hobbit [in data] | unique | 2-4 | humanoid | humanoid | +3 | knocks heads off goblins (bonus vs goblins) | Angband d5 |
| Wormtongue, Agent of Saruman | unique | 3-6 | humanoid | human, humanoid | -6 | slows and heals himself, flees, lies | Angband d8 |
| Lagduf, the Snaga [in data] | unique | 3-5 | humanoid | orc, humanoid | -5 | leads a snaga pack | Angband d8 |
| Grishnakh, the Hill Orc [in data] | unique | 3-6 | humanoid | orc, humanoid | -5 | sneaks up and steals | Angband d10 |
| Golfimbul, the Hill Orc Chief [in data] | unique | 5-7 | humanoid | orc, humanoid | -6 | rides a warg; Bullroarer's foe | Angband d12 |
| Ufthak of Cirith Ungol [in data] | unique | 6-8 | humanoid | orc, humanoid | -5 | tough, shrugs off poison | Angband d14 |
| Shagrat, the Orc Captain [in data] | unique | 8-11 | humanoid | orc, humanoid | -6 | feuds with Gorbag: meet both and they fight | Angband d19 |
| Gorbag, the Orc Captain [in data] | unique | 8-11 | humanoid | orc, humanoid | -6 | feuds with Shagrat | Angband d19 |
| Old Man Willow | unique | 8-11 | tree (new) | plant | -4 | rooted; sleep-song, swallows the unwary | Angband d19 |
| Bolg, Son of Azog [in data] | unique | 9-12 | humanoid | orc, humanoid | -7 | very fast; enraged if Azog died | Angband d20 |
| Lugdush, the Uruk [in data] | unique | 10-12 | humanoid | orc, humanoid | -6 | ignores pain, never flees | Angband d21 |
| Ugluk, the Uruk [in data] | unique | 10-13 | humanoid | orc, humanoid | -6 | captain of uruks, picks up dropped weapons | Angband d22 |
| Ibun, Son of Mim | unique | 11-13 | humanoid | dwarf, humanoid | -2 | petty-dwarf: flees and hides | Angband d24 |
| Khim, Son of Mim | unique | 11-13 | humanoid | dwarf, humanoid | -2 | petty-dwarf: steals | Angband d24 |
| Mim, Betrayer of Turin | unique | 12-15 | humanoid | dwarf, humanoid | -4 | acid curse; sells you out to orcs | Angband d27 |
| Beorn, the Shape-Changer | unique | 13-16 | humanoid / quadruped | human, animal | +3 | turns into a great bear when hurt; peaceful if you're kind to animals | Angband d28 |
| Bert, Bill and Tom, the Stone Trolls [in data] | unique (three) | 14-17 | humanoid | troll, giant | -7 | argue among themselves; daylight turns them to stone | Angband d30 |
| Ulfang the Black [in data] | unique | 16-19 | humanoid | human, humanoid | -7 | Easterling traitor; his sons Ulfast and Ulwarth fight beside him (escorts, later) | Angband d34 |
| Lokkak, the Ogre Chieftain [in data] | unique | 16-19 | humanoid, 2x1 | giant | -6 | knockback swings | Angband d35 |
| Castamir the Usurper [in data] | unique | 18-21 | humanoid | human, humanoid | -6 | elemental bolts, escapes by ship (water) | Angband d38 |
| Gorlim, Betrayer of Barahir | unique | 19-22 | humanoid | human, undead | -6 | mana bolts; pleads for mercy | Angband d41 |
| Rogrog the Black Troll [in data] | unique | 20-23 | humanoid, 2x2 | troll, giant | -8 | regenerates fast; must be burned | Angband d42 |
| Eol, the Dark Elf [in data] | unique | 23-26 | humanoid | elf, humanoid | -5 | galvorn armour; poisoned javelins | Angband d49 |
| Durin's Bane, the Balrog of Moria [in data] | unique | 23-27 | winged humanoid, 3x3 | demon, maia | -18 | breaks the bridge under you | Angband d50 |
| Itangast the Fire Drake [in data] | unique | 25-28 | dragon (new), 2x2 | dragon | -10 | fire breath, sleeps on gold | Angband d52 |
| Scatha the Worm [in data] | unique | 25-28 | dragon (new), 2x2 | dragon | -10 | cold-drake, constricts | Angband d53 |
| Shelob, Spider of Darkness [in data] | unique | 24-28 | spider with a tail (the sting), 2x2 | spider | -12 | darkness, paralysing sting, hides in webs | Angband d55 |
| Ar-Pharazon the Golden [in data] | unique | 27-30 | humanoid | human, humanoid | -6 | the king who attacked the gods; command aura | Angband d55 |
| Saruman of Many Colours | unique | 29-32 | humanoid | maia, humanoid | -12 | his voice charms; breaks his staff and he's mortal | Angband d60 |
| Smaug the Golden [in data] | unique | 30-33 | dragon (new), 3x3 | dragon | -12 | one missing scale: a weak spot | Angband d62 |
| The Mouth of Sauron | unique | 31-34 | humanoid | human, undead | -12 | parley: offers a bargain | Angband d65 |
| Tevildo, Prince of Cats [in data] | unique | 30-34 | quadruped | feline, demon | -8 | the Cat King candidate: checks your feline kills | Angband d66 |
| Thuringwethil, the Vampire Messenger | unique | 32-35 | winged humanoid | undead, bat | -12 | turns into a bat swarm | Angband d67 |
| Ungoliant, the Unlight [in data] | unique | 36-40 | spider, 3x3 | spider, monstrous | -18 | eats light: her area goes dark | Angband d75 |
| Glaurung, Father of the Dragons [in data] | unique | 36-40 | dragon (new), 3x3 | dragon | -16 | gaze curses with forgetting | Angband d75 |
| Uvatha the Horseman [in data] | unique | 38-41 | humanoid | undead, nazgul | -14 | rides you down: charge attack | Angband d77 |
| Adunaphel the Quiet [in data] | unique | 38-41 | humanoid | undead, nazgul | -14 | invisible until she strikes | Angband d78 |
| Akhorahil the Blind [in data] | unique | 39-42 | humanoid | undead, nazgul | -14 | blind but hears everything: stealth doesn't work | Angband d79 |
| Ren the Unclean [in data] | unique | 39-42 | humanoid | undead, nazgul | -14 | fire and plague | Angband d80 |
| Dwar, Dog Lord of Waw [in data] | unique | 40-43 | humanoid | undead, nazgul | -14 | brings hellhounds | Angband d82 |
| Hoarmurath of Dir [in data] | unique | 41-44 | humanoid | undead, nazgul | -14 | cold aura | Angband d83 |
| Khamul, the Black Easterling [in data] | unique | 41-44 | humanoid | undead, nazgul | -15 | second of the Nine; drains | Angband d84 |
| Draugluin, Sire of All Werewolves [in data] | unique | 40-43 | quadruped, 2x2 | canine, demon | -14 | his pelt is a disguise item | Angband d83 |
| The Witch-King of Angmar [in data] | unique | 42-45 | humanoid | undead, nazgul | -16 | "no man can kill him" (needs a non-man finisher) | Angband d85 |
| Ancalagon the Black [in data] | unique | 41-44 | dragon (new), 4x4 | dragon | -16 | the greatest winged dragon; landslides | Angband d85 |
| Huan, Wolfhound of the Valar | unique | 43-46 | quadruped, 2x2 | canine, holy | +12 | may join you; kill him and the Valar remember | Angband d90 |
| Carcharoth, the Jaws of Thirst [in data] | unique | 43-46 | quadruped, 2x2 | canine, demon | -16 | poisoned bite drives him berserk | Angband d90 |
| Gothmog, the High Captain of Balrogs [in data] | unique | 46-48 | winged humanoid, 3x3 | demon, maia | -18 | commands lesser balrogs | Angband d95 |
| Sauron, the Sorcerer | unique | 49-50 | humanoid, 2x2 | maia | -20 | changes form as he is hurt (wolf, serpent, vampire) | Angband d99 |
| Morgoth, Lord of Darkness [in data] | unique | 50-50 | humanoid, 3x3 | vala | -20 | the final boss; Grond, the hammer of the underworld | Angband d100 |
| Bilbo Baggins | unique | 2-5 | humanoid | hobbit, humanoid, hero | +4 | invisible with his ring; asks riddles instead of fighting | Tolkien |
| Merry and Pippin | unique (two) | 3-7 | humanoid | hobbit, humanoid, hero | +4 | Merry's barrow-blade breaks the Witch-king's protection | Tolkien |
| Frodo Baggins | unique | 4-8 | humanoid | hobbit, humanoid, hero | +6 | mithril shirt; carries the Ring, which tempts whoever kills him | Tolkien |
| Samwise Gamgee | unique | 4-8 | humanoid | hobbit, humanoid, hero | +6 | fights hardest when Frodo is hurt; carries the cooking pots | Tolkien |
| Boromir of Gondor [in data] | unique | 12-15 | humanoid | human, humanoid, hero | +4 | his horn calls help; the Ring may turn him against a good player | Tolkien |
| Faramir | unique | 14-17 | humanoid | human, humanoid, hero | +7 | ranger archer who won't take the Ring | Tolkien |
| Gimli, son of Gloin [in data] | unique | 15-19 | humanoid | dwarf, humanoid, hero | +5 | axe; counts his kills against Legolas | Tolkien |
| Legolas Greenleaf | unique | 15-19 | humanoid | elf, humanoid, hero | +6 | archer who never misses twice; light-footed on snow | Tolkien |
| Eowyn, Shieldmaiden of Rohan [in data] | unique | 16-19 | humanoid | human, humanoid, hero | +6 | "I am no man": she can kill the Witch-king | Tolkien |
| Radagast the Brown | unique | 18-22 | humanoid | maia, humanoid, hero | +6 | animals and birds fight for him | Tolkien |
| Tom Bombadil | unique | 20-24 | humanoid | fey, hero | +5 | nothing has power over him: can't be killed, only sung away | Tolkien |
| Treebeard [in data] | unique | 22-26 | tree (new), 2x2 | plant, giant, hero | +8 | slow to rouse; once roused, breaks walls | Tolkien |
| Aragorn, son of Arathorn [in data] | unique | 25-29 | humanoid | human, humanoid, hero | +10 | Anduril; heals with athelas; calls the army of the dead | Tolkien |
| Glorfindel [in data] | unique | 30-34 | humanoid | elf, humanoid, hero | +10 | slew a balrog: deadly to demons | Tolkien |
| Elrond Half-elven | unique | 34-38 | humanoid | elf, humanoid, hero | +12 | Vilya, ring of air; floods the river against his foes | Tolkien |
| Gandalf the Grey | unique | 36-40 | humanoid | maia, humanoid, hero | +12 | Glamdring and staff; "You shall not pass": holds a doorway | Tolkien |
| Galadriel | unique | 41-45 | humanoid | elf, humanoid, hero | +14 | her mirror shows your next turn; Nenya; tempted by power | Tolkien |
| Gandalf the White | unique | 44-48 | humanoid | maia, humanoid, hero | +15 | returns after Gandalf the Grey dies, stronger | Tolkien |
| Earendil the Mariner | unique | 46-49 | humanoid | elf, human, hero | +16 | wears a Silmaril: light that burns darkness and its creatures | Tolkien |

## D&D

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| kobold (cut?) | regular | 1-3 | humanoid | humanoid | -2 | none: generic fodder | Angband, D&D |
| gnoll [in data] | regular | 3-8 | humanoid | humanoid, canine | -4 | packs; Yeenoghu's people | D&D |
| bugbear [in data] | regular | 5-10 | humanoid | goblin, humanoid | -4 | ambusher: always gets surprise | D&D |
| owlbear [in data] | regular | 8-14 | quadruped | monstrous | 0 | hugs: grabs and crushes | D&D |
| rust monster | regular | 6-12 | quadruped | monstrous | 0 | eats metal armour and weapons | D&D, NetHack |
| gelatinous cube | tier (jellies) | 12-20 | ooze, 2x2 | ooze | 0 | engulfs you and floor items, transparent | D&D, NetHack |
| mimic | regular | 6-16 | ooze | monstrous | 0 | poses as a chest, door or bonfire | D&D, NetHack |
| displacer beast | regular | 14-20 | quadruped | monstrous | -4 | always appears one tile off | D&D |
| umber hulk | regular | 18-26 | humanoid, 2x1 | monstrous | -4 | digs through walls; gaze confuses | D&D, NetHack |
| mind flayer | regular | 24-34 | humanoid | humanoid, aberration | -12 | tentacles eat brains; helmets block | D&D, NetHack |
| beholder | regular | 28-38 | eye (new), 2x2 | aberration | -10 | ten eye rays, anti-magic cone | D&D, Angband 3.0 |
| beholder hive-mother | unique | 37-41 | eye (new), 3x3 | aberration | -12 | spawns lesser eyes | Angband 3.0 |
| carrion crawler | regular | 10-16 | arthropod | monstrous | 0 | paralysing tentacles | D&D |
| bulette | regular | 12-18 | quadruped, 2x2 | monstrous | 0 | burrows under the floor and erupts | D&D |
| purple worm | regular | 28-36 | serpent, 3x1 | monstrous | 0 | swallows you whole (a countdown) | D&D, NetHack |
| roper | regular | 16-24 | tentacled (new) | aberration | -4 | looks like a stalagmite; reels you in | D&D |
| drider [in data] | regular | 22-30 | taur (new) | elf, spider | -10 | drow cursed by Lolth | D&D |
| drow [in data] | regular | 14-22 | humanoid | elf, humanoid | -8 | darkness globes, poisoned crossbows | D&D |
| yuan-ti | regular | 16-24 | serpent | snake, humanoid | -8 | charms; part snake | D&D |
| lich [in data] | tier (undead) | 38-48 | humanoid | undead | -14 | kill the phylactery or it returns (Brogue) | D&D, Brogue |
| death knight [in data] | regular | 30-40 | humanoid | undead | -14 | fireball, cursed blade | D&D |
| tarrasque [in data] | unique | 44-47 | quadruped, 4x4 | monstrous | 0 | reflects bolts; regenerates; eats everything | Angband d86 |
| Vecna, the Emperor Lich | unique | 45-48 | humanoid | undead | -18 | his hand and eye are artifacts you can take | Angband d92 |
| Tiamat, Queen of Dragons [in data] | unique | 47-49 | many-headed (new), 4x4 | dragon, demon | -20 | five heads, five breaths | D&D, myth (Babylonian) |
| Bahamut, the Platinum Dragon [in data] | unique | 44-47 | dragon (new), 4x4 | dragon, holy | +18 | lawful; may fight Tiamat for you | D&D |
| Asmodeus, Lord of the Ninth [in data] | unique | 47-49 | humanoid | demon, devil | -20 | contracts: grants a wish, takes a stat | D&D, NetHack |
| Baalzebub, Lord of the Flies (cut?: in data as Beelzebub) | unique | 44-47 | winged humanoid | demon, devil | -18 | swarms of flies, poison | D&D, NetHack |
| Mephistopheles | unique | 43-46 | humanoid | demon, devil | -18 | hellfire that ignores fire resistance | D&D |
| Dispater, the Iron Duke | unique | 40-43 | humanoid | demon, devil | -16 | iron fortress: fights from behind walls | D&D, NetHack |
| Geryon [in data] | unique | 36-39 | serpent, 2x2 | demon, devil | -14 | serpent tail, poison sting | D&D, NetHack |
| Mammon | unique | 34-37 | serpent | demon, devil | -14 | steals gold; stronger the more you carry | D&D |
| Levistus | unique | 33-36 | humanoid | demon, devil | -14 | frozen in ice: frees himself when hit | D&D |
| Bel [in data] | unique | 30-33 | humanoid | demon, devil | -14 | lord of the first hell, pit fiend general | D&D |
| Orcus, Prince of the Undead | unique | 42-45 | winged humanoid, 2x2 | demon | -18 | raises your kills as zombies | D&D, NetHack |
| Demogorgon, Prince of Demons [in data] | unique | 46-49 | many-headed (new), 3x3 | demon | -20 | two heads that hate each other | D&D |
| Yeenoghu, Lord of Gnolls [in data] | unique | 35-38 | humanoid, 2x1 | demon, canine | -16 | flail triple attack; gnolls follow | D&D, NetHack |
| Juiblex, the Faceless Lord | unique | 34-37 | ooze, 3x3 | demon, ooze | -16 | engulfs; splits off oozes | D&D, NetHack |
| Graz'zt [in data] | unique | 40-43 | humanoid | demon | -16 | charms and duels; six fingers | D&D |
| Lolth, Queen of Spiders [in data] | unique | 45-48 | arthropod, 3x3 | demon, spider | -18 | drow and spider swarms | D&D |
| Strahd von Zarovich [in data] | unique | 30-33 | humanoid | undead, vampire | -14 | castle level; mist form | D&D |
| Acererak | unique | 38-41 | humanoid | undead | -16 | Tomb of Horrors traps around him | D&D |
| Drizzt Do'Urden [in data] | unique | 18-22 | humanoid | elf, humanoid | +8 | two scimitars (disarmable); his panther Guenhwyvar | D&D |
| Xanathar | unique | 26-29 | eye (new), 2x2 | aberration | -10 | a beholder crime lord with a pet goldfish | D&D |
| Tasslehoff Burrfoot | unique | 6-10 | humanoid | humanoid, hero | +2 | kender: "borrows" from your pack, can't be frightened | D&D (Dragonlance) |
| Minsc and Boo | unique (two) | 10-14 | humanoid | human, humanoid, hero | +6 | "Go for the eyes, Boo!": his hamster blinds you | D&D (Baldur's Gate) |
| Sturm Brightblade [in data] | unique | 20-24 | humanoid | human, humanoid, hero | +10 | Solamnic knight: never flees, never yields | D&D (Dragonlance) |
| Mordenkainen | unique | 32-36 | humanoid | human, humanoid | +2 | archmage; his disjunction strips your enchantments | D&D (Greyhawk) |
| Elminster | unique | 36-40 | humanoid | human, humanoid, hero | +8 | Chosen of Mystra: shields himself and teleports out | D&D (Forgotten Realms) |

## Norse

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| draugr [in data] | tier (undead) | 8-16 | humanoid | undead | -8 | rises from its barrow; grows to giant size | myth |
| haugbui (barrow-dweller) | regular | 6-12 | humanoid | undead | -6 | never leaves its mound; guards treasure | myth |
| svartalf (dark dwarf) [in data] | regular | 8-14 | humanoid | dwarf, fey | -4 | smith: its gear is always good | myth |
| nisse / tomte (cut?) | regular | 1-4 | humanoid | fey | 0 | mostly harmless trickster | myth |
| troll of the north | tier (trolls) | 10-18 | humanoid | troll, giant | -6 | daylight: stone; church bells hurt | myth |
| frost jotunn (cut?: in data as the frost giant) | tier (giants) | 18-26 | humanoid, 2x2 | giant, jotunn | -6 | cold aura freezes water | myth |
| fire jotunn (Muspel) (cut?: in data as the fire giant) | tier (giants) | 22-30 | humanoid, 2x2 | giant, jotunn | -8 | burning sword sets the floor alight | myth |
| valkyrie [in data] | regular | 26-34 | winged humanoid | holy, aesir | +6 | chooses the slain: takes a dead monster's soul | myth, NetHack role |
| einherjar [in data] | regular | 24-30 | humanoid | human, holy | +4 | rises after death once per fight | myth |
| lindworm [in data] | regular | 14-22 | serpent, 2x1 | dragon | -6 | two legs, poison; must be cut in two | myth |
| kraken | regular | 30-38 | tentacled (new), 4x4 | monstrous | 0 | drags boats (and you) under | myth, Crawl |
| mare (mara) | regular | 6-12 | incorporeal (new) | undead, fey | -6 | rides sleepers: drains while you rest | myth |
| fossegrim | regular | 8-12 | humanoid | fey | 0 | fiddles; dancing charms you into water | myth |
| Grendel's Mother [in data] | unique | 9-12 | humanoid, 2x2 | giant, humanoid | -10 | fights in a flooded hall; only her own sword can cut her | myth (Beowulf) |
| Beowulf's Dragon [in data] | unique | 24-27 | dragon (new), 3x3 | dragon | -10 | wakes when a cup is stolen from its hoard | myth (Beowulf) |
| Fafnir [in data] | unique | 22-25 | dragon (new), 2x2 | dragon | -10 | bathe in his blood for a skin boon | myth (Volsunga) |
| Sigurd the Volsung [in data] | unique | 20-24 | humanoid | human, humanoid | +4 | Gram, a disarmable sword that cut an anvil | myth (Volsunga) |
| Hrungnir [in data] | unique | 28-31 | humanoid, 2x2 | giant, jotunn | -8 | stone head and heart; whetstone shards | myth |
| Thrym, King of the Frost Giants [in data] | unique | 27-31 | humanoid, 2x2 | giant, jotunn | -8 | stole a hammer; fooled by a disguise | myth |
| Utgard-Loki | unique | 30-33 | humanoid, 3x3 | giant, jotunn | -8 | illusions: fights are not what they seem | myth |
| Hel, Queen of the Dead | unique | 40-43 | humanoid | undead, jotunn | -14 | half living, half dead; commands draugr | myth |
| Nidhogg [in data] | unique | 39-42 | dragon (new), 3x3 | dragon | -14 | gnaws roots: collapses the floor | myth |
| Fenrir [in data] | unique | 44-48 | quadruped, 3x3 | canine, jotunn | -16 | bound by Gleipnir: breaks free when hurt | myth |
| Jormungandr, the World Serpent [in data] | unique | 46-49 | serpent, 4x4 | snake, jotunn | -16 | venom cloud; too long to fit on screen | myth |
| Surtr [in data] | unique | 47-50 | humanoid, 3x3 | giant, jotunn, demon | -18 | flaming sword ends the world: the level burns | myth |
| Loki | unique | 36-39 | humanoid | jotunn, aesir | -12 | shapeshifts into other monsters on the level | myth |
| Garmr [in data] | unique | 34-37 | quadruped, 2x2 | canine, undead | -12 | guards Hel's gate; howl wakes everything | myth |
| Beowulf [in data] | unique | 10-14 | humanoid | human, humanoid, hero | +8 | wrestler who tears off arms (severs a part); Grendel's killer | myth (Beowulf) |
| Brynhild the Valkyrie [in data] | unique | 24-28 | winged humanoid | holy, aesir, hero | +5 | sleeps inside a ring of fire | myth (Volsunga) |
| Freyja | unique | 36-40 | humanoid | god, aesir | +4 | cats pull her chariot: felines fight for her (the Cat King's friend) | myth |
| Tyr [in data] | unique | 38-42 | humanoid | god, aesir, hero | +10 | one hand (Fenrir took the other): holds only one item | myth |
| Baldur the Beautiful | unique | 40-44 | humanoid | god, aesir, hero | +12 | nothing can hurt him except mistletoe | myth |
| Heimdall [in data] | unique | 42-46 | humanoid | god, aesir, hero | +10 | sees everything, so you can't sneak; Gjallarhorn wakes the level | myth |
| Thor [in data] | unique | 44-48 | humanoid | god, aesir, hero | +8 | Mjolnir comes back when thrown; lightning | myth |
| Odin the Allfather [in data] | unique | 46-49 | humanoid | god, aesir | +6 | one eye; two ravens spy for him; Gungnir never misses | myth |

## Egyptian

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| scarab swarm | regular | 6-12 | swarm (new) | animal, insect | 0 | burrows into flesh; fire scatters it | myth (film) |
| mummy [in data] | tier (undead) | 12-20 | humanoid | undead | -6 | rotting curse; burns easily | myth, Angband |
| greater mummy | tier (undead) | 20-28 | humanoid | undead | -8 | its canopic jars must be broken first | myth |
| ushabti [in data] | regular | 10-16 | humanoid | construct | 0 | servant statues wake when the tomb is robbed | myth |
| sphinx | regular | 22-30 | quadruped, 2x2 | monstrous, holy | +4 | riddle: answer it and pass | myth |
| criosphinx [in data] | regular | 16-22 | quadruped, 2x1 | monstrous | 0 | ram-headed, charges | myth, D&D |
| serpopard [in data] | regular | 8-14 | quadruped | animal, feline | 0 | long-necked cat; counts as feline | myth |
| bennu | regular | 26-32 | avian | holy | +6 | reborn from its ashes (like the phoenix) | myth |
| Ammit, Devourer of the Dead [in data] | unique | 28-31 | quadruped, 2x2 | demon, monstrous | 0 | weighs your heart: hits harder the lower your alignment | myth |
| Apep, the Serpent of Chaos [in data] | unique | 44-47 | serpent, 4x4 | snake, demon | -18 | swallows the light; level darkens | myth |
| Set, Lord of the Red Desert [in data] | unique | 41-44 | humanoid | god, monstrous | -14 | sandstorms; kills his brother and cuts him up | myth |
| Sekhmet [in data] | unique | 35-38 | humanoid | god, feline | +2 | rage: drinks blood-red beer and sleeps | myth |
| Bastet | unique | 26-29 | humanoid | god, feline | +6 | alternative Cat Queen; protects cats | myth |
| Anubis | unique | 33-36 | humanoid | god, canine | +8 | weighs your soul; guides or judges | myth |
| Imhotep | unique | 23-26 | humanoid | undead, human | -6 | priest-mummy; plagues | myth (film) |
| Sobek [in data] | unique | 31-34 | humanoid | god, animal | 0 | crocodile god; drags you into water | myth |
| Thoth | unique | 34-38 | humanoid | god | +8 | the scribe of the gods: copies your spells | myth |
| Isis | unique | 38-42 | winged humanoid | god | +10 | knows Ra's secret name: her magic heals and binds | myth |
| Horus [in data] | unique | 40-44 | winged humanoid | god, bird, hero | +10 | falcon eye sees the invisible; Set's enemy | myth |
| Osiris | unique | 42-46 | humanoid | god, undead | +10 | lord of the dead: comes back once after you kill him | myth |
| Ra | unique | 46-49 | winged humanoid | god, bird | +12 | the sun: blinding light that burns undead | myth |

## Christian / Abrahamic

Angels are lawful (+10 to +20); killing them costs lawful standing and pleases chaotic gods.
Demons are the mirror. Old Angband (3.0) had Angel d26, Archangel d34, Cherub d39, Seraph d45,
Uriel d61, Azriel d62 and Gabriel d64.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| angel [in data] | tier (angels) | 18-26 | winged humanoid | holy, angel | +10 | flaming sword; won't attack the righteous first | Angband 3.0 d26 |
| archangel [in data] | tier (angels) | 24-32 | winged humanoid | holy, angel | +12 | commands angels | Angband 3.0 d34 |
| principality | tier (angels) | 26-34 | winged humanoid | holy, angel | +12 | guards a nation: buffs nearby allies | myth |
| power [in data] | tier (angels) | 28-35 | winged humanoid | holy, angel | +13 | warrior angel, hunts demons first | myth |
| virtue | tier (angels) | 30-38 | winged humanoid | holy, angel | +13 | miracles: heals allies | myth |
| dominion | tier (angels) | 32-40 | winged humanoid | holy, angel | +14 | orders lesser angels | myth |
| throne (ophan) | tier (angels) | 36-44 | eye (new), 2x2 | holy, angel | +15 | wheels within wheels covered in eyes: sees invisible | myth |
| cherub [in data] | tier (angels) | 35-43 | winged humanoid with four wings, 2x2 | holy, angel | +16 | four faces, guards a gate with a turning sword | Angband 3.0 d39 |
| seraph [in data] | tier (angels) | 42-50 | winged humanoid with six wings, 2x2 | holy, angel | +17 | burning: six wings, fire aura | Angband 3.0 d45 |
| nephilim [in data] | regular | 22-30 | humanoid, 2x2 | giant, holy | -4 | giants born of angels; fallen pride | myth |
| fallen angel [in data] | regular | 26-34 | winged humanoid | demon, angel | -12 | holy and unholy at once | myth |
| imp | tier (demons) | 3-8 | winged humanoid | demon | -4 | steals and blinks away (Brogue) | Angband 3.0, Brogue |
| succubus / incubus | regular | 18-26 | winged humanoid | demon | -10 | drains levels; seduces like a nymph | NetHack, myth |
| hellhound | tier (wolves) | 22-30 | quadruped | canine, demon | -10 | fire breath pack | Angband |
| legion | regular | 24-32 | swarm (new) | demon | -12 | "we are many": splits into lesser demons | myth (Mark 5) |
| Raphael, the Healer | unique | 34-37 | winged humanoid | holy, angel | +16 | heals any monster near him; may heal you | myth |
| Uriel, Angel of Fire [in data] | unique | 33-37 | winged humanoid | holy, angel | +17 | fire sword at Eden's gate | Angband 3.0 d61 |
| Azriel, Angel of Death [in data] | unique | 38-42 | winged humanoid | holy, angel | +15 | death touch; knows when you will die | Angband 3.0 d62 |
| Gabriel, the Messenger [in data] | unique | 41-45 | winged humanoid | holy, angel | +18 | horn: calls all angels on the level | Angband 3.0 d64 |
| Michael, the Archangel [in data] | unique | 46-49 | winged humanoid, 2x2 | holy, angel | +20 | leader of the hosts; killing him is the great lawful sin | myth (new to Soulband) |
| Metatron, the Voice | unique | 44-47 | winged humanoid, 2x2 | holy, angel | +18 | speaks: commands monsters to stop | myth |
| Samael, the Venom of God | unique | 39-42 | winged humanoid | angel, demon | -10 | both angel and accuser; poison | myth |
| Lucifer, the Morning Star | unique | 49-50 | winged humanoid, 2x2 | demon, angel | -20 | light that blinds; the alternative final boss | myth |
| Beelzebub, Lord of the Flies [in data] | unique | 41-45 | winged humanoid | demon | -16 | swarms of flies, poison (the same figure as D&D's Baalzebub, which this replaces) | myth, NetHack |
| Belial | unique | 37-40 | humanoid | demon | -16 | "worthless one": lies and illusions | myth |
| Mammon | unique | 34-37 | humanoid | demon | -14 | (same as D&D's Mammon; pick one) | myth |
| Abaddon, the Destroyer | unique | 42-45 | winged humanoid | demon | -18 | king of the locusts: summons them | myth (Revelation) |
| Leviathan | unique | 43-46 | serpent, 4x4 | monstrous, demon | -12 | sea monster: fills the level with water | myth (Job) |
| Behemoth [in data] | unique | 42-45 | quadruped, 4x4 | monstrous | 0 | unstoppable charge | myth (Job) |
| Ziz [in data] | unique | 40-43 | avian, 3x3 | monstrous | 0 | wings block out the sun | myth |
| Goliath of Gath [in data] | unique | 11-14 | humanoid, 1x2 | giant, human | -4 | huge but one weak spot (a sling stone to the head) | myth |
| Cain, the First Murderer | unique | 16-19 | humanoid | human, cursed | -10 | marked: killing him brings sevenfold vengeance | myth |
| Lilith | unique | 32-35 | winged humanoid | demon | -14 | mother of demons; spawns lilin | myth |
| The Four Horsemen | unique (four) | 47-50 | humanoid | rider | -16 | War, Famine, Pestilence, Death; revive unless all four die (NetHack's Riders) | myth, NetHack |
| The Antichrist | unique | 48-50 | humanoid | human, demon | -20 | (probably too much; listed for completeness) | myth |
| David | unique | 6-10 | humanoid | human, humanoid, hero | +8 | a sling stone to the head: fells giants in one shot | myth |
| Samson [in data] | unique | 14-18 | humanoid | human, humanoid, hero | +6 | strength in his hair: cut it and he's weak; brings the roof down | myth |
| Joan of Arc [in data] | unique | 18-22 | humanoid | human, humanoid, hero | +10 | her banner rallies allies; burned, she returns holy | history |
| Saint George [in data] | unique | 24-28 | humanoid | human, humanoid, hero | +12 | dragon slayer: his lance hits dragons hard | myth |
| Moses | unique | 30-34 | humanoid | human, hero | +12 | parts water (crosses lakes); calls down plagues | myth |
| Solomon | unique | 36-40 | humanoid | human, hero | +10 | his ring commands demons: they fight for him | myth |

## Chinese and wider Asian

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| jiangshi (hopping vampire) [in data] | tier (undead) | 8-16 | humanoid | undead | -6 | hops; blind, finds you by breath: hold your breath (stay still) | myth (China) |
| huli jing (fox spirit) | regular | 12-20 | quadruped | fey, canine | -2 | more tails with age; disguises as a human | myth (China) |
| fenghuang | regular | 28-34 | avian | holy | +8 | only appears in times of peace: flees if you fight | myth (China) |
| qilin | regular | 26-32 | quadruped | holy | +10 | won't step on grass; judges the guilty | myth (China) |
| terracotta warrior [in data] | regular | 14-22 | humanoid | construct | 0 | ranks of statues; one is real | history (China) |
| yaoguai | regular | 10-18 | humanoid | demon | -6 | wants to eat a monk's flesh | myth (Journey to the West) |
| nian [in data] | regular | 16-22 | quadruped, 2x1 | monstrous | -4 | afraid of red, fire and loud noise | myth (China) |
| Sun Wukong, the Monkey King | unique | 30-33 | humanoid | fey, animal | 0 | clones himself from his hairs; staff grows | myth (Journey to the West) |
| Zhu Bajie (Pigsy) [in data] | unique | 18-21 | humanoid | fey | 0 | rake; easily bribed with food | myth (Journey to the West) |
| Bull Demon King | unique | 34-37 | humanoid, 2x2 | demon | -12 | turns into a giant white bull | myth (Journey to the West) |
| Lady White Bone | unique | 20-23 | humanoid | undead, demon | -10 | three disguises; each must be seen through | myth (Journey to the West) |
| Gonggong | unique | 38-41 | serpent, 3x3 | god, snake | -12 | broke the pillar of heaven: walls fall | myth (China) |
| Chiyou | unique | 35-38 | humanoid, 2x2 | god, giant | -12 | war god; summons fog | myth (China) |
| Yinglong, the Responding Dragon | unique | 39-42 | dragon (new), 3x3 | dragon, holy | +8 | brings rain: floods the level | myth (China) |
| kitsune | regular | 12-20 | quadruped | fey, canine | 0 | foxfire illusions; nine tails at most | myth (Japan) |
| tengu [in data] | regular | 14-20 | winged humanoid | fey | 0 | swordmaster: parries and disarms you | myth (Japan), Crawl |
| oni [in data] | regular | 14-22 | humanoid, 2x1 | demon, giant | -8 | iron club; afraid of beans | myth (Japan) |
| kappa | regular | 5-10 | humanoid | fey | -2 | bow to it: it bows back and spills its water | myth (Japan) |
| yurei | regular | 10-18 | incorporeal (new) | undead | -6 | bound to a place; leaves when its grudge is settled | myth (Japan) |
| gashadokuro [in data] | regular | 24-30 | humanoid, 3x3 | undead, giant | -10 | made of the bones of the starved | myth (Japan) |
| jorogumo | regular | 16-24 | taur (new) | spider, fey | -8 | spider-woman: lures with a lute | myth (Japan) |
| nue | regular | 18-24 | quadruped | monstrous | -6 | brings sickness; heard before seen | myth (Japan) |
| bakeneko / nekomata | regular | 8-14 | quadruped | feline, fey | -4 | two-tailed cat; raises the dead; counts as feline | myth (Japan) |
| Yamata no Orochi [in data] | unique | 36-39 | many-headed (new), 4x4 | dragon, snake | -12 | eight heads; get it drunk first | myth (Japan) |
| Shuten-doji, King of the Oni [in data] | unique | 26-29 | humanoid, 2x1 | demon, giant | -10 | drunk and dangerous; poisoned sake beats him | myth (Japan) |
| Tamamo-no-Mae | unique | 31-34 | quadruped | fey, canine | -10 | nine-tailed fox; turns to a killing stone | myth (Japan) |
| Ryujin, the Dragon King | unique | 40-43 | dragon (new), 3x3 | dragon, god | +6 | tide jewels raise and lower water | myth (Japan) |
| Miyamoto Musashi [in data] | unique | 13-17 | humanoid | human, humanoid | 0 | see the test entries | history (Japan) |
| Sasaki Kojiro [in data] | unique | 15-18 | humanoid | human, humanoid | 0 | very long sword: hits from two tiles | history (Japan) |
| Tomoe Gozen [in data] | unique | 12-15 | humanoid | human, humanoid | +2 | mounted archer; disarmable naginata | history (Japan) |
| dokkaebi [in data] | regular | 6-12 | humanoid | fey | 0 | wrestles you; club grants wishes | myth (Korea) |
| gumiho | regular | 16-22 | quadruped | fey, canine | -6 | eats livers; nine tails | myth (Korea) |
| imugi | regular | 18-26 | serpent, 2x1 | dragon, snake | 0 | wants to become a dragon: grows if it survives | myth (Korea) |
| naga [in data] | regular | 14-22 | serpent | snake, humanoid | 0 | guards treasure; constricts | myth (India), Crawl, Brogue |
| rakshasa [in data] | regular | 20-30 | humanoid | demon | -10 | illusions; reversed hands | myth (India), Crawl |
| asura [in data] | regular | 24-32 | humanoid | demon | -8 | many arms: one attack per arm | myth (India) |
| vetala | regular | 14-20 | incorporeal (new) | undead | -6 | possesses corpses; tells riddles | myth (India) |
| garuda | regular | 28-36 | winged humanoid | holy, bird | +8 | eats nagas: hunts snakes first | myth (India) |
| Ravana [in data] | unique | 37-40 | many-headed (new), 2x2 | demon | -14 | ten heads, twenty arms; heads regrow | myth (Ramayana) |
| Kumbhakarna | unique | 32-35 | humanoid, 3x3 | demon, giant | -8 | asleep most of the time; waking him is hard and bad | myth (Ramayana) |
| Mahishasura | unique | 35-38 | humanoid / quadruped | demon | -14 | buffalo demon: changes form when hit | myth (India) |
| Vritra [in data] | unique | 41-44 | serpent, 4x4 | snake, demon | -14 | dams the rivers: no water on the level | myth (India) |
| penanggalan | regular | 12-18 | incorporeal (new) | undead | -8 | flying head with trailing guts; thorns catch it | myth (Malaysia) |
| aswang | regular | 10-16 | humanoid | undead, demon | -8 | shapeshifter; looks normal by day | myth (Philippines) |
| manananggal | regular | 14-20 | winged humanoid | undead | -8 | splits in half; salt on the lower half kills it | myth (Philippines) |
| Rangda, Queen of the Leyaks | unique | 29-32 | humanoid | demon | -12 | turns your weapon against you | myth (Bali) |
| Momotaro, the Peach Boy | unique | 4-8 | humanoid | human, humanoid, hero | +6 | comes with a dog, a monkey and a pheasant | myth (Japan) |
| Hua Mulan [in data] | unique | 12-16 | humanoid | human, humanoid, hero | +7 | disguised as a common soldier until she is hurt | myth (China) |
| Minamoto no Raiko [in data] | unique | 22-26 | humanoid | human, humanoid, hero | +8 | oni slayer: deadly to demons; Shuten-doji's killer | myth (Japan) |
| Guan Yu [in data] | unique | 26-30 | humanoid | human, humanoid, hero | +10 | Green Dragon Crescent Blade: hits from two tiles | history (Three Kingdoms) |
| Hanuman | unique | 30-34 | humanoid | god, animal, hero | +10 | grows to giant size; leaps across the level | myth (Ramayana) |
| Arjuna | unique | 32-36 | humanoid | human, humanoid, hero | +10 | the archer who never misses | myth (Mahabharata) |
| Erlang Shen | unique | 34-38 | humanoid | god, hero | +10 | third eye sees through disguises; his hound bites | myth (China) |
| Rama | unique | 40-44 | humanoid | god, human, hero | +12 | Ravana's enemy; divine arrows | myth (Ramayana) |
| Durga [in data] | unique | 44-48 | humanoid | god, hero | +12 | ten arms, ten weapons; rides a lion; slays Mahishasura | myth (India) |

## American and Native

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| wendigo [in data] | regular | 18-26 | humanoid, 2x1 | undead, monstrous | -12 | hunger: grows each time it feeds; cold | myth (Algonquian) |
| skinwalker | regular | 16-24 | humanoid / quadruped | human, cursed | -10 | wears animal skins: mimics other monsters | folklore (Navajo) |
| thunderbird | regular | 30-38 | avian, 2x2 | holy, bird | +4 | lightning from its eyes, thunder from its wings | myth (many nations) |
| uktena | regular | 22-30 | serpent, 2x1 | snake, dragon | -6 | horned serpent with a crystal: take it for power | myth (Cherokee) |
| piasa | regular | 20-26 | dragon (new) | monstrous | -6 | man-eating bird-dragon | myth (Illini) |
| stick-person / tall man (cut?) | regular | 8-14 | humanoid | fey | -4 | overlaps with skinwalker | folklore |
| water panther (mishipeshu) [in data] | regular | 18-24 | quadruped | feline, monstrous | -6 | copper scales; drowns you; counts as feline | myth (Anishinaabe) |
| qalupalik | regular | 6-12 | humanoid | fey | -4 | drags children under the ice | myth (Inuit) |
| amarok [in data] | regular | 14-20 | quadruped, 2x1 | canine | 0 | giant lone wolf; hunts those who hunt alone | myth (Inuit) |
| tupilaq | regular | 10-16 | construct | construct, cursed | -6 | made to kill one person; turn it back on its maker | myth (Inuit) |
| ahuizotl [in data] | regular | 12-18 | quadruped | animal, monstrous | -4 | hand on its tail grabs you into water | myth (Aztec) |
| tzitzimitl | regular | 26-34 | humanoid | demon | -10 | skeletal star demons; strike during eclipses | myth (Aztec) |
| cipactli | regular | 30-36 | quadruped, 3x3 | monstrous | 0 | mouth at every joint | myth (Aztec) |
| Quetzalcoatl, the Feathered Serpent | unique | 42-45 | serpent (winged), 3x3 | god, dragon | +12 | wind and learning; may teach a spell | myth (Aztec) |
| Tezcatlipoca, the Smoking Mirror | unique | 40-43 | humanoid | god | -12 | obsidian mirror shows your future (the next turn) | myth (Aztec) |
| Mictlantecuhtli, Lord of the Dead | unique | 43-46 | humanoid | god, undead | -10 | bones of the dead; underworld level | myth (Aztec) |
| Camazotz, the Death Bat [in data] | unique | 28-31 | winged humanoid | bat, demon | -10 | decapitation; darkness | myth (Maya) |
| Hunahpu and Xbalanque, the Hero Twins | unique (two) | 19-22 | humanoid | human, holy | +6 | play the ball game; die and come back | myth (Maya, Popol Vuh) |
| Kukulkan | unique | 37-40 | serpent (winged), 3x3 | god, dragon | +8 | Maya Quetzalcoatl (pick one) | myth (Maya) |
| Sedna, Mother of the Sea | unique | 33-36 | humanoid | god | 0 | comb her hair (an offering) and the sea calms | myth (Inuit) |
| Iktomi, the Spider Trickster | unique | 17-20 | arthropod | fey, spider | -2 | tricks: swaps places with you | myth (Lakota) |
| Coyote | unique | 7-10 | quadruped | fey, canine | 0 | trickster: steals, dies and returns | myth (many nations) |
| Jersey Devil [in data] | unique | 6-9 | winged humanoid | demon | -6 | hooves and bat wings; screams wake the level | folklore (US) |
| Mothman | unique | 9-12 | winged humanoid | monstrous | -4 | red eyes: seeing him is a bad omen (next fight is harder) | folklore (US) |
| Headless Horseman [in data] | unique | 21-24 | humanoid | undead | -10 | throws his head; can't cross a bridge | folklore (US, Irving) |
| Bigfoot (Sasquatch) [in data] | unique | 12-15 | humanoid, 2x1 | giant, animal | 0 | always just out of sight; very stealthy | folklore (US) |
| Bell Witch | unique | 14-17 | incorporeal (new) | undead | -8 | invisible poltergeist; throws your items | folklore (US) |
| La Llorona | unique | 15-18 | incorporeal (new) | undead | -8 | wails; lures to water | folklore (Mexico) |
| El Chupacabra | unique | 4-7 | quadruped | monstrous | -4 | drains blood from animals and allies | folklore (Puerto Rico) |
| Johnny Appleseed | unique | 2-5 | humanoid | human, hero | +6 | harmless: plants apple trees whose fruit heals | folklore (US) |
| Davy Crockett [in data] | unique | 8-12 | humanoid | human, humanoid, hero | +4 | grins bears into giving up (calms animals) | folklore (US) |
| John Henry [in data] | unique | 12-16 | humanoid | human, humanoid, hero | +6 | steel-driving hammer breaks walls | folklore (US) |
| Pecos Bill | unique | 14-18 | humanoid | human, humanoid, hero | +3 | lassos you and pulls you in | folklore (US) |
| Paul Bunyan [in data] | unique | 20-24 | humanoid, 3x3 | giant, human, hero | +5 | fells trees, clearing the forest; Babe the blue ox charges | folklore (US) |
| Glooscap | unique | 30-34 | humanoid | god, hero | +10 | shrinks monsters down to size | myth (Wabanaki) |

## Greek

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| harpy | regular | 6-12 | winged humanoid | monstrous, bird | -4 | snatches food and items and flies off | myth, Crawl |
| satyr [in data] | regular | 3-7 | humanoid | fey | 0 | pipes make monsters dance (confused) | myth, Crawl |
| centaur | regular | 12-20 | taur (new) | humanoid, animal | 0 | fast archer that keeps its distance (Brogue) | myth, Brogue |
| minotaur [in data] | regular | 16-24 | humanoid, 2x1 | monstrous, giant | -6 | lives in a maze; charges in straight lines | myth, Angband |
| cyclops [in data] | regular | 18-26 | humanoid, 2x2 | giant | -6 | one eye: blind it and it gropes | myth |
| gorgon | regular | 22-30 | serpent | monstrous | -8 | petrifying gaze: reflect it or look away | myth |
| chimera [in data] | regular | 20-28 | many-headed (new), 2x2 | monstrous | -6 | lion, goat and snake heads, fire breath | myth, Crawl |
| manticore [in data] | regular | 18-26 | quadruped, 2x1 | monstrous | -6 | tail spikes as a ranged volley | myth, Crawl |
| empusa | regular | 14-20 | humanoid | demon | -8 | one bronze leg; fades when insulted | myth |
| lamia | regular | 16-24 | serpent | monstrous | -8 | lures and drains | myth |
| siren | regular | 14-20 | winged humanoid | monstrous, bird | -6 | song pulls you toward her across hazards | myth |
| stymphalian bird | regular | 12-18 | avian | animal, bird | -4 | bronze feathers fired like arrows; rattles scare them | myth |
| bronze automaton (Talos type) [in data] | regular | 22-30 | humanoid, 2x2 | construct | 0 | one vein: pull the bronze nail | myth |
| skeleton warrior (spartoi) [in data] | tier (undead) | 6-12 | humanoid | undead | -4 | sprout from dragon teeth: more when you sow them | myth |
| hydra | tier (hydras) | 6-36 | many-headed (new) | monstrous | -4 | heads regrow as two unless burned (Crawl) | myth, Crawl |
| Lernaean Hydra [in data] | unique | 25-28 | many-headed (new), 3x3 | monstrous | -8 | nine heads, one immortal: bury it under a rock | myth |
| Nemean Lion [in data] | unique | 10-13 | quadruped, 2x1 | animal, feline | 0 | weapons don't cut it: strangle it (grapple); counts as feline | myth |
| Medusa | unique | 27-30 | serpent | monstrous | -10 | gaze petrifies; her head is an item | myth, NetHack |
| Cerberus [in data] | unique | 33-36 | many-headed (new), 2x2 | canine, demon | -10 | three heads; music puts him to sleep | myth, NetHack |
| Orthrus [in data] | unique | 18-21 | quadruped, two heads | canine | -6 | two-headed dog, Cerberus's brother | myth |
| Polyphemus [in data] | unique | 18-22 | humanoid, 2x2 | giant | -6 | hide under a sheep; tell him your name is Nobody | myth |
| the Minotaur of Crete [in data] | unique | 20-23 | humanoid, 2x1 | monstrous | -8 | the labyrinth level; follow the thread out | myth |
| Scylla | unique | 34-37 | many-headed (new), 3x3 | monstrous | -10 | six heads each take an ally | myth |
| Charybdis | unique | 35-38 | tentacled (new), 3x3 | monstrous | 0 | whirlpool pulls everything in | myth |
| Typhon, Father of Monsters | unique | 47-50 | many-headed (new), 4x4 | monstrous, giant | -18 | a hundred serpent heads; summons his children | myth |
| Echidna, Mother of Monsters | unique | 40-43 | serpent, 2x2 | monstrous | -12 | spawns hydras, chimeras and dogs | myth |
| Kronos, Lord of the Titans [in data] | unique | 45-48 | humanoid, 3x3 | titan, giant | -12 | eats his children; scythe | Angband 3.0 d87 |
| Atlas | unique | 37-40 | humanoid, 3x3 | titan, giant | 0 | holds up the sky: if he drops it, the ceiling falls | Angband 3.0 d76 |
| Prometheus | unique | 32-35 | humanoid, 2x2 | titan | +6 | chained; free him for fire | myth |
| Hades | unique | 42-45 | humanoid | god, undead | -2 | helm of darkness: invisible | myth |
| Thanatos | unique | 39-42 | winged humanoid | god, undead | 0 | gentle death: instant kill if you sleep near him | myth |
| Arachne [in data] | unique | 16-19 | spider (Ovid's; Crawl's half-woman would be `arms = 2`) | spider | -6 | weaves webs that show pictures (and trap you) | myth, Crawl |
| Achilles [in data] | unique | 23-26 | humanoid | human, holy | +4 | only his heel can be hurt (a body part target) | myth |
| Talos of Crete [in data] | unique | 26-29 | humanoid, 2x2 | construct, giant | 0 | bronze giant throws boulders | myth |
| Hermes, the Messenger | unique | 29-32 | humanoid | god, olympian | +2 | winged sandals: moves three times a turn; steals and is gone | myth |
| Dionysus | unique | 24-27 | humanoid | god, olympian | -4 | wine madness: monsters near him fight each other | myth |
| Aphrodite | unique | 30-33 | humanoid | god, olympian | 0 | charm: you can't attack her for a few turns; Ares comes if she is hurt | myth |
| Artemis, the Huntress | unique | 33-36 | humanoid | god, olympian | +4 | silver arrows from out of sight; her hounds track by scent | myth |
| Apollo | unique | 35-38 | humanoid | god, olympian | +6 | plague arrows and blinding light; heals himself | myth |
| Hephaestus, the Smith [in data] | unique | 34-37 | humanoid | god, olympian | +4 | golden automatons fight for him; nets of bronze | myth |
| Demeter | unique | 31-34 | humanoid | god, olympian | +4 | grows grass and grain: the level becomes overgrown | myth |
| Ares, God of War [in data] | unique | 38-41 | humanoid | god, olympian | -10 | bloodlust: stronger every time something dies near him; his sons Fear and Terror | myth |
| Athena, Lady of Wisdom [in data] | unique | 41-44 | humanoid | god, olympian | +10 | aegis shield petrifies (Medusa's head); counters your last move | myth |
| Poseidon, Lord of the Sea [in data] | unique | 43-46 | humanoid, 2x2 | god, olympian | 0 | trident quakes; floods the level and calls sea monsters | myth |
| Hera, Queen of the Gods | unique | 42-45 | humanoid | god, olympian | +6 | jealousy: curses you and sends monsters after you for the rest of the level | myth |
| Zeus, King of the Gods | unique | 47-50 | humanoid, 2x2 | god, olympian | +8 | thunderbolts chain through water and metal; shapeshifts (bull, swan, eagle) | myth |
| Atalanta [in data] | unique | 12-16 | humanoid | human, humanoid, hero | +4 | the fastest runner; golden apples distract her | myth |
| Jason | unique | 16-20 | humanoid | human, humanoid, hero | +5 | the Argonauts come with him; sows dragon's teeth into soldiers | myth |
| Theseus [in data] | unique | 18-22 | humanoid | human, humanoid, hero | +6 | the Minotaur's killer; Ariadne's thread: never lost in a maze | myth |
| Perseus | unique | 20-24 | humanoid | human, humanoid, hero | +7 | Medusa's head petrifies; mirror shield reflects gazes | myth |
| Hippolyta [in data] | unique | 20-24 | humanoid | human, humanoid | +2 | Amazon queen; her girdle grants strength | myth |
| Odysseus | unique | 22-26 | humanoid | human, humanoid, hero | +4 | cunning: traps, disguises, the "Nobody" trick | myth |
| Heracles [in data] | unique | 26-30 | humanoid | human, god, hero | +8 | the Nemean lion's skin can't be cut; his twelve labours are quests | myth |

## Alice in Wonderland and Through the Looking-Glass

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| playing-card soldier [in data] | regular | 10-18 | humanoid | construct, wonderland | +2 | flat: hard to hit side-on; shuffles places | Carroll |
| bandersnatch [in data] | regular | 20-28 | quadruped, 2x1 | monstrous, wonderland | -6 | frumious: very fast, snaps | Carroll, Angband |
| jubjub bird | regular | 14-22 | avian | bird, wonderland | -4 | desperate: shrieks wake the level | Carroll |
| borogove / mome rath (cut?) | regular | 4-8 | avian | wonderland | 0 | flavour only | Carroll |
| tove | regular | 3-8 | quadruped | wonderland | 0 | gyres and gimbles: digs holes | Carroll |
| flamingo croquet mallet (cut?) | regular | 8-12 | avian | bird, wonderland | 0 | a joke more than a monster | Carroll |
| The White Rabbit | unique | 2-5 | quadruped | animal, wonderland | +2 | always late: runs away; follow him to a hidden level | Carroll |
| The Cheshire Cat | unique | 18-21 | quadruped | feline, fey, wonderland | 0 | fades until only the grin is left; counts as feline | Carroll |
| The Mad Hatter | unique | 14-17 | humanoid | human, wonderland | 0 | tea party: time stops at six o'clock (no turns pass) | Carroll |
| The March Hare | unique | 13-16 | quadruped | animal, wonderland | 0 | with the Hatter; throws teapots | Carroll |
| The Caterpillar | unique | 8-11 | serpent | insect, wonderland | 0 | mushroom: one side makes you grow, the other shrink | Carroll |
| Tweedledum and Tweedledee | unique (two) | 15-18 | humanoid | human, wonderland | 0 | argue and fight each other; a crow scares them | Carroll |
| The Walrus and the Carpenter | unique (two) | 17-20 | quadruped / humanoid | wonderland | -4 | lure monsters away and eat them | Carroll |
| Humpty Dumpty | unique | 12-14 | humanoid | wonderland | 0 | sits on a wall; knock him off and he shatters | Carroll |
| The Duchess | unique | 10-13 | humanoid | human, wonderland | -2 | her baby turns into a pig | Carroll |
| The Queen of Hearts | unique | 24-27 | humanoid | human, wonderland | -6 | "Off with their heads!": orders card soldiers to behead | Carroll |
| The Red Queen | unique | 26-29 | humanoid | wonderland | -4 | you must keep running to stay in place (forced movement) | Carroll |
| The White Knight | unique | 19-22 | humanoid | human, wonderland | +4 | keeps falling off his horse; drops odd inventions | Carroll |
| The Jabberwock [in data] | unique | 31-34 | dragon (new), 2x2 | dragon, wonderland | -10 | jaws that bite, claws that catch; a vorpal blade beheads it in one stroke (NetHack) | Carroll, NetHack, Angband |
| Alice | unique | 10-14 | humanoid | human, wonderland, hero | +6 | "eat me", "drink me": grows huge or tiny | Carroll |
| The White Queen | unique | 26-29 | humanoid | wonderland | +6 | lives backwards: undoes what happened last turn | Carroll |

## Grimm and European fairy tales

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| The Big Bad Wolf [in data] | unique | 2-5 | quadruped | canine | -6 | huffs: knocks down doors and flimsy walls; disguises himself | Grimm, Perrault |
| enchanted frog (cut?) | regular | 1-3 | quadruped | animal | 0 | kiss it: a prince (ally) or nothing | Grimm |
| gingerbread house (mimic) | regular | 8-14 | ooze | construct | -4 | a room that eats you; candy lures | Grimm |
| wild huntsman | regular | 20-28 | humanoid | undead, fey | -6 | the wild hunt rides across the level once | folk (Germany) |
| nixie | regular | 8-14 | humanoid | fey | -4 | drags you into water; music | Grimm |
| kobold (household) | regular | 3-8 | humanoid | fey | 0 | helpful if fed, a menace if insulted | folk (Germany) |
| changeling | regular | 6-12 | humanoid | fey | -2 | pretends to be an ally | folk |
| The Witch of the Gingerbread House | unique | 5-8 | humanoid | human, cursed | -8 | fattens captives; push her into her own oven | Grimm (Hansel and Gretel) |
| Rumpelstiltskin | unique | 11-14 | humanoid | fey | -4 | spins straw into gold; say his name and he tears himself apart | Grimm |
| Baba Yaga | unique | 23-26 | humanoid | human, cursed | -6 | house on chicken legs moves; pestle and mortar flight | myth (Slavic) |
| The Pied Piper of Hamelin | unique | 9-12 | humanoid | human, fey | -4 | pipe calls every rat on the level, then your allies | legend (Germany) |
| The Erl-King | unique | 21-24 | humanoid | fey | -8 | only the young (low level) can see him | Goethe, folk |
| The Snow Queen | unique | 25-28 | humanoid | fey | -6 | mirror shard in your eye: you see allies as enemies | Andersen |
| The Juniper Tree's bird | unique | 13-15 | avian | bird, fey | +4 | sings who murdered whom: reveals the kill log | Grimm |
| Bluebeard [in data] | unique | 16-19 | humanoid | human | -10 | the locked room: open it and he knows | Perrault |
| Puss in Boots | unique | 7-10 | quadruped | feline, fey | +2 | talks the ogre into turning into a mouse; counts as feline | Perrault |
| The Ogre of the Castle | unique | 8-11 | humanoid, 2x1 | giant | -6 | shapeshifts on a dare | Perrault |
| Jack's Giant (Blunderbore) [in data] | unique | 14-17 | humanoid, 3x3 | giant | -6 | "fee-fi-fo-fum": smells you through stealth | English folk |
| Hansel and Gretel | unique (two) | 3-6 | humanoid | human, hero | +5 | breadcrumb trail; push witches into ovens | Grimm |
| The Huntsman [in data] | unique | 6-10 | humanoid | human, humanoid, hero | +4 | spares those who beg; cuts wolves open | Grimm |
| The Brave Little Tailor | unique | 8-12 | humanoid | human, humanoid, hero | +3 | "seven at one blow": tricks giants into fighting each other | Grimm |
| Jack the Giant Killer | unique | 12-16 | humanoid | human, humanoid, hero | +5 | cap of knowledge, coat of darkness, shoes of swiftness | English folk |

## Gothic, literary and historical

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| vampire [in data] | tier (undead) | 24-31 | humanoid | undead, vampire | -12 | drains; turns to mist or bats; no reflection | Angband, Brogue, myth |
| werewolf [in data] | regular | 14-22 | humanoid / quadruped | human, canine, cursed | -8 | silver hurts; bite passes on the curse | myth, NetHack |
| ghoul [in data] | tier (undead) | 8-16 | humanoid | undead | -8 | paralysing claws; eats corpses to heal | Angband, myth |
| banshee | regular | 12-18 | incorporeal (new) | undead, fey | -6 | wail: drains HP from everyone who hears | myth (Irish), Angband |
| flesh golem [in data] | regular | 10-16 | humanoid | construct | 0 | lightning heals it | myth, D&D |
| Dracula, Lord of Vampires [in data] | unique | 36-39 | humanoid | undead, vampire | -16 | castle level; coffins must be found and sanctified or he returns | Stoker |
| Vlad the Impaler [in data] | unique | 22-25 | humanoid | human | -10 | impales: leaves spikes on the floor | history, NetHack |
| Countess Bathory [in data] | unique | 19-22 | humanoid | human, cursed | -10 | bathes in blood to heal | history |
| Frankenstein's Creature [in data] | unique | 18-21 | humanoid, 2x1 | construct | 0 | not evil unless attacked first; fire frightens him | Shelley |
| Mr. Hyde [in data] | unique | 13-16 | humanoid | human, cursed | -8 | turns back into Dr. Jekyll (harmless) at random | Stevenson |
| Nostradamus, the Seer | unique | 20-23 | humanoid | human | 0 | sees the future: dodges the first blow each fight, warns of the next level | history |
| Rasputin | unique | 18-21 | humanoid | human, cursed | -6 | survives poison, stabbing and drowning: four lives | history |
| Faust and Mephistopheles | unique (two) | 28-31 | humanoid | human, demon | -10 | offers a pact | Goethe, legend |
| The Phantom of the Opera | unique | 16-19 | humanoid | human | -4 | drops the chandelier; trapdoors | Leroux |
| Sweeney Todd [in data] | unique | 10-13 | humanoid | human | -10 | barber's chair trapdoor | penny dreadful |
| Moby Dick | unique | 28-31 | fish (new), 4x4 | animal | 0 | rams boats; a level with an underground lake | Melville |
| The Kraken of Tennyson | unique | 41-44 | tentacled (new), 4x4 | monstrous | 0 | sleeps until the end; rises once | Tennyson |
| Dorian Gray | unique | 17-20 | humanoid | human, cursed | -8 | damage goes to his portrait: destroy it | Wilde |
| Sherlock Holmes | unique | 20-24 | humanoid | human, humanoid, hero | +6 | sees through disguises and invisibility; deduces your build | Conan Doyle |
| Abraham Van Helsing | unique | 30-34 | humanoid | human, humanoid, hero | +8 | stakes, garlic and holy water: deadly to vampires | Stoker |

## Lovecraft

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| deep one [in data] | regular | 12-20 | humanoid | aberration, aquatic | -8 | come out of the water in groups; hybrids pass as human | Lovecraft |
| ghast [in data] | regular | 10-16 | quadruped | aberration | -6 | can't stand light | Lovecraft |
| nightgaunt | regular | 14-22 | winged humanoid | aberration | -4 | faceless; tickles: you drop what you hold | Lovecraft |
| mi-go | regular | 22-30 | arthropod | aberration | -8 | takes your brain in a jar (an item) | Lovecraft |
| shoggoth [in data] | regular | 30-40 | ooze, 3x3 | aberration, ooze | -10 | "Tekeli-li!": eyes and mouths form and burst | Lovecraft, Crawl |
| byakhee | regular | 24-32 | winged humanoid | aberration | -8 | flies between levels with a rider | Lovecraft |
| hound of Tindalos | regular | 32-40 | quadruped | aberration | -12 | comes through corners: never stand in one | Long, Lovecraft circle |
| star vampire | regular | 30-38 | incorporeal (new) | aberration | -10 | invisible until it feeds on you | Bloch |
| elder thing | regular | 26-34 | arthropod, 2x1 | aberration | 0 | ancient engineers; their ruins hold tech | Lovecraft |
| dark young [in data] | regular | 34-42 | tree (new), 2x2 | aberration, plant | -12 | tree of tentacles, Shub-Niggurath's child | Lovecraft circle |
| Dagon, Father of Deep Ones [in data] | unique | 30-33 | humanoid, 3x3 | aberration, god | -12 | rises from the flooded part of the level | Lovecraft |
| Hydra, Mother of Deep Ones | unique | 30-33 | humanoid, 3x3 | aberration, god | -12 | (pairs with Dagon) | Lovecraft |
| Nyarlathotep, the Crawling Chaos | unique | 44-47 | humanoid | aberration, god | -16 | a thousand forms: disguised as another monster or an NPC | Lovecraft |
| The Black Pharaoh | unique | 33-36 | humanoid | aberration, god | -14 | Nyarlathotep's Egyptian mask (could replace him early) | Lovecraft (Bloch) |
| Shub-Niggurath, the Black Goat | unique | 45-48 | tentacled (new), 4x4 | aberration, god | -16 | spawns dark young every few turns | Lovecraft circle |
| Yog-Sothoth, the Gate | unique | 48-50 | eye (new), 4x4 | aberration, god | -18 | globes: teleports everything on the level | Lovecraft |
| Cthulhu | unique | 49-50 | winged humanoid, 4x4 | aberration, god | -18 | dreams: sleepers on the level go mad; he regrows | Lovecraft |
| Hastur, the Unspeakable | unique | 43-46 | humanoid | aberration, god | -16 | say his name three times (a scroll) and he appears | Bierce, Chambers |
| The King in Yellow | unique | 35-38 | humanoid | aberration | -14 | reading his play drives you mad (an item) | Chambers |
| Herbert West [in data] | unique | 15-18 | humanoid | human | -8 | reanimates the dead you leave behind; brings some with him (escorts, later) | Lovecraft |
| Wilbur Whateley | unique | 21-24 | humanoid | human, aberration | -10 | his invisible twin follows | Lovecraft |
| Great Race of Yith | regular | 28-36 | arthropod (cone), 2x2 | aberration | 0 | swaps minds with you for a turn | Lovecraft |
| Dr. Henry Armitage | unique | 22-26 | humanoid | human, humanoid, hero | +5 | reads the spell that makes the invisible visible | Lovecraft |
| Randolph Carter | unique | 24-28 | humanoid | human, humanoid, hero | +4 | walks through dreams: appears anywhere on the level | Lovecraft |
| Nodens, Lord of the Great Abyss | unique | 40-44 | humanoid | god, hero | +6 | rides a seashell chariot; nightgaunts serve him | Lovecraft |

## Celtic, Slavic, Mesopotamian, African and others

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| redcap [in data] | regular | 6-12 | humanoid | fey, goblin | -8 | dips its cap in your blood to heal | myth (Border Scots) |
| kelpie | regular | 10-16 | quadruped | fey | -6 | a horse that drowns its rider; bridle it to tame it | myth (Scottish) |
| sluagh | regular | 14-20 | swarm (new) | undead | -8 | flock of the restless dead; come from the west | myth (Irish) |
| dullahan | regular | 20-28 | humanoid | undead, fey | -10 | headless rider; gold scares it | myth (Irish) |
| fomorian [in data] | regular | 22-30 | humanoid, 2x1 | giant | -8 | one eye, one arm, one leg | myth (Irish) |
| Balor of the Evil Eye | unique | 34-37 | humanoid, 3x3 | giant | -12 | his eye opens slowly (telegraphed) and kills | myth (Irish) |
| The Morrigan | unique | 31-34 | winged humanoid | god, bird | -4 | crow: appears before a death | myth (Irish) |
| Cu Chulainn [in data] | unique | 24-27 | humanoid | human, holy | +4 | warp-spasm berserk; Gae Bolg spear | myth (Irish) |
| leshy | regular | 14-22 | tree (new) | fey, plant | 0 | leads you in circles (forest maze) | myth (Slavic) |
| rusalka | regular | 10-16 | humanoid | undead, fey | -6 | drowned maiden; tickles to death | myth (Slavic) |
| vodyanoy | regular | 12-18 | humanoid | fey | -6 | grandfather of the water; drowns the proud | myth (Slavic) |
| strigoi | regular | 16-24 | humanoid | undead, vampire | -10 | rises from its grave each night | myth (Romanian) |
| Koschei the Deathless | unique | 33-36 | humanoid | undead | -14 | his death is in a needle in an egg in a duck in a hare | myth (Slavic) |
| Zmey Gorynych [in data] | unique | 27-30 | many-headed (new), 3x3 | dragon | -10 | three heads, fire | myth (Slavic) |
| Chernobog [in data] | unique | 38-41 | humanoid, 2x2 | god | -14 | the black god (Fantasia's mountain) | myth (Slavic) |
| lamassu [in data] | regular | 22-30 | winged humanoid (bull), 2x2 | holy, construct | +8 | gate guardian: blocks a doorway | myth (Assyrian) |
| scorpion man [in data] | regular | 18-26 | taur (new) | monstrous | -4 | guards the mountain gate | myth (Babylonian) |
| gallu demon | regular | 20-28 | humanoid | demon | -10 | drags people to the underworld | myth (Sumerian) |
| Humbaba, Guardian of the Cedar Forest | unique | 21-24 | humanoid, 2x2 | giant, monstrous | 0 | seven auras: strip them one by one | myth (Gilgamesh) |
| The Bull of Heaven [in data] | unique | 27-30 | quadruped, 3x3 | holy, monstrous | 0 | each snort opens a pit | myth (Gilgamesh) |
| Pazuzu, Lord of the Wind Demons | unique | 40-43 | winged humanoid | demon | -14 | winds push you around | myth (Assyrian), Angband d82 |
| Lamashtu | unique | 36-39 | winged humanoid | demon | -14 | Pazuzu's enemy: he fights her if both appear | myth (Mesopotamian) |
| Ereshkigal, Queen of the Underworld | unique | 42-45 | humanoid | god, undead | -6 | seven gates: drop an item at each | myth (Sumerian) |
| Kingu | unique | 38-41 | humanoid, 2x2 | god, monstrous | -12 | holds the Tablet of Destinies | myth (Babylonian) |
| Anansi, the Spider | unique | 12-15 | arthropod | fey, spider | 0 | trickster: steals stories (your spells) | myth (Akan) |
| Mokele-mbembe [in data] | unique | 26-29 | quadruped, 4x4 | animal | 0 | lives in the river; overturns boats | folklore (Congo) |
| impundulu | regular | 18-24 | avian | bird, undead | -8 | lightning bird; vampire | myth (Xhosa, Zulu) |
| tokoloshe | regular | 6-12 | humanoid | fey | -6 | invisible after drinking water; raise your bed | myth (Zulu, Xhosa) |
| ninki nanka | regular | 22-30 | dragon (new), 2x2 | dragon | -6 | seeing it makes you ill | myth (West Africa) |
| Eshu | unique | 22-25 | humanoid | god | 0 | the crossroads: chooses which way you go | myth (Yoruba) |
| djinni [in data] | regular | 20-27 | humanoid without legs (incorporeal (new) later) | fey | 0 | grants a wish if bound; otherwise fights | myth (Arabian), NetHack |
| efreeti [in data] | regular | 22-29 | humanoid | demon, elemental (no fire tag yet) | -8 | fire; ally from Brogue's legendary altar | myth, Brogue |
| roc [in data] | regular | 28-36 | avian, 3x3 | animal, bird | 0 | picks you up and drops you | myth (Arabian), Angband |
| ghul | regular | 14-20 | humanoid | demon, undead | -8 | shapeshifts; desert graves | myth (Arabian) |
| Iblis | unique | 45-48 | humanoid | demon | -18 | refused to bow; whispers temptation | myth (Islamic) |
| grue | regular | 10-30 | incorporeal (new) | monstrous | -6 | "It is pitch black. You are likely to be eaten by a grue.": only spawns and moves in darkness; light keeps it away | Zork (Infocom), NetHack |
| Aladdin | unique | 8-12 | humanoid | human, hero | +3 | rubs the lamp: a djinn fights for him once | Arabian Nights |
| Vasilisa the Wise | unique | 10-14 | humanoid | human, hero | +6 | a magic doll warns her; Baba Yaga's foe | myth (Slavic) |
| Sinbad the Sailor [in data] | unique | 12-16 | humanoid | human, humanoid, hero | +4 | seven voyages: survives anything at sea | Arabian Nights |
| Sir Gawain [in data] | unique | 22-26 | humanoid | human, humanoid, hero | +8 | his strength grows toward noon and fades after | Arthurian |
| Ilya Muromets [in data] | unique | 20-24 | humanoid | human, humanoid, hero | +8 | sat still for 33 years, then rose unstoppable | myth (Russian) |
| Enkidu [in data] | unique | 24-28 | humanoid | human, animal, hero | +4 | wild man: animals follow him | myth (Gilgamesh) |
| Sundiata Keita [in data] | unique | 24-28 | humanoid | human, humanoid, hero | +8 | the Lion King of Mali; beats a sorcerer-king | epic (Mali) |
| Dobrynya Nikitich [in data] | unique | 26-30 | humanoid | human, humanoid, hero | +8 | dragon slayer: Zmey Gorynych's foe | myth (Russian) |
| Fionn mac Cumhaill [in data] | unique | 26-30 | humanoid | human, humanoid, hero | +7 | bites his thumb for knowledge: knows your weakness | myth (Irish) |
| Sir Lancelot [in data] | unique | 28-32 | humanoid | human, humanoid, hero | +8 | the best knight alive: parries almost everything | Arthurian |
| Sir Galahad [in data] | unique | 30-34 | humanoid | human, humanoid, hero | +14 | pure: evil magic fails against him | Arthurian |
| Gilgamesh [in data] | unique | 30-34 | humanoid | human, god, hero | +6 | two-thirds god; carries a plant that heals | myth (Gilgamesh) |
| King Arthur [in data] | unique | 34-38 | humanoid | human, humanoid, hero | +12 | Excalibur; its scabbard stops all bleeding | Arthurian |
| Shango [in data] | unique | 36-40 | humanoid | god, hero | +6 | thunder axe; lightning | myth (Yoruba) |
| Merlin | unique | 38-42 | humanoid | human, fey, hero | +6 | lives backwards in time; shapeshifts | Arthurian |
| Marduk | unique | 46-49 | humanoid | god, hero | +12 | Tiamat's slayer: winds and a net | myth (Babylonian) |

## More domains

Domains added after the first pass, mostly with uniques for the middle depths. The game's
`Mythology` list (`crates/soulband-core/src/data/mod.rs`) will need new values when these move
into data (arthurian, persian, finnish, polynesian, shakespeare, and so on); until then they fit
under the closest existing one.

### Arthurian

King Arthur, Lancelot, Gawain, Galahad and Merlin are in the section above.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| The Black Knight [in data] | unique | 8-11 | humanoid | human, humanoid | -4 | guards a ford and makes you joust to cross | Arthurian |
| Sir Bedivere [in data] | unique | 12-16 | humanoid | human, humanoid, hero | +8 | fights one-handed; returns Excalibur to the lake | Arthurian |
| The Questing Beast | unique | 14-18 | quadruped, 2x1 | monstrous | -2 | serpent's head, leopard's body; never caught: flees and comes back | Arthurian (Malory) |
| Sir Percival [in data] | unique | 16-20 | humanoid | human, humanoid, hero | +10 | raised in the forest, too innocent for illusions to work on him | Arthurian |
| The Green Knight | unique | 20-24 | humanoid, 1x2 | fey, giant | 0 | the beheading game: he picks his head back up, and a level later swings at yours | Sir Gawain and the Green Knight |
| The Red and White Dragons | unique (two) | 26-30 | dragon (new), 2x2 | dragon | 0 | sleep under Vortigern's tower; wake them and they fight each other | Arthurian (Merlin) |
| Nimue, the Lady of the Lake | unique | 28-32 | humanoid | fey, hero | +6 | gives or takes back a sword; seals Merlin in a tree | Arthurian |
| Morgan le Fay | unique | 30-34 | humanoid | human, fey | -8 | steals Excalibur's scabbard; illusions of herself | Arthurian |
| Mordred [in data] | unique | 36-40 | humanoid | human, humanoid | -12 | the traitor: if King Arthur is on the level, they kill each other | Arthurian |

### Dante's Inferno

Cerberus, Geryon and Lucifer are in other sections; Dante's Geryon is the image of fraud with
an honest man's face and a scorpion's tail.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Charon | unique | 21-24 | humanoid | undead, demon | -6 | the ferryman: pay a coin or he won't take you across the water | Dante, Greek myth |
| Phlegyas | unique | 24-27 | humanoid | demon | -8 | boatman of the Styx; rams you into the swamp | Dante |
| The Malebranche | unique (band) | 28-32 | winged humanoid | demon | -10 | ten hook-wielding demons who keep sinners under the boiling pitch; they lie about the bridges | Dante |
| Virgil, the Guide | unique | 30-34 | humanoid | human, undead, hero | +6 | shows you the way down (reveals the stairs) but can't go up into heaven | Dante |
| Minos, Judge of the Damned | unique | 30-33 | humanoid, 2x2 | demon | -10 | coils his tail around himself: you are sent down that many levels | Dante |
| Antaeus [in data] | unique | 33-36 | humanoid, 3x3 | giant | -6 | stronger while touching the ground: lift him (levitation) to beat him | Dante, Greek myth |
| Nimrod | unique | 34-37 | humanoid, 3x3 | giant | -8 | chained giant at the pit's edge who speaks only nonsense ("Raphel mai amech zabi almi") | Dante |
| Count Ugolino | unique | 38-41 | humanoid | undead, human | -10 | frozen to the neck in the ice, gnawing a head | Dante |
| Beatrice | unique | 46-49 | winged humanoid | holy, hero | +16 | met only on the way up (an ascent through Paradise) | Dante |

### Persian (Shahnameh and Zoroastrian)

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| div [in data] | regular | 18-26 | humanoid, 2x1 | demon, giant | -8 | demon-giants; some turn into wind | myth (Persian) |
| Kaveh the Blacksmith | unique | 14-18 | humanoid | human, humanoid, hero | +8 | raises his leather apron as a banner: allies rally | Shahnameh |
| Rakhsh | unique | 22-26 | quadruped, 2x1 | animal, hero | +6 | Rostam's horse: fights for you while you sleep | Shahnameh |
| Rostam [in data] | unique | 26-30 | humanoid | human, humanoid, hero | +8 | rides Rakhsh; slew the White Demon | Shahnameh |
| Div-e Sepid, the White Demon [in data] | unique | 27-30 | humanoid, 2x2 | demon, giant | -12 | blinds whole armies; his blood cures the blindness | Shahnameh |
| Afrasiab [in data] | unique | 28-31 | humanoid | human | -10 | the Turanian king; hides in a cave under a lake | Shahnameh |
| Zahhak, the Serpent King [in data] | unique | 32-36 | humanoid | human, demon, snake | -14 | a snake grows from each shoulder and must be fed brains | Shahnameh |
| Fereydun [in data] | unique | 34-38 | humanoid | human, humanoid, hero | +12 | ox-headed mace; binds Zahhak under Mount Damavand instead of killing him | Shahnameh |
| The Simurgh | unique | 36-40 | avian, 3x3 | bird, holy, hero | +8 | burn one of her feathers and she comes to heal you | Shahnameh |
| Azhi Dahaka [in data] | unique | 44-47 | many-headed (new), 3x3 | dragon, demon | -18 | three heads, six eyes; wound him and snakes and scorpions pour out | myth (Zoroastrian) |
| Ahriman (Angra Mainyu) | unique | 47-49 | humanoid | god, demon | -20 | the destroyer; a final-boss candidate | myth (Zoroastrian) |

### Finnish (Kalevala)

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| hiisi [in data] | regular | 10-16 | humanoid | fey, goblin | -6 | forest goblins of the sacred groves | Finnish folklore |
| Joukahainen | unique | 12-15 | humanoid | human | -2 | challenges you to a singing duel; loses and sinks into the swamp | Kalevala |
| Kullervo [in data] | unique | 18-22 | humanoid | human, cursed | -6 | cursed from birth: everything he does goes wrong; berserk | Kalevala |
| Lemminkainen | unique | 20-24 | humanoid | human, hero | +2 | killed and sewn back together by his mother: returns once | Kalevala |
| Ilmarinen | unique | 26-30 | humanoid | human, hero | +6 | the smith who forged the sky and the Sampo; mends your gear | Kalevala |
| Iku-Turso | unique | 30-34 | tentacled (new), 3x3 | monstrous | -8 | rises from the sea with a thousand horns | Kalevala |
| Louhi, Mistress of Pohjola | unique | 34-38 | humanoid / avian | human, fey | -10 | steals the sun and moon (the level goes dark); becomes a giant eagle | Kalevala |
| Vainamoinen | unique | 36-40 | humanoid | human, fey, hero | +8 | sings his enemies into the swamp up to their necks | Kalevala |
| Tuonetar | unique | 38-41 | humanoid | god, undead | -10 | queen of Tuonela; offers a drink of forgetting | Kalevala |

### Arabian Nights

The djinn, ifrit, roc, ghul, Iblis, Aladdin and Sinbad are in the section above.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Ali Baba | unique | 6-10 | humanoid | human, hero | +3 | knows the password to the thieves' cave | Arabian Nights |
| The Captain of the Forty Thieves | unique | 10-13 | humanoid | human, humanoid | -6 | "Open, sesame": a secret door to his treasure cave; his men hide in oil jars | Arabian Nights |
| Morgiana | unique | 12-16 | humanoid | human, hero | +6 | pours boiling oil into the jars; dances with a dagger | Arabian Nights |
| The Old Man of the Sea | unique | 14-17 | humanoid | fey | -6 | climbs on your back and won't let go (get him drunk) | Arabian Nights (Sinbad) |
| The Maghrebi Sorcerer | unique | 18-21 | humanoid | human | -8 | "new lamps for old": swaps one of your items for a worse one | Arabian Nights (Aladdin) |
| Scheherazade | unique | 20-24 | humanoid | human, hero | +8 | tells a story: monsters stop to listen | Arabian Nights |
| marid [in data] | regular | 26-34 | humanoid | fey | -4 | the mightiest djinn; water | myth (Arabian) |

### Russian byliny

Ilya Muromets, Dobrynya Nikitich, Baba Yaga, Koschei and Zmey Gorynych are in the section above.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Nightingale the Robber | unique | 12-15 | humanoid | human | -8 | nests in an oak; his whistle knocks you flat and fells trees | bylina (Ilya Muromets) |
| Sadko | unique | 14-18 | humanoid | human, hero | +4 | his gusli makes the Sea Tsar dance | bylina |
| Alyosha Popovich | unique | 18-22 | humanoid | human, humanoid, hero | +5 | the cunning bogatyr: wins by tricks | bylina |
| Tugarin Zmeyevich | unique | 24-27 | humanoid, 2x2 | dragon, human | -10 | serpent-knight on paper wings: rain ruins them | bylina (Alyosha Popovich) |
| Idolishche Poganoye [in data] | unique | 28-31 | humanoid, 2x2 | giant | -8 | the gluttonous idol: eats a whole ox at a sitting | bylina |
| The Sea Tsar | unique | 32-35 | humanoid, 2x2 | god, fey | -2 | dances to music and raises storms | bylina (Sadko) |

### Polynesian

Many of these figures still matter in living Hawaiian and Maori tradition; keep them
respectful.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Nanaue, the Shark-Man [in data] | unique | 15-18 | humanoid | animal, cursed | -6 | a shark's mouth on his back, hidden under a cape | Hawaiian legend |
| taniwha | regular | 16-24 | serpent | monstrous | 0 | guardian of a river: hostile to those who disrespect it | Maori |
| mo'o [in data] | regular | 18-26 | serpent | monstrous | -4 | giant lizards that guard pools | Hawaiian |
| Kamapua'a | unique | 20-23 | quadruped / humanoid | god, animal | 0 | the hog god; Pele's rival | Hawaiian |
| Maui | unique | 22-26 | humanoid | fey, hero | +2 | trickster with a magic fishhook: hauls up land; snares the sun | Polynesian |
| Kupe | unique | 22-26 | humanoid | human, hero | +6 | the navigator who chased the great octopus | Maori |
| Te Wheke-a-Muturangi | unique | 26-29 | tentacled (new), 3x3 | monstrous | -6 | the great octopus | Maori |
| Pele | unique | 34-37 | humanoid | god, fire | -2 | lava follows her anger | Hawaiian |
| Hine-nui-te-po | unique | 40-43 | humanoid | god, undead | 0 | goddess of night and death; Maui died trying to pass through her | Maori |

### Australian folklore

Only bush folklore here. The Rainbow Serpent and other Dreaming beings are sacred to living
Aboriginal peoples, so they are left out.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| drop bear (cut?) | regular | 3-8 | quadruped | animal | 0 | a joke for tourists: drops from trees onto your head | Australian joke |
| min min light | regular | 10-16 | incorporeal (new) | fey | 0 | a floating light that leads travellers astray | Australian folklore |
| yowie [in data] | regular | 12-18 | humanoid, 1x2 | animal | 0 | Australia's Bigfoot | Australian folklore |
| bunyip [in data] | regular | 14-22 | quadruped, 2x2 | monstrous | -4 | lurks in billabongs; booms at night | Australian folklore |

### South American

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Saci | unique | 6-9 | humanoid | fey | -2 | one-legged trickster in a red cap; rides whirlwinds and ties knots | Brazilian folklore |
| Pombero | unique | 8-11 | humanoid | fey | -2 | night spirit: leave him gifts or he plays tricks | Guarani folklore |
| curupira | regular | 10-16 | humanoid | fey | 0 | feet turned backwards: its tracks lead the wrong way; punishes hunters | Brazilian folklore |
| chonchon | regular | 14-20 | avian | undead | -8 | a sorcerer's flying head with ears for wings | Mapuche folklore |
| El Silbon | unique | 16-19 | humanoid | undead | -10 | the Whistler: when his whistle sounds close, he is far; when far, he is near | Venezuelan folklore |
| Iara | unique | 18-21 | humanoid | fey | -6 | river siren whose song lures you into deep water | Brazilian folklore |
| boitata | regular | 18-24 | serpent | fire, monstrous | -4 | a fire serpent with huge eyes; blinds | Brazilian folklore |
| mapinguari [in data] | regular | 20-28 | humanoid, 2x1 | monstrous | -6 | one eye and a mouth in its belly | Brazilian folklore |
| Supay | unique | 38-41 | humanoid | god, demon | -10 | lord of the Inca underworld; miners leave him offerings | Inca |
| Viracocha | unique | 44-47 | humanoid | god, hero | +8 | the creator, walking the land disguised as a beggar | Inca |

### Shakespeare and English folklore

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Puck (Robin Goodfellow) | unique | 8-12 | humanoid | fey | 0 | puts an ass's head on you (a curse) | A Midsummer Night's Dream |
| Black Shuck [in data] | unique | 10-13 | quadruped | canine, undead | -6 | the black dog of East Anglia: seeing him is a death omen | English folklore |
| Herne the Hunter [in data] | unique | 12-16 | humanoid with antlers (horns) | human, undead | -4 | antlered ghost of Windsor Forest; leads a hunt of hounds (escorts, later) | English folklore, The Merry Wives of Windsor |
| Jenny Greenteeth [in data] | unique | 4-7 | humanoid | fey | -8 | lurks under duckweed and drags you into the pond | English folklore |
| Black Annis [in data] | unique | 12-15 | humanoid | fey | -8 | blue-faced hag with iron claws; hangs skins outside her cave | Leicestershire folklore |
| Caliban | unique | 12-15 | humanoid | fey, monstrous | -4 | knows every spring and fish-pool; serves whoever gives him drink | The Tempest |
| Banquo's Ghost | unique | 14-17 | incorporeal (new) | undead | -2 | only you can see him; he sits in your place | Macbeth |
| Iago | unique | 16-19 | humanoid | human | -12 | sows discord: monsters near him fight each other | Othello |
| The Weird Sisters | unique (three) | 18-21 | humanoid | human, fey | -8 | prophecy: tell you the truth about the next level, misleadingly | Macbeth |
| Richard III [in data] | unique | 20-23 | humanoid | human | -10 | "A horse! a horse! my kingdom for a horse!": trades anything to escape | Richard III |
| The Ghost of Hamlet's Father | unique | 22-25 | incorporeal (new) | undead, hero | +2 | asks you to avenge him (a quest) | Hamlet |
| Macbeth [in data] | unique | 24-27 | humanoid | human | -10 | "none of woman born" can harm him; the forest moves against him | Macbeth |
| Macduff [in data] | unique | 24-28 | humanoid | human, hero | +8 | "untimely ripped": the one man who can kill Macbeth | Macbeth |
| Ariel | unique | 24-28 | incorporeal (new) | fey, hero | +4 | invisible; flames along the masts | The Tempest |
| Oberon and Titania | unique (two) | 26-30 | humanoid | fey | 0 | love potion: you are charmed by the next monster you see | A Midsummer Night's Dream |
| Sycorax | unique | 30-33 | humanoid | human, fey | -12 | the witch who trapped Ariel in a pine | The Tempest |
| Prospero | unique | 36-40 | humanoid | human, hero | +4 | storms and spirits; drowns his book at the end | The Tempest |

### Pirates

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| pirate [in data] | regular | 10-18 | humanoid | human, humanoid | -4 | boarding parties with cutlasses | history |
| Captain Kidd [in data] | unique | 10-13 | humanoid | human | -6 | buried treasure: the map is on him | history |
| Anne Bonny and Mary Read | unique (two) | 12-15 | humanoid | human | -6 | fight on when the rest of the crew is drunk | history |
| Blackbeard [in data] | unique | 14-17 | humanoid | human | -10 | lit fuses in his beard: smoke all around him | history |
| The Crocodile [in data] | unique | 14-18 | quadruped, 2x1 | animal | 0 | swallowed a clock: you hear it ticking as it comes | Barrie, Peter Pan |
| Peter Pan | unique | 14-18 | humanoid | fey, hero | +4 | flies; crows when he wins | Barrie |
| Long John Silver [in data] | unique | 15-18 | humanoid | human | -6 | one leg and a crutch; his parrot shrieks "Pieces of eight!" | Stevenson, Treasure Island |
| Captain Hook [in data] | unique | 16-19 | humanoid | human | -8 | his left hand is an iron hook (can't be disarmed, like Azog's blade); terrified of the Crocodile | Barrie |
| The Flying Dutchman | unique | 30-34 | incorporeal (new), 3x3 | undead | -8 | the ghost ship: seeing it is an omen of doom | legend |
| Davy Jones | unique | 32-35 | humanoid | undead | -10 | everything drowned goes to his locker | sailors' folklore |

### Tyrants (ancient to early modern only)

Recent real people (twentieth-century dictators and the like) are left out on purpose.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Caligula | unique | 18-21 | humanoid | human | -10 | made his horse a consul: the horse fights too | history (Rome) |
| Herod | unique | 20-23 | humanoid | human | -12 | orders the soldiers on the level to hunt the young | history, Bible |
| Gilles de Rais [in data] | unique | 20-23 | humanoid | human, cursed | -12 | Joan of Arc's companion turned murderer; summons demons badly | history |
| Nero | unique | 22-25 | humanoid | human | -10 | plays the lyre while the level burns (sets fires) | history (Rome) |
| Ivan the Terrible [in data] | unique | 26-29 | humanoid | human | -10 | his black-clad guards ride with dogs' heads on their saddles | history |
| Attila the Hun [in data] | unique | 28-31 | humanoid | human | -10 | "the Scourge of God": where he rides, no grass grows | history |

### Alchemists and magicians

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| homunculus | regular | 10-16 | humanoid (tiny) | construct | -2 | a little man grown in a flask; its bite puts you to sleep | alchemy, D&D |
| Friar Bacon's Brazen Head | unique | 16-19 | eye (new) | construct | 0 | speaks three times: "Time is." "Time was." "Time is past." Then it shatters | English legend |
| Count Cagliostro | unique | 18-21 | humanoid | human | -4 | swindler: sells you fake elixirs | history |
| Paracelsus | unique | 20-24 | humanoid | human | 0 | "the dose makes the poison": his potions heal or kill | history |
| John Dee and Edward Kelley | unique (two) | 24-28 | humanoid | human | 0 | a scrying mirror; they speak with angels | history |
| Nicolas Flamel | unique | 28-32 | humanoid | human | +2 | may have the philosopher's stone: never ages, drops gold | history, legend |
| Hermes Trismegistus | unique | 40-43 | humanoid | god, human | +4 | "as above, so below": what you do to him happens to you | Hermetic tradition |

### Jewish folklore

Lilith, Asmodeus (Ashmedai, king of the shedim), Samael, Solomon, Leviathan, Behemoth and the Ziz
are in other sections.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| shed | regular | 12-20 | humanoid | demon | -6 | chicken's feet: ash on the floor shows its tracks | Jewish folklore |
| dybbuk | regular | 16-24 | incorporeal (new) | undead | -8 | possesses a monster, or you | Jewish folklore |
| The Golem of Prague [in data] | unique | 18-22 | humanoid, 1x2 | construct | 0 | erase the first letter of "emet" on his brow and it reads "met": dead | Jewish folklore |
| Rabbi Loew | unique | 24-28 | humanoid | human, hero | +8 | made the golem, and can unmake it | Jewish folklore |
| Og, King of Bashan [in data] | unique | 26-30 | humanoid, 3x3 | giant | -8 | rode out the Flood on the ark's roof; sleeps on an iron bed | Bible, Jewish legend |
| Agrat bat Mahlat | unique | 30-34 | winged humanoid | demon | -12 | queen of demons; rides out on Wednesday and Friday nights | Jewish folklore |

### Fantasy literature

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Conan the Cimmerian [in data] | unique | 20-24 | humanoid | human, humanoid, hero | +2 | barbarian fury: lesser enemies flee | Howard |
| gebbeth [in data] | regular | 24-30 | humanoid | undead | -10 | a shadow wearing a dead man's body | Le Guin, Earthsea |
| Jadis, the White Witch | unique | 30-34 | humanoid | human, fey | -14 | always winter: the level freezes; her wand turns foes to stone | Lewis, Narnia |
| Thulsa Doom | unique | 30-33 | humanoid | undead, human | -12 | skull-faced sorcerer that steel can't kill | Howard |
| Elric of Melnibone [in data] | unique | 32-36 | humanoid | elf, cursed | -2 | Stormbringer drinks souls: kills heal him, and the sword may turn on his allies | Moorcock |
| The Shadow | unique | 34-38 | incorporeal (new) | undead, aberration | -6 | your own shadow: name it to destroy it | Le Guin, Earthsea |
| Ged (Sparrowhawk) | unique | 34-38 | humanoid | human, hero | +6 | true names: commands what he can name | Le Guin, Earthsea |
| Aslan [in data] | unique | 44-48 | quadruped, 2x2 | holy, feline, hero | +18 | dies and comes back (like Gandalf); counts as a feline for the Cat King | Lewis, Narnia |
| Lord Foul the Despiser | unique | 46-49 | humanoid | god, demon | -18 | hates everything; a final-boss candidate | Donaldson, Thomas Covenant |

### Video games

Homages to the games Soulband grew from, Dark Souls above all.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Bowser | unique | 20-24 | humanoid, 2x2 | dragon | -6 | breathes fire and throws hammers; the bridge under him can be cut | Super Mario Bros. |
| Great Grey Wolf Sif [in data] | unique | 26-30 | quadruped, 3x3 | animal, canine | 0 | carries a greatsword in its mouth; limps when near death | Dark Souls |
| Pyramid Head [in data] | unique | 28-32 | humanoid | aberration | -10 | drags a huge knife: you hear him coming | Silent Hill 2 |
| Ornstein and Smough | unique (two) | 30-34 | humanoid (Smough 2x2) | holy | 0 | when one dies, the other takes its power | Dark Souls |
| Link [in data] | unique | 30-34 | humanoid | elf, hero | +10 | the hero of time; a sacred sword | The Legend of Zelda |
| Artorias the Abysswalker [in data] | unique | 34-38 | humanoid | human, cursed | -4 | corrupted by the Abyss; fights with a broken left arm | Dark Souls |
| Ganon [in data] | unique | 40-44 | humanoid, 2x2 | demon | -16 | the boar demon: only a sacred sword finishes him | The Legend of Zelda |
| Sephiroth [in data] | unique | 42-45 | winged humanoid | human, cursed | -14 | one-winged angel with a very long sword | Final Fantasy VII |
| Diablo | unique | 46-49 | humanoid, 2x2 | demon | -20 | the Lord of Terror; a final-boss candidate | Diablo |
| Gwyn, Lord of Cinder | unique | 47-49 | humanoid | god, fire | 0 | the last lord to link the fire; a final-boss candidate | Dark Souls |

### Automatons

Unique machines. The automaton family (`assets/data/monsters/automatons.toml`) also has animated
armour, clockwork soldiers, shield guardians and bronze automatons. Talos of Crete is in the
Greek section, and Friar Bacon's Brazen Head in the alchemists' one.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| The Mechanical Turk [in data] | unique | 8-11 | humanoid | construct | 0 | challenges you to chess; a man hides inside | history (von Kempelen, 1770) |
| Talus, the Iron Man [in data] | unique | 18-21 | humanoid | construct | 0 | threshes the wicked with an iron flail; never tires | Spenser, The Faerie Queene |
| The False Maria [in data] | unique | 22-25 | humanoid | construct | -6 | wears a saint's face; monsters near her riot | Metropolis (1927) |
| The Tin Woodman [in data] | unique | 14-18 | humanoid | construct, hero | +6 | axe; looking for a heart; rusts in the rain | Baum, The Wizard of Oz |
| Hephaestus's Golden Maidens | unique (several) | 30-34 | humanoid | construct | +2 | serve the smith god; fight beside him | Homer, Iliad |

### Factorio

From Factorio and its Space Age expansion. The regulars are in the data (`biters.toml`,
`pentapods.toml`, `demolishers.toml`), with depths by feel since D&D has no challenge ratings for
them: small biter 2-6 to behemoth biter 32-42, small spitter 3-7 to behemoth spitter 34-44 (spit
is a melee attack until ranged attacks exist), wriggler 6-11, strafer 16-24, stomper 28-36, big
stomper 40-48, and small, medium and big demolishers at 26-34, 36-44 and 44-50. The nests and
worms are stationary, so they are in "Stationary monsters" below.

Their shared trick, for later: biters are drawn by pollution (fire, smoke and noise), pentapods
by spores (rot: corpses and spoiled food), and demolishers attack anything built in their
territory. Biters also "evolve": the longer a run lasts, the bigger the biters that appear.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| The Engineer [in data] | unique | 46-49 | humanoid | human, humanoid | 0 | builds walls, turrets and land mines around itself; guns (ranged); a personal laser defence zaps anything adjacent; "the factory must grow". Drawn as `@`. A final-boss candidate for a character who sides with nature | Factorio |
| The Spidertron | unique | 34-38 | arthropod (new: six legs), 2x2 | construct | 0 | the Engineer's walking tank: rockets, and it climbs over walls | Factorio |

### Stationary monsters: molds, spawners and quylthulgs

Monsters that never move. Some just sit there and hurt you if you touch them, others summon or
spawn, so the threat is what comes out of them. They need a "never moves" flag (none of the
current data can say that yet) and, for the summoners and spawners, the monster spells spec's
summoning.

What the references do: Angband's `NEVER_MOVE` (`angband/src/list-mon-race-flags.h:28`) covers its
molds (grey mold at `lib/gamedata/monster.txt:529`, disenchanter mold at 3001, death mold at
10755) and quylthulgs, invisible pulsing flesh that does nothing but blink, teleport you to it and
summon. The greater draconic quylthulg (`monster.txt:13122`, depth 71) summons ancient dragons
every other turn (`spells:S_HI_DRAGON`); the Emperor Quylthulg, Qlzqqlzuup, is at 13794. Brogue
has `MONST_IMMOBILE` and turrets in walls (`BrogueCE/src/brogue/Rogue.h:2061, 2093`) and its
mirrored totems.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| grey mold | regular | 1-4 | ooze | plant | 0 | hits back when you touch it | Angband |
| disenchanter mold | regular | 10-16 | ooze | plant | 0 | touching it drains your gear's enchantment | Angband |
| death mold | regular | 40-50 | ooze | plant, undead | -10 | a mold that kills in a few touches; never walk past it | Angband |
| biter nest | regular | 4-30 | (new: stationary) | animal | 0 | spawns biters and spitters of the level's size every few turns; kill it to stop them | Factorio |
| small, medium, big, behemoth worm | regular | 4-12 to 32-44 | serpent (stationary) | animal | 0 | turrets of the nest: spit acid at range, can't move | Factorio |
| egg raft | regular | 8-40 | (new: stationary) | animal | 0 | in shallow water; hatches wrigglers, strafers and stompers | Factorio (Gleba) |
| quylthulg | regular | 18-26 | ooze (new: stationary) | aberration | -10 | invisible; blinks and summons monsters | Angband |
| draconic quylthulg | regular | 34-42 | ooze (new: stationary) | aberration, dragon | -12 | summons dragons | Angband |
| greater draconic quylthulg | regular | 44-50 | ooze (new: stationary) | aberration, dragon | -14 | summons ancient dragons every other turn: find it and kill it first | Angband |
| Qlzqqlzuup, the Emperor Quylthulg | unique | 46-49 | ooze (new: stationary) | aberration | -16 | summons uniques | Angband |

### Cryptids

Bigfoot, the Mothman, El Chupacabra, the Jersey Devil, the wendigo and Mokele-mbembe are in other
sections.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| The Dover Demon | unique | 6-9 | humanoid (tiny) | aberration | 0 | huge head and glowing eyes; it only stares | US folklore (1977) |
| The Flatwoods Monster | unique | 12-15 | humanoid, 1x2 | aberration | -2 | spade-shaped hood; a hissing mist that makes you sick | US folklore (1952) |
| The Beast of Gevaudan [in data] | unique | 16-19 | quadruped, 2x1 | animal, canine | -4 | killed dozens in France in 1764-67; only a silver ball stops it | history, legend |
| Ogopogo | unique | 18-22 | serpent, 3x1 | animal | 0 | lake serpent of British Columbia | Canadian folklore |
| The Yeti [in data] | unique | 20-24 | humanoid, 1x2 | animal | 0 | snow levels; footprints as long as your arm | Himalayan folklore |
| The Loch Ness Monster | unique | 22-26 | serpent, 3x3 | animal | 0 | only in deep water, and never seen clearly | Scottish folklore |

## Forest, animals and outlaws (shallow levels)

The first levels are meant to be forest (`docs/biomes.md`), so they need plenty of ordinary,
small threats: animals, bandits and vermin. Keep each one distinct; Brogue has only about 70
monsters in total, and Angband's colour-swapped vermin are what to avoid.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| jackal [in data] | tier (canines) | 1-4 | quadruped | animal, canine | 0 | packs of three | Angband, Brogue |
| eel | regular | 2-12 | fish (new) | animal | 0 | hits from deep water and submerges (Brogue) | Brogue |
| monkey | regular | 2-7 | quadruped | animal | 0 | steals and runs (Brogue) | Brogue |
| giant centipede [in data] | regular | 2-6 | arthropod with 20 legs | animal, insect | 0 | weakness poison (Brogue) | Brogue, Angband |
| giant frog (cut?) | regular | 2-6 | quadruped | animal | 0 | Angband has five colours of these | Angband |
| floating eye | regular | 3-10 | eye (new) | aberration | 0 | hit it and you are paralysed | NetHack, Angband |
| bloat | regular | 4-12 | avian (balloon) | aberration | 0 | pops into caustic gas (Brogue) | Brogue |
| pink jelly | tier (jellies) | 8-14 | ooze | ooze | 0 | splits when hit (Brogue) | Brogue |
| acid mound | tier (jellies) | 5-12 | ooze | ooze | 0 | corrodes weapons and armour (Brogue) | Brogue |
| vampire bat | regular | 8-14 | avian | animal, bat | -2 | drains and flits (Brogue) | Brogue |
| cave bear [in data] | tier (bears) | 6-11 | quadruped | animal | 0 | grabs and mauls | Angband |
| giant scorpion [in data] | regular | 10-16 | arthropod | animal | 0 | poison buildup | Angband |
| wolf [in data] | tier (canines) | 3-7 | quadruped | animal, canine | 0 | packs surround you | Angband, Brogue |
| carrion crow [in data] | tier (birds) | 1-4 | avian | animal, bird | 0 | goes for the eyes (blinds later) | Angband (crow) |
| hawk [in data] | tier (birds) | 3-7 | avian | animal, bird | 0 | dives from above, then away | myth |
| adder [in data] | tier (snakes) | 1-5 | serpent | animal, snake | 0 | poison buildup | Crawl, Angband |
| rock python [in data] | tier (snakes) | 4-9 | serpent | animal, snake | 0 | constricts: holds you in place | Crawl (ball python), Angband |
| giant toad [in data] | regular | 1-4 | quadruped | animal | 0 | hallucination (Brogue's toad) | Brogue |
| wild boar [in data] | regular | 2-6 | quadruped | animal | 0 | charges in a straight line | myth |
| black bear [in data] | tier (bears) | 3-7 | quadruped | animal | 0 | leaves you alone unless cornered | Crawl |
| tiger [in data] | tier (cats) | 5-9 | quadruped | animal, feline | 0 | stalks unseen, pounces; counts as feline | NetHack |
| wolf spider [in data] | tier (spiders) | 2-5 | spider | animal, spider | 0 | runs you down, no web | myth |
| giant forest spider [in data] | tier (spiders) | 5-9 | spider | animal, spider | 0 | webs across the path | Angband (wood spider) |
| cutpurse [in data] | tier (bandits) | 1-4 | humanoid | human, humanoid | -3 | steals gold and runs | Angband |
| bandit [in data] | tier (bandits) | 2-6 | humanoid | human, humanoid | -3 | comes in camps (`docs/biomes.md`) | Angband (ruffian), Crawl Bailey |
| cutthroat [in data] | tier (bandits) | 4-8 | humanoid | human, humanoid | -3 | two daggers; backstabs | myth |
| goblin chieftain [in data] | tier (goblins) | 4-9 | humanoid | goblin, humanoid | -4 | leads warrens; sleeps on the loot | Brogue |
| skeleton [in data] | tier (skeletons) | 3-8 | humanoid | undead, humanoid | -4 | holds its grave goods; brainless | myth |
| zombie [in data] | tier (zombies) | 4-9 | humanoid | undead, humanoid | -4 | slow, tough, brainless | myth, Brogue |
| ghoul [in data] | tier (ghouls) | 6-12 | humanoid | undead, humanoid | -6 | paralysing claws; eats corpses to heal | NetHack, myth |
| giant white louse (cut?) | regular | 2-5 | arthropod | insect | 0 | Angband's infamous breeder; skip | Angband |
| rock lizard (cut?) | regular | 1-2 | quadruped | animal | 0 | does nothing interesting | Angband |
| kobold archer (cut?) | regular | 2-5 | humanoid | humanoid | -2 | another kobold | Angband |
| grey mold (cut?) | regular | 1-3 | ooze | plant | 0 | Angband's molds don't move; one at most | Angband |

## Regulars of the middle and deep levels (in data)

Added so every depth has at least four regular species (before, depths 17 to 50 had none). Depths
come from D&D challenge ratings (see "Depth from challenge rating" in `docs/monsters.md`); the
CR column gives the D&D 5e value, or "-" where D&D has no such creature. Rows already in the
tables above (uruks, wargs, barrow-wights, olog-hai, angels, genies and so on) are marked
`[in data]` there and not repeated here.

| Name | Family | CR | Depth | Note |
|---|---|---|---|---|
| sea hag, green hag, night hag, annis hag | hags | 2, 3, 5, 6 | 3-8, 5-10, 9-15, 11-17 | the green hag poses as a kindly old woman in the woods |
| dryad | fey folk | 1 | 2-6 | bound to her tree |
| animated armour, clockwork soldier, shield guardian | automatons | 1, -, 7 | 2-6, 7-13, 13-19 | |
| forest troll, cave troll, eldrak | trolls | 5, -, - | 8-14, 15-22, 27-35 | cave trolls and olog-hai wield mauls and wear plate |
| hill, stone, frost, fire, cloud, storm giant | giants | 5, 7, 8, 9, 9, 13 | 10-16 to 26-33 | |
| titan | giants | - | 42-50 | |
| flesh, clay, stone, iron golem | golems | 5, 9, 10, 16 | 10-16, 16-23, 19-26, 30-38 | |
| air, earth, fire, water elemental | elementals | 5 | 11-18 to 14-21 | spread out, all CR 5 |
| vampire spawn, wraith, mummy lord, vampire lord | greater undead | 5, 5, 15, - | 11-17, 16-24, 28-34, 32-39 | |
| vrock, hezrou, glabrezu, nalfeshnee, marilith, balor, pit fiend | demons | 6, 8, 9, 13, 16, 19, 20 | 12-18 to 39-50 | |
| power | angels | 16 (planetar) | 28-35 | |
| young white, green, red dragon | dragons | 6, 8, 10 | 12-17, 14-19, 16-21 | 1x1; depths from the dragon ladder ("Family ladders"), not CR |
| adult white, green, red dragon | dragons | 13, 15, 17 | 20-26, 22-28, 24-30 | 2x2; ladder depths, so mature dragons fit at 28-38 |
| ancient green, red dragon | dragons | 22, 24 | 38-44, 40-46 | 3x3; ladder depths, leaving 44-50 for the great wyrms |
| great white, green, red wyrm | dragons | - | 44-50, 45-50, 46-50 | 3x3; D&D 3e's oldest age (5e stops at ancient), the ladder's last rung |
| dao | genies | - (D&D, not SRD) | 21-28 | earth genie |

## Angband: the full list

Every Angband monster not already in the tables above, from 3.0.7 (the last version with
angels, the D&D demon ranks and the titans) to 4.2, generated from `lib/gamedata/monster.txt`
and the older `lib/edit/monster.txt` (read with `git -C coderef/angband show <tag>:<path>`).
Father Christmas is left out. The point is variety, not Angband's volume: Soulband wants a
few, hard, very different monsters per level, so many of these become one distinct rung,
a pack, or a unique rather than ten colour swaps (`docs/design.md`, "Design Philosophy").

How the columns were filled, as first guesses to rework when a family moves into data:

- Depth: Angband depth / 2, centred, about 6 levels wide (4 for uniques, which end at 49
  unless they are final-boss candidates).
- Body and tags: from the Angband base (or the glyph, for monsters removed before 4.2).
- Align: negative for Angband's EVIL flag, positive for Maiar and angels, else 0.
- Trick: from the monster's breaths, spells, melee effects and flags.
- Source: `Angband dN` is Angband 4.2 depth N; `Angband 3.0-3.3 dN` was in those versions
  only.

### Townsfolk

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| aimless-looking merchant | regular | town | humanoid | human, humanoid | 0 | comes in packs; picks up items; moves erratically | Angband d0 |
| battle-scarred veteran | regular | town | humanoid | human, humanoid | 0 | picks up items; moves erratically | Angband d0 |
| blubbering idiot | regular | town | humanoid | human, humanoid | 0 | picks up items; moves erratically | Angband d0 |
| boil-covered wretch | regular | town | humanoid | human, humanoid | 0 | picks up items; moves erratically | Angband d0 |
| filthy street urchin | regular | town | humanoid | human, humanoid | 0 | comes in packs; steals gold; picks up items; moves erratically | Angband d0 |
| mangy-looking leper | regular | town | humanoid | human, humanoid | 0 | picks up items; moves erratically | Angband d0 |
| mean-looking mercenary | regular | town | humanoid | human, humanoid | -3 | picks up items; moves erratically | Angband d0 |
| pitiful-looking beggar | regular | town | humanoid | human, humanoid | 0 | picks up items; moves erratically | Angband d0 |
| squint-eyed rogue | regular | town | humanoid | human, humanoid | -3 | steals items; picks up items | Angband d0 |
| village idiot | regular | town | humanoid | human, humanoid | 0 | picks up items; moves erratically | Angband d0 |

### People (warriors, mages, priests, thieves)

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| acolyte | regular | 1-4 | humanoid | human, humanoid | 0 | comes in packs; heals itself; frightens | Angband d2 |
| apprentice | regular | 1-4 | humanoid | human, humanoid | 0 | comes in packs; blinds; blinks; confuses | Angband d2 |
| gallant | regular | 1-5 | humanoid | human, humanoid | 0 | comes in packs; heals itself | Angband d4 |
| scout | regular | 1-5 | humanoid | human, humanoid | 0 | comes in packs; hastes itself | Angband d4 |
| tamer | regular | 1-5 | humanoid | human, humanoid | 0 | comes in packs; confuses; hastes itself; slows you | Angband d4 |
| Novice mage | regular | 1-6 | humanoid | human, humanoid | 0 | comes in packs; blinds; blinks; confuses | Angband 3.0-3.2 d6 |
| Novice priest | regular | 1-6 | humanoid | human, humanoid | 0 | comes in packs; curses wounds; heals itself; frightens | Angband 3.0-3.2 d6 |
| Novice rogue | regular | 1-6 | humanoid | human, humanoid | -4 | comes in packs; steals gold; picks up items | Angband 3.0-3.2 d6 |
| Novice warrior [in data] | regular | 1-6 | humanoid | human, humanoid | 0 | comes in packs | Angband 3.0-3.2 d6 |
| Novice paladin | regular | 2-7 | humanoid | human, humanoid | 0 | comes in packs; curses wounds; frightens | Angband 3.0-3.2 d8 |
| Novice ranger | regular | 2-7 | humanoid | human, humanoid | 0 | comes in packs | Angband 3.0-3.2 d8 |
| Brodda, the Easterling [in data] | unique | 3-6 | humanoid | human, humanoid | 0 | - | Angband d9 |
| druadan mage | regular | 4-9 | humanoid | human, humanoid | 0 | comes in packs; summons a monster; casts frost; blinks; darkens rooms | Angband d11 |
| Easterling warrior [in data] | regular | 4-9 | humanoid | human, humanoid | 0 | comes in packs | Angband 3.5-4.1 d12 |
| Swordsman [in data] | regular | 4-9 | humanoid | human, humanoid | 0 | - | Angband 3.0-3.4 d12 |
| druid | regular | 4-9 | humanoid | human, humanoid | 0 | summons animals; casts fire, poison; blinds; confuses; hastes itself; paralyses; changes shape; slows you | Angband d13 |
| illusionist | regular | 4-9 | humanoid | human, humanoid | -5 | comes in packs; blinds; blinks; confuses; darkens rooms; hastes itself; paralyses; slows you; teleports away | Angband d13 |
| blackguard [in data] | regular | 7-12 | humanoid | human, humanoid | -6 | comes in packs; darkens rooms; frightens | Angband d18 |
| paladin | regular | 8-13 | humanoid | human, humanoid | 0 | comes in packs; heals itself; slows you; picks up items | Angband d20 |
| brigand | regular | 10-15 | humanoid | human, humanoid | -6 | comes in packs; steals gold; steals items; picks up items | Angband d23 |
| Easterling champion [in data] | regular | 10-15 | humanoid | human, humanoid | -6 | comes in packs; picks up items | Angband d23 |
| Hardened warrior [in data] | regular | 10-15 | humanoid | human, humanoid | -6 | picks up items | Angband 3.0-3.4 d23 |
| master rogue | regular | 10-15 | humanoid | human, humanoid | -6 | comes in packs; steals gold; picks up items | Angband 3.0-4.1 d23 |
| Angamaite of Umbar | unique | 11-14 | humanoid | human, humanoid | -7 | comes in packs; confuses; slows you | Angband d24 |
| Sangahyando of Umbar | unique | 11-14 | humanoid | human, humanoid | -7 | comes in packs; confuses; slows you | Angband d24 |
| necromancer | regular | 10-15 | humanoid | human, humanoid | -7 | comes in packs; summons undead; casts nether; blinds; darkens rooms; frightens; curses wounds | Angband d25 |
| mage | regular | 12-17 | humanoid | human, humanoid | 0 | comes in packs; summons a monster; casts frost, lightning, fire; blinds; confuses; teleports you away | Angband d28 |
| Uldor the Accursed | unique | 13-16 | humanoid | human, humanoid | -7 | summons its kin; picks up items | Angband d28 |
| ninja | regular | 14-19 | humanoid | human, humanoid | -8 | comes in packs; drains strength; poisons | Angband 3.0-4.1 d32 |
| southron assassin | regular | 14-19 | humanoid | human, humanoid | -8 | comes in packs; drains strength; poisons | Angband d32 |
| druadan druid | regular | 14-19 | humanoid | human, humanoid | 0 | summons animals, a monster, spiders; confuses; darkens rooms; hastes itself; heals itself; changes shape | Angband d33 |
| master thief | regular | 15-20 | humanoid | human, humanoid | -8 | comes in packs; blinks; creates traps; steals gold; steals items; picks up items | Angband d34 |
| dagashi | regular | 16-21 | humanoid | human, humanoid | -8 | comes in packs; drains strength; poisons | Angband 3.0-4.1 d35 |
| demonologist | regular | 16-21 | humanoid | human, humanoid | -9 | comes in packs; summons demons; casts fire; paralyses; teleports away | Angband d36 |
| dunadan of Angmar | regular | 16-21 | humanoid | human, humanoid | -9 | comes in packs; summons undead; casts nether; blinds; darkens rooms; paralyses; frightens; teleports away | Angband d36 |
| Lorgan, Chief of the Easterlings | unique | 17-20 | humanoid | human, humanoid | -9 | comes in packs; summons monsters; pulls you to it | Angband d36 |
| southron archer | regular | 18-23 | humanoid | human, humanoid | -9 | comes in packs; drains strength; poisons | Angband d39 |
| enchantress | regular | 18-23 | humanoid | human, humanoid | -9 | comes in packs; summons dragons; blinds; changes shape | Angband d40 |
| patriarch | regular | 18-23 | humanoid | human, humanoid | 0 | comes in packs; summons its kin; casts lightning, holy fire, light; blinds; heals itself; mind blasts | Angband d40 |
| ranger chieftain | regular | 18-23 | humanoid | human, humanoid | 0 | comes in packs; summons animals; casts frost; blinks; hastes itself; heals itself; invisible; picks up items | Angband d41 |
| knight Templar | regular | 20-25 | humanoid | human, humanoid | 0 | comes in packs; blinds; curses wounds; hastes itself; heals itself; frightens; picks up items | Angband 3.0-4.1 d44 |
| berserker [in data] | regular | 20-25 | humanoid | human, humanoid | 0 | comes in packs; hastes itself; frightens; eats weaker monsters | Angband d45 |
| lord of Carn Dum | regular | 21-26 | humanoid | human, humanoid | -10 | comes in packs; summons a monster, undead; blinds; heals itself; paralyses; curses wounds | Angband d46 |
| master mystic | regular | 23-28 | humanoid | human, humanoid | 0 | comes in packs; summons animals; heals itself; paralysing touch; invisible | Angband d50 |
| Harowen the Black Hand | unique | 25-28 | humanoid | human, humanoid | 0 | blinds; blinks; darkens rooms; paralyses; teleports to you; pulls you to it; creates traps; blinding touch | Angband d51 |
| grand master mystic | regular | 26-31 | humanoid | human, humanoid | 0 | comes in packs; summons animals, hounds, spiders; heals itself; mind blasts; paralysing touch; invisible | Angband d57 |

### Elves, dwarves, hobbits and gnomes

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| red-hatted elf | regular | town | humanoid | humanoid | 0 | comes in packs | Angband d0 |
| scruffy looking hobbit | regular | 1-5 | humanoid | humanoid | -3 | steals gold; picks up items | Angband d3 |
| eastern dwarf | regular | 2-7 | humanoid | humanoid | -4 | confuses; darkens rooms | Angband d7 |
| blacklock mage | regular | 3-8 | humanoid | humanoid | -4 | casts poison; blinds; confuses; darkens rooms | Angband d10 |
| dark elven mage | regular | 3-8 | humanoid | humanoid | -4 | casts poison; blinds; confuses; darkens rooms; hurt by light | Angband 3.0-4.1 d10 |
| dark elven warrior [in data] | regular | 3-8 | humanoid | humanoid | -4 | hurt by light | Angband 3.0-4.1 d10 |
| stonefoot warrior [in data] | regular | 3-8 | humanoid | humanoid | -4 | - | Angband d10 |
| gnome mage | regular | 4-9 | humanoid | humanoid | -4 | comes in packs; summons a monster; casts frost; blinks; darkens rooms | Angband 3.0-4.1 d11 |
| dark elven priest | regular | 4-9 | humanoid | humanoid | -5 | blinds; curses wounds; confuses; darkens rooms; heals itself; hurt by light | Angband 3.0-4.1 d12 |
| ironfist priest | regular | 4-9 | humanoid | humanoid | -5 | blinds; confuses; darkens rooms; heals itself; curses wounds | Angband d12 |
| Nar, the Dwarf | unique | 7-10 | humanoid | humanoid | 0 | blinds; confuses; heals itself; mind blasts; curses wounds | Angband d17 |
| dark dwarven lord | regular | 8-13 | humanoid | humanoid | -6 | comes in packs; casts frost, fire; blinds; confuses; darkens rooms; hastes itself | Angband d20 |
| dark elven lord | regular | 8-13 | humanoid | humanoid | -6 | comes in packs; casts frost, fire; blinds; confuses; darkens rooms; hastes itself; hurt by light | Angband 3.0-4.1 d20 |
| dark elven druid | regular | 10-15 | humanoid | humanoid | -7 | summons animals, a monster, spiders; confuses; darkens rooms; heals itself; hurt by light | Angband 3.0-4.1 d25 |
| green elf archer | regular | 12-17 | humanoid | humanoid | 0 | blinks; confuses; heals itself | Angband d29 |
| dark elven sorcerer | regular | 18-23 | humanoid | humanoid | -9 | summons demons, a monster, undead; casts frost, fire, acid; blinds; blinks; curses wounds; confuses | Angband 3.0-4.1 d41 |
| stiffbeard sorcerer | regular | 18-23 | humanoid | humanoid | -9 | summons demons, a monster, undead; casts frost, fire, acid; blinds; blinks; confuses; darkens rooms | Angband d41 |
| Fundin Bluecloak | unique | 29-32 | humanoid | humanoid | 0 | summons animals, monsters; blinds; smashes your mind; confuses; heals itself; frightens; curses wounds | Angband d59 |
| Feanorian raider [in data] | regular | 30-35 | humanoid | humanoid | 0 | - | Angband d65 |
| Maeglin, the Traitor of Gondolin | unique | 39-42 | humanoid | humanoid | -16 | summons animals, major demons, ancient dragons, greater undead, monsters, uniques; tunnels through rock | Angband d81 |

### Kobolds

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| small kobold [in data] | regular | 1-4 | humanoid | humanoid | -3 | - | Angband d1 |
| kobold shaman | regular | 1-5 | humanoid | humanoid | -3 | comes in packs; confuses; heals itself; curses wounds | Angband d3 |
| large kobold [in data] | regular | 1-5 | humanoid | humanoid | -3 | comes in packs | Angband d5 |
| Mughash the Kobold Lord [in data] | unique | 3-6 | humanoid | humanoid | -4 | comes in packs | Angband d7 |

### Yeeks

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| blue yeek | regular | 1-4 | humanoid | humanoid | 0 | - | Angband d2 |
| brown yeek | regular | 2-7 | humanoid | humanoid | 0 | - | Angband 3.0-4.1 d8 |
| terrified yeek | regular | 2-7 | humanoid | humanoid | 0 | shrieks to wake the level; no melee | Angband d8 |
| Orfax, Son of Boldor | unique | 4-7 | humanoid | humanoid | -4 | comes in packs; summons a monster; blinks; confuses; heals itself; slows you; pulls you to it | Angband d10 |
| master yeek | regular | 4-9 | humanoid | humanoid | -5 | summons a monster; casts poison; blinds; blinks; slows you; teleports away | Angband d12 |
| Boldor, King of the Yeeks | unique | 5-8 | humanoid | humanoid | -5 | comes in packs; summons its kin, a monster; blinds; blinks; heals itself; slows you; teleports away | Angband d13 |

### Orcs

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| orc tracker | regular | 2-7 | humanoid | orc, humanoid | -4 | hurt by light | Angband d8 |
| orc shaman | regular | 2-7 | humanoid | orc, humanoid | -4 | blinks; curses wounds; hurt by light | Angband d9 |
| orc archer | regular | 4-9 | humanoid | orc, humanoid | -5 | comes in packs; hurt by light | Angband d13 |

### Ogres

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| black ogre [in data] | regular | 6-11 | humanoid | giant, humanoid | -5 | comes in packs; moves erratically | Angband d15 |
| cave ogre [in data] | regular | 11-16 | humanoid | giant, humanoid | -7 | comes in packs | Angband d26 |
| ogre shaman | regular | 12-17 | humanoid | giant, humanoid | -7 | summons a monster; casts fire; paralyses; frightens; teleports away; creates traps; curses wounds | Angband d27 |
| ogre mage | regular | 14-19 | humanoid | giant, humanoid | -8 | summons a monster; casts frost; heals itself; paralyses; creates traps | Angband d32 |

### Trolls

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| algroth | regular | 12-17 | humanoid | troll, giant | -7 | comes in packs; poisons; regenerates | Angband 3.0-4.1 d27 |
| troll scavenger | regular | 12-17 | humanoid | troll, giant | -7 | comes in packs; poisons; hurt by light | Angband d27 |
| ice troll | regular | 12-17 | humanoid | troll, giant | -7 | comes in packs; regenerates; hurt by light | Angband 3.0-4.1 d28 |
| snow troll | regular | 12-17 | humanoid | troll, giant | -7 | comes in packs; hurt by light | Angband d28 |
| Tom the Stone Troll [in data] | unique | 14-17 | humanoid | troll, giant | -8 | comes in packs; picks up items; hurt by light; hurt by stone to mud | Angband d30 |
| half-troll | regular | 15-20 | humanoid | troll, giant | -8 | comes in packs; regenerates | Angband 3.0-4.1 d34 |
| troll blackguard | regular | 15-20 | humanoid | troll, giant | -8 | comes in packs; darkens rooms; hastes itself; frightens; poisons | Angband d34 |
| troll priest | regular | 15-20 | humanoid | troll, giant | -8 | blinks; darkens rooms; frightens; curses wounds; hurt by light | Angband d34 |
| hill troll | regular | 16-21 | humanoid | troll, giant | -8 | comes in packs | Angband d35 |
| water troll | regular | 16-21 | humanoid | troll, giant | -8 | comes in packs; regenerates; hurt by light | Angband 3.0-4.1 d35 |
| mountain troll | regular | 16-21 | humanoid | troll, giant | -9 | picks up items | Angband d37 |
| etten | regular | 17-22 | humanoid | troll, giant | -9 | - | Angband d38 |
| ettin [in data] | tier (giants) | 15-21 | humanoid, two heads, 2x2 | troll, giant | -9 | horned head gores, the other wears a helm; a greatclub in one hand | Angband 3.0-4.1 d38, NetHack, Crawl |
| troll chieftain | regular | 18-23 | humanoid | troll, giant | -9 | comes in packs; picks up items | Angband d40 |

### Giants and titans

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| lesser titan | regular | 26-31 | humanoid | giant, humanoid | -12 | summons monsters; heals itself; pulls you to it; picks up items | Angband d56 |
| Gilim, the Giant of Eruman | unique | 29-32 | humanoid | giant, humanoid | -13 | summons monsters; casts ice; picks up items | Angband d60 |
| greater titan | regular | 31-36 | humanoid | giant, humanoid | -14 | summons monsters; heals itself; pulls you to it; picks up items | Angband d66 |
| Nan, the Giant | unique | 33-36 | humanoid | giant, humanoid | -14 | summons monsters; casts fire, plasma; picks up items | Angband d69 |

### Maiar (the Ainur)

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| lesser Maia | regular | 11-16 | humanoid | maia, holy | +9 | blinds; confuses; frightens; picks up items | Angband 3.4-4.1 d26 |
| greater Maia | regular | 18-23 | humanoid | maia, holy | +10 | summons monsters; casts fire; blinds; hastes itself; heals itself; mind blasts; frightens; picks up items | Angband 3.4-4.1 d39 |
| Maia of Mandos | regular | 20-25 | humanoid | maia, holy | +11 | blinds; confuses; hastes itself; paralyses; changes shape; invisible; picks up items | Angband d43 |
| Maia of Nienna | regular | 20-25 | humanoid | maia, holy | +11 | casts mana; blinds; hastes itself; heals itself; frightens; changes shape; invisible; picks up items | Angband d43 |
| Blue Wizard | regular | 20-25 | humanoid | maia, holy | +11 | summons Maiar, monsters; casts mana, plasma; confuses; hastes itself; heals itself; teleports you away | Angband 3.4-4.1 d45 |
| Maia of Orome | regular | 24-29 | humanoid | maia, holy | +12 | summons hounds; changes shape; picks up items | Angband d52 |
| Istar | regular | 26-31 | humanoid | maia, holy | +12 | summons Maiar; casts mana; blinds; curses wounds; heals itself; frightens; pulls you to it; terrifying touch | Angband 3.4-4.1 d55 |
| Maia of Aule | regular | 28-33 | humanoid | maia, holy | +13 | changes shape; causes earthquakes; walks through walls; picks up items | Angband d60 |
| Maia of Yavanna | regular | 28-33 | humanoid | maia, holy | +13 | summons Maiar, animals; casts mana, water; changes shape; picks up items | Angband d60 |
| Arien, Maia of the Sun | unique | 29-32 | humanoid | maia, holy | +13 | breathes fire, plasma; summons Maiar; casts fire, mana, plasma; blinds; pulls you to it; picks up items | Angband 3.4-4.1 d61 |
| Maia of Ulmo | regular | 30-35 | humanoid | maia, holy | +14 | summons Maiar; casts water, mana; changes shape; acid touch; paralysing touch; terrifying touch; picks up items | Angband d65 |
| Maia of Manwe | regular | 34-39 | humanoid | maia, holy | +14 | summons Maiar; casts lightning; changes shape; picks up items | Angband d71 |
| Maia of Varda | regular | 34-39 | humanoid | maia, holy | +14 | summons Maiar; casts light, mana; changes shape; acid touch; paralysing touch; terrifying touch; picks up items | Angband d71 |
| Osse, Herald of Ulmo | unique | 35-38 | humanoid | maia, holy | +15 | breathes disenchantment; summons Maiar; casts water, mana; blinds; pulls you to it; disenchants gear | Angband d72 |
| Makar, the Warrior [in data] | unique | 37-40 | humanoid | maia, holy | +15 | causes earthquakes; tunnels through rock; eats weaker monsters; picks up items | Angband d76 |
| Measse, the Bloody | unique | 43-46 | humanoid | maia, holy | +16 | comes in packs; breathes sound; summons its kin, monsters; casts shards; heals itself; picks up items | Angband d87 |

### Angels (removed after 3.3)

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Archon | regular | 26-31 | winged humanoid | holy, angel | +12 | summons angels; casts mana; blinds; curses wounds; frightens; pulls you to it; terrifying touch; picks up items | Angband 3.0-3.3 d55 |

### Minor demons

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| manes [in data] | regular | 2-7 | humanoid | demon | -4 | comes in packs | Angband 3.0-4.1 d7 |
| imp | regular | 6-11 | humanoid | demon | -5 | blinds; blinks; confuses; frightens; sends you to another level; pulls you to it; teleports away; poisons | Angband d17 |
| nruling | regular | 10-15 | humanoid | demon | -7 | comes in packs; casts fire; blinds; blinks; slows you; teleports to you; curses wounds; moves erratically | Angband d25 |
| Draebor, the Imp | unique | 13-16 | humanoid | demon | -7 | comes in packs; summons its kin; blinds; blinks; confuses; frightens; teleports you away | Angband d28 |
| bodak | regular | 16-21 | humanoid | demon | -9 | summons demons; casts fire; drains experience; picks up items | Angband d36 |
| death quasit | regular | 18-23 | humanoid | demon | -9 | summons demons; blinds; confuses; frightens; curses wounds; drains dexterity; invisible; walks through walls | Angband d40 |

### Major demons and Balrogs

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| erinyes | regular | 17-22 | winged humanoid | demon | -9 | casts fire; blinds; confuses; drains strength | Angband 3.0-4.1 d38 |
| lesser Balrog | regular | 22-27 | winged humanoid | demon | -11 | breathes fire; summons demons; blinds; confuses; drains wands | Angband d49 |
| barbazu | regular | 26-31 | winged humanoid | demon | -12 | comes in packs; summons demons; frightens; drains constitution; poisons | Angband d55 |
| bile demon | regular | 28-33 | winged humanoid | demon | -13 | breathes acid, poison; summons demons; blinds; confuses; acid touch | Angband d61 |
| osyluth | regular | 30-35 | winged humanoid | demon | -13 | summons demons; casts frost, lightning, ice; frightens; drains constitution; drains strength; drains wisdom | Angband d65 |
| gelugon | regular | 32-37 | winged humanoid | demon | -14 | breathes frost, shards; summons major demons; casts frost, ice; paralyses; frightens; slows you | Angband d69 |
| horned reaper | regular | 34-39 | winged humanoid | demon | -15 | summons major demons; hastes itself; frightens; slows you; regenerates; eats weaker monsters | Angband d72 |
| greater Balrog | regular | 40-45 | winged humanoid | demon | -17 | breathes fire, plasma; summons major demons, undead; casts darkness, fire, plasma; confuses; drains wands | Angband d85 |
| Lungorthin, the Balrog of White Fire | unique | 43-46 | winged humanoid | demon | -17 | comes in packs; breathes fire, plasma; summons major demons, undead; blinds; confuses; frightens; drains wands | Angband d88 |

### Dragons and drakes

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| baby black dragon | regular | 2-7 | dragon (new) | dragon | -4 | breathes acid | Angband d9 |
| baby blue dragon | regular | 2-7 | dragon (new) | dragon | -4 | breathes lightning | Angband d9 |
| Baby bronze dragon | regular | 2-7 | dragon (new) | dragon | -4 | breathes confusion | Angband 3.0-3.5 d9 |
| baby gold dragon | regular | 2-7 | dragon (new) | dragon | -4 | breathes sound | Angband d9 |
| baby green dragon | regular | 2-7 | dragon (new) | dragon | -4 | breathes poison | Angband d9 |
| baby red dragon | regular | 2-7 | dragon (new) | dragon | -4 | breathes fire | Angband d9 |
| baby white dragon | regular | 2-7 | dragon (new) | dragon | -4 | breathes frost | Angband d9 |
| pseudo-dragon | regular | 3-8 | dragon (new) | dragon | -4 | breathes darkness, light; confuses; frightens | Angband d10 |
| baby multi-hued dragon | regular | 4-9 | dragon (new) | dragon | -4 | breathes acid, frost, lightning, fire, poison | Angband d11 |
| wyvern [in data] | regular | 9-14 | dragon (new) | dragon | -6 | poisons | Angband d22 |
| young blue dragon | regular | 12-17 | dragon (new) | dragon | -7 | breathes lightning; frightens | Angband d29 |
| Young bronze dragon | regular | 12-17 | dragon (new) | dragon | -7 | breathes confusion; frightens | Angband 3.0-3.5 d29 |
| young black dragon | regular | 14-19 | dragon (new) | dragon | -8 | breathes acid; frightens | Angband d31 |
| young gold dragon | regular | 14-19 | dragon (new) | dragon | -8 | breathes sound; frightens | Angband d31 |
| young multi-hued dragon | regular | 14-19 | dragon (new) | dragon | -8 | breathes acid, frost, lightning, fire, poison; frightens | Angband d32 |
| balance drake | regular | 14-19 | dragon (new) | dragon | -8 | breathes chaos, disenchantment, shards, sound; confuses; frightens; slows you | Angband d33 |
| chaos drake | regular | 14-19 | dragon (new) | dragon | -8 | breathes chaos, disenchantment; confuses; frightens; slows you | Angband d33 |
| crystal drake | regular | 14-19 | dragon (new) | dragon | -8 | breathes shards; confuses; frightens; slows you | Angband d33 |
| ethereal drake | regular | 14-19 | dragon (new) | dragon | -8 | breathes darkness, light; confuses; frightens; slows you; invisible; walks through walls | Angband d33 |
| law drake | regular | 14-19 | dragon (new) | dragon | -8 | breathes shards, sound; confuses; frightens; slows you | Angband d33 |
| shadow drake | regular | 14-19 | dragon (new) | dragon | -8 | breathes nether; confuses; darkens rooms; frightens; slows you; drains experience; invisible | Angband d33 |
| Mature bronze dragon | regular | 15-20 | dragon (new) | dragon | -8 | breathes confusion; confuses; frightens | Angband 3.0-3.5 d34 |
| mature blue dragon | regular | 18-23 | dragon (new) | dragon | -9 | comes in packs; breathes lightning; frightens | Angband d39 |
| mature green dragon [in data] | regular | 18-23 | dragon (new) | dragon | -9 | comes in packs; breathes poison; frightens | Angband d39 |
| mature white dragon [in data] | regular | 18-23 | dragon (new) | dragon | -9 | comes in packs; breathes frost; frightens | Angband d39 |
| Kavlax the Many-Headed | unique | 19-22 | dragon (new) | dragon | -9 | breathes acid, chaos, frost, lightning, fire, gravity, nexus, shards, sound | Angband d41 |
| mature black dragon | regular | 18-23 | dragon (new) | dragon | -9 | comes in packs; breathes acid; frightens | Angband d41 |
| mature gold dragon | regular | 18-23 | dragon (new) | dragon | -9 | comes in packs; breathes sound; confuses; frightens | Angband d41 |
| mature red dragon [in data] | regular | 18-23 | dragon (new) | dragon | -9 | comes in packs; breathes fire; confuses; frightens | Angband d41 |
| mature multi-hued dragon | regular | 20-25 | dragon (new) | dragon | -10 | comes in packs; breathes acid, frost, lightning, fire, poison; blinds; confuses; frightens | Angband d43 |

### Ancient dragons and great wyrms

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| Ancient bronze dragon | regular | 18-23 | dragon (new) | dragon | -9 | breathes confusion; blinds; confuses; frightens | Angband 3.0-3.5 d40 |
| ancient blue dragon | regular | 23-28 | dragon (new) | dragon | -11 | breathes lightning; blinds; confuses; frightens | Angband d50 |
| ancient white dragon [in data] | regular | 23-28 | dragon (new) | dragon | -11 | breathes frost; blinds; confuses; frightens | Angband d50 |
| death drake | regular | 23-28 | dragon (new) | dragon | -11 | breathes nether; confuses; darkens rooms; frightens; slows you; drains experience; invisible | Angband d50 |
| ethereal dragon | regular | 23-28 | dragon (new) | dragon | -11 | breathes darkness, light; blinds; confuses; invisible; walks through walls | Angband d50 |
| great crystal drake | regular | 23-28 | dragon (new) | dragon | -11 | breathes shards; confuses; frightens; slows you | Angband d50 |
| ancient black dragon | regular | 24-29 | dragon (new) | dragon | -11 | breathes acid; blinds; confuses; frightens; acid touch | Angband d51 |
| ancient gold dragon | regular | 24-29 | dragon (new) | dragon | -11 | breathes sound; blinds; confuses; frightens | Angband d51 |
| ancient multi-hued dragon | regular | 24-29 | dragon (new) | dragon | -11 | breathes acid, frost, lightning, fire, poison; blinds; confuses; frightens | Angband d53 |
| dracolisk | regular | 26-31 | dragon (new) | dragon | -12 | breathes fire, nexus; paralyses; frightens; paralysing touch | Angband d55 |
| Great Wyrm of Perplexity | regular | 30-35 | dragon (new) | dragon | -13 | breathes confusion; blinds; confuses; frightens | Angband 3.0-3.5 d63 |
| great ice wyrm | regular | 33-38 | dragon (new) | dragon | -14 | breathes frost; blinds; confuses; frightens | Angband d70 |
| great storm wyrm | regular | 33-38 | dragon (new) | dragon | -14 | breathes lightning; blinds; confuses; frightens | Angband d70 |
| great swamp wyrm | regular | 33-38 | dragon (new) | dragon | -14 | breathes poison; blinds; confuses; frightens; poisons | Angband d70 |
| great bile wyrm | regular | 34-39 | dragon (new) | dragon | -15 | breathes acid; blinds; confuses; frightens; acid touch | Angband d73 |
| great hell wyrm | regular | 34-39 | dragon (new) | dragon | -15 | breathes fire; blinds; confuses; frightens | Angband d73 |
| great wyrm of thunder | regular | 34-39 | dragon (new) | dragon | -15 | breathes sound; blinds; confuses; frightens | Angband d73 |
| great wyrm of chaos | regular | 36-41 | dragon (new) | dragon | -15 | breathes chaos, disenchantment; summons dragons, ancient dragons; blinds; confuses; frightens | Angband d75 |
| great wyrm of law | regular | 36-41 | dragon (new) | dragon | -15 | breathes shards, sound; summons dragons, ancient dragons; blinds; confuses; frightens | Angband d75 |
| great wyrm of annihilation | regular | 38-43 | dragon (new) | dragon | -16 | breathes chaos, darkness, nether, poison, time; summons dragons, ancient dragons; blinds; confuses; frightens | Angband d80 |
| sky dragon | regular | 38-43 | dragon (new) | dragon | -16 | breathes lightning, gravity, light, plasma, force; summons dragons, ancient dragons; blinds; confuses; frightens | Angband d80 |
| great wyrm of balance | regular | 39-44 | dragon (new) | dragon | -16 | breathes chaos, disenchantment, shards, sound; summons dragons, ancient dragons; blinds; confuses; frightens | Angband d82 |
| great wyrm of many colours | regular | 39-44 | dragon (new) | dragon | -16 | breathes acid, frost, lightning, fire, poison; summons dragons, ancient dragons; blinds; confuses; frightens | Angband d82 |

### Hydras

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| 2-headed hydra [in data] | regular | 6-11 | many-headed (new) | monstrous | 0 | frightens | Angband d17 |
| 3-headed hydra [in data] | regular | 8-13 | many-headed (new) | monstrous | 0 | frightens; poisons | Angband d20 |
| 4-headed hydra [in data] | regular | 10-15 | many-headed (new) | monstrous | 0 | frightens; poisons | Angband d24 |
| 5-headed hydra [in data] | regular | 12-17 | many-headed (new) | monstrous | 0 | frightens; acid touch; poisons | Angband d28 |
| 6-headed hydra | regular | 18-23 | many-headed (new) | monstrous | 0 | breathes poison; frightens; acid touch; blinding touch; poisons | Angband d39 |
| 7-headed hydra | regular | 18-23 | many-headed (new) | monstrous | 0 | breathes fire, poison; frightens; acid touch; blinding touch; poisons | Angband d40 |
| 11-headed hydra | regular | 20-25 | many-headed (new) | monstrous | 0 | breathes fire; casts fire, plasma; frightens | Angband 3.0-4.1 d44 |
| 8-headed hydra | regular | 20-25 | many-headed (new) | monstrous | 0 | breathes acid, fire, poison; frightens; acid touch; blinding touch; drains experience; poisons | Angband d44 |
| 9-headed hydra | regular | 26-31 | many-headed (new) | monstrous | 0 | breathes acid, fire, nether, poison; summons hydras, its kin; frightens; acid touch; blinding touch | Angband d57 |

### Zephyr hounds (packs)

Hounds come in packs and breathe together. A mixed pack (light, dark, fire,
cold, shards and nexus hounds at once) is one of the hardest fights the placement
and hordes spec could build.

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| clear hound | regular | 6-11 | quadruped | animal, canine | 0 | comes in packs; invisible; camouflaged | Angband d15 |
| dark hound | regular | 6-11 | quadruped | animal, canine | 0 | comes in packs; breathes darkness | Angband d15 |
| light hound | regular | 6-11 | quadruped | animal, canine | 0 | comes in packs; breathes light | Angband d15 |
| cold hound | regular | 7-12 | quadruped | animal, canine | 0 | comes in packs; breathes frost; hurt by fire | Angband d18 |
| energy hound | regular | 7-12 | quadruped | animal, canine | 0 | comes in packs; breathes lightning | Angband d18 |
| fire hound | regular | 7-12 | quadruped | animal, canine | 0 | comes in packs; breathes fire | Angband d18 |
| air hound | regular | 8-13 | quadruped | animal, canine | 0 | comes in packs; breathes poison; poisons | Angband d20 |
| earth hound | regular | 8-13 | quadruped | animal, canine | 0 | comes in packs; breathes shards | Angband d20 |
| water hound | regular | 8-13 | quadruped | animal, canine | 0 | comes in packs; breathes acid; acid touch | Angband d20 |
| nexus hound | regular | 12-17 | quadruped | animal, canine | 0 | comes in packs; breathes nexus | Angband d27 |
| vibration hound | regular | 12-17 | quadruped | animal, canine | 0 | comes in packs; breathes sound | Angband d27 |
| gravity hound | regular | 16-21 | quadruped | animal, canine | 0 | comes in packs; breathes gravity | Angband d35 |
| impact hound | regular | 16-21 | quadruped | animal, canine | 0 | comes in packs; breathes force | Angband d35 |
| inertia hound | regular | 16-21 | quadruped | animal, canine | 0 | comes in packs; breathes inertia | Angband d35 |
| multi-hued hound | regular | 20-25 | quadruped | animal, canine | 0 | comes in packs; breathes acid, frost, lightning, fire, poison | Angband d43 |
| nether hound | regular | 24-29 | quadruped | animal, canine | 0 | comes in packs; breathes nether | Angband d51 |
| plasma hound | regular | 24-29 | quadruped | animal, canine | 0 | comes in packs; breathes plasma | Angband d51 |
| time hound | regular | 24-29 | quadruped | animal, canine | 0 | comes in packs; breathes time | Angband d51 |
| ethereal hound | regular | 28-33 | quadruped | animal, canine | 0 | comes in packs; breathes nether; invisible; walks through walls | Angband 3.0-4.1 d59 |
| chaos hound | regular | 30-35 | quadruped | animal, canine | 0 | comes in packs; breathes chaos | Angband d64 |
| aether hound | regular | 35-40 | quadruped | animal, canine | 0 | comes in packs; breathes almost anything (18 elements) | Angband d74 |

### Dogs and wolves

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| scruffy little dog | regular | town | quadruped | animal, canine | 0 | moves erratically | Angband d0 |
| wild dog | regular | 1-4 | quadruped | animal, canine | 0 | comes in packs | Angband d1 |
| white wolf | regular | 4-9 | quadruped | animal, canine | 0 | comes in packs; moves erratically | Angband d12 |
| blink dog | regular | 7-12 | quadruped | animal, canine | 0 | comes in packs; blinks; pulls you to it; moves erratically | Angband d18 |
| wolf chieftain | regular | 11-16 | quadruped | animal, canine | -7 | comes in packs; darkens rooms; terrifying touch | Angband d26 |
| werewolf of Sauron [in data] | regular | 30-35 | quadruped | animal, canine | -13 | comes in packs; breathes darkness, nether; summons hounds; drains experience; poisons | Angband d63 |

### Cats

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| scrawny cat | regular | town | quadruped | animal, feline | 0 | moves erratically | Angband d0 |
| sabre-tooth tiger [in data] | regular | 8-13 | quadruped | animal, feline | 0 | - | Angband d20 |
| The Cat Lord | unique | 32-35 | quadruped | animal, feline | 0 | comes in packs; summons its kin; pulls you to it; blinding touch; drains dexterity; paralysing touch; invisible | Angband 3.0-4.1 d66 |

### Rodents

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| giant white mouse | regular | 1-4 | quadruped | animal, rodent | 0 | breeds explosively; moves erratically | Angband d1 |
| giant white rat | regular | 1-5 | quadruped | animal, rodent | 0 | poisons; breeds explosively; moves erratically | Angband d4 |
| silver mouse | regular | 1-5 | quadruped | animal, rodent | 0 | drains your light; breeds explosively; moves erratically | Angband d4 |
| giant grey rat | regular | 2-7 | quadruped | animal, rodent | 0 | poisons; breeds explosively; moves erratically | Angband d9 |
| wererat | regular | 6-11 | quadruped | animal, rodent | -5 | casts poison, frost; blinks; curses wounds | Angband d15 |

### Beasts

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| grizzly bear | regular | 6-11 | quadruped | animal | 0 | - | Angband d16 |
| werebear [in data] | regular | 10-15 | quadruped | animal | -7 | - | Angband d24 |
| catoblepas | regular | 12-17 | quadruped | animal | 0 | blinding touch; terrifying touch | Angband d29 |
| mumak [in data] | regular | 16-21 | quadruped | animal | 0 | comes in packs | Angband d35 |
| night mare | regular | 18-23 | quadruped | animal, undead | -9 | drains experience | Angband d39 |

### Hybrid monsters

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| white harpy | regular | 1-4 | quadruped | monstrous | -3 | moves erratically | Angband d2 |
| black harpy | regular | 2-7 | quadruped | monstrous | -4 | moves erratically | Angband d9 |
| hippogriff [in data] | regular | 4-9 | quadruped | monstrous | 0 | - | Angband d11 |
| griffon [in data] | regular | 6-11 | quadruped | monstrous | 0 | - | Angband d15 |
| chimaera | regular | 8-13 | quadruped | monstrous | 0 | breathes fire | Angband d20 |
| gorgimaera | regular | 12-17 | quadruped | monstrous | 0 | breathes fire; paralysing touch | Angband d27 |
| Baphomet the Minotaur Lord | unique | 28-31 | quadruped | monstrous | -12 | breathes force; casts lightning, mana, plasma; slows you | Angband d58 |

### Reptiles and amphibians

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| giant green frog | regular | 1-4 | quadruped | animal | 0 | moves erratically | Angband d2 |
| salamander | regular | 1-4 | quadruped | animal | 0 | moves erratically | Angband d2 |
| cave lizard | regular | 1-5 | quadruped | animal | 0 | - | Angband d4 |
| giant red frog | regular | 2-7 | quadruped | animal | 0 | drains strength; moves erratically | Angband d7 |
| night lizard [in data] | regular | 2-7 | quadruped | animal | 0 | - | Angband d7 |
| giant salamander | regular | 2-7 | quadruped | animal | 0 | breathes fire; moves erratically | Angband d8 |
| basilisk | regular | 12-17 | quadruped | animal | 0 | breathes poison; paralysing touch | Angband d28 |
| greater basilisk | regular | 20-25 | quadruped | animal | -10 | breathes darkness, nexus, poison; paralysing touch; poisons | Angband d45 |

### Snakes

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| large brown snake | regular | 1-4 | serpent | animal, snake | 0 | moves erratically | Angband 3.0-4.1 d1 |
| large white snake | regular | 1-4 | serpent | animal, snake | 0 | moves erratically | Angband d1 |
| large yellow snake | regular | 1-4 | serpent | animal, snake | 0 | moves erratically | Angband 3.0-4.1 d2 |
| large grey snake | regular | 1-5 | serpent | animal, snake | 0 | moves erratically | Angband d4 |
| copperhead snake | regular | 1-5 | serpent | animal, snake | 0 | poisons; moves erratically | Angband d5 |
| rattlesnake | regular | 1-6 | serpent | animal, snake | 0 | poisons; moves erratically | Angband d6 |
| king cobra | regular | 2-7 | serpent | animal, snake | 0 | blinding touch; poisons; moves erratically | Angband d9 |
| black mamba [in data] | regular | 4-9 | serpent | animal, snake | 0 | poisons; moves erratically | Angband d12 |
| serpent of the brownlands | regular | 14-19 | serpent | animal, snake | 0 | blinds; confuses; paralyses; acid touch; blinding touch; poisons; eats weaker monsters; moves erratically | Angband d32 |
| nightcrawler | regular | 32-37 | serpent | animal, snake, undead | -14 | breathes nether; summons undead; casts nether, mana; blinds; smashes your mind; frightens; acid touch | Angband d69 |
| Serpent-Sauron | unique | 49-50 | serpent | animal, snake | -19 | breathes acid, chaos, poison; summons dragons, major demons, greater undead; blinds; blinks; smashes your mind | Angband d99 |

### Nagas

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| black naga [in data] | regular | 1-5 | serpent | monstrous | -3 | moves erratically | Angband d3 |
| green naga | regular | 1-5 | serpent | monstrous | -3 | acid touch; picks up items; moves erratically | Angband d5 |
| red naga | regular | 2-7 | serpent | monstrous | -4 | drains strength; picks up items; moves erratically | Angband d7 |
| guardian naga [in data] | regular | 6-11 | serpent | monstrous | -5 | moves erratically | Angband d15 |
| spirit naga | regular | 12-17 | serpent | monstrous | -7 | blinds; darkens rooms; heals itself; mind blasts; invisible | Angband d28 |

### Birds

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| raven | regular | 1-5 | avian | animal, bird | 0 | - | Angband 3.0-4.1 d4 |
| crow of Durthang | regular | 2-7 | avian | animal, bird | 0 | curses wounds | Angband d7 |
| nighthawk | regular | 2-7 | avian | animal, bird | 0 | - | Angband 3.0-4.1 d8 |
| craban | regular | 6-11 | avian | animal, bird | 0 | comes in packs; shrieks to wake the level | Angband d16 |
| blood falcon [in data] | regular | 8-13 | avian | animal, bird | 0 | - | Angband d20 |
| giant roc | regular | 18-23 | avian | animal, bird | 0 | - | Angband d40 |
| winged horror | regular | 22-27 | avian | animal, bird | 0 | breathes darkness, nether, poison; drains experience | Angband d48 |

### Bats

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| fruit bat | regular | 1-4 | avian | animal, bat | 0 | moves erratically | Angband d1 |
| giant brown bat | regular | 1-6 | avian | animal, bat | 0 | moves erratically | Angband d6 |
| giant tan bat | regular | 6-11 | avian | animal, bat | 0 | comes in packs; terrifying touch; moves erratically | Angband d15 |
| blue dragon bat | regular | 8-13 | avian | animal, bat | 0 | breathes lightning; moves erratically | Angband d21 |
| red dragon bat | regular | 10-15 | avian | animal, bat | 0 | breathes fire; moves erratically | Angband d23 |
| disenchanter bat | regular | 11-16 | avian | animal, bat | 0 | disenchants gear; moves erratically | Angband d26 |
| bat of Gorgoroth | regular | 12-17 | avian | animal, bat | 0 | comes in packs; breathes darkness, poison; frightens; poisons; moves erratically | Angband d28 |
| doombat [in data] | regular | 14-19 | avian | animal, bat | 0 | - | Angband d32 |

### Dragonflies

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| giant green dragon fly | regular | 1-5 | avian | animal, insect | 0 | breathes poison; poisons; moves erratically | Angband d5 |
| giant white dragon fly | regular | 1-5 | avian | animal, insect | 0 | breathes frost; moves erratically | Angband d5 |
| giant black dragon fly | regular | 1-6 | avian | animal, insect | 0 | breathes acid; no melee; moves erratically | Angband d6 |
| Giant bronze dragon fly | regular | 1-6 | avian | animal, insect | 0 | breathes confusion; no melee; moves erratically | Angband 3.0-3.5 d6 |
| giant gold dragon fly | regular | 1-6 | avian | animal, insect | 0 | breathes sound; moves erratically | Angband d6 |

### Insect swarms

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| giant black louse | regular | 2-7 | swarm (new) | animal, insect | 0 | breeds explosively; moves erratically | Angband d9 |
| giant fruit fly | regular | 3-8 | swarm (new) | animal, insect | 0 | breeds explosively; moves erratically | Angband d10 |
| giant flea | regular | 5-10 | swarm (new) | animal, insect | 0 | breeds explosively; moves erratically | Angband d14 |
| hummerhorn | regular | 7-12 | swarm (new) | animal, insect | 0 | breeds explosively; moves erratically | Angband d18 |
| neekerbreeker | regular | 9-14 | swarm (new) | animal, insect | -6 | shrieks to wake the level; poisons; breeds explosively; moves erratically | Angband d22 |
| giant firefly | regular | 11-16 | swarm (new) | animal, insect | 0 | blinding touch; breeds explosively; moves erratically | Angband d26 |

### Ants

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| soldier ant [in data] | regular | 1-4 | arthropod | animal, insect | 0 | - | Angband d1 |
| giant black ant | regular | 1-4 | arthropod | animal, insect | 0 | moves erratically | Angband d2 |
| giant white ant | regular | 1-5 | arthropod | animal, insect | 0 | comes in packs | Angband d3 |
| giant red ant | regular | 2-7 | arthropod | animal, insect | 0 | drains strength | Angband d9 |
| giant silver ant | regular | 10-15 | arthropod | animal, insect | 0 | acid touch; moves erratically | Angband d23 |
| giant grey ant | regular | 11-16 | arthropod | animal, insect | 0 | eats weaker monsters; moves erratically | Angband d26 |
| giant army ant | regular | 13-18 | arthropod | animal, insect | 0 | comes in packs; eats weaker monsters; moves erratically | Angband d30 |
| giant blue ant | regular | 13-18 | arthropod | animal, insect | 0 | comes in packs; moves erratically | Angband d30 |
| giant fire ant [in data] | regular | 16-21 | arthropod | animal, insect | 0 | comes in packs; eats weaker monsters | Angband d35 |
| The Queen Ant | unique | 20-23 | arthropod | animal, insect | 0 | comes in packs; summons its kin | Angband d42 |

### Killer beetles

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| killer brown beetle [in data] | regular | 4-9 | arthropod | animal, insect | 0 | - | Angband d13 |
| killer stag beetle [in data] | regular | 9-14 | arthropod | animal, insect | 0 | moves erratically | Angband d22 |
| killer red beetle | regular | 10-15 | arthropod | animal, insect | 0 | drains strength; moves erratically | Angband d25 |
| killer fire beetle | regular | 12-17 | arthropod | animal, insect | 0 | - | Angband d27 |
| killer slicer beetle [in data] | regular | 13-18 | arthropod | animal, insect | 0 | - | Angband d30 |
| death watch beetle | regular | 14-19 | arthropod | animal, insect | 0 | terrifying touch | Angband d31 |
| killer iridescent beetle | regular | 16-21 | arthropod | animal, insect | 0 | paralysing touch | Angband d37 |
| killer white beetle [in data] | regular | 20-25 | arthropod | animal, insect | 0 | - | Angband d45 |

### Centipedes

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| giant white centipede | regular | 1-4 | arthropod | animal, insect | 0 | moves erratically | Angband d1 |
| giant yellow centipede | regular | 1-4 | arthropod | animal, insect | 0 | - | Angband d1 |
| metallic green centipede | regular | 1-4 | arthropod | animal, insect | 0 | acid touch; moves erratically | Angband d2 |
| metallic blue centipede | regular | 1-5 | arthropod | animal, insect | 0 | moves erratically | Angband d3 |
| metallic red centipede | regular | 1-5 | arthropod | animal, insect | 0 | moves erratically | Angband d3 |
| stegocentipede [in data] | regular | 4-9 | arthropod | animal, insect | 0 | - | Angband d12 |
| giant clear centipede | regular | 6-11 | arthropod | animal, insect | 0 | invisible; camouflaged | Angband d15 |

### Spiders, scorpions and ticks

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| cave spider | regular | 1-4 | arthropod | animal, spider | 0 | comes in packs | Angband d2 |
| giant white tick | regular | 3-8 | arthropod | animal, spider | 0 | poisons | Angband d10 |
| giant tarantula | regular | 6-11 | arthropod | animal, spider | 0 | poisons | Angband d15 |
| giant red scorpion | regular | 6-11 | arthropod | animal, spider | 0 | drains strength | Angband d17 |
| giant yellow scorpion | regular | 9-14 | arthropod | animal, spider | 0 | poisons | Angband d22 |
| giant brown tick | regular | 10-15 | arthropod | animal, spider | 0 | blinding touch; poisons | Angband 3.0-4.1 d25 |
| giant fire tick | regular | 11-16 | arthropod | animal, spider | 0 | moves erratically | Angband d26 |
| giant black scorpion | regular | 12-17 | arthropod | animal, spider | 0 | blinding touch; poisons | Angband d29 |
| giant grey scorpion | regular | 15-20 | arthropod | animal, spider | 0 | poisons | Angband 3.0-4.1 d34 |
| abyss spider | regular | 17-22 | arthropod | animal, spider | -9 | breathes darkness, poison; blinds; confuses; slows you; poisons; hurt by light | Angband d38 |
| aranea | regular | 17-22 | arthropod | animal, spider | -9 | comes in packs; casts fire; curses wounds; paralyses; slows you; poisons; hurt by light | Angband 3.0-4.1 d38 |
| ancient spider | regular | 22-27 | arthropod | animal, spider | -11 | comes in packs; breathes darkness; summons its kin, spiders; drains your mana; heals itself; paralyses | Angband d48 |
| elder aranea | regular | 22-27 | arthropod | animal, spider | -11 | comes in packs; summons its kin, spiders; casts fire; curses wounds; drains your mana; heals itself; paralyses | Angband 3.0-4.1 d48 |
| spider of Gorgoroth | regular | 30-35 | arthropod | animal, spider | -13 | comes in packs; breathes darkness, poison; summons its kin; blinds; confuses; heals itself; frightens; slows you | Angband d63 |

### Worm masses

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| white worm mass | regular | 1-4 | swarm (new) | animal | 0 | poisons; breeds explosively; hurt by light; moves erratically | Angband d1 |
| green worm mass | regular | 1-4 | swarm (new) | animal | 0 | acid touch; breeds explosively; hurt by light; moves erratically | Angband d2 |
| clear worm mass | regular | 1-5 | swarm (new) | animal | 0 | poisons; breeds explosively; invisible; hurt by light; camouflaged; moves erratically | Angband d3 |
| yellow worm mass | regular | 1-5 | swarm (new) | animal | 0 | drains dexterity; breeds explosively; hurt by light; moves erratically | Angband d3 |
| blue worm mass | regular | 1-5 | swarm (new) | animal | 0 | breeds explosively; hurt by light; moves erratically | Angband d4 |
| red worm mass | regular | 1-5 | swarm (new) | animal | 0 | breeds explosively; hurt by light; moves erratically | Angband d5 |
| nether worm mass | regular | 4-9 | swarm (new) | animal | 0 | drains experience; breeds explosively; hurt by light; moves erratically | Angband d12 |
| abyss worm mass | regular | 11-16 | swarm (new) | animal | -7 | drains experience; breeds explosively; invisible; tunnels through rock; hurt by light; moves erratically | Angband d26 |
| wereworm | regular | 16-21 | swarm (new) | animal | 0 | acid touch; drains experience; poisons | Angband d35 |
| disenchanter worm mass | regular | 18-23 | swarm (new) | animal | 0 | disenchants gear; breeds explosively; hurt by light; moves erratically | Angband d40 |

### Icky things

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| clear icky thing | regular | 1-4 | ooze | monstrous | 0 | invisible; camouflaged; moves erratically | Angband d1 |
| white icky thing | regular | 1-4 | ooze | monstrous | 0 | moves erratically | Angband d1 |
| blubbering icky thing | regular | 1-4 | ooze | monstrous | 0 | eats your food; poisons; eats weaker monsters; picks up items; moves erratically | Angband d2 |
| grey icky thing | regular | 1-5 | ooze | monstrous | 0 | moves erratically | Angband d5 |
| green icky thing | regular | 2-7 | ooze | monstrous | 0 | acid touch; moves erratically | Angband d7 |
| bloodshot icky thing | regular | 2-7 | ooze | monstrous | 0 | drains your mana; acid touch; moves erratically | Angband d9 |
| blue icky thing | regular | 5-10 | ooze | monstrous | -5 | blinds; confuses; frightens; eats your food; poisons; breeds explosively; moves erratically | Angband d14 |

### Jellies and oozes

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| white jelly | regular | 1-4 | ooze | ooze | 0 | poisons; never moves; hurt by light | Angband d2 |
| silver jelly | regular | 1-5 | ooze | ooze | 0 | drains your mana; drains your light; never moves | Angband d3 |
| yellow jelly | regular | 1-5 | ooze | ooze | 0 | drains your mana; poisons; never moves; hurt by light | Angband d3 |
| blue jelly | regular | 1-5 | ooze | ooze | 0 | never moves; hurt by light | Angband d4 |
| blue ooze | regular | 1-5 | ooze | ooze | 0 | moves erratically | Angband d5 |
| green jelly | regular | 1-5 | ooze | ooze | 0 | acid touch; never moves; hurt by light | Angband d5 |
| rot jelly | regular | 1-5 | ooze | ooze | 0 | eats your food; drains wisdom; never moves; hurt by light | Angband d5 |
| red jelly | regular | 2-7 | ooze | ooze | 0 | drains strength; never moves; hurt by light | Angband d7 |
| grape jelly | regular | 4-9 | ooze | ooze | 0 | drains your mana; drains experience; never moves; hurt by light | Angband d12 |
| spotted jelly | regular | 4-9 | ooze | ooze | 0 | acid touch; never moves; hurt by light | Angband d12 |
| black ooze | regular | 10-15 | ooze | ooze | 0 | drains your mana; acid touch; breeds explosively; eats weaker monsters; picks up items; moves erratically | Angband d23 |
| acidic cytoplasm | regular | 16-21 | ooze | ooze | 0 | acid touch; picks up items | Angband 3.0-4.1 d35 |

### Molds (stationary)

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| yellow mold | regular | 1-5 | stationary (new) | plant | 0 | never moves; hurt by fire | Angband d3 |
| brown mold | regular | 1-6 | stationary (new) | plant | 0 | never moves; hurt by fire | Angband d6 |
| green mold | regular | 2-7 | stationary (new) | plant | 0 | terrifying touch; never moves; hurt by fire | Angband d8 |
| hairy mold | regular | 3-8 | stationary (new) | plant | 0 | poisons; never moves; hurt by fire | Angband d10 |
| red mold | regular | 8-13 | stationary (new) | plant | 0 | never moves; hurt by fire | Angband d19 |
| shimmering mold | regular | 12-17 | stationary (new) | plant | 0 | never moves; hurt by fire | Angband d27 |

### Mushroom patches (stationary)

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| grey mushroom patch | regular | 1-4 | stationary (new) | plant | 0 | never moves; hurt by fire | Angband d1 |
| shrieker mushroom patch | regular | 1-4 | stationary (new) | plant | 0 | shrieks to wake the level; never moves; no melee; hurt by fire | Angband d2 |
| yellow mushroom patch | regular | 1-4 | stationary (new) | plant | 0 | terrifying touch; never moves; hurt by fire | Angband d2 |
| spotted mushroom patch | regular | 1-5 | stationary (new) | plant | 0 | poisons; never moves; hurt by fire | Angband d3 |
| purple mushroom patch | regular | 1-6 | stationary (new) | plant | 0 | drains constitution; never moves; hurt by fire | Angband d6 |
| clear mushroom patch | regular | 3-8 | stationary (new) | plant | 0 | breeds explosively; invisible; never moves; hurt by fire; camouflaged | Angband d10 |
| magic mushroom patch | regular | 6-11 | stationary (new) | plant | 0 | blinks; darkens rooms; frightens; slows you; hallucination; never moves; hurt by fire | Angband d15 |
| shambling mound | regular | 7-12 | stationary (new) | plant | -6 | comes in packs; shrieks to wake the level; hurt by fire | Angband d18 |
| memory moss | regular | 14-19 | stationary (new) | plant | 0 | makes you forget the map; never moves; hurt by fire | Angband d32 |

### Trees and ents

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| old forest tree | regular | 4-9 | tree (new) | plant | 0 | comes in packs; confuses; never moves; regenerates; hurt by fire | Angband d11 |
| black-hearted huorn | regular | 19-24 | tree (new) | plant | -10 | blinds; darkens rooms; hastes itself; frightens; pulls you to it; regenerates; eats weaker monsters | Angband d42 |
| hasty ent | regular | 24-29 | tree (new) | plant | 0 | comes in packs; tunnels through rock; regenerates; hurt by fire | Angband d52 |

### Floating eyes and beholders

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| radiation eye | regular | 1-5 | eye (new) | aberration | 0 | drains your mana; drains strength; never moves; hurt by light | Angband d3 |
| disenchanter eye | regular | 1-5 | eye (new) | aberration | 0 | drains your mana; disenchants gear; never moves; hurt by light | Angband d5 |
| bloodshot eye | regular | 2-7 | eye (new) | aberration | 0 | drains your mana; blinding touch; never moves; hurt by light | Angband d7 |
| spectator | regular | 12-17 | eye (new) | aberration | 0 | makes you forget the map; paralyses; slows you; curses wounds; paralysing touch | Angband d28 |
| gauth | regular | 16-21 | eye (new) | aberration | -9 | casts frost, lightning; drains your mana; paralyses; teleports you away; curses wounds; disenchants gear | Angband d36 |
| undead beholder | regular | 20-25 | eye (new) | aberration, undead | -10 | summons undead; casts frost, fire, acid, mana, nether; smashes your mind; confuses; drains your mana | Angband d45 |
| Omarax, the Eye Tyrant | unique | 35-38 | eye (new) | aberration | -15 | summons its kin; casts acid, frost, darkness, fire, nether, mana; blinds; smashes your mind; confuses | Angband d73 |

### Quylthulgs (stationary summoners)

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| nexus quylthulg | regular | 14-19 | stationary (new) | aberration | 0 | blinks; teleports you away; invisible; never moves; no melee | Angband d32 |
| demonic quylthulg | regular | 20-25 | stationary (new) | aberration | 0 | summons demons; blinks; teleports away; invisible; never moves; no melee | Angband d45 |
| rotting quylthulg | regular | 20-25 | stationary (new) | aberration | 0 | summons undead; blinks; teleports away; invisible; never moves; no melee | Angband d45 |
| greater demonic quylthulg | regular | 34-39 | stationary (new) | aberration | 0 | summons major demons; blinks; pulls you to it; invisible; never moves; no melee | Angband d71 |
| greater rotting quylthulg | regular | 34-39 | stationary (new) | aberration | 0 | summons greater undead; blinks; pulls you to it; invisible; never moves; no melee | Angband d71 |
| master quylthulg | regular | 36-41 | stationary (new) | aberration | 0 | summons animals, major demons, ancient dragons, greater undead, monsters; blinks; pulls you to it; invisible | Angband d76 |

### Elementals and spirits

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| air spirit | regular | 4-9 | ooze | elemental | 0 | invisible; moves erratically | Angband d12 |
| earth spirit | regular | 6-11 | ooze | elemental | 0 | walks through walls; hurt by stone to mud; moves erratically | Angband d17 |
| water spirit | regular | 6-11 | ooze | elemental | 0 | moves erratically | Angband d17 |
| fire spirit | regular | 7-12 | ooze | elemental | 0 | moves erratically | Angband d18 |
| invisible stalker | regular | 16-21 | ooze | elemental | -8 | invisible; moves erratically | Angband d35 |
| ooze elemental | regular | 16-21 | ooze | elemental | 0 | casts acid; acid touch; eats weaker monsters | Angband d36 |
| smoke elemental | regular | 16-21 | ooze | elemental | 0 | casts fire; darkens rooms; eats weaker monsters | Angband d36 |
| ice elemental | regular | 16-21 | ooze | elemental | 0 | casts frost, ice; eats weaker monsters; hurt by fire | Angband d37 |
| magma elemental | regular | 16-21 | ooze | elemental | 0 | casts fire, plasma; walks through walls; eats weaker monsters | Angband d37 |
| will o' the wisp | regular | 17-22 | ooze | elemental | 0 | blinks; confuses; teleports away; curses wounds; hallucination; invisible; walks through walls | Angband d38 |
| Quaker, Master of Earth | unique | 21-24 | ooze | elemental | 0 | casts acid, shards; causes earthquakes; walks through walls; eats weaker monsters; hurt by stone to mud | Angband d43 |
| Vargo, Tyrant of Fire | unique | 21-24 | ooze | elemental | 0 | casts fire, plasma; eats weaker monsters; moves erratically | Angband d43 |
| Waldern, King of Water | unique | 21-24 | ooze | elemental | 0 | casts frost, water, ice; eats weaker monsters; moves erratically | Angband d43 |
| great earth elemental | regular | 28-33 | ooze | elemental | 0 | breathes shards; casts shards; causes earthquakes; walks through walls; eats weaker monsters | Angband d60 |
| great water elemental | regular | 30-35 | ooze | elemental | 0 | breathes frost; casts water; acid touch; paralysing touch; terrifying touch; eats weaker monsters | Angband d65 |

### Vortices

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| cold vortex | regular | 8-13 | vortex (new) | elemental | 0 | breathes frost; hurt by fire; moves erratically | Angband d21 |
| fire vortex | regular | 8-13 | vortex (new) | elemental | 0 | breathes fire; moves erratically | Angband d21 |
| water vortex | regular | 8-13 | vortex (new) | elemental | 0 | breathes acid; acid touch; moves erratically | Angband d21 |
| energy vortex | regular | 12-17 | vortex (new) | elemental | 0 | breathes lightning; moves erratically | Angband d29 |
| nexus vortex | regular | 16-21 | vortex (new) | elemental | 0 | breathes nexus; moves erratically | Angband d37 |
| plasma vortex | regular | 16-21 | vortex (new) | elemental | 0 | breathes plasma; moves erratically | Angband d37 |
| shardstorm | regular | 16-21 | vortex (new) | elemental | 0 | breathes shards; moves erratically | Angband d37 |
| shimmering vortex | regular | 17-22 | vortex (new) | elemental | 0 | breathes light; shrieks to wake the level; blinding touch; moves erratically | Angband d38 |
| time vortex | regular | 17-22 | vortex (new) | elemental | 0 | breathes time; drains experience; moves erratically | Angband d38 |
| chaos vortex | regular | 24-29 | vortex (new) | elemental | 0 | breathes chaos; hallucination; moves erratically | Angband d53 |
| aether vortex | regular | 28-33 | vortex (new) | elemental | 0 | breathes almost anything (17 elements); acid touch; moves erratically | Angband d60 |
| Wiruin, the Maelstrom | unique | 39-42 | vortex (new) | elemental | 0 | breathes frost, sound; summons its kin; never moves; moves erratically | Angband d80 |
| storm of Unmagic | regular | 46-50 | vortex (new) | elemental | 0 | breathes chaos, disenchantment, time; disenchants gear; drains wands; drains experience; drains all stats | Angband d95 |

### Xorns

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| xorn | regular | 16-21 | (new) | monstrous | 0 | walks through walls; hurt by stone to mud | Angband d36 |
| xaren | regular | 18-23 | (new) | monstrous | 0 | walks through walls; hurt by stone to mud | Angband d40 |

### Golems

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| pukelman | regular | 10-15 | humanoid | construct | 0 | casts acid; confuses; slows you; hurt by stone to mud | Angband d25 |
| mithril golem [in data] | regular | 13-18 | humanoid | construct | 0 | - | Angband d30 |
| Eog golem | regular | 15-20 | humanoid | construct | 0 | - | Angband d34 |
| silent watcher | regular | 16-21 | humanoid | construct | -8 | summons a monster, monsters; confuses; drains your mana; paralyses; mind blasts; shrieks to wake the level | Angband d35 |
| colbran | regular | 16-21 | humanoid | construct | 0 | casts lightning; teleports to you | Angband d36 |
| colossus [in data] | regular | 16-21 | humanoid | construct | 0 | - | Angband d36 |
| drolem | regular | 25-30 | humanoid | construct, dragon | 0 | breathes poison; blinds; confuses; slows you; poisons | Angband d54 |
| bone golem | regular | 32-37 | humanoid | construct, undead | 0 | summons undead; casts nether; smashes your mind; drains your mana; pulls you to it; curses wounds | Angband d68 |
| bronze golem | regular | 36-41 | humanoid | construct, demon | 0 | breathes fire; summons demons; casts lightning, fire, plasma; pulls you to it | Angband d75 |

### Mimics

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| potion mimic | regular | 7-12 | mimic (new) | monstrous | 0 | casts frost; blinds; confuses; frightens; curses wounds; poisons; never moves; camouflaged; disguised | Angband d18 |
| scroll mimic | regular | 8-13 | mimic (new) | monstrous | 0 | summons a monster; casts fire; blinds; confuses; frightens; curses wounds; poisons; never moves; hurt by fire | Angband d21 |
| ring mimic | regular | 12-17 | mimic (new) | monstrous | 0 | summons a monster; casts acid, frost, lightning, fire; blinds; confuses; frightens; curses wounds; poisons | Angband d29 |
| chest mimic | regular | 16-21 | mimic (new) | monstrous | 0 | summons a monster; casts poison; blinds; confuses; frightens; curses wounds; blinding touch; poisons | Angband d35 |

### Creeping coins

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| creeping copper coins | regular | 1-5 | mimic (new) | monstrous | 0 | poisons; disguised | Angband d4 |
| creeping silver coins | regular | 1-6 | mimic (new) | monstrous | 0 | poisons; disguised | Angband d6 |
| creeping gold coins | regular | 3-8 | mimic (new) | monstrous | 0 | poisons; disguised | Angband d10 |
| creeping mithril coins | regular | 4-9 | mimic (new) | monstrous | 0 | poisons; disguised | Angband d13 |
| creeping adamantite coins | regular | 12-17 | mimic (new) | monstrous | 0 | poisons; disguised | Angband d27 |

### Lurkers

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| lurker | regular | 5-10 | mimic (new) | monstrous | 0 | invisible; never moves; disguised | Angband d14 |
| trapper | regular | 16-21 | mimic (new) | monstrous | 0 | paralysing touch; invisible; never moves; disguised | Angband d36 |

### Ghosts

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| green glutton ghost | regular | 1-5 | incorporeal (new) | undead | -3 | eats your food; invisible; walks through walls; moves erratically | Angband d5 |
| lost soul | regular | 2-7 | incorporeal (new) | undead | -4 | drains your mana; teleports away; drains wisdom; invisible; walks through walls; picks up items | Angband d7 |
| moaning spirit | regular | 4-9 | incorporeal (new) | undead | -5 | frightens; teleports away; drains dexterity; terrifying touch; invisible; walks through walls; moves erratically | Angband d12 |
| shade | regular | 15-20 | incorporeal (new) | undead | -8 | blinds; drains your mana; paralyses; drains experience; drains intelligence; terrifying touch; invisible | Angband d34 |
| spectre | regular | 16-21 | incorporeal (new) | undead | -9 | blinds; drains your mana; paralyses; drains experience; drains wisdom; terrifying touch; invisible | Angband d37 |
| spirit troll | regular | 18-23 | incorporeal (new) | undead | -9 | invisible; walks through walls; regenerates | Angband d40 |
| dread | regular | 20-25 | incorporeal (new) | undead | -10 | comes in packs; casts nether; blinds; confuses; drains your mana; paralyses; drains strength; invisible | Angband d44 |
| dreadmaster | regular | 25-30 | incorporeal (new) | undead | -12 | summons undead; casts nether; blinds; confuses; drains your mana; paralyses; sends you to another level | Angband d54 |
| dreadlord | regular | 29-34 | incorporeal (new) | undead | -13 | comes in packs; summons undead; casts nether; blinds; blinks; smashes your mind; confuses; drains your mana | Angband d62 |
| Tselakus, the Dreadlord | unique | 33-36 | incorporeal (new) | undead | -14 | summons greater undead, its kin; casts darkness, nether; blinds; confuses; paralyses; drains strength; invisible | Angband d68 |

### Skeletons

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| skeleton kobold | regular | 1-5 | humanoid | undead | -3 | - | Angband d5 |
| skeleton orc | regular | 2-7 | humanoid | undead | -4 | - | Angband d8 |
| skeleton human | regular | 4-9 | humanoid | undead | -5 | - | Angband d12 |
| skeleton troll | regular | 13-18 | humanoid | undead | -8 | regenerates | Angband d30 |
| skeleton etten | regular | 14-19 | humanoid | undead | -8 | regenerates | Angband d33 |
| skeleton ettin | regular | 14-19 | humanoid | undead | -8 | regenerates | Angband 3.0-4.1 d33 |
| hand druj | regular | 26-31 | humanoid | undead | -12 | casts acid, frost, lightning, fire; blinds; confuses; darkens rooms; makes you forget the map; frightens | Angband d57 |
| eye druj | regular | 31-36 | humanoid | undead | -14 | summons undead; casts nether, mana; smashes your mind; never moves; no melee | Angband d66 |
| skull druj | regular | 35-40 | humanoid | undead | -15 | summons undead; casts water, nether, plasma; smashes your mind; creates traps; curses wounds; never moves | Angband d74 |
| Cantoras, the Skeletal Lord | unique | 41-44 | humanoid | undead | -17 | summons greater undead; casts nether, water, ice, mana; smashes your mind; frightens; pulls you to it | Angband d84 |

### Zombies and mummies

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| zombified kobold | regular | 2-7 | humanoid | undead | -4 | hurt by fire | Angband d7 |
| zombified orc | regular | 4-9 | humanoid | undead | -4 | hurt by fire | Angband d11 |
| zombified human | regular | 4-9 | humanoid | undead | -5 | hurt by fire | Angband d12 |
| mummified orc | regular | 8-13 | humanoid | undead | -6 | hurt by fire | Angband d21 |
| mummified human | regular | 10-15 | humanoid | undead | -7 | hurt by fire | Angband d24 |
| mummified troll | regular | 16-21 | humanoid | undead | -9 | hurt by fire | Angband d37 |
| mummified chieftain | regular | 17-22 | humanoid | undead | -9 | comes in packs; summons undead; casts frost, poison, nether; blinds; darkens rooms; drains your mana | Angband d38 |

### Wights and wraiths

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| forest wight | regular | 10-15 | humanoid | undead | -7 | drains your mana; frightens; drains experience; hurt by light; moves erratically | Angband d24 |
| grave wight | regular | 13-18 | humanoid | undead | -8 | darkens rooms; frightens; curses wounds; drains experience; hurt by light; moves erratically | Angband d30 |
| emperor wight | regular | 16-21 | humanoid | undead | -9 | comes in packs; casts nether; paralyses; frightens; curses wounds; drains experience; hurt by light | Angband d37 |
| white wraith | regular | 17-22 | humanoid | undead | -9 | darkens rooms; frightens; curses wounds; drains experience; hurt by light | Angband d38 |
| grey wraith | regular | 20-25 | humanoid | undead | -10 | casts frost; darkens rooms; paralyses; frightens; curses wounds; drains experience; hurt by light | Angband d45 |
| black wraith | regular | 22-27 | humanoid | undead | -11 | casts nether; blinds; paralyses; frightens; curses wounds; drains experience; hurt by light | Angband d49 |
| nether wraith | regular | 25-30 | humanoid | undead | -12 | casts nether; blinds; darkens rooms; mind blasts; frightens; curses wounds; drains experience; invisible | Angband d54 |
| nightwing | regular | 28-33 | humanoid | undead | -13 | summons undead; casts nether, mana; blinds; smashes your mind; frightens; curses wounds; disenchants gear | Angband d61 |
| nightwalker | regular | 34-39 | humanoid | undead | -15 | summons undead; casts nether, mana; blinds; smashes your mind; frightens; disenchants gear; hurt by light | Angband d73 |
| Ji Indur Dawndeath | unique | 39-42 | humanoid | undead | -16 | summons undead, Ringwraiths; casts acid, frost, lightning, fire, nether; blinds; paralyses; frightens | Angband d81 |

### Vampires

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| master vampire | regular | 16-21 | humanoid | undead, vampire | -9 | casts nether; confuses; darkens rooms; paralyses; mind blasts; frightens; pulls you to it; curses wounds | Angband d36 |
| elder vampire | regular | 28-33 | humanoid | undead, vampire | -12 | comes in packs; summons undead; casts nether; smashes your mind; darkens rooms; drains your mana; paralyses | Angband d59 |

### Liches

| Name | Kind | Depth | Body | Tags | Align | Trick | Source |
|---|---|---|---|---|---|---|---|
| master lich | regular | 18-23 | humanoid | undead | -9 | comes in packs; summons undead; blinds; blinks; smashes your mind; confuses; drains your mana; paralyses | Angband d41 |
| demilich | regular | 25-30 | humanoid | undead | -12 | summons demons, undead; blinds; blinks; smashes your mind; confuses; drains your mana; makes you forget the map | Angband d54 |
| archlich | regular | 30-35 | humanoid | undead | -13 | summons demons, greater undead; casts nether; blinks; smashes your mind; drains your mana | Angband d64 |
| black reaver | regular | 35-40 | humanoid | undead | -15 | summons undead; casts mana, nether; blinds; smashes your mind; confuses; drains your mana; paralyses | Angband d74 |
| Feagwath, the Undead Sorcerer | unique | 37-40 | humanoid | undead | -15 | comes in packs; summons its kin, monsters, undead; casts mana, nether; blinds; blinks; smashes your mind | Angband d77 |

## Habitats: where a monster may spawn

Some monsters only make sense in certain terrain, so placement will need a habitat rule per
species (once levels have that terrain; see `docs/levelgen.md` phases 3-4):

- **Deep water / lakes**: Charybdis (a whirlpool in the lake), Scylla, eels, krakens, the watcher
  in the water, deep ones, Dagon, kelpies, nixies, rusalki, kappa, Moby Dick, Leviathan,
  Jormungandr, Sedna. Brogue's eels and krakens are restricted to deep water already
  (MONST_RESTRICTED_TO_LIQUID, `BrogueCE/src/brogue/Rogue.h:2079`).
- **Darkness / the abyss**: the grue only spawns and moves where there is no light; star vampires,
  Ungoliant's brood and nightgaunts prefer it.
- **Lava and fire**: fire jotnar, salamanders, ifrits, Surtr, the balrogs.
- **Chasm edges and open air**: rocs, harpies, the Ziz, thunderbirds.
- **Mazes and labyrinths**: the minotaur and the Minotaur of Crete (Crawl puts its minotaur in the
  Labyrinth portal, later the Gauntlet).
- **Forests and overgrowth**: huorns, ents, leshy, Old Man Willow.
- **Tombs and crypts**: mummies, ushabti, Imhotep, wights and draugr in barrows.

Spawning would check the habitat for every tile of the footprint. Monsters with a habitat stay in
it (an eel never leaves the water), which also gives the player a safe side of the shore.

Habitats are hard rules; preferred biomes (in the data now) and themed areas (orc pits,
graveyards, goblin warrens) are softer, and are planned in `docs/biomes.md`.

## Unique coverage by depth

Generated from the tables above. "In range" counts every unique whose depth range covers
the level (duplicates such as Mammon, listed twice, count twice); "starts here" lists the
uniques whose range begins at that depth. Every depth from 1 to 50 has at least one. The
uniques in the game's data cover every depth too (test: `every_depth_has_a_unique`).

| Depth | In range | Starts here |
|---|---|---|
| 1 | 4 | Bill Ferny, Fang, Grip, Smeagol |
| 2 | 9 | Bilbo Baggins, Bullroarer the Hobbit, Johnny Appleseed, The Big Bad Wolf, The White Rabbit |
| 3 | 15 | Brodda, Grishnakh, Hansel and Gretel, Lagduf, Merry and Pippin, Mughash the Kobold Lord, Wormtongue |
| 4 | 19 | El Chupacabra, Frodo Baggins, Jenny Greenteeth, Momotaro, Orfax, Samwise Gamgee |
| 5 | 21 | Boldor, Golfimbul, Grendel, The Witch of the Gingerbread House |
| 6 | 24 | Ali Baba, David, Jersey Devil, Saci, Tasslehoff Burrfoot, The Dover Demon, The Huntsman, Ufthak of Cirith Ungol |
| 7 | 22 | Coyote, Nar, Puss in Boots |
| 8 | 29 | Aladdin, Davy Crockett, Gorbag, Old Man Willow, Pombero, Puck (Robin Goodfellow), Shagrat, The Black Knight, The Brave Little Tailor, The Caterpillar, The Mechanical Turk, The Ogre of the Castle |
| 9 | 27 | Bolg, Grendel's Mother, Mothman, The Pied Piper of Hamelin |
| 10 | 36 | Alice, Azog the Defiler, Beowulf, Black Shuck, Captain Kidd, Lugdush, Minsc and Boo, Nemean Lion, Sweeney Todd, The Captain of the Forty Thieves, The Duchess, Ugluk, Vasilisa the Wise |
| 11 | 35 | Angamaite of Umbar, Goliath of Gath, Ibun, Khim, Rumpelstiltskin, Sangahyando of Umbar |
| 12 | 47 | Anansi, Anne Bonny and Mary Read, Atalanta, Bigfoot (Sasquatch), Black Annis, Boromir of Gondor, Caliban, Herne the Hunter, Hua Mulan, Humpty Dumpty, Jack the Giant Killer, John Henry, Joukahainen, Mim, Morgiana, Nightingale the Robber, Sinbad the Sailor, Sir Bedivere, The Flatwoods Monster, Tomoe Gozen |
| 13 | 46 | Beorn, Draebor, Miyamoto Musashi, Mr. Hyde, The Juniper Tree's bird, The March Hare, Uldor the Accursed |
| 14 | 54 | Banquo's Ghost, Bell Witch, Bert, Blackbeard, Faramir, Jack's Giant (Blunderbore), Kaveh the Blacksmith, Pecos Bill, Peter Pan, Sadko, Samson, The Crocodile, The Mad Hatter, The Old Man of the Sea, The Questing Beast, The Tin Woodman, Tom the Stone Troll |
| 15 | 52 | Gimli, Herbert West, La Llorona, Legolas Greenleaf, Long John Silver, Nanaue, Sasaki Kojiro, Tweedledum and Tweedledee |
| 16 | 54 | Arachne, Bluebeard, Cain, Captain Hook, El Silbon, Eowyn, Friar Bacon's Brazen Head, Iago, Jason, Lokkak, Sir Percival, The Beast of Gevaudan, The Phantom of the Opera, Ulfang the Black |
| 17 | 45 | Dorian Gray, Iktomi, Lorgan, The Walrus and the Carpenter |
| 18 | 55 | Alyosha Popovich, Caligula, Castamir the Usurper, Count Cagliostro, Drizzt Do'Urden, Frankenstein's Creature, Iara, Joan of Arc, Kullervo, Ogopogo, Orthrus, Polyphemus, Radagast the Brown, Rasputin, Talus, The Cheshire Cat, The Golem of Prague, The Maghrebi Sorcerer, The Weird Sisters, Theseus, Zhu Bajie (Pigsy) |
| 19 | 46 | Countess Bathory, Gorlim, Hunahpu and Xbalanque, Kavlax the Many-Headed, The White Knight |
| 20 | 56 | Bowser, Conan the Cimmerian, Gilles de Rais, Herod, Hippolyta, Ilya Muromets, Kamapua'a, Lady White Bone, Lemminkainen, Nostradamus, Paracelsus, Paul Bunyan, Perseus, Richard III, Rogrog the Black Troll, Scheherazade, Sherlock Holmes, Sigurd the Volsung, Sturm Brightblade, The Green Knight, The Queen Ant, The Yeti, Tom Bombadil, the Minotaur of Crete |
| 21 | 58 | Charon, Headless Horseman, Humbaba, Quaker, The Erl-King, Vargo, Waldern, Wilbur Whateley |
| 22 | 61 | Dr. Henry Armitage, Eshu, Fafnir, Kupe, Maui, Minamoto no Raiko, Nero, Odysseus, Rakhsh, Sir Gawain, The False Maria, The Ghost of Hamlet's Father, The Loch Ness Monster, Treebeard, Vlad the Impaler |
| 23 | 52 | Achilles, Baba Yaga, Durin's Bane, Eol, Imhotep |
| 24 | 60 | Ariel, Beowulf's Dragon, Brynhild the Valkyrie, Cu Chulainn, Dionysus, Enkidu, John Dee and Edward Kelley, Macbeth, Macduff, Phlegyas, Rabbi Loew, Randolph Carter, Saint George, Shelob, Sundiata Keita, The Queen of Hearts, Tugarin Zmeyevich |
| 25 | 43 | Aragorn, Harowen the Black Hand, Itangast the Fire Drake, Lernaean Hydra, Scatha the Worm, The Snow Queen |
| 26 | 56 | Bastet, Dobrynya Nikitich, Fionn mac Cumhaill, Great Grey Wolf Sif, Guan Yu, Heracles, Ilmarinen, Ivan the Terrible, Mokele-mbembe, Oberon and Titania, Og, Rostam, Shuten-doji, Talos of Crete, Te Wheke-a-Muturangi, The Red Queen, The Red and White Dragons, The White Queen, Xanathar |
| 27 | 49 | Ar-Pharazon the Golden, Div-e Sepid, Medusa, The Bull of Heaven, Thrym, Zmey Gorynych |
| 28 | 55 | Afrasiab, Ammit, Attila the Hun, Baphomet the Minotaur Lord, Camazotz, Faust and Mephistopheles, Hrungnir, Idolishche Poganoye, Moby Dick, Nicolas Flamel, Nimue, Pyramid Head, Sir Lancelot, The Malebranche |
| 29 | 46 | Arien, Fundin Bluecloak, Gilim, Hermes, Rangda, Saruman of Many Colours |
| 30 | 64 | Abraham Van Helsing, Agrat bat Mahlat, Aphrodite, Bel, Dagon, Gilgamesh, Glooscap, Glorfindel, Hanuman, Hephaestus's Golden Maidens, Hydra, Iku-Turso, Jadis, Link, Minos, Morgan le Fay, Moses, Ornstein and Smough, Sir Galahad, Smaug the Golden, Strahd von Zarovich, Sun Wukong, Sycorax, Tevildo, The Flying Dutchman, Thulsa Doom, Utgard-Loki, Virgil |
| 31 | 55 | Demeter, Sobek, Tamamo-no-Mae, The Jabberwock, The Morrigan, The Mouth of Sauron |
| 32 | 56 | Arjuna, Davy Jones, Elric of Melnibone, Kumbhakarna, Lilith, Mordenkainen, Prometheus, The Cat Lord, The Sea Tsar, Thuringwethil, Zahhak |
| 33 | 56 | Antaeus, Anubis, Artemis, Cerberus, Koschei the Deathless, Levistus, Nan, Sedna, The Black Pharaoh, Tselakus, Uriel |
| 34 | 66 | Artorias the Abysswalker, Balor of the Evil Eye, Bull Demon King, Elrond Half-elven, Erlang Shen, Fereydun, Garmr, Ged (Sparrowhawk), Hephaestus, Juiblex, King Arthur, Louhi, Mammon, Nimrod, Pele, Raphael, Scylla, The Shadow, The Spidertron, Thoth |
| 35 | 52 | Apollo, Charybdis, Chiyou, Mahishasura, Omarax, Osse, Sekhmet, The King in Yellow, Yeenoghu |
| 36 | 61 | Dracula, Elminster, Freyja, Gandalf the Grey, Geryon, Glaurung, Lamashtu, Loki, Mordred, Prospero, Shango, Solomon, The Simurgh, Ungoliant, Vainamoinen, Yamata no Orochi |
| 37 | 54 | Atlas, Belial, Feagwath, Kukulkan, Makar, Ravana, beholder hive-mother |
| 38 | 56 | Acererak, Adunaphel the Quiet, Ares, Azriel, Chernobog, Count Ugolino, Gonggong, Isis, Kingu, Merlin, Supay, Tuonetar, Tyr, Uvatha the Horseman |
| 39 | 46 | Akhorahil the Blind, Ji Indur Dawndeath, Maeglin, Nidhogg, Ren the Unclean, Samael, Thanatos, Wiruin, Yinglong |
| 40 | 58 | Baldur the Beautiful, Dispater, Draugluin, Dwar, Echidna, Ganon, Graz'zt, Hel, Hermes Trismegistus, Hine-nui-te-po, Horus, Nodens, Pazuzu, Rama, Ryujin, Tezcatlipoca, Ziz |
| 41 | 52 | Ancalagon the Black, Athena, Beelzebub, Cantoras, Gabriel, Galadriel, Hoarmurath of Dir, Khamul, Set, The Kraken of Tennyson, Vritra |
| 42 | 52 | Abaddon, Behemoth, Ereshkigal, Hades, Heimdall, Hera, Orcus, Osiris, Quetzalcoatl, Sephiroth, The Witch-King of Angmar |
| 43 | 48 | Carcharoth, Hastur, Huan, Leviathan, Lungorthin, Measse, Mephistopheles, Mictlantecuhtli, Poseidon |
| 44 | 49 | Apep, Aslan, Azhi Dahaka, Baalzebub, Bahamut, Durga, Fenrir, Gandalf the White, Metatron, Nyarlathotep, Thor, Viracocha, tarrasque |
| 45 | 41 | Iblis, Kronos, Lolth, Shub-Niggurath, Vecna |
| 46 | 42 | Beatrice, Demogorgon, Diablo, Earendil the Mariner, Gothmog, Jormungandr, Lord Foul the Despiser, Marduk, Michael, Odin the Allfather, Qlzqqlzuup, Ra, The Engineer |
| 47 | 39 | Ahriman (Angra Mainyu), Asmodeus, Gwyn, Surtr, The Four Horsemen, Tiamat, Typhon, Zeus |
| 48 | 33 | The Antichrist, Yog-Sothoth |
| 49 | 26 | Cthulhu, Lucifer, Sauron, Serpent-Sauron |
| 50 | 11 | Morgoth |

Totals: 515 unique rows, 115 of them heroes.
