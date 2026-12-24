//! Reports > Record forms: a pedigree chart and a family group record as ready-to-print PDFs,
//! filled in from the tree or left empty, with the Latter-day Saint ordinances and portraits when
//! wanted. Drawn straight into the PDF (see `pdfout.rs`), so they print the same on every computer.

use super::form::fit;
use super::*;

pub(crate) const ORDS: [(&str, &str, &str); 6] = [
    ("B", "Baptized", "LDS baptism"),
    ("C", "Confirmed", "LDS confirmation"),
    ("I", "Initiatory", "LDS initiatory"),
    ("E", "Endowed", "LDS endowment"),
    ("SP", "Sealed to parents", "LDS child sealing"),
    ("SS", "Sealed to spouse", "LDS spouse sealing"),
];

/// The pedigree chart, the family group record, and the two portrait charts.
pub(crate) const PEDIGREE: u8 = 0;
pub(crate) const GROUP: u8 = 1;
pub(crate) const OVALS: u8 = 2;
pub(crate) const ROUNDS: u8 = 3;

fn form_name(kind: u8) -> &'static str {
    match kind {
        GROUP => tr("Family group record"),
        OVALS => tr("Portrait pedigree"),
        ROUNDS => tr("Portrait family"),
        _ => tr("Pedigree chart"),
    }
}

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub(crate) struct FormOpts {
    /// PEDIGREE, GROUP, OVALS or ROUNDS.
    pub(crate) kind: u8,
    pub(crate) five: bool,
    /// The pedigree chart and portrait pedigree lie on their side.
    pub(crate) wide: bool,
    /// So do the family group record and portrait family.
    pub(crate) wide_family: bool,
    #[serde(skip)]
    pub(crate) blank: bool,
    pub(crate) lds: bool,
    pub(crate) photos: bool,
    /// Continuation charts for every line that goes on.
    #[serde(skip)]
    pub(crate) all: bool,
    pub(crate) sources: bool,
    pub(crate) notes: bool,
    pub(crate) by: String,
    /// Which of the person's families (0 the first).
    #[serde(skip)]
    pub(crate) family: usize,
}

impl Default for FormOpts {
    fn default() -> Self {
        FormOpts { kind: PEDIGREE, five: false, wide: false, wide_family: false, blank: false, lds: true, photos: false, all: false, sources: true, notes: false, by: String::new(), family: 0 }
    }
}

const INK: Rgb = [24, 24, 26];
const SOFT: Rgb = [92, 92, 96];
const FAINT: Rgb = [176, 176, 180];
const BAND: Rgb = [232, 232, 230];
const MARGIN: f32 = 34.0;

/// The pages, one under the other on a long drawing.
struct Pages<'a> {
    src: &'a Source,
    o: &'a FormOpts,
    w: f32,
    h: f32,
    n: usize,
    sc: Scene,
    pics: Vec<(u32, f32, f32)>,
}

/// An ordinance: whether it is done, its date and its temple.
#[derive(Default, Clone)]
struct Ord {
    done: bool,
    date: String,
    temple: String,
}

fn ord_of(e: Option<&Event>) -> Ord {
    let Some(e) = e else { return Ord::default() };
    let st = e.stat.trim().to_ascii_uppercase();
    let words = if st.is_empty() { String::new() } else { temples::status_label(&e.stat) };
    // what still has to be done is not ticked; a child who did not need it, or was born in the covenant, is
    let waiting = ["SUBMITTED", "CLEARED", "UNCLEARED", "QUALIFIED", "DNS", "DNS/CAN", "CANCELED", "CANCELLED", "RESERVED", "READY"].contains(&st.as_str());
    let known = !e.date.trim().is_empty() || !e.temp.trim().is_empty() || !e.place.trim().is_empty() || !st.is_empty();
    let date = if e.date.trim().is_empty() { words } else { show_date(&e.date) };
    Ord { done: known && !waiting, date, temple: if e.temp.trim().is_empty() { e.place.clone() } else { e.temp.trim().to_string() } }
}

/// Which of the six ordinances are done.
pub(super) fn done(db: &Db, id: u32) -> [bool; 6] {
    let mut out = [false; 6];
    let Some(p) = db.people.get(&id) else { return out };
    for (i, (_, _, kind)) in ORDS.iter().enumerate().take(5) {
        out[i] = ord_of(p.events.iter().find(|e| e.kind == *kind)).done;
    }
    out[5] = db.fams_of(id).iter().filter_map(|f| db.fams.get(f)).flat_map(|f| f.events.iter()).any(|e| e.kind == ORDS[5].2 && ord_of(Some(e)).done);
    out
}

/// The little boxes on a wall chart: filled, with the letter cut out, when the ordinance is done.
pub(super) fn boxes(sc: &mut Scene, at: (f32, f32), size: f32, done: [bool; 6], ink: Rgb, soft: Rgb, sheet: Rgb) {
    let (mut x, y) = at;
    for (i, (k, _, _)) in ORDS.iter().enumerate() {
        let w = if k.len() > 1 { size * 1.45 } else { size };
        sc.path(round_rect(x, y, w, size, 0.0), done[i].then_some(ink), Some((if done[i] { ink } else { soft }, size * 0.06)));
        let s = size * 0.78;
        sc.text(x + (w - text_w(Face::SansBold, s, k)) / 2.0, y + size * 0.79, s, Face::SansBold, if done[i] { sheet } else { soft }, k.to_string());
        x += w + size * 0.25;
    }
}

/// How wide they are together.
pub(super) fn boxes_w(size: f32) -> f32 {
    ORDS.iter().map(|k| if k.0.len() > 1 { size * 1.7 } else { size * 1.25 }).sum()
}

/// Today, the way dates are written in the tree: 15 Dec 2026.
fn today_words() -> String {
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let t = today();
    match t.split('-').collect::<Vec<_>>()[..] {
        [y, m, d] => show_date(&format!("{} {} {y}", d.trim_start_matches('0'), M[m.parse::<usize>().unwrap_or(1).clamp(1, 12) - 1])),
        _ => t.clone(),
    }
}

impl Pages<'_> {
    fn top(&self) -> f32 {
        (self.n - 1) as f32 * self.h
    }
    fn new_page(&mut self) {
        self.n += 1;
    }
    fn text(&mut self, x: f32, y: f32, size: f32, face: Face, ink: Rgb, s: &str) {
        let t = self.top();
        self.sc.text(x, y + t, size, face, ink, s);
    }
    /// Words no wider than `w`: smaller first, then cut.
    fn fitted(&mut self, x: f32, y: f32, size: f32, face: Face, ink: Rgb, s: &str, w: f32) -> f32 {
        let (s, size) = fit(face, size, s, w.max(1.0), 0.72);
        self.text(x, y, size, face, ink, &s);
        text_w(face, size, &s)
    }
    fn right(&mut self, x: f32, y: f32, size: f32, face: Face, ink: Rgb, s: &str) {
        self.text(x - text_w(face, size, s), y, size, face, ink, s);
    }
    fn line(&mut self, a: (f32, f32), b: (f32, f32), ink: Rgb, w: f32) {
        let t = self.top();
        self.sc.line((a.0, a.1 + t), (b.0, b.1 + t), ink, w);
    }
    fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, fill: Option<Rgb>, line: Option<(Rgb, f32)>) {
        let t = self.top();
        self.sc.path(round_rect(x, y + t, w, h, 0.0), fill, line);
    }
    fn person(&self, id: Option<u32>) -> Option<(u32, &Person)> {
        let id = id?;
        Some((id, self.src.db.people.get(&id)?))
    }
    fn ords(&self, id: Option<u32>, fam: Option<u32>) -> [Ord; 6] {
        let mut out: [Ord; 6] = Default::default();
        let Some((id, p)) = self.person(id) else { return out };
        for (i, (_, _, kind)) in ORDS.iter().enumerate().take(5) {
            out[i] = ord_of(p.events.iter().find(|e| e.kind == *kind));
        }
        let db = &self.src.db;
        let fams = match fam {
            Some(f) => vec![f],
            None => db.fams_of(id),
        };
        out[5] = ord_of(fams.iter().filter_map(|f| db.fams.get(f)).flat_map(|f| f.events.iter()).find(|e| e.kind == ORDS[5].2));
        out
    }
    /// A portrait in a thin frame. Nothing is drawn when there is none, unless the form is for writing on.
    fn photo(&mut self, id: Option<u32>, x: f32, y: f32, w: f32, h: f32) {
        let t = self.top();
        if let Some(id) = id.filter(|i| self.src.portrait(*i).is_some()) {
            self.sc.items.push(Item::Pic { x, y: y + t, w, h, pic: self.pics.len(), round: 1.0 });
            self.pics.push((id, w, h));
        }
        self.sc.path(round_rect(x, y + t, w, h, 1.0), None, Some((FAINT, 0.5)));
    }
    /// The little boxes: black with a white letter when the ordinance is done.
    fn ticks(&mut self, x: f32, y: f32, size: f32, ords: &[Ord; 6]) {
        let mut x = x;
        for (i, (k, _, _)) in ORDS.iter().enumerate() {
            let w = if k.len() > 1 { size * 1.45 } else { size };
            let done = ords[i].done;
            self.rect(x, y, w, size, done.then_some(INK), Some((if done { INK } else { SOFT }, 0.45)));
            let s = size * 0.78;
            self.text(x + (w - text_w(Face::SansBold, s, k)) / 2.0, y + size * 0.79, s, Face::SansBold, if done { [255; 3] } else { SOFT }, k);
            x += w + size * 0.25;
        }
    }
    fn ticks_w(size: f32) -> f32 {
        boxes_w(size)
    }
    fn footer(&mut self, page: Option<(usize, usize)>) {
        let y = self.h - MARGIN;
        let (l, r) = (MARGIN, self.w - MARGIN);
        self.line((l, y - 11.0), (r, y - 11.0), FAINT, 0.5);
        let a = tr("Prepared by");
        self.text(l, y, 7.0, Face::Sans, SOFT, a);
        let x = l + text_w(Face::Sans, 7.0, a) + 5.0;
        let d = tr("Date");
        let dx = l + (r - l) * 0.56;
        let by = self.o.by.trim().to_string();
        if by.is_empty() || self.o.blank {
            self.line((x, y + 1.0), (dx - 12.0, y + 1.0), FAINT, 0.5);
        } else {
            self.fitted(x, y, 8.0, Face::Sans, INK, &by, dx - x - 12.0);
        }
        self.text(dx, y, 7.0, Face::Sans, SOFT, d);
        let x = dx + text_w(Face::Sans, 7.0, d) + 5.0;
        if self.o.blank {
            self.line((x, y + 1.0), (x + 90.0, y + 1.0), FAINT, 0.5);
        } else {
            let t = today_words();
            self.text(x, y, 8.0, Face::Sans, INK, &t);
        }
        if let Some((a, b)) = page {
            let s = trf("Page {} of {}", &["Page ", " of ", ""], &[a.to_string(), b.to_string()]);
            self.right(r, y, 7.0, Face::Sans, SOFT, &s);
        }
    }
}

