//! The giant wall chart (Reports > Wall chart): a tree on one very large sheet, printed on a
//! plotter or large-format printer at a print shop. It is drawn straight into a PDF of exactly the
//! size ordered (see `pdfout.rs`), and the window shows that same PDF, so what is on the screen is
//! what the shop prints.

use super::*;
use crate::i18n::{tr, trf, tr_dyn};
use crate::pdfout::{self, round_rect, text_w, wrap, Face, Item, Jpeg, Rgb, Scene, Seg, Sheets};
use std::sync::mpsc::{channel, Receiver, TryRecvError};

const IN: f32 = 72.0;

/// "All" generations: more than anyone can trace.
const ALL: usize = 250;

/// What is drawn.
pub(crate) const ANCESTORS: u8 = 0;
pub(crate) const DESCENDANTS: u8 = 1;
pub(crate) const BOTH_SIDES: u8 = 2;
pub(crate) const COUPLE: u8 = 3;
pub(crate) const HOURGLASS: u8 = 4;
pub(crate) const FAN: u8 = 5;
pub(crate) const FORM: u8 = 6;

#[path = "wallform.rs"]
mod form;
use form::FORM_MOST;
pub(crate) const WHEEL: u8 = 7;
pub(crate) const TIMELINE: u8 = 8;

#[path = "wallmore.rs"]
mod more;
#[path = "recordforms.rs"]
pub(crate) mod record;
#[path = "dnacert.rs"]
pub(crate) mod cert;
#[path = "clanposter.rs"]
pub(crate) mod clan;

/// Sheets to choose from: name, short and long side in inches.
pub(crate) const SIZES: [(&str, f32, f32); 17] = [
    ("16 × 20 in", 16.0, 20.0),
    ("18 × 24 in", 18.0, 24.0),
    ("22 × 28 in", 22.0, 28.0),
    ("24 × 36 in", 24.0, 36.0),
    ("30 × 40 in", 30.0, 40.0),
    ("36 × 48 in", 36.0, 48.0),
    ("A2 (42 × 59 cm)", 16.535, 23.386),
    ("A1 (59 × 84 cm)", 23.386, 33.11),
    ("A0 (84 × 119 cm)", 33.11, 46.811),
    ("36 × 36 in, square", 36.0, 36.0),
    ("24 × 48 in, panorama", 24.0, 48.0),
    ("36 × 60 in, panorama", 36.0, 60.0),
    ("24 × 72 in, banner", 24.0, 72.0),
    ("36 × 108 in, banner", 36.0, 108.0),
    ("36 × 96 in, banner", 36.0, 96.0),
    ("42 × 42 in, square", 42.0, 42.0),
    ("Your own size", 0.0, 0.0),
];
const OWN: u8 = 16;
/// After the sheets: a roll, as long as the tree needs.
const ROLL: u8 = 17;

/// Sheets that suit each kind of chart: which, and whether it stands tall.
fn suits(kind: u8) -> &'static [(u8, bool)] {
    match kind {
        DESCENDANTS => &[(12, false), (13, false), (ROLL, false)],
        BOTH_SIDES | COUPLE | HOURGLASS => &[(10, false), (11, false), (14, false)],
        FAN => &[(3, false), (9, false)],
        WHEEL => &[(9, false), (15, false)],
        TIMELINE => &[(5, false), (11, false), (ROLL, false)],
        FORM => &[(3, true), (5, true), (ROLL, false)],
        _ => &[(3, false), (5, false)],
    }
}

/// More boxes than this and the rest are left off, with a note saying so.
const MOST: usize = 12000;

/// Every choice in the window. Kept with the settings, so the next chart starts the same way.
#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub(crate) struct Opts {
    pub(crate) kind: u8,
    pub(crate) up: usize,
    pub(crate) down: usize,
    /// 0 whichever fits best, 1 sideways, 2 up and down.
    pub(crate) way: u8,
    /// Small families may be listed under their parents when the sheet is short of room.
    pub(crate) stack: bool,
    /// On the pedigree form: leave lines to write what is not known, or print the whole form empty.
    pub(crate) write_in: bool,
    /// The pedigree form squeezed onto one sheet, instead of going on from sheet to sheet; and how
    /// many generations a sheet holds.
    pub(crate) one_sheet: bool,
    pub(crate) per: u8,
    /// On the pedigree form: boxes for the LDS ordinances, when the program shows them at all.
    pub(crate) lds: bool,
    #[serde(skip)]
    pub(crate) blank: bool,
    /// On the timeline: 0 ancestors, 1 descendants, 2 both; and what was happening in the world.
    pub(crate) lives: u8,
    pub(crate) events: bool,
    pub(crate) turn: bool,
    pub(crate) fan: u16,
    pub(crate) size: u8,
    pub(crate) tall: bool,
    pub(crate) own_w: f32,
    pub(crate) own_h: f32,
    pub(crate) roll: f32,
    /// Strips of the roll hung one above another, for a tree too big for one.
    pub(crate) strips: u8,
    pub(crate) cm: bool,
    pub(crate) margin: f32,
    /// Size of the names on a roll, in points.
    pub(crate) pt: f32,
    pub(crate) spread: bool,
    pub(crate) zoom: f32,
    /// How far the tree has been moved from the middle, as a part of the sheet.
    pub(crate) dx: f32,
    pub(crate) dy: f32,
    pub(crate) photos: bool,
    pub(crate) dates: bool,
    pub(crate) places: bool,
    pub(crate) marriages: bool,
    #[serde(skip)]
    pub(crate) title: String,
    #[serde(skip)]
    pub(crate) subtitle: String,
    pub(crate) title_at: u8,
    pub(crate) title_size: f32,
    pub(crate) footer: bool,
    pub(crate) look: u8,
    pub(crate) sheet: bool,
    pub(crate) border: bool,
    pub(crate) braid: bool,
    pub(crate) colours: u8,
    pub(crate) curved: bool,
}

impl Default for Opts {
    fn default() -> Self {
        Opts {
            kind: ANCESTORS, up: ALL, down: ALL, way: 0, stack: true, write_in: true, one_sheet: false, per: 9, lds: true, blank: false, lives: 0, events: true, turn: false, fan: 180, size: 3, tall: false, own_w: 40.0, own_h: 30.0, roll: 36.0, strips: 1,
            cm: false, margin: 0.75, pt: 12.0, spread: true, zoom: 1.0, dx: 0.0, dy: 0.0, photos: false, dates: true, places: true,
            marriages: true, title: String::new(), subtitle: String::new(), title_at: 0, title_size: 1.0, footer: true, look: 0, sheet: true,
            border: true, braid: false, colours: 0, curved: true,
        }
    }
}

impl Opts {
    /// The same kind of chart with everything else as it was to begin with.
    fn fresh(&self) -> Opts {
        Opts { kind: self.kind, cm: self.cm, ..Opts::default() }
    }

    /// How far the paper reaches across the roll, in points: one strip, or several with a little
    /// of each laid over the next.
    fn across(&self) -> f32 {
        let (r, n) = (self.roll.clamp(8.0, 100.0) * IN, self.strips.clamp(1, 6) as f32);
        if n < 1.5 { r } else { ((r - 2.0 * STRIP_MARGIN - STRIP_OVER) * n + STRIP_OVER).min(pdfout::MAX_SIDE) }
    }

    /// The traditional pedigree chart, which goes on from sheet to sheet.
    fn trad(&self) -> bool {
        self.kind == FORM && !self.one_sheet
    }

    /// The sheet in points, or None for a roll.
    fn sheet_size(&self) -> Option<(f32, f32)> {
        if self.size == ROLL {
            return None;
        }
        if self.size == OWN {
            return Some(((self.own_w * IN).clamp(360.0, pdfout::MAX_SIDE), (self.own_h * IN).clamp(360.0, pdfout::MAX_SIDE)));
        }
        let (_, a, b) = SIZES[(self.size as usize).min(SIZES.len() - 2)];
        Some(if self.tall { (a * IN, b * IN) } else { (b * IN, a * IN) })
    }
}

struct Look {
    sheet: Rgb,
    ink: Rgb,
    soft: Rgb,
    gilt: Rgb,
    card: Option<Rgb>,
    serif: bool,
    hues: [Rgb; 8],
}

const OLD_HUES: [Rgb; 8] = [[122, 46, 38], [64, 92, 66], [44, 78, 112], [152, 104, 36], [98, 66, 108], [46, 104, 106], [140, 72, 44], [92, 96, 58]];

const LOOKS: [Look; 5] = [
    // Heirloom
    Look { sheet: [246, 239, 223], ink: [52, 38, 26], soft: [104, 84, 62], gilt: [166, 126, 58], card: Some([255, 252, 244]), serif: true, hues: OLD_HUES },
    // Classic
    Look { sheet: [255, 255, 255], ink: [28, 26, 24], soft: [84, 80, 76], gilt: [120, 108, 88], card: Some([255, 255, 255]), serif: true, hues: OLD_HUES },
    // Modern
    Look { sheet: [250, 250, 248], ink: [32, 36, 42], soft: [92, 98, 108], gilt: [150, 156, 164], card: Some([255, 255, 255]), serif: false, hues: [[200, 84, 60], [226, 160, 56], [48, 124, 140], [76, 92, 150], [112, 148, 78], [150, 88, 140], [64, 150, 126], [140, 110, 84]] },
    // Midnight
    Look { sheet: [22, 32, 52], ink: [246, 236, 214], soft: [196, 188, 170], gilt: [212, 176, 98], card: Some([33, 45, 70]), serif: true, hues: [[214, 128, 106], [142, 180, 138], [128, 170, 214], [222, 184, 104], [186, 150, 204], [120, 190, 190], [224, 154, 110], [178, 186, 130]] },
    // Black and white
    Look { sheet: [255, 255, 255], ink: [0, 0, 0], soft: [50, 50, 50], gilt: [110, 110, 110], card: None, serif: false, hues: [[0; 3], [90; 3], [45; 3], [125; 3], [20; 3], [105; 3], [65; 3], [140; 3]] },
];

impl Look {
    fn plain(&self) -> Face {
        if self.serif { Face::Serif } else { Face::Sans }
    }
    fn bold(&self) -> Face {
        if self.serif { Face::SerifBold } else { Face::SansBold }
    }
    fn slant(&self) -> Face {
        if self.serif { Face::SerifItalic } else { Face::Sans }
    }
}

fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let f = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8;
    [f(0), f(1), f(2)]
}

/// Where someone's portrait is: the photo itself first, then the smaller copies.
#[derive(Clone)]
struct Portrait {
    files: Vec<PathBuf>,
    crop: [f32; 4],
}

/// The tree as it was when the window was opened, with what may be printed already settled.
pub(crate) struct Source {
    db: Db,
    root: u32,
    /// Whether the program shows LDS ordinances at all.
    lds: bool,
}

impl Source {
    pub(crate) fn new(db: Db, root: u32) -> Source {
        Source { db, root, lds: false }
    }

    fn portrait(&self, id: u32) -> Option<Portrait> {
        let p = self.db.people.get(&id)?;
        let (m, crop) = match p.face_portrait.as_ref().and_then(|f| Some((self.db.people.get(&f.owner)?.media.iter().find(|m| m.file == f.file)?, f.r))) {
            Some(x) => x,
            None if p.portrait.is_empty() => return None,
            None => (p.media.iter().find(|m| m.file == p.portrait)?, p.portrait_crop.unwrap_or([0.0, 0.0, 1.0, 1.0])),
        };
        let mut files = vec![mfile(&m.file)];
        files.extend([&m.mid, &m.thumb].into_iter().filter(|f| !f.is_empty() && *f != "-").map(|f| mprev(f)));
        files.retain(|f| f.is_file());
        (!files.is_empty()).then_some(Portrait { files, crop })
    }

    /// The husband and wife for a chart of a couple: the selected person's first family.
    fn couple(&self) -> Option<(u32, u32)> {
        self.db.fams_of(self.root).iter().find_map(|f| {
            let f = self.db.fams.get(f)?;
            Some((f.h?, f.w?))
        })
    }
}

/// One person's box, before it is put anywhere. Measured with names 10 points high.
struct Card {
    id: u32,
    lines: Vec<(String, Face, f32, bool)>,
    h: f32,
    pic: bool,
    hue: usize,
    /// On the pedigree form: the person's number, and how far down the line under the name is.
    num: String,
    rule: f32,
    /// Which line of the name the years stand beside.
    beside: usize,
}

/// Where one box stands in its group: in from the left, down from the top, and the box its own
/// line comes from when it is listed under a parent.
#[derive(Clone)]
struct Spot {
    card: usize,
    x: f32,
    y: f32,
    from: Option<usize>,
}

const NAME: f32 = 10.0;
const FACT: f32 = 7.4;
const PAD: f32 = 5.5;
const PIC_W: f32 = 32.0;
const PIC_H: f32 = 40.0;

#[derive(Clone)]
struct Node {
    cards: Vec<Spot>,
    /// How many of the boxes are the person and their spouses; any others are listed below.
    own: usize,
    /// The next boxes outward, each with the card its line starts from.
    kids: Vec<(usize, usize)>,
    /// On the middle box only: those on the other side.
    back: Vec<(usize, usize)>,
    depth: i32,
    /// Place across the generations, from the middle box.
    b: f32,
    ext: f32,
    dext: f32,
    /// How many generations deep the group reaches: a long list hangs beside the rows after it.
    span: usize,
}

/// The text inside one box.
struct Writer<'a> {
    src: &'a Source,
    o: &'a Opts,
    look: &'a Look,
    w: f32,
    /// On the pedigree form: how much is said of those far back (0 everything, 2 the years only).
    detail: u8,
}

