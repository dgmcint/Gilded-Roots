//! The photo book maker (Reports > Photo book): a coffee table book of one family, filled in from
//! the tree and designed in the browser.
//!
//! The book's pages are one web page built into the program (assets/photobook). The program gives
//! it the family and the photos, and takes back the choices made there, through a small private
//! server that only this computer can reach: it listens on 127.0.0.1, at an address with a random
//! key in it, and only while Gilded Roots is open. Nothing goes over the internet.
//!
//! What was chosen for a book is kept in `books/person-<id>` beside the tree, with any pictures
//! added in the book itself. The tree is never changed by the book.

use super::*;
use std::net::{TcpListener, TcpStream};

/// The book maker's page, deflated (made by tools/photobook, see assets/photobook/README.md).
static PAGE: &[u8] = include_bytes!("../assets/photobook/photobook.html.z");

/// The largest saved book and the largest added picture taken from the page.
const MAX_BOOK: usize = 32 * 1024 * 1024;
const MAX_PICTURE: usize = 120 * 1024 * 1024;

/// Where the photo books of the open tree are kept.
pub(crate) fn books_dir() -> PathBuf {
    data_dir().join("books")
}

/// What the server hands out for the book that is open.
struct Shelf {
    key: String,
    page: Vec<u8>,
    /// The photos of the family, as files (by number), and the part of each to show.
    photos: Vec<(PathBuf, Option<[f32; 4]>)>,
    dir: PathBuf,
}

/// The server, once started: its port, and the books opened since (newest last; older pages may
/// still be open in the browser).
static SERVER: Mutex<Option<(u16, Arc<Mutex<Vec<Arc<Shelf>>>>)>> = Mutex::new(None);

/// A key nobody could guess, from the same random source the standard library uses for hash maps.
fn random_key() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut s = String::new();
    for i in 0..3u64 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(i);
        let _ = write!(s, "{:016x}", h.finish());
    }
    s
}

/// The people a book about `root` can show: their family and spouses' families, back eight
/// generations, with the children at each step, and down four.
pub(crate) fn book_people(db: &Db, root: u32) -> BTreeSet<u32> {
    let mut out = BTreeSet::new();
    let couple = |id: u32| -> Vec<u32> {
        let mut v = vec![id];
        for f in db.fams.values().filter(|f| f.h == Some(id) || f.w == Some(id)) {
            v.extend([f.h, f.w].into_iter().flatten());
        }
        v
    };
    for start in couple(root) {
        for (a, d) in db.ancestors(start) {
            if d <= 8 {
                out.insert(a);
            }
        }
    }
    // everyone in the families those people made, and the spouses of their children
    let mut down: Vec<(u32, u32)> = vec![(root, 0)];
    let up: Vec<u32> = out.iter().copied().collect();
    for f in db.fams.values() {
        if f.h.map_or(false, |x| up.contains(&x)) || f.w.map_or(false, |x| up.contains(&x)) {
            out.extend([f.h, f.w].into_iter().flatten());
            out.extend(f.kids.iter().copied());
        }
    }
    let mut seen = HashSet::new();
    while let Some((id, d)) = down.pop() {
        if d > 4 || !seen.insert(id) {
            continue;
        }
        out.insert(id);
        for f in db.fams.values().filter(|f| f.h == Some(id) || f.w == Some(id)) {
            out.extend([f.h, f.w].into_iter().flatten());
            down.extend(f.kids.iter().map(|k| (*k, d + 1)));
        }
    }
    out.retain(|i| db.people.contains_key(i));
    out
}

/// A picture's width and height as it is shown (a phone photo may be stored on its side).
fn picture_size(p: &Path) -> Option<(u32, u32)> {
    use image::{metadata::Orientation::*, ImageDecoder};
    let mut d = image::ImageReader::open(p).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
    let (w, h) = d.dimensions();
    Some(match d.orientation() {
        Ok(Rotate90 | Rotate270 | Rotate90FlipH | Rotate270FlipH) => (h, w),
        _ => (w, h),
    })
}

/// The family as the page wants it, and the photo files it refers to by number.
/// An LDS ordinance's temple, for the book (None for any other event).
fn ordinance(e: &Event) -> Option<String> {
    (crate::importopts::is_lds(e) && !e.temp.trim().is_empty()).then(|| crate::temples::temple_name(e.temp.trim()).map_or(e.temp.trim().to_string(), |t| format!("{} Temple", t)))
}