// ------------------------------------------------------------------ the pedigree chart

/// One chart of a set: whose it is, and which number on which chart they were.
struct PedChart {
    root: Option<u32>,
    from: Option<(usize, usize)>,
    /// For a place in the last column, the chart that goes on from there.
    on: HashMap<usize, usize>,
}

fn charts_for(src: &Source, o: &FormOpts, gens: usize) -> Vec<PedChart> {
    let mut v = vec![PedChart { root: (!o.blank).then_some(src.root), from: None, on: HashMap::new() }];
    if o.blank || !o.all {
        return v;
    }
    let mut begun: HashMap<u32, usize> = HashMap::from([(src.root, 1)]);
    let mut i = 0;
    while i < v.len() {
        let anc = charts::ahnen(&src.db, v[i].root.unwrap(), gens);
        for n in 1 << (gens - 1)..1 << gens {
            let Some(p) = anc.get(n).copied().flatten() else { continue };
            let (f, m) = src.db.parents(p);
            if f.or(m).is_none() {
                continue;
            }
            // someone reached twice (cousins who married) has one chart, not two
            let no = match begun.get(&p) {
                Some(c) => *c,
                None if v.len() < 400 => {
                    v.push(PedChart { root: Some(p), from: Some((n, i + 1)), on: HashMap::new() });
                    begun.insert(p, v.len());
                    v.len()
                }
                None => continue,
            };
            v[i].on.insert(n, no);
        }
        i += 1;
    }
    v
}