impl Writer<'_> {
    fn facts(&self, id: u32, marriage: Option<(&str, &str)>) -> Vec<String> {
        let Some(p) = self.src.db.people.get(&id) else { return Vec::new() };
        let place = |s: &str| {
            let mut v: Vec<&str> = s.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
            if v.len() > 2 && matches!(v.last().copied(), Some("USA" | "United States" | "United States of America" | "U.S.A.")) {
                v.pop();
            }
            v.join(", ")
        };
        let mut out = Vec::new();
        let mut add = |tag: &str, d: &str, pl: &str| {
            let mut v = Vec::new();
            if self.o.dates && !d.trim().is_empty() {
                v.push(show_date(d));
            }
            if self.o.places && !pl.trim().is_empty() {
                v.push(place(pl));
            }
            if v.is_empty() {
                return false;
            }
            out.push(format!("{} {}", tag, v.join(", ")));
            true
        };
        if !add(tr("b."), &p.bd, &p.bp) {
            add(tr("chr."), &p.chd, &p.chp);
        }
        if let Some((d, pl)) = marriage.filter(|_| self.o.marriages) {
            add(tr("m."), d, pl);
        }
        if !add(tr("d."), &p.dd, &p.dp) {
            add(tr("bur."), &p.bud, &p.bup);
        }
        out
    }

    fn card(&self, id: u32, hue: usize, marriage: Option<(&str, &str)>, again: bool) -> Card {
        let pic = self.o.photos && self.src.portrait(id).is_some();
        let room = self.w - 2.0 * PAD - if pic { PIC_W + 4.0 } else { 0.0 };
        let name = self.src.db.people.get(&id).map(display_name).unwrap_or_default();
        let mut lines = Vec::new();
        // a long word makes the whole name a little smaller rather than being cut
        let longest = name.split_whitespace().map(|w| text_w(self.look.bold(), NAME, w)).fold(0.0, f32::max);
        let size = NAME * (room / longest.max(1.0)).clamp(0.6, 1.0);
        for l in wrap(self.look.bold(), size, &name, room) {
            lines.push((l, self.look.bold(), size, true));
        }
        if again {
            for l in wrap(self.look.slant(), FACT, tr("also elsewhere on this chart"), room) {
                lines.push((l, self.look.slant(), FACT, false));
            }
        } else {
            for f in self.facts(id, marriage) {
                let mut v = wrap(self.look.plain(), FACT, &f, room);
                if v.len() > 6 {
                    v.truncate(6);
                    v[5].push('…');
                }
                lines.extend(v.into_iter().map(|l| (l, self.look.plain(), FACT, false)));
            }
        }
        let text: f32 = lines.iter().map(|l| l.2 * 1.18).sum();
        Card { id, h: (text + 2.0 * PAD - 1.0).max(if pic { PIC_H + 2.0 * PAD - 3.0 } else { 0.0 }), lines, pic, hue, num: String::new(), rule: 0.0, beside: 0 }
    }

    /// A person on the pedigree form: a number and a name standing on a line, the facts under it.
    /// `first`: the number they already have, when they are on the chart twice.
    fn lined(&self, id: u32, hue: usize, marriage: Option<(&str, &str)>, num: u128, first: Option<u128>, depth: usize) -> Card {
        let p = self.src.db.people.get(&id);
        let bold = self.look.bold();
        let num = num.to_string();
        // far back, where there are many, a shorter form can be used so all the words are larger
        let short = if depth >= 5 { self.detail } else { 0 };
        let years = match p {
            Some(p) if short == 2 && self.o.dates && first.is_none() => more::life(p),
            _ => String::new(),
        };
        let yw = if years.is_empty() { 0.0 } else { text_w(self.look.plain(), FACT, &years) + 4.0 };
        let room = self.w - 4.0 - text_w(bold, FACT, &num) - yw;
        let name = p.map(display_name).unwrap_or_default();
        let mut size = NAME * (room / text_w(bold, NAME, &name).max(1.0)).clamp(0.74, 1.0);
        let mut names = vec![name.clone()];
        let mut beside = 0;
        if text_w(bold, size, &name) > room + 0.01 {
            // on two lines, broken wherever leaves room for the years beside one of them
            // (the upper line starts at the edge, over the number, so it has all the width)
            let upper = self.w - 4.0;
            let lower = room + yw;
            let words: Vec<&str> = name.split_whitespace().collect();
            size = NAME * 0.92;
            while size > NAME * 0.5 {
                let fits = |l: &str, w: f32| text_w(bold, size, l) <= w;
                let found = if words.len() < 2 {
                    fits(&name, room).then(|| (vec![name.clone()], 0))
                } else {
                    (1..words.len()).rev().find_map(|k| {
                        let (a, b) = (words[..k].join(" "), words[k..].join(" "));
                        if fits(&a, upper - yw) && fits(&b, lower) {
                            Some((vec![a, b], 0))
                        } else if fits(&a, upper) && fits(&b, room) {
                            Some((vec![a, b], 1))
                        } else {
                            None
                        }
                    })
                };
                if let Some(f) = found {
                    (names, beside) = f;
                    break;
                }
                size *= 0.96;
            }
        }
        let mut lines: Vec<(String, Face, f32, bool)> = names.into_iter().map(|l| (l, bold, size, true)).collect();
        let rule = 1.0 + lines.iter().map(|l| l.2 * 1.18).sum::<f32>() + 1.0;
        let mut below = Vec::new();
        if let Some(n) = first {
            below.push(trf("the same person as no. {}", &["the same person as no. ", ""], &[n.to_string()]));
        } else if short == 0 {
            below = self.facts(id, marriage);
        } else if let Some(p) = p.filter(|_| short == 1) {
            // as much of the place as fits on the line, in whole parts
            let place: Vec<&str> = [&p.bp, &p.chp, &p.dp].into_iter().find(|s| !s.trim().is_empty() && self.o.places).map(|s| s.split(',').map(str::trim).filter(|s| !s.is_empty()).take(2).collect()).unwrap_or_default();
            let l = if self.o.dates { more::life(p) } else { String::new() };
            let with = |n: usize| [l.clone(), place[..n].join(", ")].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
            let n = (0..=place.len()).rev().find(|n| text_w(self.look.plain(), FACT, &with(*n)) <= self.w - 6.0).unwrap_or(0);
            below.push(with(n));
        }
        for f in below {
            let face = if first.is_some() { self.look.slant() } else { self.look.plain() };
            let mut v = wrap(face, FACT, &f, self.w - 6.0);
            if short == 1 && v.len() > 1 {
                v.truncate(1);
                v[0].push('…');
            }
            lines.extend(v.into_iter().map(|l| (l, face, FACT, false)));
        }
        if !years.is_empty() {
            lines.push((years, self.look.plain(), FACT, true));
        }
        let h = rule + 1.5 + lines.iter().filter(|l| !l.3).map(|l| l.2 * 1.18).sum::<f32>() + 2.5;
        Card { id, lines, h, pic: false, hue, num, rule, beside }
    }
}

#[derive(Clone)]
struct Tree {
    cards: Arc<Vec<Card>>,
    nodes: Vec<Node>,
    /// How deep each generation's row is, lists not counted.
    rows: BTreeMap<i32, f32>,
    upright: bool,
    /// People left off because the chart was full.
    cut: bool,
    people: usize,
    w: f32,
}

struct Grow<'a> {
    wr: Writer<'a>,
    cards: Vec<Card>,
    nodes: Vec<Node>,
    seen: HashSet<u32>,
    cut: bool,
    /// On the pedigree form: the number of the next person, and everyone's number so far.
    num: u128,
    nums: HashMap<u32, u128>,
}

impl Grow<'_> {
    fn node(&mut self, cards: Vec<Card>, depth: i32) -> usize {
        let own = cards.len();
        let mut y = 0.0;
        let mut v = Vec::new();
        for c in cards {
            v.push(Spot { card: self.cards.len(), x: 0.0, y, from: None });
            y += c.h + 2.0;
            self.cards.push(c);
        }
        self.nodes.push(Node { cards: v, own, kids: Vec::new(), back: Vec::new(), depth, b: 0.0, ext: 0.0, dext: 0.0, span: 1 });
        self.nodes.len() - 1
    }

    fn hue(&self, branch: usize, depth: i32) -> usize {
        match self.wr.o.colours {
            0 => branch,
            1 => depth.unsigned_abs() as usize,
            _ => 0,
        }
    }

    /// A person and everyone before them. `branch`: which of the four grandparents' lines, once known.
    fn ancestors(&mut self, id: u32, depth: i32, step: i32, left: usize, branch: (usize, u32)) -> Option<usize> {
        if self.nodes.len() >= MOST {
            self.cut = true;
            return None;
        }
        let db = &self.wr.src.db;
        let again = !self.seen.insert(id);
        let famc = db.famc(id);
        // a marriage goes with the husband, as on a printed pedigree
        let own: Option<(String, String)> = db.fams_of(id).iter().filter_map(|f| db.fams.get(f)).find(|f| f.h == Some(id) && f.kids.iter().any(|k| self.seen.contains(k))).map(|f| (f.md.clone(), f.mp.clone()));
        let wed = own.as_ref().map(|m| (m.0.as_str(), m.1.as_str()));
        let num = self.num;
        let card = if self.wr.o.kind == FORM {
            self.wr.lined(id, self.hue(branch.0, depth), wed, num, again.then(|| self.nums[&id]), depth.unsigned_abs() as usize)
        } else {
            self.wr.card(id, self.hue(branch.0, depth), wed, again)
        };
        self.nums.entry(id).or_insert(num);
        let n = self.node(vec![card], depth);
        if !again && left > 0 {
            if let Some(f) = famc.and_then(|f| db.fams.get(&f)) {
                let ps: Vec<(usize, u32)> = [f.h, f.w].into_iter().enumerate().filter_map(|(i, p)| Some((i, p.filter(|p| db.people.contains_key(p))?))).collect();
                for (i, p) in ps {
                    // two steps out from the first person decide the colour
                    let b = match branch.1 {
                        0 => (i * 2, 1),
                        1 => (branch.0 + i, 2),
                        _ => branch,
                    };
                    // a father's number is twice his child's, a mother's one more
                    self.num = num.saturating_mul(2).saturating_add(i as u128);
                    if let Some(k) = self.ancestors(p, depth + step, step, left - 1, b) {
                        self.nodes[n].kids.push((0, k));
                    }
                }
            }
        }
        Some(n)
    }

    /// A person with their spouses, and the children of each.
    fn descendants(&mut self, id: u32, depth: i32, step: i32, left: usize, branch: Option<usize>) -> Option<usize> {
        if self.nodes.len() >= MOST {
            self.cut = true;
            return None;
        }
        let db = &self.wr.src.db;
        let again = !self.seen.insert(id);
        let hue = self.hue(branch.unwrap_or(0), depth);
        let mut cards = vec![self.wr.card(id, hue, None, again)];
        let mut next: Vec<(usize, u32)> = Vec::new();
        if !again {
            for f in db.fams_of(id).iter().filter_map(|f| db.fams.get(f)) {
                let mate = [f.h, f.w].into_iter().flatten().chain(f.more.iter().map(|m| m.1)).find(|p| *p != id && db.people.contains_key(p));
                let mut from = 0;
                if let Some(m) = mate {
                    self.seen.insert(m);
                    cards.push(self.wr.card(m, hue, Some((&f.md, &f.mp)), false));
                    from = cards.len() - 1;
                }
                next.extend(f.kids.iter().filter(|k| db.people.contains_key(k)).map(|k| (from, *k)));
            }
        }
        let n = self.node(cards, depth);
        if left > 0 {
            let many = next.len() > 1;
            for (i, (from, k)) in next.into_iter().enumerate() {
                let b = branch.or(many.then_some(i % 8));
                if let Some(k) = self.descendants(k, depth + step, step, left - 1, b) {
                    self.nodes[n].kids.push((from, k));
                }
            }
        }
        Some(n)
    }
}

const GAP_D: f32 = 26.0;

/// Everyone on the chart, each generation packed as tightly as it goes.
fn grow(src: &Source, o: &Opts, look: &Look, w: f32, detail: u8) -> Tree {
    let mut g = Grow { wr: Writer { src, o, look, w, detail }, cards: Vec::new(), nodes: Vec::new(), seen: HashSet::new(), cut: false, num: 1, nums: HashMap::new() };
    let root = src.root;
    match o.kind {
        DESCENDANTS => {
            g.descendants(root, 0, 1, o.down, None);
        }
        COUPLE if src.couple().is_some() => {
            let (h, wi) = src.couple().unwrap();
            let fam = src.db.fams.values().find(|f| f.h == Some(h) && f.w == Some(wi));
            let m = fam.map(|f| (f.md.clone(), f.mp.clone())).unwrap_or_default();
            g.seen.extend([h, wi]);
            let cards = vec![g.wr.card(h, g.hue(0, 0), Some((&m.0, &m.1)), false), g.wr.card(wi, g.hue(2, 0), None, false)];
            let n = g.node(cards, 0);
            for (side, who) in [h, wi].into_iter().enumerate() {
                let (f, m) = src.db.parents(who);
                for (i, p) in [f, m].into_iter().enumerate() {
                    let Some(p) = p.filter(|p| src.db.people.contains_key(p)) else { continue };
                    let step = if side == 0 { -1 } else { 1 };
                    if o.up > 0 {
                        if let Some(k) = g.ancestors(p, step, step, o.up - 1, (side * 2 + i, 2)) {
                            if side == 0 { g.nodes[n].back.push((0, k)) } else { g.nodes[n].kids.push((1, k)) }
                        }
                    }
                }
            }
        }
        BOTH_SIDES | COUPLE => {
            g.seen.insert(root);
            let c = g.wr.card(root, g.hue(0, 0), None, false);
            let n = g.node(vec![c], 0);
            let (f, m) = src.db.parents(root);
            for (i, p) in [f, m].into_iter().enumerate() {
                let Some(p) = p.filter(|p| src.db.people.contains_key(p)) else { continue };
                let step = if i == 0 { -1 } else { 1 };
                if o.up > 0 {
                    if let Some(k) = g.ancestors(p, step, step, o.up - 1, (i * 2, 1)) {
                        if i == 0 { g.nodes[n].back.push((0, k)) } else { g.nodes[n].kids.push((0, k)) }
                    }
                }
            }
        }
        HOURGLASS => {
            g.descendants(root, 0, 1, o.down, None);
            let (f, m) = src.db.parents(root);
            for (i, p) in [f, m].into_iter().enumerate() {
                let Some(p) = p.filter(|p| src.db.people.contains_key(p)) else { continue };
                if o.up > 0 {
                    if let Some(k) = g.ancestors(p, -1, -1, o.up - 1, (i * 2, 1)) {
                        g.nodes[0].back.push((0, k));
                    }
                }
            }
        }
        _ => {
            g.ancestors(root, 0, 1, o.up, (0, 0));
        }
    }
    Tree { cards: Arc::new(g.cards), nodes: g.nodes, rows: BTreeMap::new(), upright: false, cut: g.cut, people: g.seen.len(), w }
}

const INDENT: f32 = 11.0;

/// List every branch of up to `most` boxes under its first person, one below the other, instead
/// of giving each child a column.
/// `up`: the chart runs up the sheet, so the lists do too.
fn hang(t: &mut Tree, most: usize, up: bool) {
    fn count(t: &Tree, n: usize, all: &mut Vec<usize>) -> usize {
        let c = t.nodes[n].cards.len() + t.nodes[n].kids.iter().chain(&t.nodes[n].back).map(|k| count(t, k.1, all)).sum::<usize>();
        all[n] = c;
        c
    }
    fn list(t: &Tree, n: usize, from: Option<usize>, level: usize, y: &mut f32, out: &mut Vec<Spot>) {
        let first = out.len();
        for (i, s) in t.nodes[n].cards.iter().enumerate() {
            out.push(Spot { card: s.card, x: level as f32 * INDENT, y: *y, from: if i == 0 { from } else { None } });
            *y += t.cards[s.card].h + 2.0;
        }
        *y += 3.0;
        for (f, k) in &t.nodes[n].kids {
            list(t, *k, Some(first + f), level + 1, y, out);
        }
    }
    let mut all = vec![0; t.nodes.len()];
    count(t, 0, &mut all);
    let mut todo: Vec<usize> = t.nodes[0].kids.iter().chain(&t.nodes[0].back).map(|k| k.1).collect();
    while let Some(n) = todo.pop() {
        if all[n] <= most && !t.nodes[n].kids.is_empty() {
            let mut v = Vec::new();
            list(t, n, None, 0, &mut 0.0, &mut v);
            if (t.nodes[n].depth < 0) != up {
                // the first person nearest the middle, their parents above them
                let h = v.iter().map(|c| c.y + t.cards[c.card].h).fold(0.0, f32::max);
                for c in &mut v {
                    c.y = h - c.y - t.cards[c.card].h;
                }
            }
            t.nodes[n].cards = v;
            t.nodes[n].kids.clear();
        } else {
            todo.extend(t.nodes[n].kids.iter().map(|k| k.1));
        }
    }
}

/// Give every box its place, each generation packed as tightly as it goes.
fn arrange(t: &mut Tree, upright: bool) {
    t.upright = upright;
    // the size of each group: spouses stand one under the other
    for n in &mut t.nodes {
        let w = n.cards.iter().map(|c| c.x).fold(0.0, f32::max) + t.w;
        let h = n.cards.iter().map(|c| c.y + t.cards[c.card].h).fold(0.0, f32::max);
        (n.ext, n.dext) = if upright { (w, h) } else { (h, w) };
    }
    // those inside a list no longer stand on their own
    let mut used = vec![false; t.nodes.len()];
    let mut todo = if t.nodes.is_empty() { Vec::new() } else { vec![0] };
    while let Some(n) = todo.pop() {
        used[n] = true;
        todo.extend(t.nodes[n].kids.iter().chain(&t.nodes[n].back).map(|k| k.1));
    }
    for (n, u) in t.nodes.iter_mut().zip(used) {
        if !u {
            n.ext = -1.0;
        }
    }
    let listed = |n: &Node| n.cards.len() > n.own;
    t.rows.clear();
    for n in t.nodes.iter().filter(|n| n.ext >= 0.0) {
        let d = if listed(n) { n.cards[..n.own].iter().map(|c| t.cards[c.card].h + 2.0).sum::<f32>() - 2.0 } else { n.dext };
        let e = t.rows.entry(n.depth).or_insert(0.0);
        *e = e.max(d);
    }
    let rows = t.rows.clone();
    for n in t.nodes.iter_mut().filter(|n| n.ext >= 0.0) {
        n.span = 1;
        if listed(n) {
            // from this row's near side to the near side of each row after it
            let (mut d, mut at) = (n.depth, 0.0);
            loop {
                at += rows.get(&d).copied().unwrap_or(50.0);
                if at >= n.dext + 6.0 {
                    break;
                }
                at += GAP_D;
                d += n.depth.signum();
                n.span += 1;
            }
        }
    }
    if !t.nodes.is_empty() {
        for back in [false, true] {
            let kids = if back { &t.nodes[0].back } else { &t.nodes[0].kids };
            let kids: Vec<usize> = kids.iter().map(|k| k.1).collect();
            if !kids.is_empty() {
                pack_tree(&mut t.nodes, &kids, upright);
            }
        }
        // each box was placed from its parent; now from the middle
        let mut todo = vec![0];
        while let Some(n) = todo.pop() {
            let b = t.nodes[n].b;
            let kids: Vec<usize> = t.nodes[n].kids.iter().chain(&t.nodes[n].back).map(|k| k.1).collect();
            for k in kids {
                t.nodes[k].b += b;
                todo.push(k);
            }
        }
    }
}

