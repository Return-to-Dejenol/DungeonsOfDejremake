//! Monsters' side of combat as MORDOR.EXE runs it: peaceful and hostile groups, the
//! group's attacks and special attacks (poison, breath, theft...), monster spells, and
//! companions won by charming or bought in Holding & Confinement.

use serde::{Deserialize, Serialize};

use crate::{
    Tuning,
    combat::{size_term, swing},
    game::{CHA, CON, Character, DEX, Game, MONSTER_HIT, THIEVING, WIS},
    mdr::{GameData, Monster, Words, square},
};

/// A monster fighting for the party.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Companion {
    /// Index into `GameData::monsters`.
    pub monster: usize,
    pub hp: i32,
    pub max_hp: i32,
    /// The original's binding level: bought ones 5 + level found, charmed ones the
    /// spell's level, raised by the bindsmen (12) and bind spells; 100 bound for life;
    /// below 0 joined of its own will.
    #[serde(default)]
    pub bind: i16,
    /// How unknown it is (fn121C): 0 known, 1-3 needing that many identifications.
    #[serde(default)]
    pub id: u8,
    /// Its alignment when Confinement realigned it (0 good, 1 neutral, 2 evil); else
    /// its monster's (w31).
    #[serde(default)]
    pub align: Option<i16>,
    /// The name it was given (COMPNAME, 15 characters); blank for none.
    #[serde(default)]
    pub name: String,
}

impl Companion {
    pub fn alignment(&self, d: &GameData) -> i16 {
        self.align.unwrap_or(d.monsters[self.monster].w(31))
    }
}

/// How well member c knows a monster it charms (fn121C): its ID skill against
/// CInt((30 + level found) x ln((power + 5) / 10 + 1)); 0 within it, 1 short, 2 by 5,
/// 3 by 15.
pub fn companion_id(c: &Character, d: &GameData, m: usize) -> u8 {
    id_level(c, d, m, false)
}

/// fn121C: a sighting recorded in the Library (its last argument False) makes the
/// monster CInt(1.5 x) as hard to know.
pub fn id_level(c: &Character, d: &GameData, m: usize, sighting: bool) -> u8 {
    let mon = &d.monsters[m];
    let hard = ((30.0 + f64::from(mon.level)) * ((f64::from(mon.power_level) + 5.0) / 10.0 + 1.0).ln()).round_ties_even();
    let x = crate::treasure::id_skill(c, d) - if sighting { (hard * 1.5).round_ties_even() } else { hard };
    match x {
        x if x >= 0.0 => 0,
        x if x > -5.0 => 1,
        x if x > -15.0 => 2,
        _ => 3,
    }
}

pub const MAX_COMPANIONS: usize = 4;

const POISON: u16 = 1;
const DISEASE: u16 = 2;
const PARALYZE: u16 = 4;
const FIRE_BREATH: u16 = 8;
const COLD_BREATH: u16 = 16;
const ACID: u16 = 32;
const ELECTROCUTE: u16 = 64;
const DRAIN: u16 = 128;
const STONE: u16 = 256;
const AGE: u16 = 512;
const CRITICAL: u16 = 1024;
const BACKSTAB: u16 = 2048;
const DESTROY: u16 = 4096;
const STEAL: u16 = 8192;
const SEES_INVISIBLE: i16 = 1;

// Resistance slots, in the race order.
const FIRE: usize = 0;
const COLD: usize = 1;
const ELECTRIC: usize = 2;
const DISEASE_RES: usize = 4;
const POISON_RES: usize = 5;
const STONE_RES: usize = 7;
const PARALYSIS_RES: usize = 8;
const DRAIN_RES: usize = 9;
const ACID_RES: usize = 10;

/// Resistance in percent for slot `r` (sub0894): the race's, 90 from an item and 95 from
/// a spell that grants it, the highest counting (the original lets an item's 90 replace
/// a higher race value).
pub fn resist(c: &Character, d: &GameData, slot: usize) -> i32 {
    let race = i32::from(d.races[c.race].resist.get(slot).copied().unwrap_or(0));
    let item = c.items.iter().any(|h| h.equipped && crate::magic::kin(h, c.alignment) == 0 && d.items[h.item].long(24) >> slot & 1 != 0);
    let spell = c.buffs.resist & (1 << slot) != 0;
    race.max(if item { 90 } else { 0 }).max(if spell { 95 } else { 0 })
}

/// Whether a new group is peaceful: a good group meeting a good leader, or a neutral
/// group 40% of the time (MORDOR.EXE).
pub fn peaceful(g: &mut Game, d: &GameData, m: usize) -> bool {
    match d.monsters[m].w(31) {
        0 => g.party[0].alignment == 0,
        1 => g.party[0].chance(0.4),
        _ => false,
    }
}

/// Each round a peaceful group may turn: a chance by the two alignments, less
/// 7.5 x ln CHA of the leader.
pub(crate) fn turn_hostile(g: &mut Game, d: &GameData) {
    let Some(f) = g.fight.as_ref().filter(|f| f.peaceful) else {
        return;
    };
    // A group with an open offer to join never turns (sub155A).
    let Some(m) = f.alive().next().map(|fi| f.foes[fi].monster).filter(|_| f.offers.iter().all(|&o| o == 0)) else {
        return;
    };
    let base = match (d.monsters[m].w(31), g.party[0].alignment) {
        (0, 1) => 15,
        (0, 2) => 100,
        (0, _) => 0,
        (1, 1) => 15,
        (1, _) => 25,
        (_, 2) => 25,
        _ => 35,
    };
    let chance = base - (7.5 * f64::from(g.party[0].stats[CHA].max(1)).ln()).round_ties_even() as i32;
    if g.party[0].d100() < chance {
        g.provoke();
    }
}

/// The odds of breath, acid and electrocution: 50%, or 80% (90% for acid and shocks)
/// against a target above 1.25 x the monster's level, 20% (10%) below 0.75 x.
fn odds(level: u32, mlevel: i16, high: i32) -> i32 {
    let (l, m) = (f64::from(level), f64::from(mlevel));
    if l > 1.25 * m {
        high
    } else if l < 0.75 * m {
        100 - high
    } else {
        50
    }
}

/// Breath, acid and electric damage, N-based (MORDOR.EXE): N grows with the monster's
/// level and shrinks with the target's.
fn element_hit(c: &mut Character, x: f64, level: f64, per: f64, quarter: bool) -> i32 {
    let n = (((x.max(1.0)).ln() + x / 15.0) / 1.08f64.ln() - level / per + 1.0).floor().max(0.0);
    let bonus = if quarter { n / 4.0 } else { n / 2.0 };
    (((c.rnd() * n + 1.0) / 2.0).floor() + bonus) as i32
}

/// The target member for a group's round: 100/50/25/12/6 by party position.
pub(crate) fn target(g: &mut Game) -> Option<usize> {
    let living: Vec<usize> = g.living().into_iter().filter(|&j| !g.party[j].status.stoned).collect();
    let weights: Vec<u32> = (0..living.len()).map(|k| 100 >> k.min(6)).collect();
    let mut r = g.party[0].roll(weights.iter().sum::<u32>().max(1));
    for (k, w) in weights.iter().enumerate() {
        if r < *w {
            return Some(living[k]);
        }
        r -= w;
    }
    living.first().copied()
}