fn pedigree(pg: &mut Pages, chart: &PedChart, no: usize, total: usize) {
    let o = pg.o;
    let gens = if o.five { 5 } else { 4 };
    pg.new_page();
    let (l, r) = (MARGIN, pg.w - MARGIN);
    pg.text(l, 50.0, 19.0, Face::SansBold, INK, tr("Pedigree chart"));
    let blank = o.blank;
    let label = tr("Chart no.");
    if blank {
        pg.right(r - 34.0, 46.0, 9.0, Face::Sans, INK, label);
        pg.line((r - 30.0, 47.0), (r, 47.0), SOFT, 0.5);
    } else {
        pg.right(r, 46.0, 10.0, Face::SansBold, INK, &format!("{label} {no}"));
    }
    let same = match (blank, chart.from) {
        (true, _) => Some(("____".to_string(), "____".to_string())),
        (_, Some((n, c))) => Some((n.to_string(), c.to_string())),
        _ => None,
    };
    if let Some((n, c)) = same {
        let s = trf("No. 1 on this chart is no. {} on chart no. {}", &["No. 1 on this chart is no. ", " on chart no. ", ""], &[n, c]);
        pg.text(l, 64.0, 7.5, Face::Sans, SOFT, &s);
    }
    pg.line((l, 70.0), (r, 70.0), INK, 1.1);
    let (top, bottom) = (78.0, pg.h - MARGIN - if o.lds { 38.0 } else { 16.0 });
    let hh = bottom - top;
    let (w, half) = (r - l, |g: usize| hh / (1 << (g + 1)) as f32);
    let wide = pg.w > pg.h;
    // the first columns step in a little; the rest share the width
    let steps = if wide { 1 } else { 2 };
    let col = (w - 17.0 * steps as f32) / (gens - steps) as f32;
    let x = |g: usize| l + if g <= steps { 17.0 * g as f32 } else { 17.0 * steps as f32 + col * (g - steps) as f32 };
    let anc = chart.root.map(|r| charts::ahnen(&pg.src.db, r, gens)).unwrap_or_default();
    let (ns, fs, lead) = (9.0f32, 6.9f32, 8.1f32);
    for g in 0..gens {
        let room = half(g) * 2.0;
        let last = g + 1 == gens;
        // how many lines of facts there is height for
        let (under, boxes) = if o.lds { if room > 62.0 { (10.0, 7.4) } else if room > 50.0 { (9.0, 6.8) } else { (0.0, 6.0) } } else { (0.0, 0.0) };
        let lines = [6usize, 5, 4, 2].into_iter().find(|n| ns + 4.0 + under + *n as f32 * lead <= room.min(150.0)).unwrap_or(2);
        for i in 0..1usize << g {
            let n = (1 << g) + i;
            let id = anc.get(n).copied().flatten();
            let p = pg.person(id).map(|p| p.1.clone());
            let y = top + half(g) * (2 * i + 1) as f32;
            let x0 = x(g);
            // a line that steps in runs on over the next columns, as far as there is nothing above or below
            let stepped = g < steps;
            let end = if last { r } else if stepped { x(steps + 1).min(r) - 8.0 } else { x(g + 1) };
            let fx = if stepped { x(g + 1) + 4.0 } else { x0 + 4.0 };
            pg.line((x0, y), (end, y), INK, 0.7);
            let num = n.to_string();
            pg.text(x0 + 1.5, y - 2.6, 7.0, Face::SansBold, SOFT, &num);
            let nx = x0 + 4.0 + text_w(Face::SansBold, 7.0, &num);
            let mut name_end = end - 2.0;
            // where the line goes on
            if last {
                let on = chart.on.get(&n).map(|c| trf("Chart {}", &["Chart ", ""], &[c.to_string()])).or(blank.then(|| trf("Chart {}", &["Chart ", ""], &["___".to_string()])));
                let on = on.or_else(|| id.filter(|p| { let q = pg.src.db.parents(*p); q.0.or(q.1).is_some() }).map(|_| "→".to_string()));
                if let Some(s) = on {
                    let s = if s == "→" { tr("more").to_string() } else { s };
                    pg.right(r, y - 2.6, 6.2, Face::Sans, SOFT, &s);
                    name_end -= text_w(Face::Sans, 6.2, &s) + 4.0;
                }
            }
            if under == 0.0 && o.lds {
                let tw = Pages::ticks_w(boxes);
                let ords = pg.ords(id, None);
                pg.ticks(name_end - tw, y - 8.2, boxes, &ords);
                name_end -= tw + 3.0;
            }
            if let Some(p) = &p {
                pg.fitted(nx, y - 2.6, ns, Face::SansBold, INK, &display_name(p), name_end - nx);
            }
            let mut yy = y + 2.0;
            let mut fx = fx;
            if o.photos && lines >= 4 {
                let (pw, ph) = (30.0f32.min(room * 0.5), 38.0f32.min(room * 0.62));
                if blank || id.is_some_and(|i| pg.src.portrait(i).is_some()) {
                    pg.photo(id, fx, y + 3.0, pw, ph);
                    fx += pw + 4.0;
                }
            }
            if under > 0.0 {
                let ords = pg.ords(id, None);
                pg.ticks(fx, y + 2.6, boxes, &ords);
                yy += under;
            }
            let man = i % 2 == 0;
            let child = if g == 0 { None } else { anc.get(n / 2).copied().flatten() };
            let wed = id.and_then(|id| pg.src.db.fams_of(id).iter().filter_map(|f| pg.src.db.fams.get(f)).find(|f| child.is_none_or(|c| f.kids.contains(&c))).map(|f| (f.md.clone(), f.mp.clone()))).unwrap_or_default();
            let e = Person::default();
            let q = p.as_ref().unwrap_or(&e);
            let both = |d: &str, pl: &str| [show_date(d), pl.trim().to_string()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
            let born = q.bd.trim().is_empty() && q.bp.trim().is_empty() && !(q.chd.trim().is_empty() && q.chp.trim().is_empty());
            let (bl, bd, bp) = if born { (tr("Chr."), &q.chd, &q.chp) } else { (tr("Born"), &q.bd, &q.bp) };
            let place = tr("Place");
            let mut f: Vec<(&str, String)> = Vec::new();
            if lines >= 4 {
                f.push((bl, show_date(bd)));
                f.push((place, bp.trim().to_string()));
                if man && lines >= 6 {
                    f.push((tr("Married"), show_date(&wed.0)));
                    f.push((place, wed.1.trim().to_string()));
                } else if man && lines == 5 {
                    f.push((tr("Married"), both(&wed.0, &wed.1)));
                }
                f.push((tr("Died"), show_date(&q.dd)));
                f.push((place, q.dp.trim().to_string()));
            } else {
                f.push((bl, both(bd, bp)));
                f.push((tr("Died"), both(&q.dd, &q.dp)));
            }
            let lw = [bl, place, tr("Died"), if man { tr("Married") } else { "" }].iter().map(|s| text_w(Face::Sans, 5.8, s)).fold(0.0, f32::max) + 3.5;
            for (k, v) in f {
                yy += lead;
                pg.text(fx, yy - 1.4, 5.8, Face::Sans, SOFT, k);
                if v.is_empty() {
                    pg.line((fx + lw, yy), (end - 3.0, yy), FAINT, 0.4);
                } else {
                    pg.fitted(fx + lw, yy - 1.4, fs, Face::Sans, INK, &v, end - 3.0 - fx - lw);
                }
            }
            // the bracket to the parents
            if !last {
                let (px, d) = (x(g + 1), half(g + 1));
                pg.line((px, y - d), (px, y - if stepped { 12.0 } else { 0.0 }), INK, 0.7);
                pg.line((px, y), (px, y + d), INK, 0.7);
            }
        }
    }
    if o.lds {
        let mut x = l;
        let y = pg.h - MARGIN - 17.0;
        pg.rect(x, y - 5.6, 6.6, 6.6, Some(INK), None);
        let s = tr("done");
        pg.text(x + 9.0, y, 6.4, Face::Sans, SOFT, s);
        x += 9.0 + text_w(Face::Sans, 6.4, s) + 10.0;
        for (k, n, _) in ORDS {
            pg.text(x, y, 6.4, Face::SansBold, INK, k);
            x += text_w(Face::SansBold, 6.4, k) + 3.0;
            let n = tr_dyn(n);
            pg.text(x, y, 6.4, Face::Sans, SOFT, &n);
            x += text_w(Face::Sans, 6.4, &n) + 9.0;
        }
    }
    pg.footer((total > 1).then_some((no, total)));
}

// ------------------------------------------------------------------ the family group record

const ROW: f32 = 13.6;

struct Group {
    y: f32,
    /// Page numbers are written at the end, when it is known how many there are.
    first: usize,
    title: String,
}

impl Group {
    fn room(&mut self, pg: &mut Pages, h: f32) {
        if self.y + h > pg.h - MARGIN - 18.0 {
            self.begin(pg);
        }
    }
    fn begin(&mut self, pg: &mut Pages) {
        pg.new_page();
        let (l, r) = (MARGIN, pg.w - MARGIN);
        pg.text(l, 48.0, 18.0, Face::SansBold, INK, tr("Family group record"));
        let w = text_w(Face::SansBold, 18.0, tr("Family group record"));
        let t = self.title.clone();
        if !t.is_empty() {
            let (s, size) = fit(Face::Sans, 9.5, &t, r - l - w - 16.0, 0.6);
            pg.right(r, 48.0, size, Face::Sans, SOFT, &s);
        }
        pg.line((l, 55.0), (r, 55.0), INK, 1.1);
        self.y = 61.0;
    }
}

/// A person on the record: a band with the name, then facts at the left and ordinances at the right.
#[allow(clippy::too_many_arguments)]
fn block(pg: &mut Pages, g: &mut Group, head: &str, id: Option<u32>, fam: Option<u32>, facts: Vec<(&'static str, String, String)>, sex: bool, with_ss: bool) {
    let o = pg.o;
    let rows = if o.lds { facts.len().max(if with_ss { 6 } else { 5 }) } else { facts.len() };
    let h = 16.0 + rows as f32 * ROW;
    g.room(pg, h + 4.0);
    let (l, r, y) = (MARGIN, pg.w - MARGIN, g.y);
    pg.rect(l, y, r - l, 16.0, Some(BAND), None);
    pg.text(l + 4.0, y + 11.0, 7.5, Face::SansBold, SOFT, head);
    let nx = l + 8.0 + text_w(Face::SansBold, 7.5, head).max(34.0);
    let p = pg.person(id).map(|p| p.1.clone());
    let mut right = r - 4.0;
    if sex {
        let s = p.as_ref().map(|p| p.sex.clone()).unwrap_or_default();
        for (k, name) in [("F", tr("Female")), ("M", tr("Male"))] {
            let w = text_w(Face::Sans, 6.4, name);
            pg.text(right - w, y + 10.6, 6.4, Face::Sans, SOFT, name);
            let bx = right - w - 9.5;
            pg.rect(bx, y + 4.6, 6.6, 6.6, Some([255; 3]), Some((SOFT, 0.5)));
            if s == k {
                pg.line((bx + 1.2, y + 5.8), (bx + 5.4, y + 10.0), INK, 1.0);
                pg.line((bx + 5.4, y + 5.8), (bx + 1.2, y + 10.0), INK, 1.0);
            }
            right = bx - 7.0;
        }
    }
    if let Some(p) = &p {
        pg.fitted(nx, y + 11.6, 10.5, Face::SansBold, INK, &display_name(p), right - nx - 4.0);
    }
    let mut x = l;
    let top = y + 16.0;
    if o.photos {
        let ph = (rows as f32 * ROW - 6.0).min(74.0);
        let pw = ph * 0.8;
        if id.is_some_and(|i| pg.src.portrait(i).is_some()) || o.blank {
            pg.photo(id, l + 4.0, top + 3.0, pw, ph);
        }
        x += pw + 8.0;
    }
    // at the right, the ordinances: name, date, temple
    let split = if o.lds { r - (r - x) * 0.36 } else { r };
    let (c1, c2) = (x + 50.0, x + 50.0 + (split - x - 50.0) * 0.34);
    for (i, (k, a, b)) in facts.iter().enumerate() {
        let y1 = top + (i + 1) as f32 * ROW;
        pg.line((x, y1), (split - if o.lds { 6.0 } else { 0.0 }, y1), FAINT, 0.45);
        pg.text(x + 4.0, y1 - 3.8, 6.6, Face::Sans, SOFT, k);
        let end = split - if o.lds { 8.0 } else { 2.0 };
        if b == "\u{1}" {
            // one thing across both columns: a name
            pg.fitted(c1, y1 - 3.6, 8.0, Face::Sans, INK, a, end - c1);
        } else {
            pg.fitted(c1, y1 - 3.6, 8.0, Face::Sans, INK, a, c2 - c1 - 5.0);
            pg.fitted(c2, y1 - 3.6, 8.0, Face::Sans, INK, b, end - c2);
        }
    }
    if o.lds {
        let ords = pg.ords(id, fam);
        let (d, t) = (split + (r - split) * 0.43, split + (r - split) * 0.76);
        for (i, (_, n, _)) in ORDS.iter().enumerate().take(if with_ss { 6 } else { 5 }) {
            let y1 = top + (i + 1) as f32 * ROW;
            pg.line((split, y1), (r, y1), FAINT, 0.45);
            pg.rect(split + 1.0, y1 - 9.4, 5.8, 5.8, ords[i].done.then_some(INK), Some((SOFT, 0.45)));
            pg.fitted(split + 9.5, y1 - 3.8, 6.4, Face::Sans, SOFT, &tr_dyn(n), d - split - 11.0);
            pg.fitted(d, y1 - 3.6, 7.2, Face::Sans, INK, &ords[i].date.clone(), t - d - 3.0);
            pg.fitted(t, y1 - 3.6, 7.2, Face::Sans, INK, &ords[i].temple.clone(), r - t - 1.0);
        }
        pg.line((split - 3.0, top), (split - 3.0, y + h), SOFT, 0.5);
    }
    pg.line((l, y + h), (r, y + h), SOFT, 0.8);
    g.y = y + h + 4.0;
}

fn group(pg: &mut Pages) {
    let o = pg.o;
    let db = &pg.src.db;
    let root = pg.src.root;
    let fid = if o.blank { None } else { families(db, root).get(o.family).copied() };
    let f = fid.and_then(|f| db.fams.get(&f)).cloned().unwrap_or_default();
    // these look at the tree rather than the page, so both can be used at once
    let tree = pg.src;
    let person = |id: Option<u32>| id.and_then(|i| tree.db.people.get(&i));
    let name = |id: Option<u32>| person(id).map(display_name).unwrap_or_default();
    let alone = fid.is_none() && !o.blank;
    let (h, w) = if alone { if db.people.get(&root).is_some_and(|p| p.sex == "F") { (None, Some(root)) } else { (Some(root), None) } } else { (f.h, f.w) };
    let title = [name(h), name(w)].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" + ");
    let mut g = Group { y: 0.0, first: pg.n + 1, title };
    g.begin(pg);
    if o.lds || o.blank {
        // what the columns are for
        let (l, r) = (MARGIN, pg.w - MARGIN);
        let x = l + if o.photos { 67.0 } else { 0.0 };
        let split = if o.lds { r - (r - x) * 0.36 } else { r };
        let y = g.y + 5.5;
        pg.text(x + 50.0, y, 6.2, Face::Sans, SOFT, tr("Date"));
        pg.text(x + 50.0 + (split - x - 50.0) * 0.34, y, 6.2, Face::Sans, SOFT, tr("Place"));
        if o.lds {
            pg.text(split, y, 6.2, Face::SansBold, SOFT, tr("LDS ordinances"));
            pg.text(split + (r - split) * 0.43, y, 6.2, Face::Sans, SOFT, tr("Date"));
            pg.text(split + (r - split) * 0.76, y, 6.2, Face::Sans, SOFT, tr("Temple"));
        }
        g.y += 9.0;
    }
    let life = |id: Option<u32>| {
        let e = Person::default();
        let p = person(id).unwrap_or(&e);
        let t = |s: &str| s.trim().to_string();
        vec![
            (tr("Born"), show_date(&p.bd), t(&p.bp)),
            (tr("Christened"), show_date(&p.chd), t(&p.chp)),
            (tr("Died"), show_date(&p.dd), t(&p.dp)),
            (tr("Buried"), show_date(&p.bud), t(&p.bup)),
        ]
    };
    let across = "\u{1}".to_string();
    let folks = |id: Option<u32>| {
        let (a, b) = id.map(|i| db.parents(i)).unwrap_or((None, None));
        [(tr("Father"), name(a), across.clone()), (tr("Mother"), name(b), across.clone())]
    };
    let mut hf = life(h);
    hf.push((tr("Married"), show_date(&f.md), f.mp.trim().to_string()));
    hf.extend(folks(h));
    let mut wf = life(w);
    wf.extend(folks(w));
    let mut kids: Vec<(Option<u32>, Vec<(&'static str, String, String)>, Option<u32>)> = Vec::new();
    for k in f.kids.iter().filter(|k| db.people.contains_key(k)) {
        let mut v = life(Some(*k));
        let mine = db.fams_of(*k);
        let m = mine.first().and_then(|f| db.fams.get(f)).cloned().unwrap_or_default();
        let mate = [m.h, m.w].into_iter().flatten().find(|p| p != k);
        v.push((tr("Spouse"), name(mate), across.clone()));
        v.push((tr("Married"), show_date(&m.md), m.mp.trim().to_string()));
        kids.push((Some(*k), v, mine.first().copied()));
    }
    if o.blank {
        // seven, so the form is two pages: one sheet, printed on both sides
        for _ in 0..7 {
            let mut v = life(None);
            v.push((tr("Spouse"), String::new(), across.clone()));
            v.push((tr("Married"), String::new(), String::new()));
            kids.push((None, v, None));
        }
    }
    // other marriages of either, and of the children after the first
    let mut other: Vec<String> = Vec::new();
    let wed = |who: u32, fam: u32| -> Option<String> {
        let f = db.fams.get(&fam)?;
        let mate = [f.h, f.w].into_iter().flatten().find(|p| *p != who);
        let mut s = format!("{} + {}", name(Some(who)), mate.map(|m| name(Some(m))).unwrap_or_else(|| "?".into()));
        for x in [show_date(&f.md), f.mp.trim().to_string()] {
            if !x.is_empty() {
                s += &format!(", {x}");
            }
        }
        if o.lds {
            let e = ord_of(f.events.iter().find(|e| e.kind == ORDS[5].2));
            if e.done {
                s += &format!(". {}: {} {}", tr("Sealed to spouse"), e.date, e.temple);
            }
        }
        Some(s.trim_end().to_string())
    };
    for p in [h, w].into_iter().flatten() {
        other.extend(db.fams_of(p).into_iter().filter(|x| Some(*x) != fid).filter_map(|x| wed(p, x)));
    }
    for k in &f.kids {
        other.extend(db.fams_of(*k).into_iter().skip(1).filter_map(|x| wed(*k, x)));
    }
    let mut srcs: Vec<String> = Vec::new();
    if o.sources && !o.blank {
        for (_, p) in [h, w].into_iter().chain(f.kids.iter().map(|k| Some(*k))).filter_map(|i| pg.person(i)) {
            for s in &p.sources {
                let t = db.cite_text(s);
                if !t.trim().is_empty() && !srcs.contains(&t) {
                    srcs.push(t);
                }
            }
        }
    }
    let srcs: Vec<String> = srcs.into_iter().enumerate().map(|(i, s)| format!("{}. {}", i + 1, s.split_whitespace().collect::<Vec<_>>().join(" "))).collect();
    let mut notes: Vec<String> = Vec::new();
    if o.notes && !o.blank {
        for (_, p) in [h, w].into_iter().filter_map(|i| pg.person(i)) {
            if !p.notes.trim().is_empty() {
                notes.push(format!("{}:", display_name(p)));
                notes.extend(richnote::to_plain(p.notes.trim()).lines().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()));
            }
        }
    }
    block(pg, &mut g, tr("Husband"), h, fid, hf, false, true);
    block(pg, &mut g, tr("Wife"), w, fid, wf, false, false);
    let head = |pg: &mut Pages, g: &mut Group, s: &str| {
        g.room(pg, 120.0);
        pg.text(MARGIN, g.y + 9.5, 10.0, Face::SansBold, INK, s);
        g.y += 14.0;
    };
    if !kids.is_empty() {
        head(pg, &mut g, tr("Children, in order of birth"));
    }
    for (i, (k, v, fam)) in kids.into_iter().enumerate() {
        let n = trf("Child {}", &["Child ", ""], &[(i + 1).to_string()]);
        block(pg, &mut g, &n, k, fam.or(Some(0)), v, true, true);
    }
    if alone || (!o.blank && f.kids.is_empty()) {
        pg.text(MARGIN, g.y + 10.0, 8.0, Face::Sans, SOFT, tr("No children recorded"));
        g.y += 18.0;
    }
    for (title, list, lines) in [(tr("Other marriages"), other, 4), (tr("Sources"), srcs, 9), (tr("Notes"), notes, 9)] {
        if o.blank {
            let h = 14.0 + lines as f32 * ROW;
            g.room(pg, h);
            pg.text(MARGIN, g.y + 9.5, 9.0, Face::SansBold, INK, title);
            for i in 1..=lines {
                let y = g.y + 14.0 + i as f32 * ROW;
                pg.line((MARGIN, y), (pg.w - MARGIN, y), FAINT, 0.45);
            }
            g.y += h + 6.0;
        } else if !list.is_empty() {
            g.room(pg, 40.0);
            pg.text(MARGIN, g.y + 9.5, 9.0, Face::SansBold, INK, title);
            g.y += 15.0;
            for s in list {
                for (i, l) in wrap(Face::Sans, 7.6, &s, pg.w - 2.0 * MARGIN - 10.0).into_iter().enumerate() {
                    g.room(pg, 11.0);
                    pg.text(MARGIN + if i > 0 { 10.0 } else { 0.0 }, g.y + 7.5, 7.6, Face::Sans, INK, &l);
                    g.y += 10.0;
                }
                g.y += 1.5;
            }
            g.y += 6.0;
        }
    }
    // now the number of pages is known
    let last = pg.n;
    for n in g.first..=last {
        pg.n = n;
        pg.footer(Some((n + 1 - g.first, last + 1 - g.first)));
    }
    pg.n = last;
}

/// The families a record can be made for: those the person is a parent in, then the one they were a child in.
fn families(db: &Db, id: u32) -> Vec<u32> {
    let mut v = db.fams_of(id);
    v.extend(db.famc(id));
    v.retain(|f| db.fams.contains_key(f));
    v
}

/// Whether the paper lies on its side.
fn lies(o: &FormOpts) -> bool {
    if matches!(o.kind, PEDIGREE | OVALS) { o.wide } else { o.wide_family }
}

// ------------------------------------------------------------------ the portrait charts

const GILT: Rgb = [158, 124, 62];

impl Pages<'_> {
    /// Someone's portrait in a frame, middle at (x, y), with the name and years underneath.
    /// With no portrait the frame has their initials; on an empty form it is left empty.
    #[allow(clippy::too_many_arguments)]
    fn framed(&mut self, id: Option<u32>, x: f32, y: f32, w: f32, h: f32, room: f32, size: f32, hint: &str) {
        let t = self.top();
        let p = self.person(id).map(|p| p.1.clone());
        let ring = match p.as_ref().map(|p| p.sex.as_str()) {
            Some("M") => [84, 106, 134],
            Some("F") => [164, 98, 104],
            _ => GILT,
        };
        let (l, tp) = (x - w / 2.0, y - h / 2.0);
        if let Some(i) = id.filter(|i| self.src.portrait(*i).is_some()) {
            self.sc.items.push(Item::Pic { x: l, y: tp + t, w, h, pic: self.pics.len(), round: -1.0 });
            self.pics.push((i, w, h));
            self.sc.path(pdfout::oval(l, tp + t, w, h), None, Some((ring, w * 0.035)));
        } else {
            self.sc.path(pdfout::oval(l, tp + t, w, h), Some(if p.is_some() { mix([255; 3], ring, 0.12) } else { [255; 3] }), Some((if p.is_some() { ring } else { SOFT }, w * 0.022)));
            if let Some(p) = &p {
                let name = display_name(p);
                let words: Vec<char> = name.split_whitespace().filter_map(|w| w.chars().find(|c| c.is_alphabetic())).collect();
                let s: String = match words[..] {
                    [a] => a.to_string(),
                    [a, .., b] => format!("{a}{b}"),
                    _ => String::new(),
                };
                let z = w * 0.34;
                self.text(x - text_w(Face::Serif, z, &s) / 2.0, y + z * 0.32, z, Face::Serif, mix(ring, [255; 3], 0.25), &s);
            }
        }
        let mut yy = y + h / 2.0 + size * 1.15;
        if let Some(p) = &p {
            let name = display_name(p);
            let mut v = wrap(Face::SansBold, size, &name, room);
            if v.len() > 2 {
                // a long name goes on two lines, as even as they can be made
                let half = text_w(Face::SansBold, size, &name) * 0.56;
                v = wrap(Face::SansBold, size, &name, half.max(room));
                if v.len() > 2 {
                    let rest = v.split_off(1).join(" ");
                    v.push(rest);
                }
            }
            for s in v {
                let (s, z) = fit(Face::SansBold, size, &s, room, 0.6);
                self.text(x - text_w(Face::SansBold, z, &s) / 2.0, yy, z, Face::SansBold, INK, &s);
                yy += size * 1.12;
            }
            let (b, d) = (year(&p.bd), year(&p.dd));
            let s = match (b.is_empty(), d.is_empty()) {
                (true, true) => String::new(),
                (false, true) => format!("{} {b}", tr("b.")),
                (true, false) => format!("{} {d}", tr("d.")),
                _ => format!("{b}–{d}"),
            };
            let z = size * 0.88;
            self.text(x - text_w(Face::Sans, z, &s) / 2.0, yy - size * 0.06, z, Face::Sans, SOFT, &s);
        } else {
            // a line for the name, and whose place it is
            yy += size * 0.5;
            self.line((x - room * 0.46, yy), (x + room * 0.46, yy), SOFT, 0.5);
            let (s, z) = fit(Face::Sans, size * 0.84, hint, room, 0.6);
            self.text(x - text_w(Face::Sans, z, &s) / 2.0, yy + size, z, Face::Sans, SOFT, &s);
        }
    }

    fn portrait_title(&mut self, kind: u8) {
        let mid = self.w / 2.0;
        let name = if self.o.blank { String::new() } else { self.person(Some(self.src.root)).map(|p| display_name(p.1)).unwrap_or_default() };
        let t = form_name(kind);
        self.text(mid - text_w(Face::SerifItalic, 12.0, t) / 2.0, 46.0, 12.0, Face::SerifItalic, SOFT, t);
        if name.is_empty() {
            self.line((mid - 120.0, 68.0), (mid + 120.0, 68.0), SOFT, 0.6);
        } else {
            let (s, z) = fit(Face::SerifBold, 21.0, &name, self.w - 2.0 * MARGIN, 0.5);
            self.text(mid - text_w(Face::SerifBold, z, &s) / 2.0, 68.0, z, Face::SerifBold, INK, &s);
        }
        let top = self.top();
        self.line((mid - 52.0, 77.0), (mid - 6.0, 77.0), GILT, 0.6);
        self.line((mid + 6.0, 77.0), (mid + 52.0, 77.0), GILT, 0.6);
        diamond(&mut self.sc, mid, 77.0 + top, 2.4, GILT);
    }
}

/// Whose place in the pedigree this is, for an empty form.
fn place_of(n: usize) -> &'static str {
    match n {
        1 => tr("Name"),
        2 => tr("Father"),
        3 => tr("Mother"),
        _ if n < 8 => if n.is_multiple_of(2) { tr("Grandfather") } else { tr("Grandmother") },
        _ => if n.is_multiple_of(2) { tr("Great-grandfather") } else { tr("Great-grandmother") },
    }
}