pub(crate) fn book_data(db: &Db, root: u32) -> (serde_json::Value, Vec<(PathBuf, Option<[f32; 4]>)>) {
    use serde_json::{json, Map, Value};
    let ids = book_people(db, root);
    let mut photos: Vec<(PathBuf, Option<[f32; 4]>)> = Vec::new();
    let mut known: HashMap<String, Option<Value>> = HashMap::new();
    // the photos that are really there, each once, with its size
    let mut media = |list: &[Media]| -> Vec<Value> {
        let mut v = Vec::new();
        for m in list {
            if m.file.is_empty() || !is_image(&m.file) {
                continue;
            }
            let got = known.entry(m.file.clone()).or_insert_with(|| {
                let path = safe_media_path(&m.file)?;
                let (w, h) = picture_size(&path)?;
                photos.push((path, None));
                Some(json!({"id": format!("m:{}", m.file), "src": format!("photo/{}", photos.len() - 1), "w": w, "h": h}))
            });
            if let Some(g) = got {
                let mut g = g.clone();
                g["caption"] = json!(m.caption.trim());
                v.push(g);
            }
        }
        v
    };
    let mut people = Map::new();
    let mut crops: Vec<(u32, String, [f32; 4])> = Vec::new();
    for id in &ids {
        let p = &db.people[id];
        let mut notes = p.notes.trim().to_string();
        for r in &p.note_refs {
            if let Some(n) = db.notes.get(r) {
                if !notes.is_empty() {
                    notes.push_str("\n\n");
                }
                notes.push_str(n.text.trim());
            }
        }
        let events: Vec<Value> = p.events.iter().map(|e| json!({"kind": if e.typ.is_empty() { &e.kind } else { &e.typ }, "date": e.date, "place": e.place, "val": ordinance(e).unwrap_or_else(|| e.val.clone())})).collect();
        let pics = media(&p.media);
        let mut one = json!({
            "name": if p.name.trim().is_empty() { display_name(p) } else { styled_name_as(p, 0) }, "given": p.given, "surname": p.surname, "sex": p.sex, "nick": p.nick,
            "bd": p.bd, "bp": p.bp, "dd": p.dd, "dp": p.dp, "bud": p.bud, "bup": p.bup,
            "living": p.living, "dead": !p.living, "notes": notes, "events": events, "media": pics, "portrait": "",
        });
        // the portrait: a tagged face, the chosen portrait, or else the first photo
        let pick = p
            .face_portrait
            .as_ref()
            .filter(|f| db.people.get(&f.owner).map_or(false, |o| !o.living || p.living) && is_image(&f.file))
            .map(|f| (f.file.clone(), f.r))
            .or_else(|| (!p.portrait.is_empty() && is_image(&p.portrait)).then(|| (p.portrait.clone(), p.portrait_crop.unwrap_or([0.0, 0.0, 1.0, 1.0]))));
        if let Some((file, r)) = pick {
            crops.push((*id, file, r));
        } else if let Some(m) = one["media"].get(0).cloned() {
            one["portrait"] = m["src"].clone();
            one["portraitId"] = m["id"].clone();
        }
        people.insert(id.to_string(), one);
    }
    // a couple's sealing belongs to the family; in the book it is told with each of them
    for f in db.fams.values() {
        for e in f.events.iter().filter(|e| crate::importopts::is_lds(e)) {
            let one = json!({"kind": e.kind, "date": e.date, "place": e.place, "val": ordinance(e).unwrap_or_default()});
            for i in [f.h, f.w].into_iter().flatten().filter(|i| ids.contains(i) && !db.people[i].living) {
                if let Some(v) = people.get_mut(&i.to_string()).and_then(|p| p["events"].as_array_mut()) {
                    v.push(one.clone());
                }
            }
        }
    }
    let mut fams = Map::new();
    for (fid, f) in db.fams.iter() {
        let near = f.h.map_or(false, |x| ids.contains(&x)) || f.w.map_or(false, |x| ids.contains(&x));
        if !near {
            continue;
        }
        let s = |x: Option<u32>| x.filter(|i| ids.contains(i)).map(|i| i.to_string());
        let mut stories = Vec::new();
        for p in [f.h, f.w].into_iter().flatten().filter_map(|i| db.people.get(&i)) {
            for m in p.media.iter().filter(|m| ext_of(&m.file) == "txt") {
                let text = safe_media_path(&m.file).and_then(|q| std::fs::read_to_string(q).ok()).map(|t| notes::public_text(&t)).unwrap_or_default();
                if !text.trim().is_empty() && text.len() < 200_000 {
                    stories.push(json!({"title": if m.caption.trim().is_empty() { m.name.trim() } else { m.caption.trim() }, "text": text.trim()}));
                }
            }
        }
        fams.insert(
            fid.to_string(),
            json!({"h": s(f.h), "w": s(f.w), "md": f.md, "mp": f.mp, "kids": f.kids.iter().filter(|k| ids.contains(k)).map(|k| k.to_string()).collect::<Vec<_>>(), "notes": f.notes, "stories": stories, "media": media(&f.media)}),
        );
    }
    for (id, file, r) in crops {
        let Some(path) = safe_media_path(&file) else { continue };
        if !path.is_file() {
            continue;
        }
        let whole = r[2] - r[0] >= 0.999 && r[3] - r[1] >= 0.999;
        photos.push((path, (!whole).then_some(r)));
        let one = &mut people[&id.to_string()];
        one["portrait"] = json!(format!("photo/{}", photos.len() - 1));
        one["portraitId"] = json!(format!("f:{}:{}", id, file));
    }
    let mut sources: BTreeSet<String> = BTreeSet::new();
    for id in &ids {
        let p = &db.people[id];
        for c in p.sources.iter().chain(p.events.iter().flat_map(|e| e.cites.iter())).chain(p.fx.values().flat_map(|e| e.cites.iter())) {
            let t = c.sid.and_then(|s| db.sources.get(&s)).map_or(c.text.trim(), |s| s.title.trim());
            if !t.is_empty() {
                sources.insert(t.to_string());
            }
        }
    }
    (json!({"people": people, "fams": fams, "sources": sources}), photos)
}