/// Place a row of branches side by side as close as their outlines allow, middle at 0.
/// Returns the outline of the whole row, generation by generation.
fn pack_tree(nodes: &mut [Node], kids: &[usize], upright: bool) -> Vec<(f32, f32)> {
    let gap = if upright { 9.0 } else { 6.0 };
    let mut all: Vec<(f32, f32)> = Vec::new();
    let mut at: Vec<f32> = Vec::new();
    for (i, &k) in kids.iter().enumerate() {
        let next: Vec<usize> = nodes[k].kids.iter().map(|k| k.1).collect();
        let mut c = vec![(-nodes[k].ext / 2.0, nodes[k].ext / 2.0); nodes[k].span];
        if !next.is_empty() {
            c.extend(pack_tree(nodes, &next, upright));
        }
        let mut off = 0.0;
        if i > 0 {
            off = at[i - 1];
            for (d, (a, b)) in all.iter().zip(&c).enumerate() {
                // cousins stand a little further apart than brothers and sisters
                off = f32::max(off, a.1 + if d == 0 { gap } else { gap * 1.8 } - b.0);
            }
        }
        at.push(off);
        for (d, (lo, hi)) in c.into_iter().enumerate() {
            match all.get_mut(d) {
                Some(a) => *a = (a.0.min(lo + off), a.1.max(hi + off)),
                None => all.push((lo + off, hi + off)),
            }
        }
    }
    let mid = (at[0] + at[at.len() - 1]) / 2.0;
    for (k, a) in kids.iter().zip(&at) {
        nodes[*k].b = a - mid;
    }
    for a in &mut all {
        *a = (a.0 - mid, a.1 - mid);
    }
    all
}

/// A chart ready to be written: the drawing, and which portraits go where.
#[derive(Default)]
pub(crate) struct Chart {
    pub(crate) scene: Scene,
    /// Person, width and height wanted on paper (points).
    pics: Vec<(u32, f32, f32)>,
    pub(crate) smallest: f32,
    pub(crate) names: f32,
    pub(crate) people: usize,
    pub(crate) cut: bool,
    /// Where the tree is: left, top, right, bottom.
    pub(crate) tree: [f32; 4],
    pub(crate) off_paper: bool,
    /// The names had to be made smaller than asked to fit the roll.
    pub(crate) squeezed: bool,
    /// People left off the timeline because nothing says when they lived.
    pub(crate) undated: usize,
    pub(crate) title: String,
    /// Where each box is, the first person's first. A fan has none.
    pub(crate) boxes: Vec<(u32, [f32; 4])>,
    /// The sheets after this one, and how many people are on all of them.
    pub(crate) more: Vec<Chart>,
    pub(crate) everyone: usize,
}

struct Frame {
    /// The space inside the margins and border.
    l: f32,
    r: f32,
    /// Kept clear above and below for the title and small print.
    top: f32,
    bottom: f32,
    title: f32,
}

fn frame(o: &Opts, short: f32, has_sub: bool) -> Frame {
    let m = o.margin.clamp(0.25, 6.0) * IN;
    let edge = m + if o.border && o.braid { short / 28.0 } else if o.border { short / 45.0 } else { 0.0 };
    let title = short / 24.0 * o.title_size.clamp(0.3, 3.0);
    let block = if o.title_at == 2 { 0.0 } else { title * if has_sub { 2.35 } else { 1.75 } };
    let foot = if o.footer { short / 60.0 } else { 0.0 };
    let (top, bottom) = if o.title_at == 1 { (0.0, block) } else { (block, 0.0) };
    Frame { l: edge, r: edge, top: edge + top, bottom: edge + bottom + foot, title }
}

/// Lay the whole sheet out.
pub(crate) fn layout(src: &Source, o: &Opts) -> Chart {
    let look = &LOOKS[(o.look as usize).min(LOOKS.len() - 1)];
    let db = &src.db;
    let name = db.people.get(&src.root).map(|p| styled_name_as(p, 0)).unwrap_or_default();
    let title = if !o.title.trim().is_empty() {
        o.title.trim().to_string()
    } else {
        match o.kind {
            FORM if o.blank => tr("Family pedigree").to_string(),
            TIMELINE if o.lives != 0 => trf("The family of {}", &["The family of ", ""], std::slice::from_ref(&name)),
            DESCENDANTS | WHEEL => trf("Descendants of {}", &["Descendants of ", ""], std::slice::from_ref(&name)),
            HOURGLASS => trf("The family of {}", &["The family of ", ""], std::slice::from_ref(&name)),
            COUPLE if src.couple().is_some() => {
                let (a, b) = src.couple().unwrap();
                let n = |i: u32| db.people.get(&i).map(|p| styled_name_as(p, 0)).unwrap_or_default();
                trf("Ancestors of {} and {}", &["Ancestors of ", " and ", ""], &[n(a), n(b)])
            }
            _ => trf("Ancestors of {}", &["Ancestors of ", ""], std::slice::from_ref(&name)),
        }
    };
    let has_sub = !o.subtitle.trim().is_empty();
    let mut ch = Chart { smallest: f32::MAX, title, ..Default::default() };
    if o.kind == FORM && !o.one_sheet {
        form::book(src, o, look, &mut ch, has_sub);
    } else if o.kind == FORM && !form::packed(o) {
        form::form(src, o, look, &mut ch, has_sub);
    } else if o.kind == WHEEL {
        more::wheel(src, o, look, &mut ch, has_sub);
    } else if o.kind == TIMELINE {
        more::timeline(src, o, look, &mut ch, has_sub);
    } else if o.kind == FAN {
        fan(src, o, look, &mut ch, has_sub);
    } else {
        boxes(src, o, look, &mut ch, has_sub);
    }
    let (w, h) = (ch.scene.w, ch.scene.h);
    let m = (o.margin * IN).min(36.0) * 0.6;
    let t = ch.tree;
    ch.off_paper = t[0] < m || t[1] < m || t[2] > w - m || t[3] > h - m;
    if ch.more.is_empty() {
        ch.everyone = ch.people;
    }
    ch
}

impl Tree {
    /// The groups in use: those listed inside another are not.
    fn live(&self) -> impl Iterator<Item = &Node> {
        self.nodes.iter().filter(|n| n.ext >= 0.0)
    }
}

fn extents(t: &Tree, gap: f32, fb: f32) -> (Vec<(i32, f32)>, f32, f32, f32, f32) {
    // the middle of each generation, and how far the whole reaches each way
    let mut mid = Vec::new();
    let mut at = 0.0;
    let mut near: BTreeMap<i32, f32> = BTreeMap::new();
    for (d, e) in &t.rows {
        mid.push((*d, at + e / 2.0));
        near.insert(*d, if *d < 0 { at + e } else { at });
        at += e + gap;
    }
    // a list can reach further than the last row
    let (mut first, mut last) = (0.0f32, at - gap);
    for n in t.live() {
        let y = near[&n.depth];
        if n.depth < 0 { first = first.min(y - n.dext) } else { last = last.max(y + n.dext) }
    }
    for m in &mut mid {
        m.1 -= first;
    }
    let lo = t.live().map(|n| n.b * fb - n.ext / 2.0).fold(f32::MAX, f32::min);
    let hi = t.live().map(|n| n.b * fb + n.ext / 2.0).fold(f32::MIN, f32::max);
    (mid, 0.0, last - first, lo, hi)
}

fn boxes(src: &Source, o: &Opts, look: &Look, ch: &mut Chart, has_sub: bool) {
    let widths: &[f32] = if o.photos { &[104.0, 128.0, 160.0, 200.0, 250.0] } else { &[72.0, 88.0, 106.0, 130.0, 160.0, 200.0, 250.0] };
    let size = o.sheet_size();
    let mut grown: Vec<Tree> = widths.iter().map(|w| grow(src, o, look, *w, 0)).collect();
    // the pedigree form: names on lines joined by brackets, rather than boxes
    let lined = o.kind == FORM;
    let gap0 = if lined { 8.0 } else { GAP_D };
    let way = if lined { 1 } else { o.way };
    let frame = |o: &Opts, short: f32, sub: bool| {
        let mut f = frame(o, short, sub);
        if lined {
            f.top += short / 34.0; // the names of the generations
        }
        f
    };
    // ancestors grow upward; everything else reads downward, or left to right
    let up = |upright: bool| (upright && o.kind == ANCESTORS) != o.turn;
    struct Best {
        good: f32,
        scale: f32,
        t: Tree,
        pw: f32,
        ph: f32,
        squeezed: bool,
        step: usize,
    }
    let mut best: Option<Best> = None;
    // First every family spread out as a tree. Only if that is too small to read, or needs too
    // long a roll, are small families listed under their parents, then larger ones.
    // On the form, less is said of those far back instead.
    for (step, most) in [0usize, 4, 8, 14, 24, 40, 70, 130, 260, 520, 1040].into_iter().enumerate() {
        if lined && step > 2 {
            break;
        }
        if lined && step > 0 {
            grown = widths.iter().map(|w| grow(src, o, look, *w, step as u8)).collect();
        }
        for upright in [false, true] {
            if (way == 1 && upright) || (way == 2 && !upright) {
                continue;
            }
            if most > 0 && !lined && !(o.stack && upright) {
                continue;
            }
            for g in &grown {
                // narrow boxes suit a tree going down, wide ones a tree going across
                if !upright && g.w < if lined { 88.0 } else { 104.0 } || upright && g.w > 190.0 {
                    continue;
                }
                let mut t = g.clone();
                if most > 0 && !lined {
                    hang(&mut t, most, up(upright));
                }
                arrange(&mut t, upright);
                let (_, _, dl, lo, hi) = extents(&t, gap0, 1.0);
                let (tw, th) = if upright { (hi - lo, dl) } else { (dl, hi - lo) };
                // a list is less like a tree, so it has to be well worth it
                let bar = |b: &Best| if b.step != step { b.good * 1.12 } else { b.good * 1.01 };
                match size {
                    Some((pw, ph)) => {
                        let f = frame(o, pw.min(ph), has_sub);
                        let (aw, ah) = (pw - f.l - f.r, ph - f.top - f.bottom);
                        // a small tree on a big sheet does not need letters two inches high
                        let s = (aw / tw).min(ah / th).min(pw.min(ph) / 420.0).max(0.001);
                        if best.as_ref().is_none_or(|b| s > bar(b)) {
                            best = Some(Best { good: s, scale: s, t, pw, ph, squeezed: false, step });
                        }
                    }
                    None => {
                        let r = o.across();
                        let f = frame(o, r, has_sub);
                        let want = o.pt.clamp(4.0, 72.0) / NAME;
                        let (ex, ey) = (f.l + f.r, f.top + f.bottom);
                        // across the roll either way round; the shorter piece of paper wins
                        for along_x in [true, false] {
                            let (across, along, ea, el) = if along_x { (th, tw, ey, ex) } else { (tw, th, ex, ey) };
                            let s = want.min((r - ea) / across).min((pdfout::MAX_SIDE - el) / along).max(0.001);
                            let len = (along * s + el).max(r * 0.75);
                            // keeping the size of the names comes first, then the length
                            let good = (s / want).powi(3) * 1.0e5 / len;
                            if best.as_ref().is_none_or(|b| good > bar(b)) {
                                let len = ((len / 36.0).ceil() * 36.0).min(pdfout::MAX_SIDE); // whole half inches
                                let (pw, ph) = if along_x { (len, r) } else { (r, len) };
                                best = Some(Best { good, scale: s, t: t.clone(), pw, ph, squeezed: s < want * 0.995, step });
                            }
                        }
                    }
                }
            }
        }
        let b = best.as_ref().expect("one way round is always tried");
        let fine = match size {
            Some(_) => b.scale * NAME >= 9.0,
            None => !b.squeezed && b.pw.max(b.ph) <= 144.0 * IN,
        };
        if fine {
            break;
        }
    }
    let Best { scale, t, pw, ph, squeezed, .. } = best.expect("at least one width");
    ch.squeezed = squeezed;
    let upright = t.upright;
    let f = frame(o, pw.min(ph), has_sub);
    let (aw, ah) = (pw - f.l - f.r, ph - f.top - f.bottom);
    let (ad, ab) = if upright { (ah, aw) } else { (aw, ah) };
    // use the rest of the sheet by letting the boxes stand further apart
    let (mid0, _, dl, lo, hi) = extents(&t, gap0, 1.0);
    let (mut gap, mut fb) = (gap0, 1.0);
    if o.spread {
        if mid0.len() > 1 {
            let most = if upright { 110.0 } else { 150.0 };
            gap += ((ad / scale - dl) / (mid0.len() - 1) as f32).clamp(0.0, most);
        }
        if hi - lo > 1.0 {
            // the widest spread that still fits, found by halving
            let (mut a, mut b) = (1.0f32, 3.0f32);
            for _ in 0..18 {
                let m = (a + b) / 2.0;
                let e = extents(&t, gap, m);
                if e.4 - e.3 <= ab / scale { a = m } else { b = m }
            }
            fb = a;
        }
    }
    let (mid, _, dl, lo, hi) = extents(&t, gap, fb);
    let s = scale * o.zoom.clamp(0.2, 4.0);
    let (cx, cy) = (f.l + aw / 2.0 + o.dx * pw, f.top + ah / 2.0 + o.dy * ph);
    let up = up(upright);
    let tallest = &t.rows;
    let place = |n: &Node| -> (f32, f32) {
        let d = mid.iter().find(|m| m.0 == n.depth).map(|m| m.1).unwrap_or(0.0) - dl / 2.0;
        // a row of boxes lines up along the side nearest the middle person
        let d = d - n.depth.signum() as f32 * (tallest[&n.depth] - n.dext) / 2.0;
        let d = if up { -d } else { d } * s;
        let b = (n.b * fb - (lo + hi) / 2.0) * s;
        if upright { (cx + b, cy + d) } else { (cx + d, cy + b) }
    };
    ch.scene.w = pw;
    ch.scene.h = ph;
    ch.people = t.people;
    ch.cut = t.cut;
    ch.names = NAME * s;
    background(o, look, ch, &f, has_sub);
    let half = |n: &Node| -> (f32, f32) {
        let (w, h) = if upright { (n.ext, n.dext) } else { (n.dext, n.ext) };
        (w * s / 2.0, h * s / 2.0)
    };
    // lines first, so the boxes cover their ends
    let lw = (if lined { 0.65 } else { 0.9 } * s).max(0.3);
    if lined {
        let level = |n: &Node, y: f32, hh: f32| y - hh + t.cards[n.cards[0].card].rule * s;
        for n in t.live() {
            let (x, y) = place(n);
            let (hw, hh) = half(n);
            let colour = |c: &Card| if o.colours == 2 { look.soft } else if n.depth == 0 && c.hue == 0 && std::ptr::eq(c, &t.cards[0]) { look.gilt } else { mix(look.hues[c.hue % 8], look.ink, 0.15) };
            let mine = level(n, y, hh);
            let sg = if up { -1.0 } else { 1.0 };
            let mut end = x + sg * hw;
            for (_, k) in &n.kids {
                let k = &t.nodes[*k];
                let ((kx, ky), (kw, kh)) = (place(k), half(k));
                end = kx - sg * kw;
                // the bracket, from this line up or down to the parent's
                ch.scene.line((end, mine), (end, level(k, ky, kh)), colour(&t.cards[k.cards[0].card]), lw);
            }
            ch.scene.line((x - sg * hw, mine), (end, mine), colour(&t.cards[n.cards[0].card]), lw);
        }
    }
    for n in t.live().filter(|_| !lined) {
        let (x, y) = place(n);
        let (hw, hh) = half(n);
        for (from, k) in n.kids.iter().chain(&n.back) {
            let k = &t.nodes[*k];
            let (kx, ky) = place(k);
            let (kw, kh) = half(k);
            let ink = if o.colours == 2 { look.gilt } else { mix(look.hues[t.cards[k.cards[0].card].hue % 8], look.sheet, 0.25) };
            let d = if upright {
                // lines from a second or third marriage start a little to the side
                let x = x + (*from as f32 - (n.own as f32 - 1.0) / 2.0) * if n.own > 2 { 7.0 * s } else { 0.0 };
                let sg = (ky - y).signum();
                // straight past everyone in the same row first, so no line goes behind a box
                let past = y + sg * (if n.depth == 0 { hh } else { tallest[&n.depth] * s - hh });
                let mut d = elbow((x, past), (kx, ky - sg * kh), true, o.curved);
                d.splice(0..1, [Seg::M(x, y + sg * hh), Seg::L(x, past)]);
                d
            } else {
                let c = &n.cards[*from];
                let yy = y - hh + (c.y + t.cards[c.card].h / 2.0) * s;
                let sg = (kx - x).signum();
                elbow((x + sg * hw, yy), (kx - sg * kw, ky - kh + t.cards[k.cards[0].card].h * s / 2.0), false, o.curved)
            };
            ch.scene.path(d, None, Some((ink, lw)));
        }
    }
    let mut bb = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    for (i, n) in t.live().enumerate() {
        let (x, y) = place(n);
        let (hw, hh) = half(n);
        bb = [bb[0].min(x - hw), bb[1].min(y - hh), bb[2].max(x + hw), bb[3].max(y + hh)];
        let at = |c: &Spot| (x - hw + c.x * s, y - hh + c.y * s);
        for c in &n.cards {
            // the line down the side of a list, from a parent to each child
            if let Some(p) = c.from.map(|f| &n.cards[f]) {
                let ((px, py), (cx, cy)) = (at(p), at(c));
                let v = px + INDENT * 0.5 * s;
                let m = cy + t.cards[c.card].h.min(19.0) * s / 2.0;
                let ink = if o.colours == 2 { look.gilt } else { mix(look.hues[t.cards[c.card].hue % 8], look.sheet, 0.25) };
                ch.scene.path(vec![Seg::M(v, if py < cy { py + t.cards[p.card].h * s } else { py }), Seg::L(v, m), Seg::L(cx, m)], None, Some((ink, lw)));
            }
        }
        for (ci, c) in n.cards.iter().enumerate() {
            let (cx, cy) = at(c);
            if lined {
                draw_lined(ch, look, &t.cards[c.card], if o.colours == 2 { look.soft } else { mix(look.hues[t.cards[c.card].hue % 8], look.ink, 0.15) }, cx, cy, s);
                continue;
            }
            draw_card(ch, o, look, &t.cards[c.card], cx, cy, t.w, s, i == 0 && (ci == 0 || o.kind == COUPLE));
        }
    }
    if lined {
        // the name of each generation, above its column
        let size = pw.min(ph) / 80.0 * o.zoom.clamp(0.2, 4.0);
        let wide = (t.w + gap) * s * 0.92;
        // all one size; where the columns are narrow, a number says it shorter
        let most = t.rows.keys().copied().max().unwrap_or(0).max(0) as usize;
        let fits = |f: &dyn Fn(usize) -> String| (1..=most).map(|d| wide / text_w(look.slant(), 1.0, &f(d)).max(0.1)).fold(size, f32::min);
        let number = |d: usize| trf("Generation {}", &["Generation ", ""], &[(d + 1).to_string()]);
        let short = fits(&form::heading) < size * 0.7;
        let size = if short { fits(&number) } else { fits(&form::heading) };
        for d in t.rows.keys().filter(|d| **d > 0) {
            let Some(n) = t.live().find(|n| n.depth == *d) else { continue };
            let words = if short { number(*d as usize) } else { form::heading(*d as usize) };
            ch.scene.text(place(n).0 - half(n).0, bb[1] - size * 0.9, size, look.slant(), look.soft, words);
        }
        bb[1] -= size * 1.6;
    }
    ch.tree = bb;
}