/// The group's round: breath or acid first, then up to five of its members attack one
/// character (or its companions), then the special attacks of those that hit.
pub fn attack(g: &mut Game, d: &GameData, t: &Tuning, group: u8, at: Option<usize>) {
    let Some(f) = g.fight.as_ref() else { return };
    let awake: Vec<usize> = f.alive().filter(|&fi| f.foes[fi].group == group).take(5).collect();
    let Some(&first) = awake.first() else { return };
    let m = f.foes[first].monster;
    let mon = &d.monsters[m];
    let opener = f.opening.map(|(j, _)| j);
    // A group passing for another monster isn't recorded in the Library (sub06FE).
    let rec = f.shown.get(usize::from(group)).is_none_or(|s| s.as_m == m).then_some(m);
    let defending = f.defending.clone();
    let Some(j) = at.or_else(|| target(g)) else { return };
    let (one, many) = (g.group_name(d, group, 1, j), g.group_name(d, group, awake.len(), j));
    let (lcur, top) = (g.party[j].level(), *g.party[j].levels.iter().max().unwrap_or(&1));
    if mon.specials & (FIRE_BREATH | COLD_BREATH) != 0 && g.party[j].d100() <= odds(top, mon.power_level, 80) {
        let (slot, kind) = if mon.specials & FIRE_BREATH != 0 { (FIRE, "fire") } else { (COLD, "frost") };
        let ml = f64::from(mon.power_level);
        let x = (ml * (ml + 1.0).ln()).round_ties_even();
        let dmg = (f64::from(element_hit(&mut g.party[j], x, f64::from(lcur), 20.0, true)) * 0.7 / 2.0).round_ties_even() as i32;
        // The target's companions take it first, each less half its resistance, and what
        // is left carries on to the next and to the member (sub0E85).
        let mut dmg = dmg;
        for k in (0..g.party[j].companions.len()).filter(|&k| g.party[j].companions[k].hp > 0).collect::<Vec<_>>() {
            dmg = reduce(dmg, i32::from(d.monsters[g.party[j].companions[k].monster].resist[slot]));
            companion_hurt(g, d, j, k, dmg);
        }
        let dmg = reduce(dmg, resist(&g.party[j], d, slot));
        if dmg > 0 {
            g.sound(28, Some(j));
        }
        struck(g, j, format!("{} {dmg}!", d.t(0xa542_e4fe)), format!("The {one} breathes {kind}!"));
        let at = g.log.len();
        if hurt(g, d, j, dmg) {
            return killed(g, d, j, &one, [0x5aa0_d43c, 0xa36b_ecb9], at, rec);
        }
    }
    if mon.specials & ACID != 0 && g.party[j].d100() <= odds(lcur, mon.power_level, 90) {
        let dmg = (f64::from(element_hit(&mut g.party[j], f64::from(mon.power_level) + 1.0, f64::from(lcur), 10.0, false)) * 0.7).round_ties_even() as i32;
        let dmg = reduce(dmg, resist(&g.party[j], d, ACID_RES));
        let name = g.party[j].name.clone();
        if dmg > 0 {
            g.sound(50, Some(j));
        }
        struck(g, j, format!("{} {dmg}!", d.t(0xbe84_f489)), format!("The {one}'s acid burns {name} for {dmg}!"));
        let at = g.log.len();
        if hurt(g, d, j, dmg) {
            return killed(g, d, j, &one, [0x8820_ae91, 0x719d_9180], at, rec);
        }
    }
    // Whether the member was swung at, and the knacks (1 critical, 2 backstab).
    let (mut total, mut last_hit, mut bruised, mut swung, mut knacks) = (0, false, Vec::new(), false, 0);
    for _ in &awake {
        if g.fight.is_none() || !g.party[j].alive() {
            return;
        }
        if mon.spells != 0 && monster_spell(g, d, m, j, &one) {
            return;
        }
        let comps: Vec<usize> = (0..g.party[j].companions.len()).filter(|&k| g.party[j].companions[k].hp > 0).collect();
        if !comps.is_empty() && g.party[j].d100() >= 100 / (comps.len() as i32 + 1) {
            let k = comps[g.party[j].roll(comps.len() as u32) as usize];
            last_hit = hit_companion(g, d, m, j, k);
            if last_hit {
                bruised.push(k);
            }
            continue;
        }
        let c = &g.party[j];
        let mut mult = f64::from(mon.single(46));
        if mult <= 0.0 {
            mult = 1.0;
        }
        if opener == Some(j) {
            mult += 0.75;
        }
        let (_, mut def) = c.att_def(d, t);
        if defending.get(j).copied().unwrap_or(false) {
            def += def / 2;
        }
        let k = knack_bonus(g, mon, lcur, 2.0);
        (swung, knacks) = (true, knacks | usize::from(k >= 2.0) | usize::from(k == 1.0 || k == 3.0) << 1);
        mult += k;
        mult -= size_term(d, &g.party[j], m);
        // An unseen target: -0.5 unless the monster sees invisible (sub0E85).
        if g.party[j].unseen(d) && mon.flags & SEES_INVISIBLE == 0 {
            mult -= 0.5;
        }
        let dmg = swing(&mut g.party[j], i32::from(mon.attack), def, f64::from(mon.power_level), i32::from(mon.stats[0]), mult);
        last_hit = dmg > 0;
        total += dmg;
    }
    let name = g.party[j].name.clone();
    // The group's cry, then a wound's knack and its own sounds (sub0E85).
    if let Some(n) = cry(d, m).filter(|_| swung) {
        g.sound(n, Some(j));
    }
    if total > 0 {
        if knacks > 0 {
            g.sound([71, 70, 55][knacks - 1], Some(j));
        }
        ouch(g, d, m, j);
        // MONSMOD: "2 Zombies hit for 13!"
        let you = format!("{} {many}{} {total}!", awake.len(), d.t(0x0354_4daf));
        struck(g, j, you, format!("The {many} hit {name} for {total}."));
        let at = g.log.len();
        if hurt(g, d, j, total) {
            return killed(g, d, j, &one, [0xe5d9_a378, 0xf5fc_efbb], at, rec);
        }
        // Stoning comes first; a member turned to stone takes nothing else (sub0E85).
        if mon.specials & STONE != 0 {
            stone(g, d, m, j, &one, rec);
        }
        if last_hit && !g.party[j].status.stoned {
            specials(g, d, m, j);
        }
    } else {
        let you = d.t(if awake.len() > 1 { 0xe339_1a5f } else { 0x2f02_d448 }).into();
        struck(g, j, you, format!("The {many} miss {name}."));
    }
    // Companions that were hit can be electrocuted and stoned too (sub0E85).
    bruised.dedup();
    for k in bruised {
        let Some(cm) = g.party[j].companions.get(k).filter(|c| c.hp > 0).map(|c| &d.monsters[c.monster]) else { continue };
        if mon.specials & ELECTROCUTE != 0 && g.party[j].d100() <= odds(cm.power_level.max(0) as u32, mon.power_level, 90) {
            let dmg = (f64::from(element_hit(&mut g.party[j], f64::from(mon.power_level) + 1.0, f64::from(cm.power_level), 10.0, false)) * 0.7).round_ties_even() as i32;
            companion_hurt(g, d, j, k, reduce(dmg, i32::from(cm.resist[ELECTRIC])));
        }
        let v = f64::from(cm.stats[3].max(1));
        let save = (v * v.ln() / 2.5f64.ln() - f64::from(mon.level)).min(95.0);
        if mon.specials & STONE != 0 && g.party[j].d100() > i32::from(cm.resist[STONE_RES]) && f64::from(g.party[j].d100()) > save {
            g.sound(51, Some(j));
            let hp = g.party[j].companions[k].hp;
            companion_hurt(g, d, j, k, hp);
        }
    }
    if mon.specials & ELECTROCUTE != 0 && total > 0 && g.party[j].alive() && g.party[j].d100() <= odds(lcur, mon.power_level, 90) {
        let dmg = (f64::from(element_hit(&mut g.party[j], f64::from(mon.power_level) + 1.0, f64::from(lcur), 10.0, false)) * 0.7).round_ties_even() as i32;
        let dmg = reduce(dmg, resist(&g.party[j], d, ELECTRIC));
        g.sound(33, Some(j));
        struck(g, j, format!("{} {dmg}!", d.t(0xb9b9_e791)), format!("{name} is electrocuted for {dmg}!"));
        let at = g.log.len();
        if hurt(g, d, j, dmg) {
            return killed(g, d, j, &one, [0xd1fc_f90f, 0x0bc6_8c42], at, rec);
        }
    }
    if g.party[j].alive() {
        thieves(g, d, m, j, total, &one);
    }
    g.help_cry(d, j);
}

