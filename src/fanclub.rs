//! The friends and neighbors chart (genealogists call them the FAN club: friends, associates and
//! neighbors): a person in the middle, and round them the people outside their close family who
//! turn up beside them in the records. Nothing is guessed from names. Each card says why it is
//! there: a tie that was entered (godparent, witness, employer...), the same page of a census,
//! the same event, the same page of another record, or the same photo.

use super::*;
use crate::i18n::{tr, trf, trv};

/// The groups round the person, in the order of how much they say: (name, colour).
pub(crate) const GROUPS: [(&str, [u8; 3]); 5] = [
    ("Friends and associates", [196, 140, 40]),
    ("Neighbors", [64, 145, 85]),
    ("At the same events", [70, 125, 195]),
    ("In the same records", [140, 100, 185]),
    ("In the same photos", [200, 95, 105]),
];
/// How many of a group are shown until "Show all" is pressed.
const FEW: usize = 12;

/// Someone on the chart: which group they are in, and every reason they are there.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Tie {
    pub(crate) id: u32,
    pub(crate) group: usize,
    pub(crate) why: Vec<String>,
}

/// What the chart keeps from frame to frame.
#[derive(Default)]
pub(crate) struct FanState {
    /// Worked out for (version of the tree, person).
    ties: Option<(u64, u32, std::sync::Arc<Vec<Tie>>)>,
    /// Groups not shown.
    hidden: [bool; 5],
    all: bool,
    adding: bool,
}

/* ---------- the same page of a record ---------- */

/// Where on its source a citation points, as "P4A E74 RT625": the page, sheet, entry, district,
/// roll and so on that it names, whatever order and wording they are in. None when it names no
/// page, since the same source alone says nothing about two people. The line or dwelling is left
/// out: it is what differs between neighbors.
fn page_of(text: &str) -> Option<String> {
    const WORDS: [(&str, char); 25] = [
        ("enumeration district", 'E'), ("registration district", 'G'), ("sub-district", 'S'), ("certificate number", 'N'), ("certificate", 'N'),
        ("page number", 'P'), ("page", 'P'), ("pages", 'P'), ("pg", 'P'), ("pp", 'P'), ("p", 'P'), ("sheet", 'P'), ("folio", 'F'), ("leaf", 'F'),
        ("entry number", 'N'), ("entry", 'N'), ("image", 'I'), ("volume", 'V'), ("vol", 'V'), ("book", 'V'), ("roll", 'R'), ("piece", 'R'), ("class", 'C'),
        ("film", 'R'), ("ed", 'E'),
    ];
    let mut out: Vec<String> = Vec::new();
    for piece in text.split([';', ',', '\n', '|']) {
        let l = piece.trim().to_lowercase();
        // (the longest word that fits, so "page number: 4" is not page "number")
        let Some((w, k)) = WORDS.iter().filter(|(w, _)| l.strip_prefix(w).is_some_and(|r| r.starts_with([' ', ':', '.', '#']))).max_by_key(|x| x.0.len()) else { continue };
        let Some(v) = l[w.len()..].split_whitespace().map(|t| t.trim_matches(|c: char| !c.is_alphanumeric())).find(|t| !t.is_empty()) else { continue };
        if v.chars().any(|c| c.is_ascii_digit()) {
            let s = format!("{k}{v}");
            if !out.contains(&s) {
                out.push(s);
            }
        }
    }
    if !out.iter().any(|s| s.starts_with(['P', 'F', 'N', 'I'])) {
        return None;
    }
    out.sort();
    Some(out.join(" "))
}

/// The town of a census citation ("Census Place: Hellman, Marshall, Kansas"), as a key.
fn census_town(text: &str) -> String {
    let l = text.to_lowercase();
    l.split([';', '\n', '|']).find_map(|p| p.trim().strip_prefix("census place:").map(|v| place_key(v.split(',').next().unwrap_or("")))).unwrap_or_default()
}

/// One page of one record.
#[derive(Clone, Debug)]
struct PageOf {
    key: String,
    census: Option<i32>,
    title: String,
    page: String,
}

impl Db {
    fn cite_title(&self, c: &Source) -> String {
        c.sid.and_then(|s| self.sources.get(&s)).map(source_title).unwrap_or_else(|| c.text.trim().to_string())
    }