/// Four generations of portraits in ovals along the lines of a pedigree, the first person at the left.
fn ovals(pg: &mut Pages) {
    pg.new_page();
    pg.portrait_title(OVALS);
    let anc = if pg.o.blank { Vec::new() } else { charts::ahnen(&pg.src.db, pg.src.root, 4) };
    // the first and last frames reach past their places, so leave room for them
    let hh = (pg.h - MARGIN - 16.0 - 20.0 - 84.0) / 1.04;
    let top = 84.0 + hh * 0.02 + 8.0;
    let slot = hh / 8.0;
    let w = pg.w - 2.0 * MARGIN;
    // great-grandfathers and great-grandmothers stand in two columns, so the frames can be large
    let mid = [0.085, 0.29, 0.5, 0.71, 0.915].map(|k| MARGIN + w * k);
    let room = w * 0.168;
    let h = (slot * 1.14).min(room * 1.14);
    let ow = h * 0.8;
    let size = 7.4f32.min(slot * 0.13);
    let at = |n: usize| -> (f32, f32, f32) {
        let g = n.ilog2() as usize;
        let i = n - (1 << g);
        let y = top + hh / (1 << (g + 1)) as f32 * (2 * i + 1) as f32 - size * 1.4;
        let x = if g == 3 { mid[3 + i % 2] } else { mid[g] };
        (x, y, if g == 0 { 1.2 } else if g < 3 { 1.08 } else { 1.0 })
    };
    for n in 1..8 {
        let (x, y, k) = at(n);
        let (fx, fy, fk) = at(2 * n);
        let (mx, my, mk) = at(2 * n + 1);
        let bus = (x + ow * k / 2.0 + fx - ow * fk / 2.0) / 2.0;
        // the parents' lines sit at the middle of their frames
        pg.line((x + ow * k / 2.0, y), (bus, y), INK, 0.9);
        pg.line((bus, fy), (bus, my), INK, 0.9);
        pg.line((bus, fy), (fx - ow * fk / 2.0, fy), INK, 0.9);
        pg.line((bus, my), (mx - ow * mk / 2.0, my), INK, 0.9);
    }
    for n in 1..16 {
        let (x, y, k) = at(n);
        let id = anc.get(n).copied().flatten();
        pg.framed(id, x, y, ow * k, h * k, room, size, place_of(n));
    }
    pg.footer(None);
}