/// Stands in the page where the saved choices go. They are put in each time the page is asked for,
/// so refreshing the browser never brings back an older book.
const SAVED: &str = "\"saved\":\"@saved@\"";

/// Text that is safe inside the page's script: "<" is written as an escape, so no name or note in
/// the tree can end the script early.
fn in_script(v: &serde_json::Value) -> String {
    v.to_string().replace('<', "\\u003c").replace('\u{2028}', "\\u2028").replace('\u{2029}', "\\u2029")
}

/// The page with the choices saved so far.
fn with_saved(page: &[u8], dir: &Path) -> Vec<u8> {
    let read = |f: &str| std::fs::read(dir.join(f)).ok().and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok());
    let mut saved = read("book.json").unwrap_or(serde_json::Value::Null);
    // the printer's sizes have a file of their own: they are chosen in the browser while the book
    // may be open in its window, and neither may undo the other
    if let (Some(s), Some(p)) = (saved.get_mut("S").and_then(|s| s.as_object_mut()), read("printer.json")) {
        s.insert("prn".into(), p);
    }
    String::from_utf8_lossy(page).replacen(SAVED, &format!("\"saved\":{}", in_script(&saved)), 1).into_bytes()
}

/// The page for one book: the template with the family put in.
fn book_page(db: &Db, root: u32) -> (Vec<u8>, Vec<(PathBuf, Option<[f32; 4]>)>) {
    let html = miniz_oxide::inflate::decompress_to_vec(PAGE).unwrap_or_default();
    let html = String::from_utf8(html).unwrap_or_default();
    let (data, photos) = book_data(db, root);
    let gr = serde_json::json!({"data": data, "start": root.to_string(), "title": db.title, "saved": "@saved@", "language": crate::i18n::language()});
    let gr = in_script(&gr);
    (html.replacen("/*GILDED-ROOTS*/", &format!("window.GR={};", gr), 1).into_bytes(), photos)
}

impl App {
    /// Open the photo book of the selected person's family in the browser.
    pub(crate) fn open_photo_book(&mut self, root: u32) {
        let db = self.book_db();
        let dir = books_dir().join(format!("person-{}", root));
        let (page, photos) = book_page(&db, root);
        match lend(Shelf { key: random_key(), page, photos, dir }) {
            Ok(url) => {
                if !self.settings.book_browser && crate::bookwindow::open(&url) {
                    self.status = crate::i18n::tr("Opened the photo book in its own window. Keep Gilded Roots open while you work on it: your choices are saved with this tree.").to_string();
                    return;
                }
                open_url(&url);
                self.status = crate::i18n::tr("Opened the photo book in your browser. Keep Gilded Roots open while you work on it: your choices are saved with this tree.").to_string();
            }
            Err(e) => self.status = crate::i18n::trf("Could not open the photo book: {}", &["Could not open the photo book: ", ""], &[io_msg(&e)]),
        }
    }
}

/// Open a web address with the computer's own browser.
pub(crate) fn open_url(url: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", url]).spawn();
    #[cfg(not(windows))]
    open_path(Path::new(url));
}

/// Put a book on the server (starting it the first time) and give its address.
fn lend(shelf: Shelf) -> std::io::Result<String> {
    let mut g = SERVER.lock().unwrap_or_else(|e| e.into_inner());
    if g.is_none() {
        let l = TcpListener::bind(("127.0.0.1", 0))?;
        let port = l.local_addr()?.port();
        let shelves: Arc<Mutex<Vec<Arc<Shelf>>>> = Arc::default();
        let s2 = shelves.clone();
        std::thread::Builder::new().name("photo-book".into()).spawn(move || {
            for c in l.incoming().flatten() {
                let s = s2.clone();
                let _ = std::thread::Builder::new().name("photo-book-page".into()).spawn(move || {
                    let _ = answer(c, port, &s);
                });
            }
        })?;
        *g = Some((port, shelves));
    }
    let (port, shelves) = g.as_ref().unwrap();
    let url = format!("http://127.0.0.1:{}/{}/", port, shelf.key);
    let mut v = shelves.lock().unwrap_or_else(|e| e.into_inner());
    v.push(Arc::new(shelf));
    let n = v.len();
    if n > 6 {
        v.drain(..n - 6);
    }
    Ok(url)
}

