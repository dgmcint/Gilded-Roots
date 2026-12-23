//! The DNA tab: autosomal DNA results for people in the tree. Each test holds an ethnicity
//! estimate (regions and percentages, shown as a table, a bar chart and a map) and a list of
//! DNA matches (shared cM, segments, predicted relationship, which side, and a link to the
//! matching person in the tree). Match lists can be imported from the CSV files that testing
//! companies let you download, and ethnicity can be pasted from the company's web page.

use super::*;

/// One DNA test taken by one person.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DnaTest {
    /// The person in the tree who took the test.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person: Option<u32>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub company: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub kit: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub date: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub notes: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub regions: Vec<Region>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub matches: Vec<DnaMatch>,
    /// 0 autosomal, 1 Y-DNA (father's line), 2 mtDNA (mother's line). Older trees have only 0.
    pub kind: u8,
    /// Y-DNA or mtDNA results.
    pub line: LineTest,
}

pub const KINDS: &[&str] = &["Autosomal", "Y-DNA", "mtDNA"];

/// Results of a Y-DNA or mtDNA test, which follow one line: father to father, or mother to mother.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct LineTest {
    /// "R-M269", "R-FGC11134", "H1a1"...
    #[serde(skip_serializing_if = "String::is_empty")]
    pub haplogroup: String,
    /// "Y-37", "Big Y-700", "HVR1", "Full sequence"...
    #[serde(skip_serializing_if = "String::is_empty")]
    pub level: String,
    /// Y-STR markers and their values, in the company's order ("DYS393", "13").
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub markers: Vec<(String, String)>,
    /// mtDNA differences from the reference sequence, as the company lists them.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub mutations: String,
    /// The way down to the person's branch, pasted from the company's haplotree page:
    /// "R-L23 > R-L51 > ... > R-BY63399".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub path: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub matches: Vec<LineMatch>,
}

/// A Y-DNA or mtDNA match.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub struct LineMatch {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Genetic distance: how many steps the two results differ by.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub distance: Option<u32>,
    /// Markers or region compared ("37", "111", "HVR1", "Full sequence").
    #[serde(skip_serializing_if = "String::is_empty")]
    pub compared: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub haplogroup: String,
    /// The match's earliest known ancestor on this line.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub ancestor: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<u32>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub notes: String,
}

/// One line of an ethnicity estimate.
#[derive(Clone, Default, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Region {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    pub pct: f32,
    /// the heading the company lists it under ("England", "Celtic & Gaelic", "Western Europe")
    #[serde(skip_serializing_if = "String::is_empty")]
    pub group: String,
    /// shown as "less than" by the company ("<2%"): `pct` is then the number after the "<"
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub under: bool,
}

impl Region {
    /// "52%", "<2%" as the company showed it
    pub fn pct_text(&self) -> String {
        if self.under {
            format!("<{}%", self.pct.ceil().max(1.0))
        } else if self.pct < 1.0 {
            "<1%".to_string()
        } else {
            format!("{:.0}%", self.pct)
        }
    }
    /// its share for adding up: half of a "less than" figure, the likeliest middle
    pub fn share(&self) -> f32 {
        if self.under { self.pct.ceil().max(1.0) / 2.0 } else { self.pct }
    }
}

/// Whether the number before the % sign has a "<" in front of it.
fn less_than(line: &str) -> bool {
    let i = line.find('%').unwrap_or(line.len());
    let before = line[..i].trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ',' || c.is_whitespace());
    before.trim_end().ends_with('<')
}

/// One DNA match.
#[derive(Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct DnaMatch {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// Shared centimorgans.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cm: Option<f32>,
    /// Percent of DNA shared, when the company gives that instead of (or as well as) cM.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pct: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub segments: Option<u32>,
    /// Longest shared segment, cM.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longest: Option<f32>,
    /// The company's own prediction ("1st-2nd cousin").
    #[serde(skip_serializing_if = "String::is_empty")]
    pub predicted: String,
    /// Maternal, paternal, both or blank.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub side: String,
    /// The matching person in the tree, once worked out.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub link: Option<u32>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub notes: String,
}

pub const COMPANIES: &[&str] = &["AncestryDNA", "23andMe", "MyHeritage", "FamilyTreeDNA", "Living DNA", "GEDmatch", "YSEQ", "Nebula", "Other"];
pub const SIDES: &[&str] = &["", "Paternal", "Maternal", "Both"];

/* ---------- how much DNA relatives share ---------- */

/// Groups of relationships that share about the same amount of DNA, with the expected average.
///
/// The averages come straight from inheritance: a parent passes on half of the ~6,800 cM a
/// testing company compares, and each further step halves it again. Full siblings share about
/// three quarters of a parent's amount, because they can share both copies of a stretch.
/// Real amounts vary a lot around these figures, especially for distant cousins, who often show
/// more than the average (and many share nothing detectable at all).
pub const GROUPS: &[(f32, &str, &str)] = &[
    (3400.0, "Parent or child", "Parent or child"),
    (2550.0, "Full sibling", "Full sibling"),
    (1700.0, "Grandparent, aunt or uncle, half sibling", "Grandparent / aunt / half sib"),
    (850.0, "1st cousin, great-grandparent, great-aunt or uncle, half aunt or uncle", "1st cousin range"),
    (425.0, "1st cousin once removed, half 1st cousin", "1C1R range"),
    (212.5, "2nd cousin, 1st cousin twice removed, half 1C1R", "2nd cousin range"),
    (106.0, "2nd cousin once removed, half 2nd cousin", "2C1R range"),
    (53.0, "3rd cousin, 2nd cousin twice removed", "3rd cousin range"),
    (26.5, "3rd cousin once removed, half 3rd cousin", "3C1R range"),
    (13.0, "4th cousin or more distant", "4th cousin or further"),
];

/// The groups that best fit an amount of shared DNA, closest first (at most three).
pub fn likely_groups(cm: f32) -> Vec<usize> {
    if cm <= 0.0 {
        return Vec::new();
    }
    let mut v: Vec<(f32, usize)> = GROUPS.iter().enumerate().map(|(i, g)| ((cm / g.0).ln().abs(), i)).collect();
    v.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    // keep the groups within a factor of about 2 of the best fit
    let best = v[0].0;
    v.into_iter().filter(|(d, _)| *d <= best + std::f32::consts::LN_2).take(3).map(|(_, i)| i).collect()
}

/// A short label for the most likely relationship.
pub fn likely(cm: Option<f32>) -> &'static str {
    match cm.and_then(|c| likely_groups(c).first().copied()) {
        Some(i) => GROUPS[i].2,
        None => "",
    }
}

/* ---------- reading text ---------- */

/// The first number in a piece of text: "1,234.5 cM (17.6%)" gives 1234.5.
pub fn first_number(s: &str) -> Option<f32> {
    let mut out = String::new();
    let mut started = false;
    for ch in s.chars() {
        if ch.is_ascii_digit() || (started && ch == '.') {
            out.push(ch);
            started = true;
        } else if started && ch == ',' {
            continue;
        } else if started {
            break;
        }
    }
    out.trim_end_matches('.').parse().ok()
}