/// A couple in the middle, three generations before one of them above, and their children below.
fn rounds(pg: &mut Pages) {
    pg.new_page();
    pg.portrait_title(ROUNDS);
    let o = pg.o;
    let db = &pg.src.db;
    let root = pg.src.root;
    let anc = if o.blank { Vec::new() } else { charts::ahnen(db, root, 4) };
    let fams = if o.blank { Vec::new() } else { db.fams_of(root) };
    let f = fams.get(o.family.min(fams.len().saturating_sub(1))).and_then(|f| db.fams.get(f)).cloned();
    let mate = f.as_ref().and_then(|f| [f.h, f.w].into_iter().flatten().find(|p| *p != root));
    let w = pg.w - 2.0 * MARGIN;
    let cell = w / 8.0;
    let bottom = pg.h - MARGIN - 18.0;
    // rows, from the top: great-grandparents, grandparents, parents, the couple
    let full = (bottom - 88.0) / 660.0;
    // on a page on its side the height, not the width, says how large a portrait can be
    let u = if pg.w > pg.h { cell.min(96.0 * full * 0.72) } else { cell };
    let d = [u * 0.76, u * 0.8, u * 0.92, u * 1.5];
    let ys = [116.0, 116.0 + 96.0 * full, 116.0 + 198.0 * full, 116.0 + 330.0 * full];
    let x_of = |n: usize| {
        let g = n.ilog2();
        MARGIN + w / (1 << (g + 1)) as f32 * (2 * (n - (1 << g)) + 1) as f32
    };
    let known = |n: usize| o.blank || anc.get(n).copied().flatten().is_some();
    for g in (0..3usize).rev() {
        // the line between two parents, and down to their child
        let (y, r) = (ys[2 - g], d[2 - g] / 2.0);
        for n in 1 << g..1 << (g + 1) {
            let (a, b) = (2 * n, 2 * n + 1);
            if !known(a) && !known(b) {
                continue;
            }
            let x = x_of(n);
            for (p, side) in [(a, 1.0), (b, -1.0)] {
                if known(p) {
                    pg.line((x_of(p) + side * r, y), (x, y), SOFT, 0.8);
                }
            }
            let (cy, cr) = (ys[3 - g], d[3 - g] / 2.0);
            pg.line((x, y), (x, cy - cr), SOFT, 0.8);
        }
    }
    for n in (2..16).rev() {
        if known(n) {
            let row = 3 - n.ilog2() as usize;
            let room = if row == 0 { cell * 0.96 } else { cell * 1.5 };
            pg.framed(anc.get(n).copied().flatten(), x_of(n), ys[row], d[row], d[row], room, 7.2, place_of(n));
        }
    }
    let (mx, my) = (pg.w / 2.0, ys[3]);
    let mr = d[3] / 2.0;
    // a husband stands at the left of the couple, a wife at the right
    let woman = db.people.get(&root).is_some_and(|p| p.sex == "F") && !o.blank;
    let side = if woman { -1.0 } else { 1.0 };
    let sx = mx + side * cell * 2.0;
    let together = o.blank || mate.is_some();
    let sd = u * 1.14;
    // the children, each with a husband or wife beside them
    let kids: Vec<u32> = f.as_ref().map(|f| f.kids.iter().copied().filter(|k| db.people.contains_key(k)).collect()).unwrap_or_default();
    let mut cells: Vec<Vec<Option<u32>>> = if o.blank {
        vec![vec![None]; 8]
    } else {
        kids.iter().map(|k| [Some(*k)].into_iter().chain(db.partners(*k).into_iter().take(1).filter(|p| db.people.contains_key(p)).map(Some)).collect()).collect()
    };
    if cells.iter().map(Vec::len).sum::<usize>() > 20 {
        cells.iter_mut().for_each(|c| c.truncate(1));
    }
    let total: usize = cells.iter().map(Vec::len).sum();
    let start = my + mr + 62.0 * full;
    if together {
        pg.line((mx + side * mr, my), (sx - side * sd / 2.0, my), SOFT, 0.8);
    }
    if total > 0 {
        // rows of children, with a couple never parted
        let space = bottom - start;
        let per = (2..=24).find(|per| {
            let c = (w / *per as f32).min(cell);
            let pitch = c.min(u) * 0.76 + 30.0;
            rows_of(&cells, *per).len() as f32 * (pitch + 10.0) <= space + 10.0 && *per >= 8.min(total.max(2))
        }).unwrap_or(24);
        let c = (w / per as f32).min(cell * 1.12);
        let cd = c.min(u * 1.12) * 0.74;
        let rows = rows_of(&cells, per);
        let from = if together { (mx + side * mr + sx - side * sd / 2.0) / 2.0 } else { mx };
        let pitch = (space / rows.len() as f32).min(cd + 62.0);
        for (r, row) in rows.iter().enumerate() {
            let n: usize = row.iter().map(|i| cells[*i].len()).sum();
            let y = start + pitch * r as f32 + cd / 2.0 + 8.0;
            let bus = y - cd / 2.0 - 8.0;
            let mut x = pg.w / 2.0 - c * n as f32 / 2.0 + c / 2.0;
            let mut ends = (f32::MAX, f32::MIN);
            for i in row {
                for (j, p) in cells[*i].iter().enumerate() {
                    if j == 0 {
                        pg.line((x, bus), (x, y - cd / 2.0), SOFT, 0.8);
                        ends = (ends.0.min(x), ends.1.max(x));
                    } else {
                        pg.line((x - c + cd / 2.0, y), (x - cd / 2.0, y), SOFT, 0.8);
                    }
                    pg.framed(*p, x, y, cd, cd, c * 0.97, 7.0f32.min(c * 0.12), tr("Child"));
                    x += c;
                }
            }
            if r == 0 {
                pg.line((from, if together { my } else { my + mr + 34.0 }), (from, bus), SOFT, 0.8);
                ends = (ends.0.min(from), ends.1.max(from));
            }
            pg.line((ends.0, bus), (ends.1, bus), SOFT, 0.8);
        }
    }
    pg.framed((!o.blank).then_some(root), mx, my, mr * 2.0, mr * 2.0, cell * 1.9, 10.0, tr("Name"));
    if together {
        pg.framed(mate, sx, my, sd, sd, cell * 1.55, 8.0, tr("Spouse"));
    }
    pg.footer(None);
}

