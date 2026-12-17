//! The words inside documents, so searches find them: PDFs, Word and OpenDocument files,
//! spreadsheets, RTF, text and saved web pages.
//!
//! Reading a long PDF takes a moment, so it is done once, on a thread of its own, and the words
//! are kept in a folder of the program's own ("words"). They are not part of the tree: the folder
//! can be deleted at any time, and is filled again when needed. A scan is a picture of a page and
//! has no words to find; its transcription is searched instead.

use super::*;
use std::sync::atomic::AtomicUsize;

/// No more than this is kept of one file (about 600 pages).
const MOST: usize = 2_000_000;

/// The words of one file, as written and in small letters for searching.
pub(crate) struct Doc {
    pub(crate) text: String,
    pub(crate) low: String,
}

/// File name to its words; None while it waits to be read.
pub(crate) type Docs = HashMap<String, Option<Arc<Doc>>>;

/// For each media folder (each tree has its own), what is in its files.
fn known() -> &'static Mutex<HashMap<PathBuf, Docs>> {
    static K: std::sync::OnceLock<Mutex<HashMap<PathBuf, Docs>>> = std::sync::OnceLock::new();
    K.get_or_init(Default::default)
}

/// Files still to be read.
static WAITING: AtomicUsize = AtomicUsize::new(0);

pub(crate) fn waiting() -> usize {
    WAITING.load(Ordering::Relaxed)
}

/// Can this kind of file have words inside?
pub(crate) fn readable(file: &str) -> bool {
    matches!(ext_of(file).as_str(), "pdf" | "doc" | "docx" | "odt" | "pages" | "key" | "numbers" | "xls" | "xlsx" | "ods" | "rtf" | "txt" | "md" | "csv" | "tsv" | "htm" | "html" | "mht" | "mhtml" | "webarchive")
}

/// What is known of this tree's files so far.
pub(crate) fn docs() -> Docs {
    known().lock().ok().and_then(|k| k.get(&media_dir()).cloned()).unwrap_or_default()
}

/// Read whatever has not been read yet, in the background. Cheap to call again.
pub(crate) fn read_all(db: &Db, ctx: &egui::Context) {
    let dir = media_dir();
    let all: Vec<String>;
    let todo: Vec<(String, PathBuf)> = {
        let Ok(mut k) = known().lock() else { return };
        let have = k.entry(dir.clone()).or_default();
        all = media_in_use(db).into_iter().filter(|f| readable(f)).collect();
        let mut v: Vec<String> = all.iter().filter(|f| !have.contains_key(*f)).cloned().collect();
        v.sort();
        have.extend(v.iter().map(|f| (f.clone(), None)));
        v.into_iter().map(|f| (f.clone(), mfile(&f))).collect()
    };
    if todo.is_empty() {
        return;
    }
    WAITING.fetch_add(todo.len(), Ordering::Relaxed);
    // each tree has its own folder of words, so that what is no longer wanted can be told
    let (keep, ctx) = (data_dir().join("words").join(format!("{:016x}", number(&dir))), ctx.clone());
    let all: Vec<PathBuf> = all.iter().map(|f| mfile(f)).collect();
    let n = todo.len();
    let started = std::thread::Builder::new().name("words".into()).stack_size(16 << 20).spawn(move || {
        forget_others(&keep, &all);
        for (f, p) in todo {
            let text = kept_or_read(&p, &keep);
            let low = text.to_lowercase();
            if let Ok(mut k) = known().lock() {
                k.entry(dir.clone()).or_default().insert(f, Some(Arc::new(Doc { text, low })));
            }
            WAITING.fetch_sub(1, Ordering::Relaxed);
            ctx.request_repaint();
        }
    });
    if started.is_err() {
        WAITING.fetch_sub(n, Ordering::Relaxed);
    }
}

fn number(x: &impl std::hash::Hash) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    x.hash(&mut h);
    h.finish()
}

/// What the words of this file are kept under. It changes when the file does.
fn note_name(p: &Path) -> Option<String> {
    let m = std::fs::metadata(p).ok()?;
    Some(format!("{:016x}.txt", number(&(p, m.len(), m.modified().ok()))))
}