/// A monster's critical hit (+`crit`: 2, or 4 for a companion) and backstab (+1) to its
/// multiplier (MORDOR.EXE).
fn knack_bonus(g: &mut Game, mon: &Monster, lcur: u32, crit: f64) -> f64 {
    let (ml, lv, l) = (f64::from(mon.power_level), f64::from(mon.level), f64::from(lcur));
    let c = &mut g.party[0];
    let mut mult = 0.0;
    let chance = |div: f64| (ml / div + 1.0).ln() * 100.0 * (lv + 1.0).ln() - (l / 999.0 + 1.0).ln() * 100.0;
    if mon.specials & CRITICAL != 0 && f64::from(c.d100()) <= chance(650.0).clamp(2.0, 50.0) {
        mult += crit;
    }
    if mon.specials & BACKSTAB != 0 && f64::from(c.d100()) <= chance(500.0).clamp(4.0, 75.0) {
        mult += 1.0;
    }
    mult
}

/// Takes half the resistance off: `dmg x (1 - res / 200)`.
fn reduce(dmg: i32, res: i32) -> i32 {
    (f64::from(dmg) * (1.0 - f64::from(res.clamp(0, 100)) / 200.0)) as i32
}

/// Monster m's own sound by its type (sub0D35); Asmodeus has his.
fn cry(d: &GameData, m: usize) -> Option<u8> {
    let mon = &d.monsters[m];
    if mon.id == 277 {
        return Some(68);
    }
    let n = match mon.kind {
        0 | 14 => 15,
        1 | 4 => 14,
        2 => 57,
        3 => 17,
        5 => 18,
        6 => 58,
        7 if mon.picture == 18 => 59,
        7 => 16,
        8 => 13,
        9..=13 => 10 + mon.kind as u8,
        15 | 16 => 9 + mon.kind as u8,
        17 => 69,
        _ => return None,
    };
    Some(n)
}

/// Monster m's death sound by its type (sub0CB7).
pub(crate) fn death_cry(d: &GameData, m: usize) -> u8 {
    let mon = &d.monsters[m];
    match mon.kind {
        0 | 14 | 15 | 16 => 31,
        2 | 6 | 11 => 30,
        3 | 7 | 12 | 13 if mon.picture == 18 => 60,
        3 | 7 | 12 | 13 => 32,
        8 => 54,
        9 => 64,
        _ => 3,
    }
}

/// Member j wounded by monster m (sub0E99): some types rip first.
fn ouch(g: &mut Game, d: &GameData, m: usize, j: usize) {
    if matches!(d.monsters[m].kind, 2 | 3 | 4 | 7) {
        g.sound(55, Some(j));
    }
    g.sound(35, Some(j));
}

fn hurt(g: &mut Game, d: &GameData, j: usize, dmg: i32) -> bool {
    dmg > 0 && g.hurt(d, j, dmg)
}

/// What hit member j: the original's "You" words in the controlled character's
/// lblMonsterHit, and the member's own line in Messages.
fn struck(g: &mut Game, j: usize, you: String, line: String) {
    if j == 0 {
        g.said[MONSTER_HIT] = you;
    }
    g.say(line);
}

/// Member j was killed by monster m: the original's words, "You" and named, in
/// Messages at `at`, before the death's own lines; the Library counts the death of
/// monster `rec` (sub06FE).
fn killed(g: &mut Game, d: &GameData, j: usize, mon: &str, words: [u32; 2], at: usize, rec: Option<usize>) {
    if let Some(m) = rec {
        g.record_monster(d, m, Some(j), None, None, true);
    }
    let named = format!("{}{}{mon}.", g.quoted(j), d.t(words[1]));
    g.tell(j, MONSTER_HIT, format!("{}{mon}.", d.t(words[0])), Some(named));
    if let Some(line) = g.log.pop() {
        g.log.insert(at.min(g.log.len()), line);
    }
}

/// A monster's name for `n` of them, by MORDOR.EXE's rules (fn0E23): "Dwarves",
/// "Men", "Harpies"; an invisible one is an "Unseen Monster" to those who can't see it.
pub fn plural(d: &GameData, m: usize, n: usize, see: bool) -> String {
    plural_as(d, m, crate::combat::Shown { as_m: m, typed: false }, n, see)
}

/// Monster m's name as its group looks: the monster it passes for, or its type's name
/// while only that is known (fn0E23).
pub fn plural_as(d: &GameData, m: usize, shown: crate::combat::Shown, n: usize, see: bool) -> String {
    let mon = &d.monsters[m];
    if mon.flags & 2 != 0 && !see {
        return d.t(if n > 1 { 0xc6ce_40d0 } else { 0xb6d8_7d83 }).into();
    }
    let name = if shown.typed { d.monster_types.get(mon.kind as usize).cloned().unwrap_or_default() } else { d.monsters[shown.as_m].name.clone() };
    let s = name.as_str();
    let cut = |k: usize, add: &str| format!("{}{add}", &s[..s.len() - k]);
    let end = |e: &str| s.ends_with(e);
    if n <= 1 || ["sae", "lex", "ish", "asu", "shi", "toa", "ngi", "ubi", "kul", "yr", "ee"].iter().any(|e| end(e)) {
        return s.into();
    }
    match () {
        _ if end("man") => cut(3, "men"),
        _ if end("bus") || end("gus") || end("eet") => cut(2, "i"),
        _ if end("ry") || end("py") || end("mmy") => cut(1, "ies"),
        _ if end("Leech") => cut(0, "es"),
        _ if end("sus") => cut(1, "mi"),
        _ if end("ief") || end("arf") || end("Elf") || end("olf") => cut(1, "ves"),
        _ if end("s") => s.into(),
        _ => cut(0, "s"),
    }
}


/// One attacker against companion `k` of member `j`; true on a hit.
fn hit_companion(g: &mut Game, d: &GameData, m: usize, j: usize, k: usize) -> bool {
    let mon = &d.monsters[m];
    let comp = &d.monsters[g.party[j].companions[k].monster];
    // As against the member: critical and backstab, and the size gap (sub0E85).
    let mult = f64::from(mon.single(46)).max(1.0) + knack_bonus(g, mon, comp.power_level.max(0) as u32, 2.0) - f64::from(comp.w(64) - mon.w(64)) / 10.0;
    let dmg = swing(&mut g.party[j], i32::from(mon.attack), i32::from(comp.defense), f64::from(mon.power_level), i32::from(mon.stats[0]), mult);
    if dmg == 0 {
        return false;
    }
    companion_hurt(g, d, j, k, dmg);
    true
}

/// Damage to member j's companion k; a dead one is carried until raised, as below.
pub(crate) fn companion_hurt(g: &mut Game, d: &GameData, j: usize, k: usize, dmg: i32) {
    let c = &mut g.party[j].companions[k];
    if c.hp <= 0 || dmg <= 0 {
        return;
    }
    c.hp = (c.hp - dmg).max(0);
    if c.hp == 0 {
        let m = c.monster;
        g.sound(death_cry(d, m), Some(j));
        g.say(format!("The {} dies.", d.monsters[m].name));
        carry_companion(g, d, j, k);
    }
}

/// Member j's companion k has died (mdrcharGetCarry): a character carries one dead
/// companion, the one with the most hits, unless it is more than one size above its
/// race (then that one is lost), and none while it carries a character. The other dead
/// companions are left behind.
fn carry_companion(g: &mut Game, d: &GameData, j: usize, k: usize) {
    let quoted = |c: &Companion| format!("\"{}\"", d.monsters[c.monster].name);
    let (name, me) = (g.party[j].name.clone(), j == 0);
    let m = &g.party[j];
    let old = (0..m.companions.len()).find(|&i| i != k && m.companions[i].hp <= 0);
    let mut keep = old;
    let mut said = Vec::new();
    if m.carrying.is_none() {
        // The first with the most hits, in slot order.
        let (a, b) = old.map_or((k, k), |o| (o.min(k), o.max(k)));
        let best = if m.companions[b].max_hp > m.companions[a].max_hp { b } else { a };
        let c = &m.companions[best];
        if Some(best) != old {
            let fits = d.monsters[c.monster].w(64) - d.races[m.race].w(28) <= 1;
            if fits {
                if let Some(o) = old {
                    said.push(format!("\"{name}\"{}{}{}{}{}", d.t(0x9bff_c309), quoted(&m.companions[o]), d.t(0x32d2_eb37), quoted(c), d.t(0x2b0c_98f1)));
                }
                said.push(if me { format!("{}{}.", d.t(0xbfee_e101), quoted(c)) } else { format!("{name}{}{}.", d.t(0x911b_02b5), quoted(c)) });
                keep = Some(best);
            } else {
                said.push(if me { format!("{}{}", quoted(c), d.t(0xb7fd_2638)) } else { format!("{name}{}{}{}", d.t(0x89d0_00f1), quoted(c), d.t(0xb7fd_2638)) });
            }
        }
    }
    let mut i = 0;
    g.party[j].companions.retain(|c| {
        i += 1;
        c.hp > 0 || Some(i - 1) == keep
    });
    for s in said {
        g.say(s);
    }
}