fn reply(c: &mut TcpStream, code: &str, kind: &str, body: &[u8]) -> std::io::Result<()> {
    // the page may only use what this server gives it: nothing is fetched from anywhere else
    let csp = "default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src 'self' data: blob:; font-src data:; connect-src 'self' blob: data:; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";
    write!(c, "HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nX-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nCross-Origin-Resource-Policy: same-origin\r\nContent-Security-Policy: {}\r\nConnection: close\r\n\r\n", code, kind, body.len(), csp)?;
    c.write_all(body)?;
    c.flush()
}

fn image_kind(file: &Path) -> &'static str {
    match ext_of(&file.to_string_lossy()).as_str() {
        "jpg" | "jpeg" => "image/jpeg",
        "png" => "image/png",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "webp" => "image/webp",
        _ => "application/octet-stream",
    }
}

/// The part of a photo chosen as someone's portrait.
fn cropped(file: &Path, r: [f32; 4]) -> Option<Vec<u8>> {
    use image::ImageDecoder;
    let mut d = image::ImageReader::open(file).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
    let o = d.orientation().ok();
    let mut img = image::DynamicImage::from_decoder(d).ok()?;
    if let Some(o) = o {
        img.apply_orientation(o);
    }
    let (w, h) = (img.width() as f32, img.height() as f32);
    let at = |v: f32, m: f32| (v.clamp(0.0, 1.0) * m) as u32;
    let (x, y) = (at(r[0], w), at(r[1], h));
    let (cw, ch) = (at(r[2], w).saturating_sub(x).max(8), at(r[3], h).saturating_sub(y).max(8));
    let part = img.crop_imm(x, y, cw, ch).to_rgb8();
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 94).encode_image(&part).ok()?;
    Some(out)
}

/// The start of a picture file says what it really is, whatever its name.
fn picture_ext(b: &[u8]) -> Option<&'static str> {
    match b {
        [0xFF, 0xD8, 0xFF, ..] => Some("jpg"),
        [0x89, b'P', b'N', b'G', ..] => Some("png"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        _ => None,
    }
}

/// Answer one request from the page.
fn answer(mut c: TcpStream, port: u16, shelves: &Mutex<Vec<Arc<Shelf>>>) -> std::io::Result<()> {
    use std::io::Read;
    c.set_read_timeout(Some(std::time::Duration::from_secs(30)))?;
    c.set_write_timeout(Some(std::time::Duration::from_secs(60)))?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 16384];
    let head_end = loop {
        if let Some(i) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break i;
        }
        if buf.len() > 32 * 1024 {
            return reply(&mut c, "431 Too Large", "text/plain", b"");
        }
        let n = c.read(&mut chunk)?;
        if n == 0 {
            return Ok(());
        }
        buf.extend_from_slice(&chunk[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = head.split("\r\n");
    let mut first = lines.next().unwrap_or("").split(' ');
    let (method, path) = (first.next().unwrap_or("").to_string(), first.next().unwrap_or("").to_string());
    let header = |name: &str| head.split("\r\n").skip(1).find_map(|l| l.split_once(':').filter(|(k, _)| k.trim().eq_ignore_ascii_case(name)).map(|(_, v)| v.trim().to_string()));
    let me = format!("127.0.0.1:{}", port);
    // another website must not be able to reach this server by giving its own name this address,
    // nor send anything to it
    if header("host").as_deref() != Some(me.as_str()) || header("origin").map_or(false, |o| o != format!("http://{}", me)) {
        return reply(&mut c, "403 Forbidden", "text/plain", b"");
    }
    let mut parts = path.trim_start_matches('/').splitn(2, '/');
    let (key, rest) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let rest = rest.split('?').next().unwrap_or("");
    let found = shelves.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|s| s.key == key).cloned();
    let Some(shelf) = found else { return reply(&mut c, "404 Not Found", "text/plain; charset=utf-8", crate::i18n::tr("This photo book is closed. Open it again from Gilded Roots: Reports > Photo book.").as_bytes()) };
    match method.as_str() {
        "GET" => {
            if rest.is_empty() {
                return reply(&mut c, "200 OK", "text/html; charset=utf-8", &with_saved(&shelf.page, &shelf.dir));
            }
            let hit = if let Some((file, crop)) = rest.strip_prefix("photo/").and_then(|n| n.parse::<usize>().ok()).and_then(|n| shelf.photos.get(n)) {
                match crop.and_then(|r| cropped(file, r)) {
                    Some(b) => Some(("image/jpeg", b)),
                    None => std::fs::read(file).ok().map(|b| (image_kind(file), b)),
                }
            } else if let Some(n) = rest.strip_prefix("added/").filter(|n| added_name(n)) {
                let f = shelf.dir.join(n);
                std::fs::read(&f).ok().map(|b| (image_kind(&f), b))
            } else {
                None
            };
            match hit {
                Some((k, b)) => reply(&mut c, "200 OK", k, &b),
                None => reply(&mut c, "404 Not Found", "text/plain", b""),
            }
        }
        "POST" if header("origin").is_some() => {
            let len = header("content-length").and_then(|v| v.parse::<usize>().ok()).unwrap_or(0);
            let most = if rest == "save" { MAX_BOOK } else { MAX_PICTURE };
            if len == 0 || len > most {
                return reply(&mut c, "413 Too Large", "text/plain", b"");
            }
            let mut body = buf[head_end + 4..].to_vec();
            while body.len() < len {
                let n = c.read(&mut chunk)?;
                if n == 0 {
                    return Ok(());
                }
                body.extend_from_slice(&chunk[..n]);
            }
            body.truncate(len);
            let done = match rest {
                "save" => save_book(&shelf.dir, &body).map(|_| "ok".to_string()),
                "add" => add_picture(&shelf.dir, &body),
                "printer" => save_printer(&shelf.dir, &body).map(|_| "ok".to_string()),
                // Print in the book's own window: printing is done from the browser, which keeps
                // the page sizes book printers need
                "print" => {
                    open_url(&format!("http://{}/{}/#print", me, shelf.key));
                    Ok("ok".to_string())
                }
                _ => return reply(&mut c, "404 Not Found", "text/plain", b""),
            };
            match done {
                Ok(s) => reply(&mut c, "200 OK", "text/plain", s.as_bytes()),
                Err(e) => reply(&mut c, "500 Not Saved", "text/plain; charset=utf-8", e.as_bytes()),
            }
        }
        _ => reply(&mut c, "405 Not Allowed", "text/plain", b""),
    }
}

