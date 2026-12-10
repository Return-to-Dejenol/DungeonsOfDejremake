# Balance changes

The remake's departures from the original numbers. The originals are in `docs/formats.md`.
Numbers marked "start" are first guesses, to be tuned in `patches/modern.toml`.

## Original rules (from the game's HelpLesson, MORDOR.HLP)

- **STR**: to-hit and melee damage.
- **INT**: to-hit, max SP, identifying items and monsters.
- **WIS**: to-hit, max SP, recognising chest traps, identifying, slipping out of
  combat unhit.
- **CON**: HP per level (bonus above 16, until the guild's HP level cap), the chance
  a raise succeeds, and resisting poison, disease, stoning, aging, paralysis, breath
  and monster spells.
- **CHA**: monsters joining as companions, how long companions stay, monsters turning
  hostile.
- **DEX**: to-hit, disarming traps, chest-opening time in combat, resisting theft,
  slipping out of combat unhit, surprising monsters.
- Natural stats can be raised up to the race maximum + 5. Max SP and item and guild
  requirements use natural stats only.
- HP is gained only when levelling the guild that is the character's highest level.
- Guild abilities and A/D are not added together: the best guild counts. Nomad
  raises A/D fastest but tops out sooner, at about 75/75 by level 30.
- Spell power follows the spell level of the best guild that teaches the spell, and
  SP cost follows the cheapest. SP refills only in the city.
- A morgue raise often costs 1 CON. Failed raises can cause "complications" that
  drain life and stats, and older characters are more likely to suffer them.
  Waiting for a rescue party ages the character.

## Original rules (read from MORDOR.EXE, 2026-11-04)

How these were read: docs/formats.md, "Reading MORDOR.EXE". The remake uses them as below.
Each place it departs from them is marked "remake", and the original's bugs that it fixes
are listed at the end. Notation:
- L is a guild level and r that guild's ability rate from the table (Warrior fighting 1.2).
- d100 is a roll of 1-100.
- "w" fields are table words (docs/formats.md).

**Melee** (`combat.rs`):
- **One swing:**
  - hit% = 50 + 50 (att − def) / att when att > def, else 50 − 50 (def − att) / def, clamped to 2-98.
  - Damage = (ln(L + 5) + 1) / ln 1.2 × s / 30 × a roll of 0.6-1.6 around (s + 10) / 20 × mult. Here s is STR, compressed: s − ln s (ln s − 2.4) 2.25 + 1.
  - The attack/defense gap takes up to (def − att) / 8 off, or adds it when the attacker is stronger.
  - mult above 1 is compressed to mult − ln(mult)².
- **Swings:** a character swings its swings plus the weapon's (w9). A miss, or a hit that doesn't kill, ends the turn; a kill moves on to the next foe. A group is fought at its front monster. Remake: every character carries item 0, Hands (two swings at half damage), in its first slot; it is the weapon whenever no other is wielded, and can't be sold, dropped, stolen or destroyed. (In the original item 0 is the empty slot, and a character with no weapon defends.)
- **Guild swings:** the first extra one comes at level ln(11 − r) × 50, and each next at ln(11 − r) × 2 × the last, for guilds whose swing rate is above 0. A Warrior gets them at 91 and 324.
- **Multiplier:**
  - Fighting: 0.6 + (ln(100 + L) / 1.75 − 2.3) × r² / 2, times the weapon's w18.
  - A critical hit adds 5 and a backstab 2. Their chances are (ln(L/999 + 1) × 100 × ln(r + 1) / 3 − ln(monster level / 999 + 1) × 100) / 2, capped at 50%. Backstab divides by 2 instead of 3 and caps at 75%. Weapons with the critical or backstab flag add more.
  - Size: ±0.1 per step of race size against monster size.
  - An invisible monster halves the multiplier unless you see invisible.
  - Weapon-resistant monsters ignore weapons below half their level (the member defends), and weapon-immune monsters ignore all weapons (it doesn't).
- **Attack and defense:**
  - 10 each, plus the stat bonus, plus the best guild's A/D, plus items.
  - The stat bonus is +2 per point of STR and DEX above 12, +1 per point of INT and WIS above 14, with mirror penalties below 8. In the remake it is +4 per point of the melee rating above 12 (or below 8).
  - Guild A/D: each guild adds its w114/w116 every Int(w119) levels up to its HP cap (w1). After that the gap is CInt((w1 / 2 + L / 18) / (w119, + 3 for Nomad)) levels, up to level w118. Nomad reaches 45/45 by level 30.
- **Encounters** (MONGEN, fn0D4D; rooms, sub0A91):
  - A room's lair monster comes 75% of the time. Otherwise a type the room allows (any type 1% of the time, never in the floor-1 starter rooms, areas below 18), weighted by the spawn weights (w26) of its monsters within the window, then one of those monsters by weight. The window is the floor (+1 on a stud square) down by 1 half the time plus CInt(floor/5), 1 two times in three on a stud square, at most the floor; it widens up to three times if empty. The starter rooms re-roll anything above power level 2 except Slaves.
  - Up to w4 groups (fewer w4/8 of the time, 1-4), each a follower of the one before by its w49: 0 its w48 type 1-3 levels below, 1 up to 3 below or the same, 2 the same level, 3 the same monster, 4-6 Slaves or monster 5, above 7 monster w49 − 7; followers match the leader's kin (w62 = w63) when they can, and are never solitary (w32 = 1). Each group has half to all of its w32.
  - Gold: each group's share times ln(n + 1)² / 2, summed, times all the monsters / 2.
  - A peaceful group offers 1 to 4 of its own to join when d3000 ≤ 10 CHA − 10 (level found − 1), if neutral or of the leader's alignment and no stronger than the leader's level.
  - Rooms keep their monsters, wounded, until killed. An emptied room refills after max(120, 1200 + 300 × floor / 2 − 5 × the floor's rooms without monsters) ticks, and monsters twice that old are replaced. Coming into a room with hostile monsters gives each group a free attack at d100 < 50 + 5 × (its DEX − its target's), 5 at least.
  - The original's type pick counted the first type twice in its running total; the remake weights the types as intended.
- **Monsters:**
  - Each group attacks one member a round, chosen 100/50/25/12/6 by party position, with up to five of its monsters. Each attacker hits the member, or one of its companions.
  - Monster swings use its attack (w0), level (w37), STR (w38) and multiplier (w46). Critical adds 2 and backstab 1.
  - Breath, acid and electrocution are N-based, with N ≈ (ln X + X/15) / ln 1.08 − target level / 20, and resistance takes half off. They come 50% of the time, or 80% (acid and shocks 90%) against targets above 1.25 × the monster's level, and 20% (10%) below 0.75 ×.
  - Monster spells come from its classes (w24-25), at a level near its own; a pick without hits isn't cast. Damage = base × (1 + ln(l + 1) / ln 5) + l / 10 × per level, at caster level w37 / 4, against the target and then its own companions (up to w6, 4 at most), each rolled apart; a kill spell (effect 100) does nothing unless it kills.
- **Specials after a hit that hurt:**
  - Poison, disease and paralysis go past d100 against resistance; paralysis adds CON.
  - Aging and draining go past d100 against CON × 2.5 − 2 × level.
  - Stoning: CON × ln CON / ln 2.5 − level saves.
  - Item destruction and theft need no hit. DEX protects items; thieving and wounds protect purses. Each picks a random pack slot (destruction 2-40, theft 3-41) and misses when it is empty (theft: or worn). A thief that runs (after gold, 70%, or always after an item) takes its loot; one that stays gives the gold back when the fight is won.
- **XP** comes per point of damage dealt, to the dealer:
  - d (0.9 − ln(d + 1)/10)(5 + level/10)(2 − ln d/10) / (1 + 3 L/999).
  - Less 4% per other party member.
  - Companions earn their master a quarter.
  - The remake's depth and catch-up bonuses apply on top.
- **Peace:** a good group meets a good leader in peace, and a neutral group 40% of the time. Each round a peaceful group turns hostile at a chance set by the two alignments (15-100) minus 7.5 ln CHA.
- **Leaving** a fight (Run, walking out of the room, stairs or a chute) gives each hostile group a free attack at its target, 50% + 5% per point of its DEX over the target's (5-98%); the monsters stay in the room.
- **Ailments** (timAilment_Timer: every 4 seconds in the dungeon, fight or not). Death clears them all (mdrcharIsDead), so a raised body comes back clean:
  - Poison and disease wear off when d200 + 2 (CON − 10) − 2 × strength beats 185 (195 for disease). Until then poison costs 2 hits a tick and disease 1. An ailment already there isn't renewed.
  - Paralysis has the monster's power level p as its strength. Each tick it holds at clamp(ln(0.6 p) / ln 1.02 − (((ln L + L/10) / ln 1.05) / 10 + 1.5 CON + paralysis resistance), 5, 90)%, L the current guild level, and it ends at once when no monsters are left. Meanwhile the stat bonus to attack and defense is lost.
- **Level-up HP:** new characters start with 15. Up to the guild's HP cap (w1), the guild's hits; two times in three, d(hits / 5) more; and d(CON − 16) for CON above 16 below the cap. Past it exactly w2 (plus the remake's CON at half rate). Hits stop at 999, and a guild at level 999.
- **Monsters at companions** swing with the same critical, backstab and size terms. Breath hits the target's companions first, each less half its resistance, and the reduced value carries on to the next and to the member (an original quirk). Draining max hits stops at the highest guild level. A peaceful group turns when d100 < the chance.
- **Treasure class −1** is one item type at random, each as likely. The item is drawn by rarity from the unbroken run of its type in file order, from the first at the low level or above up to the top; a run that starts at the top widens the range a level down and rolls the class again, and none in range starts over. A run of rarity 0 starts over too (a bug fix: the original divides by zero there and gives no more items from that chest). Asmodeus leaves his top three item levels. Gold is split over the whole party, the dead included.
- **Quests:** from level 5, at the guild's quest chance (w32). 5% of the time the Questmaster lets you off. Above level 15 a quarter are "return one item" (level 1 to Int(Q / 1.5) + 1, worth 100 or more, not cursed); the rest "defeat one monster" of a random type up to level found Q = CInt(L / 25), 1-10 (from the type's first 40% of the time, else from level Q; spawn weights below 10 rarely). A pinned character with a quest open may file for forfeit (not with a cursed item worn): the guild loses Int(ln(L + 1)) levels and the hits they brought.
- **Squares** (sub0835, sub08F5, timAilment_Timer), F the floor:
  - A pit drops each member for Int(Rnd × (F + 1)/2 × 15.5) × ln(race size + 2) + 1; a member's own levitation saves it but fails (5 + F/4)% of the time.
  - A chute drops by its table's floors (Take too), Int(Rnd × new floor × 10.5) × ln(size + 2) + 5 to each member not levitating.
  - Water and quicksand take F hits a tick from each member not levitating; quicksand also swallows an item from a random slot F/25 of the time.
- **Old age:** past 98% of the race's lifespan, each tick kills at Int(Rnd × 100) < 5 + ln(age% − 98).

**Treasure** (`treasure.rs`):
- **Containers:**
  - One d99 roll for a chest (w29) or a box (w28), +25 in the monster's lair.
  - Chests are trapped 89% of the time and boxes 74%, with a trap drawn from the monster's trap list (w35).
  - Magic locks: the remake's floor table (owner, 2026-11-17; see Decided); the original rolls d100 ≤ the monster's w6.
- **Gold:**
  - For gold exponent e, B = e × 10^(e − 0.5) / 4.
  - Each group carries a quarter to five quarters of B × log2(level + 1), 500 at least.
  - The total is × ln(n + 1)² / 2 × n / 2 for n monsters, and × 1.5 if magically locked.
  - It is paid when the fight ends, or from the container (a chest pays half again).
- **Thieving:**
  - WIS / 4 + DEX / 2, plus (4.5 + (L + 1)^(1/ln 15)) × r × 1.4 for the best guild.
  - Less 9.375 × ln(monster level) × ln(floor + 1).
  - Clamped to 5-98%.
- **Opening:**
  - Opening disarms at the opener's thieving %. A slip sets the trap off; disarming gives XP.
  - In a fight, opening takes CInt(10 − 2 ln(thieving − 10)) rounds (2 at least). While the opener works, monsters hit it harder.
- **Trap guess:** WIS less ln(level) × ln(DEX) × 2.5 of the monster, plus thieving / 1.2 and ln(thief level)², against d100. A failed guess names a random trap; the confidence bar shows 1-4 bullets.
- **Trap effects** are scaled by the floor L:
  - Exploding: 1 to 4L ln(L+2) to everyone.
  - Fire: 1 to 6L ln(L+2) to everyone, less fire resistance / 2.
  - Poison and disease: everyone.
  - Slime: eats a random item of the opener's (50% + 2L).
  - Fate: re-rolls the opener's hits and SP.
  - Blackout: strips the opener's spells.
  - Fear: scares off the opener's companions that aren't fully bound.
  - Withering: ages the opener 28 days.
  - Teleporter: moves the party (remake; the original moves only the opener).
- **Items:**
  - d100 (−25 for a chest) against the monster's item % (w66), then a tenth of it for each further item.
  - Each item comes from one of the monster's ten classes (w51-60), at a level from half its item level (w65) to all of it, weighted by rarity (w6).
  - Identification has four levels, 0 fully known to 3 (fn129A). A find is level 1 (named) when the item's difficulty, 25 + (ln(mult + 1) + 0.3) ln(w17 + 1) × level, is within the ID skill (INT + WIS)/2 × ln((best level + 5)/10 + 1) and the item is level 5 or less; level 3 when the difficulty is 20 or more beyond it; else 2. Found charges are w13 give or take up to half. The four "sticks on by itself" curses (w40 = 2) attach themselves when found.
- **Wearing** (sub0F74, fn110D): at most two hands (w22) and the item class's count; the guild rule w42 (0: any joined guild in the item's mask, −1: the current guild) at guild level CInt(3.97 × guild w112 × item w17) or more; natural stats at the item's w26-31; no stat pushed below the race minimum. Worn items add their stat modifiers (w33-38), which count for attack and defense, casting, thieving, identifying and the stat passives, and their flags (w7): levitation, invisibility, protection (Int(level/2) + 1) and see invisible. Cursed items (w40) stick once worn. Only types 23-28, 30 and 31 are used up; other items with a spell must be worn to use and keep their place at 0 charges. Stat potions and tomes add their w33-38 (to the race maximum + 5); SP and youth potions follow w10; tomes age the reader 28 days.

**Magic** (`magic.rs`; mdrcharCheckCast, mdrcharCastSpell, monGetSpellHits):
- **Learning:** a guild teaches a spell when its rate for the class is above 0, the spell's level is no higher than the guild's max for the class (w71 + 2c), and CInt(level × rate) ≤ Int(L/2 + 0.5), the caster's spell level. Paladins learn Minor Heal (level 2, rate 3) at guild level 11.
- **Caster level:** the best spell level among the joined guilds that teach it (items: their w41, −1 the user's current spell level).
- **SP cost:** Int(CInt(level × rate) / spell level × SP × rate × 1.9) from the cheapest joined guild, no less than the smallest CInt(level × rate). It falls as the caster levels: Paladin Minor Heal costs 74 SP when new.
- **When:** heal-class spells and spells without hits are for peace, Cure Paralysis and Teleport for both, the rest for combat. A peace spell is refused while hostile monsters are about, a combat spell with none, a spell above level 7 against peaceful monsters, and any spell in the city. Items go through the same gates, so no healing potions mid-fight.
- **Hits:** D = base × (1 + ln(l + 1)/ln 5) + Int(l/10 × per level), less 1 to D/2, × (1 − resistance/100). Healing uses log10 l in place of ln(l + 1)/ln 5, at the healer's current spell level; Cure also clears poison and disease.
- **Groups:** up to w7 groups from the targeted one, up to w6 monsters of each, one after another; the first that survives ends that group. Kill spells (effect 100) and charms work only when the hits reach the monster's own. Flag 4 monsters resist all spells, flag 8 charms; typed spells (effects 75-99) touch only their monster family.
- **Charms** join with the hits the monster had, bound at the spell's level. Control, Restrain and Domination raise a companion's binding to the spell's level + ln((10 + spell level)/5); Life Domination binds for life.
- **Buffs:** Protection holds Int(spell level / 2) + 1, worth CInt(3 ln(P)²) defense. Sight Veil hides its target: monsters that don't see invisible take 0.5 off their multiplier against it. Resistance spells give 95% (items 90%). Levitation, Sight Veil and See Invisible take one member unless mass. All last until the city or death.
- **Teleport and Displacement** (mdrcharTeleport): out of a fight they take offsets right, forward and (Teleport) down, from the way the party faces; the remake picks them with - and + buttons where the original had them typed, and SP is spent only when they are given. The map wraps round; Teleport moves up to 3 floors. Above the city the party falls to its death (to the morgue); into rock or below the deepest floor it is entombed (Ethereal Portal too): no rescue, no waiting, no morgue, only Resurrect at 10% (complications whenever it fails); Fetch brings a body in rock on the party's floor to the party. In a fight Teleport goes off like an attack spell.
- **Raise Dead and Resurrect:** fn13D7's odds with +10 and +30; a failure may bring complications (as the morgue). Restore Flesh unstones with +20. Fate re-rolls the caster's hits and SP from 1 to their max.

**City** (`store.rs`, `game.rs`, `monsters.rs`):
- **Stock:**
  - The store's and Confinement's stock is shared by every character (saves/store.json). The store counts each item per alignment (none, good, neutral, evil; 9 at most), shown by the alignment buttons. It opens with an aligned level 0-1 item once in each alignment, and unaligned ones without limit (level 0) or five times. Unaligned store-only (level 0) items never run out.
  - Buying costs 1.5 P / (ln s + 1.15) with s in that alignment's stock (1.3 P for the last one, 0.45 P with nine); unaligned store-only items cost P. Selling counts the item's own alignment (1 if only another has some).
  - Found items take a random alignment their mask (w20) allows. An item one step from its wearer's alignment gives half its A/D and stat modifiers, an opposite one negates them and sticks as if cursed; only same-aligned or unaligned items give their flags and resistances, and a wrongly aligned item's spell does nothing (an opposite stat item takes away). Realign sets a pack item's alignment for 0.72 P, twice that across two steps.
  - The store pays 0.9 P / (s + 1.15) / (identification level + 1), less for used charges, and nothing for known cursed items. It won't take a cursed item that is worn. Items sold go back on the shelf.
  - Resting in the city ages a day per 3.25% of hits missing, and restocks the store and Confinement separately: while d100 ≤ days (up to 50), one more event. Each event is 60% new stock from the floors reached (retried until a fit is found) and 40% sold off (up to 100 tries for one in stock).
- **Item services:**
  - Identify: one level a step, for 0.23 P / ((s/2 + 1) × 0.9) / level + 1.
  - Uncurse: 1.6 P; the item comes off, fully identified.
  - Combine gathers the charges of every fully identified item of the same kind and alignment of a used-up type into one slot, free.
  - The bank keeps up to 40 items per character (never worn ones). Pool puts everyone's purse in the chosen member's account; Pool All the others' bank balances too. A Crest in the bank counts.
  - CHA's passive (remake) takes 1% a point above 10 off every buy and sell price.
- **Guilds:**
  - Joining: free while you belong only to your current guild; otherwise A² × 5356. A sums (rate + 1) × 1.25 over the guild's abilities and max spell level / 3 over its classes: Nomad 1.7 million, Ninja 10.9 million.
  - Level gold: see "Original guild level cost" above.
- **Morgue:**
  - Raise: 2,912.32 × max hits / 1.5, refused without the gold, except free when the best guild level is 5 or less. It works when Int(Rnd × 100) ≤ clamp(CInt(35 CON / 4.5 + 10), 10, 98).
  - A failed raise brings complications at age / (lifespan / 2): −5 to every stat (not below the race minimum), 15 years, max hits / 1.2, and the raise then goes through. Without them the body ages 54 days and stays dead.
  - A raise ages 54 days and loses a point of CON (50 − 2 CON)% of the time.
  - Rescue from floor F: 372,567.52 ln(F + 1) F. The rescuers are lost 4% of the time per floor.
  - Wait for Rescue (the dungeon's button for the dead; the morgue's Pickup button in the remake): each day the body is found at (16 − F) in N (half again on a square with flag 23), N 10,000 for the first ln(F)² × 100 + 21 days, then 1,000 (100 in floor 1's first rooms). It ages the days waited and lands in the morgue.
- **Seer** (FRMSEEK): a party member costs 132,567.52 ln(F + 1) F for floor F, anywhere below the city; a monster or an item (a unique beginning of its name, up to level 12) costs half that at its level, give or take an eighth. The fee is paid first. A search fails when d100 < 3 F (members) or 5 × level (sometimes with the floor). A monster is found on its own floor: its lair 75% of the time, else a room its kind may be in, with how common such creatures are there. An item search names up to three monsters that carry its type at about its level, or the item itself.
- **Confinement:**
  - A companion's value is (500 att + 500 def + 250 hits) × ln(STR + DEX) × ln(level + 1), plus its specials, spells and resistances.
  - It sells for 1.5 × value / (ln s + 1.15) and is bought back at 0.9 × value / (s + 1.15).
  - Bound companions start at binding level 5 + level (10 at most).
  - The bindsmen add 4 levels (12 at most) for power level × 1237 × new level × old level / 4; they won't bind one that joined of its own will, and don't heal.
- **Companions** (sub0C00, fn0D78, fn0B6C): each member keeps up to four. Each tick a bound companion breaks a level of binding at max(1, 2 × power / ln 3 − best level / ln 12 × |binding / 2|) in 200; one that joined of its own will (binding −10) drifts toward 0 at max(0.5, 15 × hurt) in 200. It leaves at ((24 ln(power + 1) − 2 CInt(4.5 |binding|) − 4 ln(best level / 10 + 1) − CHA / 2) / 2 + 15 × hurt) / 2 in 200 (0-90), or when its binding reaches 0; bound for life (100) it never leaves. A bound one that leaves turns on the party two alignments apart, 75% if evil, 15% if neutral, joining the monsters (unless they are two alignments from it) or starting a fight. A peaceful group's offer to join is taken with J; while it stands the group doesn't turn. The Fear trap scares off all but companions bound for life.
  - Each member acts, then its companions. Companions that were hit can be electrocuted and stoned too. A dead companion keeps its slot: a raise spell brings it back at 85 + its CON in 100 (98 at most; Resurrect full, the others 1 hit), else it is lost; the morgue raises it for CLng(max hits × 1244.34 × level found) at 75 + CON in 100, back at full hits, else lost.
  - A charmed or joining companion is known by its master's ID skill against CInt((30 + level found) × ln((power + 5)/10 + 1)): level 0 within it, 1 short, 2 by 5, 3 by 15. Confinement pays 0.9 × value / (s + 1.15) / (level + 1), identifies one level for 0.13 × value / ((s/2 + 1) × 0.9) / level + 1, and restocks only monsters found in the dungeon. Realign sets a companion's alignment for 0.72 × value, twice that across two steps.
  - A companion breathes (50%, 80% against stronger and 20% against weaker monsters) on every group, each front monster in turn until one survives (4 kills at most); acid, shocks and spells (caster level power / 6) hit the targeted group. Each may instead strike another member and its companions, at 999 / power × (members and living companions) / 20 × 2 for breath (2-40%), × 1.5 for spells (1-40%), × 1 for acid and shocks (0.5-20%). Breath, acid and shocks do (Int((Rnd × N + 1)/2) + N/4 or N/2) × 0.7, N from the companion's power and the victim's level / 10, less half the victim's resistance.

**Original bugs the remake fixes:**
1. The player's hit roll passes defense 0 (players hit 97%); the monster's defense is used.
2. Defend's ×1.5 defense was computed and then thrown away; it counts.
3. Poison and disease traps caught only resistant characters. Now resistance / 2 is the chance to shrug them off.
4. After a trap, the death check looked at party slot 0 but killed the opener; it checks the opener.
5. Disarm XP used party slot 0's level; it uses the opener's.
6. Draining never lowered STR; it can.
7. Item destruction counted DEX twice. Theft used the controlled character's thieving instead of the victim's.
8. An item's 90% resistance replaced a higher race value; the higher counts.
9. Disease recovery read the poison strength.
10. Gold used ln((level + 1) / ln 2), a misplaced bracket for log2(level + 1).
11. Every charged item bought got a discount (an uninitialised index); prices no longer do.
12. Restocking only ever sold off unaligned stock, and Confinement could pass 9 of a monster.
13. The last binding step was cheap; the cost uses the new level.
14. Opening in a fight with thieving 10 or less raised a run-time error; it takes 10 rounds.
15. The rescue fee used the floor the player typed; it uses the real floor.
16. Cure Paralysis cured the caster instead of its target; it cures the target.
17. MONGEN's type pick counted the first type twice in its running total; the types are weighted as intended.

## Original guild level cost (measured 2026-11-03, read from MORDOR.EXE 2026-11-04)

To go from level L to L+1 a character needs XP(L) in total, the cumulative amount, not
the cost of that level alone. MORDOR.EXE computes it as follows (`original_xp`):

    XP(L) = (500 × 2LG / 12 × L + 344 × (2L − 1) − 2) / 10 × (ln r / ln(r + 1) + 0.3 + r / 25)
          ≈ 8.333 × (G × L² + 8.256 × L − 4.152) × race term

- G is the guild XP factor (8-32). r is the race's XP factor + 1.
- Every step is rounded to 4 decimals (VB Currency). The total is rounded half to even.
- It reproduces all 73 readings taken under winevdm exactly; the earlier fit was within 1 XP.
- The race term × 8.333: Human 11.01, Morloch 11.65, Dwarf 12.17, Ogre 12.63, Elf, Giant
  and Gnome 13.05, Osiri 13.45, Troll 13.86. A Troll pays only 26% more than a Human,
  though its factor is 3x.
- Examples for a Human:
  - Nomad: 133 XP for level 2, 9,672 at level 10, 322,000 at level 60.
  - Healer: 1.27 million at level 60.

Gold to make a level (`Tuning::level_gold`):
- The sum over l = 1..L of round(30.1 × (2l − 1)), about 30.1 × L².
- Then × (1 + guild w111 / 10). By guild, w111 is: Warrior 1; Paladin 2; Nomad, Seeker,
  Mage and Sorcerer 3; Wizard and Healer 4; Ninja and Villain 5; Scavenger 7; Thief 9.
- So Nomad pays 39 for level 2 and 391,313 at level 100, and a Thief 57.19 × L². (The
  measured "39.13 × L² for every guild" came from Nomad only.)

## Decided

### Nomad feeds the other guilds (2026-11-03)

The problem: Nomad is the cheapest guild to level (XP factor 8, against 15-32 for the
rest), needs no stats and gives 5 HP a level up to level 30. So levelling Nomad to 30
first is the best opening. The game's own help even recommends it, and Nomad's fast A/D
gain makes it stronger still.

- Nomad's own HP drops to 3 a level up to level 20 (start), then 1 a level after that.
- Each Nomad level passes a share of Nomad's HP and ability ratings (thieving, fighting,
  perception) to the character's other guilds. The share is 20% (start).
- The share counts at most as many Nomad levels as the character's highest other guild
  level. Levelling Nomad ahead of the other guilds therefore gives nothing extra.
- A character whose only guild is Nomad has its Nomad ratings cut to 70% (start). A
  pure Nomad is the hard mode.

### Nomad shares experience (2026-11-24)

Strengthens the Nomad start a little and rewards versatility.

- Experience earned in another guild also gives Nomad 20% of it, whatever Nomad's level.
- Experience earned as Nomad gives 20% of it to each other guild the character belongs
  to that is within 5 levels of Nomad.
- The share is 20% of what was earned (after experience boosts), even if the earning
  guild is pinned; each guild's own pin still caps what it takes in.

### Melee uses STR and DEX (2026-11-03)

Giants stay the best melee race, but by less. STR max stays 25.

- Melee to-hit and damage bonuses use a melee rating of (2 x STR + DEX) / 3 (weights
  start) in place of STR alone.
- At race maximums Giants rate 22.7, Morloch and Troll 20, Ogre 19. Under STR alone
  the Giant lead is 5 points; under this rating it is 2.7.
- Giant guilds: Nomad, Warrior, Scavenger (replacing Seeker) and Healer. Giants can
  meet both new guilds' requirements (Scavenger DEX 14; Healer INT, WIS and DEX 14 and
  CHA 7, against their max 17). Healer is Neutral-only, and Giants are always Neutral.
  A new Giant can start in Scavenger; Healer needs one more stat point than creation
  gives, so it opens once a stat rises.

### Magic guilds (2026-11-03)

In the original, Wizard has 46 spells and none of its own: 19 are shared with Healer,
18 with Mage, 21 with Seeker and 15 with Sorcerer. Now each caster has its own school
and one passive. Max SP stays INT + WIS for every guild.

- **Sorcerer, elements** (fire, cold, electric, element, resists, protection): elemental
  spells ignore part of a monster's resistance.
- **Healer, life** (heal, cure, raise, resists, dispel and abolish undead, a few wound
  spells): the party slowly regains HP in the dungeon. Healer is also decent in melee:
  fighting ability 5 to 8 (Villain's) and 3 HP a level up to its cap, from 2 (start).
- **Mage, mind and companions** (charm, control, bind, dominate, mind, visual):
  companions are bound more strongly and stay longer, scaling with CHA.
- **Wizard, death, banishing and travel** (cause wounds and harm lines, kill, banish,
  draining touch, summon shade, location and movement): killing with a Wizard spell
  restores some SP. It gives up Mage's mind and visual spells, and keeps its HP level
  cap of 41.
- Paladin, Villain and Seeker spell lists are unchanged.

### Stat passives (2026-11-03)

One new effect per stat, on top of the originals above. Numbers are start values;
"above 15" counts natural plus modified stats.

- STR: +1 defense per point above 15.
- DEX: +3% critical hit damage per point above 15.
- CON: its bonus HP keeps coming after the guild's HP level cap, at half rate.
- INT: +2% damage from attack spells per point above 15.
- WIS: +2% healing per point above 15, and it takes over resisting monster spells from
  CON. CON keeps breath, poison, disease, stoning, aging and paralysis.
- CHA: shop prices 1% better per point above 10, both buying and selling (selling
  companions too).
- Melee to-hit comes from the STR/DEX melee rating, so INT and WIS no longer add to it.

### Guild XP is cheaper per level (2026-11-03)

Each level's own cost, XP(L) − XP(L−1) from the original formula above, is divided by a
divisor that depends on the level:
- 2.5 up to level 60;
- falling linearly to 1.5 by level 70;
- 1.5 from then on.

Savings carry forward. A Human Warrior needs 256k XP for level 60 (640k in the original),
377k for 70 (870k) and 978k for 100 (1.77M).

Dividing the cumulative totals instead was rejected: around level 70 a single level would
cost about 2x the original. Race and guild scaling stay as in the original. The gold
needed to level is unchanged for now.

### Experience boosts (2026-11-03)

Each boost multiplies the XP a character gets from combat. It lasts until the party
changes floor, going back to town included.

| Boost | Multiplier | Who it affects | Where it comes from |
|---|---|---|---|
| Potion of Experience | 1.5x | the drinker | General Store (high price) and drops |
| Greater Potion of Experience | 2.0x | the drinker | drops only, floor 5 and deeper |
| Charm of Experience | 1.5x | the whole party | Seeker spell, spell level 16 |

- Boosts do not stack: only the strongest active boost applies to a character.
- Charm of Experience sits above Resist Magic (15), the top of the original Seeker list.
- Its SP cost, and the potion's price and drop rates, are start values to tune.

### Magic locks by floor (2026-11-17)

Boxes and chests are magically locked by the floor table in `patches/modern.toml`
(`magic_lock_chance`: 1% on floors 1-2, 2.5% by floor 5, 8% on floor 6, 25% from floor
10 on), not by each monster's lock chance (w6) as in the original. Never on anti-magic
or extinguish squares, as in the original.

### Match the original's mechanics (audit, 2026-11-14)

An audit compared the rules with MORDOR.EXE and found mechanics the remake had changed
without saying so. The rule now: match the original, except where this document records
a deliberate change. Each of these is to be ported; until it is, the remake's current
behaviour is a known gap, not a choice.

- **Encounters (ported):** match the original. Up to four linked groups (followers by the
  monster's link fields), spawn weights over the floor window, a 1% wanderer, the
  floor-1 starter rule, half to all of the group size, lairs giving their monster 75% of
  the time with followers. Rooms keep their monsters, wounded, until killed and refill
  over time; monsters get a free attack on entering their room, and leaving is capped at
  98%. The remake's 60% chance per room is dropped. Since 2026-11-15 the picker is
  MONGEN line for line (owner: pickers replicate the source too): monster 0, the file's
  "GOBLIE" template, never comes; the type pick's running sum counts the first type
  twice; an empty window widens to 3 levels at most, then the pick starts over; a fixed
  follower (w49 3-6, 8+) keeps the last picked monster's rules for every group; followers
  are picked from the top of their window down, never the first monster, retrying a
  wrong kin (kin dropped after 150 tries, the encounter after 300); and a follower with
  nothing to pick starts the whole encounter over. Disguises (MONGEN's seen-as, owner:
  they stay): a group can pass for another monster of its kin and type near it in the
  file, more likely against a weak ID skill (the leader's skill against ln(power) x
  (level + 1)); on a fog square only its type is known. Its name and picture are what it
  passes for until, each round, a member sees through it (timAilment's ID rolls) and
  says "...properly identified the monster(s) in group N as ...".
- **Spell learning (ported):** match the original. A guild teaches a spell up to its class cap,
  when CInt(level x rate) <= Int(L/2 + 0.5), and spell power is Int(L/2 + 0.5).
- **Casting in combat (ported):** match the original. Heals, cures, raises and buffs only with no
  hostile monsters present (Cure Paralysis and Teleport work in both); combat spells only
  with monsters present; spells above level 7 not against peaceful monsters; no casting in
  the city. The Party AI heals between fights.
- **Spell damage, healing and SP cost (ported):** the original's formulas (logarithmic damage and
  healing, SP cost falling with level, the group loop, kill spells killing only when the
  roll reaches the foe's hits, flag-4 monsters immune to player spells).
  **Deliberate change:** the remake's growing max SP pool and its gradual SP regen stay,
  instead of the original's flat 5 x (INT + WIS).
- **Items (ported):** match the original. Equip limits (two hands, the item class's count, the
  guild and guild-level rules, natural stat requirements, no stat below the race minimum);
  worn stat modifiers on a separate modified-stat array; levitate, invisible, protection
  and see invisible from worn items; wearable spell items stay when their charges run out
  (only item types 23-28, 30 and 31 are used up); found items with a random alignment,
  and the store's Realign; store stock kept per alignment; the four identification
  levels; cursed items can't be sold.
- **Morgue (ported):** match the original. No raise or rescue without the gold (free for a
  character whose best guild level is 5 or below); the original's raise odds,
  complications and CON loss; a member raised in town gets the window's +10.
- **Stand-ins replaced by the original rules:** paralysis wear-off (ported, and paralysis ends
  with the fight), poison and disease ticking in fights (ported), guild quests (ported), pits,
  chutes, water and quicksand (ported), companion join offers, charm and binding (ported), death from
  old age (ported).
- **Theft and monster spells (ported):** match the original, including theft's gold rule
  and monster spells hitting the target and its own companions only.
- **Real-time timers (owner, 2026-11-16: back to the original's):** combat rounds come
  every 1.5 seconds (timCombat) and the ailment timer every 4 seconds in the dungeon,
  fight or not (timAilment: poison and disease, paralysis, water and quicksand, seeing
  through disguises, "Help!", the rooms' clock). Pausing (Space) stops both. Before
  this, a tick was a combat round or a step and idling advanced nothing.
- **Everything else the audit listed** (teleport and displacement, buffs, item cast
  levels, bank item storage, Pool, restocking and the minor items): match the original by
  default. Where a rule would hurt play on a phone, it comes back to the owner as its own
  decision first.
- **Teleport and Displacement (ported, owner's choice 2026-11-14):** the original's offsets,
  picked with - and + buttons instead of typed.
- **Help! and Give (ported 2026-11-15):** in a party, a member below 10 hits or at a tenth
  of them calls "Help! My hits are 7/80!" each ailment tick (4 seconds) and after a
  monster's attack. Give
  moves gold, then an item (not guild-issued or worn), which the receiver may know
  better (sub145F).
- **The AutoMap, perception and being lost (ported, owner's choice 2026-11-14):** the map
  holds what the character playing has worked out of each square, not the squares seen
  (sub0835). Entering a square records its walls and doors (not in fog), pits, stairs,
  water, quicksand, fog and chutes, and the walls of the squares west and south; a secret
  door is found Perception/5 % of the time, else it goes down as a wall. Facing,
  extinguish, rotator, anti-magic and stud squares need a perception roll
  (mdrmazPerceiveSquare): the party's best Perception P notices one P% of the time and
  names it rightly half of those, else names another special square, "kind of" to
  "absolutely" certain as P says; a teleporter is always noticed, and casting in anti-magic reveals it.
  Perceive Ahead spots quicksand, stairs, teleporters, chutes, pits, rotators and
  extinguish squares in the square ahead (P%, at most 95) at each step and turn. Perception
  is (rate + ln L / ln 1.25) x rate x 0.3 + WIS + worn WIS/4 - 2 x floor, 5 to 90 (fn11D4),
  from the best guild as the remake counts it. A rotator can cost the leader their sense
  of direction; a teleporter, chute or teleport trap landing on a square not on the map
  leaves the party completely lost. While lost nothing goes on the map and the Dungeon
  window says "(Lost on N)" or "(Lost)" and "?" for the direction; each step may bring
  back the level (ln(P)²/15 %), the direction (/20) or everything (/25), and a visited
  square ends it. The level and direction spells end their part. Saves from before
  version 5 keep their seen squares as visited, with what entering them shows.

## Taken while building (review at play-test)

Where the original's rule isn't known, these are stand-ins close to its spirit. Each
can be changed in `patches/modern.toml` or here.

- **Dungeon view**: the original's stone, floor and door textures on a 3D view up to
  four squares deep, instead of its 50 pre-drawn frames, so it scales to any window.
- **Party**: you plus up to three saved characters as allies, as upstream; Good and Evil
  won't travel together. Each member earns XP for its own damage (as the original), with
  the catch-up bonus for levels behind the party's best. Dead members are
  carried and reach the morgue when the party returns. If the character you control
  dies, control passes to the next living member.
- **Party AI**: peaceful monsters override everything: the members wait until the
  character you control starts a fight. Otherwise each character has macros (ordered
  "when ... do ..." rules, first match that can be done wins) with Fighter, Healer and
  Caster starting sets that name the character's best known spell of each kind
  (unedited sets take up new spells at each level), and a
  default decision tree behind them: raise, mass-heal,
  heal, cure, drink a potion when low, group spells on groups, a spell on a foe that
  would take three or more sword rounds, defend when nearly dead, else gang up on the
  weakest foe.
- **Spells**: the original's rules ("Magic" above), with the guild rates narrowed to the
  four caster schools (location and Charm of Opening kept for all). Attack spells do 2%
  more per INT point above 15, heals 2% per WIS point. Sorcerers ignore half a monster's
  resistance with elemental spells; Wizards regain a tenth of their SP for a kill with a
  Wizard spell. Raise Dead brings a member back with 1 hit, Resurrect with full. The Party
  AI heals, cures and raises between fights (its macros, then a default tree topping up
  below 75%).
- **Spell points**: (INT + WIS) x (5 + 2.5 x (best guild level - 1)) (the original's
  level 1 gives 5 x (INT + WIS)); 0.5% of max back per step; full in the city.
- **Healer passive**: with a living Healer in the party, everyone regains 1% of max HP
  (at least 1) per step. Healer's fighting ability is Villain's (0.8) and it gets 3 HP
  a level up to its cap.
- **Nomad's share in practice**: other guilds' ability ratings add 20% of Nomad's
  rating (counting Nomad levels up to the best other guild's level), and a level in
  another guild gains 1 extra hit when Nomad is already at that level. Pure Nomads rate
  at 70%.
- **Items**: unidentified finds show as "Unidentified Item".
  Experience potions cost 7,500 (Greater: drop only, 30,000 value); a found item is an
  experience potion 4% of the time (Greater 30% of those, floor 5+).
- **Charm of Experience**: 60 SP, needs INT and WIS 14.
- **Companions**: the original's binding and leaving ("Companions" above); the Mage passive
  divides a companion's chances of breaking a level and of leaving by its master's
  strength (Mage members 1.5x; +4% per CHA point above 10).
- **City**: the bank pays fees when the purse runs short (as the original).
- The Teleporter trap moves the whole party, and the container is lost.
- **Squares**: the original's pits, chutes, water and quicksand ("Squares" in Original
  rules). A chute takes the whole party when the leader falls (the original asks the
  others whether to follow). Extinguish squares strip spell effects; anti-magic blocks
  casting; fog hides the view. Random teleporters keep the party together.