/// Share families out over rows of at most `per` frames.
fn rows_of(cells: &[Vec<Option<u32>>], per: usize) -> Vec<Vec<usize>> {
    let mut rows: Vec<Vec<usize>> = vec![Vec::new()];
    let mut n = 0;
    for (i, c) in cells.iter().enumerate() {
        if n + c.len() > per && n > 0 {
            rows.push(Vec::new());
            n = 0;
        }
        rows.last_mut().unwrap().push(i);
        n += c.len();
    }
    rows
}

/// The finished PDF, and how many pages it has.
pub(crate) fn record_pdf(src: &Source, o: &FormOpts, a4: bool, dpi: f32) -> Result<(Vec<u8>, usize), String> {
    let (w, h) = small_sheet(a4, lies(o));
    let mut pg = Pages { src, o, w, h, n: 0, sc: Scene::default(), pics: Vec::new() };
    if o.kind == GROUP {
        group(&mut pg);
    } else if o.kind == OVALS {
        ovals(&mut pg);
    } else if o.kind == ROUNDS {
        rounds(&mut pg);
    } else {
        let all = charts_for(src, o, if o.five { 5 } else { 4 });
        for (i, c) in all.iter().enumerate() {
            pedigree(&mut pg, c, i + 1, all.len());
        }
    }
    pg.sc.w = w;
    pg.sc.h = h * pg.n as f32;
    let pics: Vec<Jpeg> = pg.pics.iter().map(|(id, w, h)| src.portrait(*id).and_then(|p| portrait_jpeg(&p, *w, *h, dpi)).unwrap_or(Jpeg { data: Vec::new(), w: 0, h: 0 })).collect();
    let title = form_name(o.kind);
    Ok((pdfout::write(&pg.sc, &pics, title, Sheets::Stack { h })?, pg.n))
}

/// The choices, the tree, the person, the paper, the page, and the scale (thousandths).
type Key = (FormOpts, u64, u32, bool, usize, u32);
type Pic = Result<(usize, egui::ColorImage), String>;

#[derive(Default)]
pub(crate) struct FormState {
    pub(crate) open: bool,
    root: u32,
    src: Option<(u64, Arc<Source>)>,
    o: Option<FormOpts>,
    page: usize,
    pages: usize,
    job: Option<(Receiver<Pic>, Key)>,
    drawn: Option<Key>,
    close_up: bool,
    /// The part of the page to go to, after a double click on it.
    at: Option<(f32, f32)>,
    /// Pixels per point that the page is shown at, in thousandths.
    scale: u32,
    tex: Option<egui::TextureHandle>,
    error: String,
}

impl App {
    pub(crate) fn open_record_form(&mut self, root: u32, kind: u8) {
        let mut o = self.settings.forms.clone();
        o.kind = kind;
        self.x.forms = FormState { open: crate::winframe::ask("forms.open"), root, o: Some(o), ..Default::default() };
    }

