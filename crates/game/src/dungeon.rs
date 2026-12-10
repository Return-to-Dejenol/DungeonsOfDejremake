//! The Dungeon window (frmDungeonMain): the small maze view, the monster box with its
//! group labels, the movement arrows, the action buttons, the trap box and timed rounds.

use std::time::Duration;

use web_time::Instant;

use ddj_rules::{
    Tuning,
    ai::{Act, Target},
    game::{self, Character, Life},
    magic,
    mdr::{GameData, Spell, Words, square},
    treasure,
};
use eframe::egui::{self, Color32, Key};

use crate::{App, Dialog, Screen, art, load, saves, win::{Desk, Ev, View}};

/// frmInteract's modes for a spell's target (fn16A0's last argument): SPELL, SPELLHEAL,
/// SPELLRAISE, COMP, LOCATE, FETCH.
const SPELL: u8 = 0;
const HEAL: u8 = 1;
const RAISE: u8 = 2;
const COMP: u8 = 3;
const LOCATE: u8 = 4;
const FETCH: u8 = 5;

/// The question a spell asks before it goes (mdrcharCastSpell), by its effect: binding
/// asks which companion; healing, curing, the buffs and resistances who (the whole-party
/// ones, 200+, none); raising whom of the dead; Locate and Fetch which character. Attack
/// spells ask nothing (fn1448).
fn asks(sp: &Spell) -> Option<u8> {
    if matches!(magic::when(sp), magic::When::War) {
        return None;
    }
    match sp.effect {
        150 | 40..=42 => Some(COMP),
        10 | 0 | 18 => Some(HEAL),
        1..=6 | 50..=60 => Some(SPELL),
        20..=25 => Some(RAISE),
        14 => Some(LOCATE),
        15 => Some(FETCH),
        _ => None,
    }
}

const DIGITS: [Key; 10] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9, Key::Num0];