/// A percentage in text: "17.6%" or "(17.6%)" or "<1%".
pub fn percent_in(s: &str) -> Option<f32> {
    let i = s.find('%')?;
    let before = &s[..i];
    // start just after the last character that is not part of the number (that character may be
    // several bytes long, e.g. a non-breaking space or a dash pasted from a website)
    let start = before.char_indices().rev().find(|(_, c)| !(c.is_ascii_digit() || *c == '.' || *c == ',' || c.is_whitespace())).map(|(j, c)| j + c.len_utf8()).unwrap_or(0);
    let n = first_number(&before[start..])?;
    if before[..start].trim_end().ends_with('<') && n <= 1.0 {
        return Some(0.5);
    }
    Some(n)
}

/// Rows of a CSV (or tab-separated) file. Handles quoted fields, commas and line breaks inside
/// quotes, doubled quotes, Windows line ends and a byte-order mark.
pub fn parse_csv(text: &str) -> Vec<Vec<String>> {
    let text = text.trim_start_matches('\u{feff}');
    let first = text.lines().next().unwrap_or("");
    let delim = [',', '\t', ';'].into_iter().max_by_key(|d| first.matches(*d).count()).unwrap_or(',');
    let mut rows = Vec::new();
    let mut row = Vec::new();
    let mut field = String::new();
    let mut quoted = false;
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    field.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                field.push(c);
            }
        } else if c == '"' && field.is_empty() {
            quoted = true;
        } else if c == delim {
            row.push(std::mem::take(&mut field).trim().to_string());
        } else if c == '\n' || c == '\r' {
            if c == '\r' && chars.peek() == Some(&'\n') {
                chars.next();
            }
            row.push(std::mem::take(&mut field).trim().to_string());
            if row.iter().any(|f| !f.is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else {
            field.push(c);
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field.trim().to_string());
        if row.iter().any(|f| !f.is_empty()) {
            rows.push(row);
        }
    }
    rows
}

/// Which column of an imported file holds each detail (None = not in the file).
#[derive(Clone, Default, Debug, PartialEq)]
pub struct ColMap {
    pub name: Option<usize>,
    pub first: Option<usize>,
    pub last: Option<usize>,
    pub cm: Option<usize>,
    pub pct: Option<usize>,
    pub segments: Option<usize>,
    pub longest: Option<usize>,
    pub predicted: Option<usize>,
    pub side: Option<usize>,
    pub notes: Option<usize>,
    /// Chromosome number, in files with one row per shared segment (23andMe).
    pub chrom: Option<usize>,
    pub haplogroups: Option<usize>,
}

pub const FIELDS: &[&str] = &[
    "Name",
    "First name",
    "Last name",
    "Shared cM (or segment cM)",
    "Percent shared",
    "Segments",
    "Longest segment",
    "Predicted relationship",
    "Side (maternal / paternal)",
    "Notes",
    "Chromosome (one row per segment)",
    "Haplogroups",
];

impl ColMap {
    pub fn get_mut(&mut self, i: usize) -> &mut Option<usize> {
        match i {
            0 => &mut self.name,
            1 => &mut self.first,
            2 => &mut self.last,
            3 => &mut self.cm,
            4 => &mut self.pct,
            5 => &mut self.segments,
            6 => &mut self.longest,
            7 => &mut self.predicted,
            8 => &mut self.side,
            9 => &mut self.notes,
            10 => &mut self.chrom,
            _ => &mut self.haplogroups,
        }
    }
}

/// Work out the columns from the header row, whichever company the file came from.
pub fn guess_map(headers: &[String]) -> ColMap {
    let h: Vec<String> = headers.iter().map(|x| x.to_lowercase()).collect();
    let find = |test: &dyn Fn(&str) -> bool| h.iter().position(|x| test(x));
    let mut m = ColMap { name: None, ..Default::default() };
    m.name = find(&|x| ["name", "display name", "match name", "full name", "match", "matched name"].contains(&x))
        .or_else(|| find(&|x| (x.contains("display name") || x.contains("full name") || x.contains("match name")) && !x.contains("first") && !x.contains("last")))
        .or_else(|| find(&|x| x.contains("name") && !["first", "last", "middle", "sur", "user", "kit", "email", "file", "tree", "father", "mother", "maiden"].iter().any(|w| x.contains(w))));
    m.first = find(&|x| x.contains("first name") || x == "given name" || x == "given names");
    m.last = find(&|x| x.contains("last name") || x == "surname" || x == "family name");
    let is_longest = |x: &str| x.contains("longest") || x.contains("largest");
    m.longest = find(&|x| is_longest(x));
    m.cm = find(&|x| !is_longest(x) && (x.contains("cm") || x.contains("centimorgan")) && (x.contains("shared") || x.contains("total") || x.contains("dna") || x.contains("centimorgan") || x == "cm"))
        .or_else(|| find(&|x| !is_longest(x) && (x == "shared dna" || x == "total cm" || x == "cm")));
    m.pct = find(&|x| x.contains("percent") || x.contains('%'));
    m.segments = find(&|x| x.contains("segment") && !is_longest(x));
    m.predicted = find(&|x| x.contains("relationship") && (x.contains("predicted") || x.contains("suggested") || x.contains("estimated") || x.contains("range")))
        .or_else(|| find(&|x| x.contains("relationship") && !x.contains("linked") && !x.contains("tree")));
    m.side = find(&|x| x.contains("maternal") || x.contains("paternal") || x == "side" || x.contains("parental side"));
    m.notes = find(&|x| x.contains("note"));
    m.chrom = find(&|x| x.contains("chromosome") && !["start", "end", "point", "position", "browser"].iter().any(|w| x.contains(w)) || x == "chr");
    m.haplogroups = find(&|x| x.contains("haplogroup"));
    if m.chrom.is_some() && m.cm.is_none() {
        // segment files give each segment's length in cM
        m.cm = find(&|x| x.contains("genetic distance") || x.contains("centimorgan") || x == "cm" || x.contains("segment cm"));
    }
    if m.name.is_some() && (m.name == m.first || m.name == m.last) {
        m.name = None;
    }
    m
}

