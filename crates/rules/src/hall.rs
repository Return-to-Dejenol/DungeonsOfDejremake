//! The Hall of Records (MORDOR.EXE's HALL module): twelve records shared by every
//! character (saves/hall.json), started with the original's record holders. It also
//! keeps the guilds' Guildmasters, who start as the original's.

use std::{collections::BTreeMap, io, path::Path};

use ddj_extract::vfs as fs;
use serde::{Deserialize, Serialize};

use crate::{
    game::{Character, DEX, FIGHTING, THIEVING},
    mdr::{GameData, Monster},
};

const FILE: &str = "hall.json";
pub const CREATURE: usize = 6;
pub const EXPERIENCE: usize = 7;
pub const WEALTH: usize = 8;
pub const FIGHTER: usize = 9;
pub const MAGIC: usize = 10;
pub const THIEF: usize = 11;
/// What each record is for, as the game announces it (text ids).
pub const FOR: [u32; 12] = [
    0x7c15_6b09, 0xedd4_2534, 0x97d6_6ba9, 0x093a_4ee1, 0x24ef_6fb8, 0x2d96_b8b3, 0x5f5c_cc1f, 0xcff6_869e, 0xf3d2_0bbe, 0x5c2e_ddd9, 0x81c5_4cd0, 0xa905_3d9b,
];
/// The original's record holders (sub0595), by text id.
const HOLDERS: [u32; 12] = [
    0x0f17_479d, 0xc242_0a43, 0xb9f0_0312, 0x3eed_d4ac, 0xce37_a0ad, 0x0cd1_7f52, 0x0f17_479d, 0x0f17_479d, 0x0cd1_7f52, 0xa654_181f, 0xfa69_7791, 0x0cd1_7f52,
];

/// The original's Guildmasters (sub0565, "Creating GM File..."): name ids and levels.
const GM: [(u32, i64); 12] = [
    (0x0f17_479d, 64),
    (0x76ea_15a3, 56),
    (0xc88e_ee17, 62),
    (0x7d7b_b92f, 48),
    (0x3d4b_88d3, 67),
    (0xb85c_eaa6, 77),
    (0x0cd1_7f52, 56),
    (0xd59e_e0bd, 54),
    (0x46ab_c002, 52),
    (0xb1a0_a9cd, 61),
    (0x2ac3_2cba, 48),
    (0x3e9d_9cbc, 65),
];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub name: String,
    /// The stat, the monster id (record 6), or the amount.
    pub value: i64,
    /// When it was set (m/d/yyyy); none for the original's holders.
    pub date: Option<String>,
}

/// A guild log entry (MDATA9's records): the guild, the day (m/d/yyyy) and what happened.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub guild: usize,
    pub date: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hall {
    /// The guild log (sub0578's entries), oldest first.
    #[serde(default)]
    pub log: Vec<Entry>,
    /// Whether the original Guildmasters' appointments are in the log.
    #[serde(default)]
    pub seeded: bool,
    pub records: Vec<Record>,
    /// Guildmasters who took over from the original's, by guild (value: their level).
    #[serde(default)]
    pub guildmasters: BTreeMap<usize, Record>,
    /// Today (m/d/yyyy), for new records.
    #[serde(skip)]
    pub today: String,
}

impl Default for Hall {
    /// The original's records (sub0595, "Creating Hall File..."); their holders' names
    /// come from MORDOR.EXE (`holder`).
    fn default() -> Self {
        let values = [14, 15, 18, 14, 15, 17, 1, 1_322_451, 5_466_453, 17, 6, 15];
        Self {
            records: values.map(|value| Record { name: String::new(), value, date: None }).into(),
            guildmasters: BTreeMap::new(),
            today: String::new(),
            log: Vec::new(),
            seeded: false,
        }
    }
}

/// A creature's might (mdrhalGetIndexValue): attack, STR, hits, DEX, power level, and
/// 75 for each special attack and 100 for each spell class it casts.
pub fn might(m: &Monster) -> i64 {
    let base = (f64::from(m.attack) * 2.0 + f64::from(m.stats[0]) * 10.0 + f64::from(m.hp) / 10.0).round_ties_even() as i64;
    base + i64::from(m.stats[5]) * 2 + i64::from(m.power_level) + 75 * i64::from((m.specials & 0x3fff).count_ones()) + 100 * i64::from(m.spells.count_ones())
}

