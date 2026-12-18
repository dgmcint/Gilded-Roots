//! Reading documents, to show them in the program's own window (docview.rs): Word (.docx and the
//! older .doc), Pages, OpenDocument, RTF, text, saved web pages and emails, as paragraphs, tables
//! and pictures; and spreadsheets, as rows.
//!
//! The words, headings, bold, lists, tables and pictures are kept. The exact page layout is not:
//! for that the file can be opened in the program that made it. Nothing is ever written back.

use super::*;
use std::io::Read;

/// No part of a zipped document is read beyond this: a small zip can hold something enormous.
const PART: u64 = 64 << 20;
const MOST_PICTURES: usize = 200;
const MOST_ROWS: usize = 100_000;
const MOST_COLS: usize = 200;

#[derive(Default, Clone, Debug, PartialEq)]
pub(crate) struct Run {
    pub(crate) text: String,
    pub(crate) bold: bool,
    pub(crate) italic: bool,
    pub(crate) under: bool,
    pub(crate) strike: bool,
}

#[derive(Default, Clone, Debug, PartialEq)]
pub(crate) struct Para {
    pub(crate) runs: Vec<Run>,
    /// 0 for ordinary text, 1 to 6 for headings.
    pub(crate) level: u8,
    /// 0 left, 1 centred, 2 right.
    pub(crate) align: u8,
    /// How far in, in steps.
    pub(crate) indent: u8,
    /// "•" or "3." in front of a list item.
    pub(crate) mark: String,
}

#[derive(Clone, Debug)]
pub(crate) enum Block {
    Para(Para),
    Table(Vec<Vec<Vec<Para>>>),
    Picture(Arc<Vec<u8>>),
    /// A new page, or a new part of the file.
    Rule,
}

#[derive(Default)]
pub(crate) struct Sheet {
    pub(crate) name: String,
    pub(crate) rows: Vec<Vec<String>>,
}

pub(crate) enum Doc {
    Text(Vec<Block>),
    Sheets(Vec<Sheet>),
    /// The file holds a PDF of itself (some Pages files do), which looks just as it was made.
    Pdf(Vec<u8>),
    Picture(egui::ColorImage),
}

/// Can this kind of file be shown here?
pub(crate) fn can_show(name: &str) -> bool {
    is_picture(name) || has_words(name)
}

pub(crate) fn is_picture(name: &str) -> bool {
    matches!(ext_of(name).as_str(), "jpg" | "jpeg" | "png" | "gif" | "bmp" | "webp" | "tif" | "tiff" | "heic" | "heif")
}

fn has_words(name: &str) -> bool {
    matches!(
        ext_of(name).as_str(),
        "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "pages" | "key" | "numbers" | "xls" | "xlsx" | "ods" | "csv" | "tsv" | "htm" | "html" | "mht" | "mhtml" | "webarchive" | "eml" | "msg"
    )
}

/// Read a file to show it. The error says why not, for the patron.
pub(crate) fn read(path: &Path) -> Result<Doc, String> {
    let name = path.to_string_lossy().to_string();
    let ext = ext_of(&name);
    if is_picture(&name) {
        return picture(path, &ext);
    }
    let size = std::fs::metadata(path).map_err(|e| io_msg(&e))?.len();
    if size > 500 << 20 {
        return Err(crate::i18n::tr("This file is too big to show here.").into());
    }
    if matches!(ext.as_str(), "xls" | "xlsx" | "ods") {
        return workbook(path);
    }
    let b = std::fs::read(path).map_err(|e| io_msg(&e))?;
    let nothing = || crate::i18n::tr("Nothing that can be shown here was found in this file.").to_string();
    let blocks = match ext.as_str() {
        "csv" | "tsv" => return Ok(Doc::Sheets(vec![Sheet { name: String::new(), rows: csv(&decode(&b)) }])),
        "pages" | "key" | "numbers" => return iwork(&b).ok_or_else(nothing),
        "htm" | "html" => lines(&crate::research::html_to_text(&decode(&b))),
        "webarchive" => lines(&crate::research::html_to_text(&web_archive(&b).ok_or_else(nothing)?)),
        "mht" | "mhtml" => lines(&crate::research::parse_eml(&b).body),
        "eml" => email(crate::research::parse_eml(&b)),
        "msg" => email(crate::research::parse_msg(&b)?),
        "txt" | "md" => lines(&decode(&b)),
        // a document is taken for what it is, not for what it is called: many an RTF is named .doc
        _ if b.starts_with(b"{\\rtf") => rtf(&b),
        _ if b.starts_with(b"PK") => {
            let mut z = zip::ZipArchive::new(std::io::Cursor::new(&b[..])).map_err(|_| nothing())?;
            if z.by_name("word/document.xml").is_ok() {
                docx(&mut z)
            } else {
                odt(&mut z)
            }
        }
        _ if b.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) => old_word(&b)?,
        _ if ext != "doc" || b.iter().take(400).any(|c| *c == 0) => return Err(nothing()),
        _ => {
            let t = decode(&b);
            let start = t.trim_start().get(..200).unwrap_or(t.trim_start()).to_lowercase();
            lines(&if start.contains("<html") { crate::research::html_to_text(&t) } else { t })
        }
    };
    if blocks.iter().all(|b| matches!(b, Block::Rule) || matches!(b, Block::Para(p) if p.runs.iter().all(|r| r.text.trim().is_empty()))) {
        return Err(nothing());
    }
    Ok(Doc::Text(columns(blocks)))
}

/// Lines set out in columns with tabs (and the tables of some RTF files, which come out so) become
/// tables, so that the columns stand under each other whatever the letters measure.
fn columns(v: Vec<Block>) -> Vec<Block> {
    /// The cells of one line, keeping bold and the rest. None when it is not set out with tabs.
    fn cells(b: &Block) -> Option<Vec<Para>> {
        let Block::Para(p) = b else { return None };
        let long: usize = p.runs.iter().map(|r| r.text.len()).sum();
        if p.level > 0 || !p.mark.is_empty() || long > 600 {
            return None;
        }
        let mut out = vec![Para::default()];
        for r in &p.runs {
            for (i, t) in r.text.split('\t').enumerate() {
                if i > 0 {
                    out.push(Para::default());
                }
                if !t.is_empty() {
                    out.last_mut()?.runs.push(Run { text: t.to_string(), ..r.clone() });
                }
            }
        }
        // a tab at the end makes no column
        while out.len() > 1 && out.last().is_some_and(|c| c.runs.iter().all(|r| r.text.trim().is_empty())) {
            out.pop();
        }
        // (a first line set in with a tab is no column, nor is a whole sentence after one)
        let wordy = out.iter().any(|c| c.runs.iter().map(|r| r.text.chars().count()).sum::<usize>() > 90);
        (out.len() > 1 && !wordy && (out.len() > 2 || out[0].runs.iter().any(|r| !r.text.trim().is_empty()))).then_some(out)
    }
    fn close(rows: &mut Vec<Vec<Para>>, lines: &mut Vec<Block>, out: &mut Vec<Block>) {
        let most = rows.iter().map(Vec::len).max().unwrap_or(0);
        let alike = rows.iter().filter(|r| r.len() == most).count();
        // most lines have every column, or else the tabs were there for something else
        if rows.len() > 1 && alike * 10 >= rows.len() * 6 {
            out.push(Block::Table(std::mem::take(rows).into_iter().map(|mut r| {
                r.resize(most, Para::default());
                r.into_iter().map(|p| vec![p]).collect()
            }).collect()));
            lines.clear();
        } else {
            rows.clear();
            out.append(lines);
        }
    }
    let (mut out, mut rows, mut lines) = (Vec::new(), Vec::new(), Vec::new());
    for b in v {
        match cells(&b) {
            Some(c) => {
                rows.push(c);
                lines.push(b);
            }
            None => {
                close(&mut rows, &mut lines, &mut out);
                out.push(b);
            }
        }
    }
    close(&mut rows, &mut lines, &mut out);
    out
}