/// Turn the rows of an imported file (header row first) into matches. Rows with no name are
/// skipped. A "Shared DNA" cell such as "1,234 cM (17.6%)" gives both the cM and the percent.
pub fn rows_to_matches(rows: &[Vec<String>], m: &ColMap) -> Vec<DnaMatch> {
    let cell = |r: &Vec<String>, i: Option<usize>| -> String { i.and_then(|i| r.get(i)).map(|s| s.trim().to_string()).unwrap_or_default() };
    let mut out = Vec::new();
    for r in rows.iter().skip(1) {
        let mut name = cell(r, m.name);
        if name.is_empty() {
            name = format!("{} {}", cell(r, m.first), cell(r, m.last)).trim().to_string();
        }
        if name.is_empty() {
            continue;
        }
        let cm_text = cell(r, m.cm);
        let pct_text = cell(r, m.pct);
        let pct = percent_in(&pct_text).or_else(|| first_number(&pct_text)).or_else(|| percent_in(&cm_text));
        let cm = if cm_text.contains('%') && !cm_text.to_lowercase().contains("cm") { None } else { first_number(&cm_text) };
        let side = {
            let s = cell(r, m.side).to_lowercase();
            if s.starts_with('m') {
                "Maternal".to_string()
            } else if s.starts_with('p') && !s.starts_with("pa") || s.starts_with("pat") {
                "Paternal".to_string()
            } else if s.starts_with('b') {
                "Both".to_string()
            } else {
                cell(r, m.side)
            }
        };
        out.push(DnaMatch {
            name,
            cm,
            pct,
            segments: first_number(&cell(r, m.segments)).map(|n| n as u32),
            longest: first_number(&cell(r, m.longest)),
            predicted: cell(r, m.predicted),
            side,
            link: None,
            notes: {
                let (n, h) = (cell(r, m.notes), cell(r, m.haplogroups));
                match (n.is_empty(), h.is_empty()) {
                    (_, true) => n,
                    (true, false) => format!("Haplogroups: {}", h),
                    _ => format!("{}\nHaplogroups: {}", n, h),
                }
            },
        });
    }
    if m.chrom.is_some() {
        // one row per shared segment: add up each person's segments
        let mut merged: Vec<DnaMatch> = Vec::new();
        let mut at: HashMap<String, usize> = HashMap::new();
        for x in out {
            let key = x.name.to_lowercase();
            match at.get(&key) {
                Some(&i) => {
                    let y = &mut merged[i];
                    if m.segments.is_none() {
                        y.segments = Some(y.segments.unwrap_or(1) + 1);
                    }
                    y.longest = match (y.longest, x.cm) {
                        (Some(a), Some(b)) => Some(a.max(b)),
                        (a, b) => a.or(b),
                    };
                    y.cm = match (y.cm, x.cm) {
                        (Some(a), Some(b)) => Some(a + b),
                        (a, b) => a.or(b),
                    };
                }
                None => {
                    let mut y = x;
                    if m.segments.is_none() {
                        y.segments = Some(1);
                    }
                    if m.longest.is_none() {
                        y.longest = y.cm;
                    }
                    at.insert(key, merged.len());
                    merged.push(y);
                }
            }
        }
        return merged;
    }
    out
}

/// Read a match list or results file as text, whatever form it came in: CSV or tab-separated
/// text (UTF-8, or UTF-16 as some Windows programs save it), or an Excel workbook (.xlsx, whose
/// first sheet is turned into CSV). Old binary Excel files (.xls) are not readable; the error
/// says to save them as .xlsx or CSV.
pub fn read_table_text(path: &Path) -> Result<String, String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    if ext == "xls" {
        return Err("Old Excel files (.xls) can't be read. Open it in Excel, Numbers or LibreOffice and save it as .xlsx or CSV.".to_string());
    }
    let bytes = std::fs::read(path).map_err(|e| format!("Could not read the file: {}", e))?;
    if ext == "xlsx" || bytes.starts_with(b"PK\x03\x04") {
        let rows = xlsx_rows(&bytes)?;
        return Ok(rows.iter().map(|r| r.iter().map(|f| if f.contains(',') || f.contains('"') || f.contains('\n') { format!("\"{}\"", f.replace('"', "\"\"")) } else { f.clone() }).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join("\n"));
    }
    if bytes.starts_with(&[0xFF, 0xFE]) || bytes.starts_with(&[0xFE, 0xFF]) {
        let le = bytes[0] == 0xFF;
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| if le { u16::from_le_bytes([c[0], c[1]]) } else { u16::from_be_bytes([c[0], c[1]]) }).collect();
        return Ok(String::from_utf16_lossy(&units));
    }
    Ok(String::from_utf8_lossy(&bytes).to_string())
}

fn xml_unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let Some(j) = tail.find(';') else {
            out.push_str(tail);
            return out;
        };
        let ent = &tail[1..j];
        match ent {
            "amp" => out.push('&'),
            "lt" => out.push('<'),
            "gt" => out.push('>'),
            "quot" => out.push('"'),
            "apos" => out.push('\''),
            _ => {
                let code = if let Some(h) = ent.strip_prefix("#x") { u32::from_str_radix(h, 16).ok() } else { ent.strip_prefix('#').and_then(|d| d.parse().ok()) };
                match code.and_then(char::from_u32) {
                    Some(c) => out.push(c),
                    None => out.push_str(&tail[..=j]),
                }
            }
        }
        rest = &tail[j + 1..];
    }
    out.push_str(rest);
    out
}

/// The text inside every <t>...</t> in a piece of XML, joined (rich text keeps its words in
/// several <t> elements).
fn xml_text(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find("<t") {
        let tail = &rest[i..];
        // "<t>" or "<t xml:space=...>", but not "<tr" or other tags starting with t
        let after = tail.as_bytes().get(2).copied().unwrap_or(b'>');
        let Some(gt) = tail.find('>') else { break };
        if after != b'>' && after != b' ' || tail[..gt].ends_with('/') {
            rest = &tail[gt + 1..];
            continue;
        }
        let body = &tail[gt + 1..];
        let Some(end) = body.find("</t>") else { break };
        out.push_str(&xml_unescape(&body[..end]));
        rest = &body[end + 4..];
    }
    out
}

/// The first worksheet of an .xlsx workbook as rows of text.
pub fn xlsx_rows(bytes: &[u8]) -> Result<Vec<Vec<String>>, String> {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|_| "This file could not be opened as an Excel workbook.".to_string())?;
    let mut read = |name: &str| -> Option<String> {
        let mut f = z.by_name(name).ok()?;
        let mut s = String::new();
        f.read_to_string(&mut s).ok()?;
        Some(s)
    };
    let shared: Vec<String> = read("xl/sharedStrings.xml")
        .map(|x| x.split("<si").skip(1).map(|si| xml_text(si.split("</si>").next().unwrap_or(""))).collect())
        .unwrap_or_default();
    let sheet = read("xl/worksheets/sheet1.xml").ok_or_else(|| "This workbook has no first sheet to read.".to_string())?;
    let col_of = |r: &str| -> usize {
        let mut n = 0usize;
        for c in r.chars().take_while(|c| c.is_ascii_alphabetic()) {
            n = n * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize + 1);
        }
        n.saturating_sub(1)
    };
    let attr = |tag: &str, name: &str| -> Option<String> {
        let key = format!(" {}=\"", name);
        let i = tag.find(&key)? + key.len();
        let j = tag[i..].find('"')?;
        Some(tag[i..i + j].to_string())
    };
    let mut rows: Vec<Vec<String>> = Vec::new();
    for row in sheet.split("<row").skip(1) {
        let row = row.split("</row>").next().unwrap_or("");
        let mut cells: Vec<String> = Vec::new();
        for cell in row.split("<c").skip(1) {
            if !cell.starts_with(' ') && !cell.starts_with('>') && !cell.starts_with('/') {
                continue;
            }
            let Some(gt) = cell.find('>') else { continue };
            let tag = &cell[..gt];
            let col = attr(tag, "r").map(|r| col_of(&r)).unwrap_or(cells.len());
            let kind = attr(tag, "t").unwrap_or_default();
            let body = if tag.ends_with('/') { "" } else { cell[gt + 1..].split("</c>").next().unwrap_or("") };
            let v = body.split("<v>").nth(1).and_then(|x| x.split("</v>").next()).map(xml_unescape).unwrap_or_default();
            let text = match kind.as_str() {
                "s" => v.trim().parse::<usize>().ok().and_then(|i| shared.get(i).cloned()).unwrap_or_default(),
                "inlineStr" => xml_text(body),
                "b" => if v.trim() == "1" { "TRUE".to_string() } else { "FALSE".to_string() },
                _ => v,
            };
            if col >= cells.len() {
                cells.resize(col + 1, String::new());
            }
            cells[col] = text;
        }
        if cells.iter().any(|c| !c.trim().is_empty()) {
            rows.push(cells);
        }
    }
    Ok(rows)
}