/// Each guild's level titles (fn126E): below each level, its title's text id.
const TITLES: [&[(u32, u32)]; 12] = [
    &[(10, 0xc4c0_f25e), (20, 0xb5ab_6d13), (30, 0xa934_371d), (40, 0x6810_2063), (50, 0xa077_c1e4), (60, 0x1264_d2a6), (80, 0x953b_38ff), (100, 0xfdae_abfd), (130, 0x8f49_c48d), (150, 0x932e_7652), (190, 0xd7b4_6046), (220, 0xec5f_01a8), (u32::MAX, 0x26dd_7cd4)],
    &[(10, 0x7409_01e3), (20, 0xcd77_8e55), (30, 0xaa09_eb22), (50, 0x7f22_88db), (70, 0xfc04_f3c1), (90, 0x3802_c4d1), (120, 0x7e59_d902), (140, 0xdde1_a55a), (160, 0x9b67_a879), (180, 0xa4a3_735d), (200, 0x39d9_472d), (230, 0x1f55_2275), (u32::MAX, 0x3399_925a)],
    &[(10, 0xd18e_660e), (20, 0x1325_cf2a), (50, 0xd2ee_4e1a), (80, 0xda70_ff51), (100, 0x3c8c_9c4d), (120, 0xd929_5f46), (150, 0xcd17_325c), (180, 0x8b74_0ac6), (210, 0x66e1_48fc), (u32::MAX, 0x48b1_fb8e)],
    &[(10, 0x9b54_4d1a), (20, 0x1a07_c0c0), (40, 0xa54b_b9bc), (70, 0x1a83_6c35), (90, 0x02e7_6eba), (120, 0x4581_2504), (120, 0xa040_2c4b), (120, 0x6818_4fc7), (150, 0x7d7b_b92f), (220, 0xcb0f_6c40), (u32::MAX, 0x60a9_fe4d)],
    &[(10, 0x9e90_48b7), (20, 0x99ee_37c2), (30, 0x211d_c110), (40, 0xd313_ff30), (50, 0x0d38_1e3d), (70, 0x8109_8388), (90, 0x8243_9c6c), (120, 0xb42d_d4ed), (150, 0xcc0d_52ed), (180, 0x56aa_a948), (210, 0xf598_6728), (u32::MAX, 0x945d_3f24)],
    &[(10, 0x9b54_4d1a), (20, 0xa978_e8bd), (30, 0x4785_03eb), (40, 0xbbd6_9a82), (60, 0x95d4_0374), (80, 0x3417_9c93), (100, 0xd29f_78de), (120, 0xded3_47ea), (140, 0x70a7_82e3), (160, 0x30da_b75b), (180, 0xda78_d2c3), (200, 0xd2bf_730c), (230, 0x6c95_946a), (u32::MAX, 0x13c0_dac6)],
    &[(10, 0x37c9_322e), (20, 0xa16d_c167), (30, 0xe64f_135a), (40, 0x211d_c110), (50, 0x0795_cee2), (60, 0x2e60_9005), (80, 0xe1e5_5903), (100, 0xe1dc_d675), (120, 0xb42d_d4ed), (140, 0x8109_8388), (160, 0x2210_7c63), (180, 0x2bbb_4095), (200, 0x7dcc_bbbd), (240, 0xce7a_45a7), (u32::MAX, 0xe92f_32f9)],
    &[(10, 0x4efd_5a0d), (20, 0xa72b_8ef7), (30, 0x6279_a09b), (40, 0xe12d_0ed3), (70, 0xdcde_20d2), (100, 0xd6c9_874d), (140, 0xf8ca_6ea7), (180, 0x89e9_1f24), (220, 0xe441_ea86), (285, 0x979c_0c9b), (u32::MAX, 0x5098_fcef)],
    &[(10, 0x9b54_4d1a), (30, 0x36b7_9665), (50, 0xb3f2_6747), (80, 0x77d1_a57d), (120, 0x2814_0802), (150, 0xaa21_7f5c), (180, 0x488a_02e3), (230, 0x144c_fc55), (260, 0xcf5c_2c12), (u32::MAX, 0x7722_e11f)],
    &[(10, 0xd484_c19b), (30, 0x2e73_26a2), (50, 0x940d_3d80), (70, 0x92a4_2d78), (90, 0xddc2_6573), (120, 0xdd2c_25c9), (150, 0xd0b9_1d0d), (170, 0xaf2c_3b15), (240, 0xcdef_775c), (u32::MAX, 0x6d9c_23dd)],
    &[(10, 0x8a86_8681), (40, 0xe0b6_1e9c), (70, 0x34d7_4dc4), (100, 0x401e_bcd8), (130, 0x0368_6733), (160, 0x4218_1c2a), (190, 0x2bd3_3a93), (230, 0xaa98_a8ce), (u32::MAX, 0x3c74_4887)],
    &[(10, 0x9b54_4d1a), (30, 0xd30f_cdc9), (60, 0xc9be_8bce), (90, 0xb78f_321b), (120, 0x8885_fd58), (150, 0xb5ee_85c7), (200, 0xc11a_f940), (250, 0x3eaa_f277), (u32::MAX, 0xd40a_eba4)],
];

/// The title of a level in a guild (fn126E), e.g. "Vagrant" for a Nomad below 10.
pub fn title(d: &GameData, guild: usize, level: u32) -> &str {
    TITLES.get(guild).and_then(|t| t.iter().find(|&&(below, _)| level < below)).map_or("", |&(_, id)| d.t(id))
}

