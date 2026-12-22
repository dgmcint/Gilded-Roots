//! Writes PDF files directly, at any size up to 200 inches, with no browser or printer driver in
//! between. A large-format print shop needs the sheet to be exactly the size ordered, with sharp
//! lettering, and browsers shrink pages to what the home printer can hold.
//!
//! A drawing is a list of shapes, words and pictures on one sheet ([`Scene`]), measured in points
//! (72 to the inch) from the top left corner.

use super::*;
use std::sync::OnceLock;

pub(crate) type Rgb = [u8; 3];

/// The largest sheet a PDF can describe: 200 inches.
pub(crate) const MAX_SIDE: f32 = 14400.0;

/// The program's own lettering for large prints.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Face {
    Serif,
    SerifBold,
    SerifItalic,
    Sans,
    SansBold,
}

struct Font {
    face: ttf_parser::Face<'static>,
    data: &'static [u8],
    index: u32,
}

fn own_fonts() -> &'static Vec<Font> {
    static F: OnceLock<Vec<Font>> = OnceLock::new();
    F.get_or_init(|| {
        let all: [&'static [u8]; 5] = [
            include_bytes!("../assets/fonts/serif.ttf"),
            include_bytes!("../assets/fonts/serif-bold.ttf"),
            include_bytes!("../assets/fonts/serif-italic.ttf"),
            include_bytes!("../assets/fonts/sans.ttf"),
            include_bytes!("../assets/fonts/sans-bold.ttf"),
        ];
        all.into_iter().map(|data| Font { face: ttf_parser::Face::parse(data, 0).expect("the program's own fonts"), data, index: 0 }).collect()
    })
}

/// Fonts from the computer, for letters the program's own fonts do not have (Japanese, Chinese,
/// Korean, Hebrew and so on). Read once, the first time such a letter is needed.
fn other_fonts() -> &'static Vec<Font> {
    static F: OnceLock<Vec<Font>> = OnceLock::new();
    F.get_or_init(|| {
        let mut files: Vec<(&str, u32)> = Vec::new();
        for g in crate::i18n::ASIAN_FONTS {
            if let Some(f) = g.iter().find(|f| Path::new(f.0).is_file()) {
                if !files.contains(f) {
                    files.push(*f);
                }
            }
        }
        for f in ["/System/Library/Fonts/Supplemental/Arial Unicode.ttf", "/Library/Fonts/Arial Unicode.ttf", "C:\\Windows\\Fonts\\arial.ttf", "C:\\Windows\\Fonts\\segoeui.ttf", "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/dejavu-sans-fonts/DejaVuSans.ttf"] {
            if Path::new(f).is_file() {
                files.push((f, 0));
            }
        }
        files
            .into_iter()
            .filter_map(|(p, index)| {
                let data: &'static [u8] = Box::leak(std::fs::read(p).ok()?.into_boxed_slice());
                Some(Font { face: ttf_parser::Face::parse(data, index).ok()?, data, index })
            })
            .collect()
    })
}

fn font(i: usize) -> &'static Font {
    if i < 5 { &own_fonts()[i] } else { &other_fonts()[i - 5] }
}

/// One letter: which font has it, its number there, and its width for a size of 1.
struct Glyph {
    font: usize,
    id: u16,
    adv: f32,
    ch: char,
}

fn glyph(face: Face, ch: char) -> Glyph {
    let of = |f: usize| {
        let t = &font(f).face;
        let id = t.glyph_index(ch).filter(|g| g.0 != 0)?;
        Some(Glyph { font: f, id: id.0, adv: t.glyph_hor_advance(id).unwrap_or(0) as f32 / t.units_per_em() as f32, ch })
    };
    let own = face as usize;
    of(own)
        // the plain sans has no Greek; the serif does
        .or_else(|| of(if matches!(face, Face::SansBold | Face::SerifBold) { 1 } else { 0 }))
        .or_else(|| (5..5 + other_fonts().len()).find_map(of))
        .unwrap_or_else(|| Glyph { font: own, id: 0, adv: 0.5, ch })
}