/// All the words of a document, for searches.
pub(crate) fn words(path: &Path) -> String {
    fn para(p: &Para, out: &mut String) {
        p.runs.iter().for_each(|r| out.push_str(&r.text));
        out.push('\n');
    }
    let mut out = String::new();
    match read(path) {
        Ok(Doc::Text(v)) => {
            for b in &v {
                match b {
                    Block::Para(p) => para(p, &mut out),
                    Block::Table(t) => t.iter().flatten().flatten().for_each(|p| para(p, &mut out)),
                    _ => {}
                }
            }
        }
        Ok(Doc::Sheets(v)) => {
            for r in v.iter().flat_map(|s| &s.rows) {
                out.push_str(&r.join(" "));
                out.push('\n');
            }
        }
        _ => {}
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Pictures

fn picture(path: &Path, ext: &str) -> Result<Doc, String> {
    let mut img = crate::wallpaper::open_upright(path);
    // an iPhone photo (HEIC), or a TIFF of an unusual kind: the Mac can read them
    if img.is_none() && cfg!(target_os = "macos") && matches!(ext, "heic" | "heif" | "tif" | "tiff") {
        let tmp = std::env::temp_dir().join(format!("gr-view-{}-{}.png", std::process::id(), stamp()));
        let ok = std::process::Command::new("sips").args(["-s", "format", "png"]).arg(path).arg("--out").arg(&tmp).output().is_ok_and(|o| o.status.success());
        if ok {
            img = crate::wallpaper::open_upright(&tmp);
        }
        let _ = std::fs::remove_file(&tmp);
    }
    let img = img.ok_or_else(|| crate::i18n::tr("This picture could not be read.").to_string())?;
    Ok(Doc::Picture(to_color(img, 8192)))
}

/// Ready for the screen, and no bigger than a graphics card takes.
pub(crate) fn to_color(img: image::DynamicImage, most: u32) -> egui::ColorImage {
    let img = if img.width().max(img.height()) > most { img.thumbnail(most, most) } else { img };
    let i = img.to_rgba8();
    egui::ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i)
}

// ---------------------------------------------------------------------------------------------
// Plain text

/// Letters above 127 in files from older Windows programs.
fn cp1252(c: u8) -> char {
    const HIGH: [char; 32] = ['€', '\u{81}', '‚', 'ƒ', '„', '…', '†', '‡', 'ˆ', '‰', 'Š', '‹', 'Œ', '\u{8d}', 'Ž', '\u{8f}', '\u{90}', '‘', '’', '“', '”', '•', '–', '—', '˜', '™', 'š', '›', 'œ', '\u{9d}', 'ž', 'Ÿ'];
    match c {
        0x80..=0x9F => HIGH[c as usize - 0x80],
        _ => c as char,
    }
}

pub(crate) fn decode(b: &[u8]) -> String {
    let wide = |b: &[u8], f: fn([u8; 2]) -> u16| String::from_utf16_lossy(&b.chunks_exact(2).map(|c| f([c[0], c[1]])).collect::<Vec<_>>());
    if let Some(b) = b.strip_prefix(&[0xFF, 0xFE]) {
        return wide(b, u16::from_le_bytes);
    }
    if let Some(b) = b.strip_prefix(&[0xFE, 0xFF]) {
        return wide(b, u16::from_be_bytes);
    }
    let b = b.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(b);
    match std::str::from_utf8(b) {
        Ok(s) => s.to_string(),
        Err(_) => b.iter().map(|c| cp1252(*c)).collect(),
    }
}

fn plain(t: &str) -> Block {
    Block::Para(Para { runs: vec![Run { text: t.to_string(), ..Default::default() }], ..Default::default() })
}

fn lines(t: &str) -> Vec<Block> {
    t.replace("\r\n", "\n").split(['\n', '\r']).map(|l| plain(&l.replace('\u{c}', ""))).collect()
}

fn email(e: crate::research::Email) -> Vec<Block> {
    let mut out = Vec::new();
    for (k, v) in [("From:", &e.from), ("To:", &e.to), ("Cc:", &e.cc), ("Date:", &e.date), ("Subject:", &e.subject)] {
        if !v.is_empty() {
            let key = Run { text: format!("{} ", crate::i18n::trv(k)), bold: true, ..Default::default() };
            out.push(Block::Para(Para { runs: vec![key, Run { text: v.clone(), ..Default::default() }], ..Default::default() }));
        }
    }
    out.push(Block::Rule);
    out.extend(lines(&e.body));
    out
}

/// The page inside a Safari web archive.
fn web_archive(b: &[u8]) -> Option<String> {
    let find = |n: &[u8], from: usize| b[from..].windows(n.len()).position(|w| w.eq_ignore_ascii_case(n)).map(|i| i + from);
    let start = find(b"<html", 0).or_else(|| find(b"<body", 0))?;
    let end = find(b"</html>", start).unwrap_or(b.len());
    Some(decode(&b[start..end]))
}

// ---------------------------------------------------------------------------------------------
// Spreadsheets

fn csv(t: &str) -> Vec<Vec<String>> {
    // commas, semicolons (much of Europe) or tabs: whichever the first line has most of
    let first = t.lines().next().unwrap_or("");
    let sep = [',', ';', '\t'].into_iter().max_by_key(|c| (first.matches(*c).count(), *c == ',')).unwrap_or(',');
    let (mut rows, mut row, mut cell, mut quoted) = (Vec::new(), Vec::new(), String::new(), false);
    let mut it = t.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '"' if quoted && it.peek() == Some(&'"') => {
                cell.push('"');
                it.next();
            }
            '"' if quoted => quoted = false,
            '"' if cell.is_empty() => quoted = true,
            c if c == sep && !quoted => row.push(std::mem::take(&mut cell)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut cell));
                rows.push(std::mem::take(&mut row));
                if rows.len() >= MOST_ROWS {
                    return rows;
                }
            }
            c => cell.push(c),
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        row.push(cell);
        rows.push(row);
    }
    rows
}

/// A date from the days since 1970.
fn day(d: i64) -> String {
    let z = d + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    format!("{:04}-{m:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), doy - (153 * mp + 2) / 5 + 1)
}

fn workbook(path: &Path) -> Result<Doc, String> {
    use calamine::{Data, Reader};
    let bad = |e: String| crate::i18n::trf("This spreadsheet could not be read ({}).", &["This spreadsheet could not be read (", ")."], &[e]);
    let read = || -> Result<Vec<Sheet>, String> {
        let mut wb = calamine::open_workbook_auto(path).map_err(|e| bad(e.to_string()))?;
        let mut out = Vec::new();
        for name in wb.sheet_names() {
            let Ok(r) = wb.worksheet_range(&name) else { continue };
            let cell = |d: &Data| match d {
                Data::Empty => String::new(),
                // (before 1900, which Excel itself cannot count but others write)
                Data::DateTime(t) if t.is_datetime() && t.as_f64() < 0.0 => day(t.as_f64().floor() as i64 - 25_569),
                Data::DateTime(t) if t.is_datetime() => {
                    let (y, m, d, h, min, ..) = t.to_ymd_hms_milli();
                    if h + min == 0 { format!("{y:04}-{m:02}-{d:02}") } else { format!("{y:04}-{m:02}-{d:02} {h:02}:{min:02}") }
                }
                d => d.to_string(),
            };
            // (a sheet that starts at C5 keeps its empty columns, so it looks as it does in Excel)
            let (r0, c0) = r.start().unwrap_or((0, 0));
            let mut rows: Vec<Vec<String>> = vec![Vec::new(); (r0 as usize).min(50)];
            for row in r.rows().take(MOST_ROWS) {
                rows.push(std::iter::repeat_n(String::new(), (c0 as usize).min(50)).chain(row.iter().take(MOST_COLS).map(cell)).collect());
            }
            out.push(Sheet { name, rows });
        }
        Ok(out)
    };
    // (a damaged file must not take the program down)
    let hook = crate::filewords::quiet();
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(read));
    drop(hook);
    let v = r.unwrap_or_else(|_| Err(bad("?".into())))?;
    if v.is_empty() { Err(crate::i18n::tr("Nothing that can be shown here was found in this file.").into()) } else { Ok(Doc::Sheets(v)) }
}