impl App {
    pub(crate) fn dungeon(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, t: &Tuning) {
        const F: &str = "frmDungeonMain";
        let typing = ctx.egui_wants_keyboard_input() || self.dialog.is_some() || desk.focus.is_some();
        let key = |k: Key| !typing && ctx.input(|i| i.key_pressed(k));
        let shift = ctx.input(|i| i.modifiers.shift);
        let alt = ctx.input(|i| i.modifiers.alt);
        let mut keys = [Key::ArrowUp, Key::ArrowLeft, Key::ArrowRight, Key::ArrowDown, Key::T, Key::F, Key::D, Key::R, Key::Space, Key::O, Key::J].map(|k| key(k) && !alt);
        // D in a fight is Defend (fn14CB); out of one it drops (`keys`).
        keys[6] &= self.game.as_ref().is_some_and(|g| g.fight.is_some() && g.party[0].status.paralysis == 0);
        let mut ev = {
            let g = self.game.as_ref().unwrap();
            let p = g.pos();
            let flags = if p.floor > 0 { d.floors[p.floor - 1].square(p.x, p.y).flags } else { 0 };
            let mut v = View::default();
            // "Dungeon (Name)" while the party has more than one member (sub14E0).
            if g.party.len() > 1 {
                v.caption = Some(format!("{}{})", d.t(0x8053_a2cd), g.party[0].name));
            }
            // Everyone in the room, the dead after a "+" (mdrmazLookAround).
            let (mut here, mut dead) = self.room.map_or((0, 0), |r| (r.1, r.2));
            for m in &g.party {
                if m.alive() { here += 1 } else { dead += 1 }
            }
            // Lost, the original hides what is lost (mdrmazLookAround).
            let at = match g.lost {
                l if !l.pos => format!("{},{},{} ", p.x + 1, p.y + 1, p.floor),
                l if !l.level => format!("{}{}{}", d.t(0xa39b_f4c6), p.floor, d.t(0xfbd7_702c)),
                _ => d.t(0xd7df_fb94).to_string(),
            };
            let dir = if g.lost.dir { "?" } else { d.t(game::DIRECTIONS[p.facing as usize]) };
            let count = if dead > 0 { format!("{here}+{dead}") } else { here.to_string() };
            v.text("lblRoom", if g.lead().alive() { format!("{at}{dir} [ {count} ]") } else { d.t(0xb56e_2351).into() });
            // What just happened on the square, else its stairs or chute (sub0835's lines).
            let note = [(square::STAIRS_UP, 0xe21e_1250), (square::STAIRS_DOWN, 0x4228_c865), (square::CHUTE, 0x98e9_7440)].into_iter().find(|(b, _)| flags & b != 0).map_or("", |(_, w)| d.t(w));
            v.text("lblSquareInfo", if g.said[game::SQUARE].is_empty() { note } else { &g.said[game::SQUARE] });
            // The buffer buttons, loaded side by side at run time.
            let b0 = desk.rect(F, "cmdBuffer(0)");
            for i in 0..10u16 {
                if i > 0 {
                    v.clone_rect("cmdBuffer(0)", i, [b0[0] + b0[2] * i32::from(i), b0[1], b0[2], b0[3]]);
                }
                v.text(&format!("cmdBuffer({i})"), (i + 1).to_string());
            }
            // The container's trap as the party reads it, and the odds by the controlled
            // character's thieving (monShowChest): 1-3 signs, "*" at 45-55, then bullets.
            let chest = g.fight.as_ref().and_then(|f| f.chest.clone()).or(g.chest.clone());
            v.show("picTrap", chest.is_some()).show("lblTrap", chest.is_some()).show("lblDisarm", chest.is_some());
            if let Some(c) = &chest {
                let skill = f64::from(g.party[0].ability(d, 0)).round_ties_even().clamp(5.0, 98.0);
                let (sign, n) = match skill {
                    s if s > 44.0 && s < 56.0 => ("*", 1.0),
                    s if s < 45.0 => ("-", (5.0 - s / 15.0 - 0.5).floor()),
                    s => ("+", ((s - 50.0) / 15.0).floor()),
                };
                v.text("lblTrap", if c.magic_lock { d.t(0xcd46_ca10) } else { c.guess.name(d) }).text("lblDisarm", format!("{} {}", sign.repeat(n.clamp(1.0, 3.0) as usize), "\u{2022}".repeat(c.sure as usize)));
            }
            // The monster groups (monShowMonsters): a line a group in its own place, "1. 3
            // Zombies" for a monster that comes 2-12 at a time, else "1. Zombie"; the cursor
            // beside the targeted group shows the round's action (monShowCursor).
            if let Some(f) = &g.fight {
                v.show("picMonGroups", true);
                for gr in f.groups_from(0).into_iter().filter(|&gr| gr < 4) {
                    let (n, m) = (f.alive().filter(|&i| f.foes[i].group == gr).count(), f.front(gr).map_or(0, |i| f.foes[i].monster));
                    let k = format!("lblMonster({gr})");
                    let count = if (2..=12).contains(&d.monsters[m].w(32)) { format!(" {n}") } else { String::new() };
                    v.show(&k, true).text(&k, format!("{}.{count} {}", gr + 1, g.group_name(d, gr, n, 0)));
                    if f.peaceful {
                        v.fore(&k, Color32::from_rgb(0, 128, 0));
                    }
                }
                let aim = f.groups_from(self.aim).first().copied().unwrap_or(0).min(3);
                let (m, c) = (desk.rect(F, &format!("lblMonster({aim})")), desk.rect(F, "lblCurrentGroup"));
                let cursor = match f.order {
                    Some(Act::Fight(_)) => "+",
                    Some(Act::Defend) => "[",
                    Some(Act::Cast(..)) => ">",
                    _ => "\u{2022}",
                };
                v.show("lblCurrentGroup", true).text("lblCurrentGroup", cursor).rect("lblCurrentGroup", [m[0] - c[2], m[1], c[2], c[3]]);
            }
            v.show("lblCharacterHit", true).text("lblCharacterHit", g.said[game::CHAR_HIT].clone());
            v.show("lblMonsterHit", true).text("lblMonsterHit", g.said[game::MONSTER_HIT].clone());
            v.show("lblDead", g.lead().life != Life::Alive);
            let art_ref = self.art.as_ref();
            // "No StretchBlt": the view at its own 100 x 100, centred, not stretched.
            let native = self.opts.no_stretch;
            v.paint("picMaze2", move |p, r, s| {
                let r = if native { egui::Rect::from_center_size(r.center(), egui::vec2(100.0 * s, 100.0 * s)).intersect(r) } else { r };
                if p_floor_zero(g) {
                    p.rect_filled(r, 0.0, Color32::from_gray(128));
                } else {
                    art::dungeon_view(p, r, art_ref, d, g);
                }
            });
            v.paint("picMonsters", move |p, r, s| {
                art::monsters(p, r, s, art_ref, d, g);
                art::box_icons(p, r, s, art_ref, d, g);
            });
            v.swipe("picMaze2").swipe("picMonsters");
            desk.window(ctx, F, v, false)
        };
        // The phone shell's touch pad: the same buttons, finger-sized, and Defend and Run;
        // Defend reads Join while a group offers to join (the keyboard's J).
        let offer = desk.shell && self.game.as_ref().and_then(|g| g.fight.as_ref()).is_some_and(|f| f.offers.iter().any(|&o| o > 0));
        if desk.shell {
            let g = self.game.as_ref().unwrap();
            let fight = g.fight.is_some();
            let open = g.chest.is_some() && g.fight.as_ref().is_none_or(|f| f.chest.is_none()) || g.fight.as_ref().is_some_and(|f| f.chest.is_some());
            let mut v = View::default();
            v.enable("cmdAction(3)", open).enable("cmdDefend", fight).enable("cmdRun", fight);
            v.text("cmdDefend", if offer { "Join" } else { "Defend" }).text("cmdPause", if self.paused { "Go" } else { "Pause" });
            ev.clicked = desk.window(ctx, crate::stats::PAD, v, false).clicked.or(ev.clicked);
        }
        // Touch: a swipe across the maze steps (up), turns (left, right) or turns about (down).
        if let Some((_, dir)) = ev.swiped.take() {
            ev.clicked = Some(format!("cmdMove({})", [2, 1, 3, 0][usize::from(dir)]));
        }
        keys[if offer { 10 } else { 6 }] |= ev.click("cmdDefend");
        keys[7] |= ev.click("cmdRun");
        keys[8] |= ev.click("cmdPause");
        // A group line picks the target, as keys 1-4 do (lblMonster_Click); the room line
        // shows the Look tab (lblRoom_Click sends F2).
        if let Some(k) = ev.index("lblMonster") {
            self.set_aim(k as u8);
        }
        for (k, &dk) in DIGITS[..4].iter().enumerate() {
            if key(dk) && !shift && !alt {
                self.set_aim(k as u8);
            }
        }
        if ev.click("lblRoom") {
            desk.state("frmCharStat1", "tabStatTab").tab = 4;
            desk.active = Some("frmCharStat1".into());
        }
        let g = self.game.as_mut().unwrap();
        let before = (g.pos(), g.fight.is_some(), g.party.iter().map(|m| m.hp).sum::<i32>());
        match ev.index("cmdMove") {
            Some(0) => g.turn(d, 3),
            Some(1) => g.turn(d, 1),
            Some(2) => g.step(d, t),
            Some(3) => g.turn(d, 2),
            _ => {}
        }
        // The arrows; with Shift a turn then a step (fn14CB calls itself with Up).
        for (k, by) in [(1, 3), (2, 1), (3, 2)] {
            if keys[k] {
                g.turn(d, by);
                keys[0] |= shift;
            }
        }
        if keys[0] {
            g.step(d, t);
        }
        let on_up = g.pos().floor > 0 && d.floors[g.pos().floor - 1].square(g.pos().x, g.pos().y).flags & square::STAIRS_UP != 0;
        let aim = Target::Group(self.aim);
        match ev.index("cmdAction") {
            Some(0) => {
                if let Some(f) = g.fight.as_mut() {
                    f.order = Some(Act::Fight(aim));
                }
            }
            Some(1) => {
                desk.state("frmCharStat3", "tabItemTab").tab = 1;
                desk.active = Some("frmCharStat3".into());
            }
            Some(2) => g.take_stairs(d, t),
            Some(3) => {
                if let Some(c) = g.chest.clone() {
                    let (who, _) = treasure::disarm_chance(g, d, &c);
                    treasure::open(g, d, t, who);
                } else if let Some(f) = g.fight.as_mut().filter(|f| f.chest.is_some()) {
                    f.order = Some(Act::Open);
                }
            }
            Some(6) => {
                self.automap_open = true;
                desk.active = Some("frmAutoMap".into());
            }
            Some(7) if on_up && g.pos().floor == 1 => g.take_stairs(d, t),
            Some(7) => g.log.push("You must be on the stairs up on level 1 to exit.".into()),
            _ => {}
        }
        // Pickup and Drop: P picks up a body here, L puts down what is carried.
        match ev.index("cmdAction") {
            Some(4) => self.pick_or_pool(desk, d, false),
            Some(5) => {
                self.game.as_mut().unwrap().put_down(d);
                self.persist();
            }
            _ => {}
        }
        // A buffer (cmdBuffer_Click, or Shift with 1-0): its item is used, its spell cast
        // now, or in a fight made this round's action.
        let buffer = ev.index("cmdBuffer").map(usize::from).or_else(|| (shift && !alt).then(|| DIGITS.iter().position(|&k| key(k))).flatten());
        let g = self.game.as_mut().unwrap();
        if let Some(i) = buffer.filter(|_| g.pos().floor > 0) {
            match g.party[0].buffers.get(i).copied().flatten() {
                Some(game::Buf::Item(it)) if g.party[0].items.iter().any(|h| h.item == it) => magic::use_item(g, d, t, 0, it),
                Some(game::Buf::Spell(s)) => self.cast_spell(desk, d, t, 0, s),
                _ => {}
            }
        }
        let g = self.game.as_mut().unwrap();
        if keys[4] {
            g.take_stairs(d, t);
        }
        if keys[9]
            && g.fight.is_none()
            && let Some(c) = g.chest.clone()
        {
            let (who, _) = treasure::disarm_chance(g, d, &c);
            treasure::open(g, d, t, who);
        }
        if let Some(f) = g.fight.as_mut() {
            for (k, order) in [(keys[5], Act::Fight(aim)), (keys[6], Act::Defend), (keys[7], Act::Run), (keys[9], Act::Open)] {
                if k {
                    f.order = Some(order);
                }
            }
        }
        // J takes up a peaceful group's offer to join.
        if keys[10] {
            self.game.as_mut().unwrap().accept_offer(d);
        }
        if keys[8] {
            self.paused = !self.paused;
        }
        // Timed rounds: the first comes a full round after the fight starts; the cursor
        // starts on the first group.
        let g = self.game.as_mut().unwrap();
        if g.fight.is_some() != self.in_fight {
            self.in_fight = g.fight.is_some();
            self.last_round = Instant::now();
            self.aim = 0;
        }
        let round = Duration::from_secs_f64(t.combat.round_seconds);
        if self.in_fight && !self.paused && self.last_round.elapsed() >= round {
            g.round(d, t);
            self.last_round = Instant::now();
        }
        // The ailment timer (timAilment, 4 seconds) runs in the dungeon, fight or not.
        if self.paused || g.pos().floor == 0 {
            self.last_tick = Instant::now();
        } else if self.last_tick.elapsed() >= Duration::from_secs(4) {
            g.ailments(d);
            self.last_tick = Instant::now();
        }
        ctx.request_repaint_after(Duration::from_millis(if self.in_fight { 100 } else { 500 }));
        let after = (g.pos(), g.fight.is_some(), g.party.iter().map(|m| m.hp).sum::<i32>());
        let wiped = g.living().is_empty();
        if g.pos().floor == 0 || wiped {
            let dead = g.party.iter().any(|m| m.life != Life::Alive);
            if wiped {
                for m in &mut g.party {
                    m.pos = game::Pos::default();
                }
            }
            self.screen = Screen::Town;
            self.building = dead.then_some("frmCityMorgue");
        }
        // The original saves on changing level or area unless "No Autosave"; the remake
        // saves as things change, and leaves the dungeon's saves to town with it.
        if after != before || ev.clicked.is_some() {
            self.room = None;
            if !(self.opts.no_autosave && self.screen == Screen::Dungeon) {
                self.persist();
            }
        }
        self.count_room(d);
    }

