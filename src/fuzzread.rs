//! Damaged and random files fed to every file reader: none may crash or hang the program.
//! `FUZZ_N=2000 cargo test --release fuzz_every_reader -- --ignored --nocapture` for a long run;
//! the short version runs with the normal tests.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

fn zip_of(parts: &[(&str, &str)]) -> Vec<u8> {
    let mut w = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, text) in parts {
        w.start_file(*name, zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(text.as_bytes()).unwrap();
    }
    w.finish().unwrap().into_inner()
}

fn wav() -> Vec<u8> {
    let mut c = std::io::Cursor::new(Vec::new());
    {
        let spec = hound::WavSpec { channels: 1, sample_rate: 8000, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let mut w = hound::WavWriter::new(&mut c, spec).unwrap();
        for i in 0..4000 {
            w.write_sample(((i as f32 * 0.05).sin() * 9000.0) as i16).unwrap();
        }
        w.finalize().unwrap();
    }
    c.into_inner()
}

fn msg() -> Vec<u8> {
    let mut c = cfb::CompoundFile::create(std::io::Cursor::new(Vec::new())).unwrap();
    {
        let mut s = c.create_stream("/__substg1.0_0037001F").unwrap();
        for u in "Letter from Aunt Ruth".encode_utf16() {
            s.write_all(&u.to_le_bytes()).unwrap();
        }
    }
    {
        let mut s = c.create_stream("/__substg1.0_1000001F").unwrap();
        for u in "The Harwoods came from Kent.".encode_utf16() {
            s.write_all(&u.to_le_bytes()).unwrap();
        }
    }
    c.flush().unwrap();
    c.into_inner().into_inner()
}

/// One good example of each kind of file, with the name it is read under.
fn seeds() -> Vec<(&'static str, Vec<u8>)> {
    let docx = zip_of(&[
        ("[Content_Types].xml", "<Types/>"),
        ("word/document.xml", r#"<w:document xmlns:w="w"><w:body><w:p><w:pPr><w:pStyle w:val="Heading1"/><w:numPr><w:numId w:val="1"/></w:numPr></w:pPr><w:r><w:rPr><w:b/></w:rPr><w:t>Harwood family</w:t></w:r></w:p><w:tbl><w:tr><w:tc><w:p><w:r><w:t>1880</w:t></w:r></w:p></w:tc></w:tr></w:tbl></w:body></w:document>"#),
        ("word/numbering.xml", r#"<w:numbering xmlns:w="w"><w:abstractNum w:abstractNumId="0"><w:lvl w:ilvl="0"><w:numFmt w:val="upperRoman"/></w:lvl></w:abstractNum><w:num w:numId="1"><w:abstractNumId w:val="0"/></w:num></w:numbering>"#),
    ]);
    let odt = zip_of(&[("mimetype", "application/vnd.oasis.opendocument.text"), ("content.xml", r#"<office:document-content><office:body><office:text><text:h text:outline-level="1">Ellis</text:h><text:p>Born <text:span>1852</text:span></text:p><table:table><table:table-row><table:table-cell><text:p>x</text:p></table:table-cell></table:table-row></table:table></office:text></office:body></office:document-content>"#)]);
    let pages = zip_of(&[("Index/Document.iwa", "\x00\x05\x00\x00\x00\x08\x01\x12\x01a")]);
    let ods = zip_of(&[("mimetype", "application/vnd.oasis.opendocument.spreadsheet"), ("content.xml", r#"<office:document-content><office:body><office:spreadsheet><table:table table:name="A"><table:table-row><table:table-cell office:value-type="string"><text:p>Name</text:p></table:table-cell><table:table-cell office:value-type="float" office:value="3"/></table:table-row></table:table></office:spreadsheet></office:body></office:document-content>"#)]);
    let rtf = br"{\rtf1\ansi\deff0{\fonttbl{\f0 Times;}}{\colortbl;\red255\green0\blue0;}\pard\b Harwood\b0\par\'e9t\'e9 \u233? {\*\pict 0102}\trowd\cellx100 a\cell\row}".to_vec();
    let eml = b"From: =?UTF-8?B?UnV0aA==?= <ruth@example.com>\r\nSubject: =?ISO-8859-1?Q?Caf=E9?=\r\nDate: Mon, 3 Feb 2025 10:00:00 +0000\r\nContent-Type: multipart/mixed; boundary=\"b\"\r\n\r\n--b\r\nContent-Type: text/html; charset=utf-8\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\n<p>Hello =C3=A9</p>\r\n--b\r\nContent-Type: image/jpeg; name*=UTF-8''photo.jpg\r\nContent-Transfer-Encoding: base64\r\n\r\n/9j/4AAQ\r\n--b--\r\n".to_vec();
    let mut mbox = b"From ruth Mon Feb  3 10:00:00 2025\n".to_vec();
    mbox.extend_from_slice(&eml);
    mbox.extend_from_slice(b"\nFrom bob Tue Feb  4 10:00:00 2025\nSubject: Two\n\nBody\n>From here\n");
    let html = b"<html><head><style>p{}</style><script>x()</script></head><body><h1>Ellis</h1><p>a &amp; b &#233; &eacute;<br>c</p><table><tr><td>1</td></tr></table></body></html>".to_vec();
    let csv = b"Name,Born,Place\n\"Harwood, John\",1801,\"Kent\"\"\"\nAnn,,\n".to_vec();
    // the reference with a change, a missing base and an unread one, 60 to a line as in a real file
    let mut bases: Vec<u8> = include_str!("../assets/rcrs.txt").bytes().filter(|c| c.is_ascii_alphabetic()).collect();
    bases[72] = b'G';
    bases.remove(522);
    bases[16000] = b'N';
    let mut fasta = b">sample mtFull\n".to_vec();
    for line in bases.chunks(60) {
        fasta.extend_from_slice(line);
        fasta.push(b'\n');
    }
    let ystr = b"DYS393,DYS390,DYS19,DYS391,DYS385\n13,24,14,11,11-14\n".to_vec();
    let origins = b"Region,Percent\nEngland & Wales,45%\nScotland,<2%\nIreland,30.5\n".to_vec();
    let aq = std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/aq-sample-7people.aqz")).unwrap_or_default();
    let ged = b"0 HEAD\n1 CHAR UTF-8\n0 @I1@ INDI\n1 NAME John /Harwood/\n1 BIRT\n2 DATE ABT 1801\n2 PLAC Kent\n1 FAMS @F1@\n0 @F1@ FAM\n1 HUSB @I1@\n1 CHIL @I2@\n0 TRLR\n".to_vec();
    let mut v = vec![
        ("a.docx", docx.clone()),
        ("a.odt", odt),
        ("a.pages", pages),
        ("a.ods", ods),
        ("a.xlsx", docx),
        ("a.rtf", rtf),
        ("a.eml", eml),
        ("a.mbox", mbox),
        ("a.msg", msg()),
        ("a.doc", msg()),
        ("a.html", html),
        ("a.csv", csv),
        ("a.txt", b"Plain words, caf\xe9.".to_vec()),
        ("a.wav", wav()),
        ("a.fasta", fasta),
        ("a.ystr", ystr),
        ("a.origins", origins),
        ("a.ged", ged),
        ("a.record", crate::familyrecord::family_record(&crate::genealogy::sample()).into_bytes()),
    ];
    if !aq.is_empty() {
        v.push(("a.aqz", aq));
    }
    v
}

fn damage(r: &mut Rng, b: &[u8]) -> Vec<u8> {
    let mut v = b.to_vec();
    match r.below(6) {
        0 => {
            // truncated
            v.truncate(r.below(v.len() + 1));
        }
        1 => {
            // random bytes changed
            for _ in 0..1 + r.below(12) {
                if !v.is_empty() {
                    let i = r.below(v.len());
                    v[i] = r.next() as u8;
                }
            }
        }
        2 => {
            // a stretch repeated, to make lengths and counts disagree
            if v.len() > 4 {
                let a = r.below(v.len());
                let n = 1 + r.below((v.len() - a).min(64));
                let piece = v[a..a + n].to_vec();
                for _ in 0..1 + r.below(50) {
                    v.splice(a..a, piece.iter().cloned());
                }
            }
        }
        3 => {
            // big numbers put in
            if v.len() > 4 {
                let i = r.below(v.len() - 4);
                v[i..i + 4].copy_from_slice(&[0xFF, 0xFF, 0xFF, 0x7F]);
            }
        }
        4 => {
            // nothing but noise
            v = (0..r.below(4000)).map(|_| r.next() as u8).collect();
        }
        _ => {
            // deep nesting
            let open: &[u8] = [b"{".as_slice(), b"<a>", b"(", b"[", b"\x0a"][r.below(5)];
            let i = r.below(v.len() + 1);
            let many: Vec<u8> = open.iter().cycle().take(open.len() * 20000).cloned().collect();
            v.splice(i..i, many);
        }
    }
    v
}

fn read_every_way(name: &str, b: &[u8], path: &Path) {
    let text = String::from_utf8_lossy(b);
    match name.rsplit('.').next().unwrap_or("") {
        "eml" => {
            let _ = crate::research::parse_eml(b);
        }
        "mbox" => {
            for m in crate::research::split_mbox(b) {
                let _ = crate::research::parse_eml(&m);
            }
        }
        "msg" => {
            let _ = crate::research::parse_msg(b);
        }
        "rtf" => {
            let _ = crate::docread::rtf(b);
        }
        "html" => {
            let _ = crate::research::html_to_text(&text);
        }
        "fasta" => {
            let _ = crate::mtseq::from_file_text(&text);
            let _ = crate::mtseq::differences(&crate::mtseq::fasta_bases(&text));
        }
        "ystr" => {
            let m = crate::dnaline::parse_markers(&text);
            let _ = crate::dnaline::ftdna_panels(&m);
        }
        "origins" => {
            let _ = crate::dna::parse_regions(&text);
            let rows = crate::dna::parse_csv(&text);
            if let Some(h) = rows.first() {
                let _ = crate::dna::rows_to_matches(&rows, &crate::dna::guess_map(h));
            }
        }
        "xlsx" => {
            let _ = crate::dna::xlsx_rows(b);
        }
        "aqz" => {
            let _ = crate::aq::to_gedcom(b);
        }
        "ged" => {
            let _ = crate::gedcom::parse_ged_report(&text);
        }
        "record" => {
            let _ = crate::recordread::to_db(&text);
        }
        "wav" => {
            let _ = crate::soundlook::Inside::read(path);
        }
        _ => {}
    }
    // and as a file, the way the program opens it
    let _ = crate::docread::read(path);
    let _ = crate::docread::words(path);
    let _ = crate::filewords::read(path);
    if matches!(name.rsplit('.').next(), Some("eml" | "mbox" | "msg" | "html" | "txt" | "docx" | "rtf")) {
        let _ = crate::research::items_from_file(path);
    }
}

fn run(n: usize) -> Vec<String> {
    let dir: PathBuf = std::env::temp_dir().join(format!("gr-fuzz-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    let mut problems = Vec::new();
    let mut r = Rng(0x9E37_79B9_7F4A_7C15);
    let quiet = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    for (name, seed) in seeds() {
        // the good file first: it must read
        for k in 0..=n {
            let b = if k == 0 { seed.clone() } else { damage(&mut r, &seed) };
            let path = dir.join(name);
            std::fs::write(&path, &b).unwrap();
            let t = Instant::now();
            let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| read_every_way(name, &b, &path))).is_ok();
            let took = t.elapsed();
            if !ok || took > Duration::from_secs(3) {
                let keep = dir.join(format!("bad-{k}-{name}"));
                let _ = std::fs::write(&keep, &b);
                problems.push(format!("{name} #{k}: {} ({} bytes, {:.1}s) kept as {}", if ok { "slow" } else { "crashed" }, b.len(), took.as_secs_f32(), keep.display()));
            }
        }
    }
    std::panic::set_hook(quiet);
    problems
}

/// The good examples really are read, so the damaged ones test something.
#[test]
fn the_good_examples_are_read() {
    let _g = crate::home_lock();
    let dir = std::env::temp_dir().join(format!("gr-fuzz-good-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    for (name, b) in seeds() {
        let p = dir.join(name);
        std::fs::write(&p, &b).unwrap();
        let words = crate::docread::words(&p);
        let want = match name {
            "a.docx" | "a.rtf" => Some("Harwood"),
            "a.odt" | "a.html" => Some("Ellis"),
            "a.eml" => Some("Hello"),
            "a.msg" => Some("Aunt Ruth"),
            "a.csv" => Some("Kent"),
            _ => None,
        };
        if let Some(w) = want {
            assert!(words.contains(w), "{name}: {words:?}");
        }
    }
    let s = seeds();
    let get = |n: &str| s.iter().find(|x| x.0 == n).map(|x| x.1.clone()).unwrap();
    assert!(crate::research::parse_msg(&get("a.msg")).unwrap().subject.contains("Aunt Ruth"));
    assert_eq!(crate::research::split_mbox(&get("a.mbox")).len(), 2);
    assert!(!crate::dna::parse_regions(&String::from_utf8_lossy(&get("a.origins"))).is_empty());
    assert!(crate::dnaline::parse_markers(&String::from_utf8_lossy(&get("a.ystr"))).len() >= 4);
    assert!(crate::mtseq::from_file_text(&String::from_utf8_lossy(&get("a.fasta"))).is_ok());
    if let Some(a) = s.iter().find(|x| x.0 == "a.aqz") {
        assert!(crate::aq::to_gedcom(&a.1).is_ok());
    }
    let p = dir.join("a.wav");
    std::fs::write(&p, get("a.wav")).unwrap();
    assert!(crate::soundlook::Inside::read(&p).long.is_some());
}

#[test]
fn damaged_files_never_crash_a_reader() {
    let _g = crate::home_lock();
    let p = run(40);
    assert!(p.is_empty(), "{}", p.join("\n"));
}

#[test]
#[ignore]
fn fuzz_every_reader() {
    let _g = crate::home_lock();
    let n = std::env::var("FUZZ_N").ok().and_then(|s| s.parse().ok()).unwrap_or(1000);
    let p = run(n);
    println!("{} problems", p.len());
    for x in &p {
        println!("{x}");
    }
    assert!(p.is_empty());
}