/// A person on the pedigree form: the number and name above their line, the facts below it.
fn draw_lined(ch: &mut Chart, look: &Look, c: &Card, ink: Rgb, x: f32, y: f32, s: f32) {
    let nx = x + (2.0 + text_w(look.bold(), FACT, &c.num)) * s + 1.5 * s;
    let mut up = c.lines.iter().filter(|l| l.3 && l.1 == look.bold()).map(|l| l.2 * 1.18).sum::<f32>();
    let mut down = c.rule + 1.5;
    ch.scene.text(x + 1.5 * s, y + (c.rule - 2.6) * s, FACT * s, look.bold(), ink, c.num.clone());
    let mut end = nx;
    let mut beside = (nx, 0.0);
    for (i, (l, face, size, name)) in c.lines.iter().enumerate() {
        ch.smallest = ch.smallest.min(size * s);
        if *name && *face == look.bold() {
            up -= size * 1.18;
            let nx = if up > 0.1 { x + 1.5 * s } else { nx };
            ch.scene.text(nx, y + (c.rule - up - 2.6) * s, size * s, *face, look.ink, l.clone());
            end = end.max(nx + text_w(*face, size * s, l));
            if i == c.beside {
                beside = (nx + text_w(*face, size * s, l), up);
            }
        } else if *name {
            // the years, after the name
            ch.scene.text(beside.0 + 3.0 * s, y + (c.rule - beside.1 - 2.6) * s, size * s, *face, look.soft, l.clone());
        } else {
            down += size * 1.18;
            ch.scene.text(x + 4.0 * s, y + (down - size * 0.25) * s, size * s, *face, look.soft, l.clone());
        }
    }
    ch.boxes.push((c.id, [x, y, end, y + c.h * s]));
}