/// True for a raw DNA data file (your own readings, as every company lets you download),
/// which is not a match list.
pub fn is_raw_dna(text: &str) -> bool {
    let head: String = text.lines().take(40).collect::<Vec<_>>().join("\n").to_lowercase();
    head.contains("rsid") && (head.contains("genotype") || head.contains("allele") || head.contains("chromosome"))
}

/// Where each company keeps its downloads, in a few words. Menus change, so this says what to
/// look for rather than every click.
pub const WHERE_FROM: &[(&str, &str)] = &[
    ("AncestryDNA", "Ancestry does not offer a match list download. Type in the matches you are working on, and paste the ethnicity estimate from the DNA Story page. Some browser extensions save Ancestry matches to a CSV file, which can be imported here."),
    ("23andMe", "In DNA Relatives, look at the bottom of the list for the option to request a DNA Relatives download; the file arrives by email. It has one row for each shared segment, which Gilded Roots adds up for each person."),
    ("MyHeritage", "In DNA Matches, look in the menu for Export DNA matches; the file is emailed to you. Not every account offers it."),
    ("FamilyTreeDNA", "Family Finder: the download (CSV) button at the top right of the match list. Y-DNA: the download beside the marker headings, and the Big Y match download. mtDNA: the download at the bottom right of the match list. Y-STR values can be downloaded from the Y-STR results page."),
    ("GEDmatch", "One-to-Many matches: use the option to download the list as a CSV file."),
    ("Any company", "Every company also lets you download your raw DNA data. That file is your own DNA readings, not a list of matches, so it is not imported here; upload it to other sites to find more matches."),
];

/// The "where do I get the file?" list, folded away until wanted.
pub fn where_from_help(ui: &mut egui::Ui) {
    egui::CollapsingHeader::new(crate::i18n::tr("Where do I get the file?")).default_open(false).show(ui, |ui| {
        for (co, how) in WHERE_FROM {
            ui.label(RichText::new(crate::i18n::trv(co)).strong());
            ui.label(RichText::new(crate::i18n::trv(how)).small());
            ui.add_space(3.0);
        }
    });
}

/// Read an ethnicity estimate pasted from a company's web page or typed as a list, such as
/// "England & Northwestern Europe 45%", "Scotland: 22%" or a name with its percent on the next
/// line. Range lines ("Range: 30-56%") are skipped.
pub fn parse_regions(text: &str) -> Vec<Region> {
    if let Some(v) = regions_from_table(text) {
        return v;
    }
    let mut out: Vec<Region> = Vec::new();
    let mut pending: Option<String> = None;
    let mut group = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        // (badges and links the pages put beside a region)
        if line.is_empty() || ["new", "about your results", "show all", "read more", "info"].contains(&line.to_lowercase().as_str()) {
            continue;
        }
        let low = line.to_lowercase();
        if low.starts_with("range") || (line.contains('%') && (line.contains('\u{2013}') || line.matches(|c: char| c.is_ascii_digit()).count() > 0 && line.contains('-') && line.split('-').count() == 2 && line.split('-').all(|p| first_number(p).is_some()))) {
            continue;
        }
        match percent_in(line) {
            Some(p) => {
                // the name is whatever is left once the percent is taken out
                let i = line.find('%').unwrap_or(line.len());
                let before = &line[..i];
                let num_start = before.char_indices().rev().find(|(_, c)| !(c.is_ascii_digit() || *c == '.' || *c == ',' || c.is_whitespace() || *c == '<')).map(|(j, c)| j + c.len_utf8()).unwrap_or(0);
                let mut name = format!("{} {}", &line[..num_start], &line[i + 1..]);
                name = name.trim().trim_matches(|c: char| c == ':' || c == '-' || c == '|' || c == '\t' || c == '\u{2013}' || c == '\u{2014}' || c == '(' || c == ')' || c.is_whitespace()).to_string();
                if name.is_empty() {
                    if let Some(n) = pending.take() {
                        out.push(Region { name: n, pct: p, group: group.clone(), under: less_than(line) });
                    }
                } else {
                    pending = None;
                    out.push(Region { name, pct: p, group: group.clone(), under: less_than(line) });
                }
            }
            None => {
                if first_number(line).is_none() || line.chars().any(|c| c.is_alphabetic()) {
                    // two names in a row: the first was a heading over the regions that follow
                    if let Some(h) = pending.take() {
                        group = h;
                    }
                    pending = Some(line.trim_end_matches(':').to_string());
                }
            }
        }
    }
    if out.is_empty() {
        out = plain_table(text);
    }
    // a whole continent given above its parts ("Europe 100%", then the regions in it) is dropped,
    // so the parts add up to a hundred again
    let total: f32 = out.iter().map(|r| r.share()).sum();
    if total > 110.0 {
        const WIDE: [&str; 9] = ["europe", "asia", "africa", "americas", "the americas", "oceania", "middle east", "west asia", "jewish"];
        let wide: f32 = out.iter().filter(|r| WIDE.contains(&r.name.to_lowercase().as_str())).map(|r| r.pct).sum();
        if (total - wide - 100.0).abs() <= 3.0 {
            out.retain(|r| !WIDE.contains(&r.name.to_lowercase().as_str()));
        }
    }
    out
}

/// A downloaded table with a heading row, such as FamilyTreeDNA's myOrigins file
/// ("Continent,Population,Percentage" then "European,British Isles,74"... "Trace Results,West
/// Middle East,<1"). `None` when the text has no such heading.
fn regions_from_table(text: &str) -> Option<Vec<Region>> {
    let rows = parse_csv(text);
    let head: Vec<String> = rows.first()?.iter().map(|h| h.trim().to_lowercase()).collect();
    if head.len() < 2 {
        return None;
    }
    let find = |words: &[&str]| head.iter().position(|h| words.iter().any(|w| h == w || h.starts_with(w)));
    let pct = find(&["percentage", "percent", "%", "proportion", "share"])?;
    let name = find(&["population", "region", "ethnicity", "name", "origin", "community"])?;
    let group = find(&["continent", "category", "group", "super population"]);
    let mut out = Vec::new();
    for r in rows.iter().skip(1) {
        let cell = |i: usize| r.get(i).map(|c| c.trim()).unwrap_or("");
        let n = cell(name);
        let v = cell(pct).trim_end_matches('%').trim();
        if n.is_empty() || v.is_empty() {
            continue;
        }
        let under = v.starts_with('<');
        let Some(x) = first_number(v.trim_start_matches('<').trim()) else { continue };
        out.push(Region {
            name: n.to_string(),
            pct: if under && x <= 1.0 { 0.5 } else { x },
            group: group.map(|g| cell(g).to_string()).unwrap_or_default(),
            under,
        });
    }
    (!out.is_empty()).then_some(out)
}

/// A table with no percent signs, as GEDmatch's admixture pages have: a name and a number on each
/// line. Only believed when the numbers could be parts of a hundred.
fn plain_table(text: &str) -> Vec<Region> {
    let rows: Vec<Region> = text
        .lines()
        .filter_map(|l| {
            let (name, n) = l.trim().rsplit_once(|c: char| c.is_whitespace())?;
            let pct: f32 = n.replace(',', ".").parse().ok().filter(|p| (0.0..=100.0).contains(p))?;
            let name = name.replace('_', " ").trim().trim_end_matches(':').to_string();
            (name.chars().any(|c| c.is_alphabetic()) && !name.to_lowercase().contains("kit n")).then_some(Region { name, pct, ..Default::default() })
        })
        .collect();
    let all: f32 = rows.iter().map(|r| r.pct).sum();
    if rows.len() >= 2 && (80.0..=102.0).contains(&all) { rows } else { Vec::new() }
}