/// Poison, disease, paralysis, aging and draining, after a hit that hurt (MORDOR.EXE's
/// rolls against resistance and CON).
fn specials(g: &mut Game, d: &GameData, m: usize, j: usize) {
    let mon = &d.monsters[m];
    let (w7, w37) = (mon.level.max(1), mon.power_level);
    let name = g.quoted(j);
    let con = f64::from(g.party[j].stat(d, CON));
    let body = (con * 2.5 - 2.0 * f64::from(w7)) as i32;
    let c = &mut g.party[j];
    // What to tell, in order: the label words, and Messages' line (None: the label only).
    let (mut said, mut sounds) = (Vec::new(), Vec::new());
    if mon.specials & AGE != 0 && c.d100() > body {
        sounds.push(52);
        let years = (f64::from(w37) / 50.0).round_ties_even().clamp(1.0, 5.0) as u32;
        let days = (c.roll(1825) + 1).min(years * 365);
        c.age_days += days;
        said.push((0x6b21_9f83, Some(Some(format!("{name}{}", d.t(0x45d2_509c))))));
    }
    if mon.specials & DRAIN != 0 {
        for _ in 0..(c.rnd() * (f64::from(w7) / 2.0 + 0.5)) as u32 + 1 {
            if c.d100() > resist(c, d, DRAIN_RES) && c.d100() > body {
                // The original never drains STR; here every stat can go.
                match c.roll(7) as usize {
                    6 => c.max_hp = (c.max_hp - 2).max(*c.levels.iter().max().unwrap_or(&1) as i32),
                    s if c.stats[s] > d.races[c.race].stat_min[s] => c.stats[s] -= 1,
                    _ => {}
                }
                said.push((0x278b_8452, Some(Some(format!("{name}{}", d.t(0x7d56_1ded))))));
            }
        }
        if said.iter().any(|s| s.0 == 0x278b_8452) {
            sounds.push(47);
        }
    }
    let lvl = w7 as u16;
    // Only a member not already ailing rolls (sub0D1D and its kin). Poison and disease
    // are told only in the controlled character's label, never in Messages.
    if mon.specials & POISON != 0 && c.status.poison == 0 && c.d100() > resist(c, d, POISON_RES) {
        c.status.poison = lvl;
        sounds.push(38);
        said.push((0x7413_b904, None));
    }
    if mon.specials & DISEASE != 0 && c.status.disease == 0 && c.d100() > resist(c, d, DISEASE_RES) {
        c.status.disease = lvl;
        sounds.push(39);
        said.push((0x1391_68c1, None));
    }
    if mon.specials & PARALYZE != 0 && c.status.paralysis == 0 && c.d100() > (resist(c, d, PARALYSIS_RES) + i32::from(c.stat(d, CON))).min(95) {
        c.status.paralysis = w37.max(1) as u16;
        sounds.push(37);
        said.push((0x5826_6943, Some(Some(format!("{} - \"{}\"", c.name, d.t(0x2a09_8669))))));
    }
    for n in sounds {
        g.sound(n, Some(j));
    }
    for (you, named) in said {
        match named {
            Some(named) => g.tell(j, MONSTER_HIT, d.t(you).into(), named),
            None if j == 0 => g.said[MONSTER_HIT] = d.t(you).into(),
            None => {}
        }
    }
}

/// Stoning: past the stone resistance, CON x ln CON / ln 2.5 - level (95 at most) saves.
fn stone(g: &mut Game, d: &GameData, m: usize, j: usize, mon: &str, rec: Option<usize>) {
    let c = &mut g.party[j];
    let v = f64::from(c.stat(d, CON).max(1));
    let save = (v * v.ln() / 2.5f64.ln() - f64::from(d.monsters[m].level)).min(95.0);
    if c.alive() && !c.status.stoned && c.d100() > resist(c, d, STONE_RES) && f64::from(c.d100()) > save {
        c.status.stoned = true;
        // Stoned is dead to the original (mdrcharSetDead).
        g.sound(51, Some(j));
        g.sound(1, None);
        if j == 0 {
            g.said[MONSTER_HIT] = d.t(0x3779_4ba3).into();
        }
        let line = if g.party.len() == 1 { format!("{}{mon}.", d.t(0xf10a_9c09)) } else { format!("{}{}{mon}.", g.quoted(j), d.t(0x23da_6f44)) };
        g.say(line);
        if let Some(m) = rec {
            g.record_monster(d, m, Some(j), None, None, true);
        }
    }
}

/// Item destruction and theft need no hit (MORDOR.EXE). DEX protects items; the
/// victim's thieving and wounds protect its purse.
fn thieves(g: &mut Game, d: &GameData, m: usize, j: usize, dmg: i32, shown: &str) {
    let mon = &d.monsters[m];
    let name = g.party[j].name.clone();
    let floor = g.pos().floor as f64;
    let c = &mut g.party[j];
    // A random pack slot, 2-40, empty as often as not (sub0E85).
    let s = 1 + c.roll(39) as usize;
    if mon.specials & DESTROY != 0 && s < c.items.len() {
        let protect = (45 - i32::from(mon.level) + 2 * i32::from(c.stats[DEX]) - 2 * i32::from(mon.stats[5])).clamp(25, 90);
        let it = &d.items[c.items[s].item];
        if c.d100() > protect && it.level - 2 <= mon.level && !(500..512).contains(&it.w(10)) && c.items[s].item != crate::game::HANDS {
            let h = c.items.remove(s);
            g.sound(49, Some(j));
            let gone = format!("{shown}{}{}{}", d.t(0x8e06_2137), d.items[h.item].name, d.t(0xdd34_21c9));
            let line = if g.party.len() == 1 { gone } else { format!("{name}{}{gone}", d.t(0x89d0_00f1)) };
            g.say(line);
        }
    }
    let c = &mut g.party[j];
    if mon.specials & STEAL == 0 {
        return;
    }
    let (r, l) = c.best_rate(d, THIEVING);
    let mut x = f64::from(c.roll(100)) + (c.rnd() * (l * r) + 0.75 * l).floor();
    if g.fight.as_ref().is_some_and(|f| f.defending.get(j).copied().unwrap_or(false)) {
        x *= 1.5;
    }
    let c = &mut g.party[j];
    x -= 100.0 * f64::from(dmg) / f64::from(c.max_hp.max(1));
    let x = x - 2.0 * f64::from(mon.power_level);
    if x >= 50.0 {
        return;
    }
    let took = ((c.rnd() * ((floor + f64::from(mon.attack)) * 3353.452 * f64::from(mon.power_level) / f64::from(c.level().max(1)))) as u64).min(c.gold);
    c.gold -= took;
    let mut said = Vec::new();
    if took > 0 {
        said.push(format!("{took}{}", d.t(0x68ce_5a87)));
    }
    // An item from slot 3-41, if that slot holds one not worn.
    let s = 2 + c.roll(39) as usize;
    let item = x <= 10.0 && s < c.items.len() && !c.items[s].equipped && c.items[s].item != crate::game::HANDS;
    if item {
        let h = c.items.remove(s);
        g.say(format!("{shown}{}\"{}{}{}{name}!\"", d.t(0x8e06_2137), d.t(0x6702_d10c), d.items[h.item].name, d.t(0x89d0_00f1)));
    }
    let runs = item || took > 0 && g.party[j].d100() > 30;
    // The theft, and the thief making off (sub0E85).
    if item || took > 0 {
        g.sound(12, Some(j));
    }
    if runs {
        g.sound(34, Some(j));
    }
    for you in said {
        let named = format!("\"{name}\"{}{you}", d.t(0x3b35_7578));
        g.tell(j, MONSTER_HIT, you, Some(named));
    }
    // A thief that runs takes its loot along; one that stays gives the gold back when
    // the fight is won.
    if let Some(f) = g.fight.as_mut() {
        if runs {
            f.foes.iter_mut().filter(|f| f.monster == m && f.hp > 0).take(1).for_each(|f| f.hp = 0);
        } else {
            f.gold += took;
        }
    }
}