/// A line from one box to the next, with soft corners or one long curve.
fn elbow(a: (f32, f32), b: (f32, f32), down: bool, curved: bool) -> Vec<Seg> {
    if down {
        let m = (a.1 + b.1) / 2.0;
        if curved {
            return vec![Seg::M(a.0, a.1), Seg::C(a.0, m, b.0, m, b.0, b.1)];
        }
        vec![Seg::M(a.0, a.1), Seg::L(a.0, m), Seg::L(b.0, m), Seg::L(b.0, b.1)]
    } else {
        let m = (a.0 + b.0) / 2.0;
        if curved {
            return vec![Seg::M(a.0, a.1), Seg::C(m, a.1, m, b.1, b.0, b.1)];
        }
        vec![Seg::M(a.0, a.1), Seg::L(m, a.1), Seg::L(m, b.1), Seg::L(b.0, b.1)]
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_card(ch: &mut Chart, o: &Opts, look: &Look, c: &Card, x: f32, y: f32, w: f32, s: f32, first: bool) {
    let hue = if o.colours == 2 { look.gilt } else { look.hues[c.hue % 8] };
    let (bw, bh) = (w * s, c.h * s);
    let r = if look.serif { 2.0 * s } else { 3.5 * s };
    let fill = look.card.map(|f| if first { mix(f, look.gilt, 0.22) } else { mix(f, hue, 0.07) });
    let edge = if first { look.gilt } else { mix(hue, look.sheet, if look.card.is_some() { 0.35 } else { 0.0 }) };
    ch.scene.path(round_rect(x, y, bw, bh, r), fill, Some((edge, (if first { 1.3 } else { 0.7 } * s).max(0.3))));
    if look.card.is_some() {
        // the colour of the branch down the side
        ch.scene.path(round_rect(x + 1.4 * s, y + 3.0 * s, 1.7 * s, bh - 6.0 * s, 0.85 * s), Some(hue), None);
    }
    let mut tx = x + (PAD + 0.8) * s;
    if c.pic {
        let (px, py) = (x + (PAD - 0.6) * s, y + (PAD - 1.5) * s);
        let k = ch.pics.len();
        ch.pics.push((c.id, PIC_W * s, PIC_H * s));
        ch.scene.items.push(Item::Pic { x: px, y: py, w: PIC_W * s, h: PIC_H * s, pic: k, round: 1.6 * s });
        ch.scene.path(round_rect(px, py, PIC_W * s, PIC_H * s, 1.6 * s), None, Some((look.gilt, 0.5 * s)));
        tx += (PIC_W + 3.2) * s;
    }
    let text: f32 = c.lines.iter().map(|l| l.2 * 1.18).sum();
    let mut yy = (c.h - text) / 2.0 - 0.6;
    for (l, face, size, name) in &c.lines {
        yy += size * 1.18;
        ch.smallest = ch.smallest.min(size * s);
        ch.scene.text(tx, y + (yy - size * 0.2) * s, size * s, *face, if *name { look.ink } else { look.soft }, l.clone());
    }
    ch.boxes.push((c.id, [x, y, x + bw, y + bh]));
}

/// The sheet, the border, the title and the small print.
fn background(o: &Opts, look: &Look, ch: &mut Chart, f: &Frame, has_sub: bool) {
    let (w, h) = (ch.scene.w, ch.scene.h);
    let short = w.min(h);
    if o.sheet && look.sheet != [255, 255, 255] {
        ch.scene.path(round_rect(0.0, 0.0, w, h, 0.0), Some(look.sheet), None);
    }
    let m = o.margin.clamp(0.25, 6.0) * IN;
    if o.border {
        let u = short / 900.0;
        if o.braid {
            let sheet = if o.sheet { look.sheet } else { [255, 255, 255] };
            more::braid(&mut ch.scene, look, sheet, m, short / 42.0);
        } else if look.serif {
            // two rules, the inner one stepping in at the corners, as on old certificates
            ch.scene.path(round_rect(m, m, w - 2.0 * m, h - 2.0 * m, 0.0), None, Some((look.gilt, 2.6 * u)));
            let i = m + 6.5 * u;
            let c = 17.0 * u;
            let k = c * 0.5523;
            let (x0, y0, x1, y1) = (i, i, w - i, h - i);
            let d = vec![
                Seg::M(x0 + c, y0),
                Seg::L(x1 - c, y0),
                Seg::C(x1 - c, y0 + k, x1 - k, y0 + c, x1, y0 + c),
                Seg::L(x1, y1 - c),
                Seg::C(x1 - k, y1 - c, x1 - c, y1 - k, x1 - c, y1),
                Seg::L(x0 + c, y1),
                Seg::C(x0 + c, y1 - k, x0 + k, y1 - c, x0, y1 - c),
                Seg::L(x0, y0 + c),
                Seg::C(x0 + k, y0 + c, x0 + c, y0 + k, x0 + c, y0),
                Seg::Z,
            ];
            ch.scene.path(d, None, Some((look.gilt, 0.9 * u)));
            for (x, y) in [(x0 + c * 0.42, y0 + c * 0.42), (x1 - c * 0.42, y0 + c * 0.42), (x1 - c * 0.42, y1 - c * 0.42), (x0 + c * 0.42, y1 - c * 0.42)] {
                diamond(&mut ch.scene, x, y, 2.8 * u, look.gilt);
            }
        } else {
            ch.scene.path(round_rect(m, m, w - 2.0 * m, h - 2.0 * m, 10.0 * u), None, Some((look.gilt, 1.4 * u)));
        }
    }
    let room = w - f.l - f.r;
    if o.title_at != 2 {
        let title = ch.title.clone();
        let size = f.title * (room * 0.96 / text_w(look.bold(), f.title, &title).max(1.0)).min(1.0);
        let block = f.title * if has_sub { 2.35 } else { 1.75 };
        let top = if o.title_at == 1 { h - f.bottom + f.title * 0.25 } else { f.top - block };
        let y = top + f.title * 0.95;
        ch.scene.centred(w / 2.0, y, size, look.bold(), look.ink, &title);
        let mut yy = y + f.title * 0.42;
        if has_sub {
            let s = o.subtitle.trim();
            let ss = f.title * 0.46;
            let ss = ss * (room * 0.9 / text_w(look.slant(), ss, s).max(1.0)).min(1.0);
            ch.scene.centred(w / 2.0, yy + f.title * 0.22, ss, look.slant(), look.soft, s);
            yy += f.title * 0.58;
        }
        if look.serif {
            let r = f.title * 2.6;
            let (t, u) = (f.title * 0.022, f.title * 0.09);
            ch.scene.line((w / 2.0 - r, yy), (w / 2.0 - u * 2.2, yy), look.gilt, t);
            ch.scene.line((w / 2.0 + u * 2.2, yy), (w / 2.0 + r, yy), look.gilt, t);
            diamond(&mut ch.scene, w / 2.0, yy, u, look.gilt);
        }
    }
    if o.footer {
        let n = if ch.people == 1 { tr("1 person").to_string() } else { trf("{} people", &["", " people"], &[ch.people.to_string()]) };
        let t = today();
        let parts: Vec<&str> = t.split('-').collect();
        let months = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
        // the month is enough, and is never a day out
        let day = match parts[..] {
            [y, m, _] => show_date(&format!("{} {}", months[m.parse::<usize>().unwrap_or(1).clamp(1, 12) - 1], y)),
            _ => t.clone(),
        };
        let size = (short / 130.0).clamp(6.0, 22.0);
        let s = if ch.people == 0 { "Gilded Roots".to_string() } else { format!("{n}  ·  {day}  ·  Gilded Roots") };
        let y = h - f.l.min(f.r) - size * 0.15;
        ch.scene.centred(w / 2.0, y, size, look.plain(), look.soft, &s);
    }
}

fn diamond(sc: &mut Scene, x: f32, y: f32, r: f32, c: Rgb) {
    sc.path(vec![Seg::M(x, y - r), Seg::L(x + r, y), Seg::L(x, y + r), Seg::L(x - r, y), Seg::Z], Some(c), None);
}

/// A ring section from angle a to b (radians, clockwise from straight up).
fn wedge(c: (f32, f32), r0: f32, r1: f32, a: f32, b: f32) -> Vec<Seg> {
    let p = |r: f32, t: f32| (c.0 + r * t.sin(), c.1 - r * t.cos());
    let mut d = Vec::new();
    let mut arc = |r: f32, a: f32, b: f32, first: bool| {
        let n = ((b - a).abs() / 0.6).ceil().max(1.0) as usize;
        let st = (b - a) / n as f32;
        let k = 4.0 / 3.0 * (st / 4.0).tan() * r;
        let (x, y) = p(r, a);
        d.push(if first { Seg::M(x, y) } else { Seg::L(x, y) });
        for i in 0..n {
            let (t0, t1) = (a + st * i as f32, a + st * (i + 1) as f32);
            let ((x0, y0), (x1, y1)) = (p(r, t0), p(r, t1));
            d.push(Seg::C(x0 + k * t0.cos(), y0 + k * t0.sin(), x1 - k * t1.cos(), y1 - k * t1.sin(), x1, y1));
        }
    };
    arc(r1, a, b, true);
    arc(r0, b, a, false);
    d.push(Seg::Z);
    d
}

/// The most generations a fan can hold and still be read.
pub(crate) const FAN_MOST: usize = 10;

/// Shorter ways to write a name: without what is in brackets, with initials for the middle names,
/// and without them.
fn shorter(name: &str) -> Vec<String> {
    let plain = name.split_once('(').and_then(|(a, b)| Some(format!("{} {}", a.trim(), b.split_once(')')?.1.trim()))).unwrap_or_else(|| name.to_string());
    let w: Vec<&str> = plain.split_whitespace().collect();
    let mut v = vec![w.join(" ")];
    if let [first, mid @ .., last] = &w[..] {
        if !mid.is_empty() {
            v.push(format!("{first} {} {last}", mid.iter().filter_map(|m| m.chars().next()).map(|c| format!("{c}.")).collect::<Vec<_>>().join(" ")));
            v.push(format!("{first} {last}"));
        }
    }
    v.retain(|x| x != name);
    v
}

fn fan(src: &Source, o: &Opts, look: &Look, ch: &mut Chart, has_sub: bool) {
    use std::f32::consts::PI;
    let (pw, ph) = o.sheet_size().unwrap_or_else(|| {
        // on a roll a fan is as wide as the roll allows
        let r = o.across();
        (if o.fan <= 180 { r * 1.8 } else { r }, r)
    });
    let f = frame(o, pw.min(ph), has_sub);
    let (aw, ah) = (pw - f.l - f.r, ph - f.top - f.bottom);
    // who is in each place
    let mut gens = o.up.clamp(1, FAN_MOST);
    let anc = charts::ahnen(&src.db, src.root, gens + 1);
    let at = |g: usize, i: usize| anc.get((1usize << g) + i).copied().flatten();
    while gens > 1 && (0..1 << gens).all(|i| at(gens, i).is_none()) {
        gens -= 1;
    }
    let total = (o.fan as f32).clamp(180.0, 360.0).to_radians();
    let drop = if o.fan <= 180 { 0.0 } else if o.fan >= 360 { 1.0 } else { -(total / 2.0).cos() };
    // rings: those with words along the curve are shallow, those with words outward are deep
    let ring = |g: usize| if g == 0 { 0.95 } else if g <= 3 { 0.8 } else if g <= 6 { 1.3 } else { 1.15 };
    let units: f32 = (0..=gens).map(ring).sum();
    let below = drop.max(ring(0) / units);
    let rad = (aw / 2.0).min(ah / (1.0 + below));
    let z = o.zoom.clamp(0.2, 4.0);
    let mid = (f.l + aw / 2.0 + o.dx * pw, f.top + ah / 2.0 + o.dy * ph);
    let c = (mid.0, mid.1 + rad * z * (1.0 - below) / 2.0);
    let rad = rad * z;
    let u = rad / units;
    ch.scene.w = pw;
    ch.scene.h = ph;
    let mut seen: HashSet<u32> = HashSet::new();
    seen.extend(anc.iter().take(1 << (gens + 1)).flatten());
    ch.people = seen.len();
    background(o, look, ch, &f, has_sub);
    ch.tree = [c.0 - rad, c.1 - rad, c.0 + rad, c.1 + rad * below];
    let lw = (rad / 1400.0).max(0.35);
    let life = |p: &Person| -> String {
        let (b, d) = (year(&p.bd), year(&p.dd));
        match (b.is_empty(), d.is_empty()) {
            (true, true) => String::new(),
            (false, true) => format!("{} {}", tr("b."), b),
            (true, false) => format!("{} {}", tr("d."), d),
            _ => format!("{b}–{d}"),
        }
    };
    let hue_of = |g: usize, i: usize| -> Rgb {
        match o.colours {
            0 if g == 0 => look.gilt,
            0 if g == 1 => look.hues[i * 2],
            0 => look.hues[i >> (g - 2)],
            1 => look.hues[g % 8],
            _ => look.gilt,
        }
    };
    let wr = Writer { src, o, look, w: 0.0, detail: 0 };
    let mut r0 = ring(0) * u;
    for g in 1..=gens {
        let r1 = r0 + ring(g) * u;
        let slots = 1usize << g;
        let a = total / slots as f32;
        let along = g <= 3;
        let pad = u * 0.06;
        type Lines = Vec<(String, Face, f32, Rgb)>;
        // up to five lines following the curve, no larger than `most`
        let curved = |id: u32, p: &Person, most: f32| -> (Lines, f32) {
            let name = display_name(p);
            let room = a * r0.max(u) * 0.95 - 2.0 * pad;
            let mut size = most;
            loop {
                let mut lines: Lines = wrap(look.bold(), size, &name, room).into_iter().map(|l| (l, look.bold(), size, look.ink)).collect();
                let fs = size * 0.72;
                for f in wr.facts(id, None) {
                    lines.extend(wrap(look.plain(), fs, &f, room).into_iter().map(|l| (l, look.plain(), fs, look.soft)));
                }
                let tall: f32 = lines.iter().map(|l| l.2 * 1.2).sum();
                let wide = lines.iter().map(|l| text_w(l.1, l.2, &l.0)).fold(0.0, f32::max);
                if (tall <= (r1 - r0) - 1.6 * pad && wide <= room) || size < u * 0.05 {
                    return (lines, size);
                }
                size *= 0.95;
            }
        };
        // outward, like the spokes of a wheel: the sizes of the lines are parts of the name's
        let deep = r1 - r0 - 2.0 * pad;
        let thick = a * r0 * 0.94;
        let spoke = |p: &Person, name: &str, most: f32| -> (Lines, f32) {
            let l2 = if o.dates { life(p) } else { String::new() };
            let l3 = if o.places { p.bp.split(',').map(str::trim).filter(|s| !s.is_empty()).take(2).collect::<Vec<_>>().join(", ") } else { String::new() };
            let mut lines: Lines = vec![(name.to_string(), look.bold(), 1.0f32, look.ink)];
            for x in [l2, l3] {
                if !x.is_empty() {
                    lines.push((x, look.plain(), 0.76, look.soft));
                }
            }
            // far out there is only room for the name, then for name and years
            while lines.len() > 1 && thick / (lines.iter().map(|l| l.2).sum::<f32>() * 1.18) < u * 0.085 {
                lines.pop();
            }
            let wide = text_w(look.bold(), 1.0, name);
            let mut size = (thick / (lines.iter().map(|l| l.2).sum::<f32>() * 1.18)).min(most);
            if size * wide > deep {
                // two lines for a long name if they come out larger
                let one = deep / wide;
                let mut two = (thick / ((lines.iter().map(|l| l.2).sum::<f32>() + 1.0) * 1.18)).min(most);
                size = one;
                while two > one {
                    let half = wrap(look.bold(), two, name, deep);
                    if half.len() == 2 && half.iter().all(|l| text_w(look.bold(), two, l) <= deep) {
                        size = two;
                        lines.splice(0..1, half.into_iter().map(|l| (l, look.bold(), 1.0, look.ink)));
                        break;
                    }
                    two *= 0.96;
                }
            }
            for l in lines.iter_mut().filter(|l| l.1 == look.plain()) {
                let w = text_w(l.1, size * l.2, &l.0);
                if w > deep {
                    l.2 *= deep / w;
                }
            }
            (lines, size)
        };
        // everyone in a ring is written at about the same size: what suits nearly all of them
        let mut all: Vec<f32> = (0..slots)
            .filter_map(|i| at(g, i).and_then(|id| Some((id, src.db.people.get(&id)?))))
            .map(|(id, p)| if along { curved(id, p, u * 0.185).1 } else { spoke(p, &display_name(p), u * 0.17).1 })
            .collect();
        all.sort_by(f32::total_cmp);
        let usual = all.get(all.len() / 4).copied().unwrap_or(u * 0.1);
        let most = (usual * 1.12).min(u * if along { 0.185 } else { 0.17 });
        for i in 0..slots {
            let (a0, a1) = (-total / 2.0 + a * i as f32, -total / 2.0 + a * (i + 1) as f32);
            let who = at(g, i).and_then(|id| Some((id, src.db.people.get(&id)?)));
            // places nobody is known for stay faint, and are not drawn at all far out
            if who.is_none() && (g > 5 || at(g - 1, i / 2).is_none()) {
                continue;
            }
            let hue = hue_of(g, i);
            let base = look.card.unwrap_or(look.sheet);
            let fill = look.card.map(|_| if who.is_some() { mix(base, hue, if g % 2 == 0 { 0.17 } else { 0.25 }) } else { mix(look.sheet, hue, 0.04) });
            ch.scene.path(wedge(c, r0, r1, a0, a1), fill, Some((if look.card.is_some() { look.sheet } else { mix(hue, look.sheet, 0.2) }, lw * 1.6)));
            let Some((id, p)) = who else { continue };
            let name = display_name(p);
            let t = (a0 + a1) / 2.0;
            if along {
                let rm = (r0 + r1) / 2.0;
                let (lines, size) = curved(id, p, most);
                let tall: f32 = lines.iter().map(|l| l.2 * 1.2).sum();
                // below the middle the words are turned round, so they are never upside down
                let flip = t.abs() > PI * 0.56;
                let mut y = tall / 2.0;
                for (s, face, sz, ink) in &lines {
                    y -= sz * 1.2;
                    let r = if flip { rm - y - sz * 0.95 } else { rm + y + sz * 0.25 };
                    curve(&mut ch.scene, c, r, t, *face, *sz, *ink, s, flip);
                    ch.smallest = ch.smallest.min(*sz);
                }
                ch.names = if g == gens { size } else { ch.names };
            } else {
                let (mut lines, mut size) = spoke(p, &name, most);
                // a long name is shortened rather than written far smaller than its neighbors
                for n in shorter(&name) {
                    if size >= usual * 0.8 {
                        break;
                    }
                    let t = spoke(p, &n, most);
                    if t.1 > size {
                        (lines, size) = t;
                    }
                }
                let tall: f32 = lines.iter().map(|l| l.2 * size * 1.18).sum();
                let left = t < 0.0;
                // the line runs outward (right half) or inward (left half)
                let turn = if left { t + PI / 2.0 } else { t - PI / 2.0 };
                let mut y = -tall / 2.0;
                for (s, face, k, ink) in &lines {
                    let sz = size * k;
                    y += sz * 1.18;
                    let w = text_w(*face, sz, s);
                    let rm = (r0 + r1) / 2.0;
                    let (mx, my) = (c.0 + rm * t.sin(), c.1 - rm * t.cos());
                    let (dx, dy) = (-w / 2.0, y - sz * 0.3);
                    let (sn, cs) = turn.sin_cos();
                    ch.scene.items.push(Item::Text { x: mx + dx * cs - dy * sn, y: my + dx * sn + dy * cs, size: sz, face: *face, ink: *ink, turn, s: s.clone() });
                    ch.smallest = ch.smallest.min(sz);
                }
                if g == gens {
                    ch.names = if ch.names == 0.0 { size } else { ch.names.min(size) };
                }
            }
        }
        r0 = r1;
    }
    // the person in the middle
    let r = ring(0) * u;
    ch.scene.path(round_rect(c.0 - r, c.1 - r, 2.0 * r, 2.0 * r, r), Some(look.card.map(|f| mix(f, look.gilt, 0.2)).unwrap_or(look.sheet)), Some((look.gilt, lw * 3.0)));
    if let Some(p) = src.db.people.get(&src.root) {
        let mut y = c.1;
        let mut size = r * 0.24;
        if o.photos && src.portrait(src.root).is_some() {
            let (w, h) = (r * 0.8, r);
            let k = ch.pics.len();
            ch.pics.push((src.root, w, h));
            ch.scene.items.push(Item::Pic { x: c.0 - w / 2.0, y: c.1 - r * 0.86, w, h, pic: k, round: r * 0.06 });
            y += r * 0.42;
            size = r * 0.17;
        }
        let name = display_name(p);
        let longest = name.split_whitespace().map(|w| text_w(look.bold(), size, w)).fold(0.0, f32::max);
        size *= (r * 1.6 / longest.max(1.0)).min(1.0);
        let v = wrap(look.bold(), size, &name, r * 1.65);
        let l = if o.dates { life(p) } else { String::new() };
        let tall = v.len() as f32 * size * 1.15 + if l.is_empty() { 0.0 } else { size };
        y -= tall / 2.0;
        for s in &v {
            y += size * 1.15;
            ch.scene.centred(c.0, y - size * 0.25, size, look.bold(), look.ink, s);
        }
        if !l.is_empty() {
            ch.scene.centred(c.0, y + size * 0.7, size * 0.8, look.plain(), look.soft, &l);
        }
    }
    if ch.names == 0.0 {
        ch.names = r * 0.2;
        ch.smallest = ch.smallest.min(r * 0.16);
    }
}

/// One line of words bent round a circle, its middle at angle `t`.
#[allow(clippy::too_many_arguments)]
fn curve(sc: &mut Scene, c: (f32, f32), r: f32, t: f32, face: Face, size: f32, ink: Rgb, s: &str, flip: bool) {
    let w = text_w(face, size, s);
    let dir = if flip { -1.0 } else { 1.0 };
    let mut at = -w / 2.0;
    for ch in s.chars() {
        let one = ch.to_string();
        let cw = text_w(face, size, &one);
        let a = t + dir * (at + cw / 2.0) / r;
        let turn = if flip { a + std::f32::consts::PI } else { a };
        let (mx, my) = (c.0 + r * a.sin(), c.1 - r * a.cos());
        sc.items.push(Item::Text { x: mx - cw / 2.0 * turn.cos(), y: my - cw / 2.0 * turn.sin(), size, face, ink, turn, s: one });
        at += cw;
    }
}

/// Read a portrait, cut it to the frame and make it the size it is needed.
fn portrait_jpeg(p: &Portrait, w: f32, h: f32, dpi: f32) -> Option<Jpeg> {
    use image::ImageDecoder;
    // on the screen the small copies do; on paper the photo itself is tried first
    let order: Vec<&PathBuf> = if dpi < 100.0 { p.files.iter().rev().collect() } else { p.files.iter().collect() };
    let img = order.into_iter().find_map(|f| {
        let mut d = image::ImageReader::open(f).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
        let o = d.orientation().ok();
        let mut i = image::DynamicImage::from_decoder(d).ok()?;
        if let Some(o) = o {
            i.apply_orientation(o);
        }
        Some(i)
    })?;
    let (iw, ih) = (img.width() as f32, img.height() as f32);
    let r = p.crop.map(|v| v.clamp(0.0, 1.0));
    let (mut x, mut y, mut cw, mut chh) = (r[0] * iw, r[1] * ih, ((r[2] - r[0]) * iw).max(4.0), ((r[3] - r[1]) * ih).max(4.0));
    let want = w / h;
    if cw / chh > want {
        let n = chh * want;
        x += (cw - n) / 2.0;
        cw = n;
    } else {
        // keep the top, where the face is
        let n = cw / want;
        y += (chh - n) * 0.2;
        chh = n;
    }
    let part = img.crop_imm(x as u32, y as u32, (cw as u32).max(1), (chh as u32).max(1));
    let px = ((w / IN * dpi).ceil() as u32).clamp(8, part.width().max(8));
    let py = ((px as f32 / want).round() as u32).max(8);
    let small = part.resize_exact(px, py, image::imageops::FilterType::CatmullRom).to_rgb8();
    let mut data = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut data, if dpi < 100.0 { 80 } else { 92 }).encode_image(&small).ok()?;
    Some(Jpeg { data, w: px, h: py })
}

/// The finished PDF.
pub(crate) fn pdf(src: &Source, ch: &Chart, dpi: f32, sheets: Sheets) -> Result<Vec<u8>, String> {
    let pics: Vec<Jpeg> = ch.pics.iter().map(|(id, w, h)| src.portrait(*id).and_then(|p| portrait_jpeg(&p, *w, *h, dpi)).unwrap_or(Jpeg { data: Vec::new(), w: 0, h: 0 })).collect();
    pdfout::write(&ch.scene, &pics, &ch.title, sheets)
}

/// All the sheets in one PDF, each a page of its own.
fn pdf_of_all(src: &Source, mut ch: Chart, dpi: f32) -> Result<Vec<u8>, String> {
    let mut ends = vec![ch.scene.items.len()];
    for mut c in std::mem::take(&mut ch.more) {
        ch.scene.items.append(&mut c.scene.items);
        ends.push(ch.scene.items.len());
    }
    pdf(src, &ch, dpi, Sheets::Each(ends))
}

/// What the window shows: facts about the sheet and its picture.
struct Shown {
    w: f32,
    h: f32,
    tree: [f32; 4],
    /// The middle of the first person's box.
    first: (f32, f32),
    smallest: f32,
    names: f32,
    people: usize,
    cut: bool,
    off_paper: bool,
    squeezed: bool,
    undated: usize,
    sheets: usize,
    img: egui::ColorImage,
}

/// The choices, the tree, whether close up, how large, and which sheet.
type Key = (Opts, u64, bool, u32, usize);
type Job = Receiver<Result<Shown, String>>;

#[derive(Default)]
pub(crate) struct State {
    pub(crate) open: bool,
    root: u32,
    src: Option<(u64, Arc<Source>)>,
    o: Option<Opts>,
    /// The choices the picture on the screen was made from.
    drawn: Option<Key>,
    job: Option<(Job, Key)>,
    /// The sheet shown, from 0.
    sheet: usize,
    shown: Option<(Shown, egui::TextureHandle)>,
    saving: Option<(Receiver<Result<(), String>>, PathBuf)>,
    said: String,
    /// The choices as they were before starting over, so they can be put back.
    before: Option<Opts>,
    close_up: bool,
    /// Pixels along the longer side of the sheet as it is shown.
    long_px: u32,
    /// The part of the sheet to go to, after a double click on it.
    at: Option<(f32, f32)>,
    /// Scroll to the first person when the large picture is ready.
    to_tree: bool,
    tile_a4: bool,
    /// While the tree is being dragged: how far, in parts of the sheet.
    drag: Option<(f32, f32)>,
    error: String,
}

fn smallest_words(names: f32, least: f32) -> (&'static str, bool) {
    if least < 5.0 || names < 6.0 {
        ("Too small to read. A larger sheet, a wider roll, more strips or fewer generations would help.", false)
    } else if names < 8.0 || least < 6.0 {
        ("Small: ink spreads a little on plan paper, so keep names at 8 pt or more if you can.", false)
    } else if names < 10.0 {
        ("Readable up close. To read it standing back, names should be 10 to 12 pt or more.", true)
    } else {
        ("A good size to read on a wall.", true)
    }
}

impl App {
    pub(crate) fn open_wallchart(&mut self, root: u32) {
        let w = &mut self.x.wall;
        if w.root != root {
            *w = State { root, tile_a4: w.tile_a4, ..State::default() };
        }
        w.open = true;
    }

    pub(crate) fn wallchart_window(&mut self, ctx: &egui::Context) {
        if !self.x.wall.open {
            // a save that is still running finishes even if the window is closed
            if self.x.wall.saving.is_some() {
                self.wall_saved(ctx);
            }
            return;
        }
        let root = self.x.wall.root;
        if !self.db.people.contains_key(&root) {
            self.x.wall.open = false;
            return;
        }
        // the tree as it stands; read again when something in it, or what may be printed, changes
        let sig = self.x.last_hash ^ ((self.settings.hide_living as u64) << 1) ^ self.settings.show_lds as u64;
        if self.x.wall.src.as_ref().map(|s| s.0) != Some(sig) {
            let mut s = Source::new(self.print_db(), root);
            s.lds = self.settings.show_lds;
            self.x.wall.src = Some((sig, Arc::new(s)));
        }
        let mut o = self.x.wall.o.clone().unwrap_or_else(|| Opts { zoom: 1.0, dx: 0.0, dy: 0.0, ..self.settings.wall.clone() });
        let src = self.x.wall.src.as_ref().map(|s| s.1.clone()).expect("just made");
        let mut open = true;
        let mut save: Option<bool> = None;
        let who = self.db.label(root);
        let room = ctx.screen_rect().size() - vec2(60.0, 90.0);
        crate::look::window(crate::look::wtitle(tr("Wall chart"))).open(&mut open).default_size([room.x.min(1180.0), room.y.min(760.0)]).min_width(700.0).show(ctx, |ui| {
            // the choices on the left, the sheet in all the rest
            let full = ui.available_rect_before_wrap();
            ui.allocate_rect(full, Sense::hover());
            let (left, right) = full.split_left_right_at_x(full.left() + 318.0);
            {
                let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(left));
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.label(RichText::new(who).strong());
                    if ui.button(tr("Use the selected person")).on_hover_text(tr("Make the chart about whoever is selected in the tree now")).clicked() {
                        if let Some(s) = self.sel {
                            self.x.wall.root = s;
                            self.x.wall.src = None;
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        let fresh = o.fresh();
                        if ui.add_enabled(o != fresh, egui::Button::new(tr("Start over"))).on_hover_text(tr("Puts the paper, size, title, colors and everything else back to the usual settings. The kind of chart stays.")).clicked() {
                            self.x.wall.before = Some(std::mem::replace(&mut o, fresh));
                        } else if o == fresh && self.x.wall.before.is_some() && ui.button(tr("Put my choices back")).clicked() {
                            o = self.x.wall.before.take().unwrap_or(fresh);
                        }
                    });
                    choices(ui, &mut o, &src);
                });
            }
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(right.shrink2(vec2(8.0, 0.0))));
            ui.set_clip_rect(right.intersect(ui.clip_rect()));
            self.wall_preview(ui, &mut o, &mut save);
        });
        self.x.wall.open = open;
        let keep = Opts { title: String::new(), subtitle: String::new(), zoom: 1.0, dx: 0.0, dy: 0.0, ..o.clone() };
        if keep != self.settings.wall {
            self.settings.wall = keep;
        }
        self.wall_draw(ctx, &o, sig, root, &src);
        self.x.wall.o = Some(o.clone());
        self.wall_saved(ctx);
        if let Some(tiles) = save {
            self.wall_save(&o, src, tiles);
        }
    }

    /// Redraw the picture on another thread when the choices have changed.
    fn wall_draw(&mut self, ctx: &egui::Context, o: &Opts, sig: u64, root: u32, src: &Arc<Source>) {
        let w = &mut self.x.wall;
        if w.src.is_none() || w.root != root {
            ctx.request_repaint();
            return;
        }
        let key = (o.clone(), sig ^ ((root as u64) << 32), w.close_up, if w.close_up { 0 } else { w.long_px.clamp(300, 4000) }, w.sheet);
        if let Some((job, k)) = w.job.take() {
            match job.try_recv() {
                Ok(Ok(mut s)) => {
                    let img = std::mem::replace(&mut s.img, egui::ColorImage::new([1, 1], Color32::WHITE));
                    let tex = ctx.load_texture("wallchart", img, egui::TextureOptions::LINEAR);
                    w.sheet = w.sheet.min(s.sheets - 1);
                    w.shown = Some((s, tex));
                    w.drawn = Some(k);
                    w.error.clear();
                    if w.drag == Some((f32::NAN, f32::NAN)) || w.drag.is_some_and(|d| d.0.is_nan()) {
                        w.drag = None;
                    }
                }
                Ok(Err(e)) => {
                    w.error = e;
                    w.drawn = Some(k);
                }
                Err(TryRecvError::Empty) => w.job = Some((job, k)),
                Err(TryRecvError::Disconnected) => {
                    w.error = tr("The chart could not be drawn.").to_string();
                    w.drawn = Some(k);
                }
            }
        }
        if w.job.is_none() && w.drawn.as_ref() != Some(&key) {
            let (tx, rx) = channel();
            let (src, o2, ctx2, close, px, sheet) = (src.clone(), o.clone(), ctx.clone(), w.close_up, key.3 as f32, w.sheet);
            let dots = ctx.pixels_per_point();
            let most = ctx.input(|i| i.max_texture_side) as f32;
            std::thread::spawn(move || {
                let mut ch = layout(&src, &o2);
                let sheets = 1 + ch.more.len();
                let (names, smallest, people) = (ch.names, ch.smallest, ch.everyone);
                if sheet > 0 && sheets > 1 {
                    let (cut, squeezed, off) = (ch.cut, ch.squeezed, ch.off_paper);
                    ch = ch.more.swap_remove((sheet - 1).min(sheets - 2));
                    (ch.cut, ch.squeezed, ch.off_paper) = (cut, squeezed, off);
                }
                let long = ch.scene.w.max(ch.scene.h);
                let scale = if close { {
                    // as sharp as a picture of some 64 million dots allows
                    (most / long).min((64.0e6 / (ch.scene.w * ch.scene.h)).sqrt()).min(1.5 * dots.max(1.25))
                } } else { px.min(most) / long };
                let r = pdf(&src, &ch, if close { 72.0 } else { 40.0 }, Sheets::One).and_then(|b| pdfview::render_page(&Arc::new(b), 0, scale)).map(|(_, img)| Shown { w: ch.scene.w, h: ch.scene.h, tree: ch.tree, first: ch.boxes.first().map(|b| ((b.1[0] + b.1[2]) / 2.0, (b.1[1] + b.1[3]) / 2.0)).unwrap_or((ch.scene.w / 2.0, ch.scene.h / 2.0)), smallest, names, people, sheets, cut: ch.cut, off_paper: ch.off_paper, squeezed: ch.squeezed, undated: ch.undated, img });
                let _ = tx.send(r);
                ctx2.request_repaint();
            });
            w.job = Some((rx, key));
        }
        if w.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
    }

    fn wall_preview(&mut self, ui: &mut egui::Ui, o: &mut Opts, save: &mut Option<bool>) {
        let w = &mut self.x.wall;
        let len = |pt: f32| if o.cm { format!("{:.0}", pt / IN * 2.54) } else { format!("{}", (pt / IN * 10.0).round() / 10.0) };
        let unit = if o.cm { tr("cm") } else { tr("in") };
        ui.horizontal_wrapped(|ui| {
            if let Some((s, _)) = &w.shown {
                ui.label(RichText::new(trf("{} × {} {}", &["", " × ", " ", ""], &[len(s.w), len(s.h), unit.to_string()])).strong());
                ui.separator();
                ui.label(if s.people == 1 { tr("1 person").to_string() } else { trf("{} people", &["", " people"], &[s.people.to_string()]) });
                ui.separator();
                ui.label(trf("Names {} pt, smallest words {} pt", &["Names ", " pt, smallest words ", " pt"], &[format!("{:.1}", s.names), format!("{:.1}", s.smallest)]))
                    .on_hover_text(tr("The words in most books are about 11 pt."));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if w.job.is_some() {
                    ui.spinner();
                }
                let close = ui.checkbox(&mut w.close_up, tr("Look closer")).on_hover_text(tr("Show the sheet about as large as it will be printed, and scroll around it. You can also double-click the place to look at, and double-click again to go back."));
                w.to_tree |= close.changed();
            });
        });
        if let Some(n) = w.shown.as_ref().map(|s| s.0.sheets).filter(|n| *n > 1) {
            ui.horizontal(|ui| {
                if ui.add_enabled(w.sheet > 0, egui::Button::new("◀")).clicked() {
                    w.sheet -= 1;
                }
                let mut shown = w.sheet + 1;
                ui.label(tr("Sheet"));
                if ui.add(egui::DragValue::new(&mut shown).range(1..=n)).changed() {
                    w.sheet = shown - 1;
                }
                ui.label(trf("of {}", &["of ", ""], &[n.to_string()]));
                if ui.add_enabled(w.sheet + 1 < n, egui::Button::new("▶")).clicked() {
                    w.sheet += 1;
                }
                ui.label(RichText::new(tr("An arrow and a number at the end of a line say which chart it goes on in.")).weak().small());
            });
        }
        if let Some((s, _)) = &w.shown {
            let warn = ui.visuals().warn_fg_color;
            let (words, fine) = smallest_words(s.names, s.smallest);
            if fine { ui.label(RichText::new(tr_dyn(words)).weak()) } else { ui.label(RichText::new(tr_dyn(words)).color(warn)) };
            if !fine && o.size != ROLL && !matches!(o.kind, FAN | WHEEL) && ui.button(tr("Use a roll, with names at 10 pt")).clicked() {
                (o.size, o.pt, o.zoom) = (ROLL, 10.0, 1.0);
            }
            if s.undated > 0 {
                ui.label(RichText::new(trf("Left out because nothing says when they lived: {}", &["Left out because nothing says when they lived: ", ""], &[s.undated.to_string()])).weak());
            }
            if s.off_paper {
                ui.label(RichText::new(tr("Part of the tree is off the paper or in the margin. Make it smaller, move it, or press Center.")).color(warn));
            }
            if s.squeezed {
                ui.label(RichText::new(tr("The names are smaller than you asked for, so the tree fits across the roll. A wider roll or more strips gives them room.")).color(warn));
            }
            if s.cut {
                ui.label(RichText::new(trf("Only the first {} boxes are drawn. Choose fewer generations.", &["Only the first ", " boxes are drawn. Choose fewer generations."], &[MOST.to_string()])).color(warn));
            }
        }
        if !w.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &w.error);
        }
        // the buttons at the foot, the picture in what is left
        egui::TopBottomPanel::bottom("wall-foot").frame(egui::Frame::none().inner_margin(egui::Margin { top: 6.0, ..Default::default() })).show_separator_line(false).show_inside(ui, |ui| {
            if !w.said.is_empty() {
                ui.label(&w.said);
            }
            ui.horizontal_wrapped(|ui| {
                let busy = w.saving.is_some();
                if ui.add_enabled(!busy && w.shown.is_some(), egui::Button::new(RichText::new(tr("Save for the print shop...")).strong())).on_hover_text(tr("One PDF, exactly the size of the sheet")).clicked() {
                    *save = Some(false);
                }
                let one = w.shown.as_ref().is_some_and(|s| s.0.sheets == 1);
                if ui.add_enabled(!busy && one, egui::Button::new(tr("Save as small sheets..."))).on_hover_text(tr("The same chart on ordinary paper, to print at home and tape together")).clicked() {
                    *save = Some(true);
                }
                ui.checkbox(&mut w.tile_a4, tr("A4 sheets")).on_hover_text(tr("For the small sheets: A4 instead of Letter"));
                if busy {
                    ui.spinner();
                    ui.label(tr("Saving..."));
                }
            });
        });
        let area = ui.available_rect_before_wrap();
        let Some((s, tex)) = &w.shown else {
            ui.centered_and_justified(|ui| ui.spinner());
            return;
        };
        if w.close_up {
            let size = tex.size_vec2() / ui.ctx().pixels_per_point();
            let mut sa = egui::ScrollArea::both().id_salt("wall-close").drag_to_scroll(true).auto_shrink([false, false]);
            if w.to_tree && w.drawn.as_ref().is_some_and(|d| d.2) {
                w.to_tree = false;
                let (x, y) = w.at.take().unwrap_or((s.first.0 / s.w, s.first.1 / s.h));
                let at = vec2(x * size.x, y * size.y) - area.size() / 2.0;
                sa = sa.scroll_offset(at.max(vec2(0.0, 0.0)));
            }
            sa.show(ui, |ui| {
                if pdfview::doubled(&pdfview::sharp(ui, tex, size)).is_some() {
                    w.close_up = false;
                }
            });
            return;
        }
        let k = ((area.width() - 12.0) / s.w).min((area.height() - 12.0) / s.h).max(0.001);
        // drawn at exactly the pixels it is shown at, from a whole pixel, so that it is crisp
        let ppp = ui.ctx().pixels_per_point();
        w.long_px = (s.w.max(s.h) * k * ppp) as u32;
        let sheet = Rect::from_center_size(area.center(), vec2(s.w * k, s.h * k));
        let sheet = Rect::from_min_size(((sheet.min.to_vec2() * ppp).round() / ppp).to_pos2(), sheet.size());
        let resp = ui.allocate_rect(area, Sense::click_and_drag());
        let p = ui.painter_at(area);
        p.rect_filled(sheet.translate(vec2(3.0, 4.0)), 1.0, Color32::from_black_alpha(70));
        p.image(tex.id(), sheet, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        if resp.double_clicked() {
            if let Some(p) = resp.interact_pointer_pos().filter(|p| sheet.contains(*p)) {
                w.at = Some(((p.x - sheet.left()) / sheet.width(), (p.y - sheet.top()) / sheet.height()));
                (w.close_up, w.to_tree) = (true, true);
            }
        }
        // take hold of the tree and put it where it looks best
        if resp.dragged() {
            let d = resp.drag_delta();
            let (x, y) = w.drag.filter(|d| !d.0.is_nan()).unwrap_or((0.0, 0.0));
            w.drag = Some((x + d.x / sheet.width(), y + d.y / sheet.height()));
        }
        if let Some((dx, dy)) = w.drag.filter(|d| !d.0.is_nan()) {
            let t = Rect::from_min_max(pos2(s.tree[0], s.tree[1]), pos2(s.tree[2], s.tree[3]));
            let r = Rect::from_min_max(sheet.min + t.min.to_vec2() * k, sheet.min + t.max.to_vec2() * k).translate(vec2(dx * sheet.width(), dy * sheet.height()));
            p.rect(r, 2.0, Color32::from_rgba_unmultiplied(60, 120, 220, 40), Stroke::new(1.5f32, Color32::from_rgb(60, 120, 220)));
            if !resp.dragged() {
                o.dx = (o.dx + dx).clamp(-1.0, 1.0);
                o.dy = (o.dy + dy).clamp(-1.0, 1.0);
                w.drag = None;
            }
        }
        resp.on_hover_cursor(if w.drag.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
    }

    fn wall_save(&mut self, o: &Opts, src: Arc<Source>, tiles: bool) {
        let ch = layout(&src, o);
        let inch = |v: f32| format!("{}", (v / IN * 10.0).round() / 10.0);
        let size = if o.cm { format!("{:.0}x{:.0} cm", ch.scene.w / IN * 2.54, ch.scene.h / IN * 2.54) } else { format!("{}x{} in", inch(ch.scene.w), inch(ch.scene.h)) };
        let safe: String = ch.title.chars().map(|c| if "/\\:*?\"<>|".contains(c) || c.is_control() { ' ' } else { c }).collect();
        let name = if tiles { format!("{} - {}.pdf", safe.trim(), tr("small sheets")) } else { format!("{} - {}.pdf", safe.trim(), size) };
        let Some(path) = rfd::FileDialog::new().set_title(tr("Save the wall chart")).set_file_name(name).add_filter("PDF", &["pdf"]).save_file() else { return };
        let path = if path.extension().is_some() { path } else { path.with_extension("pdf") };
        let a4 = self.x.wall.tile_a4;
        let (tx, rx) = channel();
        let to = path.clone();
        let roll = o.roll.clamp(8.0, 100.0) * IN;
        let strips = o.size == ROLL && o.strips > 1 && !o.trad();
        let count = 1 + ch.more.len();
        // which way the roll runs: the side that is exactly as wide as the strips together
        let flat = (ch.scene.h - o.across()).abs() < 1.0;
        self.x.wall.said = if tiles {
            let (w, h) = small_sheet(a4, ch.scene.w > ch.scene.h);
            let (nx, ny) = pdfout::tiles(ch.scene.w, ch.scene.h, w, h, TILE_MARGIN, TILE_OVER);
            trf("{} sheets: {} across and {} down. Print at actual size (100%), trim along the dashed lines and tape.", &["", " sheets: ", " across and ", " down. Print at actual size (100%), trim along the dashed lines and tape."], &[(nx * ny).to_string(), nx.to_string(), ny.to_string()])
        } else if count > 1 {
            trf("{} pages, each a sheet of exactly {}. Ask the shop to print them at actual size (100%), not \"fit to page\".", &["", " pages, each a sheet of exactly ", ". Ask the shop to print them at actual size (100%), not \"fit to page\"."], &[count.to_string(), size])
        } else if strips {
            trf("{} pages, one for each strip of the roll. Print at actual size (100%), trim along the dashed lines and hang them edge to edge.", &["", " pages, one for each strip of the roll. Print at actual size (100%), trim along the dashed lines and hang them edge to edge."], &[o.strips.to_string()])
        } else {
            trf("This PDF is exactly {}. Ask the shop to print it at actual size (100%), not \"fit to page\".", &["This PDF is exactly ", ". Ask the shop to print it at actual size (100%), not \"fit to page\"."], &[size])
        };
        std::thread::spawn(move || {
            if count > 1 {
                let r = pdf_of_all(&src, ch, 250.0).and_then(|b| std::fs::write(&to, b).map_err(|e| io_msg(&e)));
                let _ = tx.send(r);
                return;
            }
            let how = if tiles {
                let (w, h) = small_sheet(a4, ch.scene.w > ch.scene.h);
                Sheets::Tiles { w, h, margin: TILE_MARGIN, overlap: TILE_OVER }
            } else if strips {
                // a page for each strip, the long way of the roll as it is on the drawing
                let long = (ch.scene.w, ch.scene.h);
                let (w, h) = if flat { (long.0 + 2.0 * STRIP_MARGIN, roll) } else { (roll, long.1 + 2.0 * STRIP_MARGIN) };
                Sheets::Tiles { w, h, margin: STRIP_MARGIN, overlap: STRIP_OVER }
            } else {
                Sheets::One
            };
            let r = pdf(&src, &ch, 250.0, how).and_then(|b| std::fs::write(&to, b).map_err(|e| io_msg(&e)));
            let _ = tx.send(r);
        });
        self.x.wall.saving = Some((rx, path));
    }

    fn wall_saved(&mut self, ctx: &egui::Context) {
        let Some((rx, path)) = &self.x.wall.saving else { return };
        match rx.try_recv() {
            Ok(Ok(())) => {
                self.status = trf("Saved the wall chart: {}", &["Saved the wall chart: ", ""], &[path.display().to_string()]);
                self.x.wall.saving = None;
            }
            Ok(Err(e)) => {
                self.x.wall.error = trf("The wall chart could not be saved: {}", &["The wall chart could not be saved: ", ""], &[e]);
                self.x.wall.said.clear();
                self.x.wall.saving = None;
            }
            Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(150)),
            Err(TryRecvError::Disconnected) => {
                self.x.wall.error = tr("The wall chart could not be saved.").to_string();
                self.x.wall.said.clear();
                self.x.wall.saving = None;
            }
        }
    }
}

