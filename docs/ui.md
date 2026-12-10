# The original's windows

Decided 2026-11-04: what the player sees should look exactly like the original.

## How

- **Layouts come from the player's own MORDOR.EXE.** It is a Visual Basic 3 program and
  still holds its 32 forms (frmMenu, frmCityMain, frmDungeonMain, frmCharStat1...):
  every control's type, position, caption, colours, font and picture. The importer
  reads them (`crates/extract/src/forms.rs`) into `FORMS.JSON` beside the data, with
  each form's pictures as `<form>_<n>.BMP`. Nothing from them is in the repo or the
  builds. `vb3props.txt` lists each VB3 control class's property types, as VBRUN300
  and the VBXs define them; it is interface metadata, not Mordor's.
- **An 800x600 Windows 95 desktop, scaled evenly.** The original was designed for
  800x600 ("Adjust to Display" scaled its windows by screen/800x600). The remake draws
  the maximized main window, its toolbar and MDI area at that size and scales the whole
  desktop to the screen with sharp pixels (`crates/game/src/win.rs`). Windows move by
  their title bars; positions are not saved yet.
- **Default arrangement** as the original's sub14B4: the character window top left, the
  city or dungeon beside it, Objects & Spells under that, the party under the
  character, the AutoMap beside the party, Messages bottom right.
- **Run-time layout** the forms don't hold (rows of stats, party members, store items,
  buffer buttons) is ported from each form's Form_Load/Form_Resize code.
- **Text** uses the system's own MS Sans Serif bitmap font (`sserife.fon`) when there is
  one (Windows), drawn pixel for pixel; bold is drawn twice a pixel apart, as Windows
  did. Courier New, Arial and Times New Roman use the system's TrueType files. The web
  and Android draw MS Sans Serif and Arial with Liberation Sans and Times New Roman with
  Liberation Serif (assets/fonts, SIL OFL), regular, bold and the Main Menu's bold
  italic; close, not exact.
- **Touch screens** (2026-11-10): two fingers pinch the whole desktop up to 3x and move
  it about; pinching back out fits it again. Buttons, check boxes and option buttons
  take taps 5 pixels past their edges.