// ---------------------------------------------------------------------------------------------
// XML

enum Ev<'a> {
    /// A tag opens: its name and what else is in it.
    Open(&'a str, &'a str),
    Close(&'a str),
    Text(&'a str),
}

/// Go through the tags and text of an XML file, in order. A tag that closes itself opens and closes.
fn each<'a>(s: &'a str, mut f: impl FnMut(Ev<'a>)) {
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        if i > 0 {
            f(Ev::Text(&rest[..i]));
        }
        rest = &rest[i..];
        if rest.starts_with("<!--") {
            let Some(j) = rest.find("-->") else { return };
            rest = &rest[j + 3..];
            continue;
        }
        // (a ">" may stand inside quotes)
        let mut quote = None;
        let Some(j) = rest.bytes().position(|c| match (quote, c) {
            (None, b'>') => true,
            (None, b'"' | b'\'') => {
                quote = Some(c);
                false
            }
            (Some(q), c) if q == c => {
                quote = None;
                false
            }
            _ => false,
        }) else {
            return;
        };
        let tag = &rest[1..j];
        rest = &rest[j + 1..];
        if let Some(n) = tag.strip_prefix('/') {
            f(Ev::Close(n.trim()));
        } else if !tag.starts_with(['?', '!']) {
            let shut = tag.ends_with('/');
            let tag = tag.trim_end_matches('/');
            let (n, a) = tag.split_once(|c: char| c.is_whitespace()).unwrap_or((tag, ""));
            f(Ev::Open(n, a));
            if shut {
                f(Ev::Close(n));
            }
        }
    }
}

/// What an attribute is set to.
fn attr(a: &str, name: &str) -> Option<String> {
    let mut from = 0;
    while let Some(i) = a[from..].find(name) {
        let i = i + from;
        let after = &a[i + name.len()..];
        let whole = i == 0 || a[..i].ends_with(|c: char| c.is_whitespace());
        if let (true, Some(v)) = (whole, after.trim_start().strip_prefix('=')) {
            let v = v.trim_start();
            let q = v.chars().next()?;
            return v[1..].split_once(q).map(|(v, _)| crate::filewords::entities(v));
        }
        from = i + name.len();
    }
    None
}

type Zip<'a> = zip::ZipArchive<std::io::Cursor<&'a [u8]>>;

fn part(z: &mut Zip, name: &str) -> Option<Vec<u8>> {
    let mut b = Vec::new();
    z.by_name(name).ok()?.take(PART).read_to_end(&mut b).ok()?;
    Some(b)
}

fn part_text(z: &mut Zip, name: &str) -> String {
    part(z, name).map(|b| String::from_utf8_lossy(&b).into_owned()).unwrap_or_default()
}

/// Puts paragraphs, and tables with paragraphs in them, in order as they are read.
#[derive(Default)]
struct Build {
    out: Vec<Block>,
    /// Tables being read, the innermost last: their rows so far.
    tables: Vec<Vec<Vec<Vec<Para>>>>,
    pictures: usize,
}

impl Build {
    fn para(&mut self, p: Para) {
        match self.tables.last_mut() {
            Some(t) => {
                if t.is_empty() {
                    t.push(Vec::new());
                }
                let row = t.last_mut().expect("a row");
                if row.is_empty() {
                    row.push(Vec::new());
                }
                row.last_mut().expect("a cell").push(p);
            }
            None => self.out.push(Block::Para(p)),
        }
    }

    fn row(&mut self) {
        if let Some(t) = self.tables.last_mut() {
            t.push(Vec::new());
        }
    }

    fn cell(&mut self) {
        if let Some(r) = self.tables.last_mut().and_then(|t| t.last_mut()) {
            r.push(Vec::new());
        }
    }

    fn table_done(&mut self) {
        let Some(t) = self.tables.pop() else { return };
        if self.tables.is_empty() {
            if !t.is_empty() {
                self.out.push(Block::Table(t));
            }
        } else {
            // a table inside a table: its words go in the cell it is in
            t.into_iter().flatten().flatten().for_each(|p| self.para(p));
        }
    }

    fn picture(&mut self, b: Option<Vec<u8>>) {
        if let Some(b) = b.filter(|_| self.pictures < MOST_PICTURES) {
            // (drawings made of lines, EMF and WMF, cannot be shown)
            if image::guess_format(&b).is_ok() {
                self.pictures += 1;
                self.out.push(Block::Picture(Arc::new(b)));
            }
        }
    }
}

/// Add words to a paragraph: to the run before when it looks the same.
fn push(p: &mut Para, t: &str, like: &Run) {
    if t.is_empty() {
        return;
    }
    if let Some(r) = p.runs.last_mut() {
        if (r.bold, r.italic, r.under, r.strike) == (like.bold, like.italic, like.under, like.strike) {
            r.text.push_str(t);
            return;
        }
    }
    p.runs.push(Run { text: t.to_string(), ..like.clone() });
}

fn heading(name: &str) -> u8 {
    let n = name.to_lowercase().replace(' ', "");
    match n.as_str() {
        "title" => 1,
        "subtitle" => 3,
        _ => n.strip_prefix("heading").and_then(|d| d.parse::<u8>().ok()).map_or(0, |d| d.clamp(1, 6)),
    }
}

// ---------------------------------------------------------------------------------------------
// Word (.docx)