    /// Who else is in the party's room, alive and dead, from the saves (mdrmazLookAround
    /// counts every character there); read again when the party moves.
    fn count_room(&mut self, d: &GameData) {
        let Some(g) = self.game.as_ref() else { return };
        let area = |q: game::Pos| (1..=d.floors.len()).contains(&q.floor).then(|| (q.floor, d.floors[q.floor - 1].square(q.x, q.y).area));
        let Some(key) = area(g.pos()) else { return };
        if self.room.is_some_and(|r| r.0 == key) {
            return;
        }
        let ours = |n: &String| g.party.iter().any(|m| &m.name == n || m.carrying.as_ref().is_some_and(|b| &b.name == n));
        let (mut alive, mut dead) = (0, 0);
        for c in game::saved(&saves()).iter().filter(|n| !ours(n)).filter_map(|n| load(n).ok()) {
            match c.life {
                Life::Alive if area(c.pos) == Some(key) => alive += 1,
                Life::Dead(q) if area(q) == Some(key) => dead += 1,
                _ => {}
            }
        }
        self.room = Some((key, alive, dead));
    }

    /// The keys fn14CB reads in every play window, city or dungeon: Alt with 1-9 shows
    /// member N, Alt+S puts the member shown in control, Alt+L asks it to leave, Alt+P
    /// pools the gold; A asks a character to join, S swaps two pack slots, N shows the
    /// next member, Z the resistance bar, G gives, C goes to the typed spell, E, U and I
    /// equip, use and tell about the item picked, D drops it (defends in a fight), P
    /// picks up a body, L puts it down, Shift with , and . turns the AutoMap a level.
    pub(crate) fn keys(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData) {
        // A text box loses the keys when another window comes to the front.
        if desk.focus.as_deref().is_some_and(|f| desk.active.as_deref().is_none_or(|a| !f.starts_with(&format!("{a}.")))) {
            desk.focus = None;
        }
        // Ctrl with a letter picks a tab (fn1589), not these.
        if ctx.egui_wants_keyboard_input() || self.dialog.is_some() || desk.focus.is_some() || ctx.input(|i| i.modifiers.command) {
            return;
        }
        let key = |k: Key| ctx.input(|i| i.key_pressed(k));
        let (shift, alt) = ctx.input(|i| (i.modifiers.shift, i.modifiers.alt));
        let Some(g) = self.game.as_mut() else { return };
        let (n, dungeon) = (g.party.len(), g.pos().floor > 0);
        let sel = self.sel.min(n - 1);
        let press = |k: &str| Some(("frmCharStat3", format!("cmdCommand({k})")));
        if alt {
            if let Some(k) = DIGITS[..9].iter().position(|&k| key(k)).filter(|&k| k < n) {
                self.sel = k;
            }
            if key(Key::S) {
                self.press = Some(("frmParty", "cmdCommand(0)".into()));
            }
            if key(Key::L) {
                self.press = Some(("frmParty", "cmdCommand(2)".into()));
            }
            if key(Key::P) {
                self.pick_or_pool(desk, d, true);
            }
            return;
        }
        if key(Key::A) {
            if n >= game::MAX_PARTY {
                g.log.push(d.t(0x37c2_52b8).into());
            } else {
                desk.st.retain(|k, _| !k.starts_with("frmInteract."));
                self.dialog = Some(Dialog::Recruit);
            }
        } else if key(Key::S) {
            desk.st.retain(|k, _| !k.starts_with("frmInteract."));
            self.dialog = Some(Dialog::Swap);
        } else if key(Key::N) && n > 1 {
            self.sel = (sel + 1) % n;
        } else if key(Key::Z) {
            self.res_bar = !self.res_bar;
        } else if key(Key::G) && g.party[sel].status.paralysis == 0 {
            if n == 1 {
                g.log.push(d.t(0xcff8_3abb).into());
            } else {
                desk.st.retain(|k, _| !k.starts_with("frmInteract."));
                self.dialog = Some(Dialog::Give(None, None));
            }
        } else if key(Key::C) && dungeon && g.party[sel].alive() {
            desk.state("frmCharStat3", "tabItemTab").tab = 1;
            desk.active = Some("frmCharStat3".into());
            desk.focus = Some("frmCharStat3.txtSpell".into());
        } else if key(Key::E) {
            self.press = press("0");
        } else if key(Key::U) && dungeon {
            self.press = press("1");
        } else if key(Key::I) && dungeon {
            self.press = press("3");
        } else if key(Key::D) && !(g.fight.is_some() && g.party[0].status.paralysis == 0) {
            self.press = press("2");
        } else if key(Key::P) {
            self.pick_or_pool(desk, d, false);
        } else if key(Key::L) {
            g.put_down(d);
            self.persist();
        } else if shift && dungeon && self.automap_open && (key(Key::Comma) || key(Key::Period)) && !g.lost.level {
            // As far down as the map goes (the AutoMap file's levels).
            let top = g.party[0].map.iter().rposition(|f| f.iter().any(|&v| v != 0)).map_or(1, |i| i + 1).max(g.pos().floor).min(d.floors.len());
            let floor = self.automap_floor.max(1);
            self.automap_floor = if key(Key::Comma) { floor.saturating_sub(1).max(1) } else { (floor + 1).min(top) };
        }
    }