/// A monster spell instead of an attack, as MORDOR.EXE's casters: one of its classes,
/// at a level near the monster's, damage by caster level (power level / 4) less the
/// matching resistance (and WIS, the remake's passive). False if it doesn't cast.
fn monster_spell(g: &mut Game, d: &GameData, m: usize, j: usize, shown: &str) -> bool {
    let mon = &d.monsters[m];
    let sq = g.floor(d).map_or(0, |f| f.square(g.pos().x, g.pos().y).flags);
    if sq & (square::ANTI_MAGIC | square::EXTINGUISH) != 0 {
        return false;
    }
    let c = &mut g.party[j];
    let classes: Vec<i32> = (0..18).filter(|b| mon.long(24) >> b & 1 != 0).collect();
    if classes.is_empty() || c.chance(0.1) || !d.monster_types.get(mon.kind as usize).is_some_and(|t| t.contains("Mage")) && c.chance(0.5) {
        return false;
    }
    let class = classes[c.roll(classes.len() as u32) as usize];
    let lv = i32::from(mon.level);
    let lo = (f64::from(lv) - f64::from(lv) / 3.0).round_ties_even().max(1.0) as i32;
    let fits: Vec<usize> = (0..d.spells.len()).filter(|&s| i32::from(d.spells[s].class) == class && (lo..=lv + 1).contains(&i32::from(d.spells[s].level))).collect();
    // A spell without hits isn't cast; the monster attacks instead.
    let Some(&s) = fits.get(c.roll(fits.len().max(1) as u32) as usize).filter(|&&s| d.spells[s].base > 0 && d.spells[s].per_level > 0) else {
        return false;
    };
    let sp = &d.spells[s];
    let l = (f64::from(mon.power_level) / 4.0).floor();
    g.say(format!("The {shown} casts {}!", sp.name));
    if let Some(n) = cry(d, m) {
        g.sound(n, Some(j));
    }
    // The target, then its own companions, up to w6 (4 at most) of them, each with its
    // own roll (fn0FF5); a kill spell (effect 100) counts only if it kills.
    let slot = usize::try_from(sp.resist).unwrap_or(99);
    let res = |r: i32| f64::from(r.min(100)) / 100.0;
    let c = &g.party[j];
    let wis = 2 * i32::from((c.stat(d, WIS) - 15).max(0));
    let mut dmg = (crate::magic::hits(&mut g.party[j], sp, l, false) * (1.0 - res(if slot < 12 { resist(&g.party[j], d, slot) } else { 0 } + wis))).round_ties_even() as i32;
    if sp.effect == 100 && dmg < g.party[j].hp {
        dmg = 0;
    }
    let name = g.party[j].name.clone();
    if dmg > 0 {
        ouch(g, d, m, j);
        struck(g, j, format!("{}\"{}\"{} {dmg}{}", d.t(0xcd84_4714), sp.name, d.t(0x48d1_78ea), d.t(0x6434_a9bd)), format!("{name} takes {dmg}."));
    }
    for k in (0..g.party[j].companions.len().min(usize::try_from(sp.targets.clamp(0, 4)).unwrap_or(0))).rev() {
        let cm = &d.monsters[g.party[j].companions[k].monster];
        let r = if slot < 12 { i32::from(cm.resist[slot]) } else { 0 };
        let mut hit = (crate::magic::hits(&mut g.party[j], sp, l, false) * (1.0 - res(r))).round_ties_even() as i32;
        if sp.effect == 100 && hit < g.party[j].companions[k].hp {
            hit = 0;
        }
        companion_hurt(g, d, j, k, hit);
    }
    hurt(g, d, j, dmg);
    true
}

/// Mage's passive (docs/balance.md): binds hold harder and companions stay longer, with
/// CHA; it divides the original's chances of breaking and leaving.
fn bind_strength(c: &Character) -> f64 {
    let mage = if c.levels[8] > 0 { 1.5 } else { 1.0 };
    mage * (1.0 + 0.04 * f64::from((c.stats[CHA] - 10).max(0)))
}

/// A companion's chance in 200 of leaving a tick (fn0D78): ((24 ln(power + 1) -
/// 2 CInt(4.5 |binding|) - 4 ln(best level / 10 + 1) - CHA / 2) / 2 + 15 x hurt) / 2,
/// 0-90, and none bound for life.
fn leave_chance(c: &Character, d: &GameData, comp: &Companion) -> f64 {
    if comp.bind >= 100 {
        return 0.0;
    }
    let top = f64::from(*c.levels.iter().max().unwrap_or(&1));
    let x = 24.0 * (f64::from(d.monsters[comp.monster].power_level) + 1.0).ln() - 2.0 * (4.5 * f64::from(comp.bind.abs())).round_ties_even() - 4.0 * (top / 10.0 + 1.0).ln() - f64::from(c.stat(d, CHA)) / 2.0;
    let hurt = f64::from(comp.max_hp - comp.hp) / f64::from(comp.max_hp.max(1));
    ((x / 2.0 + 15.0 * hurt) / 2.0).clamp(0.0, 90.0)
}

/// How loosely a companion is held (fn0D78), 0 to 90, for its Info page's words.
pub fn leave_odds(c: &Character, d: &GameData, comp: &Companion) -> f64 {
    leave_chance(c, d, comp)
}

impl Game {
    /// Each companion swings once at the weakest foe (MORDOR.EXE): its own attack
    /// against the foe's defense, critical +4 and backstab +1; its master earns a
    /// quarter of the XP.
    pub(crate) fn companions_act(&mut self, d: &GameData, t: &Tuning, i: usize) {
        for k in 0..self.party[i].companions.len() {
            let Some(f) = self.fight.as_ref() else { return };
            if f.peaceful {
                return;
            }
            let Some(comp) = self.party[i].companions.get(k).filter(|c| c.hp > 0) else { continue };
            let cm = comp.monster;
            self.companion_specials(d, t, i, cm);
            let Some(f) = self.fight.as_ref() else { return };
            let Some(fi) = f.pick(crate::ai::Target::Weakest) else {
                return;
            };
            let (c, m) = (&d.monsters[cm], f.foes[fi].monster);
            let foe = &d.monsters[m];
            let mut mult = f64::from(c.single(46)).max(1.0) + knack_bonus(self, c, foe.power_level.max(0) as u32, 4.0);
            if foe.flags & 2 != 0 && c.flags & SEES_INVISIBLE == 0 {
                mult /= 2.0;
            }
            let dmg = swing(&mut self.party[i], i32::from(c.attack), i32::from(foe.defense), f64::from(c.power_level), i32::from(c.stats[0]), mult);
            if dmg > 0 && self.damage_foe(d, t, i, fi, dmg, &format!("'s {} hits", c.name), None, 0.25) {
                self.sound(death_cry(d, m), Some(i));
            }
            if let Some(n) = cry(d, cm) {
                self.sound(n, Some(i));
            }
        }
    }