- **The phone shell** (Android only, 2026-11-13; the owner chose it over a touch-sized
  desktop). The same windows, drawn the same way, but placed for a phone instead of on
  the 800x600 desktop (`stats::shell`, `Desk.place`). Windows and the web keep the
  desktop; `DDJ_SHELL=1` shows the shell on Windows for testing.
  - Portrait: the main window's title and toolbar; the City or Dungeon window (or the
    open building) and Messages, full width; a tab strip (Character, Objects, Party),
    with the tab's windows below it as big as they fit (Party shares its tab with the
    AutoMap in the dungeon); in the dungeon a touch pad at the bottom.
  - Landscape: the play window, Messages and the pad on the left; the tabs on the right.
  - The touch pad is a remake window in the original's style. It has the Dungeon window's
    own arrows, Take, Open, Fight and Spell, finger-sized, plus Defend and Run (the
    keyboard's D and R), and Pause (Space; it reads Go while paused). Defend reads Join
    while a group offers to join (the keyboard's J). The toolbar's and the dungeon's buttons that made a window
    active (Objects & Spells, the AutoMap) bring its tab to the front.
  - Dialogs and the HelpLesson open centred, as big as they fit; the HelpLesson's main
    window fills the screen. The on-screen keyboard lifts a dialog so the box typed in
    stays above it. A tap on the box brings the keyboard back after the system hides
    it, and a tap elsewhere puts it away. Windows don't move by their title bars, and
    there is no pinch zoom.
  - The system's navigation bar is kept clear.
  - Message boxes that only tell ("Not enough gold!", BUY ITEM) show while playing as a
    yellow banner in the style of a Windows 95 tooltip, for a few seconds or until
    tapped. Their words also go into Messages. Boxes that ask stay modal.
- **Touch gestures** (any touch screen): a swipe across the maze or the monster box
  steps (up), turns (left, right) or turns about (down). Dragging a list or a scrolled
  strip moves it, with a flick that carries on: Messages, the guild and bank lists,
  Objects & Spells' items and spells, the store's and Confinement's stock, and HelpLesson
  topics. A drag that starts upright on an item scrolls; one that starts sideways carries
  the item (to the store's boxes).
- **Carrying by touch** (2026-11-19): a press held still on anything the mouse drags (a
  pack item, a spell, a companion, a bank item, the Exchange window's items and gold)
  picks it up, and a yellow banner says so. The next tap on another control puts it down
  there as if dropped: the store's Uncurse, Identify and Combine boxes, the bank's list,
  the Character window's buffers, Confinement's boxes, the other side of an Exchange.
  The phone's tab strip keeps it carried, so it can go from Objects to Character; a tap
  on the item itself or on the banner puts it back. Combo lists open with finger-tall rows, above the box
  when there's no room below.
- **The Symbol font's arrows** (the dungeon's movement buttons) are drawn from
  Liberation Sans off Windows; before 2026-11-13 they showed as empty boxes on the web
  and Android.

## Where the remake's own features went

The rule: in an original window where one fits, else a new window in the same style.
Taken while building; reviewed at play-test.

- **Import Game...**: the Options window, in the slot of its hidden "Screen Saver..."
  button (the original kept its data path in Options-related INI settings).
- **Party macros**: the Party window's Options button opens the macro editor, a remake
  window (the original's Party Options only chose one default action). At most 12 rules
  of up to 3 conditions; casting names one of the character's spells. No macro runs
  while the monsters are peaceful.
- **Monster box icons** (MG11.DLL's MISC sheet, as monShowAlignment and monShowChest):
  top left a skull for hostile monsters (Asmodeus's own icon for him) or a peace sign
  for peaceful ones; top right the box, chest or Asmodeus's chest while there is one.
  The maze shows the original's fog, the water and quicksand strips along its bottom,
  and Asmodeus's face when his group is in front.
- **AutoMap** (frmAutoMap, 2026-11-14): MG11.DLL's PICS symbols for each flag the
  character has worked out (balance.md), at the original's 14-pixel step on gray, visited
  squares black, the facing cursor; centred on the party, or on the map's middle with no
  cursor while lost (the level shown is then the last one known); the cursor blinks every
  half second. As the original at its default size, only the maze shows; Shift with , and
  . turn it a level down or up (its hidden scroll bar, fn14CB), to the deepest level
  mapped. Not matched yet: the full-size window (level scroll bar, "Level N of M", the
  info line, numbered edges); the original sized it from a window table not traced.
- **Party order**: the Party window's < and > show the previous or next member, and Up
  and Down move the shown member among the followers (not in a fight), between Options
  and a narrower Leave.
- **Adding an ally**: the toolbar's add-character button ('A' in the original) opens the
  original's "Pickup Character" window with the saved characters.
- **The Seer**: its Character/Monster/Item buttons ask through the same window.
- **Morgue** (2026-11-15, as FRMMORG): Raise and the rescue ask "Character's Name?"
  (RAISE CHARACTER, FIND CHARACTER) among those in the morgue or lying in the dungeon;
  the rescue then asks the last known coordinates, typed "15,5,3", and costs by that
  level; the original's questions, refusals and "Character taken care of!".
- **Store** (2026-11-15, as FRMCTYS): every item in stock in the file's order, " Name
  [charges]", its counts under "U G N E" (9 at most) or a store-only item's price; an
  item in more than one alignment brings up "Select Alignment", and the cost reads
  "1(g) Cost". Confinement likewise (FRMCITYC): counts under "G N E", "PRICE" for a
  creature of level 0; its stock is kept per alignment, a creature's own alignment for
  new stock, the sold companion's for a sale.
- **Items to services**: drag an item from Objects & Spells onto the store's Uncurse or
  Identify box (or a companion onto Confinement's Bind or Sell box), as in the original.
- **HelpLesson**: MORDOR.HLP (imported; else the bundled shareware's) in a Windows Help
  3.1 window: Contents, Search, Back, History, << and >>, the help's fonts, green jumps,
  pictures, tables and its glossary, tutorial and statistics windows. The menu and the
  toolbar's "?" open the contents; F1 the topic for the window in front (its
  HelpContextID); character creation's Race/Guild Stats and Tutorial their own windows.
  No menu bar or printing; a secondary window widens to show a whole table, where
  WinHelp let the player resize it.

- **Guilds** (2026-11-09) speak the original's words, read from MORDOR.EXE
  (formats.md "The original's text"): the welcome and refusals, "Join"/"Re-Acquaint",
  the join question with its cost, Exp. Info, and the make-level boxes. The list shows
  only the guilds that take the character's race and alignment, with its levels. Each
  guild's Guildmaster starts as the original's (Crashland, level 64, for the Nomads...);
  a character who makes a higher level takes over, in `hall.json`, and gets the guild's
  Crest. Pinned (experience stopped one short of the level after next) with a quest
  open, Make Level offers the original's forfeit, which demotes and goes in the guild log.

- **Messages** (2026-11-09) are the original's words wherever the remake does what the
  original did, read from MORDOR.EXE like the guilds'. As the original, the dungeon
  window's lblCharacterHit, lblMonsterHit and lblSquareInfo tell the controlled
  character's news as "You hit for 7 damage!", "2 Zombies hit for 13!", "You have fallen
  into a pit for 5 hits."; the Messages window keeps a line for every member (the
  original's named form where it has one, else the quoted name and the "You" words, and
  the remake's own lines for fight actions). Kills and attack spells are told in the
  original's words there too: "You Killed One!", and each spell's verb, "You Fried Two!",
  "You Froze One and damaged one for 9!" (gv0972). The stores', morgue's, Holding's and Seer's
  refusals and questions are the original's titled message boxes ("Not enough gold!",
  BUY ITEM). Lines for what the original did silently or showed elsewhere are gone
  (descending, stairs, a cleared room, a sale, healing, buffs); the remake's own
  features keep theirs. Also the original's: trap and ability names, full stat names,
  monster plurals (fn0E23), "Character 2 of 3", the Hall of Records' words and its
  holders, the creation and delete boxes, the main window's lines.
- **Not matched yet**, where the remake's rules differ: the Seer's per-target fees,
  level titles in lblGuildInfo (the titles exist: `hall::title`), and item alignment
  markers.

## Ported from the stubs (2026-11-15, owner: everything but carrying)

- **Options** (frmOptions; options.json beside the saves, MORDOR.INI's [Loading
  Information], the boxes unchecked and both volumes full at first): No 3-D draws sunken
  edges flat; No Music, No Sound FX and the two volume sliders; No StretchBlt shows the
  maze at its own 100 x 100; Use Sound Canvas MIDI picks the SC songs, checked at first
  (owner, 2026-11-15: the richer sound; the original started unchecked), else the plain
  .MID files; No Msg. Ding (MESSAGE.WAV for each Messages
  line); No Load Automap; No Toolbar; No Party Sound (only the controlled character's
  sounds); No HELP Sound (HELP.WAV with "Help! My hits are 7/80!"); No Autosave (the
  dungeon's saves wait for the city); No Automap Cursor Blink. The font buttons and
  Default stay grey: the remake's fonts are fixed. Backup/Restore are Cloud Saves.
- **Control Panel** (toolbar F10): Auto Change Lev (the AutoMap turns back to the party's
  level as it moves, else stays), Hide ("..." is Hidden! to Pickup Character), Preload Char. (the
  menu starts with the character loaded), No Perception Msgs. (no Perceive Ahead or
  perceiving squares unasked); Game Options...; Window Control's Reset and Show, and
  Adjust to Display as Reset (the remake always fits the desktop).
- **Buffers 1-10**: an item or a spell dropped on the Buffers tab from Objects & Spells;
  the dungeon's buttons use it, cast it, or make it the fight's next action. An item
  slot follows its item when the pack moves (the remake's pack closes up).
- **Give** (toolbar G): to whom, how much gold, which item number, with the original's
  boxes and lines. **The resistance bar** (the toolbar's last button, Z).
- **Passwords**: asked at creation (twice; a blank one asks NO PASSWORD, after "You
  still have points left"), when loading or adding a character, and by Change Password.
- **Exchange Items** (frmExchange): with another saved character at the same place;
  items dragged onto the other's swap (not guild-issued, not worn), gold dragged to the
  other's gold asks how much. Save Exchange saves both; Cancel discards both (the
  original saved the other character anyway, which could lose or copy items).
- **Item Info**: Objects & Spells, the store and the bank print the item on the Misc tab
  as the original's grid (name, A/D, class, Req, Mod, use, hands, spell, guilds and their
  levels, abilities and resistances, ID Lev), as far as it is identified. The bank's
  list now picks an item (for Info) and an item dragged to the pack comes back, as the
  original's.
- **Guild Log** (frmGuildLog, in hall.json): the original's entries (appointments,
  deepest level, deaths, raises, records, joining, quests and forfeits, Guildmasters and
  Crests, Asmodeus); newest first with "TODAY:" or "N DAYS AGO:"; Clean Guild Log past 50
  entries a guild, optionally into GUILDLOG.TXT. The level-title entry waits for level
  titles.
- **Library** (frmLibrary, saves/library.json, shared): monsters and items recorded as the
  original records them (sighted groups not disguised, deaths, loot and its monster,
  store identifies, uncurses and restocks), started with the original's ten monsters and
  cheap items; the original's pages, the portrait (Asmodeus's face), search, and the
  entry count; an item given or taken from the bank that its new holder knows better
  (2026-12-09).

- **Sounds** (2026-11-16, owner: as native): the original's effects by number at its own
  calls (sub09DE's table, gv20CA): swings by weapon, hits, criticals and backstabs, the
  monsters' own cries, wounds and death cries by type, breath, acid and the special
  attacks, spells by class, chests and traps, squares, the ailment timer's drowning,
  water and dungeon noises, raises, levels; MESSAGE.WAV for new Messages lines; the
  Options' No Party Sound, No HELP Sound and No Msg. Ding as the original. Not played:
  the sounds for other players' characters in the room (the remake has none).

- **Carrying** (2026-11-24, owner: bodies and companions as the original): P (toolbar and
  dungeon) opens Pickup Character with the dead lying below whom nobody here carries; the
  controlled character picks one up if it lies in this room and isn't Hidden, putting
  down what it carried. L (toolbar Leave and dungeon) puts it down here. It travels with
  the party, drops where its carrier dies, and reaches the morgue in the city; raising
  spells wait while carrying. A character carries one dead companion, the one with the
  most hits, unless it is more than one size above the race; the others, and any while
  it carries a character, are lost, as is one put down with L. A death loses all the
  character's companions (mdrcharIsDead). Alt+P pools the gold (also Alt-click). The
  Objects tab's carry line shows what is carried. The remake's own party still carries
  its dead members.

- **Spell list** (2026-12-09, as FRMCHAR3): the class box lists the classes the character's
  guilds teach (within the remake's schools), "NO SPELLS" when none; the rows are the
  chosen class's known spells with the first three letters of the guild cast from, the
  spell level needed and the SP ("***" above 999), bold when castable now, and "No
  Spells Yet" for an empty class.

- **The city as the original** (2026-12-09, FEATURES-AUDIT Y1-Y21):
  - City: Exit asks "Exit to Main Menu?" (EXIT) first.
  - Store: the Uncurse, ID and Combine boxes take a typed slot number and Enter as well
    as a drop (an item shows as "N. name"; typing over it lets go); a drop of anything
    else says "You may only drag and drop items on your character to the store.", a
    guild item on ID "Cannot sell Guild-Issued Items!". The ID box shows the value (with
    "(12->2)" when a charged item holds more than full: Sell keeps it with the extra
    charges), "? Value" until known and then e.g. "(g)3 Value", and the ID level in words
    ("Mostly identified"). I&nfo beside ID opens Item Info. Realign is live only for the
    other alignments of a known item that has more than one, and asks "Cost to realign is
    N. Do you wish to pay?" (REALIGN ITEM). Uncurse stays live and answers "Item is not
    cursed!" or "Item isn't equipped!". Combine lists the slots given ("3,5,7") and merges
    them into the first, one "STORE: Item #x combined to Item #y." (or why not) each.
    Search acts on Enter: the list scrolls to the one match and the box empties, else
    "Item Not Found!" or "Item is ambiguous!" shows in it for half a second.
  - Confinement: every service acts on the current character's companions (drops from
    that character). The Bind and ID boxes take typed numbers too; Bind shows its cost or
    refuses at once ("joined you free of will", "already bound to or beyond our
    abilities!"); a dead companion on ID gets "We don't have any interest in dead
    companions!"; the ID box's words and Realign as the store's; "NO COMPANIONS!" when
    empty; Search as the store's ("Companion Not Found!", "Name is ambiguous!").
  - Both stores' picked row is blue text (QBColor 9); rows the character can't use are
    greyed and can't be picked (fn110D clears the row's pC012, read as Enabled).
  - Bank: "You have N gold and N free Bank slots available."; the party buttons are grey
    for a party of one.
  - Morgue: Raise Companion appears for the current character's first dead companion.
    Grab Body is back (frmCityMorgue's Pickup Character): the current character carries a
    body from the morgue, putting the one it carried back there, to take it to someone
    who can cast Resurrect.
  - Seer: names its fee and asks first ("A small fee of N ... Do you accept?", Locate
    Monster/Item; "I will need N to attempt to locate X. Is this acceptable?", Try to
    Locate), then charges and searches; a character's reading is titled Seer.
  - Guilds: Re-Acquaint no longer writes "joined our guild" (only a first join does).
    Make Level tells a new title ("NOMAD'S GUILD: You were appointed the title of
    "Drifter" for reaching Level 10.", and the guild log), "Your spell knowledge has
    increased!" with each spell learned, and re-identifies the pack ("With your increased
    Perception, you have identified Item #N as: ...", recorded in the Library). Exp. Info
    keeps a killed quest with "Your quest has been completed." until the next level, and
    an item quest reads "... and present it when making level."
  - Taken while building (2026-12-09): the morgue's Grab Body button reads "Wait for
    Rescue" for a current character lying dead below (the original's button on a dead
    character's dungeon window, which the remake can't show after the party falls).
    Grab Body lists only the bodies in the morgue that nobody in the party is or carries
    (the original listed everyone in the city and refused the living). The "(g)3 Value"
    count stops at 9 as the list's does (the remake's store-only stock is endless).
    Raising when a dead character is run (mdrcharIsDead) belongs to Run and is left to it.

- **Dungeon keys** (2026-12-09, as fn14CB): 1-4 target a living monster group (as
  clicking its line), Shift with 1-0 uses buffer N, Shift with Left, Right or Down turns
  then steps; in any play window A asks a character to join ("Your party is too full!"
  first), S swaps two pack slots ("Swap Items", typed "12,17", "Item swap completed!"),
  N shows the next member and Alt with 1-9 member N, Alt+S puts the member shown in
  control, Alt+L asks it to leave, Z shows the resistance bar, G gives, C opens the
  Spells tab at the typed spell box, E equips, U uses and I tells about the item picked,
  D drops it (Defend in a fight), Shift with , and . turn the AutoMap a level down or
  up. A text box loses the keys when another window comes to the front.
- **Monster groups** (monShowMonsters, monShowCursor): each group keeps its own line and
  number, "1. 3 Zombies" for a monster that comes 2-12 at a time, else "1. Zombie". The
  cursor beside the targeted group shows the round's action: "+" fight, "[" defend, ">"
  a spell, "•" none; a dead group's goes to the first group alive. Fight and attack spells go at
  that group. The room line counts everyone in the room, the dead after a "+" ("[ 2+1 ]"),
  "(You are Dead)" while dead; clicking it shows the Look tab. "Dungeon (Name)" while the
  party has more than one member. The disarm odds are 1-3 "+" or "-" signs (a lone "*"
  at 45-55) by the controlled character's thieving, then the sureness bullets. Open is
  never greyed.
- **Spell targets** (mdrcharCastSpell's frmInteract questions): healing, curing, the
  buffs, Protection and the resistances (not their whole-party forms) ask "Cast on Who?"
  among the members, heals with buttons 1-4 for the caster's companions ("Companion is
  Dead!"); raising asks among the dead members and the bodies lying in the room, with
  the dead companions' buttons; binding asks "Cast on Which Companion?" among the bound
  ones, with the original's bind lines; Locate asks "Locate Who?" among the saved
  characters and answers right and forward by the way the party faces, "is too far away
  to locate." past 3 floors, "is in the city."; Fetch asks "Fetch Who?" among the bodies
  in rock on this floor and brings one to the party ("Fetch of "X" was successful!").
  Empty lists show the original's lines with OK greyed. The Option column quotes a
  queued spell.
- **Fights** (owner, 2026-12-09, as the original): the party may turn in a fight, walk out
  of the monsters' room and take stairs or chutes during one; each hostile group gets
  its free attack on the party leaving (balance.md "Leaving"). Within the room the fight
  goes on. Nothing moves while the controlled character is paralysed.
- **Party window**: Leave works in the dungeon out of a fight, refuses the leader, and
  asks `Ask "X" to Leave?`; a double-click on a row is Switch To; an item or bank item
  dropped on a row goes to that member ("You cannot give items or gold during combat!").
  J with no room for companions says "Join - No room for more Companions!" and the offer
  stands.
- **Taken while building** (2026-12-09): in a fight a spell's target is asked when it is
  made the round's action (the original asked as the round ran). The original's Cure
  Paralysis cured the caster whatever was picked; it cures the one picked (a bug fixed).
  A swap past the last item (the remake's pack closes up) takes the last slot. A body not
  in the party is raised only out of a fight. Space stays the remake's Pause, so the
  original's Space ("no action this round") has no key.

- **Character windows** (2026-12-09, as FRMCHAR1, FRMCHAR3, FRMCHAR4, frmCreateChar and
  frmExchange):
  - Stats: Spell Level is half the guild level rounded up; stats show the worn modifiers
    and are bold once the natural value reaches the race's maximum + 5; the seven
    ailment labels (Poisoned, Diseased, Paralyzed, Levitating, Invisible, See
    Invisible, Protected). Char, Guild, Look and Misc print on the tab's picture as
    sub151C does: Char's kills, deaths, complications, quests, A/D by guild, stats and
    items, time, date, play time, created on, natural (modified) stats, total
    experience and gold (new save fields: deaths, complications, monster and item
    quests, play time, created); Guild's guilds, the Hall's Total Skill, the current
    guild and each ability "N from <guild>"; Look's everyone here (name, guild, level,
    hits).
  - Misc also shows a spell's Info page (Objects & Spells' Info) and a companion's
    (double-click its portrait; `companion_info`, and `creature_info` for Confinement's
    "STORE:" page), with its portrait. `experience_report` is the F5 report ("You need
    N more experience and N gold for level L.", the quest) for the toolbar and F5.
  - Objects & Spells: "¤" for worn items, bold (known, with charges) and italic (known,
    cursed); the picked item and spell row in blue; double-click uses an item or casts
    a spell; items dragged onto another slot change places, onto a button press it;
    Equip moves to the next slot; nothing while paralysed; Use and Cast refuse in the
    city with the original's lines; the hands are ignored by Drop. The spell box takes
    typing (prefix lookup, "Spell not found!", "Spell name is ambiguous!"), Enter casts,
    Esc leaves, a dropped spell fills it; any column picks the row; Cast is always live.
  - Companions: "1. (Giant Centipede)" or `1. "Name"`, "No Companions"; the 1-4 buttons
    kick one out (Kick Out Companion, the bound warning; a bound one may turn on the
    party, `Game::turn_companion`); its name renames it (COMPNAME, a save field);
    right-click in the dungeon attacks it; drag one onto another to swap; the carry
    line "Carrying Companion #2.".
  - Buffers: a click in the dungeon uses the buffer. Messages: double-click asks Clear
    Message Window? Character creation: no race at first, only the race's guilds (bold
    joinable, italic wrong alignment), 30-character names without '"', '|' refused,
    Enter goes to the race box. Exchange: "¤ 1. Item", the styles, the picked row in
    blue, same-side drops reorder the pack. Options: "Courier New (8.25)".
  - Taken while building (2026-12-09): ability ratings are the remake's (its ability
    rules differ from fn11E9), at least 1, from the guild giving the best; the Char
    tab's Time and Date are UTC like the guild log's; Created on is blank and play time
    starts at 0 for characters made before; a companion page's A/D are its monster's
    (companions keep none of their own); Look lists the party (the original listed the
    players online in the room); a drop past the last item moves it to the end (the
    pack closes up). The original's bug fixed: a mass spell's Resists/Only Affects
    line indexed the raw effect value (an error); the remake takes it less 200.

- **Menus and keys** (2026-12-09, as frmMenu, frmMain, fn14CB and VB's buttons):
  - Run resumes where the character was saved, dungeon included, with its hits and spell
    points as saved (owner call), its play windows where it left them (the record's
    window table); the party saved with it comes back with mdrmulLoadParty's "AUTOLOAD
    PARTY:" lines (not on its level and area, dead, oppositely aligned, or "is now a
    member of your party."). A dead character run comes back dead (mdrcharIsDead): in
    the morgue it is asked "Welcome to the morgue!" (the fee, the guild paying at level
    5 or under, the chance) or told one pulled from Rock can't be helped; lying below it
    gets the morgue window with Wait for Rescue and "You are Dead..." in Messages.
  - Exit and the window's close box ask "Exit Mordor?" (EXIT), refused with monsters
    about ("Cannot exit while monsters are in the area!"); Q asks "Exit to Main Menu?"
    anywhere out of a fight. The toolbar's gold is the character's purse and bank.
  - Every window: Enter presses its Default button, Esc its Cancel button, Alt with an
    underlined letter its button, check box or label (in the play windows fn14CB's own
    Alt keys come first); a dialog's first box takes the typing. Esc elsewhere brings the
    city or dungeon window forward. frmInteract's name box takes a typed name (exact or
    the one prefix), else flashes "Not Found!" or "ambiguous!".
  - F2 Look, F3 Stats, F4 Resist., F6 Char, F7 Guild, F9 Buffers and Ctrl with S R C G L
    B M pick the character window's tabs, Ctrl with I P O Objects & Spells'; F5 and the
    toolbar's second button give the experience report, F8 the AutoMap, F10 the Control
    Panel, Alt+O Party Options (the macro editor); Shift+F6 adds the character to
    CHARSTAT.TXT beside the saves as the original wrote it.
  - Print AutoMap (Alt+R): there is no printer, so the AutoMap window as it shows is
    saved as AUTOMAP<level>.BMP beside the saves, a picture to print; the original's
    refusals stand.
  - About: "Version 1.1 (Last Edited 7/6/95)"; Credits... opens frmCredits with the
    original's names, a list lit green every 2 seconds with a sound. The first run shows
    the Welcome! box; frmWelcome shows for 3 seconds at start. Minimized, the music and
    the timers stop. Deleting a Guildmaster gives the guild its original one back
    ("was appointed GuildMaster."). The Character List reads "Name (Level N Guild)",
    " [DEAD]", "<NONE>". Confinement's Info buttons and ID show the companion page. A
    worn cursed item asks "Drop the ...?" before it is refused.
  - Taken while building (2026-12-09): the close box asks "Exit Mordor?" (the original
    refused it with a box whose words the imported text lacks); the "Last Edited" date
    is the shareware's (7/6/95, the only date the imported text has); the welcome
    raise's question shows before the morgue's own "guild pays" box, which the raise
    still gives; the loading window's status lines don't follow real loading (the
    remake loads at once).

## Not done yet

- The farewell box on exiting ("THANK YOU FOR PLAYING MORDOR!..."): its words are not in
  the imported text (STRINGS.TXT is the shareware's), so it is left out.
- The full-size AutoMap window: its size is in the window table MORDOR.EXE keeps as data
  (m0104), not in the decompile; only the default size is drawn.
- The shareware's Ordering Info and "Public Version" box (1995 ordering text).
- Not matched yet: the store's inner sunken list boxes; Windows 95 title bars are drawn from memory
  (the comparison host draws Windows 11 ones).

## Checked against the original (2026-11-04)

v1.1 ran on sereneblossomns under otvdm, its windows resized to their design sizes so
their fonts came back to design size, and each was compared with the remake at 800x600.
What that settled:

- Font flags: VB's own controls default to bold, the VBXs' to regular; a stored font
  is bold when bit 0 or 7 is set, italic with bit 1 (drawn sheared, as Windows did).
- Menu: no toolbar; "Create a Character" / "Load Character"; loading (through the
  Pickup Character window) turns them into Run "Name" / Unload Character and shows
  Exchange, Password and Delete. HelpLesson and Hall of Records look enabled.
- The MDI area is tiled with the stone picture kept on frmMain's picPalette.
- Toolbar: "You have a total of N Gold." and "You need N more experience for level L."
  at its right; numbers have thousands separators everywhere.
- Character window: the name in quotes; two rows of four equal tabs, the current tab's
  row in front and only its caption bold; "Nomad (1)", "You are Alone".
- Party: names and hits green, status "OK" black, option "None".
- Objects & Spells: forty numbered slots; the newest message is selected.
- Dungeon: "9,11,1 North [ 1 ]"; every button looks enabled; the AutoMap fills its
  window, walls in white on gray, the level in its caption.
- Labels with a border are sunken (VBCTL3D), THREED buttons have a black outline.
