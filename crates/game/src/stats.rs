//! The windows that stay open while playing: the character (frmCharStat1), Objects &
//! Spells (frmCharStat3), Messages (frmCharStat4), Party Information (frmParty) and the
//! AutoMap, laid out as the original's run-time code did.

use ddj_rules::{
    Tuning,
    ai::Act,
    game::{self, Character, Game, Life},
    hall, library, magic,
    mdr::{GameData, Words},
    monsters::Companion,
};
use std::collections::HashMap;

use ddj_extract::forms::Val;
use eframe::egui::{self, Color32, Rect, pos2, vec2};

use crate::{App, Deed, Dialog, art, win::{Desk, Drag, View}};

/// The original's default arrangement (sub14B4) on its 800x600 desktop: the character
/// top left, the city or dungeon beside it, Objects & Spells under that, the party under
/// the character, the AutoMap beside the party, Messages bottom right.
/// On phones and the web, one of `LAYOUTS` instead, the city where the dungeon is.
pub fn arrange(desk: &mut Desk) {
    if desk.pos.contains_key("frmCharStat1") && desk.arranged == Some(desk.layout) {
        return;
    }
    desk.arranged = Some(desk.layout);
    let o = desk.client.min;
    if let Some(l) = desk.layout {
        let mut y = o.y + 1.0;
        for row in LAYOUTS[l] {
            let mut x = o.x + 1.0;
            for col in *row {
                let mut cy = y;
                for &f in *col {
                    desk.pos.insert(f.into(), pos2(x, cy));
                    cy += desk.outer(f).y + 1.0;
                }
                x += col.iter().map(|f| desk.outer(f).x).fold(0.0, f32::max) + 1.0;
            }
            y += row_size(desk, row).y;
        }
        desk.pos.insert("frmCityMain".into(), desk.pos["frmDungeonMain"]);
        return;
    }
    let (c1, dn, c3, c4) = (desk.outer("frmCharStat1"), desk.outer("frmDungeonMain"), desk.outer("frmCharStat3"), desk.outer("frmCharStat4"));
    let dun = o + vec2(1.0 + c1.x + 1.0, 1.0);
    let below = dun.y + dn.y + 4.0;
    for (f, p) in [
        ("frmCharStat1", o + vec2(1.0, 1.0)),
        ("frmDungeonMain", dun),
        ("frmCityMain", dun),
        ("frmCharStat3", pos2(dun.x + dn.x - c3.x, below)),
        ("frmParty", o + vec2(1.0, c1.y + 2.0)),
        ("frmCharStat4", pos2(desk.client.right() - c4.x - 8.0, desk.client.bottom() - 55.0 - c4.y)),
        ("frmAutoMap", pos2(dun.x, below)),
    ] {
        desk.pos.insert(f.into(), p);
    }
}

/// The play windows' layouts for phones and the web: rows of columns of windows.
/// Landscape: the character; the dungeon over the party and Messages; the AutoMap over
/// Objects & Spells. Portrait: the dungeon, Messages, the character beside the AutoMap
/// over the party, then Objects & Spells.
pub const LAYOUTS: [&[&[&[&str]]]; 2] = [
    &[&[&["frmCharStat1"], &["frmDungeonMain", "frmParty", "frmCharStat4"], &["frmAutoMap", "frmCharStat3"]]],
    &[&[&["frmDungeonMain"]], &[&["frmCharStat4"]], &[&["frmCharStat1"], &["frmAutoMap", "frmParty"]], &[&["frmCharStat3"]]],
];

/// The phone shell's own windows (`add_shell`), and the windows each of its tabs shows.
pub const STRIP: &str = "phnTabs";
pub const PAD: &str = "phnPad";
pub const TABS: [&[&str]; 3] = [&["frmCharStat1"], &["frmCharStat3"], &["frmParty", "frmAutoMap"]];

/// The phone shell (Android) in place of the desktop: the City or Dungeon window (or the
/// open building) over Messages, as wide as the screen; then the tab strip and the windows
/// of the tab in front, as big as they fit; in the dungeon the touch pad at the bottom.
/// Landscape puts the strip and its windows on the right. The tab in front follows the
/// window last made active (the toolbar's buttons, the dungeon's Spell and Map).
pub fn shell(desk: &mut Desk, play: &str, dungeon: bool) {
    let c = desk.to_screen(desk.client);
    let tab = TABS.iter().position(|t| desk.active.as_deref().is_some_and(|a| t.contains(&a))).unwrap_or(desk.state(STRIP, "tabShell").tab);
    desk.state(STRIP, "tabShell").tab = tab;
    desk.place = ["frmCityMain", "frmDungeonMain", "frmCharStat1", "frmCharStat3", "frmParty", "frmAutoMap"].iter().map(|f| (f.to_string(), None)).collect();
    let o: HashMap<&str, egui::Vec2> = [play, "frmCharStat4", PAD, STRIP, "frmCharStat1", "frmCharStat3", "frmParty", "frmAutoMap"].into_iter().map(|f| (f, desk.outer(f))).collect();
    let left: Vec<&str> = [play, "frmCharStat4"].into_iter().chain(dungeon.then_some(PAD)).collect();
    let w = if c.height() > c.width() { c.width() } else { (c.height() / left.iter().map(|f| o[f].y / o[f].x).sum::<f32>()).min(c.width() * 0.6) };
    let pad = if dungeon { o[PAD].y * w / o[PAD].x } else { 0.0 };
    let mut y = c.top();
    for f in left {
        let at = if f == PAD { pos2(c.left(), c.bottom() - pad) } else { pos2(c.left(), y) };
        desk.place.insert(f.into(), Some((at, w / o[f].x)));
        y += o[f].y * w / o[f].x;
    }
    let area = if w < c.width() * 0.99 { Rect::from_min_max(pos2(c.left() + w, c.top()), c.max) } else { Rect::from_min_max(pos2(c.left(), y - pad), pos2(c.right(), c.bottom() - pad)) };
    // The strip as wide as its column, at one and a half times.
    let sw = (area.width() / 1.5) as i32;
    if let Some(f) = desk.forms.get_mut(STRIP) {
        f.rect[2] = sw;
        f.controls[0].rect[2] = sw;
    }
    desk.place.insert(STRIP.into(), Some((area.min, 1.5)));
    let rest = area.with_min_y(area.top() + o[STRIP].y * 1.5);
    let wins: Vec<&str> = TABS[tab].iter().copied().filter(|&f| dungeon || f != "frmAutoMap").collect();
    let (mw, sh) = wins.iter().fold((0.0f32, 0.0f32), |(a, b), f| (a.max(o[f].x), b + o[f].y));
    let k = (rest.width() / mw).min(rest.height() / sh).clamp(0.2, 2.0);
    let mut y = rest.top();
    for f in wins {
        desk.place.insert(f.into(), Some((pos2(rest.center().x - o[f].x * k / 2.0, y), k)));
        y += o[f].y * k;
    }
}

/// The shell's windows in the original's style: the tab strip, and the dungeon's touch pad
/// with the Dungeon window's own movement and action buttons (and the remake's Defend,
/// Run and Pause, the keyboard's D, R and Space).
pub fn add_shell(desk: &mut Desk) {
    desk.synth(STRIP, "", 200, 28, &[("videosoftindextab", "tabShell", None, [0, 0, 200, 28], "Character|Objects|Party")]);
    #[rustfmt::skip]
    desk.synth(PAD, "", 240, 52, &[
        ("CommandButton", "cmdMove", Some(0), [2, 2, 36, 23], ""), ("CommandButton", "cmdMove", Some(2), [39, 2, 36, 23], ""),
        ("CommandButton", "cmdMove", Some(1), [76, 2, 36, 23], ""), ("CommandButton", "cmdMove", Some(3), [113, 2, 36, 23], ""),
        ("CommandButton", "cmdAction", Some(2), [152, 2, 42, 23], ""), ("CommandButton", "cmdAction", Some(3), [195, 2, 43, 23], ""),
        ("CommandButton", "cmdAction", Some(0), [2, 27, 46, 23], ""), ("CommandButton", "cmdDefend", None, [49, 27, 46, 23], "Defend"),
        ("CommandButton", "cmdRun", None, [96, 27, 46, 23], "Run"), ("CommandButton", "cmdPause", None, [143, 27, 46, 23], "Pause"),
        ("CommandButton", "cmdAction", Some(1), [190, 27, 48, 23], ""),
    ]);
    let dun = desk.forms.get("frmDungeonMain").map(|f| f.controls.clone()).unwrap_or_default();
    for f in desk.forms.iter_mut().filter(|(k, _)| [STRIP, PAD].contains(&k.as_str())).map(|(_, f)| f) {
        f.props.insert("BorderStyle".into(), Val::N(0));
        for c in &mut f.controls {
            // Defend, Run and Pause take Fight's font.
            let same = dun.iter().find(|o| o.name == c.name && o.index == c.index);
            if let Some(o) = same.or(dun.iter().find(|o| o.name == "cmdAction" && o.index == Some(0) && c.name != "tabShell")) {
                let caption = c.props.get("Caption").cloned().filter(|_| same.is_none());
                c.props = o.props.clone();
                if let Some(cap) = caption {
                    c.props.insert("Caption".into(), cap);
                }
                if c.name == "cmdMove" {
                    c.props.insert("FontSize".into(), Val::F(12.0));
                }
            }
        }
    }
}