/// Printers cannot reach the very edge of a roll.
const STRIP_MARGIN: f32 = 0.25 * IN;
const STRIP_OVER: f32 = 0.5 * IN;
const TILE_MARGIN: f32 = 0.4 * IN;
const TILE_OVER: f32 = 0.5 * IN;

fn small_sheet(a4: bool, wide: bool) -> (f32, f32) {
    let (a, b) = if a4 { (595.28, 841.89) } else { (612.0, 792.0) };
    if wide { (b, a) } else { (a, b) }
}

/// A row of buttons, one of them chosen.
fn pick<T: PartialEq + Copy>(ui: &mut egui::Ui, v: &mut T, all: &[(T, &'static str)]) {
    ui.horizontal_wrapped(|ui| {
        for (k, l) in all {
            let mut t = RichText::new(tr_dyn(l));
            if v == k {
                t = t.strong().color(ui.visuals().hyperlink_color);
            }
            ui.selectable_value(v, *k, t);
        }
    });
}

fn choices(ui: &mut egui::Ui, o: &mut Opts, src: &Source) {
    let head = |ui: &mut egui::Ui, s: &str| {
        ui.add_space(8.0);
        ui.label(RichText::new(s).strong());
    };
    head(ui, tr("Chart"));
    let was = o.kind;
    egui::ComboBox::from_id_salt("wall-kind").width(250.0).selected_text(tr_dyn(KINDS[(o.kind as usize).min(8)].0)).show_ui(ui, |ui| {
        for (i, (n, why)) in KINDS.iter().enumerate() {
            if i as u8 == COUPLE && src.couple().is_none() {
                continue;
            }
            ui.selectable_value(&mut o.kind, i as u8, tr_dyn(n)).on_hover_text(tr_dyn(why));
        }
    });
    // a tree of boxes and lines, rather than a circle, a form or a calendar
    let tree = o.kind < FAN;
    if o.kind == FORM && was != FORM {
        o.tall = true; // the last column is long
        if o.size == 3 {
            o.size = 5;
        }
    }
    let gens = |ui: &mut egui::Ui, v: &mut usize, label: &str, most: usize| {
        ui.horizontal(|ui| {
            ui.label(label);
            let mut all = *v >= most;
            if ui.checkbox(&mut all, tr("All")).changed() {
                *v = if all { ALL } else { 6 };
            }
            if !all {
                ui.add(egui::DragValue::new(v).range(1..=most - 1).speed(0.06));
                if ui.small_button("-").clicked() {
                    *v = (*v - 1).max(1);
                }
                if ui.small_button("+").clicked() {
                    *v += 1;
                }
            }
        });
    };
    match o.kind {
        FORM => {
            pick(ui, &mut o.one_sheet, &[(false, "Traditional"), (true, "All on one sheet")]);
            ui.label(RichText::new(if o.one_sheet { tr("Squeezed together, so the columns are not even.") } else { tr("Evenly spaced, with a place for everyone. Lines that go further back go on in more sheets.") }).weak().small());
            ui.checkbox(&mut o.blank, tr("Empty form, to fill in by hand"));
            if !o.one_sheet {
                ui.horizontal(|ui| {
                    ui.label(tr("Generations on a sheet:"));
                    ui.add(egui::Slider::new(&mut o.per, 5..=FORM_MOST as u8));
                });
                if !o.blank {
                    gens(ui, &mut o.up, tr("Generations back:"), ALL);
                    ui.checkbox(&mut o.write_in, tr("Leave lines to write in what is missing"));
                }
            } else if o.blank {
                let mut g = form::form_gens(o);
                ui.horizontal(|ui| {
                    ui.label(tr("Generations:"));
                    if ui.add(egui::Slider::new(&mut g, 4..=FORM_MOST)).changed() {
                        o.up = g - 1;
                    }
                });
            } else {
                gens(ui, &mut o.up, tr("Generations back:"), ALL);
                if o.up < FORM_MOST {
                    ui.checkbox(&mut o.write_in, tr("Leave lines to write in what is missing"));
                }
            }
        }
        FAN => {
            let mut g = o.up.min(FAN_MOST);
            ui.horizontal(|ui| {
                ui.label(tr("Generations back:"));
                if ui.add(egui::Slider::new(&mut g, 2..=FAN_MOST)).changed() {
                    o.up = g;
                }
            });
            pick(ui, &mut o.fan, &[(180, "Half circle"), (240, "Open fan"), (360, "Full circle")]);
        }
        TIMELINE => {
            pick(ui, &mut o.lives, &[(0, "Ancestors"), (1, "Descendants"), (2, "Both")]);
            if o.lives != 1 {
                gens(ui, &mut o.up, tr("Generations back:"), ALL);
            }
            if o.lives != 0 {
                gens(ui, &mut o.down, tr("Generations forward:"), ALL);
            }
            ui.checkbox(&mut o.events, tr("What was happening in the world"));
        }
        DESCENDANTS | WHEEL => gens(ui, &mut o.down, tr("Generations forward:"), ALL),
        HOURGLASS => {
            gens(ui, &mut o.up, tr("Generations back:"), ALL);
            gens(ui, &mut o.down, tr("Generations forward:"), ALL);
        }
        _ => gens(ui, &mut o.up, tr("Generations back:"), ALL),
    }
    if tree {
        pick(ui, &mut o.way, &[(0, "Best fit"), (1, "Sideways"), (2, "Up and down")]);
        ui.checkbox(&mut o.turn, tr("Turn it round")).on_hover_text(tr("Start from the other end of the sheet"));
        if o.way != 1 {
            ui.checkbox(&mut o.stack, tr("List small branches when room is short")).on_hover_text(tr("The far ends of the tree are listed in columns instead of side by side, so a large family fits with larger words"));
        }
    }

    head(ui, tr("Paper"));
    if o.size == OWN {
        let mut tall = o.own_h > o.own_w;
        let was = tall;
        pick(ui, &mut tall, &[(true, "Portrait"), (false, "Landscape")]);
        if tall != was {
            std::mem::swap(&mut o.own_w, &mut o.own_h);
        }
    } else if o.size != ROLL && o.size != 9 && o.size != 15 {
        pick(ui, &mut o.tall, &[(true, "Portrait"), (false, "Landscape")]);
    }
    let name = |i: u8| if i == ROLL { tr("A roll, as long as it needs").to_string() } else { tr_dyn(SIZES[(i as usize).min(OWN as usize)].0) };
    egui::ComboBox::from_id_salt("wall-size").width(250.0).selected_text(name(o.size)).show_ui(ui, |ui| {
        for i in [0, 1, 2, 3, 4, 5, 9, 15, 10, 11, 12, 14, 13, 6, 7, 8, OWN, ROLL] {
            ui.selectable_value(&mut o.size, i, name(i));
        }
    });
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tr("Good for this chart:")).weak());
        for (i, tall) in suits(o.kind) {
            let here = o.size == *i && (*i >= OWN || SIZES[*i as usize].1 == SIZES[*i as usize].2 || o.tall == *tall);
            let short = if *i == ROLL { tr("Roll").to_string() } else { format!("{:.0} × {:.0}", SIZES[*i as usize].1, SIZES[*i as usize].2) };
            if ui.add_enabled(!here, egui::Button::new(short).small()).clicked() {
                (o.size, o.tall) = (*i, *tall);
            }
        }
    });
    // inches inside, shown in whichever the person uses
    let cm = o.cm;
    let side = move |ui: &mut egui::Ui, v: &mut f32, lo: f32, hi: f32| {
        let k = if cm { 2.54 } else { 1.0 };
        let mut x = *v * k;
        if ui.add(egui::DragValue::new(&mut x).range(lo * k..=hi * k).speed(0.1).max_decimals(2).suffix(if cm { " cm" } else { " in" })).changed() {
            *v = x / k;
        }
    };
    if o.size == ROLL {
        ui.horizontal_wrapped(|ui| {
            ui.label(tr("Roll width:"));
            for r in [24.0, 36.0, 42.0, 44.0] {
                ui.selectable_value(&mut o.roll, r, if cm { format!("{:.0} cm", r * 2.54) } else { format!("{r:.0} in") });
            }
            side(ui, &mut o.roll, 8.0, 100.0);
        });
        if !o.trad() {
            ui.horizontal(|ui| {
            ui.label(tr("Strips:")).on_hover_text(tr("For a very large tree: the chart is printed on two or more lengths of the roll, to hang together like wallpaper"));
            pick(ui, &mut o.strips, &[(1, "1"), (2, "2"), (3, "3"), (4, "4")]);
            });
        }
        if !matches!(o.kind, FAN | WHEEL) {
            ui.add(egui::Slider::new(&mut o.pt, 6.0..=36.0).text(tr("Size of names (pt)")));
            ui.label(RichText::new(tr("The sheet is made as long as the tree needs at this size.")).weak().small());
        }
    } else if o.size == OWN {
        ui.horizontal(|ui| {
            ui.label(tr("Wide:"));
            side(ui, &mut o.own_w, 5.0, 200.0);
            ui.label(tr("High:"));
            side(ui, &mut o.own_h, 5.0, 200.0);
        });
        if ![o.own_w, o.own_h].iter().any(|v| [24.0, 36.0, 42.0, 44.0].iter().any(|r| (v - r).abs() < 0.2)) {
            ui.label(RichText::new(tr("Rolls of paper are 24, 36, 42 or 44 inches wide. Making one side match saves trimming.")).weak().small());
        }
    }
    ui.horizontal(|ui| {
        ui.label(tr("Margin:"));
        side(ui, &mut o.margin, 0.25, 6.0);
        pick(ui, &mut o.cm, &[(false, "Inches"), (true, "Centimeters")]);
    });

    head(ui, tr("Place on the sheet"));
    if tree {
        ui.checkbox(&mut o.spread, tr("Spread out to fill the sheet"));
    }
    let mut z = o.zoom * 100.0;
    if ui.add(egui::Slider::new(&mut z, 30.0..=200.0).suffix("%").max_decimals(0).text(tr("Size of the tree"))).changed() {
        o.zoom = z / 100.0;
    }
    ui.horizontal(|ui| {
        ui.label(tr("Move:"));
        for (l, why, x, y) in [("←", "Left", -0.01, 0.0), ("→", "Right", 0.01, 0.0), ("↑", "Up", 0.0, -0.01), ("↓", "Down", 0.0, 0.01)] {
            if ui.button(l).on_hover_text(tr_dyn(why)).clicked() {
                o.dx += x;
                o.dy += y;
            }
        }
        if ui.button(tr("Center")).on_hover_text(tr("Back to the middle, at the size that fits")).clicked() {
            (o.dx, o.dy, o.zoom) = (0.0, 0.0, 1.0);
        }
    });
    ui.label(RichText::new(tr("Or drag the tree in the picture.")).weak().small());

    head(ui, tr("What to show"));
    ui.horizontal_wrapped(|ui| {
        if o.kind <= FAN {
            ui.checkbox(&mut o.photos, tr("Photos"));
        }
        ui.checkbox(&mut o.dates, tr("Dates"));
        ui.checkbox(&mut o.places, tr("Places"));
        ui.checkbox(&mut o.marriages, tr("Marriages"));
        if o.kind == FORM && src.lds {
            ui.checkbox(&mut o.lds, tr("LDS ordinances")).on_hover_text(tr("A filled box means the ordinance is done. Where there is only room for a name, the letters of those done follow it."));
        }
    });

    head(ui, tr("Title"));
    ui.add(egui::TextEdit::singleline(&mut o.title).hint_text(tr("Filled in for you")).desired_width(285.0));
    ui.add(egui::TextEdit::singleline(&mut o.subtitle).hint_text(tr("A line under the title, if you like")).desired_width(285.0));
    pick(ui, &mut o.title_at, &[(0, "At the top"), (1, "At the bottom"), (2, "No title")]);
    if o.title_at != 2 {
        ui.add(egui::Slider::new(&mut o.title_size, 0.5..=2.0).show_value(false).text(tr("Size of the title")));
    }
    ui.checkbox(&mut o.footer, tr("Small print: number of people and the date"));

    head(ui, tr("Look"));
    let before = o.look;
    pick(ui, &mut o.look, &[(0, "Heirloom"), (1, "Classic"), (2, "Modern"), (3, "Midnight"), (4, "Black and white")]);
    if o.look == 4 {
        ui.label(RichText::new(tr("Only black and gray on white, for a plan or engineering print, which costs far less than a color poster.")).weak().small());
    }
    if before != o.look {
        o.sheet = true;
    }
    if LOOKS[(o.look as usize).min(4)].sheet != [255, 255, 255] && o.look != 3 {
        ui.checkbox(&mut o.sheet, tr("Color the whole sheet")).on_hover_text(tr("Turn off if the chart will be printed on colored or cream paper"));
    }
    let mut edge = if !o.border { 0 } else if o.braid { 2 } else { 1 };
    pick(ui, &mut edge, &[(1, "Ruled border"), (2, "Braided border"), (0, "No border")]);
    (o.border, o.braid) = (edge > 0, edge == 2);
    if tree {
        pick(ui, &mut o.curved, &[(true, "Curved lines"), (false, "Square lines")]);
    }
    pick(ui, &mut o.colours, &[(0, "Color by branch"), (1, "By generation"), (2, "One color")]);
    ui.add_space(10.0);
}