fn docx(z: &mut Zip) -> Vec<Block> {
    // pictures are named by number
    let mut rels: HashMap<String, String> = HashMap::new();
    each(&part_text(z, "word/_rels/document.xml.rels"), |e| {
        if let Ev::Open("Relationship", a) = e {
            if let (Some(i), Some(t)) = (attr(a, "Id"), attr(a, "Target")) {
                rels.insert(i, t);
            }
        }
    });
    // which styles are headings, and which are bold or italic
    #[derive(Default, Clone)]
    struct Style {
        level: u8,
        like: Run,
        align: u8,
        based: String,
        num: Option<(String, usize)>,
    }
    let mut styles: HashMap<String, Style> = HashMap::new();
    let mut now = String::new();
    each(&part_text(z, "word/styles.xml"), |e| match e {
        Ev::Open("w:style", a) => {
            now = attr(a, "w:styleId").unwrap_or_default();
            styles.insert(now.clone(), Style::default());
        }
        Ev::Close("w:style") => now.clear(),
        Ev::Open(n, a) => {
            if let Some(s) = styles.get_mut(&now) {
                match n {
                    "w:name" => s.level = heading(&attr(a, "w:val").unwrap_or_default()),
                    "w:basedOn" => s.based = attr(a, "w:val").unwrap_or_default(),
                    "w:jc" => s.align = side(a),
                    "w:numId" => s.num = attr(a, "w:val").map(|n| (n, 0)),
                    _ => toggles(&mut s.like, n, a),
                }
            }
        }
        _ => {}
    });
    let style = |id: &str| -> Style {
        let mut s = styles.get(id).cloned().unwrap_or_default();
        let mut up = s.based.clone();
        for _ in 0..6 {
            let Some(b) = styles.get(&up) else { break };
            if s.level == 0 {
                s.level = b.level;
            }
            if s.align == 0 {
                s.align = b.align;
            }
            s.num = s.num.or(b.num.clone());
            s.like.bold |= b.like.bold;
            s.like.italic |= b.like.italic;
            up = b.based.clone();
        }
        s
    };
    // lists: the number of each leads to how its items are marked
    let mut marks: HashMap<String, Vec<(String, i32)>> = HashMap::new();
    let mut nums: HashMap<String, String> = HashMap::new();
    let (mut abs, mut num) = (String::new(), String::new());
    each(&part_text(z, "word/numbering.xml"), |e| {
        if let Ev::Open(n, a) = e {
            let v = || attr(a, "w:val").unwrap_or_default();
            match n {
                "w:abstractNum" => {
                    abs = attr(a, "w:abstractNumId").unwrap_or_default();
                    marks.insert(abs.clone(), Vec::new());
                }
                "w:lvl" => {
                    if let Some(m) = marks.get_mut(&abs) {
                        m.push(("bullet".into(), 1));
                    }
                }
                "w:numFmt" | "w:start" => {
                    if let Some(l) = marks.get_mut(&abs).and_then(|m| m.last_mut()) {
                        if n == "w:start" { l.1 = v().parse().unwrap_or(1) } else { l.0 = v() }
                    }
                }
                "w:num" => {
                    abs.clear();
                    num = attr(a, "w:numId").unwrap_or_default();
                }
                "w:abstractNumId" => {
                    nums.insert(num.clone(), v());
                }
                _ => {}
            }
        }
    });
    let mut counts: HashMap<String, Vec<i32>> = HashMap::new();
    let mut mark = |id: &str, deep: usize| -> Option<String> {
        let a = nums.get(id)?;
        let lv = marks.get(a)?;
        let (fmt, start) = lv.get(deep)?;
        if fmt == "bullet" {
            return Some("•".into());
        }
        if fmt == "none" {
            return None;
        }
        let c = counts.entry(a.clone()).or_default();
        c.truncate(deep + 1);
        if c.len() <= deep {
            while c.len() < deep {
                c.push(1);
            }
            c.push(*start);
        } else {
            c[deep] += 1;
        }
        Some(format!("{}.", numeral(c[deep], fmt)))
    };

    let mut b = Build::default();
    for (i, name) in ["word/document.xml", "word/footnotes.xml", "word/endnotes.xml"].iter().enumerate() {
        let x = part_text(z, name);
        let mut inner = Build::default();
        // paragraphs being read: a text box has its own inside another
        let mut paras: Vec<(Para, Run, Option<(String, usize)>)> = Vec::new();
        let mut like = Run::default();
        let (mut in_run, mut in_text, mut skip, mut in_note) = (false, false, 0u32, false);
        each(&x, |e| match e {
            // the same thing again, for older programs
            Ev::Open("mc:Fallback", _) => skip += 1,
            Ev::Close("mc:Fallback") => skip = skip.saturating_sub(1),
            _ if skip > 0 => {}
            // the lines above the footnotes
            Ev::Open("w:footnote" | "w:endnote", a) => in_note = attr(a, "w:type").is_none_or(|t| t == "normal"),
            Ev::Open("w:tbl", _) => inner.tables.push(Vec::new()),
            Ev::Close("w:tbl") => inner.table_done(),
            Ev::Open("w:tr", _) => inner.row(),
            Ev::Open("w:tc", _) => inner.cell(),
            Ev::Open("w:p", _) => paras.push(Default::default()),
            Ev::Close("w:p") => {
                if let Some((mut p, _, n)) = paras.pop() {
                    if let Some((id, deep)) = n.filter(|n| n.0 != "0") {
                        p.mark = mark(&id, deep).unwrap_or_default();
                        p.indent = p.indent.max(1 + deep.min(8) as u8);
                    }
                    if i == 0 || (in_note && !p.runs.is_empty()) {
                        inner.para(p);
                    }
                }
            }
            Ev::Open("w:r", _) => {
                in_run = true;
                like = paras.last().map(|p| p.1.clone()).unwrap_or_default();
            }
            Ev::Close("w:r") => in_run = false,
            Ev::Open("w:t", _) => in_text = true,
            Ev::Close("w:t") => in_text = false,
            Ev::Text(t) if in_text => {
                if let Some(p) = paras.last_mut() {
                    push(&mut p.0, &crate::filewords::entities(t), &like);
                }
            }
            Ev::Open(n, a) => {
                let Some((p, base, num)) = paras.last_mut() else { return };
                match n {
                    "w:pStyle" => {
                        let s = style(&attr(a, "w:val").unwrap_or_default());
                        (p.level, p.align, *base, *num) = (s.level, s.align, s.like, s.num);
                    }
                    "w:jc" => p.align = side(a),
                    "w:ind" => {
                        let t: i32 = attr(a, "w:left").or_else(|| attr(a, "w:start")).and_then(|v| v.parse().ok()).unwrap_or(0);
                        p.indent = (t / 720).clamp(0, 8) as u8;
                    }
                    "w:ilvl" => *num = Some((num.take().map(|n| n.0).unwrap_or_default(), attr(a, "w:val").and_then(|v| v.parse().ok()).unwrap_or(0))),
                    "w:numId" => *num = Some((attr(a, "w:val").unwrap_or_default(), num.take().map_or(0, |n| n.1))),
                    "w:tab" if in_run => push(p, "\t", &like),
                    "w:noBreakHyphen" => push(p, "-", &like),
                    "w:br" if attr(a, "w:type").as_deref() == Some("page") => {
                        if inner.tables.is_empty() {
                            inner.out.push(Block::Rule);
                        }
                    }
                    "w:br" | "w:cr" => push(p, "\n", &like),
                    "a:blip" | "v:imagedata" => {
                        if let Some(t) = attr(a, "r:embed").or_else(|| attr(a, "r:id")).and_then(|r| rels.get(&r)) {
                            let t = t.strip_prefix('/').map_or_else(|| format!("word/{t}"), str::to_string);
                            inner.picture(part(z, &t));
                        }
                    }
                    _ if in_run => toggles(&mut like, n, a),
                    _ => {}
                }
            }
            _ => {}
        });
        if !inner.out.is_empty() {
            if i > 0 {
                b.out.push(Block::Rule);
            }
            b.out.append(&mut inner.out);
        }
    }
    b.out
}

fn side(a: &str) -> u8 {
    match attr(a, "w:val").as_deref() {
        Some("center") => 1,
        Some("right" | "end") => 2,
        _ => 0,
    }
}

fn toggles(r: &mut Run, n: &str, a: &str) {
    let on = !matches!(attr(a, "w:val").as_deref(), Some("0" | "false" | "none" | "off"));
    match n {
        "w:b" => r.bold = on,
        "w:i" => r.italic = on,
        "w:u" => r.under = on,
        "w:strike" => r.strike = on,
        _ => {}
    }
}

fn numeral(n: i32, fmt: &str) -> String {
    let n = n.max(1);
    let s = match fmt {
        "lowerLetter" | "upperLetter" => ((b'a' + ((n - 1) % 26) as u8) as char).to_string().repeat(((n - 1) / 26 + 1).min(5) as usize),
        "lowerRoman" | "upperRoman" => {
            let mut n = n.min(3999);
            let mut s = String::new();
            for (v, l) in [(1000, "m"), (900, "cm"), (500, "d"), (400, "cd"), (100, "c"), (90, "xc"), (50, "l"), (40, "xl"), (10, "x"), (9, "ix"), (5, "v"), (4, "iv"), (1, "i")] {
                while n >= v {
                    s.push_str(l);
                    n -= v;
                }
            }
            s
        }
        _ => return n.to_string(),
    };
    if fmt.starts_with("upper") { s.to_uppercase() } else { s }
}