/// Fighting, spell knowledge and thieving out of 100 (mdrhalGetIndexValue).
pub fn index(c: &Character, d: &GameData, which: usize) -> i64 {
    let ab = |i| f64::from(c.ability(d, i));
    let pct = |v: f64, of: f64| (v / of * 100.0).round_ties_even() as i64;
    match which {
        FIGHTER => pct((ab(FIGHTING) + ab(2) * 0.2 + ab(1) * 0.2 + ab(3) * 0.2).round_ties_even(), 160.0),
        MAGIC => {
            let of: f64 = d.spells.iter().map(|s| f64::from(s.level) * 10.0 + 255.0).sum();
            let mut v = 0.0;
            for s in &d.spells {
                let known = (0..c.levels.len()).find(|&g| {
                    let rate = f64::from(d.guilds[g].spell_rates[s.class as usize]);
                    c.levels[g] > 0 && rate > 0.0 && f64::from(s.level) * rate <= f64::from(c.levels[g]) / 2.0 + 0.5
                });
                if let Some(g) = known {
                    v = (v + f64::from(s.level) * 10.0 + f64::from(c.levels[g]) / 2.0 + 0.5).round_ties_even();
                }
            }
            pct(v, of.max(1.0))
        }
        _ => pct((ab(THIEVING) * f64::from(c.stats[DEX])).max(1.0), 3500.0),
    }
}

impl Hall {
    pub fn load(dir: &Path, today: String) -> Self {
        let h: Option<Self> = fs::read(dir.join(FILE)).ok().and_then(|b| serde_json::from_slice(&b).ok());
        Self { today, ..h.filter(|h| h.records.len() == FOR.len()).unwrap_or_default() }
    }

    pub fn save(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)?;
        fs::write(dir.join(FILE), serde_json::to_vec(self)?)
    }

    /// mdrhalCheckRecord: a higher value takes the record. The announcement, unless the
    /// holder only bettered their own record or it was a creature.
    pub fn check(&mut self, d: &GameData, which: usize, name: &str, value: i64) -> Option<u32> {
        if !self.better(d, which, value) {
            return None;
        }
        let r = &mut self.records[which];
        let same = r.name == name;
        *r = Record { name: name.into(), value, date: Some(self.today.clone()) };
        (!same && which != CREATURE).then_some(FOR[which])
    }

    fn better(&self, d: &GameData, which: usize, value: i64) -> bool {
        let r = &self.records[which];
        if which == CREATURE {
            let m = |id| d.monsters.iter().find(|m| i64::from(m.id) == id).map_or(-1, might);
            m(value) > m(r.value)
        } else {
            value > r.value
        }
    }

    /// Takes each of `other`'s records that beats this one's (cloud saves from another device).
    pub fn merge(&mut self, d: &GameData, other: Hall) {
        for (i, r) in other.records.into_iter().enumerate().take(self.records.len()) {
            if self.better(d, i, r.value) {
                self.records[i] = r;
            }
        }
        for (g, r) in other.guildmasters {
            if self.guildmasters.get(&g).is_none_or(|m| r.value > m.value) {
                self.guildmasters.insert(g, r);
            }
        }
        for e in other.log {
            if !self.log.contains(&e) {
                self.log.push(e);
            }
        }
        self.seeded |= other.seeded;
    }

    /// Who holds record j: the original's holder until someone beats it.
    pub fn holder<'a>(&'a self, d: &'a GameData, j: usize) -> &'a str {
        match &self.records[j] {
            r if r.name.is_empty() && r.date.is_none() => d.t(HOLDERS[j]),
            r => &r.name,
        }
    }

    /// Guild g's Guildmaster and level ("" and 0 for none).
    /// An entry in guild g's log, dated today (sub0578).
    pub fn note(&mut self, g: usize, text: String) {
        self.log.push(Entry { guild: g, date: self.today.clone(), text });
    }

    /// The first log: each guild's original Guildmaster "was appointed GuildMaster."
    pub fn seed(&mut self, d: &GameData) {
        if !self.seeded {
            self.seeded = true;
            for g in 0..d.guilds.len().min(GM.len()) {
                self.note(g, format!("\"{}\"{}", d.t(GM[g].0), d.t(0x91cd_1e99)));
            }
        }
    }

    pub fn guildmaster(&self, d: &GameData, g: usize) -> (String, i64) {
        match self.guildmasters.get(&g) {
            Some(r) => (r.name.clone(), r.value),
            None => GM.get(g).map_or((String::new(), 0), |&(n, l)| (d.t(n).into(), l)),
        }
    }

    /// Every record but the creature's, for a character.
    pub fn check_all(&mut self, d: &GameData, c: &Character) -> Vec<u32> {
        let mut v: Vec<(usize, i64)> = (0..6).map(|i| (i, i64::from(c.stats[i]))).collect();
        v.push((EXPERIENCE, c.xp.iter().sum::<u64>() as i64));
        v.push((WEALTH, c.bank as i64));
        v.extend([FIGHTER, MAGIC, THIEF].map(|i| (i, index(c, d, i))));
        v.into_iter().filter_map(|(i, x)| self.check(d, i, &c.name, x)).collect()
    }
}