/// Remove the words of files that were deleted or changed: nothing of them should stay behind.
fn forget_others(keep: &Path, files: &[PathBuf]) {
    let Ok(rd) = std::fs::read_dir(keep) else { return };
    let want: HashSet<String> = files.iter().filter_map(|p| note_name(p)).collect();
    for e in rd.flatten() {
        let n = e.file_name().to_string_lossy().to_string();
        if n.len() == 20 && n.ends_with(".txt") && !want.contains(&n) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// The words kept from last time if the file has not changed, or read now and kept.
fn kept_or_read(p: &Path, dir: &Path) -> String {
    let Some(name) = note_name(p) else { return String::new() };
    let note = dir.join(name);
    if let Ok(t) = std::fs::read_to_string(&note) {
        return t;
    }
    let t = read(p);
    if std::fs::create_dir_all(dir).is_ok() {
        let _ = std::fs::write(&note, &t);
    }
    t
}

/// Read the words in a file. Nothing, rather than an error, when they cannot be read.
pub(crate) fn read(p: &Path) -> String {
    let name = p.to_string_lossy().to_string();
    if std::fs::metadata(p).map_or(true, |m| m.len() > 300 << 20) {
        return String::new();
    }
    let t = match ext_of(&name).as_str() {
        "pdf" => pdf(p),
        "ods" => zipped(p, &["content.xml"]),
        "xlsx" => zipped(p, &["xl/sharedStrings.xml"]),
        _ => {
            let hook = quiet();
            let r = std::panic::catch_unwind(|| crate::docread::words(p));
            drop(hook);
            r.unwrap_or_default()
        }
    };
    tidy(&t)
}

/// One space between words, and no more than is worth keeping.
fn tidy(t: &str) -> String {
    let mut out = String::with_capacity(t.len().min(MOST));
    for w in t.split(|c: char| c.is_whitespace() || c.is_control()).filter(|w| !w.is_empty()) {
        if out.len() + w.len() > MOST {
            break;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    out
}

fn pdf(p: &Path) -> String {
    let Ok(b) = std::fs::read(p) else { return String::new() };
    // a damaged PDF can make the reader give up in a hurry: that must not stop the others
    let hook = quiet();
    let r = std::panic::catch_unwind(|| pdf_extract::extract_text_from_mem(&b));
    drop(hook);
    match r {
        Ok(Ok(t)) => t,
        _ => String::new(),
    }
}

thread_local!(static QUIET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) });

pub(crate) struct Quiet;

impl Drop for Quiet {
    fn drop(&mut self) {
        QUIET.with(|q| q.set(false));
    }
}

/// While this is held, a failure on this thread is expected, and not worth telling anyone.
pub(crate) fn quiet() -> Quiet {
    QUIET.with(|q| q.set(true));
    Quiet
}

pub(crate) fn is_quiet() -> bool {
    QUIET.with(|q| q.get())
}

/// The text of XML files inside a zip, which is what modern documents are.
fn zipped(p: &Path, parts: &[&str]) -> String {
    use std::io::Read;
    let Ok(f) = std::fs::File::open(p) else { return String::new() };
    let Ok(mut z) = zip::ZipArchive::new(std::io::BufReader::new(f)) else { return String::new() };
    let mut out = String::new();
    for n in parts {
        let Ok(e) = z.by_name(n) else { continue };
        let mut b = Vec::new();
        // a small zip can hold something enormous
        if e.take(64 << 20).read_to_end(&mut b).is_ok() {
            xml(&String::from_utf8_lossy(&b), &mut out);
        }
    }
    out
}

/// Text between the tags. Only the ends of paragraphs, cells, lines and tabs part words: one word
/// is often split over several runs.
fn xml(s: &str, out: &mut String) {
    let mut rest = s;
    while let Some(i) = rest.find('<') {
        out.push_str(&entities(&rest[..i]));
        let Some(j) = rest[i..].find('>') else { return };
        let tag = &rest[i + 1..i + j];
        let name = tag.trim_start_matches('/').split([' ', '/', '\n', '\t', '\r']).next().unwrap_or("");
        let ends = tag.starts_with('/') || tag.ends_with('/');
        if ends && matches!(name, "w:p" | "w:tab" | "w:br" | "w:tc" | "w:cr" | "text:p" | "text:h" | "text:tab" | "text:line-break" | "text:s" | "table:table-cell" | "si") {
            out.push(' ');
        }
        rest = &rest[i + j + 1..];
    }
}

pub(crate) fn entities(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(j) = rest.find(';').filter(|j| *j < 12) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let e = &rest[1..j];
        let c = match e {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => e.strip_prefix('#').and_then(|n| match n.strip_prefix(['x', 'X']) {
                Some(h) => u32::from_str_radix(h, 16).ok(),
                None => n.parse().ok(),
            }).and_then(char::from_u32),
        };
        match c {
            Some(c) => out.push(c),
            None => out.push_str(&rest[..=j]),
        }
        rest = &rest[j + 1..];
    }
    out + rest
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn dir(n: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("gr-words-{n}-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&d);
        d
    }

    fn zip_with(p: &Path, name: &str, body: &str) {
        let mut z = zip::ZipWriter::new(std::fs::File::create(p).unwrap());
        z.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        z.write_all(body.as_bytes()).unwrap();
        z.finish().unwrap();
    }

    #[test]
    fn words_are_found_in_every_kind_of_document() {
        let d = dir("kinds");
        // one word in three runs stays one word
        zip_with(&d.join("a.docx"), "word/document.xml", "<w:document><w:body><w:p><w:r><w:t>Duncan Mac</w:t></w:r><w:r><w:t>kin</w:t></w:r><w:r><w:t>tosh &amp; sons</w:t></w:r></w:p><w:p><w:r><w:t>of Moy</w:t></w:r></w:p></w:body></w:document>");
        assert_eq!(read(&d.join("a.docx")), "Duncan Mackintosh & sons of Moy");
        zip_with(&d.join("b.odt"), "content.xml", "<office:text><text:h>Will</text:h><text:p>I leave my <text:span>mill</text:span></text:p></office:text>");
        assert_eq!(read(&d.join("b.odt")), "Will I leave my mill");
        zip_with(&d.join("c.xlsx"), "xl/sharedStrings.xml", "<sst><si><t>Elko</t></si><si><t>Nevada</t></si></sst>");
        assert_eq!(read(&d.join("c.xlsx")), "Elko Nevada");
        std::fs::write(d.join("d.rtf"), br"{\rtf1\ansi{\fonttbl{\f0 Helvetica;}}{\*\generator Word;}\f0\fs24 Ren\'e9 went to \u321?\'f3d\'9f.\par Next line}").unwrap();
        let t = read(&d.join("d.rtf"));
        assert!(t.starts_with("René went to Łód") && t.ends_with("Next line") && !t.contains("Helvetica") && !t.contains("Word"), "{t}");
        std::fs::write(d.join("e.html"), "<html><body><p>Saved&nbsp;page</p></body></html>").unwrap();
        assert!(read(&d.join("e.html")).contains("page"));
        let _ = std::fs::remove_dir_all(d);
    }

    #[test]
    fn words_are_found_in_a_pdf_and_a_broken_one_does_no_harm() {
        let d = dir("pdf");
        let mut sc = crate::pdfout::Scene { w: 400.0, h: 200.0, ..Default::default() };
        sc.text(20.0, 50.0, 12.0, crate::pdfout::Face::Serif, [0; 3], "Passenger list of the ship Baltic");
        sc.text(20.0, 80.0, 12.0, crate::pdfout::Face::Sans, [0; 3], "Łukasz Åberg");
        let b = crate::pdfout::write(&sc, &[], "t", crate::pdfout::Sheets::One).unwrap();
        std::fs::write(d.join("a.pdf"), &b).unwrap();
        let t = read(&d.join("a.pdf"));
        assert!(t.contains("Passenger list of the ship Baltic") && t.contains("Łukasz"), "{t}");
        for cut in [10, 200, b.len() / 2, b.len() - 40] {
            std::fs::write(d.join("b.pdf"), &b[..cut]).unwrap();
            let _ = read(&d.join("b.pdf"));
        }
        std::fs::write(d.join("c.docx"), b"not a zip").unwrap();
        assert_eq!(read(&d.join("c.docx")), "");
        // the words are kept, and used again
        let keep = d.join("words");
        assert_eq!(kept_or_read(&d.join("a.pdf"), &keep), t);
        assert_eq!(std::fs::read_dir(&keep).unwrap().count(), 1);
        assert_eq!(kept_or_read(&d.join("a.pdf"), &keep), t);
        // and go when the file is no longer in the tree
        forget_others(&keep, &[d.join("a.pdf")]);
        assert_eq!(std::fs::read_dir(&keep).unwrap().count(), 1);
        forget_others(&keep, &[]);
        assert_eq!(std::fs::read_dir(&keep).unwrap().count(), 0);
        let _ = std::fs::remove_dir_all(d);
    }
}
