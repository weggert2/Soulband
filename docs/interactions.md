# Interactions: combat, stealth and items

Ideas for later specs, with what the reference games do and where (paths relative to `coderef/`).
Nothing here is built yet; `docs/monsters.md` describes what exists and `docs/todo.md` has the
order of the specs that will build these.

## Combat feel (Souls-style)

- **Telegraphed heavy attacks.** A big monster "raises its club" one turn, then smashes the next;
  stepping away or shielding is the answer. None of the references has a literal wind-up. Closest
  patterns: Crawl's visible charge-up states (`crawl/crawl-ref/source/mon-cast.cc:6737-6762`
  ENCH_SPELL_CHARGED, `enchant-type.h:145` ENCH_BUILDING_CHARGE, the boulder beetle's
  ENCH_ROLLING `mon-cast.cc:8615`, channelled rays `mon-act.cc:2194-2205`) and Brogue's slow
  casters and slow hitters (MONST_CAST_SPELLS_SLOWLY, `BrogueCE/src/brogue/Monsters.c:2116`; the
  underworm's 200-tick attacks). This is new design.
- **Poise and stagger.** Each creature has poise; heavy hits wear it down, and breaking it costs a
  turn and opens a critical window. Crawl: `monster::stagger` (`monster.cc:5828-5836`) and
  ENCH_DAZED (`mon-act.cc:2186-2192`). Brogue: maces and hammers push the target back and take an
  extra recovery turn (`Globals.c:1591-1592`), ogres stagger (`Combat.c:999-1013`). NetHack's
  "steadfast" (`src/uhitm.c:5233-5262`) is the anti-stagger stat.
- **Backstabs and advantage.** Tiered: helpless or asleep targets take a full backstab, unaware
  ones a partial one. Crawl's stab table (`fight.cc:645-728`, `attack.cc:1570-1610`); Brogue's
  sneak attack x3 (x5 with a dagger) and the "flat-footed" lost turn (`Combat.c:1066-1117`);
  NetHack only lets you backstab things that have a back and are fleeing or helpless
  (`src/uhitm.c:923-967`). D&D-style advantage (roll twice, keep the better) for attacking from
  hiding, flanking, or a staggered target; disadvantage for attacking while blinded or seized.
- **Knockback into hazards.** Shove monsters into chasms, lava, traps or each other. Crawl's
  knockback, trample, drag and wall crush (`melee-attack.cc:652-670, 4845-4960`), with guards
  against cheap deaths (`melee-attack.cc:4866`); NetHack knockback needs a much larger attacker
  and a blunt weapon (`src/uhitm.c:5264-5360`); Brogue's force runic launches the target into
  walls for damage (`Combat.c:~506-560`) and monsters fall through chasms (`Time.c:1376-1382`).
- **Morale.** Monsters flee, beg, surrender or rally. Brogue: flee under 25% HP, come back over 75%
  (`Rogue.h:2065`, `Monsters.c:1775-1810`); goblin bands avoid corridors until hit, then enrage
  (`Combat.c:331-333`). NetHack: hurt monsters sometimes flee (`src/uhitm.c:625`,
  `src/monmove.c:462-526`). Crawl has no surrender; nearest are pacifying, Beogh's deathbed
  conversion and Gozag's bribes. Temperament (`docs/monsters.md`) decides who breaks first.
- **Opportunity attacks** when you step away from an adjacent enemy (Crawl `mon-act.cc:3651-3680`).
- **Grabs and constriction** that block knockback and movement (Crawl `melee-attack.cc:4189-4205`;
  Brogue's bog monster "seizes your legs", `Combat.c:1074-1093`).
- **Aux attacks from body parts**: horns headbutt, hooves kick, tails slap; sever the tail and the
  attack is gone (Crawl `melee-attack.cc:2019-2480`).

## One signature trick per monster

Every monster should have one thing that makes it play differently:

- Hydra: cut heads grow back as two unless the stump is burned ("The flame cauterises the wound!",
  Crawl `melee-attack.cc:3151-3192`, the message at 3171). NetHack's pudding splits when hit with
  iron instead (`src/uhitm.c:1618-1640`); Brogue's jellies split on every hit (`Combat.c:207-305`).
- Acid mound: hitting it corrodes your weapon, its touch weakens your armour (Brogue
  `Combat.c:397-405, 1040`; NetHack passive erosion `src/uhitm.c:6144-6193`; Crawl acid splash
  `melee-attack.cc:3325-3354`).
- Monkey: steals an unequipped item and runs; kill it to get the item back (Brogue
  `Combat.c:426-480`; NetHack nymphs and leprechauns `src/steal.c`).
- Eels: hit from deep water and submerge; levitating or standing on a bridge makes you safe
  (Brogue `Rogue.h:2079-2080`, `Combat.c:1044`).
- Vampire bats: drain life and flit erratically (Brogue MA_TRANSFERENCE, MONST_FLITS); a vampire
  that "becomes" bats and must be found among them (MA_ENTER_SUMMONS, `Monsters.c:989, 1047`).
- Others to borrow: bloats that burst (caustic gas, a hole to the next level), the zombie's rot
  gas, the floating eye that paralyses you if you hit it, mind flayers blocked by helmets (NetHack
  `src/uhitm.c:3251-3263`), trolls that regenerate and revive unless the corpse is dealt with.

## Disarm, re-arm and gear on monsters

- **Player disarm action**: knock the weapon away. NetHack's bullwhip has skill-scaled outcomes:
  the weapon lands at your feet, in your hand, or under the monster, and a cursed (welded) weapon
  can't be taken (`src/apply.c:2958-3245`). Crawl's `monster::disarm` drops it on your tile
  (`monster.cc:6464-6500`).
- Monsters re-arm themselves: they pick up a dropped weapon or switch to a backup (NetHack
  `muse.c` item pickup `searches_for_item` 2706-2783; Crawl `wants_weapon`, `swap_weapons`).
- Monsters disarm you back (NetHack MUSE_BULLWHIP, `muse.c:2549-2572`).
- Attacks depend on the weapon: a better weapon hits harder, and a disarmed monster falls back to
  its natural attacks (`docs/monsters.md`).
- A monster's weapon drops when it dies, or breaks (an acid spell melts it); you can melt their
  armour too.
- Body plans gate item use: no hands, no potions or wands. NetHack checks exactly this before a
  monster uses an item (`muse.c:454, 635, 1428-1429`). Sever a goblin's hand and it can't drink.

## Stealth as a real mechanic

- Stealth range from light, shadow, armour weight, resting and invisibility (Brogue
  `Time.c:676-700`), compared with each monster's perception (Brogue `Monsters.c:1621-1660`, Crawl
  `player_stealth` / `monster_perception`). Heavy armour costs stealth: a classless trade-off.
- States: asleep, wandering, hunting, distracted (Crawl: "distracted" means the monster's target
  isn't you, `mon-util.cc:3423`), fleeing.
- Surprise: the first hit on an unaware monster is a backstab and the monster loses its turn.
- Sleep: Brogue puts 75% of monsters to sleep at generation; some monsters never sleep, some
  (NetHack's ettin, two heads) are hard to sneak past (`src/monmove.c:327-354`).
- Vanishing: break line of sight and become "lost" again. Crawl's monster description teaches it:
  "it has not noticed you - yet".
- Hide-in-plain-sight: stand still in shadow and stay unseen even in view (Brogue's ring of
  stealth text, "Staying motionless and lurking in the shadows", `Globals.c:1658`; Crawl
  Dithmenos shadow abilities).
- Noise: attacks and dying monsters make noise (Crawl `attack.cc:1615-1632`); alarm monsters and
  traps call others.

## Stealing from monsters

Steal their healing potion before they drink it. Three outcomes:

- success: the item is yours;
- stolen but it breaks: a potion shatters (glass damage, and the vapour affects both of you; a
  broken healing potion's vapour heals a little, NetHack `potion.c:1982-2011`);
- fail: you get nothing and the monster notices you.

NetHack has the pieces: a player in nymph form steals item by item, and "You snatched but dropped
%s." when you can't hold it (`src/uhitm.c:2190-2275`); potions always break when thrown
(`dothrow.c:2677-2700`). Monster AI drinks the best healing first (`muse.c:336-350`), so stealing
that one takes away exactly the escape it would use. Suggested modifiers: asleep, paralysed or
blind targets are easier; carried items are easier than wielded or worn ones; cursed or welded
items can't be taken.

## Gear damage: asymmetric

- **Enemy gear can be destroyed.** Break their armour, melt it with acid, shatter their weapon.
- **Player gear erodes but is never lost.** It degrades in stages and can become "broken" (no
  benefit at all), but it stays in your pack and can be repaired. Crawl went the same way: it
  replaced item destruction with temporary corrosion (`crawl-ref/docs/changelog.txt:5578, 5705,
  5634`).
- **Artifacts** can be immune to some damage types.
- **Consumables can be destroyed**, carefully chosen: scrolls and books burn, potions shatter with
  shard damage (cold freezes and shatters them, fire boils them), wands may be susceptible to cold
  or shock. NetHack's element table is the model (`src/zap.c:5830-5948`: each eligible item has a
  1/3 chance; worn items can shield the pack). Counter-items: grease, blessing, fireproofing
  (NetHack `src/trap.c:171-341`). Be careful about which items can break: losing an artifact or
  a unique quest item to a stray fireball isn't fun.
- A rust trap that aims at a body part (head hits the helmet, right arm the weapon; NetHack
  `trap.c` rust trap) fits bodies made of parts well.

## Wonky item interactions (NetHack-style)

Discoverable combinations that reward experimenting:

- Throw potions as grenades: a potion of blindness blinds any monster with eyes, whatever its
  blessing (NetHack `potion.c:1826-1834`); paralysis and sleep work too; you can get splashed.
- Curse or bless items with holy and unholy water; dip items in potions and fountains
  (NetHack `potion.c` dipping, `fountain.c`).
- Read scrolls while confused for alternate effects: confused enchant armour fireproofs it
  (NetHack `read.c:1140-1157`), confused destroy armour does the opposite of what it says.
- Break a wand for a big blast (NetHack `apply.c`, damage = charges x 4).
- Cold freezes water into a bridge and lava into floor (NetHack `zap.c`).
- Lit oil as a firebomb; fire spreads through grass (Brogue's fire ecology, `Globals.c:447-497`).
- Alchemy (mixing potions) can explode (NetHack `potion.c`).

## Shoving, falling and changing what a monster is made of

The battlefield as a weapon: push monsters into hazards, or change them into something else.

- **A shove action.** None of the five has a player shove. NetHack only swaps places with pets
  and peacefuls (`NetHack/src/hack.c:2098-2227`), Crawl swaps with allies (`player.cc:421-517`)
  and lets monsters push past each other (`monster_shover`, `mon-util.cc:3689-3720`). Soulband
  can add one: a turn spent shoving an adjacent monster one tile away, opposed by size (a giant
  can't be shoved by a man) and poise, and blocked by grabs. Two-handed blunt weapons and shield
  bashes knock back further.
- **Into a chasm**: it falls to the next level, takes fall damage, and is waiting when you go
  down (Brogue's `monstersFall`, `BrogueCE/src/brogue/Time.c:1361-1410`; with persistent levels
  it stays there). **Into deep water**: heavy and non-swimming monsters sink or drop what they
  carry (Brogue makes the player drop items in deep water, `Time.c:463-490`; Crawl drowns
  monsters knocked into water, `mons_check_pool`, `mon-death.cc:3794-3847`). **Into lava**: dead,
  unless it is fire-born (Crawl's knockback, `actor.cc:1042-1099`). **Into a trap** or into
  another monster: both take the hit.
- **Freezing.** Cold freezes a monster solid for a few turns: it can't act, and a heavy blow
  shatters it (bonus damage, or an instant kill on a small one). Crawl's flash-freeze
  (`ENCH_FROZEN`, `crawl/crawl-ref/source/beam.cc:5207-5219`) slows rather than stops. Wet
  monsters freeze faster (wet plus cold, `docs/design.md`). Cold also freezes water into a
  bridge (NetHack `zap.c`), or freezes a swimmer in place.
- **Turning to stone.** Petrification over a few turns, as in Crawl (petrifying, then petrified:
  `beam.cc:1971-1981`, `mon-ench.cc:523-535`) and NetHack (`minstapetrify`,
  `NetHack/src/trap.c:3879-3901`). A statue blocks the corridor and can be smashed for rubble or
  pushed into water. Sources: Medusa's head (a severed part), a cockatrice corpse wielded with
  gloves (NetHack, `src/uhitm.c:1154-1172`), basilisk gaze, a wand. Stone trolls caught in
  daylight become statues too (see "Terrain").
- **Melting.** Acid dissolves a monster's armour and then the monster: corroded armour gives no
  protection, and constructs and skeletons melt to slag. NetHack erodes items by type
  (`erode_obj`, `trap.c:171-354`), Crawl corrodes AC (`monster::corrode`, `monster.cc:4173-4199`),
  Brogue's acid monsters wear down your armour when they hit you and your weapon when you hit
  them (`Combat.c:397, 1040`).
- **A wand of digging.** Zapped down, it opens a hole you fall through to the next level, a quick
  escape; zapped at the floor under a monster, it drops the monster instead. NetHack
  (`zap_dig` and `dighole`, `NetHack/src/dig.c:886-1025, 1549-1755`) and Brogue's potion of
  descent (`Items.c:7292-7295`) both make holes. Zapped sideways it tunnels through walls.
- **Setting traps.** Carry a bear trap or a land mine and arm it over a few turns (NetHack's
  `use_trap` and `set_trap`, `NetHack/src/apply.c:2824-2955`), then lure monsters over it. Angband
  and Umoria have glyphs monsters won't cross instead (`angband/src/effect-handler-general.c:700-727`,
  `umoria/src/spells.cpp:2097-2103`). Monsters avoid traps they have seen you set; animals and
  brainless ones don't. Snares, nets, caltrops, a tripwire with a bell, a pit with spikes.
- **Gas spreads, as in Brogue.** Gas has a volume per tile that evens out with its neighbours
  each turn and leaks into chasms (`updateVolumetricMedia`, `BrogueCE/src/brogue/Time.c:1224-1322`;
  Crawl's clouds spread by chance instead, `cloud.cc:436-667`). Smash a potion of caustic gas in a
  room and close the door; let swamp gas collect, then light it. Methane explodes when fire
  reaches it, and the fire chains through every explosive tile (`exposeTileToFire`,
  `Time.c:1158-1221`; methane, `Globals.c:507`). The design doc plans the environment layers
  ("Environmental Systems").

## Bodies and severing

- **Each part does something different.** Cut an arm and the monster drops what it holds and
  can't use two-handed weapons; cut the legs and it crawls at half speed; cut the wings and a
  flyer falls, into the chasm or lake under it if there is one.
- **Aimed attacks**: aim at a part for a to-hit penalty. The head stuns, the legs slow, the arms
  disarm. Fits the Pathfinder-style manoeuvres in `docs/design.md`.
- **Severed parts as items**: Medusa's head as a petrifying weapon with charges (Perseus); Azog's
  blade arm or a troll's leg as a club; a troll's arm that keeps twitching and crawls back to the
  troll unless burned.
- **Regrowing parts** (not built yet; bodies are counts of parts, so regrowth is a count going
  back up): a hydra grows two heads for each one cut off unless the stump is burned, as in Crawl
  (`melee-attack.cc`, `consider_decapitation`: "The flame cauterises the wound!", and a cap of 20
  heads, 27 for the Lernaean Hydra); trolls regrow severed limbs over time unless burned or
  soaked in acid; healing magic (a potion of restoration, a god's blessing) and some feats regrow
  the player's lost parts. NetHack only hints at it: a unicorn brought back to life has a
  "recently regrown horn" that crumbles to dust when it dies again (`mon.c`), so revived unicorns
  can't be farmed for horns. None of the five reference games severs limbs in general, so this is
  Soulband's own.
- **Uniques remember their wounds**: a unique that flees comes back limping and scarred. With
  persistent levels, Herne the Hunter could still be missing the antler you cut off.

## Big monsters

- **Doorways protect you**: a 2x2 giant can't fit through a door or a 1-wide corridor, so you can
  fight it from the doorway. Enraged, it smashes the doorframe and widens the gap.
- **Trampling**: big monsters crush small ones in their way, their own allies included. A cave
  troll charging through its orc escort hurts the orcs.
- **Cover**: a large monster blocks line of sight and missiles; hide behind the ogre from the
  archers.
- **Weight**: a 3x3 monster on a rope bridge snaps it; lure the dragon onto it. Brogue's rope
  bridges already burn and fall (`BrogueCE/src/brogue/Globals.c:428-431`, "the rope bridge snaps
  from the heat and plunges into the chasm!", 743).

## Each myth's weakness, learned from lore

Weak spots learned from scrolls, books or heroes (Bard tells you about Smaug's missing scale),
then used:

- **Medusa**: reflection turns her gaze back on her (NetHack: a mirror,
  `NetHack/src/apply.c:1135-1141`; reflection, `src/mhitu.c:1732-1740`), or fight her blindfolded.
- **Vampires**: garlic repels; a stake kills one asleep in its coffin; running water; sunlight;
  they can't enter a home uninvited. They have no reflection (NetHack, `apply.c:1132-1134`).
- **Werewolves**: silver. **Fey**: cold iron.
- **The Golem of Prague**: erase the first letter on its brow so "emet" (truth) reads "met"
  (dead), done to a stunned golem.
- **Talos**: pull the nail at his ankle (a disarm aimed at the legs). **Achilles**: his heel.
- **Samson**: cut his hair (a steal action).
- **Koschei**: hunt down the egg on his level: the needle is in the egg, in a duck, in a hare.
- **Rumpelstiltskin**: find his name on the level and say it; he tears himself in two.
- **Polyphemus**: tell him your name is "Nobody", and when he shouts for help, none comes.
- **The Green Knight**: accept the beheading game and he returns a few levels later to swing at
  your neck; flinch and you lose.
- **Charon**: pay a coin, or swim, and deep water can strip items.
- **Gollum, sphinxes**: a riddle contest; win and they leave, lose and they fight. None of the
  five has riddles; NetHack's Oracle sells answers for gold (`NetHack/src/rumors.c:697-768`).
- **Dragons**: take one coin from the hoard and it wakes (Smaug and the cup).

## Monsters against monsters

- **Factions by tag**: orcs against elves and dwarves, angels against demons, undead against
  holy beings, dogs chasing cats, Pazuzu against Lamashtu. Leading one group into another is a
  tactic.
- **Trolls eat orcs**: lure a troll into a warband and let them fight.
- **Discord**, as in Brogue: a staff or scroll that makes a monster everyone's enemy for a while
  (`STATUS_DISCORDANT`, `BrogueCE/src/brogue/Items.c:4129-4148, 4638-4639`; `Monsters.c:334-381`).
  Iago does it naturally.
- **Greed as a distraction**: drop gold and greedy monsters (goblins, dwarves, dragons, Bill
  Ferny) stop to grab it. NetHack's gold-loving monsters pick gold up off the floor
  (`NetHack/src/monmove.c:1012`, `mon.c:1840-1856`). It buys time, but the gold you drop can't pay
  the death tax.
- **Blood draws hunters**: bleeding leaves a trail; wolves and sharks follow the wounded, you
  included.

## Gold, gems and death

- **The monster that killed you takes your gold**, as Bloodborne's enemies pick up your blood
  echoes; kill it to get them back. Thieves might even carry your gold to another level. None of
  the five does this.
- **A nemesis**, like Shadow of Mordor: a regular that kills you gets a name and a title
  ("Gorbag the Orc, Slayer of You"), grows stronger, and comes back later as a unique. NetHack's
  bones (`NetHack/src/bones.c:407-761`) and Crawl's player ghosts (`ghost.cc:426-533`) are the
  between-games version.
- **Carried gold jingles**: a heavy purse costs stealth unless you buy a padded one. Leprechauns
  go straight for it (NetHack `stealgold`, `NetHack/src/steal.c:58-116`; Angband's EAT_GOLD,
  `angband/src/mon-blows.c:777-842`; Umoria, `umoria/src/monster.cpp:1645`).
- **Bribes**: pay greedy uniques or guards to stand aside (Crawl's Gozag bribes,
  `god-abil.cc:3766-3869`; NetHack's demon lords demand gold, `NetHack/src/minion.c:261-387`).
  Throw gems to unicorns for luck (NetHack `gem_accept`, `dothrow.c:2404-2477`).

## Bonfires

- **Feed the fire**: offer gold or gems to a bonfire for more healing potions, a bigger heal, or
  one guaranteed rest that doesn't respawn monsters.
- **Enemies can put bonfires out**, so lit bonfires need protecting. Evil characters could light
  a dark bonfire that draws undead to it.
- **Undead and moths** gather near lit bonfires; demons won't come close.

## Terrain

- **Doors**: close a door in a big monster's face, jam it with spikes (Umoria's
  `dungeonJamDoor`, `umoria/src/game_run.cpp:2183-2248`; Angband locks it instead,
  `angband/src/cmd-cave.c:732-778`), burn wooden doors, or bash doors open. Animals can't open
  doors; orcs can.
- **Daylight**: shafts of daylight that stone trolls won't cross, and in which they stay turned
  to stone if caught; smash the statues later. None of the five turns trolls to stone, but
  Angband's light-sensitive monsters (`HURT_LIGHT`, `angband/src/project-mon.c:531-541`) and
  Brogue's patches of sunlight (`SUNLIGHT_POOL`) are the pieces.
- **Fire and smoke**: burning grass, smoke that blocks sight (see the gas section above).
- **Deep water**: swim to escape heavily armoured enemies, which sink, at the risk of losing
  heavy items. Water puts out burning.
- **Webs**: cut or burn them. Spiders feel you touch a web anywhere in it.
- **Pillars**: knock one out to bring the ceiling down on whatever is under it.

## Items

- **Mirrors show true forms**: vampires have no reflection, and mirrors reveal disguised hags,
  Nyarlathotep, and the green hag's "kindly auntie". NetHack's mirror already scares, freezes or
  confuses some monsters (`use_mirror`, `NetHack/src/apply.c:1021-1202`); revealing a disguise is
  new.
- **Wards**: a salt circle against demons and fey, iron filings against fey, holy water against
  undead.
- **Noise-makers**: Boromir's horn calls allies; bells and horns lure monsters elsewhere. A satyr's
  pipes or the Pied Piper's pipe make monsters dance, or rats follow you.
- **Wield odd things**, as NetHack lets you wield a cockatrice corpse (above).
- **Brogue's altars**: a commutation altar swaps the enchantments of two items
  (`BrogueCE/src/brogue/Globals.c:532-533`, `Items.c:1160-1190`), a resurrection altar brings back
  a dead ally (`Globals.c:538-539`, `Monsters.c:2889-2937`), and altar cages hold items or
  captives (`Globals.c:364-371`).

## Allies

- **Allies learn from what they kill**, as in Brogue, where an ally absorbs an ability from a
  slain enemy (`canAbsorb`, `BrogueCE/src/brogue/Combat.c:1367-1399`;
  `updateMonsterCorpseAbsorption`, `Monsters.c:3250-3317`).
- **Loyalty follows your deeds**: kill peacefuls and your hero allies leave you. Grip and Fang
  make friends if you carry Farmer Maggot's mushrooms.
- **Hired swords in town**, paid in gold, one more competitor for the death tax money.

## Talking

- **Parley** with intelligent monsters (the Mouth of Sauron offers terms).
- **Surrender**: a beaten monster offers an item for its life, and sparing or killing it moves
  your alignment.
- **Reputation from the kill log**: kill a hundred orcs and orcs hear about it; weak ones flee on
  sight, and warlords seek you out.

## Time magic

- **Rewind** a failed steal or a bad shove. Nostradamus, who sees the future, notices when you
  rewind and remarks on it.
- **Stop time, then steal.**
- Rewinding can't cross a bonfire rest or a level change, so persistent levels stay consistent.

## Eating corpses

NetHack's corpse system (intrinsics from corpses, rot, cannibalism) is rich but the tone is
undecided for Soulband. Left open.

## Lessons from what Crawl removed

From `crawl-ref/docs/changelog.txt`: permanent item destruction became temporary corrosion;
monster potions and scrolls were removed (1662) and monsters no longer spend wand charges (1661),
because the use was invisible and burned loot; confusion no longer walks you into lava (4893);
traps became always visible (3700-3712). The common thread: deaths and losses should come from a
choice or a visible threat.