/* ---------- where regions are ---------- */

/// Rough map positions (longitude, latitude) for the region names testing companies use. Longer,
/// more specific names are tried first ("Southern Italy" before "Italy"); names not listed here
/// are looked up in the map's own list of countries.
const PLACES: &[(&str, f32, f32)] = &[
    ("england & northwestern europe", -1.5, 52.5),
    ("england and northwestern europe", -1.5, 52.5),
    ("england, wales & northwestern europe", -1.5, 52.5),
    ("british & irish", -3.5, 54.0),
    ("british and irish", -3.5, 54.0),
    ("northwestern europe", -1.0, 53.0),
    ("southeastern england", 0.3, 51.3),
    ("devon & somerset", -3.4, 50.9),
    ("east midlands & yorkshire", -1.2, 53.4),
    ("northern england", -1.9, 54.7),
    ("west midlands", -2.1, 52.5),
    ("scottish lowlands & central belt", -3.8, 55.8),
    ("north east scotland", -2.6, 57.3),
    ("southern wales", -3.4, 51.7),
    ("northern wales & north west england", -3.0, 53.3),
    ("ulster", -6.7, 54.7),
    ("northwestern germany", 8.2, 52.8),
    ("bavaria & western austria", 11.6, 47.9),
    ("northwestern italy", 8.6, 45.2),
    ("northeastern italy", 12.2, 45.8),
    ("british isles", -3.0, 54.0),
    ("southeast europe", 22.5, 43.0),
    ("east europe", 28.0, 52.0),
    ("west middle east", 38.0, 36.0),
    ("central europe", 14.0, 49.5),
    ("greece & balkans", 22.0, 41.5),
    ("england", -1.5, 52.5),
    ("scotland", -4.2, 56.8),
    ("wales", -3.7, 52.3),
    ("ireland", -8.0, 53.2),
    ("cornwall", -4.8, 50.4),
    ("germanic europe", 10.0, 51.0),
    ("north and west europe", 3.0, 52.0),
    ("france", 2.5, 46.6),
    ("french & german", 6.5, 48.5),
    ("germany", 10.0, 51.0),
    ("netherlands", 5.3, 52.2),
    ("belgium", 4.6, 50.6),
    ("switzerland", 8.2, 46.8),
    ("austria", 14.5, 47.5),
    ("sweden & denmark", 13.0, 58.0),
    ("scandinavia", 15.0, 62.0),
    ("sweden", 16.0, 62.0),
    ("norway", 9.0, 61.0),
    ("denmark", 10.0, 56.0),
    ("finland", 26.0, 63.0),
    ("iceland", -19.0, 65.0),
    ("baltics", 24.0, 56.5),
    ("eastern europe & russia", 35.0, 55.0),
    ("eastern europe and russia", 35.0, 55.0),
    ("eastern europe", 28.0, 52.0),
    ("poland", 19.0, 52.0),
    ("russia", 40.0, 56.0),
    ("ukraine", 31.0, 49.0),
    ("hungary", 19.5, 47.2),
    ("czech", 15.5, 49.8),
    ("southern italy", 15.5, 40.0),
    ("northern italy", 10.0, 45.5),
    ("italy", 12.5, 42.5),
    ("sardinia", 9.0, 40.0),
    ("iberian peninsula", -4.0, 40.0),
    ("spain", -3.7, 40.2),
    ("portugal", -8.0, 39.6),
    ("basque", -2.5, 43.0),
    ("greece & albania", 21.5, 40.0),
    ("greece and albania", 21.5, 40.0),
    ("greece", 22.0, 39.5),
    ("balkans", 20.0, 44.0),
    ("southern europe", 14.0, 41.0),
    ("cyprus", 33.0, 35.0),
    ("malta", 14.4, 35.9),
    ("ashkenazi jewish", 22.0, 50.0),
    ("european jewish", 22.0, 50.0),
    ("sephardic jewish", -4.0, 37.5),
    ("jewish", 22.0, 50.0),
    ("levant", 36.0, 33.0),
    ("anatolia", 35.0, 39.0),
    ("turkey", 35.0, 39.0),
    ("caucasus", 44.0, 42.0),
    ("arabian peninsula", 45.0, 23.0),
    ("iran", 53.0, 32.0),
    ("persia", 53.0, 32.0),
    ("middle east", 44.0, 33.0),
    ("egypt", 30.0, 26.0),
    ("northern africa", 5.0, 30.0),
    ("north africa", 5.0, 30.0),
    ("nigeria", 8.0, 9.5),
    ("cameroon", 12.5, 5.5),
    ("congo", 15.0, -1.0),
    ("benin & togo", 1.8, 8.5),
    ("benin and togo", 1.8, 8.5),
    ("ghana", -1.0, 7.9),
    ("ivory coast", -5.5, 7.5),
    ("senegal", -14.5, 14.5),
    ("mali", -4.0, 17.0),
    ("sierra leone", -11.8, 8.5),
    ("kenya", 38.0, 0.5),
    ("ethiopia", 40.0, 9.0),
    ("somalia", 46.0, 6.0),
    ("southern bantu", 27.0, -25.0),
    ("south africa", 25.0, -29.0),
    ("eastern bantu", 34.0, -6.0),
    ("western bantu", 15.0, -6.0),
    ("west africa", -3.0, 12.0),
    ("western africa", -3.0, 12.0),
    ("east africa", 37.0, -1.0),
    ("central africa", 20.0, 2.0),
    ("sub-saharan africa", 18.0, 2.0),
    ("africa", 18.0, 2.0),
    ("indigenous arctic", -100.0, 68.0),
    ("indigenous americas-north", -100.0, 50.0),
    ("indigenous americas—north", -100.0, 50.0),
    ("indigenous americas-mexico", -102.0, 23.5),
    ("indigenous americas—mexico", -102.0, 23.5),
    ("indigenous americas-andean", -74.0, -12.0),
    ("indigenous americas—andean", -74.0, -12.0),
    ("indigenous americas-central", -87.0, 14.0),
    ("indigenous americas—central", -87.0, 14.0),
    ("indigenous americas", -95.0, 30.0),
    ("native american", -100.0, 45.0),
    ("mexico", -102.0, 23.5),
    ("central america", -87.0, 14.0),
    ("caribbean", -72.0, 18.0),
    ("andean", -74.0, -12.0),
    ("brazil", -52.0, -10.0),
    ("southern china", 113.0, 25.0),
    ("northern china", 115.0, 38.0),
    ("china", 104.0, 35.0),
    ("japan", 138.0, 36.0),
    ("korea", 127.8, 36.0),
    ("mongolia", 104.0, 46.8),
    ("vietnam", 106.0, 16.0),
    ("philippines", 122.0, 12.0),
    ("indonesia", 115.0, -2.0),
    ("thailand", 101.0, 15.0),
    ("cambodia", 105.0, 12.5),
    ("malaysia", 102.0, 4.0),
    ("southeast asia", 105.0, 10.0),
    ("east asia", 112.0, 34.0),
    ("northern india", 77.0, 28.0),
    ("southern india", 78.0, 12.0),
    ("south asia", 78.0, 22.0),
    ("india", 78.0, 22.0),
    ("pakistan", 70.0, 30.0),
    ("bangladesh", 90.0, 24.0),
    ("sri lanka", 81.0, 7.8),
    ("nepal", 84.0, 28.0),
    ("central asia", 65.0, 42.0),
    ("polynesia", -150.0, -15.0),
    ("hawaii", -157.0, 20.5),
    ("samoa", -172.0, -13.8),
    ("tonga", -175.2, -21.2),
    ("maori", 174.0, -41.0),
    ("melanesia", 150.0, -6.0),
    ("micronesia", 145.0, 13.0),
    ("aboriginal", 134.0, -25.0),
    ("oceania", 150.0, -10.0),
    ("western europe", 4.0, 48.0),
    ("northern europe", 12.0, 58.0),
    ("europe", 15.0, 50.0),
];