// ---------------------------------------------------------------------------------------------
// OpenDocument (.odt)

fn odt(z: &mut Zip) -> Vec<Block> {
    let mut styles: HashMap<String, (Run, u8)> = HashMap::new();
    let x = part_text(z, "content.xml");
    for s in [part_text(z, "styles.xml"), x.clone()] {
        let mut now = String::new();
        each(&s, |e| match e {
            Ev::Open("style:style", a) => {
                now = attr(a, "style:name").unwrap_or_default();
                let up = attr(a, "style:parent-style-name").and_then(|p| styles.get(&p).cloned()).unwrap_or_default();
                styles.insert(now.clone(), up);
            }
            Ev::Close("style:style") => now.clear(),
            Ev::Open("style:text-properties", a) => {
                if let Some((r, _)) = styles.get_mut(&now) {
                    let set = |n: &str, off: &str, old: bool| attr(a, n).map_or(old, |v| v != off);
                    r.bold = set("fo:font-weight", "normal", r.bold);
                    r.italic = set("fo:font-style", "normal", r.italic);
                    r.under = set("style:text-underline-style", "none", r.under);
                    r.strike = set("style:text-line-through-style", "none", r.strike);
                }
            }
            Ev::Open("style:paragraph-properties", a) => {
                if let (Some(s), Some(v)) = (styles.get_mut(&now), attr(a, "fo:text-align")) {
                    s.1 = match v.as_str() {
                        "center" => 1,
                        "end" | "right" => 2,
                        _ => 0,
                    };
                }
            }
            _ => {}
        });
    }
    let mut b = Build::default();
    let mut paras: Vec<Para> = Vec::new();
    let mut likes: Vec<Run> = Vec::new();
    let (mut lists, mut first, mut skip) = (0u8, false, 0u32);
    each(&x, |e| match e {
        Ev::Open("office:annotation" | "text:tracked-changes", _) => skip += 1,
        Ev::Close("office:annotation" | "text:tracked-changes") => skip = skip.saturating_sub(1),
        _ if skip > 0 => {}
        Ev::Open("table:table", _) => b.tables.push(Vec::new()),
        Ev::Close("table:table") => b.table_done(),
        Ev::Open("table:table-row", _) => b.row(),
        Ev::Open("table:table-cell", _) => b.cell(),
        Ev::Open("text:list", _) => lists += 1,
        Ev::Close("text:list") => lists = lists.saturating_sub(1),
        Ev::Open("text:list-item", _) => first = true,
        Ev::Open(n @ ("text:p" | "text:h"), a) => {
            let (like, align) = attr(a, "text:style-name").and_then(|s| styles.get(&s).cloned()).unwrap_or_default();
            let level = if n == "text:h" { attr(a, "text:outline-level").and_then(|l| l.parse().ok()).unwrap_or(1u8).clamp(1, 6) } else { 0 };
            let mark = if lists > 0 && std::mem::take(&mut first) { "•".to_string() } else { String::new() };
            paras.push(Para { level, align, indent: lists.min(8), mark, ..Default::default() });
            likes.push(like);
        }
        Ev::Close("text:p" | "text:h") => {
            likes.pop();
            if let Some(p) = paras.pop() {
                b.para(p);
            }
        }
        Ev::Open("text:span", a) => {
            let mut r = likes.last().cloned().unwrap_or_default();
            if let Some((s, _)) = attr(a, "text:style-name").and_then(|s| styles.get(&s)) {
                r = Run { bold: r.bold || s.bold, italic: r.italic || s.italic, under: r.under || s.under, strike: r.strike || s.strike, ..r };
            }
            likes.push(r);
        }
        Ev::Close("text:span") => {
            likes.pop();
        }
        Ev::Open("draw:image", a) => {
            if let Some(t) = attr(a, "xlink:href") {
                b.picture(part(z, t.trim_start_matches("./")));
            }
        }
        e => {
            let t = match e {
                Ev::Text(t) => crate::filewords::entities(&t.replace(['\n', '\r'], " ")),
                Ev::Open("text:s", a) => " ".repeat(attr(a, "text:c").and_then(|c| c.parse().ok()).unwrap_or(1usize).min(200)),
                Ev::Open("text:tab", _) => "\t".into(),
                Ev::Open("text:line-break", _) => "\n".into(),
                _ => return,
            };
            if let (Some(p), Some(l)) = (paras.last_mut(), likes.last()) {
                push(p, &t, l);
            }
        }
    });
    b.out
}

// ---------------------------------------------------------------------------------------------
// RTF

pub(crate) fn rtf(b: &[u8]) -> Vec<Block> {
    #[derive(Clone)]
    struct State {
        skip: bool,
        /// How many stand-in letters follow a letter given by number.
        uc: usize,
        like: Run,
        size: i32,
    }
    let mut groups = vec![State { skip: false, uc: 1, like: Run::default(), size: 24 }];
    let mut out: Vec<Block> = Vec::new();
    let mut p = Para::default();
    let mut biggest = 0;
    let mut stand_in = 0usize;
    let mut done = |p: &mut Para, biggest: &mut i32| {
        let mut q = std::mem::take(p);
        p.align = q.align;
        // large letters make a heading
        if *biggest >= 32 && q.runs.iter().map(|r| r.text.len()).sum::<usize>() < 200 {
            q.level = if *biggest >= 44 { 1 } else { 2 };
        }
        *biggest = 0;
        out.push(Block::Para(q));
    };
    let mut i = 0;
    while i < b.len() {
        let g = groups.last_mut().expect("never empty");
        let mut say = |p: &mut Para, t: &str, g: &State| {
            if !g.skip {
                push(p, t, &g.like);
                biggest = biggest.max(g.size);
            }
        };
        match b[i] {
            b'{' => {
                let g = g.clone();
                groups.push(g);
            }
            b'}' => {
                if groups.len() > 1 {
                    groups.pop();
                }
            }
            b'\\' if i + 1 < b.len() => {
                i += 1;
                if b[i].is_ascii_alphabetic() {
                    let s = i;
                    while i < b.len() && b[i].is_ascii_alphabetic() {
                        i += 1;
                    }
                    let word = std::str::from_utf8(&b[s..i]).unwrap_or("");
                    let n = i;
                    if i < b.len() && b[i] == b'-' {
                        i += 1;
                    }
                    while i < b.len() && b[i].is_ascii_digit() {
                        i += 1;
                    }
                    let num: Option<i32> = std::str::from_utf8(&b[n..i]).ok().and_then(|s| s.parse().ok());
                    if i < b.len() && b[i] == b' ' {
                        i += 1;
                    }
                    let on = num != Some(0);
                    match word {
                        "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" | "listtable" | "listoverridetable" | "themedata" | "datastore" | "generator" | "object" | "header" | "footer" | "headerf" | "footerf" | "headerl" | "headerr" | "footerl" | "footerr" | "fldinst" => g.skip = true,
                        "bin" => i += num.unwrap_or(0).max(0) as usize,
                        "uc" => g.uc = num.unwrap_or(1).max(0) as usize,
                        "b" => g.like.bold = on,
                        "i" => g.like.italic = on,
                        "ul" => g.like.under = on,
                        "ulnone" => g.like.under = false,
                        "strike" => g.like.strike = on,
                        "fs" => g.size = num.unwrap_or(24),
                        "plain" => (g.like, g.size) = (Run::default(), 24),
                        _ if g.skip => {}
                        "par" | "row" | "sect" => done(&mut p, &mut biggest),
                        "page" => done(&mut p, &mut biggest),
                        "pard" => p.align = 0,
                        "qc" => p.align = 1,
                        "qr" => p.align = 2,
                        "ql" | "qj" => p.align = 0,
                        "line" => say(&mut p, "\n", g),
                        "tab" | "cell" => say(&mut p, "\t", g),
                        "emdash" => say(&mut p, "—", g),
                        "endash" => say(&mut p, "–", g),
                        "bullet" => say(&mut p, "•", g),
                        "lquote" => say(&mut p, "‘", g),
                        "rquote" => say(&mut p, "’", g),
                        "ldblquote" => say(&mut p, "“", g),
                        "rdblquote" => say(&mut p, "”", g),
                        "u" => {
                            if let Some(c) = num.and_then(|n| char::from_u32(if n < 0 { n + 65536 } else { n } as u32)) {
                                say(&mut p, c.encode_utf8(&mut [0; 4]), g);
                            }
                            stand_in = g.uc;
                        }
                        _ => {}
                    }
                    continue;
                }
                match b[i] {
                    b'\'' if i + 2 < b.len() => {
                        let c = std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok());
                        i += 2;
                        if stand_in > 0 {
                            stand_in -= 1;
                        } else if let Some(c) = c {
                            say(&mut p, cp1252(c).encode_utf8(&mut [0; 4]), g);
                        }
                    }
                    b'*' => g.skip = true,
                    b'~' => say(&mut p, "\u{a0}", g),
                    b'_' => say(&mut p, "-", g),
                    // (Mac programs end a paragraph with a backslash and a new line)
                    b'\n' | b'\r' if !g.skip => done(&mut p, &mut biggest),
                    c @ (b'\\' | b'{' | b'}') => say(&mut p, (c as char).encode_utf8(&mut [0; 4]), g),
                    _ => {}
                }
            }
            b'\r' | b'\n' => {}
            c => {
                if stand_in > 0 {
                    stand_in -= 1;
                } else {
                    say(&mut p, cp1252(c).encode_utf8(&mut [0; 4]), g);
                }
            }
        }
        i += 1;
    }
    if !p.runs.is_empty() {
        done(&mut p, &mut biggest);
    }
    out
}