fn row_size(desk: &Desk, row: &[&[&str]]) -> egui::Vec2 {
    let col = |c: &[&str]| c.iter().map(|f| desk.outer(f)).fold(vec2(0.0, 0.0), |a, b| vec2(a.x.max(b.x + 1.0), a.y + b.y + 1.0));
    row.iter().map(|c| col(c)).fold(vec2(1.0, 0.0), |a, b| vec2(a.x + b.x, a.y.max(b.y)))
}

/// Each layout's desktop size, with the main window's title bar and toolbar (51), and
/// wide enough for the Main Menu.
pub fn layout_sizes(desk: &Desk) -> Vec<egui::Vec2> {
    let menu = desk.outer("frmMenu").x + 2.0;
    LAYOUTS.iter().map(|l| l.iter().map(|r| row_size(desk, r)).fold(vec2(menu, 51.0), |a, b| vec2(a.x.max(b.x), a.y + b.y))).collect()
}

pub use ddj_rules::game::commas;

/// The item info the original prints into the character window's Misc tab (sub151C),
/// as (row, column, text, style: 0 plain, 1 bold, 2 italic), as much as its
/// identification level `id` tells (0 completely ... 3 barely).
pub fn item_info(d: &GameData, item: usize, align: u8, id: u8) -> Vec<(i32, i32, String, u8)> {
    let it = &d.items[item];
    let t = |k: u32| d.t(k).to_string();
    let mut v = vec![(2, 1, t(0x1f64_8006), 1)];
    let name = if id < 2 {
        let mut n = it.name.clone();
        if align > 0 && id < 1 {
            n = format!("{n} {}", t([0x6a77_18bd, 0x7e99_ca7b, 0x82af_9716, 0x8a9e_5a8d][usize::from(align.min(3))]));
        }
        if id == 0 && it.w(40) != 0 {
            n += &t(0xe040_1cce);
        }
        n
    } else {
        t(0x1499_f31f)
    };
    v.push((2, 6, name, 0));
    let class_of = |k: i16| d.item_type_class.get(k as usize).copied().unwrap_or(0);
    if id < 2 {
        let mut ad = format!("{}/{}", it.attack, it.defense);
        if it.damage_mult != 0.0 && id == 0 && class_of(it.kind) == 0 {
            ad = format!("{ad} [{}]", it.damage_mult);
        }
        v.push((3, 1, t(0x26cb_6418), 1));
        v.push((3, 6, ad, 0));
    }
    v.push((4, 1, t(0x50f9_7d9f), 1));
    let mut class = match id {
        0..3 => d.item_types.get(it.kind as usize).cloned().unwrap_or_default(),
        3 => d.item_classes.get(class_of(it.kind) as usize).cloned().unwrap_or_default(),
        _ => t(0xcc20_0e59),
    };
    if id == 0 {
        class += &t(if it.w(42) != 0 { 0x8255_8a67 } else { 0xfce5_035e });
    }
    v.push((4, 6, class, 0));
    if id < 2 {
        v.push((7, 1, t(0x907e_fa93), 1));
        let req = ddj_rules::magic::stat_req(d, item);
        for s in 0..6 {
            v.push((6, s as i32 * 2 + 3, d.t(game::STAT_NAMES[s]).chars().take(3).collect(), 1));
            v.push((7, s as i32 * 2 + 4, req[s].to_string(), 0));
        }
    }
    if id < 1 {
        v.push((8, 1, t(0x44a3_7323), 1));
        for s in 0..6 {
            v.push((8, s as i32 * 2 + 4, it.w(33 + s).to_string(), 0));
        }
    }
    if id == 0 {
        let use_ = match it.w(10) {
            1..=10 => Some(0x9f2d_3105),
            11 => Some(0xf033_8c37),
            12 => Some(0x545f_4ac8),
            13 | 14 => Some(0x20ef_acad),
            _ => None,
        };
        if let Some(k) = use_ {
            v.push((10, 1, t(k), 0));
        }
    }
    if id < 2 {
        let hands = it.w(22);
        let swings = match it.power {
            1 if hands > 0 => t(0xd76c_a8c6),
            n if n > 1 => format!(", {n}{}", t(0x7f9b_ff0c)),
            _ => String::new(),
        };
        let words = [0x20af_1fc9, 0x1cb1_b18f, 0xfde2_0b3a];
        v.push((11, 1, if hands > 0 { format!("{}{}{swings}", words.get(hands as usize).map_or(hands.to_string(), |&k| t(k)), t(0x8545_e6cf)) } else { t(0x26a8_378a) }, 0));
    }
    if id < 1 && it.w(11) > 0 {
        let sp = d.spells.get(it.w(11) as usize - 1).map_or(String::new(), |s| s.name.clone());
        v.push((12, 1, format!("{}\"{sp}\"", t(0xa618_a785)), 0));
        if id == 0 {
            v.push((13, 1, if it.w(41) > 0 { format!("{}{}", t(0x8274_f490), it.w(41)) } else { t(0x41da_581e) }, 0));
        }
    }
    if id < 2 {
        v.push((10, 13, t(0x2378_e99d), 1));
        let mut n = 0;
        for g in (0..d.guilds.len()).filter(|&g| it.guilds & (1 << g) != 0) {
            n += 1;
            v.push((10 + n, 13, d.guilds[g].name.clone(), 0));
            v.push((10 + n, 19, if id == 0 { format!(" {}", ddj_rules::magic::guild_need(d, item, g)) } else { "?".into() }, 0));
        }
    }
    if id < 1 {
        let mut n = 0;
        let names = [0xbab3_1830, 0xd1dc_2b2c, 0x0ded_9363, 0xcb4b_34f3, 0xf31c_697d, 0x6e4d_112f];
        for (b, &k) in names.iter().enumerate().filter(|&(b, _)| it.long(7) >> b & 1 != 0) {
            let _ = b;
            n += 1;
            v.push((13 + n, 2, t(k), 2));
        }
        for r in (0..11).filter(|&r| it.long(24) >> r & 1 != 0) {
            n += 1;
            v.push((13 + n, 2, format!("{}{}", d.t(game::RESISTANCES[r]), t(0xbbdc_cf9f)), 2));
        }
    }
    v.push((20, 1, t(0x1a00_a69f), 1));
    v.push((21, 1, t([0x9951_9c42, 0xfb27_ac32, 0x6beb_260a, 0x6e4d_112f][usize::from(id.min(3))]), 0));
    if (500..500 + d.guilds.len() as i16).contains(&it.w(10)) {
        v.push((23, 1, t(0xc1ac_6cea), 1));
    }
    v
}

/// Rows printed on the character window's picture (sub09B8): row, column, text, style
/// (0 plain, 1 bold, 2 italic; 3 plain, cut at eight columns as the Look tab's names).
pub type Lines = Vec<(i32, i32, String, u8)>;

/// What the Misc tab shows besides an item (sub150A): a spell's page, a member's
/// companion (member, slot), or a creature in Confinement's stock (monster, alignment,
/// ID level).
#[derive(Clone, Copy)]
pub enum Page {
    Spell(usize),
    Comp(usize, usize),
    Store(usize, i16, u8),
}

/// The selected row's and item's colour (QBColor(9)).
const BLUE: Color32 = Color32::from_rgb(0, 0, 255);

/// The Stats tab's ailment labels (gv07E2).
const AILMENTS: [u32; 7] = [0x4513_3928, 0x5380_ffb3, 0xe19f_b9bb, 0x5480_c8d4, 0xbab3_1830, 0x0ded_9363, 0xd07f_fa1d];

/// VB's Str$: a leading space before a number not negative.
fn vb_str(n: impl std::fmt::Display) -> String {
    let s = n.to_string();
    if s.starts_with('-') { s } else { format!(" {s}") }
}

/// A companion as the original calls it (fn1235): "Companion #2", or its name quoted.
pub fn comp_label(d: &GameData, comp: &Companion, k: usize) -> String {
    if comp.name.trim().is_empty() { format!("{}{}", d.t(0x582d_1544), k + 1) } else { format!("\"{}\"", comp.name.trim()) }
}

/// A spell name typed or picked (fn16B8): the one it names in full, else the only one it
/// begins; Err is the Messages line's text id.
fn find_spell(d: &GameData, typed: &str) -> Result<usize, u32> {
    let typed = typed.to_uppercase();
    let mut found = Vec::new();
    for (s, sp) in d.spells.iter().enumerate() {
        let name = sp.name.to_uppercase();
        if name == typed {
            return Ok(s);
        }
        if name.starts_with(&typed) {
            found.push(s);
        }
    }
    match found[..] {
        [s] => Ok(s),
        [] => Err(0x3118_4ecb),
        _ => Err(0x30a5_9993),
    }
}

