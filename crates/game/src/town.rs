//! The city (frmCityMain) and its buildings, each the original's window: the General
//! Store, Guilds, Bank, Morgue, Seer and Confinement & Holding.

use ddj_rules::{
    Tuning,
    game::{CONGRATULATIONS, Character, Game, Life},
    hall, magic, monsters,
    mdr::{GameData, Words},
};
use eframe::egui::{self, Color32, Key};

use crate::{App, Deed, Dialog, Screen, stats::commas, win::{Desk, Drag, View}};

/// The picked row's colour in the stores' lists, QBColor(9) (sub26C8, sub336F).
const SEL_FORE: Color32 = Color32::from_rgb(0, 0, 255);
/// fn12D6's words for identification levels 0 to 3.
const ID_WORDS: [u32; 4] = [0x9951_9c42, 0xfb27_ac32, 0x6beb_260a, 0x6e4d_112f];
/// The alignment markers (gv077E): none, (g), (n), (e).
const MARKS: [u32; 4] = [0x6a77_18bd, 0x7e99_ca7b, 0x82af_9716, 0x8a9e_5a8d];

/// A number typed in a box, as VB's Val reads its start: a 1-based slot, made 0-based.
fn typed_slot(s: &str) -> Option<usize> {
    s.trim_start().chars().take_while(char::is_ascii_digit).collect::<String>().parse::<usize>().ok()?.checked_sub(1)
}

fn focused(desk: &Desk, f: &str, k: &str) -> bool {
    desk.focus.as_deref() == Some(format!("{f}.{k}").as_str())
}

/// Puts slot `s` in one of the stores' number boxes (txtID, txtUncurse, txtBind) with
/// its caption, as the original's KeyPress(13) does; None empties the box's hold.
fn hold(desk: &mut Desk, f: &str, k: &str, s: Option<usize>, caption: String) {
    let h = desk.state(f, &format!("{k}.held"));
    (h.sel, h.text) = (s, caption.clone());
    if s.is_some() {
        desk.state(f, k).text = caption;
    }
}

/// What a number box holds: its slot while its text is still the caption put there
/// (typing over it lets go); the caption follows the thing as services change it.
fn held(desk: &mut Desk, f: &str, k: &str, caption: impl Fn(usize) -> Option<String>) -> Option<usize> {
    let key = format!("{k}.held");
    let (s, was) = {
        let h = desk.state(f, &key);
        (h.sel?, h.text.clone())
    };
    match caption(s).filter(|_| desk.state(f, k).text == was) {
        Some(c) => {
            hold(desk, f, k, Some(s), c);
            Some(s)
        }
        None => {
            desk.state(f, &key).sel = None;
            None
        }
    }
}