/// Where to put a region on the map, if it can be worked out.
pub fn region_place(name: &str) -> Option<[f32; 2]> {
    let n = name.to_lowercase().replace(" and ", " & ");
    let n = n.trim();
    // peoples of thousands of years ago are not a place on today's map
    if ["neolithic", "mesolithic", "paleolithic", "palaeolithic", "hunter", "basal"].iter().any(|w| n.contains(w)) {
        return None;
    }
    // a whole word, or the start of one ("Indian"), but not the end of one ("Amerindian")
    let has = |k: &str| n.match_indices(k).any(|(i, _)| !n[..i].ends_with(|c: char| c.is_alphabetic()));
    let mut best: Option<(usize, [f32; 2])> = None;
    for (k, lon, lat) in PLACES {
        let k2 = k.replace(" and ", " & ");
        if has(k2.as_str()) && best.is_none_or(|(l, _)| k2.len() > l) {
            best = Some((k2.len(), [*lon, *lat]));
        }
    }
    best.map(|(_, p)| p).or_else(|| mapview::geo().locate(name).map(|(ll, _)| ll))
}

/// Colours for regions, matches by side and the bar charts.
const PALETTE: [[u8; 3]; 12] = [
    [86, 140, 210],
    [214, 120, 60],
    [92, 168, 98],
    [196, 80, 90],
    [150, 110, 200],
    [200, 170, 60],
    [70, 170, 170],
    [220, 120, 170],
    [130, 150, 70],
    [160, 110, 80],
    [110, 130, 160],
    [190, 140, 110],
];

fn pal(i: usize) -> Color32 {
    let c = PALETTE[i % PALETTE.len()];
    Color32::from_rgb(c[0], c[1], c[2])
}

/* ---------- screen ---------- */

/// A file being imported, before the matches are added.
pub struct Import {
    pub file: String,
    pub rows: Vec<Vec<String>>,
    pub map: ColMap,
}

#[derive(Default)]
pub struct DnaUi {
    pub sel: usize,
    /// 0 ethnicity, 1 matches, 2 relationship estimate
    pub tab: u8,
    pub paste: Option<String>,
    pub find: String,
    pub side: String,
    pub min_cm: f32,
    pub sort: u8,
    pub asc: bool,
    pub edit: Option<(usize, DnaMatch)>,
    pub link_q: String,
    pub import: Option<Import>,
    pub est: String,
    pub details: bool,
    pub person_q: String,
    pub confirm_delete: bool,
}