    /// A key that stands for a window's button (`press`): its click, if it is for `form`.
    pub(crate) fn pressed(&mut self, form: &str, ev: &mut Ev) {
        if self.press.as_ref().is_some_and(|p| p.0 == form) {
            ev.clicked = self.press.take().map(|p| p.1);
        }
    }

    /// Keys 1-4 and the group lines: the group the controlled character targets, when it
    /// is alive (fn14CB, lblMonster_Click); a fight or spell order turns to it.
    fn set_aim(&mut self, k: u8) {
        let Some(f) = self.game.as_mut().and_then(|g| g.fight.as_mut()).filter(|f| f.front(k).is_some()) else { return };
        self.aim = k;
        f.order = match f.order {
            Some(Act::Fight(_)) => Some(Act::Fight(Target::Group(k))),
            Some(Act::Cast(s, Target::Group(_))) => Some(Act::Cast(s, Target::Group(k))),
            o => o,
        };
    }

    /// Whether a spell cast now would be the round's action instead: in a hostile fight,
    /// or a peaceful one with a spell for fighting (cmdBuffer_Click).
    fn as_order(&self, d: &GameData, s: usize) -> bool {
        self.game.as_ref().and_then(|g| g.fight.as_ref()).is_some_and(|f| !f.peaceful || !matches!(magic::when(&d.spells[s]), magic::When::Peace))
    }