/// A name this program gave to an added picture, and nothing else.
fn added_name(n: &str) -> bool {
    n.strip_prefix("p-").and_then(|r| r.split_once('.')).map_or(false, |(a, b)| !a.is_empty() && a.len() <= 32 && a.bytes().all(|c| c.is_ascii_hexdigit()) && matches!(b, "jpg" | "png" | "gif" | "webp"))
}

/// Keep the printer chosen for a book, and the sizes typed in for it.
fn save_printer(dir: &Path, json: &[u8]) -> Result<(), String> {
    let v: serde_json::Value = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    if !v.is_object() || json.len() > 64 * 1024 {
        return Err("not a printer".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| io_msg(&e))?;
    atomic_write(&dir.join("printer.json"), json).map_err(|e| io_msg(&e))
}

/// Keep the choices made in a book. The one before is kept too, as book-before.json.
pub(crate) fn save_book(dir: &Path, json: &[u8]) -> Result<(), String> {
    let v: serde_json::Value = serde_json::from_slice(json).map_err(|e| e.to_string())?;
    if !v.get("S").map_or(false, |s| s.is_object()) {
        return Err("not a photo book".into());
    }
    std::fs::create_dir_all(dir).map_err(|e| io_msg(&e))?;
    let file = dir.join("book.json");
    // at most one earlier copy an hour, so a run of small changes does not push it out
    let before = dir.join("book-before.json");
    let old = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(true, |d| d.as_secs() > 3600);
    if file.exists() && old(&before) {
        let _ = std::fs::copy(&file, &before);
    }
    atomic_write(&file, json).map_err(|e| io_msg(&e))
}

/// Keep a picture added in the book itself; gives its name. The same picture is kept once.
pub(crate) fn add_picture(dir: &Path, bytes: &[u8]) -> Result<String, String> {
    let ext = picture_ext(bytes).ok_or("That file is not a JPEG, PNG, GIF or WebP picture.")?;
    let name = format!("p-{:016x}{:x}.{}", fnv64(bytes), bytes.len(), ext);
    std::fs::create_dir_all(dir).map_err(|e| io_msg(&e))?;
    let f = dir.join(&name);
    if !f.exists() {
        atomic_write(&f, bytes).map_err(|e| io_msg(&e))?;
    }
    Ok(name)
}

/// The files of every photo book of the open tree, as "person-5/book.json", for archives.
pub(crate) fn book_files() -> Vec<(String, PathBuf)> {
    let mut v = Vec::new();
    for d in std::fs::read_dir(books_dir()).into_iter().flatten().flatten() {
        let dn = d.file_name().to_string_lossy().to_string();
        for f in std::fs::read_dir(d.path()).into_iter().flatten().flatten() {
            let n = format!("{}/{}", dn, f.file_name().to_string_lossy());
            if f.path().is_file() && book_file(&n).is_some() {
                v.push((n, f.path()));
            }
        }
    }
    v.sort();
    v
}

/// Where a book file from an archive goes: only the names this program uses, inside the books folder.
pub(crate) fn book_file(name: &str) -> Option<PathBuf> {
    let (d, f) = name.split_once('/')?;
    let id = d.strip_prefix("person-")?;
    let ok = !id.is_empty() && id.len() <= 10 && id.bytes().all(|c| c.is_ascii_digit()) && (f == "book.json" || f == "book-before.json" || added_name(f));
    ok.then(|| books_dir().join(d).join(f))
}

/// Keep a copy of every photo book with the photo backups (File > Back up now, and once a day).
pub(crate) fn back_up_books() {
    let to = data_dir().join("backups").join("books");
    for (name, path) in book_files() {
        let dst = to.join(&name);
        let Ok(bytes) = std::fs::read(&path) else { continue };
        if std::fs::read(&dst).map_or(true, |b| b != bytes) {
            if let Some(d) = dst.parent() {
                let _ = std::fs::create_dir_all(d);
            }
            let _ = atomic_write(&dst, &bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn home(name: &str) {
        let d = std::env::temp_dir().join(format!("gr-photobook-{}-{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::env::set_var("HOME", &d);
        std::env::set_var("APPDATA", &d);
    }

    /// A small picture file of the given size.
    fn jpeg(path: &Path, w: u32, h: u32) {
        image::RgbImage::from_fn(w, h, |x, y| image::Rgb([(x * 255 / w) as u8, (y * 255 / h) as u8, 90])).save(path).unwrap();
    }

    fn ask(port: u16, text: &str, body: &[u8]) -> (String, Vec<u8>) {
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.write_all(text.as_bytes()).unwrap();
        let _ = c.write_all(body);
        let mut all = Vec::new();
        let _ = c.read_to_end(&mut all);
        let i = all.windows(4).position(|w| w == b"\r\n\r\n").unwrap_or(all.len().saturating_sub(4));
        (String::from_utf8_lossy(&all[..i]).to_string(), all[i + 4..].to_vec())
    }

    #[test]
    fn the_page_is_whole_and_ready_for_a_family() {
        let html = String::from_utf8(miniz_oxide::inflate::decompress_to_vec(PAGE).unwrap()).unwrap();
        assert_eq!(html.matches("/*GILDED-ROOTS*/").count(), 1, "one place for the family");
        assert!(html.trim_end().ends_with("</html>"));
        assert!(!html.contains("Harwood"), "no sample family inside the program's copy");
        for (i, _) in html.match_indices("src=\"http") {
            panic!("the page must not load anything from the internet: {}", &html[i..i + 60]);
        }
    }

    #[test]
    fn a_book_holds_the_family_and_never_the_living() {
        let _l = crate::home_lock();
        home("data");
        jpeg(&media_dir().join("1-farm.jpg"), 60, 40);
        jpeg(&media_dir().join("2-baby.jpg"), 30, 40);
        std::fs::write(media_dir().join("3-story.txt"), "The well froze.\n~ private: the argument").unwrap();
        let mut db = Db::default();
        let m = |f: &str, c: &str| Media { file: f.into(), caption: c.into(), ..Default::default() };
        let evil = "Mary </script><script>alert(1)</script> Smith";
        db.people.insert(1, Person { name: "John Smith".into(), given: "John".into(), surname: "Smith".into(), bd: "4 JUL 1870".into(), media: vec![m("1-farm.jpg", "The farm"), m("3-story.txt", "The first winter"), m("gone.jpg", "Lost")], portrait: "1-farm.jpg".into(), portrait_crop: Some([0.25, 0.0, 0.75, 1.0]), ..Default::default() });
        db.people.insert(2, Person { name: evil.into(), given: "Mary".into(), ..Default::default() });
        db.people.insert(3, Person { name: "Secret Grandchild".into(), given: "Secret".into(), living: true, bd: "1 JAN 2001".into(), notes: "private".into(), media: vec![m("2-baby.jpg", "Baby")], ..Default::default() });
        db.people.insert(9, Person { name: "Nobody Related".into(), ..Default::default() });
        db.fams.insert(1, Family { h: Some(1), w: Some(2), kids: vec![3], md: "1895".into(), ..Default::default() });
        let mut app = App::for_test(db);
        app.settings.hide_living = true;
        let (page, photos) = book_page(&app.book_db(), 1);
        let page = String::from_utf8(page).unwrap();
        let at = page.find("window.GR=").expect("the family is in the page");
        let gr = &page[at + 10..page[at..].find(";</script>").unwrap() + at];
        assert!(!gr.contains('<'), "nothing in the tree can end the script");
        let v: serde_json::Value = serde_json::from_str(gr).unwrap();
        assert_eq!(v["start"], "1");
        assert_eq!(v["data"]["people"]["2"]["name"], evil);
        assert!(v["data"]["people"].get("9").is_none(), "only this family");
        for s in ["Secret", "2001", "2-baby", "argument", "gone.jpg"] {
            assert!(!gr.contains(s), "{} must not be in the book", s);
        }
        let john = &v["data"]["people"]["1"];
        assert_eq!((john["media"][0]["w"].as_u64(), john["media"][0]["h"].as_u64()), (Some(60), Some(40)));
        assert_eq!(john["media"].as_array().unwrap().len(), 1);
        assert_eq!(v["data"]["fams"]["1"]["stories"][0]["title"], "The first winter");
        assert_eq!(photos.len(), 2, "the farm, and the portrait cut from it");
        let cut = image::load_from_memory(&cropped(&photos[1].0, photos[1].1.unwrap()).unwrap()).unwrap();
        assert_eq!((cut.width(), cut.height()), (30, 40));
        // with the setting off, the living are there (the page itself still hides their details at first)
        app.settings.hide_living = false;
        assert!(book_data(&app.book_db(), 1).0.to_string().contains("Secret Grandchild"));
    }

    #[test]
    fn ordinances_are_the_books_own_choice() {
        let mut db = Db::default();
        let ord = |k: &str| Event { kind: k.into(), date: "3 MAY 1890".into(), temp: "LOGAN".into(), ..Default::default() };
        db.people.insert(1, Person { name: "John Smith".into(), dd: "1940".into(), events: vec![ord("LDS baptism"), Event { kind: "Occupation".into(), val: "Farmer".into(), ..Default::default() }], ..Default::default() });
        db.people.insert(2, Person { name: "Mary Jones".into(), dd: "1950".into(), ..Default::default() });
        db.fams.insert(1, Family { h: Some(1), w: Some(2), events: vec![ord("LDS spouse sealing")], ..Default::default() });
        let mut app = App::for_test(db);
        for show in [false, true] {
            app.settings.show_lds = show;
            // the book gets them under their own names, so its own switch can leave them out
            let v = book_data(&app.book_db(), 1).0;
            assert_eq!(v["people"]["1"]["events"].as_array().unwrap().len(), 3);
            assert!(v["people"]["1"]["events"][0]["val"].as_str().unwrap().starts_with("Logan"));
            assert_eq!(v["people"]["2"]["events"][0]["kind"], "LDS spouse sealing");
            // reports follow the program's setting
            let p = app.print_db();
            assert_eq!(p.people[&1].events.len(), if show { 2 } else { 1 });
            assert_eq!(p.fams[&1].events.len(), usize::from(show));
        }
        // the tree itself is never changed
        assert_eq!(app.db.people[&1].events.len(), 2);
    }

    #[test]
    fn only_the_open_page_can_use_the_server() {
        let _l = crate::home_lock();
        home("server");
        let dir = books_dir().join("person-1");
        jpeg(&media_dir().join("1-a.jpg"), 20, 20);
        let url = lend(Shelf { key: random_key(), page: format!("<!DOCTYPE html>{{{}}}hello", SAVED).into_bytes(), photos: vec![(media_dir().join("1-a.jpg"), None)], dir: dir.clone() }).unwrap();
        let rest = url.strip_prefix("http://127.0.0.1:").unwrap();
        let (port, path) = rest.split_once('/').unwrap();
        let port: u16 = port.parse().unwrap();
        let key = path.trim_end_matches('/').to_string();
        assert!(key.len() >= 40);
        let host = format!("Host: 127.0.0.1:{}\r\n", port);
        let mine = format!("Origin: http://127.0.0.1:{}\r\n", port);
        let get = |p: &str, h: &str| ask(port, &format!("GET /{} HTTP/1.1\r\n{}\r\n", p, h), b"");
        let post = |p: &str, h: &str, b: &[u8]| ask(port, &format!("POST /{} HTTP/1.1\r\n{}Content-Length: {}\r\n\r\n", p, h, b.len()), b);
        let (h, b) = get(&format!("{}/", key), &host);
        assert!(h.starts_with("HTTP/1.1 200") && b.ends_with(b"hello") && h.contains("default-src 'none'"), "{}", h);
        assert!(get(&format!("{}/photo/0", key), &host).0.contains("image/jpeg"));
        // a wrong key, another site's name for this address, another site's page, paths out of the folder
        assert!(get("0000/", &host).0.starts_with("HTTP/1.1 404"));
        assert!(get(&format!("{}/", key), "Host: evil.example\r\n").0.starts_with("HTTP/1.1 403"));
        assert!(get(&format!("{}/", key), &format!("{}Origin: http://evil.example\r\n", host)).0.starts_with("HTTP/1.1 403"));
        for p in ["photo/1", "photo/-1", "added/../book.json", "added/book.json", "added/p-12/../x.jpg", "../tree.json"] {
            assert!(get(&format!("{}/{}", key, p), &host).0.starts_with("HTTP/1.1 404"), "{}", p);
        }
        let book = br#"{"v":2,"S":{"design":"edo"}}"#;
        assert!(post(&format!("{}/save", key), &host, book).0.starts_with("HTTP/1.1 405"), "no origin, no saving");
        assert!(post(&format!("{}/save", key), &format!("{}{}", host, mine), b"not json").0.starts_with("HTTP/1.1 500"));
        assert!(post(&format!("{}/save", key), &format!("{}{}", host, mine), book).0.starts_with("HTTP/1.1 200"));
        assert_eq!(std::fs::read(dir.join("book.json")).unwrap(), book);
        // refreshing the browser shows the book as it is now, not as it was when it was opened
        let again = String::from_utf8(get(&format!("{}/", key), &host).1).unwrap();
        assert!(again.contains("\"design\":\"edo\"") && !again.contains("@saved@"), "{}", again);
        // pictures are kept under a name of the program's own; other files are refused
        let pic = std::fs::read(media_dir().join("1-a.jpg")).unwrap();
        let (h, name) = post(&format!("{}/add", key), &format!("{}{}", host, mine), &pic);
        assert!(h.starts_with("HTTP/1.1 200"), "{}", h);
        let name = String::from_utf8(name).unwrap();
        assert!(added_name(&name) && dir.join(&name).is_file(), "{}", name);
        assert_eq!(get(&format!("{}/added/{}", key, name), &host).1, pic);
        assert!(post(&format!("{}/add", key), &format!("{}{}", host, mine), b"#!/bin/sh").0.starts_with("HTTP/1.1 500"));
    }

    #[test]
    fn books_travel_with_the_archive() {
        let _l = crate::home_lock();
        home("archive");
        let dir = books_dir().join("person-7");
        save_book(&dir, br#"{"S":{"design":"iona"}}"#).unwrap();
        std::fs::write(dir.join("notes.exe"), b"x").unwrap();
        back_up_books();
        assert!(data_dir().join("backups").join("books").join("person-7").join("book.json").is_file());
        let mut db = Db::default();
        db.people.insert(7, Person { name: "A B".into(), ..Default::default() });
        let zip = std::env::temp_dir().join(format!("gr-photobook-{}.zip", std::process::id()));
        archive::write_archive(&db, &zip).unwrap();
        home("archive2");
        archive::read_archive(&zip).unwrap();
        let back = books_dir().join("person-7");
        assert_eq!(std::fs::read(back.join("book.json")).unwrap(), br#"{"S":{"design":"iona"}}"#);
        assert!(!back.join("notes.exe").exists());
        for bad in ["../x", "person-1/../../x", "person-x/book.json", "person-1/run.sh", "person-/book.json"] {
            assert!(book_file(bad).is_none(), "{}", bad);
        }
        let _ = std::fs::remove_file(&zip);
    }

    /// Opens a real book and waits, for trying the page in a browser:
    /// GR_BOOK_WAIT=120 cargo test photo_book_by_hand -- --ignored --nocapture
    #[test]
    #[ignore]
    fn photo_book_by_hand() {
        let secs: u64 = std::env::var("GR_BOOK_WAIT").ok().and_then(|s| s.parse().ok()).unwrap_or(60);
        home("hand");
        let mut db = crate::sample::sample_family();
        let first = std::env::var("GR_BOOK_WHO").ok().and_then(|s| s.parse().ok()).unwrap_or(*db.people.keys().next().unwrap());
        for (i, (w, h)) in [(1600, 1100), (900, 1200), (1500, 1000), (1000, 1000)].iter().enumerate() {
            let f = format!("{}-try.jpg", i + 1);
            jpeg(&media_dir().join(&f), *w, *h);
            db.people.get_mut(&first).unwrap().media.push(Media { file: f, caption: format!("Picture {}", i + 1), ..Default::default() });
        }
        let mut app = App::for_test(db);
        app.settings.hide_living = true;
        for round in 0..2 {
            let dir = books_dir().join(format!("person-{}", first));
            let (page, photos) = book_page(&app.book_db(), first);
            println!("BOOK {} {}", round, lend(Shelf { key: random_key(), page, photos, dir }).unwrap());
            std::thread::sleep(std::time::Duration::from_secs(secs));
        }
        println!("SAVED {}", std::fs::read_to_string(books_dir().join(format!("person-{}", first)).join("book.json")).unwrap_or_default().len());
    }
}