    /// Every citation about a person themself.
    fn cites_about<'a>(&self, p: &'a Person) -> impl Iterator<Item = &'a Source> {
        p.sources.iter().chain(p.fx.values().flat_map(|f| &f.cites)).chain(p.events.iter().flat_map(|e| &e.cites))
    }

    /// The pages of records one citation points to: by the source itself, and for a census also
    /// by its year, town and page, as the same census can be in the tree under two titles.
    fn pages_of(&self, c: &Source, out: &mut Vec<PageOf>) {
        let Some(at) = page_of(&c.page).or_else(|| page_of(&c.data)) else { return };
        let title = self.cite_title(c);
        if title.is_empty() {
            return;
        }
        let year = crate::censuses::years_in(&format!("{title}\n{}", c.page)).first().copied();
        let mut put = |key: String| {
            if !out.iter().any(|o: &PageOf| o.key == key) {
                out.push(PageOf { key, census: year, title: title.clone(), page: c.page.trim().to_string() });
            }
        };
        let town = census_town(&c.page);
        // (a page number is only the same page in the same town)
        put(match c.sid {
            Some(s) => format!("s{s} {town} {at}"),
            None => format!("t{} {town} {at}", title.to_lowercase()),
        });
        if let (Some(y), false) = (year, town.is_empty()) {
            put(format!("c{y} {town} {at}"));
        }
    }

    /// The people closest to someone, who are not "friends and neighbors": parents, partners,
    /// children, brothers and sisters, grandparents and grandchildren.
    fn close_family(&self, id: u32) -> HashSet<u32> {
        let up = |i: u32| self.parent_links(i).into_iter().map(|x| x.0).collect::<Vec<_>>();
        let mut s: HashSet<u32> = HashSet::from([id]);
        for f in up(id) {
            s.insert(f);
            s.extend(up(f));
        }
        s.extend(self.partners(id));
        s.extend(self.siblings(id));
        for k in self.children_of(id) {
            s.insert(k);
            s.extend(self.children_of(k));
        }
        s
    }

    /// The things that happened to a person on a known day at a known place: (day, place, what).
    /// Births and deaths are left out (nobody attends as a guest), and so are temple ordinances,
    /// which are done for many people on one day.
    fn days_of(&self, id: u32, p: &Person) -> Vec<((i32, u32, u32), String, String)> {
        let day = |d: &str| match crate::reports::parse_date(d) {
            // ("between" and "about" dates name no one day)
            (Some(y), Some(m), Some(dd)) if !["bet", "abt", "about", "bef", "aft", "from", "cal", "est"].iter().any(|w| d.trim().to_lowercase().starts_with(w)) => Some((y, m, dd)),
            _ => None,
        };
        let mut out = Vec::new();
        let mut put = |d: &str, pl: &str, what: String| {
            let k = place_key(pl);
            if let (Some(d), false) = (day(d), k.is_empty()) {
                out.push((d, k, what));
            }
        };
        put(&p.chd, &p.chp, tr("Christening").into());
        put(&p.bud, &p.bup, tr("Burial").into());
        let skip = |e: &Event| crate::importopts::is_lds(e) || !e.temp.is_empty() || matches!(e.kind.as_str(), "Census" | "Residence" | "Birth (additional)" | "Death (additional)");
        for e in p.events.iter().filter(|e| !skip(e)) {
            put(&e.date, &e.place, kind_shown(&e.kind));
        }
        for f in self.fams_of(id).iter().filter_map(|f| self.fams.get(f)) {
            put(&f.md, &f.mp, tr("Marriage").into());
            for e in f.events.iter().filter(|e| !skip(e)) {
                put(&e.date, &e.place, kind_shown(&e.kind));
            }
        }
        out
    }

    /// The people named on an event itself, as other programs write witnesses and godparents
    /// (ASSO, _WITN or _SHAR under the event, kept as lines): (who, role).
    fn named_on(e: &Event) -> Vec<(u32, String)> {
        let mut out: Vec<(u32, String)> = Vec::new();
        for r in &e.extra {
            for l in r.text.lines() {
                let mut w = l.trim().splitn(3, ' ');
                let (Some(_), Some(tag)) = (w.next(), w.next()) else { continue };
                let v = w.next().unwrap_or("").trim();
                match tag {
                    "ASSO" | "_ASSO" | "_WITN" | "WITN" | "_SHAR" => {
                        if let Some(i) = v.strip_prefix("@I").and_then(|x| x.strip_suffix('@')).and_then(|x| x.parse().ok()) {
                            out.push((i, String::new()));
                        }
                    }
                    "RELA" | "ROLE" => {
                        if let Some(o) = out.last_mut().filter(|o| o.1.is_empty() && !v.is_empty()) {
                            o.1 = v.to_string();
                        }
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// Every event of a person and of their families, for the people named on them.
    fn all_events<'a>(&'a self, p: &'a Person, fams: &[u32]) -> Vec<(String, &'a Event)> {
        let mut v: Vec<(String, &Event)> = p.events.iter().map(|e| (kind_shown(&e.kind), e)).collect();
        for (k, e) in &p.fx {
            let what = match k.as_str() {
                "BIRT" => tr("Birth"),
                "CHR" => tr("Christening"),
                "DEAT" => tr("Death"),
                "BURI" => tr("Burial"),
                _ => continue,
            };
            v.push((what.to_string(), e));
        }
        for f in fams.iter().filter_map(|f| self.fams.get(f)) {
            v.push((tr("Marriage").to_string(), &f.mx));
            v.extend(f.events.iter().map(|e| (kind_shown(&e.kind), e)));
        }
        v
    }

    /// The friends, associates and neighbors of a person, each once, in the group that says the
    /// most, with every reason. Those with the most reasons come first in their group.
    pub(crate) fn fan_club(&self, id: u32) -> Vec<Tie> {
        let Some(me) = self.people.get(&id) else { return Vec::new() };
        let near = self.close_family(id);
        let mut got: BTreeMap<u32, Tie> = BTreeMap::new();
        let mut add = |who: u32, group: usize, why: String| {
            if who == id || !self.people.contains_key(&who) {
                return;
            }
            let t = got.entry(who).or_insert(Tie { id: who, group, why: Vec::new() });
            if group < t.group {
                // the reason that decides the group is the one said first
                t.group = group;
                t.why.insert(0, why);
            } else if !t.why.contains(&why) {
                t.why.push(why);
            }
        };
        // a tie that was entered counts whoever it is with: a brother may be a witness
        let role_group = |r: &str| {
            let r = r.to_lowercase();
            if r.contains("neighb") || r.contains("nghbr") { 1 } else { 0 }
        };
        let role = |r: &str| if r.trim().is_empty() { tr("Associate").to_string() } else { crate::i18n::tr_dyn(r.trim()) };
        // the same from the other side: a friend is a friend, but "John Reed: Godparent" says who it was
        let back = |r: &str| if matches!(r.trim(), "" | "Friend" | "Neighbor" | "Associate") { role(r) } else { format!("{}: {}", display_name(me), role(r)) };
        let named_at = |r: &str, what: &str, date: &str| {
            let y = year(date);
            let what = if y.is_empty() { what.to_string() } else { format!("{what} {y}") };
            format!("{}: {what}", if r.trim().is_empty() { tr("Witness").to_string() } else { crate::i18n::tr_dyn(r.trim()) })
        };
        let my_fams = self.fams_of(id);
        for a in &me.assoc {
            add(a.other, role_group(&a.role), role(&a.role));
        }
        for (what, e) in self.all_events(me, &my_fams) {
            let date = if e.date.is_empty() && what == tr("Marriage") { my_fams.first().and_then(|f| self.fams.get(f)).map(|f| f.md.as_str()).unwrap_or("") } else { e.date.as_str() };
            for (who, r) in Self::named_on(e) {
                add(who, 0, named_at(&r, &what, date));
            }
        }
        // what they have that others may share
        let mut pages: Vec<PageOf> = Vec::new();
        self.cites_about(me).for_each(|c| self.pages_of(c, &mut pages));
        let my_sources: HashSet<Option<u32>> = self.cites_about(me).map(|c| c.sid).collect();
        let any_census = pages.iter().any(|p| p.census.is_some());
        let mut days = self.days_of(id, me);
        days.dedup();
        let years: HashSet<String> = days.iter().map(|d| d.0 .0.to_string()).collect();
        let mut photos: HashSet<&str> = HashSet::new();
        let title = |m: &Media| if m.caption.trim().is_empty() { m.name.trim().to_string() } else { m.caption.trim().to_string() };
        // (every picture in the tree, as someone else's photo may have this person's face in it)
        let every = || self.people.values().flat_map(|p| p.media.iter().chain(p.events.iter().flat_map(|e| e.cites.iter().flat_map(|c| &c.media)))).chain(self.fams.values().flat_map(|f| &f.media));
        for m in me.media.iter().chain(every().filter(|m| m.faces.iter().any(|f| f.who == id))).filter(|m| is_image(&m.file)) {
            photos.insert(m.file.as_str());
        }
        let in_photo = |m: &Media| {
            let t = title(m);
            if t.is_empty() { tr("Photo").to_string() } else { format!("{}: {t}", tr("Photo")) }
        };
        if !photos.is_empty() {
            for m in every().filter(|m| photos.contains(m.file.as_str())) {
                for f in m.faces.iter().filter(|f| !near.contains(&f.who)) {
                    add(f.who, 4, in_photo(m));
                }
            }
        }
        for (oid, o) in &self.people {
            // ties entered on the other person
            for a in o.assoc.iter().filter(|a| a.other == id) {
                add(*oid, role_group(&a.role), back(&a.role));
            }
            if o.events.iter().chain(o.fx.values()).any(|e| !e.extra.is_empty()) {
                for (what, e) in self.all_events(o, &[]) {
                    for (_, r) in Self::named_on(e).into_iter().filter(|n| n.0 == id) {
                        add(*oid, 0, named_at(&r, &what, &e.date));
                    }
                }
            }
            if near.contains(oid) {
                continue;
            }
            if !pages.is_empty() {
                let mut theirs: Vec<PageOf> = Vec::new();
                for c in self.cites_about(o).filter(|c| any_census || my_sources.contains(&c.sid)) {
                    self.pages_of(c, &mut theirs);
                }
                let mut said: Vec<(Option<i32>, &str)> = Vec::new();
                for t in &theirs {
                    let Some(p) = pages.iter().find(|p| p.key == t.key) else { continue };
                    let once = (p.census, if p.census.is_some() { "" } else { p.title.as_str() });
                    if said.contains(&once) {
                        continue;
                    }
                    said.push(once);
                    match p.census {
                        Some(y) => add(*oid, 1, trf("Same page of the {} census", &["Same page of the ", " census"], &[y.to_string()])),
                        None => add(*oid, 3, format!("{}: {}", p.title, p.page)),
                    }
                }
            }
            if !days.is_empty() {
                let maybe = |d: &str| d.len() > 4 && years.contains(&year(d));
                let any = maybe(&o.chd) || maybe(&o.bud) || o.events.iter().any(|e| maybe(&e.date)) || self.fams_of(*oid).iter().filter_map(|f| self.fams.get(f)).any(|f| maybe(&f.md) || f.events.iter().any(|e| maybe(&e.date)));
                if any {
                    for (d, pl, what) in self.days_of(*oid, o) {
                        if let Some(m) = days.iter().find(|m| m.0 == d && m.1 == pl) {
                            add(*oid, 2, if m.2 == what { format!("{what} {}", d.0) } else { format!("{} / {what} {}", m.2, d.0) });
                        }
                    }
                }
            }
            for m in o.media.iter().filter(|m| photos.contains(m.file.as_str())) {
                add(*oid, 4, in_photo(m));
            }
        }
        // witnesses named on the marriages and other events of couples they do not belong to
        for (_, f) in self.fams.iter().filter(|(k, _)| !my_fams.contains(k)) {
            let on = std::iter::once((tr("Marriage").to_string(), &f.mx, f.md.as_str())).chain(f.events.iter().map(|e| (kind_shown(&e.kind), e, e.date.as_str())));
            for (what, e, date) in on.filter(|x| !x.1.extra.is_empty()) {
                for (_, r) in Self::named_on(e).into_iter().filter(|n| n.0 == id) {
                    for who in [f.h, f.w].into_iter().flatten() {
                        add(who, 0, named_at(&r, &what, date));
                    }
                }
            }
        }
        let mut v: Vec<Tie> = got.into_values().collect();
        v.sort_by(|a, b| a.group.cmp(&b.group).then(b.why.len().cmp(&a.why.len())).then_with(|| self.people[&a.id].name.cmp(&self.people[&b.id].name)).then(a.id.cmp(&b.id)));
        v
    }
}

/* ---------- where everything goes ---------- */

pub(crate) const CARD: egui::Vec2 = vec2(236.0, 50.0);
const PITCH: f32 = 60.0;
const HEAD: f32 = 30.0;
/// The room between the person's card and the groups on either side, for the lines.
const REACH: f32 = 130.0;
const MARGIN: f32 = 14.0;

/// The chart at its full size: the person in the middle, the groups in a column down each side.
pub(crate) struct Plan {
    pub(crate) size: egui::Vec2,
    pub(crate) middle: Rect,
    /// (group, its heading, how many are in it, how many are not shown).
    pub(crate) heads: Vec<(usize, Rect, usize, usize)>,
    /// (which tie, its card, on the right).
    pub(crate) cards: Vec<(usize, Rect, bool)>,
}

pub(crate) fn plan(ties: &[Tie], hidden: &[bool; 5], all: bool) -> Plan {
    let groups: Vec<(usize, Vec<usize>)> = (0..GROUPS.len()).filter(|g| !hidden[*g]).map(|g| (g, (0..ties.len()).filter(|i| ties[*i].group == g).collect::<Vec<_>>())).filter(|g| !g.1.is_empty()).collect();
    let shown = |n: usize| if all || n <= FEW { n } else { FEW };
    let tall = |n: usize| HEAD + shown(n) as f32 * PITCH + 16.0;
    // the tallest first, each to the side with the most room left, then back in their own order
    let mut order: Vec<usize> = (0..groups.len()).collect();
    order.sort_by_key(|i| std::cmp::Reverse(groups[*i].1.len()));
    let mut side = vec![false; groups.len()];
    let mut h = [0.0f32; 2];
    for i in order {
        let right = h[1] <= h[0];
        side[i] = right;
        h[right as usize] += tall(groups[i].1.len());
    }
    let left_w = if h[0] > 0.0 { CARD.x + REACH } else { 0.0 };
    let right_w = if h[1] > 0.0 { CARD.x + REACH } else { 0.0 };
    let height = h[0].max(h[1]).max(CARD.y + 30.0) + MARGIN * 2.0;
    let size = vec2(left_w + CARD.x + right_w + MARGIN * 2.0, height);
    let mid_x = MARGIN + left_w + CARD.x / 2.0;
    let middle = Rect::from_center_size(pos2(mid_x, height / 2.0), CARD + vec2(0.0, 12.0));
    let (mut heads, mut cards) = (Vec::new(), Vec::new());
    for right in [false, true] {
        let mut y = (height - h[right as usize]) / 2.0;
        let x = if right { middle.max.x + REACH } else { MARGIN };
        for (g, who) in groups.iter().zip(&side).filter(|x| *x.1 == right).map(|x| x.0) {
            let n = shown(who.len());
            heads.push((*g, Rect::from_min_size(pos2(x, y), vec2(CARD.x, HEAD)), who.len(), who.len() - n));
            for (k, t) in who.iter().take(n).enumerate() {
                cards.push((*t, Rect::from_min_size(pos2(x, y + HEAD + k as f32 * PITCH), CARD), right));
            }
            y += tall(who.len());
        }
    }
    Plan { size, middle, heads, cards }
}

/// The second line of a card: the years, then why they are here. (The name has the first line to
/// itself, so a long one still fits.)
fn under(p: &Person, why: &str) -> String {
    let l = life(p);
    if l.is_empty() || why.is_empty() { format!("{l}{why}") } else { format!("{l} \u{b7} {why}") }
}

/// A line from the person to a card: it leaves level, and arrives level.
fn curve(from: Rect, to: Rect, right: bool) -> [egui::Pos2; 4] {
    let (a, b) = if right { (from.right_center(), to.left_center()) } else { (from.left_center(), to.right_center()) };
    let m = (b.x - a.x) * 0.55;
    [a, pos2(a.x + m, a.y), pos2(b.x - m, b.y), b]
}

impl App {
    fn fan_ties(&mut self, id: u32) -> std::sync::Arc<Vec<Tie>> {
        let v = self.x.data_ver;
        match &self.x.fanclub.ties {
            Some((a, b, t)) if (*a, *b) == (v, id) => t.clone(),
            _ => {
                let t = std::sync::Arc::new(self.db.fan_club(id));
                self.x.fanclub.ties = Some((v, id, t.clone()));
                t
            }
        }
    }

    pub(crate) fn fanclub_chart(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let Some(sel) = self.sel.filter(|s| self.db.people.contains_key(s)) else { return };
        let ties = self.fan_ties(sel);
        let z = self.zoom();
        self.nav_bar(ui, act);
        ui.horizontal_wrapped(|ui| {
            self.ped_mode_switch(ui, act);
            for (g, (name, c)) in GROUPS.iter().enumerate() {
                let n = ties.iter().filter(|t| t.group == g).count();
                if n > 0 {
                    let (dot, _) = ui.allocate_exact_size(vec2(10.0, 10.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 5.0, Color32::from_rgb(c[0], c[1], c[2]));
                    let mut on = !self.x.fanclub.hidden[g];
                    if ui.checkbox(&mut on, format!("{} ({n})", trv(name))).changed() {
                        self.x.fanclub.hidden[g] = !on;
                    }
                }
            }
            if (0..GROUPS.len()).any(|g| ties.iter().filter(|t| t.group == g).count() > FEW) {
                ui.checkbox(&mut self.x.fanclub.all, tr("Show all"));
            }
            if ui.selectable_label(self.x.fanclub.adding, tr("Add a friend or neighbor...")).clicked() {
                self.x.fanclub.adding = !self.x.fanclub.adding;
                self.assoc_q.clear();
                self.assoc_role = "Friend".into();
            }
            self.row_zoom_and_print(ui, z, act);
        });
        if self.x.fanclub.adding {
            self.fan_add(ui, sel);
        }
        if ties.is_empty() {
            ui.add_space(6.0);
            ui.label(trf("Nobody outside the close family is linked to {} yet.", &["Nobody outside the close family is linked to ", " yet."], &[self.db.label(sel)]));
            ui.label(RichText::new(tr("People show here when they are entered as a friend, witness, godparent or neighbor, or when they are on the same census page, at the same event, on the same page of another record or in the same photo.")).weak());
            return;
        }
        let p = plan(&ties, &self.x.fanclub.hidden, self.x.fanclub.all);
        if self.fit_req {
            crate::views::recentre(ui.ctx());
            let av = ui.available_size();
            *act = Some(Action::SetZoom(((av.x - crate::views::FIT_SPARE) / p.size.x).min((av.y - 20.0) / p.size.y).clamp(0.25, 1.8)));
        }
        let app: &App = self;
        let (line_s, edge, box_c, hover_c, ink_c, _, accent) = app.chart_colors(ui);
        let dark = ui.visuals().dark_mode;
        let rgb = |g: usize| Color32::from_rgb(GROUPS[g].1[0], GROUPS[g].1[1], GROUPS[g].1[2]);
        app.paint_stage(ui);
        let key = ("fanclub", sel, z.to_bits());
        crate::views::open_at(ui, key, p.size.y * z, p.middle.center().y * z);
        let mut show_all = false;
        let view = chart_canvas(ui, key, p.size * z, |ui| {
            let (resp, mut painter) = ui.allocate_painter(p.size * z, Sense::hover());
            let o = resp.rect.min;
            painter.set_clip_rect(ui.clip_rect());
            if resp.hovered() {
                let zd = crate::views::chart_pinch(ui);
                if (zd - 1.0).abs() > 0.001 {
                    *act = Some(Action::SetZoom((z * zd).clamp(0.25, 1.8)));
                }
            }
            let at = |r: Rect| Rect::from_min_size(o + r.min.to_vec2() * z, r.size() * z);
            for (i, r, right) in &p.cards {
                let t = &ties[*i];
                // the more reasons, the stronger the line
                let w = line_s.width.max(1.0) + 0.8 * (t.why.len().min(4) as f32 - 1.0) + 0.4;
                let pts = curve(at(p.middle), at(*r), *right);
                painter.add(egui::epaint::CubicBezierShape::from_points_stroke(pts, false, Color32::TRANSPARENT, Stroke::new(w * z.max(0.6), rgb(t.group).gamma_multiply(0.8))));
            }
            for (g, r, n, more) in &p.heads {
                let r = at(*r);
                // the heading is a band of the group's own colour, so it reads over any picture
                let band = Rect::from_min_max(r.min, pos2(r.max.x, r.max.y - 6.0 * z));
                painter.rect_filled(band, 5.0, rgb(*g));
                let words = if *more > 0 { format!("{} ({} / {n})", trv(GROUPS[*g].0), n - more) } else { format!("{} ({n})", trv(GROUPS[*g].0)) };
                crate::charts::fit_text(&painter, pos2(band.min.x + 9.0 * z, band.center().y), band.max.x - 6.0, words, FontId::proportional(14.0 * z), on_accent(rgb(*g)));
                if *more > 0 {
                    let b = ui.interact(band, egui::Id::new(("fan_more", *g)), Sense::click()).on_hover_text(tr("Show all"));
                    crate::views::speak(&b, tr("Show all"));
                    show_all |= b.clicked();
                }
            }
            for (i, r, _) in &p.cards {
                let t = &ties[*i];
                app.fan_card(ui, &painter, at(*r), t.id, Some(t), (edge, box_c, hover_c, ink_c, accent, dark), z, act);
            }
            app.fan_card(ui, &painter, at(p.middle), sel, None, (edge, box_c, hover_c, ink_c, accent, dark), z, act);
        });
        app.float_bar(ui, view, act);
        if show_all {
            self.x.fanclub.all = true;
        }
    }

    /// One card: name and years, and the first reason they are here. Pointing at it lists them all.
    #[allow(clippy::too_many_arguments)]
    fn fan_card(&self, ui: &mut egui::Ui, painter: &egui::Painter, rect: Rect, id: u32, tie: Option<&Tie>, c: (Stroke, Color32, Color32, Color32, Color32, bool), z: f32, act: &mut Option<Action>) {
        let (edge, box_c, hover_c, ink_c, accent, dark) = c;
        let Some(p) = self.db.people.get(&id) else { return };
        let r = ui.interact(rect, egui::Id::new(("fan_card", id)), Sense::click());
        speak_person(&r, &self.db, id);
        let is_hl = self.hl == Some(id) && tie.is_some();
        let fill = match tie {
            None => accent,
            _ if is_hl => accent.gamma_multiply(0.35),
            _ if r.hovered() => hover_c,
            _ => box_c,
        };
        let ink = if tie.is_none() { on_accent(accent) } else { ink_c };
        card(painter, rect, 8.0, fill, edge, dark);
        if is_hl {
            painter.rect_stroke(rect, 5.0_f32, Stroke::new(3.0_f32, accent));
        }
        let clip = painter.with_clip_rect(rect.shrink(3.0));
        let first = styled_name(p);
        let second = under(p, &tie.map_or(String::new(), |t| if t.why.len() > 1 { format!("{}  +{}", t.why[0], t.why.len() - 1) } else { t.why[0].clone() }));
        let row = |k: f32, s: String, size: f32, c: Color32| crate::charts::fit_text(&clip, pos2(rect.min.x + 9.0 * z, rect.min.y + rect.height() * k), rect.max.x - 5.0, s, FontId::proportional(size * z), c);
        if second.is_empty() {
            row(0.5, first, 14.0, ink);
        } else {
            row(0.31, first, 14.0, ink);
            row(0.71, second, 12.0, ink.gamma_multiply(0.78));
        }
        self.sticky_mark(ui, painter, rect, id, act);
        r.context_menu(|ui| self.person_menu(ui, id, act));
        if r.double_clicked() {
            *act = Some(Action::TreeDouble(id));
        } else if r.clicked() {
            *act = Some(Action::Highlight(id));
        }
        if let Some(t) = tie {
            r.on_hover_ui(|ui| {
                crate::views::person_tip(ui, &self.db, id);
                ui.separator();
                for w in &t.why {
                    ui.label(format!("\u{2022} {w}"));
                }
            });
        }
    }

    /// The row for adding a tie: who they were to the person, then their name. Someone not in the
    /// tree yet is added on their own, linked to nobody else.
    fn fan_add(&mut self, ui: &mut egui::Ui, sel: u32) {
        let mut add: Option<Option<u32>> = None;
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("fan_role").selected_text(crate::i18n::tr_dyn(&self.assoc_role)).show_ui(ui, |ui| {
                for r in ASSOC_ROLES {
                    ui.selectable_value(&mut self.assoc_role, r.to_string(), trv(r));
                }
            });
            ui.add(egui::TextEdit::singleline(&mut self.assoc_q).hint_text(tr("search for the person")).desired_width(200.0));
            let q = self.assoc_q.trim().to_string();
            if !q.is_empty() {
                for i in self.db.sorted(&q).into_iter().filter(|i| *i != sel).take(5) {
                    if ui.link(format!("+ {}", self.db.label(i))).clicked() {
                        add = Some(Some(i));
                    }
                }
                if ui.button(trf("Add {} as a new person", &["Add ", " as a new person"], std::slice::from_ref(&q))).clicked() {
                    add = Some(None);
                }
            }
        });
        if let Some(who) = add {
            self.fan_link(sel, who);
        }
    }

    /// Records the tie, with someone in the tree or (None) a new person of the name typed.
    fn fan_link(&mut self, sel: u32, who: Option<u32>) {
        let name = self.assoc_q.trim().to_string();
        let other = who.unwrap_or_else(|| {
            let n = self.db.alloc();
            let (given, surname) = split_name(&name);
            self.db.people.insert(n, Person { name: name.clone(), given, surname, ..Default::default() });
            n
        });
        let role = self.assoc_role.clone();
        if let Some(p) = self.db.people.get_mut(&sel) {
            if !p.assoc.iter().any(|a| a.other == other && a.role == role) {
                p.assoc.push(Assoc { other, role, note: String::new() });
            }
        }
        self.assoc_q.clear();
        self.x.fanclub.ties = None;
        self.dirty = true;
    }

    /// The chart for paper, with every group that is shown on screen and everyone in it. Made from
    /// the tree as it may be printed, so living people and private details stay out.
    pub(crate) fn fanclub_html(&self, id: u32) -> String {
        let db = self.print_db();
        let ties = db.fan_club(id);
        let name = db.people.get(&id).map(styled_name).unwrap_or_default();
        let title = trf("Friends and neighbors of {}", &["Friends and neighbors of ", ""], &[name]);
        if ties.is_empty() {
            return crate::reports::page(&title, &format!("<p>{}</p>", crate::reports::esc(tr("Nobody outside the close family is linked to this person yet."))), false);
        }
        crate::reports::chart_page_html(&title, &fan_svg(&db, id, &ties, &self.x.fanclub.hidden))
    }
}

fn fan_svg(db: &Db, id: u32, ties: &[Tie], hidden: &[bool; 5]) -> String {
    use crate::reports::svg_text_in;
    let p = plan(ties, hidden, true);
    let hex = |g: usize| format!("#{:02x}{:02x}{:02x}", GROUPS[g].1[0], GROUPS[g].1[1], GROUPS[g].1[2]);
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" font-family=\"Georgia, serif\">", p.size.x, p.size.y);
    for (i, r, right) in &p.cards {
        let [a, b, c, d] = curve(p.middle, *r, *right);
        s.push_str(&format!("<path d=\"M{:.1} {:.1} C{:.1} {:.1} {:.1} {:.1} {:.1} {:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"1.4\"/>", a.x, a.y, b.x, b.y, c.x, c.y, d.x, d.y, hex(ties[*i].group)));
    }
    for (g, r, n, _) in &p.heads {
        // (dark letters with a line of the colour under them: a filled band may not be printed)
        s.push_str(&svg_text_in(r.min.x + 2.0, r.min.y + 17.0, r.width() - 4.0, 15.0, true, "#222", &format!("{} ({n})", trv(GROUPS[*g].0))));
        s.push_str(&format!("<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"2.5\" fill=\"{}\"/>", r.min.x, r.min.y + 22.0, r.width(), hex(*g)));
    }
    let mut boxed = |r: Rect, who: u32, why: Option<&Tie>| {
        let Some(q) = db.people.get(&who) else { return };
        let (fill, ink, sub) = if why.is_none() { ("#2f3a4f", "#fff", "#d8dde8") } else { ("#fbf8ef", "#111", "#555") };
        s.push_str(&format!("<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"4\" fill=\"{fill}\" stroke=\"#8a7d5a\" stroke-width=\"0.9\"/>", r.min.x, r.min.y, r.width(), r.height()));
        let below = under(q, &why.map_or(String::new(), |t| t.why.join("; ")));
        s.push_str(&svg_text_in(r.min.x + 8.0, r.min.y + r.height() * 0.42, r.width() - 16.0, 15.0, true, ink, &styled_name(q)));
        s.push_str(&svg_text_in(r.min.x + 8.0, r.min.y + r.height() * 0.79, r.width() - 16.0, 12.5, false, sub, &below));
    };
    boxed(p.middle, id, None);
    for (i, r, _) in &p.cards {
        boxed(*r, ties[*i].id, Some(&ties[*i]));
    }
    s.push_str("</svg>");
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(name: &str) -> Person {
        Person { name: name.into(), ..Default::default() }
    }

    fn cite(sid: u32, page: &str) -> Source {
        Source { sid: Some(sid), page: page.into(), ..Default::default() }
    }

    /// 1 John, his wife 2 and brother 3; 4 to 9 are not family.
    fn village() -> Db {
        let mut db = Db::default();
        for (i, n) in ["John Reed", "Ann Reed", "Will Reed", "Peter Moss", "Jane Dunn", "Carl Voss", "Olive Hart", "Ned Frost", "Old Reed"].iter().enumerate() {
            db.people.insert(i as u32 + 1, named(n));
        }
        db.next = 20;
        db.fams.insert(1, Family { h: Some(1), w: Some(2), md: "4 Jun 1901".into(), mp: "Boise, Idaho".into(), ..Default::default() });
        db.fams.insert(2, Family { h: Some(9), kids: vec![1, 3], ..Default::default() });
        db.sources.insert(1, SourceRec { title: "1910 United States Federal Census".into(), ..Default::default() });
        db.sources.insert(2, SourceRec { title: "Reed County deeds".into(), ..Default::default() });
        db
    }

    fn who(v: &[Tie], id: u32) -> Option<&Tie> {
        v.iter().find(|t| t.id == id)
    }

    #[test]
    fn a_page_is_the_same_however_it_is_written() {
        assert_eq!(page_of("Year: 1920; Census Place: Hellman, Marshall, Kansas; Roll: T625_543; Page: 4A; Enumeration District: 74").as_deref(), Some("E74 P4a Rt625_543"));
        assert_eq!(page_of("Sheet 4A, line 12"), page_of("sheet 4a, line 30"));
        assert_eq!(page_of("Volume 7, page 112").as_deref(), Some("P112 V7"));
        assert_eq!(page_of("p. 9"), page_of("Page 9"));
        assert_ne!(page_of("page 11"), page_of("page 112"));
        // no page: the same source alone says nothing
        for none in ["", "Ancestry.com Operations, Inc.; 2014", "Roll: 543", "page unknown", "Personal knowledge", "Ed Reed, 1910"] {
            assert_eq!(page_of(none), None, "{none}");
        }
    }

    #[test]
    fn entered_ties_count_both_ways_and_for_family() {
        let mut db = village();
        let tie = |other: u32, role: &str| Assoc { other, role: role.into(), note: String::new() };
        db.people.get_mut(&1).unwrap().assoc = vec![tie(4, "Neighbor"), tie(3, "Witness"), tie(99, "Friend")];
        db.people.get_mut(&5).unwrap().assoc = vec![tie(1, "Godparent")];
        let v = db.fan_club(1);
        assert_eq!(v.len(), 3, "{v:?}");
        assert_eq!(who(&v, 4).unwrap().group, 1);
        assert_eq!(who(&v, 3).unwrap().why, ["Witness"], "a brother who was a witness");
        assert_eq!((who(&v, 5).unwrap().group, who(&v, 5).unwrap().why[0].as_str()), (0, "John Reed: Godparent"));
        assert!(db.fan_club(77).is_empty());
    }

    #[test]
    fn neighbors_share_a_census_page_and_family_is_left_out() {
        let mut db = village();
        let page = |line: u32| format!("Census Place: Boise, Ada, Idaho; Page: 4A; Enumeration District: 12; Line: {line}");
        db.people.get_mut(&1).unwrap().sources.push(cite(1, &page(3)));
        db.people.get_mut(&2).unwrap().sources.push(cite(1, &page(4)));
        db.people.get_mut(&4).unwrap().sources.push(cite(1, &page(9)));
        // the same page number in another town, and another district
        db.people.get_mut(&5).unwrap().sources.push(cite(1, "Census Place: Nampa, Canyon, Idaho; Page: 4A; Enumeration District: 12"));
        db.people.get_mut(&6).unwrap().sources.push(cite(1, "Census Place: Boise, Ada, Idaho; Page: 4A; Enumeration District: 13"));
        // the same census under a title of its own
        db.people.get_mut(&7).unwrap().sources.push(Source { text: "1910 census of Idaho".into(), page: page(20), ..Default::default() });
        let v = db.fan_club(1);
        assert_eq!(v.iter().map(|t| t.id).collect::<Vec<_>>(), [7, 4], "{v:?}");
        assert!(v.iter().all(|t| t.group == 1 && t.why == ["Same page of the 1910 census"]));
    }

    #[test]
    fn events_records_and_photos() {
        let mut db = village();
        // a double wedding; the same day elsewhere; the same place that year only
        db.fams.insert(3, Family { h: Some(4), w: Some(5), md: "4 JUN 1901".into(), mp: "Boise, Idaho, USA".into(), ..Default::default() });
        db.people.get_mut(&6).unwrap().events.push(Event { kind: "Naturalization".into(), date: "4 Jun 1901".into(), place: "Salem, Oregon".into(), ..Default::default() });
        db.people.get_mut(&7).unwrap().events.push(Event { kind: "Naturalization".into(), date: "1901".into(), place: "Boise, Idaho".into(), ..Default::default() });
        // temple work done on one day for many is not a meeting
        for i in [1, 8] {
            db.people.get_mut(&i).unwrap().events.push(Event { kind: "LDS endowment".into(), date: "9 May 1950".into(), place: "Manti, Utah".into(), ..Default::default() });
        }
        let v = db.fan_club(1);
        assert_eq!(v.iter().map(|t| (t.id, t.group)).collect::<Vec<_>>(), [(5, 2), (4, 2)], "{v:?}");
        // the same page of a deed book, and a face in the same photo
        for i in [1, 7] {
            db.people.get_mut(&i).unwrap().sources.push(cite(2, "Book 3, page 40"));
        }
        db.people.get_mut(&8).unwrap().media.push(Media { file: "picnic.jpg".into(), caption: "Picnic".into(), faces: vec![Face { who: 1, r: [0.1; 4] }, Face { who: 6, r: [0.2; 4] }, Face { who: 2, r: [0.3; 4] }], ..Default::default() });
        let v = db.fan_club(1);
        assert_eq!((who(&v, 7).unwrap().group, who(&v, 7).unwrap().why[0].as_str()), (3, "Reed County deeds: Book 3, page 40"));
        assert_eq!((who(&v, 6).unwrap().group, who(&v, 6).unwrap().why[0].as_str()), (4, "Photo: Picnic"));
        assert!(who(&v, 8).is_some() && who(&v, 2).is_none());
    }

    #[test]
    fn witnesses_from_other_programs_are_found_from_both_sides() {
        let ged = "0 HEAD\n1 SOUR X\n1 GEDC\n2 VERS 5.5.1\n1 CHAR UTF-8\n0 @I1@ INDI\n1 NAME John /Reed/\n1 FAMS @F1@\n0 @I2@ INDI\n1 NAME Ann /Lee/\n1 FAMS @F1@\n0 @I3@ INDI\n1 NAME Peter /Moss/\n0 @F1@ FAM\n1 HUSB @I1@\n1 WIFE @I2@\n1 MARR\n2 DATE 4 JUN 1901\n2 ASSO @I3@\n3 RELA Witness\n0 TRLR\n";
        let db = crate::gedcom::parse_ged(ged);
        let id = |n: &str| *db.people.iter().find(|(_, p)| p.name.contains(n)).unwrap().0;
        let v = db.fan_club(id("John"));
        assert_eq!((v.len(), v[0].id, v[0].why.clone()), (1, id("Peter"), vec!["Witness: Marriage 1901".to_string()]));
        let back: Vec<u32> = db.fan_club(id("Peter")).iter().map(|t| t.id).collect();
        assert_eq!(back.len(), 2, "both of the couple");
    }

    #[test]
    fn nothing_overlaps_however_many_there_are() {
        for n in [1usize, 2, 5, 13, 60] {
            for all in [false, true] {
                let ties: Vec<Tie> = (0..n).map(|i| Tie { id: i as u32 + 2, group: (i * i) % 5, why: vec!["x".into()] }).collect();
                let p = plan(&ties, &[false; 5], all);
                let mut r: Vec<Rect> = p.cards.iter().map(|c| c.1).chain(p.heads.iter().map(|h| h.1)).collect();
                r.push(p.middle);
                for (i, a) in r.iter().enumerate() {
                    assert!(a.min.x >= 0.0 && a.min.y >= 0.0 && a.max.x <= p.size.x && a.max.y <= p.size.y, "{n} {all}: {a:?} in {:?}", p.size);
                    assert!(r[i + 1..].iter().all(|b| !a.shrink(0.1).intersects(b.shrink(0.1))), "{n} {all}");
                }
                // nobody is dropped without the heading saying so
                assert_eq!(p.cards.len() + p.heads.iter().map(|h| h.3).sum::<usize>(), n);
                assert!(!all || p.cards.len() == n);
            }
        }
        assert!(plan(&[Tie { id: 2, group: 1, why: vec![] }], &[true; 5], false).cards.is_empty());
    }

    #[test]
    fn adding_a_neighbor_and_printing_keeps_the_living_private() {
        let mut app = App::for_test(village());
        app.sel = Some(1);
        app.assoc_role = "Neighbor".into();
        app.assoc_q = "Mary Ann Pike".into();
        app.fan_link(1, None);
        let new = *app.db.people.iter().find(|(_, p)| p.surname == "Pike").unwrap().0;
        assert_eq!(app.db.people[&new].given, "Mary Ann");
        app.fan_link(1, Some(new));
        assert_eq!(app.fan_ties(1).len(), 1);
        app.db.people.get_mut(&1).unwrap().assoc.push(Assoc { other: 4, role: "Friend".into(), note: String::new() });
        app.db.people.get_mut(&4).unwrap().living = true;
        app.settings.hide_living = true;
        let h = app.fanclub_html(1);
        assert!(h.contains("Mary Ann Pike") && h.contains("Living") && !h.contains("Peter Moss"), "{h}");
        app.settings.hide_living = false;
        assert!(app.fanclub_html(1).contains("Peter Moss"));
        // a long name keeps its surname on paper
        if let Some(p) = app.db.people.get_mut(&4) {
            (p.name, p.bd) = ("Maria Magdalena Vandenberghe-Christiansen".into(), "1870".into());
        }
        let h = app.fanclub_html(1);
        assert!(h.contains("Vandenberghe-Christiansen") && h.contains("1870- \u{b7} Friend"), "{h}");
    }

    #[test]
    fn it_draws_empty_full_and_with_the_add_row() {
        let mut app = App::for_test(village());
        app.sel = Some(1);
        app.settings.ped_mode = 8;
        let ctx = egui::Context::default();
        let draw = |app: &mut App| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0))), ..Default::default() };
            let mut act = None;
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| app.fanclub_chart(ui, &mut act));
            });
            act
        };
        draw(&mut app);
        app.x.fanclub.adding = true;
        app.assoc_q = "moss".into();
        draw(&mut app);
        for i in 4..=8 {
            app.db.people.get_mut(&1).unwrap().assoc.push(Assoc { other: i, role: "Friend".into(), note: String::new() });
        }
        app.x.fanclub.ties = None;
        app.fit_req = true;
        assert!(matches!(draw(&mut app), Some(Action::SetZoom(_))));
    }
}