/// A spell's Info page (sub151C case 9) for character c: its class, damage, guild, SP,
/// resistance, stats required, what it does and how far it reaches, and the spell level
/// c casts it at.
pub fn spell_page(c: &Character, d: &GameData, s: usize) -> Lines {
    let (sp, t) = (&d.spells[s], |k: u32| d.t(k).to_string());
    let guild = magic::row(c, d, s).map_or(0, |r| r.0);
    let named = |ids: &[u32], k: i16| usize::try_from(k).ok().and_then(|k| ids.get(k)).map_or(String::new(), |&id| t(id));
    let mut v = vec![(2, 1, t(0x06fc_06a9), 1), (2, 9, format!("\"{}\"", sp.name), 0), (3, 1, t(0x1dc0_cabf), 1), (3, 9, named(&library::CLASSES, sp.class), 0)];
    if sp.base > 0 {
        v.push((4, 1, t(if sp.class == 9 { 0xfd0b_fb53 } else { 0xb723_49ae }), 1));
        v.push((4, 9, format!("{}/{}", sp.base, sp.per_level + 1), 0));
    }
    v.extend([(5, 1, t(0xcbf9_a72e), 1), (5, 9, d.guilds[guild].name.clone(), 0), (6, 1, t(0x61d3_8654), 1), (6, 9, magic::sp_cost(c, d, s).to_string(), 0)]);
    if sp.resist > 0 {
        v.extend([(8, 1, t(0x6f34_88ee), 1), (8, 9, named(&game::RESISTANCES, sp.resist), 0)]);
    }
    v.push((4, 14, t(0x8d35_520d), 1));
    for (n, i) in (0..6).filter(|&i| sp.stat_req[i] > 0).enumerate() {
        v.push((5 + n as i32, 16, format!("{} ({})", d.t(game::STAT_NAMES[i]).chars().take(3).collect::<String>(), sp.stat_req[i]), 0));
    }
    let mut e = sp.effect;
    if e >= 200 {
        v.push((12, 1, t(0x8414_abb7), 2));
        e -= 200;
    }
    let special = match e {
        0 => String::new(),
        75..=99 if sp.class == 9 => t(0x49bc_f3a0),
        75..=99 if sp.class == 7 => t(0xb81e_a280),
        75..=99 => t(0xc23e_977c),
        20..=25 => t(0x1ed5_f08b),
        50..=60 => format!("{}{}", t(0x171f_96c4), named(&game::RESISTANCES, e - 50)),
        40..=42 => t(0x67ea_7a52),
        1..=18 | 30..=32 | 100 | 150 => t(match e {
            1 => 0xfdd3_3e7e,
            2 => 0x054b_82f8,
            3 => 0xef0f_afdc,
            4 => 0xb110_97a7,
            5 => 0x156f_7dbd,
            6 => 0xe22e_6e11,
            7 => 0xc794_dd9b,
            8 => 0xcb1b_5e33,
            9 => 0xf43a_c3fe,
            10 => 0x9672_601c,
            11 => 0x51fa_e740,
            12 => 0x18e6_2c8e,
            13 => 0xb3ba_d4ce,
            14 => 0x9df0_cda0,
            15 => 0xb6c5_e069,
            16 => 0xea77_5b64,
            17 => 0xe1ae_43c0,
            18 => 0x519c_c8b1,
            30 => 0x2ccf_f747,
            31 => 0xcb95_d90a,
            32 => 0x0aed_13e1,
            100 => 0x3e25_2852,
            150 => 0xbc55_5fdf,
            _ => 0xce76_c6e8,
        }),
        _ => t(0xce76_c6e8),
    };
    v.extend([(10, 1, t(0xdfec_80d0), 1), (11, 1, special, 0)]);
    if (75..=99).contains(&e) {
        v.push((12, 1, format!("{}{}s", t(0xfeb6_b653), d.monster_types.get((e - 75) as usize).cloned().unwrap_or_default()), 0));
    }
    if sp.base > 0 && sp.class != 9 {
        v.push((14, 1, format!("{}{}{}", t(0xce76_f8ca), sp.groups, t(0x6849_0d59)), 0));
        v.push((15, 1, format!("{}{}", sp.targets, t(0x58c0_338d)), 0));
    }
    v.push((17, 1, t(0xad22_ecce), 0));
    v.push((18, 1, format!("{}{}{}{}{}", t(0x09fc_b96e), magic::power(c, d, s) as u32, t(0x5fad_d78b), d.guilds[guild].name, t(0xbe97_e5cd)), 0));
    v
}

/// A companion's Info page (sub151C case 8): `owner`'s companion in slot k, or (k None)
/// a creature in Confinement's stock; size, then as far as its ID level tells type,
/// alignment, A/D, hits and stats, and its specials; how firmly an own one is bound.
pub fn companion_page(d: &GameData, owner: &Character, comp: &Companion, k: Option<usize>) -> Lines {
    let (mon, t, id) = (&d.monsters[comp.monster], |k: u32| d.t(k).to_string(), comp.id);
    let head = match k {
        Some(k) if comp.name.trim().is_empty() => format!("{}{} ({})", t(0xb83f_37c5), k + 1, mon.name),
        Some(k) => format!("{}{} \"{}\" ({})", t(0xb83f_37c5), k + 1, comp.name.trim(), mon.name),
        None => format!("{}{}", t(0x6b6f_6934), mon.name),
    };
    let mut v = vec![(2, 1, head, 1), (4, 1, t(0x08a4_f832), 1), (4, 8, t(library::SIZES[mon.w(64).clamp(0, 5) as usize]), 0)];
    if id <= 2 {
        let family = d.monster_type_family.get(mon.kind as usize).and_then(|&f| d.monster_families.get(f as usize)).cloned().unwrap_or_default();
        v.extend([(5, 1, t(0xe116_f8f5), 1), (5, 8, family, 0)]);
    }
    if id <= 1 {
        v.extend([(6, 1, t(0x8ff4_ba0c), 1), (6, 8, t(game::ALIGNMENTS[comp.alignment(d).clamp(0, 2) as usize]), 0)]);
        v.extend([(7, 1, t(0xa47f_4d27), 1), (7, 8, format!("{}/{}", mon.attack, mon.defense), 0)]);
        v.extend([(8, 1, t(0xefcd_29db), 1), (8, 8, mon.hp.to_string(), 0)]);
        v.extend([(13, 1, t(0x0fec_8e8c), 1), (14, 1, mon.stats[..6].iter().map(|s| s.to_string()).collect::<Vec<_>>().join("/"), 0)]);
    }
    if k.is_some() {
        // fn0D92: how loosely it is held, in words.
        let how = if comp.bind >= 100 {
            t(0x84de_3b46)
        } else {
            let x = ddj_rules::monsters::leave_odds(owner, d, comp);
            let w = [(0.0, 0x2638_6549), (3.0, 0xee8f_7d22), (10.0, 0x7e5d_b23c), (15.0, 0x3efe_83a5), (20.0, 0x58c7_48d2)].into_iter().find(|&(m, _)| x <= m).map_or(0xbfb3_1060, |(_, w)| w);
            format!("{}{}", t(w), t(if comp.bind < 0 { 0x962b_a9e8 } else { 0x72d6_f20d }))
        };
        v.extend([(10, 1, t(if comp.bind < 0 { 0x681b_952a } else { 0x40e0_04b6 }), 1), (11, 1, format!("{} ({how})", comp.bind.abs()), 0)]);
    }
    if id == 0 {
        v.push((13, 9, t(0xdfec_80d0), 1));
        let bit = |at: usize, b: usize| mon.long(at) >> b & 1 != 0;
        let mut sp: Vec<String> = (0..6).filter(|&b| bit(20, b)).map(|b| t(library::ABILITIES[b])).collect();
        sp.extend((0..14).filter(|&b| bit(22, b)).map(|b| format!("{}{}", t(0xcc23_3d3f), t(library::ATTACKS[b]))));
        sp.extend((0..18).filter(|&b| bit(24, b)).map(|b| format!("{}\"{}\"{}", t(0xda3e_c6e0), t(library::CLASSES[b]), t(0xa5cc_e878))));
        sp.extend((0..11).filter(|&r| mon.resist[r] > 0).map(|r| format!("{}{}{}", t(0xba94_080f), t(game::RESISTANCES[r]), t(0xcc8a_bb06))));
        if sp.is_empty() {
            sp.push(t(0x48f3_57c0));
        }
        v.extend(sp.into_iter().enumerate().map(|(n, s)| (14 + n as i32, 9, s, 2)));
    }
    v.extend([(16, 1, t(0x1a00_a69f), 1), (17, 1, t([0x3db9_67ac, 0x87fa_c927, 0xa45c_c1f5, 0xdd22_7c82][usize::from(id.min(3))]), 0)]);
    v
}

/// The Char tab (sub151C case 6): kills, deaths, complications and quests; attack and
/// defense by source; the time, date, play time and day created; natural stats with the
/// worn modifiers (bold at the race's maximum + 5); all guilds' experience and the gold
/// with the bank's.
fn char_page(c: &Character, d: &GameData, t: &Tuning) -> Lines {
    let s = |k: u32| d.t(k).to_string();
    let [guild, stats, items] = c.ad_parts(d, t);
    let ad = |(a, b): (i32, i32)| format!("{}/{b}", vb_str(a));
    let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |x| x.as_secs());
    // "###,###.00" Hrs.
    let cents = (c.play_secs / 36.0).round() as u64;
    let hours = format!("{}.{:02}{}", if cents >= 100 { commas(cents / 100) } else { String::new() }, cents % 100, s(0xfe06_ece2));
    let mut v = vec![
        (2, 1, s(0x55c4_778c), 1),
        (2, 6, commas(c.kills), 0),
        (3, 1, s(0xe65a_806f), 1),
        (3, 6, vb_str(c.deaths), 0),
        (4, 1, s(0x2eaa_6790), 1),
        (4, 6, vb_str(c.complications), 0),
        (7, 1, s(0xceb9_8f6e), 1),
        (7, 8, vb_str(c.mon_quests), 0),
        (8, 1, s(0x7e89_9c65), 1),
        (8, 8, vb_str(c.item_quests), 0),
        (12, 1, s(0xf96b_4c66), 1),
        (12, 8, ad(items), 0),
        (10, 1, s(0x4409_f91e), 1),
        (10, 8, ad(guild), 0),
        (11, 1, s(0x2acf_be32), 1),
        (11, 8, ad(stats), 0),
        (14, 1, s(0xb353_4d9a), 1),
        (14, 8, format!("{:02}:{:02}:{:02}", now / 3600 % 24, now / 60 % 60, now % 60), 0),
        (15, 1, s(0xa5cb_7279), 1),
        (15, 8, library::date((now / 86_400) as i64 + 719_468), 0),
        (16, 1, s(0x8f58_60fe), 1),
        (16, 8, hours, 0),
        (17, 1, s(0x6bdd_c622), 1),
        (17, 8, c.created.clone(), 0),
        (2, 13, s(0xc2eb_514a), 1),
    ];
    let mods = c.mods(d);
    for i in 0..6 {
        let cap = c.stats[i] >= d.races[c.race].stat_max[i] + 5;
        v.push((3 + i as i32, 14, format!("{} {} ({})", d.t(game::STAT_NAMES[i]).chars().take(3).collect::<String>(), vb_str(c.stats[i]), mods[i]), u8::from(cap)));
    }
    v.extend([(10, 13, s(0xd417_7bf0), 1), (11, 14, commas(c.xp.iter().sum::<u64>()), 0), (13, 13, s(0x601c_5465), 1), (14, 14, commas(c.gold + c.bank), 0)]);
    v
}