/// "Search for What?" on Enter (txtSearch_KeyPress): the list scrolls to the one name
/// starting with the text (an exact name wins) and the box empties; else the box shows
/// "Not Found!" or "ambiguous!" (`sorry`) for half a second.
fn search(desk: &mut Desk, ctx: &egui::Context, d: &GameData, f: &str, sb: &str, names: &[&str], rows: usize, sorry: [u32; 2]) {
    let typed = desk.state(f, "txtSearch").text.clone();
    let key = typed.to_uppercase();
    let hits: Vec<usize> = (0..names.len()).filter(|&i| names[i].to_uppercase().starts_with(&key)).collect();
    match hits.iter().copied().find(|&i| names[i].to_uppercase() == key).or((hits.len() == 1).then(|| hits[0])) {
        Some(i) => {
            desk.state(f, sb).top = i.min(names.len().saturating_sub(rows));
            desk.state(f, "txtSearch").text.clear();
        }
        None => {
            desk.state(f, "txtSearch").text = d.t(sorry[usize::from(!hits.is_empty())]).into();
            let fl = desk.state(f, "txtSearch.flash");
            fl.text = typed;
            fl.top = ((ctx.input(|i| i.time) + 0.5) * 1000.0) as usize;
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
    }
}

/// The search box gets its text back after the half second.
fn unflash(desk: &mut Desk, ctx: &egui::Context, f: &str) {
    let now = (ctx.input(|i| i.time) * 1000.0) as usize;
    let fl = desk.state(f, "txtSearch.flash");
    if fl.top > 0 && now >= fl.top {
        fl.top = 0;
        let typed = std::mem::take(&mut fl.text);
        desk.state(f, "txtSearch").text = typed;
    }
}

/// A pack slot dropped or typed on one of the store's boxes (txtUncurse, txtID and
/// txtCombine_KeyPress): any slot past Hands; Combine adds it to its list. The Messages
/// line, if any.
fn store_box(desk: &mut Desk, d: &GameData, c: &Character, k: &str, s: Option<usize>) -> Option<String> {
    const F: &str = "frmCityStore";
    let s = s.filter(|&s| s > 0 && s < c.items.len());
    match (k, s) {
        ("txtCombine", Some(s)) => {
            let l = &mut desk.state(F, "lblCombine").text;
            *l = if l.is_empty() { (s + 1).to_string() } else { format!("{l},{}", s + 1) };
            desk.state(F, k).text.clear();
        }
        ("txtCombine", None) => {}
        ("txtID", Some(s)) if (500..512).contains(&d.items[c.items[s].item].w(10)) => {
            hold(desk, F, k, None, String::new());
            desk.state(F, k).text.clear();
            return Some(d.t(0xdb51_2bd8).into());
        }
        (_, s) => hold(desk, F, k, s, s.map_or(String::new(), |s| format!("{}. {}", s + 1, magic::item_name(d, &c.items[s])))),
    }
    None
}

/// A companion number dropped or typed on Confinement's Bind or ID box (txtBind and
/// txtID_KeyPress): the refusal's message box, if any.
fn comp_box(desk: &mut Desk, d: &GameData, g: &Game, sel: usize, k: &str, n: Option<usize>) -> Option<(String, String)> {
    const F: &str = "frmCityCStore";
    let comps = &g.party[sel].companions;
    let n = n.filter(|&n| n < comps.len());
    let refused = match (k, n) {
        ("txtBind", Some(n)) => g.rebind_offer(d, sel, n).err().map(|e| (d.t(0x3e5c_ab8c).into(), e)),
        ("txtID", Some(n)) if comps[n].hp <= 0 => Some((d.t(0x6255_8b51).into(), d.t(0x7920_a2ec).into())),
        _ => None,
    };
    let n = n.filter(|_| refused.is_none());
    hold(desk, F, k, n, n.map_or(String::new(), |n| d.monsters[comps[n].monster].name.clone()));
    if k == "txtID" && n.is_none() {
        desk.state(F, k).text.clear();
    }
    refused
}

/// A service's answer: its Messages line, or a message box queued (title, text).
fn answer(boxes: &mut Vec<(String, String)>, d: &GameData, r: Result<String, (u32, String)>) -> String {
    r.unwrap_or_else(|(title, text)| {
        boxes.push((d.t(title).into(), text));
        String::new()
    })
}

/// The buildings by the city's picture index (frmCityMain's imgPicture/lblSelection).
const PLACES: [Option<&str>; 8] = [Some("frmCityStore"), Some("frmCityBank"), Some("frmCityMorgue"), Some("frmCitySeer"), Some("frmCityGuild"), None, None, Some("frmCityCStore")];

impl App {
    /// The city window: eight pictures with their captions; the original's mnemonics
    /// also work (S, B, M, R, G, D, X, C).
    pub(crate) fn town(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, _t: &Tuning) {
        let ev = desk.window(ctx, "frmCityMain", View::default(), false);
        let typing = ctx.egui_wants_keyboard_input() || self.dialog.is_some() || self.building.is_some();
        let keys = [Key::S, Key::B, Key::M, Key::R, Key::G, Key::D, Key::X, Key::C];
        let pick = ev.index("imgPicture").or(ev.index("lblSelection")).map(usize::from).or_else(|| (!typing).then(|| ctx.input(|i| keys.iter().position(|&k| i.key_pressed(k)))).flatten());
        match pick {
            Some(5) => {
                let g = self.game.as_mut().unwrap();
                match g.enter_dungeon(d) {
                    Ok(()) => {
                        self.screen = Screen::Dungeon;
                        self.building = None;
                    }
                    Err(e) => self.say(e),
                }
            }
            // "Exit to Main Menu?" (imgPicture_Click).
            Some(6) => self.dialog = Some(Dialog::Confirm(d.t(0xa361_245f).into(), Deed::Leave)),
            Some(i) => self.building = PLACES[i],
            None => {}
        }
    }

    /// Back to the main menu from the city, saved.
    pub(crate) fn leave_city(&mut self) {
        self.persist();
        self.loaded = self.game.as_ref().map(|g| g.party[0].name.clone());
        self.game = None;
        self.building = None;
        self.screen = Screen::Menu;
    }

    /// The open building's window.
    pub(crate) fn building(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, t: &Tuning, f: &'static str) {
        if self.game.is_none() {
            return;
        }
        desk.pos.entry(f.into()).or_insert(desk.client.min);
        let closed = match f {
            "frmCityStore" => self.store(desk, ctx, d, t),
            "frmCityGuild" => self.guild(desk, ctx, d, t),
            "frmCityBank" => self.bank(desk, ctx, d),
            "frmCityMorgue" => self.morgue(desk, ctx, d),
            "frmCitySeer" => {
                let ev = desk.window(ctx, f, View::default(), false);
                if let Some(i) = ev.index("cmdCommand").filter(|&i| i != 1) {
                    self.dialog = Some(Dialog::Seer(i));
                }
                ev.click("cmdCommand(1)") || ev.closed
            }
            _ => self.confinement(desk, ctx, d),
        };
        if closed {
            self.building = None;
            self.persist();
        }
    }

    /// The General Store: buy from the stock list; drop an item from Objects & Spells on
    /// the Uncurse or Identify box, then Uncurse, ID or Sell.
    fn store(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, _t: &Tuning) -> bool {
        const F: &str = "frmCityStore";
        let sel = self.sel.min(self.game.as_ref().unwrap().party.len() - 1);
        let enter = ctx.input(|i| i.key_pressed(Key::Enter));
        unflash(desk, ctx, F);
        let g = self.game.as_mut().unwrap();
        // A slot number typed in the Uncurse, ID or Combine box and Enter (their KeyPress).
        for k in ["txtUncurse", "txtID", "txtCombine"] {
            if enter && focused(desk, F, k) {
                let s = typed_slot(&desk.state(F, k).text);
                g.log.extend(store_box(desk, d, &g.party[sel], k, s));
            }
        }
        // Every item in stock, in the file's order, with its count in each alignment
        // (none, good, neutral, evil); one in more than one alignment asks which
        // (elaItem_Click's "Select Alignment").
        g.stock(d);
        let stock: Vec<[u8; 4]> = (0..d.items.len()).map(|i| [0u8, 1, 2, 3].map(|a| g.store.count(i, a))).collect();
        let counts = |i: usize| stock[i];
        let list: Vec<usize> = (0..d.items.len()).filter(|&i| counts(i).iter().any(|&n| n > 0)).collect();
        let rows = 10usize;
        if enter && focused(desk, F, "txtSearch") {
            let names: Vec<&str> = list.iter().map(|&i| d.items[i].name.as_str()).collect();
            search(desk, ctx, d, F, "vsbItems", &names, rows, [0xc13d_eef2, 0xff60_81fd]);
        }
        let choosing = desk.state(F, "choose").sel.is_some();
        let al = desk.state(F, "align").sel.map(|a| a.min(3) as u8);
        let top = desk.state(F, "vsbItems").top.min(list.len().saturating_sub(rows));
        let picked = desk.state(F, "buy").sel.filter(|&i| list.contains(&i));
        let row0 = desk.rect(F, "elaItem(0)");
        let info0 = desk.rect(F, "elaItemInfo(0)");
        let mut v = View::default();
        for r in 0..rows {
            if r > 0 {
                v.clone_rect("elaItem(0)", r as u16, [row0[0], row0[1] + row0[3] * r as i32, row0[2], row0[3]]);
                v.clone_rect("elaItemInfo(0)", r as u16, [info0[0], info0[1] + info0[3] * r as i32, info0[2], info0[3]]);
            }
            let item = list.get(top + r).copied();
            let (k, ki) = (format!("elaItem({r})"), format!("elaItemInfo({r})"));
            v.scroll(&k, "vsbItems", row0[3] as f32, list.len().saturating_sub(rows)).scroll(&ki, "vsbItems", row0[3] as f32, list.len().saturating_sub(rows));
            // Rows the character can't use are disabled (fn110D clears pC012).
            let usable = item.is_none_or(|i| d.items[i].guilds & (1 << g.party[sel].guild) != 0);
            // " Name [charges]"; the counts "u g n e" (9 at most), or the price of an
            // unaligned store-only item (vsbItems_Change).
            let name = item.map_or(String::new(), |i| match d.items[i].w(13) {
                c if c > 0 => format!(" {} [{c}]", d.items[i].name),
                _ => format!(" {}", d.items[i].name),
            });
            v.text(&k, name).enable(&k, usable).enable(&ki, usable);
            v.text(&ki, item.map_or(String::new(), |i| {
                let n = counts(i);
                if d.items[i].level == 0 && n[0] > 0 { commas(u64::from(d.items[i].price)) } else { n.map(|n| n.min(9).to_string()).join(" ") }
            }));
            if item.is_some() && item == picked {
                v.fore(&k, SEL_FORE).fore(&ki, SEL_FORE);
            }
        }
        if list.is_empty() {
            v.text("elaItem(0)", d.t(0xefe0_4f7e));
        }
        v.show("elaAlignments", choosing);
        if let Some(i) = desk.state(F, "choose").sel {
            for a in 0..4u8 {
                v.enable(&format!("cmdAlign({a})"), g.store.count(i, a) > 0);
            }
        }
        let bought = picked.zip(al);
        v.text("elaSelectedItem", picked.map_or(String::new(), |i| format!(" {}", d.items[i].name)));
        if let Some((i, a)) = bought {
            let n = g.store.count(i, a).min(9);
            v.text("lblCost", format!("{n}{}{}", d.t(MARKS[usize::from(a)]), d.t(0x6048_43a6)));
            v.text("elaSelectedItemCost", format!(" {}", commas(g.buy_price(d, sel, i, a))));
        }
        v.enable("cmdBuy", bought.is_some() && !choosing).enable("cmdInfo", picked.is_some() && !choosing).enable("cmdExit", !choosing);
        // The pack slots held by the Uncurse and ID boxes, shown as "N. name".
        let items = g.party[sel].items.clone();
        let caption = |s: usize| items.get(s).filter(|_| s > 0).map(|h| format!("{}. {}", s + 1, magic::item_name(d, h)));
        let unc = held(desk, F, "txtUncurse", caption);
        let idd = held(desk, F, "txtID", caption);
        v.text("lblUncurse", unc.map_or(String::new(), |s| commas(ddj_rules::store::uncurse_price(d, items[s].item))));
        v.enable("cmdUncurse", unc.is_some());
        // The ID box (txtID_KeyPress): value, with a charged item's extra charges kept
        // ("(12->2)"); "? Value" until known, then the alignment and the store's count; the
        // ID cost and level; Realign to the other alignments of a known item that has them.
        let known = idd.is_some_and(|s| items[s].known());
        if let Some(s) = idd {
            let h = items[s].clone();
            let full = d.items[h.item].w(13);
            let extra = if known && magic::consumable(d, h.item) && full > 0 && h.charges > full { format!(" ({}->{})", h.charges, h.charges - full) } else { String::new() };
            let num = if known { format!("{}{}{}", d.t(MARKS[usize::from(h.align.min(3))]), g.store.count(h.item, h.align).min(9), d.t(0xcfe8_a694)) } else { d.t(0x065e_87f3).into() };
            v.text("lblValue", format!("{}{extra}", commas(g.sell_price(d, sel, s)))).text("lblValueNum", num);
            v.text("lblIDCost", if known { String::new() } else { commas(g.identify_price(d, sel, s)) }).text("lblIDLevel", d.t(ID_WORDS[usize::from(h.id.min(3))]));
            for a in 0..3u8 {
                v.enable(&format!("cmdRealign({a})"), known && d.items[h.item].long(20) > 1 && h.align != a + 1);
            }
        } else {
            for a in 0..3 {
                v.enable(&format!("cmdRealign({a})"), false);
            }
        }
        v.enable("cmdSell", idd.is_some()).enable("cmdID", idd.is_some() && !known).enable("cmdIDInfo", idd.is_some());
        // Combine: the slots dropped or typed so far, "3,5,7" (lblCombine).
        let combine = desk.state(F, "lblCombine").text.clone();
        v.text("lblCombine", combine.clone()).enable("cmdCommand(0)", !combine.is_empty());
        let ev = desk.window(ctx, F, v, false);
        if let Some(a) = ev.index("cmdAlign").filter(|_| choosing) {
            desk.state(F, "align").sel = Some(usize::from(a));
            desk.state(F, "choose").sel = None;
        }
        if let Some(i) = ev.index("elaItem").or(ev.index("elaItemInfo")).and_then(|r| list.get(top + usize::from(r)).copied()).filter(|_| !choosing) {
            let have: Vec<usize> = (0..4).filter(|&a| counts(i)[a] > 0).collect();
            desk.state(F, "buy").sel = Some(i);
            desk.state(F, "align").sel = (have.len() == 1).then(|| have[0]);
            desk.state(F, "choose").sel = (have.len() > 1).then_some(i);
        }
        // Only the character's own items may be dropped on the boxes (their DragDrop).
        let target = ev.dropped.as_ref().and_then(|(k, _)| match k.as_str() {
            "txtUncurse" | "lblUncurse" => Some("txtUncurse"),
            "txtID" | "lblValue" | "lblValueNum" | "lblIDCost" | "lblIDLevel" => Some("txtID"),
            "txtCombine" | "lblCombine" => Some("txtCombine"),
            _ => None,
        });
        if let Some((k, (_, dr))) = target.zip(ev.dropped.clone()) {
            match dr {
                Drag(1, m, slot) if m == sel => g.log.extend(store_box(desk, d, &g.party[sel], k, Some(slot))),
                _ => g.log.push(d.t(0x73d4_fe5d).into()),
            }
        }
        let mut msg = String::new();
        if ev.click("cmdBuy")
            && let Some(i) = picked
        {
            msg = answer(&mut self.boxes, d, g.buy(d, sel, i, al.unwrap_or(0)));
        }
        // Realign asks first: "Cost to realign is N. Do you wish to pay?" (cmdRealign_Click).
        if let Some(a) = ev.index("cmdRealign")
            && let Some(s) = idd
        {
            match g.realign_cost(d, sel, s, a as u8 + 1) {
                Ok(cost) => self.dialog = Some(Dialog::Confirm(format!("{}{}.\n{}", d.t(0x04b4_dd6b), commas(cost), d.t(0x954a_4cca)), Deed::Realign(sel, s, a as u8 + 1))),
                Err((title, text)) => self.boxes.push((d.t(title).into(), text)),
            }
        }
        if ev.click("cmdInfo")
            && let Some(i) = picked
        {
            App::show_info(&mut self.info, desk, i, al.unwrap_or(0), 0);
        }
        if ev.click("cmdUncurse")
            && let Some(s) = unc
        {
            msg = answer(&mut self.boxes, d, g.uncurse(d, sel, s));
            // Uncursed, the box empties.
            if msg == d.t(0x4549_b450) {
                hold(desk, F, "txtUncurse", None, String::new());
                desk.state(F, "txtUncurse").text.clear();
            }
        }
        if ev.click("cmdSell")
            && let Some(s) = idd
        {
            let n = g.party[sel].items.len();
            msg = g.sell(d, sel, s);
            // Sold, the boxes empty; extra charges kept leave it in the ID box.
            if g.party[sel].items.len() < n {
                for k in ["txtID", "txtUncurse"] {
                    hold(desk, F, k, None, String::new());
                    desk.state(F, k).text.clear();
                }
            }
        }
        if ev.click("cmdID")
            && let Some(s) = idd
        {
            msg = answer(&mut self.boxes, d, g.identify(d, sel, s));
        }
        // Combine (sub2621): the listed items into the first.
        if ev.click("cmdCommand(0)") {
            let slots: Vec<usize> = combine.split(',').filter_map(typed_slot).collect();
            match g.party[sel].combine(d, &slots) {
                Ok(lines) => g.log.extend(lines),
                Err(e) => self.boxes.push((d.t(0x9fa0_af51).into(), e)),
            }
            desk.state(F, "lblCombine").text.clear();
        }
        // Item Info beside ID: the item's grid on the Misc tab (cmdIDInfo_Click).
        if ev.click("cmdIDInfo")
            && let Some(h) = idd.and_then(|s| g.party[sel].items.get(s))
        {
            App::show_info(&mut self.info, desk, h.item, h.align, h.id);
        }
        let done = ev.click("cmdExit") || ev.closed;
        if ev.clicked.is_some() || ev.dropped.is_some() || enter {
            if done {
                desk.st.retain(|k, _| !k.starts_with("frmCityStore."));
            }
            self.say(msg);
            self.persist();
        }
        done
    }

    /// Guilds (frmCityGuild): those that take the character's race and alignment, with
    /// its levels in them; join one, or make a level in your own. The words are the
    /// original's (ddj_extract::text).
    fn guild(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, t: &Tuning) -> bool {
        const F: &str = "frmCityGuild";
        let sel = self.sel.min(self.game.as_ref().unwrap().party.len() - 1);
        let g = self.game.as_mut().unwrap();
        let c = &g.party[sel];
        let takes = |k: usize| d.guilds[k].races & (1 << c.race) != 0 && d.guilds[k].alignments & (1 << c.alignment) != 0;
        let shown: Vec<usize> = (0..d.guilds.len()).filter(|&k| takes(k)).collect();
        let visit = desk.state(F, "visit").sel.unwrap_or(c.guild).min(d.guilds.len() - 1);
        if desk.state(F, "lstGuilds").sel.is_none() {
            desk.state(F, "lstGuilds").sel = shown.iter().position(|&k| k == visit);
        }
        let gd = &d.guilds[visit];
        let mut v = View::default();
        v.items("lstGuilds", shown.iter().map(|&k| if c.levels[k] > 0 { format!("{} ({})", d.guilds[k].name, c.levels[k]) } else { d.guilds[k].name.clone() }).collect());
        v.text("lblWelcome", format!("{}{}{}", d.t(0x6621_4d79), gd.name, d.t(0x573f_816b)));
        let (gm, gm_level) = g.hall.guildmaster(d, visit);
        v.text("lblGuildMaster", if gm == c.name { d.t(0xc456_ef26).into() } else if gm.is_empty() { d.t(0x98d4_d73d).into() } else { format!(" {gm}{} {gm_level})", d.t(0x7c29_736d)) });
        let s0 = desk.rect(F, "lblStat(0)");
        let n0 = desk.rect(F, "lblStatName(0)");
        for (i, n) in ["Str", "Int", "Wis", "Con", "Cha", "Dex"].iter().enumerate() {
            if i > 0 {
                let dx = 32 * i as i32;
                v.clone_rect("lblStat(0)", i as u16, [s0[0] + dx, s0[1], s0[2], s0[3]]).clone_rect("lblStatName(0)", i as u16, [n0[0] + dx, n0[1], n0[2], n0[3]]);
            }
            v.text(&format!("lblStat({i})"), gd.stat_req[i].to_string()).text(&format!("lblStatName({i})"), *n);
        }
        let (info, refused) = c.welcome(d, visit);
        v.text("lblWelcomeInfo", info);
        if c.levels[visit] > 0 {
            v.text("cmdJoin", d.t(0x242f_b009));
        }
        let (need, gold) = (c.xp_needed(d, t), ddj_rules::Tuning::level_gold(c.level(), d.guilds[c.guild].gold_factor));
        let ready = c.xp[c.guild] >= need && c.gold + c.bank >= gold;
        v.enable("cmdMake", visit == c.guild && ready).enable("cmdInfo", visit == c.guild).enable("cmdJoin", visit != c.guild && !refused);
        let ev = desk.window(ctx, F, v, false);
        if ev.click("cmdVisit") || ev.double.as_deref() == Some("lstGuilds") {
            desk.state(F, "visit").sel = desk.state(F, "lstGuilds").sel.and_then(|i| shown.get(i).copied());
        }
        let mut msg = String::new();
        if ev.click("cmdLog") {
            self.dialog = Some(Dialog::GuildLog(visit));
        }
        if ev.click("cmdLibrary") {
            self.dialog = Some(Dialog::Library(None));
        }
        if ev.click("cmdMake") {
            let quest = (g.party[sel].quest, g.party[sel].quest_item);
            let (spells, guild) = (magic::known(&g.party[sel], d), g.party[sel].guild);
            let title = hall::title(d, guild, g.party[sel].levels[guild]);
            match g.party[sel].make_level(d, t) {
                Ok(lines) => {
                    g.sound(53, None);
                    // A new title goes in Messages and the guild log (cmdMake_Click).
                    let c = &g.party[sel];
                    let (level, now) = (c.levels[guild], hall::title(d, guild, c.levels[guild]));
                    if now != title {
                        let who = if g.party.len() == 1 { d.t(0x134d_0ab5).to_string() } else { format!("\"{}\"{}", c.name, d.t(0x07d0_2c18)) };
                        let told = format!("{}{}{who}{}\"{now}\"{}{level}.", d.guilds[guild].name.to_uppercase(), d.t(0x1099_a742), d.t(0x6d06_d787), d.t(0xfe4c_97eb));
                        let line = format!("\"{}\"{}\"{now}\"{}{level}.", c.name, d.t(0x281f_4722), d.t(0xfe4c_97eb));
                        g.log.push(told);
                        g.hall.note(guild, line);
                    }
                    // The spells the level brought, by class.
                    let new: Vec<usize> = magic::known(&g.party[sel], d).into_iter().filter(|s| !spells.contains(s)).collect();
                    if !new.is_empty() {
                        g.log.push(d.t(0x5a10_3f0b).into());
                    }
                    for s in new {
                        let class = ddj_rules::library::CLASSES.get(d.spells[s].class as usize).map_or("", |&id| d.t(id));
                        g.log.push(format!("{}{class}{}\"{}\"", d.t(0xa734_d4c9), d.t(0x23f3_9e61), d.spells[s].name));
                    }
                    // A new quest goes in the guild log (cmdMake_Click).
                    let c = &g.party[sel];
                    let set = match (c.quest, c.quest_item) {
                        q if q == quest => None,
                        (_, Some(it)) if Some(it) != quest.1 => Some(format!("\"{}\"{}{}.", c.name, d.t(0x3def_0bcc), d.items[it].name)),
                        (Some(m), _) => Some(format!("\"{}\"{}{}.", c.name, d.t(0xdbec_4d86), d.monsters[m].name)),
                        _ => None,
                    };
                    if let Some(line) = set {
                        let guild = c.guild;
                        g.hall.note(guild, line);
                    }
                    let level = format!("{}\n{} {}!", d.t(CONGRATULATIONS), d.t(0x8061_d5d4), g.party[sel].level());
                    self.boxes.push((d.t(0xe241_4a85).into(), level));
                    g.log.extend(lines);
                    self.boxes.extend(g.guildmaster(d, sel).into_iter().map(|(title, s)| (d.t(title).into(), s)));
                    // The pack, looked at again with the new level's Perception.
                    let seen = g.reidentify(d, sel);
                    g.log.extend(seen);
                }
                // Pinned with a quest open: the original offers a forfeit.
                Err((_, s)) if g.party[sel].may_forfeit(d, t) => self.dialog = Some(Dialog::Confirm(s, Deed::Forfeit(sel))),
                Err((title, s)) => self.boxes.push((d.t(title).into(), s)),
            }
        }
        let c = &mut g.party[sel];
        if ev.click("cmdJoin") && c.levels[visit] > 0 {
            // Only a first join goes in the guild log (cmdJoin_Click).
            match c.join(d, visit) {
                Ok(s) => msg = s,
                Err(e) => self.boxes.push((d.t(0x8b3c_5ec6).into(), e)),
            }
        } else if ev.click("cmdJoin") {
            let mut q = String::new();
            if c.levels.iter().all(|&l| l < 10) {
                q = format!("{}\n{}\n{}\n\n", d.t(0x62a6_019b), d.t(0x73b0_1cc7), d.t(0x5868_35bd));
            }
            q += &match c.join_cost(d, visit) {
                0 => format!("{}{}{}", d.t(0xbb1b_80ba), gd.name, d.t(0x653f_9775)),
                cost => format!("{}{}{}\n{}{}.\n{}", d.t(0xba63_2f98), gd.name, d.t(0xb607_c7e8), d.t(0x5809_706f), commas(cost), d.t(0xd43c_259a)),
            };
            self.dialog = Some(Dialog::Confirm(q, Deed::Join(sel, visit)));
        }
        if ev.click("cmdInfo") {
            let have = d.t(0x10e9_c688);
            let mut s = format!("{}{}{}\n{have}{}{}\n", d.t(0x193a_3c60), commas(need), d.t(0x0265_25a6), commas(c.xp[c.guild]), d.t(0xcd50_d9ab));
            s += &format!("{}{}{}\n{have}{}{}\n", d.t(0xd55d_cc25), commas(gold), d.t(0x1aa5_7089), commas(c.gold + c.bank), d.t(0x1aa5_7089));
            // A quest killed stays listed, completed, until the next level.
            if let Some(m) = c.quest.or(c.quest_done) {
                s += &format!("\n{}\n{}{}.\n", d.t(0x0e54_b26c), d.t(0x6cc2_654d), d.monsters[m].name);
                if c.quest.is_none() {
                    s += d.t(0xb1b1_be03);
                }
            }
            if let Some(it) = c.quest_item {
                s += &format!("\n{}\n{}{}{}\n", d.t(0x0e54_b26c), d.t(0x4bc8_33ad), d.items[it].name, d.t(0x240c_8027));
            }
            self.boxes.push((d.t(0xc0e1_04e4).into(), s));
        }
        let done = ev.click("cmdExit") || ev.closed;
        if ev.clicked.is_some() {
            if done {
                desk.st.retain(|k, _| !k.starts_with("frmCityGuild."));
            }
            self.say(msg);
            self.persist();
        }
        done
    }

    /// The Bank: type an amount and press Enter (or All) to deposit or withdraw; the
    /// party buttons pool and deposit everyone's gold.
    fn bank(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData) -> bool {
        const F: &str = "frmCityBank";
        let sel = self.sel.min(self.game.as_ref().unwrap().party.len() - 1);
        let g = self.game.as_mut().unwrap();
        let c = &g.party[sel];
        let mut v = View::default();
        // The bank's items (lstItems): drop a pack item on it to bank it, pick one to take it back.
        let kept: Vec<String> = c.vault.iter().map(|h| magic::item_name(d, h)).collect();
        // A click picks one for Info (lstItems_Click); dragged to the pack, it comes back.
        let picked = desk.state(F, "lstItems").sel.filter(|&k| k < c.vault.len());
        // The balance and the free item slots (sub2884); the party buttons need a party.
        v.text("lblStatus", format!("{}{}{}{}{}", d.t(0x9cda_d22e), commas(c.bank), d.t(0xaf43_70b0), 40usize.saturating_sub(c.vault.len()), d.t(0xc867_746f)));
        v.items("lstItems", kept).enable("cmdInfo", picked.is_some());
        for b in 2..5 {
            v.enable(&format!("cmdCommand({b})"), g.party.len() > 1);
        }
        if let Some(k) = picked {
            v.drag("lstItems", Drag(6, sel, k));
        }
        let ev = desk.window(ctx, F, v, false);
        if ev.click("cmdInfo")
            && let Some(h) = picked.and_then(|k| g.party[sel].vault.get(k))
        {
            App::show_info(&mut self.info, desk, h.item, h.align, h.id);
        }
        if let Some((k, Drag(1, m, slot))) = ev.dropped.clone()
            && m == sel
            && k == "lstItems"
            && let Err(e) = g.party[sel].stash(d, slot)
        {
            self.boxes.push((String::new(), e));
        }

        let enter = ctx.input(|i| i.key_pressed(Key::Enter));
        let amount = |desk: &mut Desk, k: &str| desk.state(F, k).text.trim().replace(',', "").parse::<u64>().ok();
        let c = &mut g.party[sel];
        if ev.click("cmdCommand(0)") || (enter && amount(desk, "txtAmount(0)").is_some()) {
            let n = if ev.click("cmdCommand(0)") { c.gold } else { amount(desk, "txtAmount(0)").unwrap_or(0) };
            c.deposit(n);
            desk.state(F, "txtAmount(0)").text.clear();
        }
        if ev.click("cmdCommand(1)") || (enter && amount(desk, "txtAmount(1)").is_some()) {
            let n = if ev.click("cmdCommand(1)") { c.bank } else { amount(desk, "txtAmount(1)").unwrap_or(0) };
            c.withdraw(n);
            desk.state(F, "txtAmount(1)").text.clear();
        }
        match ev.index("cmdCommand") {
            // Pool & Deposit: the party's purses to this character's account; Pool All
            // (4) the others' bank balances too (cmdCommand_Click).
            Some(b @ (2 | 4)) => {
                let pooled: u64 = g.party.iter_mut().enumerate().filter(|(i, _)| *i != sel).map(|(_, m)| std::mem::take(&mut m.gold) + if b == 4 { std::mem::take(&mut m.bank) } else { 0 }).sum();
                g.party[sel].gold += pooled;
                let gold = g.party[sel].gold;
                g.party[sel].deposit(gold);
            }
            // Party Deposit: everyone deposits their own.
            Some(3) => {
                for m in &mut g.party {
                    m.deposit(m.gold);
                }
            }
            _ => {}
        }
        if ev.clicked.is_some() || enter {
            self.persist();
        }
        ev.click("cmdExit") || ev.closed
    }

    /// The Morgue: raise a member brought back, or hire rescuers for one lost below.
    fn morgue(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData) -> bool {
        let sel = self.sel.min(self.game.as_ref().unwrap().party.len() - 1);
        let g = self.game.as_mut().unwrap();
        let in_morgue = (0..g.party.len()).find(|&i| g.party[i].life == Life::InMorgue);
        let lost = (0..g.party.len()).find(|&i| matches!(g.party[i].life, Life::Dead(_)));
        let mut v = View::default();
        // "Raise <companion> for <fee>" for the current character's first dead companion,
        // the button hidden otherwise (sub2BDB).
        let comp = g.companion_raise_cost(d, sel);
        if let Some((k, cost)) = comp {
            v.text("cmdCommand(2)", format!("{}{}{}{}", d.t(0x4c84_5f59), d.monsters[g.party[sel].companions[k].monster].name, d.t(0x6bc1_25fe), commas(cost)));
        }
        // Grab Body; for a current character lying dead below, its own "Wait for Rescue"
        // (the dungeon's button for the dead).
        let waiting = matches!(g.party[sel].life, Life::Dead(_));
        if waiting {
            v.text("cmdCommand(1)", d.t(0xfc5d_f418));
        }
        v.show("cmdCommand(2)", comp.is_some()).enable("cmdCommand(2)", comp.is_some());
        v.enable("cmdCommand(0)", in_morgue.is_some()).enable("cmdCommand(1)", waiting || g.party[sel].alive()).enable("cmdCommand(3)", lost.is_some());
        let ev = desk.window(ctx, "frmCityMorgue", v, false);
        if ev.click("cmdCommand(1)") && waiting {
            if let Some(s) = g.wait_for_rescue(d, sel) {
                self.boxes.push((d.t(0xfa49_19a4).into(), s));
            }
        } else if ev.click("cmdCommand(1)") {
            // Pickup Character: the bodies in the morgue nobody here carries.
            let here = |n: &String| g.party.iter().any(|m| &m.name == n || m.carrying.as_ref().is_some_and(|b| &b.name == n));
            let bodies = ddj_rules::game::saved(&crate::saves()).into_iter().filter(|n| !here(n) && crate::load(n).is_ok_and(|c| c.life == Life::InMorgue)).collect();
            desk.st.retain(|k, _| !k.starts_with("frmInteract."));
            self.dialog = Some(Dialog::MorgueGrab(bodies));
        }
        if ev.click("cmdCommand(2)") && comp.is_some() {
            match g.raise_companion(d, sel) {
                Ok(s) => g.log.push(s),
                Err(e) => self.boxes.push((d.t(0xa003_c859).into(), e)),
            }
        }
        // Raise and the rescue ask who first (fn16A0, "Character's Name?").
        for b in [0, 3] {
            if ev.click(&format!("cmdCommand({b})")) {
                desk.st.retain(|k, _| !k.starts_with("frmInteract."));
                self.dialog = Some(Dialog::MorgueWho(b));
            }
        }
        ev.click("cmdExit") || ev.closed
    }

    /// The Morgue's "Character's Name?" (RAISE CHARACTER, FIND CHARACTER): those in the
    /// morgue, or those lying in the dungeon.
    pub(crate) fn morgue_who(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, button: u16) -> bool {
        let Some(g) = self.game.as_mut() else { return true };
        let who: Vec<usize> = (0..g.party.len()).filter(|&i| if button == 0 { g.party[i].life == Life::InMorgue } else { matches!(g.party[i].life, Life::Dead(_)) }).collect();
        let names: Vec<String> = who.iter().map(|&i| g.party[i].name.clone()).collect();
        let mut v = View::default();
        v.caption = Some(d.t(if button == 0 { 0x80cc_be6c } else { 0x44b0_2db9 }).into());
        v.text("lblQuestion", d.t(0x2113_adde)).show("txtQuestion", false).show("cmbCharacter", true).items("cmbCharacter", names);
        let ev = desk.window(ctx, "frmInteract", v, true);
        if ev.click("cmdOK")
            && let Some(i) = desk.state("frmInteract", "cmbCharacter").sel.and_then(|k| who.get(k)).copied()
        {
            desk.st.retain(|k, _| !k.starts_with("frmInteract."));
            if button == 3 {
                self.dialog = Some(Dialog::MorgueWhere(i));
            } else if g.party[i].rocked {
                self.boxes.push((d.t(0x6255_8b51).into(), d.t(0x6e58_775c).into()));
            } else {
                let q = format!("{}{}{}{}.\n{}", d.t(0x659b_51d7), g.party[i].name, d.t(0x9ef2_f919), commas(g.raise_cost(i)), d.t(0x954a_4cca));
                self.dialog = Some(Dialog::Confirm(q, Deed::Raise(i)));
            }
            return false;
        }
        ev.click("cmdOK") || ev.click("cmdCancel") || ev.closed
    }

    /// Grab Body's "Pickup Character" (fn16A0, PICKUP): the current character carries
    /// the body picked out of the morgue.
    pub(crate) fn morgue_grab(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, names: &[String]) -> bool {
        let mut v = View::default();
        v.caption = Some(d.t(0xa4d5_c426).into());
        let none = vec![d.t(0xdf4c_c09c).to_string()];
        v.text("lblQuestion", d.t(0x2113_adde)).show("txtQuestion", false).show("cmbCharacter", true).items("cmbCharacter", if names.is_empty() { none } else { names.to_vec() });
        v.enable("cmdOK", !names.is_empty());
        let ev = desk.window(ctx, "frmInteract", v, true);
        if ev.click("cmdOK")
            && let Some(n) = desk.state("frmInteract", "cmbCharacter").sel.and_then(|i| names.get(i))
            && let Some(g) = self.game.as_mut()
        {
            let sel = self.sel.min(g.party.len() - 1);
            let msg = crate::load(n).map_err(|e| e.to_string()).and_then(|c| g.grab_body(d, sel, c)).err().unwrap_or_default();
            desk.state("frmInteract", "cmbCharacter").sel = None;
            self.say(msg);
            self.persist();
        }
        ev.click("cmdOK") || ev.click("cmdCancel") || ev.closed
    }

    /// The rescue's "Last known coords?", typed "15,5,3" as the original asked, then its
    /// cost for that level.
    pub(crate) fn morgue_where(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData, i: usize) -> bool {
        let Some(g) = self.game.as_mut() else { return true };
        let mut v = View::default();
        v.caption = Some(d.t(0x691f_7efb).into());
        v.text("lblQuestion", format!("{}\n{}\"{}\"{}", d.t(0x7c8e_7345), d.t(0x1754_90bd), d.t(0x2077_71a5), d.t(0x8483_7b63)));
        let ev = desk.window(ctx, "frmInteract", v, true);
        if !(ev.click("cmdOK") || ctx.input(|k| k.key_pressed(Key::Enter))) {
            return ev.click("cmdCancel") || ev.closed;
        }
        let typed = std::mem::take(&mut desk.state("frmInteract", "txtQuestion").text);
        if matches!(typed.trim(), "" | "0" | "-1") {
            return true;
        }
        let n: Vec<i32> = typed.split(',').map(|p| p.trim().parse().unwrap_or(0)).collect();
        if n.len() != 3 {
            self.boxes.push((d.t(0x0c61_2df7).into(), d.t(0x345b_c043).into()));
        } else if n.iter().any(|&v| v < 1) || n[2] > 15 {
            self.boxes.push((d.t(0x6255_8b51).into(), d.t(0xff32_a28a).into()));
        } else {
            let q = format!("{}{}{}{}.\n{}", d.t(0xe5ec_e427), commas(ddj_rules::game::Game::rescue_cost(n[2])), d.t(0xc3df_d96b), g.party[i].name, d.t(0x12bc_468a));
            self.dialog = Some(Dialog::Confirm(q, Deed::Rescue(i, (n[0], n[1], n[2]))));
            return false;
        }
        true
    }

    /// Confinement & Holding: buy a creature from the list; drop a companion from Objects
    /// & Spells on the Bind box to rebind it, or on the Sell box to sell it.
    fn confinement(&mut self, desk: &mut Desk, ctx: &egui::Context, d: &GameData) -> bool {
        const F: &str = "frmCityCStore";
        let sel = self.sel.min(self.game.as_ref().unwrap().party.len() - 1);
        let enter = ctx.input(|i| i.key_pressed(Key::Enter));
        unflash(desk, ctx, F);
        let g = self.game.as_mut().unwrap();
        // A companion number typed in the Bind or ID box and Enter (their KeyPress); every
        // service acts on the current character's companions.
        for k in ["txtBind", "txtID"] {
            if enter && focused(desk, F, k) {
                let n = typed_slot(&desk.state(F, k).text);
                self.boxes.extend(comp_box(desk, d, g, sel, k, n));
            }
        }
        // Each creature in stock with its count per alignment (good, neutral, evil); one in
        // more than one alignment asks which (FRMCITYC's "Select Alignment").
        let list: Vec<(usize, [u8; 3])> = (0..d.monsters.len()).filter_map(|m| g.store.companions.get(m).filter(|n| n.iter().any(|&x| x > 0)).map(|&n| (m, n))).collect();
        let rows = 9usize;
        if enter && focused(desk, F, "txtSearch") {
            let names: Vec<&str> = list.iter().map(|&(m, _)| d.monsters[m].name.as_str()).collect();
            search(desk, ctx, d, F, "vsbComps", &names, rows, [0x2d54_44ff, 0x27b5_3cfd]);
        }
        let choosing = desk.state(F, "choose").sel.is_some();
        let al = desk.state(F, "align").sel.map(|a| a.min(2));
        let top = desk.state(F, "vsbComps").top.min(list.len().saturating_sub(rows));
        let picked = desk.state(F, "buy").sel.and_then(|m| list.iter().find(|x| x.0 == m).copied());
        let (row0, info0) = (desk.rect(F, "elaComp(0)"), desk.rect(F, "elaCompInfo(0)"));
        let mut v = View::default();
        for r in 0..rows {
            if r > 0 {
                v.clone_rect("elaComp(0)", r as u16, [row0[0], row0[1] + row0[3] * r as i32, row0[2], row0[3]]);
                v.clone_rect("elaCompInfo(0)", r as u16, [info0[0], info0[1] + info0[3] * r as i32, info0[2], info0[3]]);
            }
            let it = list.get(top + r);
            let (k, ki) = (format!("elaComp({r})"), format!("elaCompInfo({r})"));
            v.scroll(&k, "vsbComps", row0[3] as f32, list.len().saturating_sub(rows));
            // A creature of level 0 shows "PRICE", the others "g n e" (9 at most).
            let info = it.map_or(String::new(), |(m, n)| if d.monsters[*m].level == 0 { d.t(0xdb2f_fbca).into() } else { n.map(|x| x.min(9).to_string()).join(" ") });
            v.text(&k, it.map_or(String::new(), |(m, _)| format!(" {}", d.monsters[*m].name))).text(&ki, info);
            if it.is_some() && it.map(|x| x.0) == picked.map(|x| x.0) {
                v.fore(&k, SEL_FORE).fore(&ki, SEL_FORE);
            }
        }
        // An empty stock says so (sub3347).
        if list.is_empty() {
            v.text("elaComp(0)", d.t(0x1bdf_45a8));
        }
        v.show("elaAlignments", choosing);
        if let Some(m) = desk.state(F, "choose").sel {
            for a in 0..3 {
                v.enable(&format!("cmdAlign({a})"), g.store.companions[m][a] > 0);
            }
        }
        let bought = picked.zip(al);
        v.text("lblSelectedComp", picked.map_or(String::new(), |(m, _)| d.monsters[m].name.clone()));
        if let Some(((m, n), a)) = bought {
            v.text("lblCost", format!("{}{}{}", n[a].min(9), d.t(MARKS[a + 1]), d.t(0x6048_43a6)));
            v.text("lblSelectedCompCost", commas(monsters::companion_buy_price(d, m, n[a])));
        }
        v.enable("cmdBuy", bought.is_some() && !choosing).enable("cmdInfo", picked.is_some() && !choosing).enable("cmdExit", !choosing);
        // The companions held by the Bind and ID boxes, by name.
        let comps = g.party[sel].companions.clone();
        let caption = |k: usize| comps.get(k).map(|c| d.monsters[c.monster].name.clone());
        let bind = held(desk, F, "txtBind", caption);
        let sell = held(desk, F, "txtID", caption);
        // Bind's cost shows once one is put there (txtBind_KeyPress).
        v.enable("cmdBind", bind.is_some()).text("lblBindCost", bind.and_then(|k| g.rebind_offer(d, sel, k).ok()).map_or(String::new(), |(_, p)| commas(p)));
        // The ID box (txtID_KeyPress): value, ID level and cost, "? Value" until known, then
        // the alignment and the store's count; Realign to the other alignments once known.
        if let Some(k) = sell {
            let (c, a) = (&comps[k], comps[k].alignment(d).clamp(0, 2) as usize);
            let num = if c.id > 0 { d.t(0x065e_87f3).into() } else { format!("{}{}{}", d.t(MARKS[a + 1]), g.store.companions.get(c.monster).map_or(0, |n| n[a]), d.t(0xcfe8_a694)) };
            v.text("lblValue", commas(g.companion_sell_price(d, sel, k))).text("lblValueNum", num).text("lblIDLevel", d.t(ID_WORDS[usize::from(c.id.min(3))]));
            v.text("lblIDCost", if c.id > 0 { commas(g.companion_id_price(d, sel, k)) } else { String::new() });
        }
        for a in 0..3 {
            v.enable(&format!("cmdRealign({a})"), sell.is_some_and(|k| comps[k].id == 0 && comps[k].alignment(d).clamp(0, 2) != a));
        }
        v.enable("cmdSell", sell.is_some()).enable("cmdID", sell.is_some_and(|k| comps[k].id > 0)).enable("cmdIDInfo", sell.is_some());
        let ev = desk.window(ctx, F, v, false);
        if let Some(a) = ev.index("cmdAlign").filter(|_| choosing) {
            desk.state(F, "align").sel = Some(usize::from(a));
            desk.state(F, "choose").sel = None;
        }
        if let Some((m, n)) = ev.index("elaComp").or(ev.index("elaCompInfo")).and_then(|r| list.get(top + usize::from(r)).copied()).filter(|_| !choosing) {
            let have: Vec<usize> = (0..3).filter(|&a| n[a] > 0).collect();
            desk.state(F, "buy").sel = Some(m);
            desk.state(F, "align").sel = (have.len() == 1).then(|| have[0]);
            desk.state(F, "choose").sel = (have.len() > 1).then_some(m);
        }
        // Only the character's own companions may be dropped on the boxes (their DragDrop).
        let target = ev.dropped.as_ref().and_then(|(k, _)| match k.as_str() {
            "txtBind" | "lblBindCost" => Some("txtBind"),
            "txtID" | "lblValue" | "lblValueNum" | "lblIDCost" | "lblIDLevel" => Some("txtID"),
            _ => None,
        });
        if let Some((k, (_, dr))) = target.zip(ev.dropped.clone()) {
            match dr {
                Drag(2, m, n) if m == sel => {
                    desk.state(F, k).text = (n + 1).to_string();
                    self.boxes.extend(comp_box(desk, d, g, sel, k, Some(n)));
                }
                _ => g.log.push(d.t(0xaa53_1b59).into()),
            }
        }
        let mut msg = String::new();
        if ev.click("cmdBuy")
            && let Some((m, _)) = picked
        {
            msg = answer(&mut self.boxes, d, g.buy_companion(d, sel, m, al.unwrap_or(0)));
        }
        // Info shows the creature picked, and the ID box's Info (and ID) the companion
        // there, on the character window (sub150A mode 8).
        let mut page = None;
        if ev.click("cmdInfo")
            && let Some((m, _)) = picked
        {
            page = Some(Err(m));
        }
        if let Some(k) = sell.filter(|_| ev.click("cmdIDInfo") || ev.click("cmdID")) {
            page = Some(Ok(k));
        }
        if ev.click("cmdBind")
            && let Some(k) = bind
        {
            match g.rebind_offer(d, sel, k) {
                Ok((new, price)) => {
                    let q = format!("{}{new}{}{}.\n{}", d.t(0x4095_a138), d.t(0x9ef2_f919), commas(price), d.t(0x954a_4cca));
                    self.dialog = Some(Dialog::Confirm(q, Deed::Bind(sel, k)));
                }
                Err(e) => self.boxes.push((d.t(0x3e5c_ab8c).into(), e)),
            }
        }
        if ev.click("cmdID")
            && let Some(k) = sell
        {
            msg = answer(&mut self.boxes, d, g.identify_companion(d, sel, k));
        }
        // Realign asks first (cmdRealign_Click).
        if let Some(a) = ev.index("cmdRealign")
            && let Some(k) = sell
        {
            let cost = g.companion_realign_cost(d, sel, k, a as i16);
            self.dialog = Some(Dialog::Confirm(format!("{}{}.\n{}", d.t(0x04b4_dd6b), commas(cost), d.t(0x954a_4cca)), Deed::RealignComp(sel, k, a as i16)));
        }
        if ev.click("cmdSell")
            && let Some(k) = sell
        {
            msg = g.sell_companion(d, sel, k);
            for b in ["txtID", "txtBind"] {
                hold(desk, F, b, None, String::new());
                desk.state(F, b).text.clear();
            }
        }
        let done = ev.click("cmdExit") || ev.closed;
        if ev.clicked.is_some() || ev.dropped.is_some() || enter {
            if done {
                desk.st.retain(|k, _| !k.starts_with("frmCityCStore."));
            }
            self.say(msg);
            self.persist();
        }
        match page {
            Some(Err(m)) => self.creature_info(desk, m, al.unwrap_or(0) as i16, 0),
            Some(Ok(k)) => self.companion_info(desk, d, sel, k),
            None => {}
        }
        done
    }
}