    /// A spell the player casts for member `who` (Objects & Spells' Cast, a buffer): now,
    /// or in a fight the round's action. A spell for one member, companion or character
    /// asks for it first (mdrcharCastSpell's frmInteract questions) when it can go.
    pub(crate) fn cast_spell(&mut self, desk: &mut Desk, d: &GameData, t: &Tuning, who: usize, s: usize) {
        let order = self.as_order(d, s);
        let Some(g) = self.game.as_ref() else { return };
        if order && who != 0 {
            return self.say("Allies cast by their macros in combat.");
        }
        let sp = &d.spells[s];
        let ready = magic::refusal(g, sp).is_none() && (order || magic::castable(&g.party[who], d, t, s));
        let Some(mode) = asks(sp).filter(|_| ready) else {
            return self.cast_at(d, t, who, s, Target::Group(self.aim));
        };
        let me = &g.party[who];
        let ours = |n: &String| g.party.iter().any(|m| &m.name == n || m.carrying.as_ref().is_some_and(|b| &b.name == n));
        let others: Vec<String> = game::saved(&saves()).into_iter().filter(|n| *n != me.name && !ours(n)).collect();
        let here = |q: game::Pos| q.floor == me.pos.floor && q.floor > 0 && d.floors[q.floor - 1].square(q.x, q.y).area == d.floors[q.floor - 1].square(me.pos.x, me.pos.y).area;
        let names: Vec<String> = match mode {
            SPELL | HEAL => g.party.iter().map(|m| m.name.clone()).collect(),
            // The dead here: members, and out of a fight the bodies lying in this room.
            RAISE => g.party.iter().filter(|m| matches!(m.life, Life::Dead(_))).map(|m| m.name.clone()).chain(others.iter().filter(|n| g.fight.is_none() && load(n).is_ok_and(|c| matches!(c.life, Life::Dead(q) if here(q)))).cloned()).collect(),
            LOCATE => game::saved(&saves()).into_iter().filter(|n| *n != me.name).collect(),
            // Bodies in rock on this floor.
            FETCH => others.into_iter().filter(|n| load(n).is_ok_and(|c| c.rocked && matches!(c.life, Life::Dead(q) if q.floor == me.pos.floor))).collect(),
            _ => Vec::new(),
        };
        desk.st.retain(|k, _| !k.starts_with("frmInteract."));
        self.dialog = Some(Dialog::CastOn(who, s, mode, names));
    }