/// CHARSTAT.TXT (Shift+F6, sub151C case 6 writing): the version, the character, its
/// items and bank items, then the Char tab's lines with the file's own (Total A/D, the
/// guilds' A/D, the abilities' lead guilds), bold lines plain and the rest after a tab.
pub(crate) fn charstat(c: &Character, d: &GameData, t: &Tuning) -> String {
    let s = |k: u32| d.t(k).to_string();
    let mut v: Vec<(String, bool)> = vec![
        (format!("{}{}", s(0xa07d_dd0d), s(0xec42_1d85)), true),
        (format!("{}\"{}\" ({} {})", s(0x6a44_c37a), c.name, s(game::ALIGNMENTS[usize::from(c.alignment)]), d.races[c.race].name), true),
        (String::new(), true),
        (s(0x45f4_49ea), true),
    ];
    v.extend(c.items.iter().enumerate().map(|(i, h)| (format!("{}{}. {}", if h.equipped { "* " } else { "  " }, vb_str(i), magic::item_name(d, h)), false)));
    v.extend([(String::new(), true), (s(0xab42_33ba), true)]);
    v.extend(c.vault.iter().enumerate().map(|(i, h)| (format!("{}. {}", vb_str(i), magic::item_name(d, h)), false)));
    v.push((String::new(), true));
    let [guild, stats, items] = c.ad_parts(d, t);
    for (i, (_, _, text, style)) in char_page(c, d, t).into_iter().enumerate() {
        v.push((text, style == 1));
        match i {
            // After Stats A/D, the total.
            15 => v.extend([(s(0x5d2b_9259), true), (format!("{}/{}", vb_str(guild.0 + stats.0 + items.0), vb_str(guild.1 + stats.1 + items.1)), false)]),
            23 => v.extend([(String::new(), true), (String::new(), true)]),
            // After the stats, each guild's A/D and the abilities' lead guilds.
            30 => {
                v.extend([(String::new(), true), (s(0x8592_799c), true)]);
                v.extend((0..d.guilds.len()).filter(|&g| c.levels[g] > 0).map(|g| {
                    let [a, b] = c.guild_ad_of(d, g);
                    (format!("{} ({}) {a}/{b}", d.guilds[g].name, c.levels[g]), false)
                }));
                v.extend([(String::new(), true), (s(0xda79_fbcb), true)]);
                v.extend((0..game::ABILITIES.len()).filter(|&a| c.ability(d, a) > 0.0).map(|a| (format!("{} ({})", s(game::ABILITIES[a]), d.guilds[c.ability_guild(d, a)].name), false)));
                v.push((String::new(), true));
            }
            _ => {}
        }
    }
    v.extend([(String::new(), true), (s(0x895a_7818), true), (String::new(), true)]);
    v.into_iter().map(|(text, bold)| if bold { format!("{text}\r\n") } else { format!("\t{text}\r\n") }).collect()
}

/// The Guild tab (sub151C case 7): the guilds joined with their levels, the Hall's three
/// skill indexes, the current guild, and each ability's rating and the guild it is from.
fn guild_page(c: &Character, d: &GameData) -> Lines {
    let s = |k: u32| d.t(k).to_string();
    let mut v = vec![(2, 1, s(0x84f9_3769), 1)];
    let joined: Vec<usize> = (0..d.guilds.len()).filter(|&g| c.levels[g] > 0).collect();
    let n = joined.len() as i32;
    v.extend(joined.iter().enumerate().map(|(r, &g)| (r as i32 + 3, 2, format!("{} ({})", d.guilds[g].name, c.levels[g]), 0)));
    v.push((n + 4, 1, s(0x46a1_32cc), 1));
    for (r, (which, k)) in [(hall::FIGHTER, 0x3f60_ff39), (hall::MAGIC, 0x383b_7967), (hall::THIEF, 0x8960_6a13)].into_iter().enumerate() {
        v.push((n + 5 + r as i32, 2, format!("{}{}", hall::index(c, d, which), s(k)), 0));
    }
    v.extend([(n + 9, 1, s(0x20d1_e401), 1), (n + 10, 2, d.guilds[c.guild].name.clone(), 0), (2, 11, s(0x86d3_86ae), 1)]);
    for (i, &name) in game::ABILITIES.iter().enumerate() {
        let r = 3 * i as i32 + 3;
        v.push((r, 12, s(name), 1));
        v.push((r + 2, 13, format!("{}{}{}", (c.ability(d, i).round() as i64).max(1), s(0x5616_fb49), d.guilds[c.ability_guild(d, i)].name), 2));
    }
    v
}

/// The Look tab (fn09A4(1), mdrmazLookAround): everyone in the room, by name, guild,
/// level and hits.
fn look_page(g: &Game, d: &GameData) -> Lines {
    let mut v = Vec::new();
    for (n, m) in g.party.iter().enumerate() {
        let row = n as i32 + 3;
        v.extend([(row, 1, m.name.clone(), 3), (row, 9, d.guilds[m.guild].name.clone(), 0), (row, 15, m.level().to_string(), 0), (row, 19, m.hp.max(0).to_string(), 0)]);
    }
    v
}

/// The Misc tab's page other than an item's.
fn misc_page(g: &Game, d: &GameData, sel: usize, p: Page) -> Lines {
    match p {
        Page::Spell(s) => spell_page(&g.party[sel], d, s),
        Page::Comp(o, k) => g.party.get(o).and_then(|m| m.companions.get(k).map(|c| companion_page(d, m, c, Some(k)))).unwrap_or_default(),
        Page::Store(m, align, id) => companion_page(d, &g.party[sel], &Companion { monster: m, hp: 0, max_hp: 0, bind: 0, id, align: Some(align), name: String::new() }, None),
    }
}

/// Prints `lines` on the character window's picture, a companion's portrait at its top
/// right as the original blits it.
fn paint_lines(v: &mut View, lines: Lines, pic: Option<(egui::TextureId, Rect)>) {
    v.paint("picTabPicture", move |p, r, s| {
        if let Some((tex, uv)) = pic {
            p.image(tex, Rect::from_min_size(pos2(r.right() - 75.0 * s, r.top() + 15.0 * s), vec2(60.0, 60.0) * s), uv, Color32::WHITE);
        }
        for (row, col, text, style) in &lines {
            let fam = egui::FontFamily::Name(if *style == 1 { "ms1" } else if *style == 2 { "ms2" } else { "ms0" }.into());
            let at = r.min + vec2(*col as f32 * 6.0, (*row - 1) as f32 * 13.0) * s;
            let p = if *style == 3 { p.with_clip_rect(Rect::from_min_size(at, vec2(48.0, 13.0) * s).intersect(p.clip_rect())) } else { p.clone() };
            p.text(at, egui::Align2::LEFT_TOP, text, egui::FontId::new(11.0 * s, fam), Color32::BLACK);
        }
    });
}

/// `base(n)`'s index n, for a control key.
fn index_of(k: Option<&str>, base: &str) -> Option<usize> {
    k?.strip_prefix(base)?.strip_prefix('(')?.strip_suffix(')')?.parse().ok()
}

/// Status letters as the party window shows them.
fn status(m: &game::Character) -> String {
    if m.life != Life::Alive {
        return "Dead".into();
    }
    let s = &m.status;
    let ail: String = [(s.poison > 0, "Po"), (s.disease > 0, "Di"), (s.paralysis > 0, "Pa"), (s.stoned, "St")].iter().filter(|x| x.0).map(|x| x.1).collect();
    if ail.is_empty() { "OK".into() } else { ail }
}

impl App {
    fn member(&self) -> usize {
        self.game.as_ref().map_or(0, |g| self.sel.min(g.party.len() - 1))
    }

    /// Play Time (sub168B): the time since the window was last drawn goes to everyone.
    fn play_clock(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if let (Some(last), Some(g)) = (self.played.replace(now), self.game.as_mut()) {
            for m in &mut g.party {
                m.play_secs += (now - last).max(0.0);
            }
        }
    }

    /// The Misc tab brought forward with a page (sub150A).
    fn show_page(&mut self, desk: &mut Desk, p: Page) {
        self.info = None;
        self.page = Some(p);
        desk.state("frmCharStat1", "tabStatTab").tab = 6;
        desk.active = Some("frmCharStat1".into());
    }