    pub(crate) fn record_form_window(&mut self, ctx: &egui::Context) {
        if !self.x.forms.open || !self.db.people.contains_key(&self.x.forms.root) {
            self.x.forms.open = false;
            return;
        }
        let root = self.x.forms.root;
        let sig = self.x.last_hash ^ ((self.settings.hide_living as u64) << 1) ^ self.settings.show_lds as u64;
        if self.x.forms.src.as_ref().map(|s| s.0) != Some(sig) {
            self.x.forms.src = Some((sig, Arc::new(Source::new(self.print_db(), root))));
        }
        let src = self.x.forms.src.as_ref().map(|s| s.1.clone()).expect("just made");
        let mut o = self.x.forms.o.clone().unwrap_or_default();
        let a4 = self.settings.paper_a4;
        let lds = self.settings.show_lds;
        let mut open = true;
        let mut out: Option<bool> = None;
        let who = self.db.label(root);
        let room = ctx.screen_rect().size() - vec2(60.0, 90.0);
        crate::look::window_of("forms.open", crate::look::wtitle(tr("Record forms"))).open(&mut open).default_size([room.x.min(960.0), room.y.min(780.0)]).min_width(620.0).show(ctx, |ui| {
            let full = ui.available_rect_before_wrap();
            ui.allocate_rect(full, Sense::hover());
            let (left, right) = full.split_left_right_at_x(full.left() + 270.0);
            {
                let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(left.shrink2(vec2(4.0, 0.0))));
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.label(RichText::new(&who).strong());
                    if ui.button(tr("Use the selected person")).clicked() {
                        if let Some(s) = self.sel {
                            self.x.forms.root = s;
                            self.x.forms.src = None;
                            (o.family, self.x.forms.page) = (0, 0);
                        }
                    }
                    ui.add_space(8.0);
                    let was = (o.kind, o.five, o.blank, o.all, o.family);
                    pick(ui, &mut o.kind, &[(PEDIGREE, "Pedigree chart"), (GROUP, "Family group record"), (OVALS, "Portrait pedigree"), (ROUNDS, "Portrait family")]);
                    if o.kind == GROUP || o.kind == ROUNDS {
                        let fams = if o.kind == GROUP { families(&src.db, src.root) } else { src.db.fams_of(src.root) };
                        if fams.len() > 1 && !o.blank {
                            let label = |f: u32| {
                                let f = &src.db.fams[&f];
                                [f.h, f.w].into_iter().flatten().filter_map(|p| src.db.people.get(&p)).map(|p| p.name.clone()).collect::<Vec<_>>().join(" + ")
                            };
                            let at = o.family.min(fams.len() - 1);
                            egui::ComboBox::from_id_salt("form-family").width(240.0).selected_text(label(fams[at])).show_ui(ui, |ui| {
                                for (i, f) in fams.iter().enumerate() {
                                    ui.selectable_value(&mut o.family, i, label(*f));
                                }
                            });
                        }
                    } else if o.kind == PEDIGREE {
                        pick(ui, &mut o.five, &[(false, "4 generations"), (true, "5 generations")]);
                        ui.add_enabled(!o.blank, egui::Checkbox::new(&mut o.all, tr("Go on with more charts"))).on_hover_text(tr("A numbered chart for every line that goes back further, each saying where it came from"));
                    }
                    ui.add_space(6.0);
                    let side = if matches!(o.kind, PEDIGREE | OVALS) { &mut o.wide } else { &mut o.wide_family };
                    pick(ui, side, &[(false, "Portrait"), (true, "Landscape")]);
                    ui.add_space(6.0);
                    ui.checkbox(&mut o.blank, tr("Empty form, to fill in by hand"));
                    if o.kind < OVALS {
                        ui.checkbox(&mut o.photos, tr("With portraits"));
                    } else if o.blank {
                        ui.label(RichText::new(tr("Empty frames, to paste photos into.")).weak().small());
                    }
                    if lds && o.kind < OVALS {
                        ui.checkbox(&mut o.lds, tr("LDS ordinances")).on_hover_text(tr("A filled box means the ordinance is done. The family group record also has the date and temple."));
                    }
                    if o.kind == GROUP {
                        ui.add_enabled(!o.blank, egui::Checkbox::new(&mut o.sources, tr("Sources")));
                        ui.add_enabled(!o.blank, egui::Checkbox::new(&mut o.notes, tr("Notes")));
                    }
                    ui.add_space(6.0);
                    ui.label(tr("Prepared by"));
                    ui.add(egui::TextEdit::singleline(&mut o.by).hint_text(tr("Your name and address, if you like")).desired_width(240.0));
                    ui.horizontal(|ui| {
                        ui.label(tr("Paper:"));
                        pick(ui, &mut self.settings.paper_a4, &[(false, "Letter"), (true, "A4")]);
                    });
                    if !o.blank {
                        let living = self.db.people.get(&root).is_some_and(crate::importopts::probably_living);
                        if crate::reports::private_tick(ui, &mut self.settings.hide_living, living) {
                            save_settings(&self.settings);
                        }
                    }
                    if was != (o.kind, o.five, o.blank, o.all, o.family) {
                        self.x.forms.page = 0;
                    }
                    ui.add_space(10.0);
                    if ui.button(RichText::new(tr("Save as PDF...")).strong()).clicked() {
                        out = Some(false);
                    }
                    if ui.button(tr("Open to print")).on_hover_text(tr("Opens the PDF in your PDF app, where you can print it")).clicked() {
                        out = Some(true);
                    }
                    if !self.x.forms.error.is_empty() {
                        ui.colored_label(ui.visuals().error_fg_color, &self.x.forms.error);
                    }
                });
            }
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(right.shrink2(vec2(6.0, 0.0))));
            ui.horizontal(|ui| {
                let s = &mut self.x.forms;
                if ui.add_enabled(s.page > 0, egui::Button::new("◀")).clicked() {
                    s.page -= 1;
                }
                ui.label(trf("Page {} of {}", &["Page ", " of ", ""], &[(s.page + 1).to_string(), s.pages.max(1).to_string()]));
                if ui.add_enabled(s.page + 1 < s.pages, egui::Button::new("▶")).clicked() {
                    s.page += 1;
                }
                ui.checkbox(&mut s.close_up, tr("Look closer")).on_hover_text(tr("Or double-click the page. Double-click again to go back."));
                if s.job.is_some() {
                    ui.spinner();
                }
            });
            let mut area = egui::ScrollArea::both().id_salt("form-page").drag_to_scroll(true).auto_shrink([false, false]);
            if let Some((x, y)) = self.x.forms.at.take().filter(|_| self.x.forms.close_up) {
                let (w, h) = small_sheet(a4, lies(&o));
                area = area.scroll_offset((vec2(w * x, h * y) * 1.8 - ui.available_size() / 2.0).max(vec2(0.0, 0.0)));
            }
            area.show(ui, |ui| {
                // drawn at exactly the pixels it is shown at, so the small print is crisp
                let (w, h) = small_sheet(a4, lies(&o));
                let k = if self.x.forms.close_up { 1.8 } else { (ui.available_width() / w).clamp(0.3, 1.5) };
                self.x.forms.scale = (k * ui.ctx().pixels_per_point() * 1000.0) as u32;
                if let Some(t) = &self.x.forms.tex {
                    if let Some(at) = pdfview::doubled(&pdfview::sharp(ui, t, vec2(w, h) * k)) {
                        let s = &mut self.x.forms;
                        (s.close_up, s.at) = (!s.close_up, Some(at));
                    }
                }
            });
        });
        self.x.forms.open = open;
        let keep = FormOpts { blank: false, all: false, family: 0, ..o.clone() };
        if keep != self.settings.forms {
            self.settings.forms = keep;
        }
        let used = FormOpts { lds: o.lds && lds, ..o.clone() };
        self.x.forms.o = Some(o);
        if self.x.forms.src.is_none() {
            ctx.request_repaint();
            return;
        }
        // draw the page on another thread
        let s = &mut self.x.forms;
        let key: Key = (used.clone(), sig, root, a4, s.page, s.scale.max(300));
        if let Some((job, k)) = s.job.take() {
            match job.try_recv() {
                Ok(Ok((n, img))) => {
                    s.pages = n;
                    s.tex = Some(ctx.load_texture("record-form", img, egui::TextureOptions::LINEAR));
                    s.drawn = Some(k);
                    s.error.clear();
                }
                Ok(Err(e)) => (s.error, s.drawn) = (e, Some(k)),
                Err(TryRecvError::Empty) => s.job = Some((job, k)),
                Err(TryRecvError::Disconnected) => (s.error, s.drawn) = (tr("The form could not be drawn.").to_string(), Some(k)),
            }
        }
        if s.job.is_none() && s.drawn.as_ref() != Some(&key) {
            let (tx, rx) = channel();
            let (src, ctx2, page, o, scale) = (src.clone(), ctx.clone(), s.page, used.clone(), key.5 as f32 / 1000.0);
            std::thread::spawn(move || {
                let r = record_pdf(&src, &o, a4, 144.0).and_then(|(b, n)| pdfview::render_page(&Arc::new(b), page.min(n - 1), scale).map(|(_, i)| (n, i)));
                let _ = tx.send(r);
                ctx2.request_repaint();
            });
            s.job = Some((rx, key));
        }
        if s.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
        if let Some(print) = out {
            self.save_record_form(&src, &used, a4, print);
        }
    }

    fn save_record_form(&mut self, src: &Source, o: &FormOpts, a4: bool, print: bool) {
        let title = form_name(o.kind);
        let who = if o.blank { String::new() } else { src.db.people.get(&src.root).map(|p| format!(" - {}", p.name)).unwrap_or_default() };
        let safe: String = format!("{title}{who}.pdf").chars().map(|c| if "/\\:*?\"<>|".contains(c) || c.is_control() { ' ' } else { c }).collect();
        let path = if print {
            let dir = data_dir().join("print");
            let _ = std::fs::create_dir_all(&dir);
            dir.join("gilded-roots-form.pdf")
        } else {
            match rfd::FileDialog::new().set_title(tr("Save the form")).set_file_name(safe).add_filter("PDF", &["pdf"]).save_file() {
                Some(p) if p.extension().is_some() => p,
                Some(p) => p.with_extension("pdf"),
                None => return,
            }
        };
        match record_pdf(src, o, a4, 300.0).and_then(|(b, _)| std::fs::write(&path, b).map_err(|e| io_msg(&e))) {
            Ok(()) => {
                self.status = trf("Saved: {}", &["Saved: ", ""], &[path.display().to_string()]);
                if print {
                    open_path(&path);
                }
            }
            Err(e) => self.x.forms.error = e,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hayro::hayro_syntax::Pdf;

    fn family() -> Source {
        // GR_LANG=de cargo test form: the same checks in another language
        if let Ok(l) = std::env::var("GR_LANG") {
            crate::i18n::set_language(&l);
        }
        let mut db = sample_family();
        let root = *db.people.keys().find(|i| db.parents(**i).0.is_some_and(|f| db.parents(f).0.is_some()) && !db.children_of(**i).is_empty()).unwrap();
        let ev = |kind: &str, date: &str, temp: &str, stat: &str| Event { kind: kind.into(), date: date.into(), temp: temp.into(), stat: stat.into(), ..Default::default() };
        let (f, _) = db.parents(root);
        for p in [root, f.unwrap()] {
            let p = db.people.get_mut(&p).unwrap();
            p.events.push(ev("LDS baptism", "3 Mar 1930", "SLAKE", ""));
            p.events.push(ev("LDS endowment", "", "", "SUBMITTED"));
            p.events.push(ev("LDS child sealing", "", "", "BIC"));
        }
        let fam = db.fams_of(root)[0];
        db.fams.get_mut(&fam).unwrap().events.push(ev("LDS spouse sealing", "14 Jun 1931", "LOGAN", ""));
        Source::new(db, root)
    }

    fn every(mut f: impl FnMut(FormOpts, bool)) {
        for kind in 0..4 {
            for five in [false, true] {
                for wide in [false, true] {
                    for blank in [false, true] {
                        for lds in [false, true] {
                            for photos in [false, true] {
                                f(FormOpts { kind, five, wide, wide_family: wide, blank, lds, photos, notes: true, by: "Doyle".into(), ..Default::default() }, five);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn no_words_touch_and_nothing_runs_off_the_page() {
        let mut src = family();
        for p in src.db.people.values_mut() {
            p.name = "Alexander Farquharson MacGillivray-Whittaker".into();
            p.bp = "Moy and Dalarossie, Inverness-shire, Scotland, United Kingdom".into();
            (p.dd, p.bd) = ("28 Sep 1920".into(), "28 Sep 1850".into());
        }
        every(|o, a4| {
            let (w, h) = small_sheet(a4, lies(&o));
            let mut pg = Pages { src: &src, o: &o, w, h, n: 0, sc: Scene::default(), pics: Vec::new() };
            if o.kind == GROUP {
                group(&mut pg);
            } else if o.kind == OVALS {
                ovals(&mut pg);
            } else if o.kind == ROUNDS {
                rounds(&mut pg);
            } else {
                pedigree(&mut pg, &charts_for(&src, &o, if o.five { 5 } else { 4 })[0], 1, 1);
            }
            let r: Vec<([f32; 4], &String)> = pg.sc.items.iter().filter_map(|i| match i {
                Item::Text { x, y, size, face, s, .. } => Some(([*x, y - size * 0.7, x + text_w(*face, *size, s), y + size * 0.15], s)),
                _ => None,
            }).collect();
            for (i, (a, s)) in r.iter().enumerate() {
                assert!(a[0] >= MARGIN - 1.0 && a[2] <= w - MARGIN + 1.0, "{s} {a:?} {o:?}");
                assert!((a[1] / h).floor() == (a[3] / h).floor(), "{s} runs over the page {o:?}");
                for (b, t) in &r[i + 1..] {
                    assert!(!(a[0] < b[2] - 0.05 && b[0] < a[2] - 0.05 && a[1] < b[3] - 0.05 && b[1] < a[3] - 0.05), "\"{s}\" and \"{t}\" touch {a:?} {b:?} {o:?}");
                }
            }
        });
    }

    #[test]
    fn the_empty_group_record_is_one_sheet() {
        let src = family();
        for (lds, photos) in [(true, false), (false, false), (true, true)] {
            for a4 in [false, true] {
                assert_eq!(record_pdf(&src, &FormOpts { kind: GROUP, blank: true, lds, photos, ..Default::default() }, a4, 72.0).unwrap().1, 2);
            }
        }
    }

    #[test]
    fn ordinances_are_ticked_only_when_done() {
        let src = family();
        let o = FormOpts::default();
        let pg = Pages { src: &src, o: &o, w: 612.0, h: 792.0, n: 1, sc: Scene::default(), pics: Vec::new() };
        let v = pg.ords(Some(src.root), None);
        assert_eq!(v.each_ref().map(|o| o.done), [true, false, false, false, true, true]);
        assert_eq!((v[0].temple.as_str(), v[4].date.as_str()), ("SLAKE", "Born in the covenant"));
        // and no ordinance is named when they are turned off
        let o = FormOpts { lds: false, kind: GROUP, ..Default::default() };
        let mut pg = Pages { src: &src, o: &o, w: 612.0, h: 792.0, n: 0, sc: Scene::default(), pics: Vec::new() };
        group(&mut pg);
        assert!(!pg.sc.items.iter().any(|i| matches!(i, Item::Text { s, .. } if s.contains("Sealed") || s.contains("Endowed") || s.contains("LOGAN"))));
    }

    #[test]
    fn more_charts_follow_every_line_once() {
        let mut db = Db::default();
        for i in 1..256u32 {
            db.people.insert(i, Person { name: format!("P{i}"), ..Default::default() });
            if i < 128 {
                db.fams.insert(i, Family { h: Some(2 * i), w: Some(2 * i + 1), kids: vec![i], ..Default::default() });
            }
        }
        let root = 1;
        let src = Source::new(db, root);
        let c = charts_for(&src, &FormOpts { all: true, ..Default::default() }, 4);
        assert_eq!(c.len(), 1 + 8 + 64);
        let mut want: HashSet<u32> = HashSet::new();
        let mut todo = vec![root];
        while let Some(p) = todo.pop() {
            if want.insert(p) {
                let (f, m) = src.db.parents(p);
                todo.extend([f, m].into_iter().flatten());
            }
        }
        let got: HashSet<u32> = c.iter().flat_map(|c| charts::ahnen(&src.db, c.root.unwrap(), 4)).flatten().collect();
        assert_eq!(want, got);
        for (i, c) in c.iter().enumerate().skip(1) {
            assert!(c.from.unwrap().1 <= i);
        }
        let (b, n) = record_pdf(&src, &FormOpts { all: true, ..Default::default() }, false, 72.0).unwrap();
        let p = Pdf::new(Arc::new(b)).unwrap();
        assert_eq!((p.pages().len(), n), (c.len(), c.len()));
        assert_eq!(p.pages()[1].render_dimensions(), (612.0, 792.0));
    }

    /// Pictures to look at: `FORM_OUT=/tmp/f cargo test draw_forms -- --ignored`
    #[test]
    #[ignore]
    fn draw_forms() {
        let dir = PathBuf::from(std::env::var("FORM_OUT").expect("FORM_OUT"));
        let src = family();
        for (n, o) in [
            ("ped4", FormOpts { by: "Doyle".into(), ..Default::default() }),
            ("ped5wide", FormOpts { five: true, wide: true, ..Default::default() }),
            ("ped4photo", FormOpts { photos: true, lds: false, ..Default::default() }),
            ("ped4blank", FormOpts { blank: true, ..Default::default() }),
            ("group", FormOpts { kind: GROUP, ..Default::default() }),
            ("groupphoto", FormOpts { kind: GROUP, photos: true, notes: true, ..Default::default() }),
            ("groupblank", FormOpts { kind: GROUP, blank: true, ..Default::default() }),
            ("groupwide", FormOpts { kind: GROUP, wide_family: true, ..Default::default() }),
            ("roundswide", FormOpts { kind: ROUNDS, wide_family: true, ..Default::default() }),
            ("roundswideblank", FormOpts { kind: ROUNDS, wide_family: true, blank: true, ..Default::default() }),
            ("ovals", FormOpts { kind: OVALS, wide: true, ..Default::default() }),
            ("ovalstall", FormOpts { kind: OVALS, blank: true, ..Default::default() }),
            ("rounds", FormOpts { kind: ROUNDS, ..Default::default() }),
            ("roundsblank", FormOpts { kind: ROUNDS, blank: true, ..Default::default() }),
            ("groupplain", FormOpts { kind: GROUP, lds: false, blank: true, ..Default::default() }),
        ] {
            std::fs::write(dir.join(format!("{n}.pdf")), record_pdf(&src, &o, false, 250.0).unwrap().0).unwrap();
        }
    }
}