#[path = "dnaview.rs"]
mod view;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percent_after_non_ascii_characters() {
        assert_eq!(percent_in("Sweden\u{2014}45%"), Some(45.0));
        assert_eq!(percent_in("Norway 12\u{a0}%"), Some(12.0));
        assert_eq!(percent_in("\u{e9}<1%"), Some(0.5));
        assert_eq!(percent_in("\u{fffd}%"), None);
        let r = parse_regions("Sweden\u{2014}45%\nNorway 12\u{a0}%");
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].name, "Sweden");
        assert_eq!(r[1].pct, 12.0);
    }

    #[test]
    fn relationship_groups_by_shared_cm() {
        assert_eq!(likely(Some(3450.0)), "Parent or child");
        assert_eq!(likely(Some(2600.0)), "Full sibling");
        assert_eq!(likely(Some(1750.0)), "Grandparent / aunt / half sib");
        assert_eq!(likely(Some(880.0)), "1st cousin range");
        assert_eq!(likely(Some(200.0)), "2nd cousin range");
        assert_eq!(likely(Some(8.0)), "4th cousin or further");
        assert_eq!(likely(None), "");
        assert!(likely_groups(600.0).len() >= 2, "600 cM sits between two groups");
    }

    #[test]
    fn numbers_and_percents_in_text() {
        assert_eq!(first_number("1,234.5 cM (17.6%)"), Some(1234.5));
        assert_eq!(percent_in("1,234.5 cM (17.6%)"), Some(17.6));
        assert_eq!(percent_in("<1%"), Some(0.5));
        assert_eq!(first_number("no number"), None);
        assert_eq!(first_number("45 cM."), Some(45.0));
    }

    #[test]
    fn csv_with_quotes_and_line_breaks() {
        let rows = parse_csv("\u{feff}Name,Notes\r\n\"Smith, John\",\"line one\nline two\"\r\nAnn,\"said \"\"hi\"\"\"\n\n");
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[1], vec!["Smith, John".to_string(), "line one\nline two".to_string()]);
        assert_eq!(rows[2][1], "said \"hi\"");
        let tabs = parse_csv("Name\tShared cM\nAnn\t120\n");
        assert_eq!(tabs[1], vec!["Ann".to_string(), "120".to_string()]);
    }

    #[test]
    fn match_files_from_different_companies() {
        // FamilyTreeDNA-style headings
        let rows = parse_csv("Full Name,First Name,Last Name,Relationship Range,Suggested Relationship,Shared DNA,Longest Block,Notes\nJane Doe,Jane,Doe,1st-3rd cousin,2nd cousin,212.5,45.1,met at reunion\n");
        let m = guess_map(&rows[0]);
        assert_eq!((m.name, m.cm, m.longest, m.notes), (Some(0), Some(5), Some(6), Some(7)));
        let got = rows_to_matches(&rows, &m);
        assert_eq!(got[0].name, "Jane Doe");
        assert_eq!(got[0].cm, Some(212.5));
        assert_eq!(got[0].longest, Some(45.1));
        assert_eq!(got[0].predicted, "1st-3rd cousin");
        // a "Shared DNA" cell holding both cM and percent, and first + last names only
        let rows = parse_csv("First name,Last name,Shared DNA,Shared segments,Largest segment\nTom,Lee,\"1,234 cM (17.6%)\",31,98.2\n");
        let m = guess_map(&rows[0]);
        let got = rows_to_matches(&rows, &m);
        assert_eq!(got[0].name, "Tom Lee");
        assert_eq!((got[0].cm, got[0].pct, got[0].segments, got[0].longest), (Some(1234.0), Some(17.6), Some(31), Some(98.2)));
        // percent instead of cM, and a maternal / paternal column
        let rows = parse_csv("Display Name,Sex,Predicted Relationship,Percent DNA Shared,# Segments Shared,Maternal / Paternal\nAl,Male,Second Cousin,3.12%,8,Paternal\nBea,Female,Third Cousin,0.9%,3,M\n");
        let m = guess_map(&rows[0]);
        let got = rows_to_matches(&rows, &m);
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].cm, got[0].pct, got[0].segments), (None, Some(3.12), Some(8)));
        assert_eq!((got[0].side.as_str(), got[1].side.as_str()), ("Paternal", "Maternal"));
        assert_eq!(got[0].predicted, "Second Cousin");
    }

    #[test]
    fn segment_files_add_up_per_person() {
        // 23andMe-style: one row per shared segment, with the match's overall percent on each row
        let rows = parse_csv("Display Name,Chromosome Number,Chromosome Start Point,Chromosome End Point,Genetic Distance,Percent DNA Shared,Predicted Relationship,Haplogroups\nAnn,1,100,900,30.5,1.2%,Third Cousin,H1a\nAnn,7,5,500,12.0,1.2%,Third Cousin,H1a\nBo,2,1,99,8.0,0.1%,Distant Cousin,\n");
        let m = guess_map(&rows[0]);
        assert_eq!((m.chrom, m.cm), (Some(1), Some(4)));
        let got = rows_to_matches(&rows, &m);
        assert_eq!(got.len(), 2);
        assert_eq!((got[0].name.as_str(), got[0].cm, got[0].segments, got[0].longest, got[0].pct), ("Ann", Some(42.5), Some(2), Some(30.5), Some(1.2)));
        assert!(got[0].notes.contains("H1a"));
        assert_eq!((got[1].segments, got[1].cm), (Some(1), Some(8.0)));
    }

    #[test]
    fn excel_workbooks_are_read() {
        // build a tiny .xlsx: shared strings, an inline string, numbers and a gap
        use std::io::Write;
        let mut buf = std::io::Cursor::new(Vec::new());
        {
            let mut z = zip::ZipWriter::new(&mut buf);
            let o = zip::write::SimpleFileOptions::default();
            z.start_file("xl/sharedStrings.xml", o).unwrap();
            z.write_all(br#"<sst><si><t>Name</t></si><si><t>Shared cM</t></si><si><r><t>Smith, </t></r><r><t xml:space="preserve">Ann &amp; Bo</t></r></si></sst>"#).unwrap();
            z.start_file("xl/worksheets/sheet1.xml", o).unwrap();
            z.write_all(br#"<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c><c r="D1" t="inlineStr"><is><t>Notes</t></is></c></row><row r="2"><c r="A2" t="s"><v>2</v></c><c r="B2"><v>212.5</v></c><c r="D2" t="inlineStr"><is><t>met &lt;2020&gt;</t></is></c></row></sheetData></worksheet>"#).unwrap();
            z.finish().unwrap();
        }
        let rows = xlsx_rows(buf.get_ref()).unwrap();
        assert_eq!(rows[0], vec!["Name", "Shared cM", "", "Notes"]);
        assert_eq!(rows[1], vec!["Smith, Ann & Bo", "212.5", "", "met <2020>"]);
        let dir = std::env::temp_dir().join("gr-xlsx-test");
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("m.xlsx");
        std::fs::write(&f, buf.get_ref()).unwrap();
        let text = read_table_text(&f).unwrap();
        let got = rows_to_matches(&parse_csv(&text), &guess_map(&parse_csv(&text)[0]));
        assert_eq!((got[0].name.as_str(), got[0].cm, got[0].notes.as_str()), ("Smith, Ann & Bo", Some(212.5), "met <2020>"));
        // UTF-16 text, as some Windows programs save it
        let mut u16b = vec![0xFF, 0xFE];
        for unit in "Name\tShared cM\nCy\t45\n".encode_utf16() {
            u16b.extend_from_slice(&unit.to_le_bytes());
        }
        let f2 = dir.join("m.txt");
        std::fs::write(&f2, &u16b).unwrap();
        assert!(read_table_text(&f2).unwrap().starts_with("Name\tShared cM"));
        assert!(read_table_text(&dir.join("old.xls")).is_err());
    }

    #[test]
    fn raw_files_are_recognised() {
        assert!(is_raw_dna("# This data file generated by a company\n# rsid\tchromosome\tposition\tgenotype\nrs123\t1\t555\tAG\n"));
        assert!(is_raw_dna("RSID,CHROMOSOME,POSITION,RESULT\n\"rs1\",\"1\",\"2\",\"AA\"\n") );
        assert!(!is_raw_dna("Name,Shared cM\nAnn,45\n"));
    }

    #[test]
    fn myheritage_and_gedmatch_headings() {
        let rows = parse_csv("Name,Age,Country,Estimated relationship,Total cM,Percent shared DNA,Number of shared segments,Largest segment (cM)\nCy Moss,61,USA,2nd cousin,230.4,3.2%,12,48.1\n");
        let got = rows_to_matches(&rows, &guess_map(&rows[0]));
        assert_eq!((got[0].cm, got[0].pct, got[0].segments, got[0].longest), (Some(230.4), Some(3.2), Some(12), Some(48.1)));
        assert_eq!(got[0].predicted, "2nd cousin");
        let rows = parse_csv("Kit,Name,Email,Largest Seg,Total cM,Gen\nT123,Di Ray,x@y.z,22.1,64.0,4.5\n");
        let got = rows_to_matches(&rows, &guess_map(&rows[0]));
        assert_eq!((got[0].name.as_str(), got[0].cm, got[0].longest), ("Di Ray", Some(64.0), Some(22.1)));
    }

    #[test]
    fn pasted_ethnicity() {
        let r = parse_regions("England & Northwestern Europe\n45%\nRange: 30-56%\nScotland 22%\nIreland: 18%\nSweden & Denmark\t<1%\n");
        let names: Vec<&str> = r.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, vec!["England & Northwestern Europe", "Scotland", "Ireland", "Sweden & Denmark"]);
        assert_eq!(r.iter().map(|x| x.pct).collect::<Vec<_>>(), vec![45.0, 22.0, 18.0, 0.5]);
        let r = parse_regions("45% Germanic Europe\n12 % Norway");
        assert_eq!(r[0].name, "Germanic Europe");
        assert_eq!(r[1], Region { name: "Norway".into(), pct: 12.0, ..Default::default() });
        // pages that list regions under headings, with badges beside some
        let r = parse_regions("England\nSoutheastern England\n28%\nDevon & Somerset\n6%\nWestern Europe\nFrance\n9%\nBelgium\nNew\n6%\n");
        assert_eq!(r.iter().map(|x| (x.group.as_str(), x.name.as_str(), x.pct as i32)).collect::<Vec<_>>(), vec![("England", "Southeastern England", 28), ("England", "Devon & Somerset", 6), ("Western Europe", "France", 9), ("Western Europe", "Belgium", 6)]);
        // a continent's total above its parts is left out
        let r = parse_regions("Europe\n100%\nWestern Europe\nEngland, Wales, and Scotland\n52%\nIreland\n26%\nScandinavia\n16%\nCentral Europe\n4%\nSouthern Europe\nGreece & Balkans\n<2%\nSardinia\n<1%\n");
        assert_eq!(r.len(), 6, "{:?}", r);
        assert_eq!((r[0].group.as_str(), r[4].group.as_str()), ("Western Europe", "Southern Europe"));
        assert_eq!((r[4].under, r[4].pct_text().as_str(), r[5].pct_text().as_str(), r[0].under), (true, "<2%", "<1%", false));
        // FamilyTreeDNA's myOrigins download
        let r = parse_regions("Continent,Population,Percentage\nEuropean,British Isles,74\nEuropean,Scandinavia,9\nTrace Results,Finland,3.367\nTrace Results,West Middle East,<1\n");
        assert_eq!(r.len(), 4);
        assert_eq!((r[0].group.as_str(), r[0].name.as_str(), r[0].pct), ("European", "British Isles", 74.0));
        assert_eq!((r[3].group.as_str(), r[3].pct_text().as_str(), r[3].under), ("Trace Results", "<1%", true));
        assert_eq!(r[2].pct_text(), "3%");
    }

    #[test]
    fn a_gedmatch_table_without_percent_signs_is_read() {
        let r = parse_regions("Population \t\nNorth_Atlantic\t47.29\nBaltic\t24.07\nWest_Med\t14.62\nEast_Med\t5.30\nEast_Asian\t-\nAmerindian\t8.72");
        assert_eq!(r.len(), 5);
        assert_eq!((r[0].name.as_str(), r[0].pct), ("North Atlantic", 47.29));
        assert!(parse_regions("Chapter 1\nPage 2").is_empty());
    }

    #[test]
    fn ancient_peoples_and_parts_of_words_are_not_put_on_the_map() {
        assert!(region_place("Amerindian").is_none());
        for n in ["Neolithic", "Iran-Mesolithic", "WHG", "EHG", "Basal", "ASI"] {
            assert!(region_place(n).is_none(), "{n}");
        }
        assert!(region_place("Southern Indian Subcontinent").is_some() && region_place("Iran").is_some());
    }

    #[test]
    fn regions_find_their_place() {
        assert_eq!(region_place("Southern Italy"), Some([15.5, 40.0]));
        assert_eq!(region_place("Italy"), Some([12.5, 42.5]));
        // Ancestry's and FamilyTreeDNA's smaller regions each have their own place
        for n in ["Scottish Lowlands & Central Belt", "Devon & Somerset", "East Midlands & Yorkshire", "West Midlands", "Northern Wales & North West England", "Southeast Europe", "Northeastern Italy"] {
            assert!(region_place(n).is_some(), "{n}");
        }
        assert_ne!(region_place("Southeastern England"), region_place("Northern England"));
        assert_eq!(region_place("England and Northwestern Europe"), Some([-1.5, 52.5]));
        assert!(region_place("Scotland").is_some());
        assert!(region_place("Zzzz nowhere").is_none());
    }

    #[test]
    fn dna_tab_draws_with_results() {
        let mut app = App::for_test(sample());
        let me = *app.db.people.keys().next().unwrap();
        app.db.dna.push(DnaTest {
            person: Some(me),
            company: "AncestryDNA".into(),
            regions: parse_regions("England & Northwestern Europe 48%\nScotland 22%\nIreland 18%\nGermanic Europe 9%\nAtlantis 3%"),
            matches: vec![
                DnaMatch { name: "Ann".into(), cm: Some(880.0), side: "Maternal".into(), link: Some(me), ..Default::default() },
                DnaMatch { name: "Bo".into(), pct: Some(1.2), ..Default::default() },
            ],
            ..Default::default()
        });
        app.view = View::Dna;
        let ctx = egui::Context::default();
        for tab in 0..3u8 {
            app.x.dna.tab = tab;
            app.x.dna.details = tab == 0;
            app.x.dna.paste = if tab == 1 { Some("Wales 5%".into()) } else { None };
            app.x.dna.edit = if tab == 2 { Some((0, app.db.dna[0].matches[0].clone())) } else { None };
            let rows = parse_csv("Name,Shared cM\nCy,45\n");
            app.x.dna.import = Some(Import { file: "m.csv".into(), map: guess_map(&rows[0]), rows });
            app.x.dna.est = "300".into();
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1200.0, 800.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                let mut act = None;
                egui::CentralPanel::default().show(ctx, |ui| app.dna_view(ui, &mut act));
            });
        }
        assert_eq!(app.db.dna[0].regions.len(), 5);
    }

    /// Writes the sample family with a DNA test for a look in the app:
    /// cargo test dna_demo_tree -- --ignored
    #[test]
    #[ignore]
    fn dna_demo_tree() {
        let mut db = sample();
        let me = *db.people.keys().next().unwrap();
        db.dna.push(DnaTest {
            person: Some(me),
            company: "AncestryDNA".into(),
            regions: parse_regions("England & Northwestern Europe 41%\nScotland 19%\nIreland 14%\nGermanic Europe 11%\nSweden & Denmark 6%\nNorway 4%\nFrance 3%\nBaltics 2%"),
            matches: vec![
                DnaMatch { name: "Margaret Ellis".into(), cm: Some(1702.0), segments: Some(48), longest: Some(152.0), predicted: "Close family".into(), side: "Maternal".into(), ..Default::default() },
                DnaMatch { name: "R. Walker".into(), cm: Some(866.0), segments: Some(31), longest: Some(98.0), predicted: "1st-2nd cousin".into(), side: "Paternal".into(), ..Default::default() },
                DnaMatch { name: "jbrooks1952".into(), cm: Some(214.0), segments: Some(11), longest: Some(41.0), predicted: "2nd-3rd cousin".into(), ..Default::default() },
                DnaMatch { name: "Karen Lind".into(), cm: Some(58.0), segments: Some(4), longest: Some(22.0), predicted: "4th-6th cousin".into(), side: "Maternal".into(), ..Default::default() },
                DnaMatch { name: "T.M.".into(), cm: Some(21.0), segments: Some(2), longest: Some(13.0), predicted: "5th-8th cousin".into(), ..Default::default() },
            ],
            ..Default::default()
        });
        let deep = db.people.keys().copied().max_by_key(|id| dnaline::direct_line(&db, *id, true).len()).unwrap();
        db.dna.push(DnaTest {
            person: Some(deep),
            company: "FamilyTreeDNA".into(),
            kind: 1,
            line: LineTest {
                haplogroup: "R-FGC11134".into(),
                level: "Y-37".into(),
                markers: dnaline::parse_markers("DYS393,DYS390,DYS19,DYS391,DYS385,DYS426,DYS388,DYS439,DYS389I,DYS392,DYS389II,DYS458\n13,24,14,11,11-14,12,12,12,13,13,29,17"),
                mutations: String::new(),
                path: "R-M269 > R-L23 > R-L51 > R-P310 > R-L151 > R-P312 > R-L21 > R-DF13".into(),
                matches: vec![
                    LineMatch { name: "D. Harwood".into(), distance: Some(1), compared: "37".into(), haplogroup: "R-FGC11134".into(), ancestor: "John Harwood, b. 1788 Yorkshire".into(), ..Default::default() },
                    LineMatch { name: "M. Harward".into(), distance: Some(3), compared: "37".into(), haplogroup: "R-M269".into(), ancestor: "Thomas Harward, b. 1720".into(), ..Default::default() },
                ],
            },
            ..Default::default()
        });
        db.sample = false;
        std::fs::write(std::env::temp_dir().join("gr-dna-tree.json"), serde_json::to_string(&db).unwrap()).unwrap();
    }

    #[test]
    fn old_trees_load_without_dna() {
        let db: Db = serde_json::from_str("{\"people\":{},\"fams\":{}}").unwrap();
        assert!(db.dna.is_empty());
        let mut db = Db::default();
        db.dna.push(DnaTest { company: "23andMe".into(), regions: vec![Region { name: "Ireland".into(), pct: 40.0, ..Default::default() }], matches: vec![DnaMatch { name: "Ann".into(), cm: Some(99.0), ..Default::default() }], ..Default::default() });
        let back: Db = serde_json::from_str(&serde_json::to_string(&db).unwrap()).unwrap();
        assert!(back.dna == db.dna);
    }
}