// ---------------------------------------------------------------------------------------------
// The older Word (.doc, 1997 to 2003)

fn old_word(b: &[u8]) -> Result<Vec<Block>, String> {
    let none = || crate::i18n::tr("Nothing that can be shown here was found in this file.").to_string();
    let mut f = cfb::CompoundFile::open(std::io::Cursor::new(b)).map_err(|_| none())?;
    let mut stream = |n: &str| {
        let mut v = Vec::new();
        f.open_stream(n).ok()?.take(PART).read_to_end(&mut v).ok()?;
        Some(v)
    };
    let w = stream("/WordDocument").ok_or_else(none)?;
    let u32_at = |b: &[u8], i: usize| b.get(i..i + 4).map(|c| u32::from_le_bytes([c[0], c[1], c[2], c[3]]));
    let flags = w.get(0x0A..0x0C).map(|c| u16::from_le_bytes([c[0], c[1]])).ok_or_else(none)?;
    if w[..2] != [0xEC, 0xA5] {
        return Err(none());
    }
    if flags & 0x100 != 0 {
        return Err(crate::i18n::tr("This document is protected with a password, so it can only be opened in its own program.").into());
    }
    let table = stream(if flags & 0x200 != 0 { "/1Table" } else { "/0Table" }).ok_or_else(none)?;
    let main = u32_at(&w, 0x4C).ok_or_else(none)? as usize;
    let (at, len) = (u32_at(&w, 0x1A2).ok_or_else(none)? as usize, u32_at(&w, 0x1A6).ok_or_else(none)? as usize);
    let clx = table.get(at..at.saturating_add(len)).ok_or_else(none)?;
    // past the changes made in a hurry, to the list of where each piece of text is
    let mut i = 0;
    while clx.get(i) == Some(&1) {
        let n = clx.get(i + 1..i + 3).map(|c| u16::from_le_bytes([c[0], c[1]])).ok_or_else(none)?;
        i += 3 + n as usize;
    }
    if clx.get(i) != Some(&2) {
        return Err(none());
    }
    let plc = clx.get(i + 5..).ok_or_else(none)?;
    let plc = &plc[..plc.len().min(u32_at(clx, i + 1).unwrap_or(0) as usize)];
    let n = plc.len().saturating_sub(4) / 12;
    let mut text = String::new();
    let mut so_far = 0usize;
    for k in 0..n {
        let (Some(a), Some(z), Some(fc)) = (u32_at(plc, k * 4), u32_at(plc, k * 4 + 4), u32_at(plc, (n + 1) * 4 + k * 8 + 2)) else { break };
        let count = (z.saturating_sub(a) as usize).min(main.saturating_sub(so_far));
        so_far += count;
        if fc & 0x4000_0000 != 0 {
            let s = (fc & 0x3FFF_FFFF) as usize / 2;
            text.extend(w.get(s..s + count).unwrap_or_default().iter().map(|c| cp1252(*c)));
        } else {
            let s = fc as usize;
            let v: Vec<u16> = w.get(s..s + count * 2).unwrap_or_default().chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
            text.push_str(&String::from_utf16_lossy(&v));
        }
    }
    // fields (page numbers, links) are written twice: what they are, and what they say
    let mut out = Vec::new();
    let mut line = String::new();
    let mut fields: Vec<bool> = Vec::new();
    for c in text.chars() {
        match c {
            '\u{13}' => fields.push(true),
            '\u{14}' => {
                if let Some(f) = fields.last_mut() {
                    *f = false;
                }
            }
            '\u{15}' => {
                fields.pop();
            }
            _ if fields.iter().any(|f| *f) => {}
            '\r' => out.push(plain(&std::mem::take(&mut line))),
            '\u{7}' => {
                // the end of a cell; two together end the row
                if line.ends_with('\t') || line.is_empty() {
                    out.push(plain(line.trim_end_matches('\t')));
                    line.clear();
                } else {
                    line.push('\t');
                }
            }
            '\u{b}' => line.push('\n'),
            '\u{c}' => {
                out.push(plain(&std::mem::take(&mut line)));
                out.push(Block::Rule);
            }
            '\u{1e}' => line.push('-'),
            c if c < ' ' && c != '\t' => {}
            c => line.push(c),
        }
    }
    if !line.is_empty() {
        out.push(plain(&line));
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------
// Pages, Numbers and Keynote

/// Apple's own squeezing ("Snappy"), without the checks the usual kind has.
fn unsnap(b: &[u8], out: &mut Vec<u8>) -> Option<()> {
    let (size, mut i) = varint(b, 0)?;
    let base = out.len();
    if size > PART || out.len() as u64 + size > 4 * PART {
        return None;
    }
    while i < b.len() {
        let t = b[i] as usize;
        i += 1;
        if t & 3 == 0 {
            let mut n = t >> 2;
            if n >= 60 {
                let k = n - 59;
                n = b.get(i..i + k)?.iter().rev().fold(0, |a, c| a << 8 | *c as usize);
                i += k;
            }
            out.extend_from_slice(b.get(i..i.checked_add(n + 1)?)?);
            i += n + 1;
            continue;
        }
        let (n, back) = match t & 3 {
            1 => ((t >> 2 & 7) + 4, (t >> 5) << 8 | *b.get(i)? as usize),
            2 => ((t >> 2) + 1, u16::from_le_bytes([*b.get(i)?, *b.get(i + 1)?]) as usize),
            _ => ((t >> 2) + 1, u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as usize),
        };
        i += [0, 1, 2, 4][t & 3];
        if back == 0 || back > out.len() - base || (out.len() - base) as u64 > size {
            return None;
        }
        for _ in 0..n {
            out.push(out[out.len() - back]);
        }
    }
    Some(())
}

fn varint(b: &[u8], mut i: usize) -> Option<(u64, usize)> {
    let mut v = 0u64;
    for k in 0..10 {
        let c = *b.get(i)?;
        i += 1;
        v |= ((c & 127) as u64) << (7 * k);
        if c < 128 {
            return Some((v, i));
        }
    }
    None
}

/// The fields of one of Apple's records: number, and either a number or bytes.
fn fields(b: &[u8]) -> Vec<(u64, u64, &[u8])> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let Some((key, j)) = varint(b, i) else { break };
        i = j;
        match key & 7 {
            0 => {
                let Some((v, j)) = varint(b, i) else { break };
                i = j;
                out.push((key >> 3, v, &b[0..0]));
            }
            2 => {
                let Some((n, j)) = varint(b, i) else { break };
                let Some(s) = usize::try_from(n).ok().and_then(|n| b.get(j..j.checked_add(n)?)) else { break };
                i = j + s.len();
                out.push((key >> 3, 0, s));
            }
            1 => i += 8,
            5 => i += 4,
            _ => break,
        }
    }
    out
}