    /// A companion's breath, acid, shocks and spells (monCompanionAttack). Breath (50%,
    /// 80% against stronger, 20% against weaker monsters) hits every group, each front
    /// monster after another until one survives (4 kills at most); acid, shocks and
    /// spells hit the targeted group. Each may instead strike another party member and its
    /// companions (fn0D64): 999 / power x (members and companions) / 20 x 2 (breath,
    /// 2-40%), x 1.5 (spells, 1-40%), x 1 (acid and shocks, 0.5-20%).
    fn companion_specials(&mut self, d: &GameData, t: &Tuning, i: usize, cm: usize) {
        let mon = &d.monsters[cm];
        let ml = f64::from(mon.power_level.max(1));
        let crowd = (0..self.party.len()).map(|j| 1 + self.party[j].companions.iter().filter(|c| c.hp > 0).count()).sum::<usize>() as f64;
        let stray = |g: &mut Game, x: f64, lo: f64, hi: f64| -> Option<usize> {
            let r = &mut g.party[i];
            if r.rnd() * 100.0 >= (999.0 / ml * crowd / 20.0 * x).clamp(lo, hi) {
                return None;
            }
            let j = (r.rnd() * (g.party.len() - 1) as f64).round_ties_even() as usize;
            (j != i && j < g.party.len()).then_some(j)
        };
        // fn0E4A: N from the companion's power and the victim's level / 10.
        let hits = |r: &mut Character, quarter: bool, victim: f64, res: i16| {
            let dmg = (f64::from(element_hit(r, ml + 1.0, victim, 10.0, quarter)) * 0.7).round_ties_even();
            (dmg - dmg * f64::from(res.max(0)) / 2.0 * 0.01).round_ties_even() as i32
        };
        let strike_member = |g: &mut Game, j: usize, quarter: bool, slot: usize| {
            let top = f64::from(*g.party[j].levels.iter().max().unwrap_or(&1));
            let res = resist(&g.party[j], d, slot) as i16;
            let dmg = hits(&mut g.party[i], quarter, top, res);
            // Breath and acid as the victim's, shocks as the owner's (monCompanionAttack).
            match slot {
                ELECTRIC => g.sound(33, Some(i)),
                _ if dmg > 0 => g.sound(if slot == ACID_RES { 50 } else { 28 }, Some(j)),
                _ => {}
            }
            g.say(format!("The {} strikes {} for {dmg}!", mon.name, g.quoted(j)));
            for k in 0..g.party[j].companions.len() {
                let c = &d.monsters[g.party[j].companions[k].monster];
                let dmg = hits(&mut g.party[i], quarter, f64::from(c.power_level), c.resist[slot]);
                companion_hurt(g, d, j, k, dmg);
            }
            hurt(g, d, j, dmg);
        };
        let Some(front) = self.fight.as_ref().and_then(|f| f.alive().next()) else { return };
        let them = f64::from(d.monsters[self.fight.as_ref().unwrap().foes[front].monster].power_level);
        if mon.specials & (FIRE_BREATH | COLD_BREATH) != 0 {
            let odds = if them > ml * 1.25 { 80 } else if them < ml * 0.75 { 20 } else { 50 };
            let slot = if mon.specials & FIRE_BREATH != 0 { FIRE } else { COLD };
            if self.party[i].roll(100) < odds {
                if let Some(j) = stray(self, 2.0, 2.0, 40.0) {
                    strike_member(self, j, true, slot);
                } else {
                    let groups = self.fight.as_ref().map(|f| f.groups_from(0)).unwrap_or_default();
                    for gr in groups {
                        for _ in 0..5 {
                            let Some((fi, m)) = self.fight.as_ref().and_then(|f| f.front(gr).map(|fi| (fi, f.foes[fi].monster))) else { break };
                            let dmg = hits(&mut self.party[i], true, f64::from(d.monsters[m].power_level), d.monsters[m].resist[slot]);
                            if dmg > 0 {
                                self.sound(28, Some(i));
                            }
                            if dmg <= 0 || !self.damage_foe(d, t, i, fi, dmg, &format!("'s {} breathes on", mon.name), None, 0.25) {
                                break;
                            }
                        }
                    }
                }
            }
        }
        // Acid and shocks, then a spell, at the targeted group's front monster.
        for (bit, slot) in [(ACID, ACID_RES), (ELECTROCUTE, ELECTRIC)] {
            if mon.specials & bit == 0 {
                continue;
            }
            if let Some(j) = stray(self, 1.0, 0.5, 20.0) {
                strike_member(self, j, false, slot);
            } else if let Some((fi, m)) = self.fight.as_ref().and_then(|f| f.alive().next().map(|fi| (fi, f.foes[fi].monster))) {
                let dmg = hits(&mut self.party[i], false, f64::from(d.monsters[m].power_level), d.monsters[m].resist[slot]);
                if dmg > 0 {
                    self.sound(if bit == ACID { 50 } else { 33 }, Some(i));
                    self.damage_foe(d, t, i, fi, dmg, &format!("'s {} burns", mon.name), None, 0.25);
                }
            }
        }
        let classes: Vec<i32> = (0..18).filter(|b| mon.long(24) >> b & 1 != 0).collect();
        let r = &mut self.party[i];
        if classes.is_empty() || r.chance(0.1) || !d.monster_types.get(mon.kind as usize).is_some_and(|ty| ty.contains("Mage")) && r.chance(0.5) {
            return;
        }
        let class = classes[r.roll(classes.len() as u32) as usize];
        let lv = i32::from(mon.level);
        let lo = (f64::from(lv) - f64::from(lv) / 3.0).round_ties_even().max(1.0) as i32;
        let fits: Vec<usize> = (0..d.spells.len()).filter(|&s| i32::from(d.spells[s].class) == class && (lo..=lv + 1).contains(&i32::from(d.spells[s].level))).collect();
        let Some(&s) = fits.get(r.roll(fits.len().max(1) as u32) as usize).filter(|&&s| d.spells[s].base > 0 && d.spells[s].per_level > 0) else { return };
        let sp = &d.spells[s];
        let l = (ml / 6.0).floor();
        if let Some(j) = stray(self, 1.5, 1.0, 40.0) {
            let dmg = crate::magic::hits(&mut self.party[i], sp, l, false) as i32;
            self.say(format!("The {} casts {} on {}!", mon.name, sp.name, self.quoted(j)));
            hurt(self, d, j, dmg);
            return;
        }
        let Some(gr) = self.fight.as_ref().and_then(|f| f.alive().next().map(|fi| f.foes[fi].group)) else { return };
        // The spell's sound, and the group's death sound for its kills (mdrcharCastSpell).
        crate::magic::spell_sound(self, sp, Some(i));
        let mut dead = None;
        for _ in 0..sp.targets.max(1) {
            let Some((fi, m, hp)) = self.fight.as_ref().and_then(|f| f.front(gr).map(|fi| (fi, f.foes[fi].monster, f.foes[fi].hp))) else { break };
            let target = &d.monsters[m];
            let res = if sp.resist >= 0 { f64::from(target.resist[sp.resist as usize].clamp(0, 100)) } else { 0.0 };
            let dmg = (crate::magic::hits(&mut self.party[i], sp, l, false) * (1.0 - res / 100.0)).round_ties_even() as i32;
            if dmg <= 0 || target.flags & 4 != 0 || sp.effect == 100 && dmg < hp || !self.damage_foe(d, t, i, fi, dmg, &format!("'s {} casts {} at", mon.name, sp.name), None, 0.25) {
                break;
            }
            dead = Some(m);
        }
        if let Some(m) = dead {
            self.sound(death_cry(d, m), Some(i));
        }
    }