const KINDS: [(&str, &str); 9] = [
    ("Ancestors", "Parents, grandparents and back"),
    ("Descendants", "Children, grandchildren and on, with their husbands and wives"),
    ("Ancestors, both sides", "The person in the middle, the father's family on one side and the mother's on the other"),
    ("Bow-tie: ancestors of a couple", "Husband and wife in the middle, his family on one side and hers on the other"),
    ("Hourglass: ancestors and descendants", "The person in the middle, with the family before and after"),
    ("Fan", "Ancestors in rings around the person"),
    ("Pedigree form, numbered", "Names on lines joined by brackets, a column for each generation, as far back as the tree goes, with every ancestor numbered"),
    ("Wheel of descendants", "The first couple in the middle and each generation in a ring around them"),
    ("Timeline of lives", "Each life as a bar on a calendar, with what was happening in the world"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use hayro::hayro_syntax::Pdf;

    fn all(src: &Source, mut f: impl FnMut(&Opts, &Chart)) {
        for kind in 0..6 {
            for way in [1, 2] {
                for size in [3, ROLL] {
                    for look in [0, 2, 4] {
                        let o = Opts { kind, way, size, look, up: 12, ..Opts::default() };
                        f(&o, &layout(src, &o));
                    }
                }
            }
        }
    }

    #[test]
    fn a_big_family_is_listed_to_fit_and_nobody_is_lost() {
        let db = gedcom::parse_ged(&bigtree::big_gedcom(3000));
        let below = |r: u32| {
            let mut got: HashSet<u32> = HashSet::new();
            let mut todo = vec![r];
            while let Some(p) = todo.pop() {
                if got.insert(p) {
                    todo.extend(db.children_of(p));
                }
            }
            got
        };
        let root = *db.people.keys().find(|i| below(**i).len() > 100).expect("a large family");
        let want = below(root);
        let src = Source::new(db.clone(), root);
        let o = Opts { kind: DESCENDANTS, way: 2, ..Opts::default() };
        let (spread, listed) = (layout(&src, &Opts { stack: false, ..o.clone() }), layout(&src, &o));
        assert!(listed.names > spread.names * 2.0, "{} {}", listed.names, spread.names);
        for ch in [spread, listed] {
            assert!(want.is_subset(&ch.boxes.iter().map(|b| b.0).collect()));
            for (i, (a, r)) in ch.boxes.iter().enumerate() {
                for (b, q) in &ch.boxes[i + 1..] {
                    assert!(!(r[0] < q[2] - 0.01 && q[0] < r[2] - 0.01 && r[1] < q[3] - 0.01 && q[1] < r[3] - 0.01), "{a} and {b} overlap");
                }
            }
        }
    }

    #[test]
    fn forty_five_generations_fit_on_a_roll() {
        // one long line, with the other parent's line going on for a few generations each time
        let mut db = Db::default();
        let mut n = 1u32;
        db.people.insert(1, Person { name: "P1".into(), ..Default::default() });
        let mut add = |db: &mut Db, kid: u32| {
            n += 2;
            for i in [n - 1, n] {
                db.people.insert(i, Person { name: format!("Person Number {i}"), bd: "1500".into(), bp: "Moy, Scotland".into(), ..Default::default() });
            }
            db.fams.insert(n, Family { h: Some(n - 1), w: Some(n), kids: vec![kid], ..Default::default() });
            (n - 1, n)
        };
        let mut at = 1;
        for _ in 0..44 {
            let (f, m) = add(&mut db, at);
            let (a, b) = add(&mut db, m);
            add(&mut db, a);
            add(&mut db, b);
            at = f;
        }
        let all = db.people.len();
        let src = Source::new(db, 1);
        let ch = layout(&src, &Opts { size: ROLL, pt: 10.0, ..Opts::default() });
        assert_eq!(ch.boxes.len(), all);
        assert!(!ch.cut && !ch.off_paper && ch.names > 6.0, "{} {}x{}", ch.names, ch.scene.w / 72.0, ch.scene.h / 72.0);
        // and on two strips at the size asked for, one page for each
        let o = Opts { size: ROLL, pt: 10.0, strips: 2, ..Opts::default() };
        let ch = layout(&src, &o);
        assert!(!ch.squeezed && (ch.names - 10.0).abs() < 0.01, "{}", ch.names);
        let roll = 36.0 * IN;
        let flat = (ch.scene.h - o.across()).abs() < 1.0;
        let (w, h) = if flat { (ch.scene.w + 2.0 * STRIP_MARGIN, roll) } else { (roll, ch.scene.h + 2.0 * STRIP_MARGIN) };
        let b = pdf(&src, &ch, 72.0, Sheets::Tiles { w, h, margin: STRIP_MARGIN, overlap: STRIP_OVER }).unwrap();
        assert_eq!(Pdf::new(Arc::new(b)).unwrap().pages().len(), 2);
    }

    #[test]
    fn a_full_pedigree_is_listed_so_it_can_be_read() {
        let mut db = Db::default();
        for i in 1..256u32 {
            db.people.insert(i, Person { name: format!("Malcolm Duncan McIntosh {i}"), bd: "4 Jul 1850".into(), bp: "Inverness, Scotland".into(), ..Default::default() });
            if i < 128 {
                db.fams.insert(i, Family { h: Some(2 * i), w: Some(2 * i + 1), kids: vec![i], ..Default::default() });
            }
        }
        let src = Source::new(db, 1);
        for kind in [ANCESTORS, BOTH_SIDES, HOURGLASS] {
            for turn in [false, true] {
                let ch = layout(&src, &Opts { kind, turn, size: 5, ..Opts::default() });
                assert!(ch.names > 8.0, "{kind} {}", ch.names);
                assert_eq!(ch.boxes.len(), 255);
                for (i, (a, r)) in ch.boxes.iter().enumerate() {
                    for (b, q) in &ch.boxes[i + 1..] {
                        assert!(!(r[0] < q[2] - 0.01 && q[0] < r[2] - 0.01 && r[1] < q[3] - 0.01 && q[1] < r[3] - 0.01), "{a} and {b} overlap");
                    }
                }
            }
        }
    }

    fn sample() -> Source {
        let db = sample_family();
        // someone with both parents and children
        let root = *db.people.keys().find(|i| db.parents(**i).0.is_some_and(|f| db.parents(f).0.is_some()) && !db.children_of(**i).is_empty()).expect("such a person");
        Source::new(db, root)
    }

    #[test]
    fn boxes_never_overlap_and_stay_on_the_sheet() {
        let src = sample();
        all(&src, |o, ch| {
            let f = frame(o, ch.scene.w.min(ch.scene.h), false);
            let t = ch.tree;
            assert!(!ch.off_paper && t[0] > f.l - 1.0 && t[1] > f.top - 1.0 && t[2] < ch.scene.w - f.r + 1.0 && t[3] < ch.scene.h - f.bottom + 1.0, "{o:?} {t:?} {}x{}", ch.scene.w, ch.scene.h);
            for (i, (a, r)) in ch.boxes.iter().enumerate() {
                for (b, q) in &ch.boxes[i + 1..] {
                    let over = r[0] < q[2] - 0.01 && q[0] < r[2] - 0.01 && r[1] < q[3] - 0.01 && q[1] < r[3] - 0.01;
                    assert!(!over, "{a} and {b} overlap in {o:?}");
                }
            }
        });
    }

    #[test]
    fn everyone_is_there() {
        let src = sample();
        let ch = layout(&src, &Opts::default());
        let mut want: HashSet<u32> = HashSet::new();
        let mut todo = vec![src.root];
        while let Some(p) = todo.pop() {
            if want.insert(p) {
                let (f, m) = src.db.parents(p);
                todo.extend([f, m].into_iter().flatten());
            }
        }
        assert_eq!(want, ch.boxes.iter().map(|b| b.0).collect());
        let ch = layout(&src, &Opts { kind: DESCENDANTS, ..Opts::default() });
        let mut want: HashSet<u32> = HashSet::new();
        let mut todo = vec![src.root];
        while let Some(p) = todo.pop() {
            if want.insert(p) {
                todo.extend(src.db.children_of(p));
            }
        }
        let got: HashSet<u32> = ch.boxes.iter().map(|b| b.0).collect();
        assert!(want.is_subset(&got));
    }

    #[test]
    fn the_pdf_is_exactly_the_size_asked_for() {
        let src = sample();
        for (size, tall, want) in [(3, false, (2592.0, 1728.0)), (5, true, (2592.0, 3456.0)), (8, false, (3370.4, 2383.9))] {
            let ch = layout(&src, &Opts { size, tall, ..Opts::default() });
            let b = Arc::new(pdf(&src, &ch, 72.0, Sheets::One).unwrap());
            let p = Pdf::new(b.clone()).unwrap();
            assert_eq!(p.pages().len(), 1);
            let (w, h) = p.pages()[0].render_dimensions();
            assert!((w - want.0).abs() < 0.2 && (h - want.1).abs() < 0.2, "{w} {h}");
            // and something is drawn on it
            let img = pdfview::render_page(&b, 0, 0.2).unwrap().1;
            assert!(img.pixels.iter().collect::<HashSet<_>>().len() > 20);
        }
    }

    #[test]
    fn starting_over_keeps_only_the_kind_of_chart() {
        let o = Opts { kind: FAN, size: ROLL, tall: true, title: "Us".into(), zoom: 1.4, look: 2, ..Opts::default() };
        assert!(o.fresh() == Opts { kind: FAN, ..Opts::default() });
    }

    #[test]
    fn small_sheets_cover_the_whole_chart() {
        let src = sample();
        let ch = layout(&src, &Opts::default());
        let (w, h) = small_sheet(false, true);
        let (nx, ny) = pdfout::tiles(ch.scene.w, ch.scene.h, w, h, TILE_MARGIN, TILE_OVER);
        let (sx, sy) = (w - 2.0 * TILE_MARGIN, h - 2.0 * TILE_MARGIN);
        assert!(nx as f32 * (sx - TILE_OVER) + TILE_OVER >= ch.scene.w - 1.0);
        assert!(ny as f32 * (sy - TILE_OVER) + TILE_OVER >= ch.scene.h - 1.0);
        let b = pdf(&src, &ch, 72.0, Sheets::Tiles { w, h, margin: TILE_MARGIN, overlap: TILE_OVER }).unwrap();
        if let Ok(d) = std::env::var("WALL_OUT") {
            std::fs::write(PathBuf::from(d).join("sheets.pdf"), &b).unwrap();
        }
        assert_eq!(Pdf::new(Arc::new(b)).unwrap().pages().len(), nx * ny);
    }

    #[test]
    fn a_roll_keeps_the_size_of_the_names() {
        let src = sample();
        let ch = layout(&src, &Opts { size: ROLL, pt: 14.0, ..Opts::default() });
        assert!((ch.names - 14.0).abs() < 0.01 && !ch.squeezed);
        assert!((ch.scene.w - 2592.0).abs() < 0.1 || (ch.scene.h - 2592.0).abs() < 0.1);
    }

    #[test]
    fn cousins_who_married_do_not_go_round_for_ever() {
        let mut db = Db::default();
        for i in 1..=6 {
            db.people.insert(i, Person { name: format!("P{i}"), ..Default::default() });
        }
        // 1's parents are 2 and 3, who share the parents 4 and 5; and 4 is (wrongly) a child of 1
        db.fams.insert(1, Family { h: Some(2), w: Some(3), kids: vec![1], ..Default::default() });
        db.fams.insert(2, Family { h: Some(4), w: Some(5), kids: vec![2, 3], ..Default::default() });
        db.fams.insert(3, Family { h: Some(1), w: Some(6), kids: vec![4], ..Default::default() });
        let src = Source::new(db, 1);
        all(&src, |_, ch| assert!(ch.boxes.len() < 20));
    }

    #[test]
    fn names_in_other_alphabets_are_drawn_and_can_be_copied() {
        let mut db = Db::default();
        for (i, n) in [(1, "Søren Åberg Łukasz"), (2, "Иван Петрович Жуков"), (3, "Ελένη Παπαδοπούλου"), (4, "Nguyễn Thị Hạnh")] {
            db.people.insert(i, Person { name: n.to_string(), ..Default::default() });
        }
        db.fams.insert(1, Family { h: Some(2), w: Some(3), kids: vec![1], ..Default::default() });
        db.fams.insert(2, Family { h: Some(4), w: None, kids: vec![2], ..Default::default() });
        let src = Source::new(db, 1);
        for look in [0, 2] {
            let ch = layout(&src, &Opts { look, ..Opts::default() });
            let b = pdf(&src, &ch, 72.0, Sheets::One).unwrap();
            if let Ok(d) = std::env::var("WALL_OUT") {
                std::fs::write(PathBuf::from(d).join(format!("alphabets{look}.pdf")), &b).unwrap();
            }
            assert!(pdfview::render_page(&Arc::new(b), 0, 0.2).is_ok());
        }
    }

    /// Pictures of every kind, to look at: `WALL_OUT=/tmp/wall cargo test draw_samples -- --ignored`
    #[test]
    #[ignore]
    fn draw_samples() {
        let dir = PathBuf::from(std::env::var("WALL_OUT").expect("WALL_OUT"));
        let src = match std::env::var("WALL_TREE") {
            Ok(f) if f == "big" => {
                let db = gedcom::parse_ged(&bigtree::big_gedcom(5000));
                let root = match std::env::var("WALL_ROOT").as_deref() {
                    Ok("first") => *db.people.keys().find(|i| db.children_of(**i).len() > 2).unwrap(),
                    _ => *db.people.keys().max_by_key(|i| charts::ahnen(&db, **i, 12).iter().flatten().count()).unwrap(),
                };
                Source::new(db, root)
            }
            Ok(f) => {
                let db: Db = serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap();
                let root = std::env::var("WALL_ROOT").ok().and_then(|r| r.parse().ok()).unwrap_or_else(|| *db.people.keys().next().unwrap());
                Source::new(db, root)
            }
            _ => sample(),
        };
        for (n, o) in [
            ("ancestors", Opts::default()),
            ("descendants", Opts { kind: DESCENDANTS, photos: true, ..Opts::default() }),
            ("both", Opts { kind: BOTH_SIDES, look: 2, ..Opts::default() }),
            ("couple", Opts { kind: COUPLE, look: 1, curved: false, ..Opts::default() }),
            ("rolldesc", Opts { kind: DESCENDANTS, size: ROLL, pt: 10.0, look: 1, ..Opts::default() }),
            ("hourglass", Opts { kind: HOURGLASS, look: 3, tall: true, subtitle: "From the old country to the new".into(), ..Opts::default() }),
            ("fan", Opts { kind: FAN, up: 7, photos: true, ..Opts::default() }),
            ("fan240", Opts { kind: FAN, up: 6, fan: 240, look: 2, ..Opts::default() }),
            ("fan360", Opts { kind: FAN, up: 8, fan: 360, look: 3, size: OWN, own_w: 36.0, own_h: 36.0, ..Opts::default() }),
            ("roll", Opts { size: ROLL, way: 2, look: 4, ..Opts::default() }),
            ("strips", Opts { size: ROLL, strips: 3, ..Opts::default() }),
            ("banner", Opts { kind: DESCENDANTS, size: 13, ..Opts::default() }),
            ("panorama", Opts { kind: COUPLE, size: 11, ..Opts::default() }),
            ("formdeep", Opts { kind: FORM, one_sheet: true, size: ROLL, pt: 9.0, ..Opts::default() }),
            ("formsheet", Opts { kind: FORM, one_sheet: true, size: 11, look: 1, ..Opts::default() }),
            ("form10", Opts { kind: FORM, up: 9, size: 5, tall: true, ..Opts::default() }),
            ("wheel", Opts { kind: WHEEL, size: 9, ..Opts::default() }),
            ("timeline", Opts { kind: TIMELINE, size: 5, ..Opts::default() }),
            ("timelinedesc", Opts { kind: TIMELINE, size: 11, lives: 2, look: 2, ..Opts::default() }),
            ("braid", Opts { braid: true, kind: FAN, up: 6, ..Opts::default() }),
            ("form", Opts { kind: FORM, up: 8, tall: true, ..Opts::default() }),
            ("form6", Opts { kind: FORM, up: 5, look: 1, size: 1, colours: 2, ..Opts::default() }),
            ("formblank", Opts { kind: FORM, up: 8, tall: true, blank: true, look: 4, ..Opts::default() }),
            ("growing", Opts { way: 2, photos: true, tall: true, title_at: 1, ..Opts::default() }),
        ] {
            if std::env::var("WALL_ONLY").is_ok_and(|w| !w.split(',').any(|w| w == n)) {
                continue;
            }
            let t = std::time::Instant::now();
            let ch = layout(&src, &o);
            let t1 = t.elapsed();
            let b = pdf(&src, &ch, 250.0, Sheets::One).unwrap();
            let t2 = t.elapsed();
            std::fs::write(dir.join(format!("{n}.pdf")), &b).unwrap();
            if std::env::var("WALL_ONLY").is_ok() {
                println!("{n}: {:.1}x{:.1} in, {} people, names {:.1}, smallest {:.1}", ch.scene.w / 72.0, ch.scene.h / 72.0, ch.people, ch.names, ch.smallest);
                continue;
            }
            let img = pdfview::render_page(&Arc::new(b.clone()), 0, 1500.0 / ch.scene.w.max(ch.scene.h)).unwrap().1;
            let px: Vec<u8> = img.pixels.iter().flat_map(|c| [c.r(), c.g(), c.b()]).collect();
            image::save_buffer(dir.join(format!("{n}.png")), &px, img.size[0] as u32, img.size[1] as u32, image::ColorType::Rgb8).unwrap();
            println!("{n}: {:.1}x{:.1} in, {} people, names {:.1}, smallest {:.1}, off {} cut {} squeezed {}, layout {t1:?} pdf {t2:?} shown {:?}, {} KB", ch.scene.w / 72.0, ch.scene.h / 72.0, ch.people, ch.names, ch.smallest, ch.off_paper, ch.cut, ch.squeezed, t.elapsed(), b.len() / 1024);
        }
    }
}