fn right_to_left(c: char) -> bool {
    matches!(c as u32, 0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF)
}

/// The letters of a line in the order they are drawn.
fn glyphs(face: Face, s: &str) -> Vec<Glyph> {
    let clean = |c: &char| !c.is_control() && !matches!(*c as u32, 0x200B..=0x200F | 0x202A..=0x202E | 0xFE0F | 0xFEFF);
    let mut cs: Vec<char> = s.chars().filter(clean).collect();
    // Hebrew and the like run the other way
    let mut i = 0;
    while i < cs.len() {
        if right_to_left(cs[i]) {
            let mut j = i;
            let mut last = i;
            while j < cs.len() && (right_to_left(cs[j]) || cs[j] == ' ') {
                if cs[j] != ' ' {
                    last = j;
                }
                j += 1;
            }
            cs[i..=last].reverse();
            i = last + 1;
        } else {
            i += 1;
        }
    }
    cs.into_iter().map(|c| glyph(face, if c == '\u{a0}' { ' ' } else { c })).collect()
}

/// How wide a line of words is at this size.
pub(crate) fn text_w(face: Face, size: f32, s: &str) -> f32 {
    glyphs(face, s).iter().map(|g| g.adv).sum::<f32>() * size
}

/// Break words into lines no wider than `w`. A single word that is too long keeps its own line.
pub(crate) fn wrap(face: Face, size: f32, s: &str, w: f32) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let space = text_w(face, size, " ");
    let mut at = 0.0;
    for word in s.split_whitespace() {
        // Japanese and Chinese have no spaces, so a long run may break anywhere
        let parts: Vec<String> = if crate::i18n::has_asian(word) && text_w(face, size, word) > w { word.chars().map(String::from).collect() } else { vec![word.to_string()] };
        for (i, p) in parts.iter().enumerate() {
            let ww = text_w(face, size, p);
            let gap = if i == 0 { space } else { 0.0 };
            match out.last_mut() {
                Some(l) if at + gap + ww <= w => {
                    if i == 0 {
                        l.push(' ');
                    }
                    l.push_str(p);
                    at += gap + ww;
                }
                _ => {
                    out.push(p.clone());
                    at = ww;
                }
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug)]
pub(crate) enum Seg {
    M(f32, f32),
    L(f32, f32),
    C(f32, f32, f32, f32, f32, f32),
    Z,
}

pub(crate) enum Item {
    Path { d: Vec<Seg>, fill: Option<Rgb>, line: Option<(Rgb, f32)>, dash: bool },
    /// Words from (x, y), the left end of the line they stand on, turned clockwise by `turn`.
    Text { x: f32, y: f32, size: f32, face: Face, ink: Rgb, turn: f32, s: String },
    /// A picture: `pic` is its place in the list given to [`write`]. `round` is the corner size; less than 0 for an oval.
    Pic { x: f32, y: f32, w: f32, h: f32, pic: usize, round: f32 },
    /// From here on only what falls inside this shape shows, until a `Clip` with `None` ends it.
    Clip { d: Option<Vec<Seg>> },
}

/// Everything drawn on one sheet.
#[derive(Default)]
pub(crate) struct Scene {
    pub(crate) w: f32,
    pub(crate) h: f32,
    pub(crate) items: Vec<Item>,
}

impl Scene {
    /// The same drawing made larger to fill a sheet of `w` by `h`, centred, for a poster. The
    /// background (the first item, when it is a filled shape) is spread over the whole sheet.
    pub(crate) fn enlarge(&mut self, w: f32, h: f32) {
        let k = (w / self.w).min(h / self.h);
        let (dx, dy) = ((w - self.w * k) / 2.0, (h - self.h * k) / 2.0);
        let pt = |x: f32, y: f32| (x * k + dx, y * k + dy);
        let back = match self.items.first() {
            Some(Item::Path { fill: Some(c), .. }) => Some(*c),
            _ => None,
        };
        for it in &mut self.items {
            match it {
                Item::Path { d, line, .. } => {
                    scale_segs(d, &pt);
                    if let Some((_, lw)) = line {
                        *lw *= k;
                    }
                }
                Item::Text { x, y, size, .. } => {
                    (*x, *y) = pt(*x, *y);
                    *size *= k;
                }
                Item::Pic { x, y, w, h, round, .. } => {
                    (*x, *y) = pt(*x, *y);
                    *w *= k;
                    *h *= k;
                    if *round > 0.0 {
                        *round *= k;
                    }
                }
                Item::Clip { d: Some(d) } => scale_segs(d, &pt),
                Item::Clip { d: None } => {}
            }
        }
        if let Some(c) = back {
            self.items.insert(0, Item::Path { d: vec![Seg::M(0.0, 0.0), Seg::L(w, 0.0), Seg::L(w, h), Seg::L(0.0, h), Seg::Z], fill: Some(c), line: None, dash: false });
        }
        (self.w, self.h) = (w, h);
    }
}

fn scale_segs(d: &mut [Seg], pt: &impl Fn(f32, f32) -> (f32, f32)) {
    for s in d {
        match s {
            Seg::M(x, y) | Seg::L(x, y) => (*x, *y) = pt(*x, *y),
            Seg::C(a, b, c, e, x, y) => {
                (*a, *b) = pt(*a, *b);
                (*c, *e) = pt(*c, *e);
                (*x, *y) = pt(*x, *y);
            }
            Seg::Z => {}
        }
    }
}

/// A rectangle with round corners.
pub(crate) fn round_rect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<Seg> {
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    if r < 0.01 {
        return vec![Seg::M(x, y), Seg::L(x + w, y), Seg::L(x + w, y + h), Seg::L(x, y + h), Seg::Z];
    }
    let k = r * 0.4477;
    vec![
        Seg::M(x + r, y),
        Seg::L(x + w - r, y),
        Seg::C(x + w - k, y, x + w, y + k, x + w, y + r),
        Seg::L(x + w, y + h - r),
        Seg::C(x + w, y + h - k, x + w - k, y + h, x + w - r, y + h),
        Seg::L(x + r, y + h),
        Seg::C(x + k, y + h, x, y + h - k, x, y + h - r),
        Seg::L(x, y + r),
        Seg::C(x, y + k, x + k, y, x + r, y),
        Seg::Z,
    ]
}

/// An oval that just fits this rectangle.
pub(crate) fn oval(x: f32, y: f32, w: f32, h: f32) -> Vec<Seg> {
    let (rx, ry) = (w / 2.0, h / 2.0);
    let (cx, cy) = (x + rx, y + ry);
    let (kx, ky) = (rx * 0.5523, ry * 0.5523);
    vec![
        Seg::M(cx, y),
        Seg::C(cx + kx, y, x + w, cy - ky, x + w, cy),
        Seg::C(x + w, cy + ky, cx + kx, y + h, cx, y + h),
        Seg::C(cx - kx, y + h, x, cy + ky, x, cy),
        Seg::C(x, cy - ky, cx - kx, y, cx, y),
        Seg::Z,
    ]
}

impl Scene {
    pub(crate) fn path(&mut self, d: Vec<Seg>, fill: Option<Rgb>, line: Option<(Rgb, f32)>) {
        self.items.push(Item::Path { d, fill, line, dash: false });
    }
    pub(crate) fn line(&mut self, a: (f32, f32), b: (f32, f32), ink: Rgb, w: f32) {
        self.path(vec![Seg::M(a.0, a.1), Seg::L(b.0, b.1)], None, Some((ink, w)));
    }
    pub(crate) fn text(&mut self, x: f32, y: f32, size: f32, face: Face, ink: Rgb, s: impl Into<String>) {
        self.items.push(Item::Text { x, y, size, face, ink, turn: 0.0, s: s.into() });
    }
    /// Words centred on x.
    pub(crate) fn centred(&mut self, x: f32, y: f32, size: f32, face: Face, ink: Rgb, s: &str) {
        self.text(x - text_w(face, size, s) / 2.0, y, size, face, ink, s);
    }
}

/// A picture ready to go in: a JPEG and its size in pixels.
pub(crate) struct Jpeg {
    pub(crate) data: Vec<u8>,
    pub(crate) w: u32,
    pub(crate) h: u32,
}

/// How the drawing is put on paper.
pub(crate) enum Sheets {
    /// One sheet, the size of the drawing.
    One,
    /// Many sheets of this size, with this margin around each and this much of the next repeated,
    /// to be taped together.
    Tiles { w: f32, h: f32, margin: f32, overlap: f32 },
    /// Pages this high, drawn one under the other.
    Stack { h: f32 },
    /// A page the size of the drawing for each run of items: where each run ends in the list.
    Each(Vec<usize>),
}

/// How many sheets across and down it takes to cover a drawing.
pub(crate) fn tiles(w: f32, h: f32, pw: f32, ph: f32, margin: f32, overlap: f32) -> (usize, usize) {
    let n = |len: f32, page: f32| {
        let one = page - 2.0 * margin;
        if len <= one { 1 } else { ((len - overlap) / (one - overlap) - 0.001).ceil() as usize }
    };
    (n(w, pw), n(h, ph))
}

#[derive(Default)]
struct Out {
    b: Vec<u8>,
    at: Vec<usize>,
}

impl Out {
    fn reserve(&mut self) -> usize {
        self.at.push(0);
        self.at.len()
    }
    fn obj(&mut self, n: usize, body: &str) {
        self.at[n - 1] = self.b.len();
        self.b.extend_from_slice(format!("{n} 0 obj\n{body}\nendobj\n").as_bytes());
    }
    fn stream(&mut self, n: usize, dict: &str, data: &[u8], squeeze: bool) {
        self.at[n - 1] = self.b.len();
        let z;
        let (data, filter) = if squeeze {
            z = miniz_oxide::deflate::compress_to_vec_zlib(data, 6);
            (&z[..], "/Filter /FlateDecode ")
        } else {
            (data, "")
        };
        self.b.extend_from_slice(format!("{n} 0 obj\n<< {dict} {filter}/Length {} >>\nstream\n", data.len()).as_bytes());
        self.b.extend_from_slice(data);
        self.b.extend_from_slice(b"\nendstream\nendobj\n");
    }
}

fn pdf_words(s: &str) -> String {
    let mut h = String::from("<FEFF");
    for u in s.encode_utf16() {
        let _ = write!(h, "{u:04X}");
    }
    h.push('>');
    h
}

fn colour(c: Rgb) -> String {
    let f = |v: u8| v as f32 / 255.0;
    format!("{:.3} {:.3} {:.3}", f(c[0]), f(c[1]), f(c[2]))
}

fn segs(o: &mut String, d: &[Seg]) {
    for s in d {
        let _ = match *s {
            Seg::M(x, y) => write!(o, "{x:.2} {y:.2} m "),
            Seg::L(x, y) => write!(o, "{x:.2} {y:.2} l "),
            Seg::C(a, b, c, d, x, y) => write!(o, "{a:.2} {b:.2} {c:.2} {d:.2} {x:.2} {y:.2} c "),
            Seg::Z => write!(o, "h "),
        };
    }
}

/// Make the PDF.
pub(crate) fn write(sc: &Scene, pics: &[Jpeg], title: &str, sheets: Sheets) -> Result<Vec<u8>, String> {
    use subsetter::GlyphRemapper;
    struct Used {
        map: GlyphRemapper,
        // new number -> (letter, width)
        seen: BTreeMap<u16, (char, f32)>,
    }
    let mut used: BTreeMap<usize, Used> = BTreeMap::new();
    // the drawing, measured from the top left
    let mut c = format!("1 0 0 -1 0 {:.2} cm\n1 j 1 J\n", sc.h);
    let mut upto = vec![c.len()];
    for it in &sc.items {
        match it {
            Item::Path { d, fill, line, dash } => {
                if let Some(f) = fill {
                    let _ = write!(c, "{} rg ", colour(*f));
                }
                if let Some((l, w)) = line {
                    let _ = write!(c, "{} RG {w:.2} w ", colour(*l));
                    if *dash {
                        let _ = write!(c, "[{:.2} {:.2}] 0 d ", w * 3.0, w * 3.0);
                    }
                }
                segs(&mut c, d);
                c.push_str(match (fill.is_some(), line.is_some()) {
                    (true, true) => "B\n",
                    (true, false) => "f\n",
                    (false, true) => "S\n",
                    _ => "n\n",
                });
                if *dash {
                    c.push_str("[] 0 d\n");
                }
            }
            Item::Text { x, y, size, face, ink, turn, s } => {
                let gs = glyphs(*face, s);
                let (sn, cs) = turn.sin_cos();
                let _ = write!(c, "BT {} rg ", colour(*ink));
                let mut along = 0.0;
                let mut i = 0;
                while i < gs.len() {
                    let f = gs[i].font;
                    let from = along;
                    let mut hex = String::new();
                    while i < gs.len() && gs[i].font == f {
                        let g = &gs[i];
                        let u = used.entry(f).or_insert_with(|| Used { map: GlyphRemapper::new(), seen: BTreeMap::new() });
                        let n = if g.id == 0 { 0 } else { u.map.remap(g.id) };
                        u.seen.entry(n).or_insert((g.ch, g.adv));
                        let _ = write!(hex, "{n:04X}");
                        along += g.adv * size;
                        i += 1;
                    }
                    let (px, py) = (x + from * cs, y + from * sn);
                    let _ = write!(c, "/F{f} {size:.3} Tf {cs:.5} {sn:.5} {sn:.5} {:.5} {px:.2} {py:.2} Tm <{hex}> Tj ", -cs);
                }
                c.push_str("ET\n");
            }
            Item::Clip { d: Some(d) } => {
                c.push_str("q ");
                segs(&mut c, d);
                c.push_str("W n\n");
            }
            Item::Clip { d: None } => c.push_str("Q\n"),
            Item::Pic { x, y, w, h, pic, round } => {
                if *pic >= pics.len() || pics[*pic].data.is_empty() {
                    continue;
                }
                c.push_str("q ");
                segs(&mut c, &if *round < 0.0 { oval(*x, *y, *w, *h) } else { round_rect(*x, *y, *w, *h, *round) });
                let _ = writeln!(c, "W n {w:.2} 0 0 {:.2} {x:.2} {:.2} cm /P{pic} Do Q", -h, y + h);
            }
        }
        upto.push(c.len());
    }

    let mut o = Out::default();
    o.b.extend_from_slice(b"%PDF-1.7\n%\xE2\xE3\xCF\xD3\n");
    let (cat, pages, info, form) = (o.reserve(), o.reserve(), o.reserve(), o.reserve());

    // the pages: each shows the whole drawing, or its own part of it
    let mut kids = String::new();
    let mut count = 0;
    let mut page_streams: Vec<(usize, usize, f32, f32, String)> = Vec::new();
    match sheets {
        Sheets::One => {
            page_streams.push((o.reserve(), o.reserve(), sc.w, sc.h, "/S Do\n".into()));
        }
        Sheets::Each(ends) => {
            let start = format!("1 0 0 -1 0 {:.2} cm\n1 j 1 J\n", sc.h);
            let mut from = 0;
            for end in ends {
                let end = end.min(sc.items.len());
                page_streams.push((o.reserve(), o.reserve(), sc.w, sc.h, format!("{start}{}", &c[upto[from]..upto[end]])));
                from = end;
            }
            c.clear();
        }
        Sheets::Stack { h } => {
            for i in 0..((sc.h / h).round() as usize).max(1) {
                let up = sc.h - (i + 1) as f32 * h;
                let s = format!("q 0 0 {:.2} {h:.2} re W n 1 0 0 1 0 {:.2} cm /S Do Q\n", sc.w, -up);
                page_streams.push((o.reserve(), o.reserve(), sc.w, h, s));
            }
        }
        Sheets::Tiles { w, h, margin, overlap } => {
            let (nx, ny) = tiles(sc.w, sc.h, w, h, margin, overlap);
            let (sx, sy) = (w - 2.0 * margin, h - 2.0 * margin);
            let used = used.entry(Face::Sans as usize).or_insert_with(|| Used { map: GlyphRemapper::new(), seen: BTreeMap::new() });
            for r in 0..ny {
                for q in 0..nx {
                    let (ox, oy) = (q as f32 * (sx - overlap), r as f32 * (sy - overlap));
                    // in PDF, up is up: the part shown has its top left at (ox, oy) of the drawing
                    let tx = margin - ox;
                    let ty = h - margin - (sc.h - oy);
                    let mut s = format!("q {margin:.2} {margin:.2} {sx:.2} {sy:.2} re W n 1 0 0 1 {tx:.2} {ty:.2} cm /S Do Q\n0.45 G 0.4 w [3 3] 0 d ");
                    // where the next sheet begins: lay its edge on this line
                    if q + 1 < nx {
                        let x = w - margin - overlap;
                        let _ = write!(s, "{x:.2} 0 m {x:.2} {:.2} l {x:.2} {h:.2} m {x:.2} {:.2} l S ", margin, h - margin);
                    }
                    if r + 1 < ny {
                        let y = margin + overlap;
                        let _ = write!(s, "0 {y:.2} m {margin:.2} {y:.2} l {w:.2} {y:.2} m {:.2} {y:.2} l S ", w - margin);
                    }
                    let text = crate::i18n::trf("Row {}, sheet {}", &["Row ", ", sheet ", ""], &[(r + 1).to_string(), (q + 1).to_string()]);
                    let mut hex = String::new();
                    for ch in text.chars() {
                        let g = glyph(Face::Sans, ch);
                        if g.font == Face::Sans as usize {
                            let n = if g.id == 0 { 0 } else { used.map.remap(g.id) };
                            used.seen.entry(n).or_insert((ch, g.adv));
                            let _ = write!(hex, "{n:04X}");
                        }
                    }
                    let _ = writeln!(s, "[] 0 d 0.35 g BT /F3 7 Tf {:.2} {:.2} Td <{hex}> Tj ET", margin + 4.0, (margin - 9.0).max(4.0));
                    page_streams.push((o.reserve(), o.reserve(), w, h, s));
                }
            }
        }
    }

    // the fonts, with only the letters used
    let mut fonts = String::new();
    for (f, u) in &used {
        let src = font(*f);
        let cut = subsetter::subset(src.data, src.index, &u.map).map_err(|e| format!("{e:?}"))?;
        let raw = ttf_parser::RawFace::parse(&cut, 0).map_err(|e| format!("{e:?}"))?;
        let cff = raw.table(ttf_parser::Tag::from_bytes(b"CFF "));
        let (n0, n1, n2, n3, n4) = (o.reserve(), o.reserve(), o.reserve(), o.reserve(), o.reserve());
        let _ = write!(fonts, "/F{f} {n0} 0 R ");
        let name = format!("{}+GildedRoots{}", ["GRAAAA", "GRAAAB", "GRAAAC", "GRAAAD", "GRAAAE", "GRAAAF", "GRAAAG", "GRAAAH", "GRAAAI", "GRAAAJ"][(*f).min(9)], f);
        let t = &src.face;
        let k = 1000.0 / t.units_per_em() as f32;
        let bb = t.global_bounding_box();
        let mut widths = String::new();
        let mut uni = String::new();
        for chunk in u.seen.iter().collect::<Vec<_>>().chunks(100) {
            let _ = writeln!(uni, "{} beginbfchar", chunk.len());
            for (n, (ch, adv)) in chunk {
                let _ = write!(widths, "{n} [{:.1}] ", adv * 1000.0);
                let mut b = [0u16; 2];
                let h: String = ch.encode_utf16(&mut b).iter().map(|v| format!("{v:04X}")).collect();
                let _ = writeln!(uni, "<{n:04X}> <{h}>");
            }
            uni.push_str("endbfchar\n");
        }
        o.obj(n0, &format!("<< /Type /Font /Subtype /Type0 /BaseFont /{name} /Encoding /Identity-H /DescendantFonts [{n1} 0 R] /ToUnicode {n4} 0 R >>"));
        o.obj(n1, &format!("<< /Type /Font /Subtype /{} /BaseFont /{name} /CIDSystemInfo << /Registry (Adobe) /Ordering (Identity) /Supplement 0 >> /FontDescriptor {n2} 0 R /DW 500 /W [{widths}]{} >>", if cff.is_some() { "CIDFontType0" } else { "CIDFontType2" }, if cff.is_some() { "" } else { " /CIDToGIDMap /Identity" }));
        o.obj(n2, &format!("<< /Type /FontDescriptor /FontName /{name} /Flags 4 /FontBBox [{:.0} {:.0} {:.0} {:.0}] /ItalicAngle {} /Ascent {:.0} /Descent {:.0} /CapHeight 680 /StemV 80 /{} {n3} 0 R >>", bb.x_min as f32 * k, bb.y_min as f32 * k, bb.x_max as f32 * k, bb.y_max as f32 * k, if *f == 2 { -12 } else { 0 }, t.ascender() as f32 * k, t.descender() as f32 * k, if cff.is_some() { "FontFile3" } else { "FontFile2" }));
        match cff {
            Some(d) => o.stream(n3, "/Subtype /CIDFontType0C", d, true),
            None => o.stream(n3, &format!("/Length1 {}", cut.len()), &cut, true),
        }
        o.stream(n4, "", format!("/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def\n/CMapName /Adobe-Identity-UCS def\n/CMapType 2 def\n1 begincodespacerange\n<0000> <FFFF>\nendcodespacerange\n{uni}endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend").as_bytes(), true);
    }
    // the pictures
    let mut xo = String::new();
    for (i, p) in pics.iter().enumerate().filter(|p| !p.1.data.is_empty()) {
        let n = o.reserve();
        let _ = write!(xo, "/P{i} {n} 0 R ");
        o.stream(n, &format!("/Type /XObject /Subtype /Image /Width {} /Height {} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode", p.w, p.h), &p.data, false);
    }
    o.stream(form, &format!("/Type /XObject /Subtype /Form /BBox [0 0 {:.2} {:.2}] /Resources << /Font << {fonts}>> /XObject << {xo}>> >>", sc.w, sc.h), c.as_bytes(), true);
    for (p, s, w, h, data) in page_streams {
        o.obj(p, &format!("<< /Type /Page /Parent {pages} 0 R /MediaBox [0 0 {w:.2} {h:.2}] /Contents {s} 0 R /Resources << /Font << {fonts}>> /XObject << /S {form} 0 R >> >> >>"));
        o.stream(s, "", data.as_bytes(), true);
        let _ = write!(kids, "{p} 0 R ");
        count += 1;
    }
    o.obj(pages, &format!("<< /Type /Pages /Count {count} /Kids [{kids}] >>"));
    o.obj(info, &format!("<< /Title {} /Creator {} >>", pdf_words(title), pdf_words("Gilded Roots")));
    // "PrintScaling None" asks the print window not to shrink the sheet
    o.obj(cat, &format!("<< /Type /Catalog /Pages {pages} 0 R /ViewerPreferences << /PrintScaling /None /DisplayDocTitle true >> >>"));
    let x = o.b.len();
    let mut tail = format!("xref\n0 {}\n0000000000 65535 f \n", o.at.len() + 1);
    for a in &o.at {
        let _ = writeln!(tail, "{a:010} 00000 n ");
    }
    let _ = write!(tail, "trailer\n<< /Size {} /Root {cat} 0 R /Info {info} 0 R >>\nstartxref\n{x}\n%%EOF\n", o.at.len() + 1);
    o.b.extend_from_slice(tail.as_bytes());
    Ok(o.b)
}