    /// Each tick a companion's binding may break a level (sub0C00): a bound one at
    /// max(1, 2 power / ln 3 - best level / ln 12 x |binding / 2|) in 200, one that came
    /// of its own will drifts toward leaving at max(0.5, 15 x hurt) in 200. It leaves at
    /// `leave_chance`, or when its binding reaches 0; a bound one leaving may turn on the
    /// party (fn0B6C): always two alignments apart, an evil one 75%, a neutral one 15%.
    pub(crate) fn companions_tick(&mut self, d: &GameData) {
        for i in 0..self.party.len() {
            for k in (0..self.party[i].companions.len()).rev() {
                let m = &mut self.party[i];
                let (comp, strength) = (m.companions[k].clone(), bind_strength(m));
                if comp.hp <= 0 || comp.bind >= 100 {
                    continue;
                }
                let mon = &d.monsters[comp.monster];
                let top = f64::from(*m.levels.iter().max().unwrap_or(&1));
                let hurt = f64::from(comp.max_hp - comp.hp) / f64::from(comp.max_hp.max(1));
                let w = if comp.bind < 0 { (15.0 * hurt).max(0.5) } else { (2.0 * f64::from(mon.power_level) / 3f64.ln() - top / 12f64.ln() * (f64::from(comp.bind) / 2.0).abs()).max(1.0) };
                let mut said = Vec::new();
                if m.rnd() * 200.0 < w / strength {
                    let c = &mut m.companions[k];
                    c.bind += if c.bind > 0 { -1 } else { 1 };
                    said.push(if c.bind >= 0 { 0x1a58_f464 } else { 0xd518_9349 });
                }
                let comp = m.companions[k].clone();
                let gone = m.rnd() * 200.0 < leave_chance(m, d, &comp) / strength || comp.bind == 0;
                let al = comp.alignment(d);
                let turns = gone && comp.bind > 0 && (al.abs_diff(i16::from(m.alignment)) > 1 || al == 2 && m.rnd() * 100.0 < 75.0 || al == 1 && m.rnd() * 100.0 < 15.0);
                if gone {
                    m.companions.remove(k);
                }
                let who = format!("{} - {}", self.quoted(i), mon.name);
                for id in said {
                    self.say(format!("{who}{}", d.t(id)));
                }
                if turns && self.fight.as_ref().is_none_or(|f| f.foes.first().is_none_or(|x| d.monsters[x.monster].w(31).abs_diff(al) <= 1)) {
                    // It joins the monsters, or starts a fight of its own.
                    let (pos, n) = (self.pos(), self.party.len());
                    let f = self.fight.get_or_insert_with(|| crate::combat::Fight { shown: Vec::new(), foes: Vec::new(), round: 0, order: None, back: pos, lair: false, peaceful: false, chest: None, defending: vec![false; n], gold: 0, opening: None, offers: Vec::new() });
                    let group = f.foes.iter().map(|x| x.group + 1).max().unwrap_or(0);
                    f.foes.push(crate::combat::Foe { monster: comp.monster, hp: comp.hp, max_hp: comp.max_hp, group });
                    f.offers.push(0);
                    f.peaceful = false;
                    self.say(format!("{}{}", mon.name, d.t(0xd27f_f6a0)));
                } else if gone {
                    let left = format!("{}{}", mon.name, d.t(0x8af1_b775));
                    let line = if self.party.len() == 1 { left } else { format!("{}{}{left}", self.quoted(i), d.t(0x8e06_2137)) };
                    self.say(line);
                }
            }
        }
    }

    /// Takes up a peaceful group's offer to join (fn14CB, key J): those that offered come
    /// along of their own will (binding -10), as room allows.
    pub fn accept_offer(&mut self, d: &GameData) {
        // With no room the offer stands.
        let offered = self.fight.as_ref().is_some_and(|f| f.peaceful && f.offers.iter().any(|&o| o > 0));
        if offered && self.party[0].companions.len() >= MAX_COMPANIONS {
            return self.say(d.t(0xab35_df16));
        }
        let Some(f) = self.fight.as_mut().filter(|f| f.peaceful) else { return };
        let mut joined = Vec::new();
        for g in 0..f.offers.len() {
            for _ in 0..f.offers[g] {
                let Some(fi) = f.front(g as u8) else { break };
                if self.party[0].companions.len() + joined.len() >= MAX_COMPANIONS {
                    break;
                }
                let foe = &mut f.foes[fi];
                joined.push(Companion { monster: foe.monster, hp: foe.hp, max_hp: foe.max_hp, bind: -10, id: companion_id(&self.party[0], d, foe.monster), align: None, name: String::new() });
                foe.hp = 0;
            }
            f.offers[g] = 0;
        }
        if f.over() {
            self.fight = None;
        }
        for c in joined {
            self.say(format!("The {} joins you as a companion!", d.monsters[c.monster].name));
            self.party[0].companions.push(c);
        }
    }

    /// Member i lets companion k go, or attacks it (fn0B6C, monCheckCompAttack). A bound
    /// one let go may turn on the party (always two alignments apart, an evil one 75%,
    /// a neutral one 15%), an attacked one always does, and joins the monsters here, or
    /// starts a fight; one too far from the monsters' alignment refuses. True when it
    /// turned (and is gone); false leaves it with the member.
    pub fn turn_companion(&mut self, d: &GameData, i: usize, k: usize, attack: bool) -> bool {
        let Some(comp) = self.party[i].companions.get(k).cloned() else { return false };
        if comp.bind <= 0 && !attack {
            return false;
        }
        let (al, mine) = (comp.alignment(d), i16::from(self.party[i].alignment));
        let m = &mut self.party[i];
        let turns = al.abs_diff(mine) > 1 || al == 2 && m.rnd() * 100.0 < 75.0 || al == 1 && m.rnd() * 100.0 < 15.0 || attack;
        let label = if comp.name.trim().is_empty() { format!("{}{}", d.t(0x582d_1544), k + 1) } else { format!("\"{}\"", comp.name.trim()) };
        if let Some(f) = self.fight.as_ref().filter(|f| !f.over())
            && f.foes.first().is_some_and(|x| d.monsters[x.monster].w(31).abs_diff(al) > 1)
        {
            let line = if i == 0 { d.t(0xbc31_8a32).to_string() } else { format!("{}{}", self.quoted(i), d.t(0x6b0b_0af5)) };
            self.say(line);
            return false;
        }
        if !turns {
            return false;
        }
        self.party[i].companions.remove(k);
        let (pos, n) = (self.pos(), self.party.len());
        let f = self.fight.get_or_insert_with(|| crate::combat::Fight { shown: Vec::new(), foes: Vec::new(), round: 0, order: None, back: pos, lair: false, peaceful: false, chest: None, defending: vec![false; n], gold: 0, opening: None, offers: Vec::new() });
        let group = f.foes.iter().map(|x| x.group + 1).max().unwrap_or(0);
        f.foes.push(crate::combat::Foe { monster: comp.monster, hp: comp.hp, max_hp: comp.max_hp, group });
        f.offers.push(0);
        f.peaceful = false;
        let line = match (i, attack) {
            (0, true) => format!("{}{label}!", d.t(0x2013_9f87)),
            (0, false) => format!("{label}{}", d.t(0xd27f_f6a0)),
            _ => format!("{}: {label}{}", self.quoted(i), d.t(0x5e3f_89e0)),
        };
        self.say(line);
        true
    }
}

/// A companion's base value (MORDOR.EXE): its attack, defense and hits, its specials
/// and spells, and its resistances.
pub fn companion_value(d: &GameData, m: usize) -> f64 {
    let mon = &d.monsters[m];
    if mon.hp <= 1 {
        return 1.0;
    }
    let l = f64::from(mon.power_level);
    let mut v =
        (500.0 * f64::from(mon.attack) + 500.0 * f64::from(mon.defense) + 250.0 * f64::from(mon.hp)) * (f64::from(mon.stats[0] + mon.stats[5]).max(2.0)).ln() * (l + 1.0).ln();
    for (bits, c) in [(FIRE_BREATH | COLD_BREATH, 3250.0), (ACID | ELECTROCUTE, 2050.0), (STONE | CRITICAL, 1500.0), (BACKSTAB, 500.0)] {
        v += f64::from((mon.specials & bits).count_ones()) * (c * l + 1.0);
    }
    for (b, c) in [5250.0, 3250.0, 4250.0, 3250.0, 5250.0, 5250.0, 4250.0].into_iter().enumerate() {
        if mon.spells >> b & 1 != 0 {
            v += c * l + 1.0;
        }
    }
    v + mon.resist[..11].iter().filter(|&&r| r > 0).map(|&r| 500.0 * f64::from(r)).sum::<f64>()
}

/// Holding & Confinement's prices with `s` in stock (MORDOR.EXE): buy 1.5 x value /
/// (ln s + 1.15), sell 0.9 x value / (s + 1.15).
pub fn companion_buy_price(d: &GameData, m: usize, s: u8) -> u64 {
    (1.5 * companion_value(d, m).max(10.0) / (f64::from(s.clamp(1, 9)).ln() + 1.15)).round_ties_even() as u64
}