    /// A member's companion's Info page (picCompanion_DblClick): knowing it better now
    /// (fn121C) keeps the better ID level.
    pub(crate) fn companion_info(&mut self, desk: &mut Desk, d: &GameData, owner: usize, k: usize) {
        let Some(g) = self.game.as_mut() else { return };
        let Some(id) = g.party.get(owner).and_then(|m| m.companions.get(k)).map(|c| ddj_rules::monsters::companion_id(&g.party[owner], d, c.monster)) else { return };
        let c = &mut g.party[owner].companions[k];
        c.id = c.id.min(id);
        self.show_page(desk, Page::Comp(owner, k));
    }

    /// A creature in Confinement's stock on the companion Info page ("STORE: Name").
    pub(crate) fn creature_info(&mut self, desk: &mut Desk, monster: usize, align: i16, id: u8) {
        self.show_page(desk, Page::Store(monster, align, id));
    }

    /// A spell's Info page (cmdInfo_Click).
    pub(crate) fn spell_info(&mut self, desk: &mut Desk, s: usize) {
        self.show_page(desk, Page::Spell(s));
    }

    /// The experience and quest report (F5, the toolbar's Guild Experience Information;
    /// sub151C case 2): what the next level wants into Messages, then the quest.
    pub(crate) fn experience_report(&mut self, d: &GameData, t: &Tuning) {
        let sel = self.member();
        let Some(g) = self.game.as_mut() else { return };
        let c = &g.party[sel];
        let (level, xp) = (c.level(), c.xp[c.guild]);
        let gold = commas(Tuning::level_gold(level, d.guilds[c.guild].gold_factor));
        let pin = t.xp_needed(level + 1, d.races[c.race].xp_factor, d.guilds[c.guild].xp_factor).saturating_sub(1);
        let tail = format!("{gold}{}{}.", d.t(0xd9c5_13c4), vb_str(level + 1));
        let need = c.xp_needed(d, t);
        let line = match () {
            _ if xp < need => format!("{}{}{}{tail}", d.t(0x9ca1_2838), commas(need - xp), d.t(0x0166_73b9)),
            _ if xp >= pin => format!("{}{tail}", d.t(0x8c05_a599)),
            _ => format!("{}{}{}{tail}", d.t(0x9ca1_2838), commas(pin - xp), d.t(0xff8d_c4d7)),
        };
        let quest = match (c.quest, c.quest_item) {
            (Some(m), _) => Some(format!("{}{}.", d.t(0x6119_fc50), d.monsters[m].name)),
            (_, Some(it)) => Some(format!("{}{}.", d.t(0x4bc8_33ad), d.items[it].name)),
            _ if c.quest_done.is_some() => Some(d.t(0xb1b1_be03).to_string()),
            _ => None,
        };
        g.log.push(line);
        g.log.extend(quest);
    }

    /// The character window: its tabs fill the stat rows the original loaded at run time,
    /// or print on its picture.
    pub(crate) fn stats_window(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, t: &Tuning) {
        const F: &str = "frmCharStat1";
        // An item asked about since replaces the page shown before.
        if self.info.is_some() {
            self.page = None;
        }
        self.play_clock(ctx);
        let sel = self.member();
        let g = self.game.as_ref().unwrap();
        let c = &g.party[sel];
        let tab = desk.state(F, "tabStatTab").tab;
        let mut v = View::default();
        v.caption = Some(format!("\"{}\"", c.name));
        // Char, Guild, Look and Misc print on the picture (tabStatTab_Switch); Misc shows
        // the item, spell or companion asked about last.
        let page = match tab {
            2 => Some(char_page(c, d, t)),
            3 => Some(guild_page(c, d)),
            4 => Some(look_page(g, d)),
            6 => Some(match (self.info, self.page) {
                (Some((item, align, id)), _) => item_info(d, item, align, id),
                (None, Some(p)) => misc_page(g, d, sel, p),
                _ => Vec::new(),
            }),
            _ => None,
        };
        let portrait = match self.page.filter(|_| tab == 6 && self.info.is_none()) {
            Some(Page::Comp(o, k)) => g.party.get(o).and_then(|m| m.companions.get(k)).map(|c| c.monster),
            Some(Page::Store(m, ..)) => Some(m),
            _ => None,
        };
        let pic = portrait.zip(self.art.as_ref()).map(|(m, a)| a.portrait(d.monsters[m].picture));
        v.show("elaTabFrame(0)", tab < 2).show("elaTabFrame(1)", tab == 5).show("picTabPicture", page.is_some());
        if let Some(lines) = page {
            paint_lines(&mut v, lines, pic);
        }
        if desk.touch {
            v.tab_height("tabStatTab", 26.0);
            for k in ["elaTabFrame(0)", "elaTabFrame(1)"] {
                let r = desk.rect(F, k);
                v.rect(k, [r[0], r[1] + 12, r[2], r[3] - 12]);
            }
        }
        let (a, df) = c.att_def(d, t);
        let rows: Vec<(String, String)> = match tab {
            // sub08A9: the spell level is half the guild level, rounded up; the stats with
            // the worn modifiers.
            0 => {
                let mut r: Vec<(String, String)> = [
                    (0x8ecb_e13c, c.age().to_string()),
                    (0xcdfb_acee, format!("{}/{}", commas(c.sp), commas(c.max_sp(d, t)))),
                    (0x24e4_7b2b, magic::spell_level(c.level()).max(1).to_string()),
                    (0xcae5_49bb, format!("{}/{}", commas(c.hp), commas(c.max_hp))),
                    (0x26cb_6418, format!("{a}/{df}")),
                    (0xace3_9749, commas(c.xp[c.guild])),
                    (0x6c94_b6b3, commas(c.gold)),
                ]
                .into_iter()
                .map(|(k, v)| (d.t(k).to_string(), v))
                .collect();
                for (i, &n) in game::STAT_NAMES.iter().enumerate() {
                    r.push((d.t(n).into(), c.stat(d, i).to_string()));
                }
                r
            }
            // As the original: each resistance (the race's, or an item's or spell's) or " -".
            1 => std::iter::once((d.t(0xe0be_bc84).into(), String::new()))
                .chain(game::RESISTANCES.iter().enumerate().map(|(i, &n)| {
                    let r = ddj_rules::monsters::resist(c, d, i);
                    (d.t(n).into(), if r > 0 { format!("{r}%") } else { d.t(0xa4c5_9e16).into() })
                }))
                .collect(),
            _ => Vec::new(),
        };
        // Form_Resize: thirteen rows, half-row gaps after Age and Spell Level, a full
        // one (and the border) before the stats.
        let (s0, i0) = (desk.rect(F, "lblStat(0)"), desk.rect(F, "lblStatInfo(0)"));
        let (h, half) = (s0[3], s0[3] / 2);
        let mut top = s0[1];
        for i in 0..13u16 {
            if i > 0 {
                // The resistances: a half row under the heading, then one block.
                top += h + match (tab, i) {
                    (1, 1) | (0 | 2.., 1 | 3) => half,
                    (0 | 2.., 7) => 2 * half,
                    _ => 0,
                };
            }
            // Resist. reuses the rows with a wider value column.
            let stat = if tab != 0 { [s0[0] - 40, top, s0[2] + 40, h] } else if i >= 7 { [i0[0] + i0[2], top, 27, h] } else { [s0[0], top, s0[2], h] };
            if i == 7 {
                v.rect("elaBorder", [5, top - (h as f32 / 1.2) as i32, 227, 8]);
            }
            if i == 0 || i == 6 {
                v.rect(&format!("lblStat({i})"), stat);
            } else {
                v.clone_rect("lblStat(0)", i, stat);
            }
            if i > 0 {
                v.clone_rect("lblStatInfo(0)", i, [i0[0], top, i0[2], h]);
            } else if tab == 1 {
                v.rect("lblStatInfo(0)", [i0[0], top, stat[0] + stat[2] - i0[0], h]);
            }
            let (name, value) = rows.get(usize::from(i)).cloned().unwrap_or_default();
            v.text(&format!("lblStatInfo({i})"), name).text(&format!("lblStat({i})"), value);
            // A stat bold once the natural value reaches the race's maximum + 5.
            if i >= 7 {
                v.bold(&format!("lblStat({i})"), tab == 0 && c.stats[usize::from(i) - 7] >= d.races[c.race].stat_max[usize::from(i) - 7] + 5);
            }
        }
        v.show("elaBorder", tab == 0);
        v.show("lblStat(0)", tab != 1);
        // The ailments (lblSpecial, sub08A9 case 12), one fixed row each, beside the stats.
        let sp = desk.rect(F, "lblSpecial(0)");
        let first = s0[1] + 6 * h + 2 * half + 2 * h;
        let on = [c.status.poison > 0, c.status.disease > 0, c.status.paralysis > 0, c.levitates(d), c.unseen(d), c.sees_invisible(d), c.protected(d)];
        for (i, (on, name)) in on.into_iter().zip(AILMENTS).enumerate() {
            let k = format!("lblSpecial({i})");
            let r = [sp[0], first + h * i as i32, sp[2], sp[3]];
            if i == 0 {
                v.rect(&k, r);
            } else {
                v.clone_rect("lblSpecial(0)", i as u16, r);
            }
            v.text(&k, d.t(name)).show(&k, on && tab == 0);
        }
        v.text("lblRaceInfo", format!("{} {} ({})", d.t(game::SEXES[usize::from(c.female)]), d.races[c.race].name, d.t(game::ALIGNMENTS[usize::from(c.alignment)])));
        v.text("lblGuildInfo", format!("{} ({})", d.guilds[c.guild].name, c.level()));
        // "Character 2 of 3", or "You are Alone".
        v.text("elaGroupInfo", if g.party.len() > 1 { format!("{} {}{} {}", d.t(0xec73_40b0), sel + 1, d.t(0xd274_8962), g.party.len()) } else { d.t(0xb952_9b0d).into() });
        // Buffers (mdcharShowBuffer): "1. (Nothing)", "2. Item #3. Potion", or "3. "Fire
        // Ball"" with its spell points ("?" when none).
        let b0 = desk.rect(F, "lblBuffer(0)");
        for i in 0..10u16 {
            if i > 0 {
                v.clone_rect("lblBuffer(0)", i, [b0[0], b0[1] + b0[3] * i32::from(i), b0[2], b0[3]]);
                v.clone_rect("lblBufferStat(0)", i, [desk.rect(F, "lblBufferStat(0)")[0], b0[1] + b0[3] * i32::from(i), 24, b0[3]]);
            }
            let (text, stat) = match c.buffers[usize::from(i)] {
                Some(game::Buf::Item(it)) => match c.items.iter().position(|h| h.item == it) {
                    Some(s) => (format!("{}{}. {}", d.t(0x8896_dc63), s + 1, magic::item_name(d, &c.items[s])), String::new()),
                    None => (d.t(0x02f8_b523).into(), String::new()),
                },
                Some(game::Buf::Spell(s)) => (format!("\"{}\"", d.spells[s].name), match magic::sp_cost(c, d, s) { 0 => "?".into(), n => n.to_string() }),
                None => (d.t(0x02f8_b523).into(), String::new()),
            };
            v.text(&format!("lblBuffer({i})"), format!("{}. {text}", i + 1)).text(&format!("lblBufferStat({i})"), stat);
        }
        let ev = desk.window(ctx, F, v, false);
        if let Some((k, Drag(kind, m, x))) = ev.dropped.clone()
            && m == sel
            && let Some(i) = ["lblBuffer(", "lblBufferStat("].iter().find_map(|b| k.strip_prefix(b)).and_then(|r| r.trim_end_matches(')').parse::<usize>().ok()).filter(|&i| i < 10)
            && let Some(g) = self.game.as_mut()
        {
            let c = &mut g.party[sel];
            match kind {
                1 => c.buffers[i] = c.items.get(x).map(|h| game::Buf::Item(h.item)),
                3 => c.buffers[i] = Some(game::Buf::Spell(x)),
                _ => {}
            }
            self.persist();
        }
        // A buffer clicked in the dungeon (lblBuffer_Click) is used as the dungeon's
        // buffer buttons use it.
        if let Some(i) = ev.index("lblBuffer").map(usize::from)
            && let Some(b) = self.game.as_ref().filter(|g| g.party[sel].pos.floor > 0).map(|g| g.party[sel].buffers[i])
        {
            match b {
                Some(game::Buf::Spell(s)) => self.cast_spell(desk, d, t, sel, s),
                Some(game::Buf::Item(it)) => {
                    let g = self.game.as_mut().unwrap();
                    if g.party[sel].items.iter().any(|h| h.item == it) {
                        magic::use_item(g, d, t, sel, it);
                    }
                }
                None => {}
            }
            self.persist();
        }
    }