/// The stories in one part of the file: what kind each is (0 the main text, 2 a footnote, 3 a text
/// box), and its words.
fn stories(b: &[u8], out: &mut Vec<(u64, String)>) -> Option<()> {
    let mut flat = Vec::new();
    let mut i = 0;
    while i + 4 <= b.len() {
        let n = u32::from_le_bytes([b[i + 1], b[i + 2], b[i + 3], 0]) as usize;
        unsnap(b.get(i + 4..i + 4 + n)?, &mut flat)?;
        i += 4 + n;
    }
    let mut i = 0;
    while i < flat.len() {
        let (n, j) = varint(&flat, i)?;
        let info = flat.get(j..j.checked_add(n as usize)?)?;
        i = j + n as usize;
        for (f, _, m) in fields(info) {
            if f != 2 {
                continue;
            }
            let m = fields(m);
            let num = |k: u64| m.iter().find(|f| f.0 == k).map_or(0, |f| f.1);
            let data = flat.get(i..i.checked_add(num(3) as usize)?)?;
            i += data.len();
            match num(1) {
                // TSWP.StorageArchive
                2001 | 2005 => {
                    let d = fields(data);
                    let t: String = d.iter().filter(|f| f.0 == 3).map(|f| String::from_utf8_lossy(f.2)).collect();
                    if !t.trim().is_empty() {
                        out.push((d.iter().find(|f| f.0 == 1).map_or(0, |f| f.1), t));
                    }
                }
                // the words in the cells of a table
                6005 | 6201 | 6011 => {
                    for (k, _, e) in fields(data) {
                        if k == 3 {
                            if let Some(s) = fields(e).iter().find(|f| f.0 == 3).filter(|f| !f.2.is_empty()) {
                                out.push((5, String::from_utf8_lossy(s.2).into_owned()));
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    Some(())
}

fn iwork(b: &[u8]) -> Option<Doc> {
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(b)).ok()?;
    let names: Vec<String> = z.file_names().flatten().map(|n| n.to_string()).collect();
    // a whole PDF of the document is the best there is
    if let Some(n) = names.iter().find(|n| n.to_lowercase().ends_with("quicklook/preview.pdf")) {
        if let Some(p) = part(&mut z, n) {
            return Some(Doc::Pdf(p));
        }
    }
    let mut found: Vec<(u64, String)> = Vec::new();
    // the parts are inside a zip of their own in some versions
    if let Some(n) = names.iter().find(|n| n.ends_with("Index.zip")) {
        let inner = part(&mut z, n)?;
        let mut y = zip::ZipArchive::new(std::io::Cursor::new(&inner[..])).ok()?;
        all_stories(&mut y, &mut found);
    }
    all_stories(&mut z, &mut found);
    // Pages '09 and before kept plain XML
    if found.is_empty() {
        if let Some(n) = names.iter().find(|n| matches!(n.as_str(), "index.xml" | "index.apxl")) {
            let (x, mut t, mut on) = (part_text(&mut z, n), String::new(), 0);
            each(&x, |e| match e {
                Ev::Open("sf:p", _) => on += 1,
                Ev::Close("sf:p") => {
                    on -= 1;
                    t.push('\n');
                }
                Ev::Open("sf:tab", _) if on > 0 => t.push('\t'),
                Ev::Open("sf:lnbr", _) if on > 0 => t.push('\n'),
                Ev::Text(s) if on > 0 => t.push_str(&crate::filewords::entities(s)),
                _ => {}
            });
            found.push((0, t));
        }
    }
    let mut out = Vec::new();
    // a picture of the first page, as it looks
    let mut first = ["preview.jpg", "Thumbnail.jpg", "preview-web.jpg"].iter().filter_map(|n| names.iter().find(|m| m.ends_with(n)));
    let mut b = Build::default();
    if let Some(n) = first.next() {
        b.picture(part(&mut z, n));
    }
    out.append(&mut b.out);
    let mut said = HashSet::new();
    for kinds in [&[0u64][..], &[3], &[5], &[2], &[4, 6]] {
        let mut any = false;
        for (_, t) in found.iter().filter(|s| kinds.contains(&s.0)) {
            if !said.insert(t.clone()) {
                continue;
            }
            if !any && !out.is_empty() {
                out.push(Block::Rule);
            }
            any = true;
            // (line ends of its own, and marks where pictures and page breaks stand)
            let t: String = t.replace(['\u{2028}', '\u{2029}', '\r'], "\n").chars().filter(|c| *c >= ' ' && *c != '\u{fffc}' || matches!(c, '\n' | '\t')).collect();
            out.extend(lines(t.trim_end()));
        }
    }
    // the photos in it, the full ones and not their small copies
    let mut pics: Vec<&String> = names.iter().filter(|n| n.contains("Data/") && is_picture(n) && !n.contains("-small")).collect();
    pics.sort();
    if !pics.is_empty() {
        let mut b = Build::default();
        pics.iter().take(60).for_each(|n| b.picture(part(&mut z, n)));
        if !b.out.is_empty() {
            out.push(Block::Rule);
            out.append(&mut b.out);
        }
    }
    (!out.is_empty()).then_some(Doc::Text(out))
}

fn all_stories(z: &mut Zip, out: &mut Vec<(u64, String)>) {
    let mut names: Vec<String> = z.file_names().flatten().filter(|n| n.ends_with(".iwa")).map(|n| n.to_string()).collect();
    // the document itself first; its templates say things nobody wrote
    names.retain(|n| !n.contains("MasterSlide") && !n.contains("TemplateSlide") && !n.contains("Stylesheet"));
    names.sort_by_key(|n| (!n.contains("Document.iwa"), n.clone()));
    for n in names {
        if let Some(b) = part(z, &n) {
            stories(&b, out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zipped(parts: &[(&str, &[u8])]) -> Vec<u8> {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
        for (n, b) in parts {
            z.start_file(*n, zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b).unwrap();
        }
        z.finish().unwrap().into_inner()
    }

    fn texts(v: &[Block]) -> Vec<String> {
        v.iter().map(|b| match b {
            Block::Para(p) => format!("{}{}{}", "#".repeat(p.level as usize), p.mark, p.runs.iter().map(|r| if r.bold { format!("*{}*", r.text) } else { r.text.clone() }).collect::<String>()),
            Block::Table(t) => format!("table {}x{}", t.len(), t[0].len()),
            Block::Picture(_) => "picture".into(),
            Block::Rule => "-".into(),
        }).collect()
    }

    fn word(body: &str) -> Vec<String> {
        let doc = format!("<w:document><w:body>{body}</w:body></w:document>");
        let b = zipped(&[
            ("word/document.xml", doc.as_bytes()),
            ("word/styles.xml", br#"<w:styles><w:style w:type="paragraph" w:styleId="H1"><w:name w:val="heading 1"/></w:style></w:styles>"#),
            ("word/numbering.xml", br#"<w:numbering><w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:start w:val="1"/><w:numFmt w:val="decimal"/></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num></w:numbering>"#),
        ]);
        let mut z = zip::ZipArchive::new(std::io::Cursor::new(&b[..])).unwrap();
        texts(&docx(&mut z))
    }

    #[test]
    fn tabs_become_columns() {
        let t = |s: &str| texts(&columns(lines(s)));
        // the census: an empty column where there is nothing to say, and a tab at the end
        assert_eq!(t("Name\tStatus\tSex\tAge\nElizabeth McIntosh\tW\tF\t41\t\nMary\t\tF\t12\n\nSource\n"), ["table 3x4", "", "Source", ""]);
        let Block::Table(r) = &columns(lines("a\tb\tc\nd\t\tf"))[0] else { panic!() };
        assert!(r[1][1][0].runs.is_empty() && r[1][2][0].runs[0].text == "f");
        // these are not columns
        assert_eq!(t("\tOnce upon a time\n\tthere was"), ["\tOnce upon a time", "\tthere was"]);
        assert_eq!(t("one\ttwo"), ["one\ttwo"]);
        assert_eq!(t("a\tb\nc\t\t\td\ne\t\tf").len(), 3);
        // and the rest of the line keeps its looks
        let v = vec![Block::Para(Para { runs: vec![Run { text: "Na".into(), bold: true, ..Default::default() }, Run { text: "me\tAge".into(), ..Default::default() }], ..Default::default() }); 2];
        let Block::Table(r) = &columns(v)[0] else { panic!() };
        assert_eq!((r[0][0][0].runs.len(), r[0][0][0].runs[0].bold, r[0][1][0].runs[0].text.as_str()), (2, true, "Age"));
    }

    #[test]
    fn word_documents_keep_their_headings_bold_lists_and_tables() {
        assert_eq!(word(r#"<w:p><w:pPr><w:pStyle w:val="H1"/></w:pPr><w:r><w:t>Will</w:t></w:r></w:p><w:p><w:r><w:t xml:space="preserve">I, </w:t></w:r><w:r><w:rPr><w:b/></w:rPr><w:t>John</w:t></w:r><w:r><w:rPr><w:b w:val="0"/></w:rPr><w:t> &amp; heirs</w:t></w:r></w:p>"#), ["#Will", "I, *John* & heirs"]);
        let item = |t: &str| format!(r#"<w:p><w:pPr><w:numPr><w:ilvl w:val="0"/><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:t>{t}</w:t></w:r></w:p>"#);
        assert_eq!(word(&(item("mill") + &item("farm"))), ["1.mill", "2.farm"]);
        assert_eq!(word("<w:tbl><w:tr><w:tc><w:p><w:r><w:t>a</w:t></w:r></w:p></w:tc><w:tc><w:p/></w:tc></w:tr><w:tr><w:tc><w:p/></w:tc><w:tc><w:p/></w:tc></w:tr></w:tbl>"), ["table 2x2"]);
        // words taken out by an editor are not shown, nor those kept twice for older programs
        assert_eq!(word("<w:p><w:del><w:r><w:delText>no</w:delText></w:r></w:del><w:r><mc:AlternateContent><mc:Choice><w:t>yes</w:t></mc:Choice><mc:Fallback><w:t>yes</w:t></mc:Fallback></mc:AlternateContent></w:r></w:p>"), ["yes"]);
        // broken in the middle
        assert_eq!(word("<w:p><w:r><w:t>half"), Vec::<String>::new());
    }

    /// A Pages file as Apple makes them, with one story in it.
    fn pages(t: &str) -> Vec<u8> {
        fn var(mut n: usize, o: &mut Vec<u8>) {
            while n > 127 {
                o.push(n as u8 | 128);
                n >>= 7;
            }
            o.push(n as u8);
        }
        fn bytes(k: u8, b: &[u8], o: &mut Vec<u8>) {
            o.push(k << 3 | 2);
            var(b.len(), o);
            o.extend(b);
        }
        let mut story = vec![8, 0];
        bytes(3, t.as_bytes(), &mut story);
        let mut m = vec![8];
        var(2001, &mut m);
        m.push(24);
        var(story.len(), &mut m);
        let mut info = vec![8, 1];
        bytes(2, &m, &mut info);
        let mut flat = Vec::new();
        var(info.len(), &mut flat);
        flat.extend(info);
        flat.extend(story);
        // squeezed the simplest way: as it is, 60 letters at a time
        let mut s = Vec::new();
        var(flat.len(), &mut s);
        for c in flat.chunks(60) {
            s.push((c.len() as u8 - 1) << 2);
            s.extend(c);
        }
        let mut iwa = vec![0, s.len() as u8, (s.len() >> 8) as u8, (s.len() >> 16) as u8];
        iwa.extend(s);
        zipped(&[("Index/Document.iwa", &iwa)])
    }

    #[test]
    fn the_words_of_a_pages_file_are_read() {
        let long = "Moy Hall, Inverness-shire. ".repeat(20);
        let Some(Doc::Text(v)) = iwork(&pages(&format!("Dear Róisín,\n{long}\u{2028}end\u{fffc}"))) else { panic!() };
        assert_eq!(texts(&v), ["Dear Róisín,".to_string(), long, "end".into()]);
        assert!(iwork(b"not a file").is_none());
        // copies of what went before, one of them longer than what it copies
        let mut o = Vec::new();
        unsnap(&[8, 4, b'a', b'b', 2 | 5 << 2, 2, 0], &mut o).unwrap();
        assert_eq!(o, b"abababab");
        assert!(unsnap(&[8, 2 | 5 << 2, 9, 0], &mut Vec::new()).is_none());
    }

    #[test]
    fn rtf_keeps_its_paragraphs_and_bold() {
        assert_eq!(texts(&rtf(br"{\rtf1\ansi{\fonttbl{\f0 Arial;}}\fs48 Title\par\fs24 My {\b dear} aunt\'92s\line house\par}")), ["#Title", "My *dear* aunt’s\nhouse"]);
    }

    #[test]
    fn text_in_any_letters_and_tables_with_commas() {
        assert_eq!(decode(b"Andr\xe9"), "André");
        assert_eq!(decode("Łódź".as_bytes()), "Łódź");
        assert_eq!(decode(&[0xFF, 0xFE, b'h', 0, b'i', 0]), "hi");
        assert_eq!(csv("a;b\n\"x;\"\"y\"\"\";2"), [["a", "b"], ["x;\"y\"", "2"]]);
        assert_eq!(numeral(14, "upperRoman"), "XIV");
        assert_eq!([day(0), day(-43_405), day(-25_508)], ["1970-01-01", "1851-03-01", "1900-03-01"]);
    }

    /// Every file in a folder: GR_DOCS=/folder cargo test reads_a_folder -- --ignored --nocapture
    #[test]
    #[ignore]
    fn reads_a_folder() {
        let d = std::env::var("GR_DOCS").unwrap();
        let mut v: Vec<_> = std::fs::read_dir(d).unwrap().flatten().map(|e| e.path()).collect();
        v.sort();
        for p in v {
            println!("== {}", p.file_name().unwrap().to_string_lossy());
            match read(&p) {
                Ok(Doc::Text(v)) => println!("{}", texts(&v).join("\n").chars().take(900).collect::<String>()),
                Ok(Doc::Sheets(s)) => s.iter().for_each(|s| println!("[{}] {:?}", s.name, s.rows.iter().take(5).collect::<Vec<_>>())),
                Ok(Doc::Picture(c)) => println!("picture {:?}", c.size),
                Ok(Doc::Pdf(b)) => println!("pdf {}", b.len()),
                Err(e) => println!("NO: {e}"),
            }
        }
    }
}