impl Game {
    /// Holding & Confinement (FRMCITYC) in the original's words: Ok is the Messages
    /// line, Err a message box (title's text id, text).
    /// Member i, the current character, buys one of the alignments in stock, `al` (0
    /// good, 1 neutral, 2 evil); each service acts on the current character's companions.
    pub fn buy_companion(&mut self, d: &GameData, i: usize, m: usize, al: usize) -> Result<String, (u32, String)> {
        const BUY: u32 = 0x802c_c741;
        let al = al.min(2);
        let s = self.store.companions.get(m).map_or(0, |n| n[al]);
        if s == 0 {
            return Err((BUY, "None left.".into()));
        }
        let price = crate::store::cha_buy(&self.party[i], d, companion_buy_price(d, m, s));
        let lead = &mut self.party[i];
        if lead.companions.len() >= MAX_COMPANIONS {
            return Err((BUY, d.t(0xa7db_2fb7).into()));
        }
        if lead.gold + lead.bank < price {
            return Err((BUY, d.t(0x22bd_be43).into()));
        }
        lead.pay(price);
        let hp = i32::from(d.monsters[m].hp.max(1));
        let bind = (5 + d.monsters[m].level).clamp(1, 10);
        lead.companions.push(Companion { monster: m, hp, max_hp: hp, bind, id: 0, align: Some(al as i16), name: String::new() });
        if d.monsters[m].level > 0 {
            self.store.companions[m][al] -= 1;
        }
        Ok(format!("{}{}{}{}.", d.t(0x582d_1544), lead.companions.len(), d.t(0xfa28_fdd2), d.monsters[m].name))
    }

    /// What Confinement pays for member i's companion k (fn33FA): 0.9 x value / (s + 1.15)
    /// / (its identification level + 1).
    pub fn companion_sell_price(&self, d: &GameData, i: usize, k: usize) -> u64 {
        let c = &self.party[i].companions[k];
        // The count in its alignment, 1 when only others have some (fn33FA).
        let n = self.store.companions.get(c.monster).copied().unwrap_or_default();
        let s = match n[c.alignment(d).clamp(0, 2) as usize] {
            0 if n.iter().any(|&x| x > 0) => 1,
            s => s,
        };
        crate::store::cha_sell(&self.party[i], d, (0.9 * companion_value(d, c.monster) / (f64::from(s.min(9)) + 1.15) / (f64::from(c.id) + 1.0)).round_ties_even() as u64)
    }

    /// One identification of companion k (fn33E9): 0.13 x value / ((s/2 + 1) x 0.9) /
    /// level + 1; 0 when known.
    pub fn companion_id_price(&self, d: &GameData, i: usize, k: usize) -> u64 {
        let c = &self.party[i].companions[k];
        if c.id == 0 {
            return 0;
        }
        let s = f64::from(self.store.companions.get(c.monster).map_or(0, |n| n[c.alignment(d).clamp(0, 2) as usize]).min(9));
        (0.13 * companion_value(d, c.monster) / ((s / 2.0 + 1.0) * 0.9) / f64::from(c.id) + 1.0).round_ties_even() as u64
    }

    /// Realigning companion k to `to` (0-2) costs 0.72 x its value, twice that across two
    /// steps, asked before paying (frmCityCStore's Realign).
    pub fn companion_realign_cost(&self, d: &GameData, i: usize, k: usize, to: i16) -> u64 {
        let c = &self.party[i].companions[k];
        (0.72 * companion_value(d, c.monster) * if c.alignment(d).abs_diff(to) > 1 { 2.0 } else { 1.0 }).round_ties_even() as u64
    }

    pub fn realign_companion(&mut self, d: &GameData, i: usize, k: usize, to: i16) -> Result<String, (u32, String)> {
        let cost = self.companion_realign_cost(d, i, k, to);
        let lead = &mut self.party[i];
        if lead.gold + lead.bank < cost {
            return Err((0x9fa0_af51, d.t(0x22bd_be43).into()));
        }
        lead.pay(cost);
        lead.companions[k].align = Some(to);
        Ok(String::new())
    }

    pub fn identify_companion(&mut self, d: &GameData, i: usize, k: usize) -> Result<String, (u32, String)> {
        let cost = self.companion_id_price(d, i, k);
        let lead = &mut self.party[i];
        if lead.gold + lead.bank < cost {
            return Err((0x5701_4f17, d.t(0x22bd_be43).into()));
        }
        lead.pay(cost);
        lead.companions[k].id = lead.companions[k].id.saturating_sub(1);
        let (m, id) = (lead.companions[k].monster, lead.companions[k].id);
        self.record_monster(d, m, Some(i), Some(id), None, false);
        Ok(String::new())
    }

    /// Selling: only a monster found in the dungeon (level found above 0) restocks.
    pub fn sell_companion(&mut self, d: &GameData, i: usize, k: usize) -> String {
        let price = self.companion_sell_price(d, i, k);
        let lead = &mut self.party[i];
        let c = lead.companions.remove(k);
        lead.gold += price;
        if let Some(n) = self.store.companions.get_mut(c.monster).map(|n| &mut n[c.alignment(d).clamp(0, 2) as usize])
            && *n < 9
            && d.monsters[c.monster].level > 0
        {
            *n += 1;
        }
        String::new()
    }

    /// The morgue's offer for member i's first dead companion (sub2BDB): its slot and the
    /// fee, CLng(max hits x 1244.34 x level found).
    pub fn companion_raise_cost(&self, d: &GameData, i: usize) -> Option<(usize, u64)> {
        let c = &self.party[i];
        let k = c.companions.iter().position(|x| x.hp <= 0)?;
        let x = &c.companions[k];
        Some((k, (f64::from(x.max_hp) * 1244.34 * f64::from(d.monsters[x.monster].level)).round_ties_even() as u64))
    }

    /// Raising that companion: 75 + its CON in 100 (98 at most), back at full hits; a
    /// failure loses it. The Messages line, or the message box's text.
    pub fn raise_companion(&mut self, d: &GameData, i: usize) -> Result<String, String> {
        let Some((k, cost)) = self.companion_raise_cost(d, i) else { return Ok(String::new()) };
        let c = &mut self.party[i];
        if c.gold + c.bank < cost {
            return Err(d.t(0x22bd_be43).into());
        }
        c.pay(cost);
        let odds = (75 + i32::from(d.monsters[c.companions[k].monster].stats[3])).min(98);
        // Failure and success sound as a member's raise does (cmdCommand_Click).
        if (c.rnd() * 100.0).floor() as i32 > odds {
            c.companions.remove(k);
            self.sound(38, None);
            return Ok(d.t(0x8327_8e1b).into());
        }
        c.companions[k].hp = c.companions[k].max_hp;
        self.sound(11, None);
        Ok(d.t(0x97b7_670b).into())
    }

    /// The bindsmen raise the binding level by 4 (12 at most) for
    /// power level x 1237 x new level x old level / 4: the new level and the price, or
    /// the original's refusal.
    pub fn rebind_offer(&self, d: &GameData, i: usize, k: usize) -> Result<(i16, u64), String> {
        let c = &self.party[i].companions[k];
        let b = c.bind.max(1);
        // Nor will they bind one that joined of its own will (txtBind_KeyPress).
        if c.bind < 0 {
            return Err(d.t(0xc900_fafb).into());
        }
        if b >= 12 {
            return Err(d.t(0xf1e5_a47f).into());
        }
        let new = (b + 4).min(12);
        Ok((new, (f64::from(d.monsters[c.monster].power_level) * 1237.0 * f64::from(new) * f64::from(b) / 4.0).round_ties_even() as u64))
    }

    /// Binds companion k tighter, once the player has agreed to the price; the refusal is
    /// a message box's text ("Bind Companion").
    pub fn rebind(&mut self, d: &GameData, i: usize, k: usize) -> Result<(), String> {
        let (new, price) = self.rebind_offer(d, i, k)?;
        let lead = &mut self.party[i];
        if lead.gold + lead.bank < price {
            return Err(d.t(0x22bd_be43).into());
        }
        lead.pay(price);
        lead.companions[k].bind = new;
        Ok(())
    }
}