    /// Objects & Spells: the items list (drag them to the store), the spells, and the
    /// companions.
    pub(crate) fn objects_window(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, t: &Tuning) {
        const F: &str = "frmCharStat3";
        let sel = self.member();
        let tab = desk.state(F, "tabItemTab").tab;
        let g = self.game.as_ref().unwrap();
        let c = &g.party[sel];
        let mut v = View::default();
        for i in 0..3 {
            v.show(&format!("elaTabFrame({i})"), tab == i);
        }
        // Clear of the touch screen's thicker scroll bar.
        for i in (0..4).filter(|_| desk.touch) {
            let r = desk.rect(F, &format!("cmdCommand({i})"));
            v.rect(&format!("cmdCommand({i})"), [r[0] - 9, r[1], r[2], r[3]]);
        }
        // Items: sixteen-pixel rows in a strip that the scroll bar slides.
        let item = desk.rect(F, "lblItem(0)");
        let rows = 10usize;
        let top = desk.state(F, "vsbItems").top;
        let picked = desk.state(F, "items").sel.filter(|&i| i < c.items.len());
        // All forty slots, numbered, as the original lists them.
        const SLOTS: usize = 40;
        let top = top.min(SLOTS - rows);
        v.rect("elaItemFrame", [0, 1, 233, 168]).rect("picItems", [0, -(top as i32) * item[3], 400, item[3] * SLOTS as i32 + 2]);
        for i in 0..SLOTS {
            let (k, ks) = (format!("lblItem({i})"), format!("lblItemStatus({i})"));
            if i > 0 {
                v.clone_rect("lblItem(0)", i as u16, [item[0], item[1] + item[3] * i as i32, item[2], item[3]]);
                v.clone_rect("lblItemStatus(0)", i as u16, [2, item[1] + item[3] * i as i32, 14, 15]);
            }
            // sub0F61: "¤" for a worn item; known in full, bold with charges and italic
            // when cursed; the one picked in blue (lblItem_Click).
            let h = c.items.get(i);
            let known = h.filter(|h| h.id == 0);
            v.text(&k, format!("{}. {}", i + 1, h.map_or(String::new(), |h| magic::item_name(d, h)))).text(&ks, if h.is_some_and(|h| h.equipped) { "\u{a4}" } else { "" });
            v.bold(&k, known.is_some_and(|h| d.items[h.item].w(13) > 0 || h.charges > 0)).italic(&k, known.is_some_and(|h| d.items[h.item].w(40) != 0));
            if h.is_some() {
                v.drag(&k, Drag(1, sel, i));
            }
            v.scroll(&k, "vsbItems", item[3] as f32, SLOTS - rows);
            if picked == Some(i) {
                v.fore(&k, BLUE);
            }
        }
        // Spells: the classes the guilds teach (sub1602), and five rows of the chosen
        // class's known spells in the light-yellow box (cmbClass_Click, sub2424).
        let classes = magic::classes(c, d);
        let cl = desk.state(F, "cmbClass").sel.filter(|&i| i < classes.len()).unwrap_or(0);
        desk.state(F, "cmbClass").sel = Some(cl);
        let names = if classes.is_empty() { vec![d.t(0xdc25_7181).into()] } else { classes.iter().map(|&k| d.t(library::CLASSES[k as usize]).to_string()).collect() };
        v.items("cmbClass", names).enable("cmbClass", !classes.is_empty());
        let known: Vec<usize> = magic::known(c, d).into_iter().filter(|&s| classes.get(cl) == Some(&d.spells[s].class)).collect();
        let n0 = desk.rect(F, "lblName(0)");
        let stop = desk.state(F, "vsbSpells").top.min(known.len().saturating_sub(5));
        let spick = desk.state(F, "spells").sel.filter(|s| known.contains(s));
        for r in 0..5usize {
            let row = known.get(stop + r).copied();
            let info = row.and_then(|s| magic::row(c, d, s));
            let bold = row.is_some_and(|s| magic::castable(c, d, t, s));
            for base in ["lblName", "lblGuild", "lblLevel", "lblPoints"] {
                let b = desk.rect(F, &format!("{base}(0)"));
                if r > 0 {
                    v.clone_rect(&format!("{base}(0)"), r as u16, [b[0], b[1] + n0[3] * r as i32, b[2], b[3]]);
                }
                v.scroll(&format!("{base}({r})"), "vsbSpells", n0[3] as f32, known.len().saturating_sub(5)).bold(&format!("{base}({r})"), bold);
                // The picked row's four labels in blue (lblName_MouseDown).
                if row.is_some() && row == spick {
                    v.fore(&format!("{base}({r})"), BLUE);
                }
            }
            let name = match row {
                Some(s) => d.spells[s].name.clone(),
                None if r == 0 && known.is_empty() => d.t(0x79ad_330f).into(),
                None => String::new(),
            };
            v.text(&format!("lblName({r})"), name);
            if let Some(s) = row {
                v.drag(&format!("lblName({r})"), Drag(3, sel, s));
            }
            let points = row.map_or(String::new(), |s| match magic::sp_cost(c, d, s) { n if n > 999 => d.t(0xe22c_13cd).into(), n => n.to_string() });
            let guild = info.map_or(String::new(), |(g, _)| d.guilds[g].name.chars().take(3).collect());
            v.text(&format!("lblGuild({r})"), guild).text(&format!("lblLevel({r})"), info.map_or(String::new(), |(_, l)| l.to_string())).text(&format!("lblPoints({r})"), points);
        }
        // Companions (sub0B82): "1. (Giant Centipede)" or `1. "Name"`, "No Companions";
        // the buttons 1-4, right to left from the form's, live for the slots held.
        let comps = &c.companions;
        let b = desk.rect(F, "cmdCompanion(0)");
        for k in 0..4usize {
            let key = format!("cmdCompanion({k})");
            let r = [b[0] - b[2] * (3 - k as i32), b[1], b[2], b[3]];
            if k == 0 {
                v.rect(&key, r);
            } else {
                v.clone_rect("cmdCompanion(0)", k as u16, r);
            }
            v.text(&key, (k + 1).to_string()).enable(&key, k < comps.len());
            let comp = comps.get(k);
            v.show(&format!("picCompanion({k})"), comp.is_some()).show(&format!("lblCompName({k})"), comp.is_some()).show(&format!("lblCompHits({k})"), comp.is_some());
            if let Some(cp) = comp {
                let label = if cp.name.trim().is_empty() { format!("{}{}{})", k + 1, d.t(0x08a0_86b1), d.monsters[cp.monster].name) } else { format!("{}. \"{}\"", k + 1, cp.name.trim()) };
                v.text(&format!("lblCompName({k})"), label).text(&format!("lblCompHits({k})"), format!("{}\\{}", cp.hp, cp.max_hp));
                if let Some(a) = &self.art {
                    let (id, uv) = a.portrait(d.monsters[cp.monster].picture);
                    v.pic(&format!("picCompanion({k})"), id, uv);
                }
                v.drag(&format!("picCompanion({k})"), Drag(2, sel, k));
            }
        }
        if comps.is_empty() {
            v.show("lblCompName(0)", true).text("lblCompName(0)", d.t(0xde86_2cd9));
        }
        // What it carries (mdrcharShowCharry): a character, else a dead companion.
        let carry = match (&c.carrying, comps.iter().position(|x| x.hp <= 0)) {
            (Some(b), _) => format!("{}\"{}\"", d.t(0x0f83_6388), b.name),
            (None, Some(k)) => format!("{}{}.", d.t(0x0f83_6388), comp_label(d, &comps[k], k)),
            _ => String::new(),
        };
        v.text("lblCarryInfo", carry);
        let mut ev = desk.window(ctx, F, v, false);
        self.pressed(F, &mut ev);
        let mut acted = ev.clicked.is_some() || ev.double.is_some() || ev.dropped.is_some() || ev.right.is_some();
        // An item dragged from the bank's list comes back into the pack.
        if let Some((_, Drag(6, m, k))) = ev.dropped.clone()
            && m == sel
            && let Some(g) = self.game.as_mut()
        {
            match g.party[sel].unstash(d, k) {
                Ok(()) => g.retrieved(d, sel),
                Err(e) => self.boxes.push((String::new(), e)),
            }
            desk.state("frmCityBank", "lstItems").sel = None;
        }
        // Items: a click picks a slot, a double click uses it (lblItem_DblClick); one
        // dragged onto another slot changes places with it, onto a button presses it
        // (cmdCommand_DragDrop).
        let held = self.game.as_ref().unwrap().party[sel].items.len();
        let mut cmd = ev.index("cmdCommand");
        if let Some(i) = index_of(ev.clicked.as_deref(), "lblItem") {
            desk.state(F, "items").sel = (i < held).then_some(i);
        }
        if let Some(i) = index_of(ev.double.as_deref(), "lblItem").filter(|&i| i < held) {
            desk.state(F, "items").sel = Some(i);
            cmd = Some(1);
        }
        if let Some((k, Drag(1, m, from))) = ev.dropped.clone()
            && m == sel
        {
            if let Some(to) = index_of(Some(k.as_str()), "lblItem") {
                self.game.as_mut().unwrap().party[sel].swap_items(from, to);
                desk.state(F, "items").sel = Some(to.min(held - 1));
            } else if let Some(n) = index_of(Some(k.as_str()), "cmdCommand") {
                desk.state(F, "items").sel = Some(from);
                cmd = Some(n as u16);
            }
        }
        let g = self.game.as_mut().unwrap();
        let picked = desk.state(F, "items").sel.filter(|&i| i < g.party[sel].items.len());
        let mut msg = String::new();
        // Nothing while paralysed (@2347[2]).
        match (cmd.filter(|_| g.party[sel].status.paralysis == 0), picked) {
            (Some(0), Some(i)) => {
                msg = g.party[sel].toggle_equip(d, i).err().unwrap_or_default();
                desk.state(F, "items").sel = Some((i + 1).min(SLOTS - 1));
            }
            (Some(1), _) if g.party[sel].pos.floor == 0 => msg = d.t(0x4464_4dc6).into(),
            (Some(1), Some(i)) => {
                let it = g.party[sel].items[i].item;
                magic::use_item(g, d, t, sel, it);
            }
            // The hands can't be dropped; nothing is said.
            (Some(2), Some(0)) => {}
            // As the original: guild items stay, else it asks (a cursed one worn is refused
            // after, Deed::Drop).
            (Some(2), Some(i)) => {
                let h = &g.party[sel].items[i];
                if (500..512).contains(&d.items[h.item].w(10)) {
                    msg = d.t(0xd36b_3441).into();
                } else {
                    self.dialog = Some(Dialog::Confirm(format!("{}{}?", d.t(0x4663_7a95), magic::item_name(d, h)), Deed::Drop(sel, i)));
                }
            }
            (Some(3), Some(i)) => {
                let h = &g.party[sel].items[i];
                App::show_info(&mut self.info, desk, h.item, h.align, h.id);
            }
            _ => {}
        }
        // Spells: a click on any column picks the row and fills the box, a double click
        // casts it (lblName_DblClick); a spell dropped on the box fills it.
        let cols = ["lblName", "lblGuild", "lblLevel", "lblPoints"];
        let at = |k: Option<&str>| cols.iter().find_map(|b| index_of(k, b)).and_then(|r| known.get(stop + r).copied());
        let mut fill = at(ev.clicked.as_deref());
        if fill.is_some() {
            desk.state(F, "spells").sel = fill;
        }
        let (mut cast, mut to_cast) = (ev.click("cmdCast"), None);
        if let Some(s) = at(ev.double.as_deref()) {
            (fill, cast) = (Some(s), true);
        }
        if let Some((k, Drag(3, _, s))) = ev.dropped.clone()
            && k == "txtSpell"
        {
            fill = Some(s);
        }
        if let Some(s) = fill {
            desk.state(F, "txtSpell").text = d.spells[s].name.clone();
        }
        // In the box, Enter casts and Esc leaves (txtSpell_KeyDown).
        if desk.focus.as_deref() == Some("frmCharStat3.txtSpell") {
            let (enter, esc) = ctx.input(|i| (i.key_pressed(egui::Key::Enter), i.key_pressed(egui::Key::Escape)));
            cast |= enter;
            acted |= enter;
            if esc {
                desk.focus = None;
            }
        }
        // Cast and Info look the name up (fn16B8); Cast never in the city (cmdCast_Click).
        let typed = desk.state(F, "txtSpell").text.trim().to_string();
        let asked = |msg: &mut String, desk: &mut Desk| match find_spell(d, &typed) {
            Ok(s) => {
                desk.state(F, "txtSpell").text = d.spells[s].name.clone();
                Some(s)
            }
            Err(e) => {
                *msg = d.t(e).into();
                None
            }
        };
        if cast {
            desk.focus = None;
            if g.party[sel].pos.floor == 0 {
                msg = d.t(0x6665_f709).into();
            } else if !typed.is_empty()
                && g.party[sel].alive()
                && let Some(s) = asked(&mut msg, desk)
            {
                to_cast = Some(s);
            }
        }
        let info = (ev.click("cmdInfo") && !typed.is_empty()).then(|| asked(&mut msg, desk)).flatten();
        // Companions: 1-4 kick one out (cmdCompanion_Click); its name renames it out of a
        // fight (lblCompName_Click); a double click shows its Info, a right click in the
        // dungeon attacks it (picCompanion_MouseDown); one dragged onto another changes
        // places (picCompanion_DragDrop).
        if let Some(k) = ev.index("cmdCompanion").map(usize::from)
            && let Some(cp) = g.party[sel].companions.get(k)
        {
            if cp.hp <= 0 {
                msg = d.t(0x29fe_cfe6).into();
            } else if g.party[0].pos.floor == 0 {
                msg = d.t(0xf3d3_6578).into();
            } else {
                let mut q = format!("{}{}?", d.t(0x2e05_97a5), comp_label(d, cp, k));
                if cp.bind > 0 {
                    q = format!("{q}\n\n{}", d.t(0xb3db_92ea));
                }
                self.dialog = Some(Dialog::Confirm(q, Deed::Kick(sel, k)));
            }
        }
        let comps = &mut g.party[sel].companions;
        if let Some((key, Drag(2, m, from))) = ev.dropped.clone()
            && m == sel
            && let Some(k) = index_of(Some(key.as_str()), "picCompanion").filter(|&k| k != from)
        {
            if comps.get(k).is_none_or(|x| x.hp <= 0) || comps.get(from).is_none_or(|x| x.hp <= 0) {
                msg = d.t(0x53a3_65e8).into();
            } else {
                comps.swap(k, from);
            }
        }
        if let Some(k) = index_of(ev.right.as_deref(), "picCompanion")
            && let Some(cp) = g.party[sel].companions.get(k)
            && g.party[0].pos.floor > 0
            && cp.hp > 0
        {
            if g.party[sel].alignment == 0 && cp.alignment(d) == 0 {
                msg = d.t(0xc2b1_e7c9).into();
            } else {
                g.turn_companion(d, sel, k, true);
            }
        }
        let rename = index_of(ev.clicked.as_deref(), "lblCompName").filter(|&k| g.fight.is_none() && k < g.party[sel].companions.len());
        let shown = index_of(ev.double.as_deref(), "picCompanion").filter(|&k| k < g.party[sel].companions.len());
        if let Some(k) = rename {
            desk.st.retain(|key, _| !key.starts_with("frmInteract."));
            self.dialog = Some(Dialog::CompName(sel, k));
        }
        if let Some(k) = shown {
            self.companion_info(desk, d, sel, k);
        }
        if let Some(s) = info {
            self.spell_info(desk, s);
        }
        if acted {
            self.say(msg);
            self.persist();
        }
        if let Some(s) = to_cast {
            self.cast_spell(desk, d, t, sel, s);
        }
    }