    /// Casts now, or makes it the controlled character's action in a fight.
    fn cast_at(&mut self, d: &GameData, t: &Tuning, who: usize, s: usize, target: Target) {
        let order = self.as_order(d, s);
        let Some(g) = self.game.as_mut() else { return };
        match g.fight.as_mut().filter(|_| order) {
            Some(f) => {
                f.order = Some(Act::Cast(s, target));
                self.say(format!("You will cast {} next round.", d.spells[s].name));
            }
            None => magic::cast(g, d, t, who, s, target),
        }
        self.persist();
    }

    /// `Cast "Name"`: "Cast on Who?" (a list of members; buttons 1-4 for the companions
    /// a heal or raise may reach), "Cast on Which Companion?" (the bound ones), "Locate
    /// Who?" and "Fetch Who?" (saved characters), with frmInteract's empty-list lines.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn cast_on(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, t: &Tuning, who: usize, s: usize, mode: u8, names: &[String]) -> bool {
        const F: &str = "frmInteract";
        let Some(g) = self.game.as_ref() else { return true };
        let Some(me) = g.party.get(who) else { return true };
        let mut v = View::default();
        v.caption = Some(format!("{}\"{}\"", d.t(0xec79_0eca), d.spells[s].name));
        v.text("lblQuestion", d.t(match mode {
            COMP => 0xf08b_fbb1,
            LOCATE => 0x2cbc_9028,
            FETCH => 0x1d7f_a61c,
            _ => 0xf0c4_b19c,
        }));
        // The companion buttons, right to left from the first's place (Form_Load).
        let b = desk.rect(F, "cmdCompanion(0)");
        let mut any = false;
        for k in 0..4u16 {
            let c = me.companions.get(usize::from(k));
            let on = match mode {
                HEAL => c.is_some(),
                RAISE => c.is_some_and(|c| c.hp <= 0),
                COMP => c.is_some_and(|c| c.hp > 0 && c.bind != 0),
                _ => false,
            };
            any |= on;
            let (key, r) = (format!("cmdCompanion({k})"), [b[0] - b[2] * (3 - i32::from(k)), b[1], b[2], b[3]]);
            if k == 0 { v.rect(&key, r) } else { v.clone_rect("cmdCompanion(0)", k, r) };
            v.text(&key, format!("&{}", k + 1)).show(&key, on);
        }
        if mode == COMP {
            v.show("cmbCharacter", false).show("txtQuestion", !any);
            if !any {
                v.text("txtQuestion", d.t(0xbbd9_4365)).enable("txtQuestion", false).enable("cmdOK", false);
            }
        } else {
            v.show("txtQuestion", false).show("cmbCharacter", true);
            if names.is_empty() {
                let none = match mode {
                    HEAL => 0xfec5_a0c1,
                    RAISE => 0x9f60_30cb,
                    _ => 0xc94c_0dfb,
                };
                desk.state(F, "cmbCharacter").sel = Some(0);
                v.items("cmbCharacter", vec![d.t(none).into()]).enable("cmbCharacter", false).enable("cmdOK", mode == RAISE && any);
            } else {
                v.items("cmbCharacter", names.to_vec());
            }
        }
        let ev = desk.window(ctx, F, v, true);
        let named = ev.click("cmdOK").then(|| desk.state(F, "cmbCharacter").sel.and_then(|i| names.get(i)).cloned()).flatten();
        let done = ev.click("cmdOK") || ev.click("cmdCancel") || ev.closed;
        if let Some(k) = ev.index("cmdCompanion") {
            if mode == HEAL && me.companions.get(usize::from(k)).is_some_and(|c| c.hp <= 0) {
                self.say(d.t(0x8740_16c6));
            } else {
                self.cast_at(d, t, who, s, Target::Companion(k as u8));
            }
            return true;
        }
        let Some(n) = named else { return done };
        let member = g.party.iter().position(|m| m.name == n);
        match (mode, member) {
            (LOCATE | FETCH, _) => {
                let mut c = member.is_none().then(|| load(&n).ok()).flatten();
                let at = |c: &Character| if let Life::Dead(p) = c.life { p } else { c.pos };
                let Some(pos) = member.map(|j| at(&g.party[j])).or(c.as_ref().map(at)) else { return true };
                let g = self.game.as_mut().unwrap();
                if let (Some(to), Some(mut c)) = (magic::seek(g, d, t, who, s, (&n, pos)), c.take()) {
                    c.pos = to;
                    if let Life::Dead(_) = c.life {
                        c.life = Life::Dead(to);
                    }
                    g.dropped.push(c);
                }
                self.persist();
            }
            (_, Some(j)) => self.cast_at(d, t, who, s, Target::Member(j as u8)),
            // A body lying here, raised where it lies.
            (_, None) => {
                let Ok(mut body) = load(&n) else { return true };
                // Raised where it lies (a wiped party's files keep that only in Dead).
                if let Life::Dead(p) = body.life {
                    body.pos = p;
                }
                let g = self.game.as_mut().unwrap();
                g.party.push(body);
                magic::cast(g, d, t, who, s, Target::Member((g.party.len() - 1) as u8));
                let body: Character = g.party.pop().unwrap();
                g.dropped.push(body);
                self.persist();
            }
        }
        true
    }

    /// "Swap Items" (fn14CB, S): two pack slots typed "12,17", 2-40, change places; past
    /// the last item (the remake's pack closes up) is the last.
    pub(crate) fn swap_items(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData) -> bool {
        const F: &str = "frmInteract";
        let mut v = View::default();
        v.caption = Some(d.t(0x2f44_5096).into());
        v.text("lblQuestion", format!("{}\n{}", d.t(0xa52c_d4ec), d.t(0x3d47_e583)));
        let ev = desk.window(ctx, F, v, true);
        if !(ev.click("cmdOK") || ctx.input(|i| i.key_pressed(Key::Enter))) {
            return ev.click("cmdCancel") || ev.closed;
        }
        let typed = std::mem::take(&mut desk.state(F, "txtQuestion").text);
        let slots: Vec<usize> = typed.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        let Some(g) = self.game.as_mut() else { return true };
        let sel = self.sel.min(g.party.len() - 1);
        if let [a, b] = slots[..]
            && typed.len() <= 5
            && (2..=40).contains(&a)
            && (2..=40).contains(&b)
        {
            let items = &mut g.party[sel].items;
            let last = items.len().saturating_sub(1);
            if last > 0 {
                items.swap((a - 1).min(last), (b - 1).min(last));
            }
            g.log.push(d.t(0xec18_2ffb).into());
            self.persist();
        }
        true
    }
}

fn p_floor_zero(g: &game::Game) -> bool {
    g.pos().floor == 0
}