    /// "New Name?" for member i's companion k (lblCompName_Click, COMPNAME: 15
    /// characters); a blank one takes the name away.
    pub(crate) fn comp_name(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, i: usize, k: usize) -> bool {
        const F: &str = "frmInteract";
        let Some(comp) = self.game.as_ref().and_then(|g| g.party.get(i)).and_then(|m| m.companions.get(k)) else { return true };
        let mut v = View::default();
        v.caption = Some(format!("{}{}", d.t(0x2455_44d2), comp_label(d, comp, k)));
        v.text("lblQuestion", d.t(0x5270_e8b5));
        let typed = &mut desk.state(F, "txtQuestion").text;
        *typed = typed.chars().take(15).collect();
        let ev = desk.window(ctx, F, v, true);
        if ev.click("cmdOK") || ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
            let name = std::mem::take(&mut desk.state(F, "txtQuestion").text);
            if let Some(c) = self.game.as_mut().and_then(|g| g.party.get_mut(i)).and_then(|m| m.companions.get_mut(k)) {
                c.name = name.trim().to_string();
            }
            self.persist();
            return true;
        }
        ev.click("cmdCancel") || ev.closed
    }

    /// Messages: the log, newest at the bottom, since it was last cleared; a double click
    /// offers to clear it (lstMessages_DblClick).
    pub(crate) fn messages_window(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData) {
        let g = self.game.as_ref().unwrap();
        let from = desk.state("frmCharStat4", "cleared").top.min(g.log.len());
        let all: Vec<&String> = g.log[from..].iter().filter(|l| !l.is_empty()).collect();
        let lines: Vec<String> = all[all.len().saturating_sub(200)..].iter().map(|s| (*s).clone()).collect();
        // New lines scroll the list to the bottom.
        let st = desk.state("frmCharStat4", "lstMessages");
        if st.text != g.log.len().to_string() {
            st.top = usize::MAX;
            st.text = g.log.len().to_string();
            st.sel = lines.len().checked_sub(1);
        }
        let mut v = View::default();
        v.items("lstMessages", lines);
        if desk.window(ctx, "frmCharStat4", v, false).double.is_some() {
            self.dialog = Some(Dialog::Confirm(d.t(0x6fcd_6b00).into(), Deed::ClearMessages));
        }
    }

    /// Party Information: a row a member; Switch To, Options (the remake's macros) and
    /// Leave, and the remake's < > (the member shown) and Up / Down (the order).
    pub(crate) fn party_window(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, _t: &Tuning) {
        const F: &str = "frmParty";
        let g = self.game.as_ref().unwrap();
        let sel = self.member();
        let mut v = View::default();
        let row = desk.rect(F, "lblName(0)")[3];
        for (i, m) in g.party.iter().enumerate() {
            for base in ["lblName", "lblHits", "lblSpells", "lblStatus", "lblOption"] {
                if i > 0 {
                    let b = desk.rect(F, &format!("{base}(0)"));
                    v.clone_rect(&format!("{base}(0)"), i as u16, [b[0], b[1] + row * i as i32, b[2], b[3]]);
                }
            }
            let option = match (&g.fight, i) {
                (Some(f), 0) => match f.order {
                    None => "None".to_string(),
                    Some(Act::Fight(_)) => "Fight".into(),
                    Some(Act::Defend) => "Defend".into(),
                    Some(Act::Run) => "Run".into(),
                    Some(Act::Cast(s, _)) => format!("\"{}\"", d.spells[s].name),
                    Some(Act::Open) => "Open".into(),
                    Some(_) => "Other".into(),
                },
                (_, 0) => "None".into(),
                _ => "Macros".into(),
            };
            v.text(&format!("lblName({i})"), m.name.clone()).text(&format!("lblHits({i})"), format!("{}/{}", m.hp, m.max_hp)).text(&format!("lblSpells({i})"), m.sp.to_string());
            v.text(&format!("lblStatus({i})"), status(m)).text(&format!("lblOption({i})"), option);
            let well = m.alive();
            v.fore(&format!("lblName({i})"), if well { Color32::from_rgb(0, 128, 0) } else { Color32::from_rgb(192, 0, 0) });
            v.fore(&format!("lblHits({i})"), if m.hp * 2 >= m.max_hp { Color32::from_rgb(0, 128, 0) } else { Color32::from_rgb(192, 0, 0) });
            v.fore(&format!("lblStatus({i})"), if status(m) == "OK" { Color32::BLACK } else { Color32::from_rgb(192, 0, 0) });
        }
        v.enable("cmdCommand(0)", sel > 0 && g.party[sel].alive());
        let (b1, b2) = (desk.rect(F, "cmdCommand(1)"), desk.rect(F, "cmdCommand(2)"));
        // The remake's four buttons between Options and a narrower Leave.
        let leave = b2[2] / 2;
        v.rect("cmdCommand(2)", [b2[0] + b2[2] - leave, b2[1], leave, b2[3]]);
        let unit = (b2[0] + b2[2] - leave - b1[0] - b1[2] - 10) / 10;
        let (n, calm) = (g.party.len(), g.fight.is_none());
        let mut x = b1[0] + b1[2] + 2;
        for (k, cap, wide, on) in [(3, "<", 2, n > 1), (4, ">", 2, n > 1), (5, "Up", 3, calm && sel > 1), (6, "Down", 3, calm && sel > 0 && sel + 1 < n)] {
            v.clone_rect("cmdCommand(0)", k, [x, b1[1], unit * wide, b1[3]]);
            v.text(&format!("cmdCommand({k})"), cap).enable(&format!("cmdCommand({k})"), on);
            x += unit * wide + 2;
        }
        let mut ev = desk.window(ctx, F, v, false);
        self.pressed(F, &mut ev);
        // A row double-clicked is Switch To (lblName_DblClick).
        let double = ev.double.as_deref().and_then(|k| ["lblName", "lblHits", "lblSpells", "lblStatus", "lblOption"].iter().find_map(|b| k.strip_prefix(b))).and_then(|k| k.trim_matches(['(', ')']).parse::<usize>().ok());
        for base in ["lblName", "lblHits", "lblSpells", "lblStatus", "lblOption"] {
            if let Some(i) = ev.index(base) {
                self.sel = usize::from(i);
            }
        }
        let g = self.game.as_mut().unwrap();
        // An item, or a bank item, dropped on a row goes to that member (lblName_DragDrop);
        // not in a hostile fight.
        if let Some((k, Drag(kind @ (1 | 6), from, slot))) = ev.dropped.clone()
            && let Some(to) = k.split_once('(').and_then(|(_, i)| i.trim_end_matches(')').parse::<usize>().ok()).filter(|&to| to < n && from < n)
        {
            if g.fight.as_ref().is_some_and(|f| !f.peaceful) {
                g.log.push(d.t(0xc8e0_6f01).into());
            } else if kind == 6 {
                // From the bank to the pack, then on to the row's member.
                match g.party[from].unstash(d, slot) {
                    Err(e) => self.boxes.push((String::new(), e)),
                    Ok(()) if to != from => {
                        let last = g.party[from].items.len() - 1;
                        g.give_to(d, from, to, 0, Some(last));
                    }
                    Ok(()) => g.retrieved(d, from),
                }
                desk.state("frmCityBank", "lstItems").sel = None;
            } else if to != from {
                g.give_to(d, from, to, 0, Some(slot));
            }
            self.persist();
            return;
        }
        match ev.index("cmdCommand").or(double.map(|_| 0)) {
            Some(0) => {
                g.switch_to(double.unwrap_or(sel));
                self.sel = 0;
            }
            Some(1) => self.dialog = Some(Dialog::Macros(sel)),
            Some(3) => self.sel = (sel + n - 1) % n,
            Some(4) => self.sel = (sel + 1) % n,
            Some(k @ (5 | 6)) => {
                self.sel = if k == 5 { sel - 1 } else { sel + 1 };
                g.reorder(sel, self.sel);
                self.persist();
            }
            // Leave (sub1547): not with monsters about in the dungeon, never the leader;
            // it asks first.
            Some(2) => {
                let name = format!("\"{}\"", g.party[sel].name);
                if g.pos().floor > 0 && g.fight.is_some() {
                    g.log.push(format!("{name}{}", d.t(0xb067_6081)));
                } else if sel == 0 {
                    g.log.push(d.t(0x7523_d743).into());
                } else {
                    self.dialog = Some(Dialog::Confirm(format!("{}{name}{}", d.t(0x54e0_98d6), d.t(0xfe5e_5516)), Deed::Dismiss(sel)));
                }
            }
            _ => {}
        }
    }

    /// The AutoMap: what the character playing has worked out of this level.
    pub(crate) fn automap_window(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData) {
        let g = self.game.as_ref().unwrap();
        let p = g.pos();
        let mut v = View::default();
        // The level shown: the last known while lost; with Auto Change Lev the party's,
        // else it stays (medDrawCursor).
        // With it the map turns back to the party's level as the party moves; Shift with ,
        // and . turn it a level (fn14CB).
        let follow = self.automap_floor == 0 || g.lead().panel.auto_level && p != self.automap_at;
        self.automap_at = p;
        let floor = if g.lost.level { g.lost.floor } else if follow { p.floor } else { self.automap_floor };
        self.automap_floor = floor;
        v.caption = Some(format!("{} {floor})", d.t(0x3ea0_825e)));
        let size = desk.size("frmAutoMap");
        let (w, h) = (size.x as i32, size.y as i32);
        v.show("hsbLevel", false).show("lblLevel", false).show("lblInfo", false);
        v.rect("picPicture", [0, 0, w, h]).rect("picMaze", [0, 0, w - 2, h - 2]);
        let art = self.art.as_ref();
        let blink = !self.opts.no_blink;
        v.paint("picMaze", move |pt, r, s| art::automap(pt, r, s, art, d, g, floor, blink));
        if desk.window(ctx, "frmAutoMap", v, false).closed {
            self.automap_open = false;
        }
    }
}
