//! The "Other details" at the end of a family record: whatever the readable part of the record
//! does not hold. It is found by comparing, not from a list. The record is read back as soon as
//! it is written, and everything in the tree that did not come back, or came back differently, is
//! added here, one detail to a line ("[52] > contact > url: https://..."). So a new kind of
//! detail added to the program later is in the record from its first day, with nothing to do here.
//!
//! What is left out on purpose is in `SKIP` and `Db` parts named in `tree_parts`: things the
//! program makes again by itself (previews, the undo history) and its own housekeeping.

use super::*;
use serde_json::{Map, Value};

/// Details never written: small copies of pictures, which are made again, and links to shared
/// notes, whose text is written out under each person.
const SKIP: [&str; 3] = ["thumb", "mid", "note_refs"];

/// The tree's parts apart from its people, families and sources, which are gone through one by one.
fn tree_parts(db: &Db) -> Map<String, Value> {
    let rest = Db { people: BTreeMap::new(), fams: Fams::default(), sources: BTreeMap::new(), notes: BTreeMap::new(), history: Vec::new(), next: 0, sample: false, ver: 0, ..db.clone() };
    match serde_json::to_value(rest) {
        Ok(Value::Object(mut m)) => {
            for k in ["people", "fams", "sources", "notes", "history", "next", "sample", "ver"] {
                m.remove(k);
            }
            m
        }
        _ => Map::new(),
    }
}

/// Every detail of `a` that `b`, the tree read back from the record, does not have, a line each.
pub(crate) fn other_details(a: &Db, b: &Db) -> Vec<String> {
    let mut out = Vec::new();
    let none = Value::Object(Map::new());
    let (x, y) = (Value::Object(tree_parts(a)), Value::Object(tree_parts(b)));
    diff(&x, &y, "", "", &mut out);
    let val = |v: Option<Value>| v.unwrap_or_else(|| none.clone());
    for (id, p) in &a.people {
        diff(&val(serde_json::to_value(p).ok()), &val(b.people.get(id).and_then(|p| serde_json::to_value(p).ok())), &format!("[{id}]"), "", &mut out);
    }
    for (id, f) in a.fams.iter() {
        diff(&val(serde_json::to_value(f).ok()), &val(b.fams.get(id).and_then(|f| serde_json::to_value(f).ok())), &format!("[F{id}]"), "", &mut out);
    }
    for (id, s) in &a.sources {
        diff(&val(serde_json::to_value(s).ok()), &val(b.sources.get(id).and_then(|s| serde_json::to_value(s).ok())), &format!("[S{id}]"), "", &mut out);
    }
    // read back, but not in the tree
    out.extend(b.fams.keys().filter(|k| !a.fams.contains_key(k)).map(|k| format!("[F{k}]: null")));
    out.extend(b.sources.keys().filter(|k| !a.sources.contains_key(k)).map(|k| format!("[S{k}]: null")));
    out
}

/// Text as the record keeps it: its lines, each with single spaces.
fn as_written(t: &str) -> String {
    t.trim().lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
}

/// A list of citations, in a fixed order and each once, without other websites' record numbers.
fn plain_cites(v: &Value) -> Option<Vec<Value>> {
    let mut c: Vec<Value> = v.as_array()?.iter().map(clean_cite).collect();
    c.sort_by_key(|c| c.to_string());
    c.dedup();
    Some(c)
}

fn clean_cite(c: &Value) -> Value {
    let mut c = c.clone();
    if let Some(m) = c.as_object_mut() {
        // web addresses are kept; the numbers other websites link their records by are not
        if let Some(Value::Array(x)) = m.get_mut("extra") {
            x.retain(|r| r.get("text").and_then(Value::as_str).is_some_and(|t| !["_APID", "_HPID", "_WPID", "_FPID"].contains(&t.split_whitespace().nth(1).unwrap_or(""))));
            if x.is_empty() {
                m.remove("extra");
            }
        }
        m.remove("note_refs");
        // the source's title again
        if m.contains_key("sid") {
            m.remove("text");
        }
        if m.get("about").and_then(Value::as_str) == Some("General") {
            m.remove("about");
        }
        for t in ["page", "text"] {
            if let Some(Value::String(s)) = m.get_mut(t) {
                *s = as_written(s);
            }
        }
    }
    c
}

fn is_cites(key: &str, v: &Value) -> bool {
    key == "cites" || (key == "sources" && v.is_array())
}

fn same(a: &Value, b: &Value, key: &str) -> bool {
    if is_cites(key, a) && is_cites(key, b) {
        return plain_cites(a) == plain_cites(b);
    }
    match (a, b) {
        // (a date written in the style chosen for dates is the same date)
        (Value::String(x), Value::String(y)) => as_written(x) == as_written(y) || (["date", "bd", "chd", "dd", "bud", "md"].contains(&key) && show_date(x) == show_date(y)),
        _ => a == b,
    }
}

fn step(path: &str, key: &str) -> String {
    let plain = !key.is_empty() && key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let k = if plain { key.to_string() } else { spaced(&Value::String(key.to_string())) };
    if path.is_empty() { k } else { format!("{path} > {k}") }
}

fn diff(a: &Value, b: &Value, path: &str, key: &str, out: &mut Vec<String>) {
    if same(a, b, key) {
        return;
    }
    match (a, b) {
        (Value::Object(x), Value::Object(y)) => {
            // the shared notes of a person or family are written out among their own
            let shared = x.contains_key("note_refs");
            for (k, v) in x {
                if SKIP.contains(&k.as_str()) || (shared && k == "notes") {
                    continue;
                }
                match y.get(k) {
                    Some(w) => diff(v, w, &step(path, k), k, out),
                    None => whole(v, &step(path, k), k, false, out),
                }
            }
            for k in y.keys().filter(|k| !x.contains_key(*k) && !SKIP.contains(&k.as_str()) && !(shared && *k == "notes")) {
                out.push(format!("{}: null", step(path, k)));
            }
        }
        (Value::Array(x), Value::Array(y)) if x.len() == y.len() && x.iter().all(Value::is_object) && !is_cites(key, a) => {
            for (i, (v, w)) in x.iter().zip(y).enumerate() {
                diff(v, w, &format!("{path} > #{}", i + 1), "", out);
            }
        }
        _ => whole(a, path, key, true, out),
    }
}

/// A value and all in it. `there`: something was read back in its place, to be cleared first.
fn whole(v: &Value, path: &str, key: &str, there: bool, out: &mut Vec<String>) {
    match v {
        Value::Object(m) if !m.is_empty() => {
            for (k, v) in m.iter().filter(|(k, _)| !SKIP.contains(&k.as_str())) {
                whole(v, &step(path, k), k, false, out);
            }
        }
        Value::Array(list) if !list.is_empty() && !list.iter().all(flat) => {
            let mut list = list.clone();
            if is_cites(key, v) {
                // in their own order, each once
                let mut seen: Vec<Value> = Vec::new();
                for c in list.iter().map(clean_cite) {
                    if !seen.contains(&c) {
                        seen.push(c);
                    }
                }
                list = seen;
            }
            if there {
                out.push(format!("{path}: []"));
            }
            for (i, v) in list.iter().enumerate() {
                whole(v, &format!("{path} > #{}", i + 1), "", false, out);
            }
        }
        Value::String(s) if s == &as_written(s) && !s.is_empty() && serde_json::from_str::<Value>(s).is_err() => out.push(format!("{path}: {s}")),
        _ => out.push(format!("{path}: {}", spaced(v))),
    }
}

/// Numbers and words, or lists of them: short enough to read on one line.
fn flat(v: &Value) -> bool {
    match v {
        Value::Array(l) => l.iter().all(|x| !x.is_array() && !x.is_object()),
        Value::Object(_) => false,
        _ => true,
    }
}

/// JSON with a space after each comma, that can be wrapped at any space and joined again unharmed.
fn spaced(v: &Value) -> String {
    match v {
        Value::Array(l) => format!("[{}]", l.iter().map(spaced).collect::<Vec<_>>().join(", ")),
        Value::Object(m) => format!("{{{}}}", m.iter().map(|(k, v)| format!("{}: {}", spaced(&Value::String(k.clone())), spaced(v))).collect::<Vec<_>>().join(", ")),
        Value::String(_) => {
            let mut o = String::new();
            let mut escaped = false;
            for c in v.to_string().chars() {
                if c.is_whitespace() && (c != ' ' || o.ends_with([' ', '\n'])) {
                    o.push_str(&format!("\\u{:04x}", c as u32));
                } else {
                    o.push(c);
                }
                // a new line in the text starts one in the record too, to be read more easily
                if escaped && c == 'n' {
                    o.push('\n');
                }
                escaped = c == '\\' && !escaped;
            }
            o
        }
        // 12.3 kept as a short number is 12.300000190734863 as a long one
        Value::Number(n) => match n.as_f64().filter(|_| n.is_f64()) {
            Some(f) if (f as f32) as f64 == f => serde_json::to_string(&(f as f32)).unwrap_or_else(|_| n.to_string()),
            _ => n.to_string(),
        },
        _ => v.to_string(),
    }
}

/// "[52] > contact > url: value" as its steps and the value.
fn parse(line: &str) -> Option<(Vec<String>, Value)> {
    let mut steps = Vec::new();
    let mut rest = line;
    loop {
        if rest.starts_with('"') {
            // a name with its own spaces or colons, in quotes
            let mut s = serde_json::Deserializer::from_str(rest).into_iter::<String>();
            let k = s.next()?.ok()?;
            rest = &rest[s.byte_offset()..];
            steps.push(k);
        } else {
            let end = [rest.find(" > "), rest.find(':')].into_iter().flatten().min()?;
            steps.push(rest[..end].to_string());
            rest = &rest[end..];
        }
        if let Some(r) = rest.strip_prefix(" > ") {
            rest = r;
        } else {
            let v = rest.strip_prefix(':')?.trim_start_matches(' ');
            // (line breaks inside quotes are only there for the reader; the text's own are marked)
            let one = if v.starts_with(['"', '[', '{']) { v.replace('\n', "") } else { v.to_string() };
            return Some((steps, serde_json::from_str(&one).unwrap_or_else(|_| Value::String(v.to_string()))));
        }
    }
}

/// Puts a value in its place, making what is missing on the way there.
fn set(root: &mut Value, steps: &[String], v: Value) -> bool {
    let Some((k, more)) = steps.split_first() else {
        *root = v;
        return true;
    };
    if let Some(i) = k.strip_prefix('#').and_then(|n| n.parse::<usize>().ok()).filter(|n| *n > 0) {
        if root.is_null() {
            *root = Value::Array(Vec::new());
        }
        let Some(list) = root.as_array_mut() else { return false };
        if i == list.len() + 1 {
            list.push(Value::Null);
        }
        return list.get_mut(i - 1).is_some_and(|x| set(x, more, v));
    }
    if root.is_null() {
        *root = Value::Object(Map::new());
    }
    let Some(m) = root.as_object_mut() else { return false };
    if more.is_empty() && v.is_null() {
        m.remove(k);
        return true;
    }
    set(m.entry(k.clone()).or_insert(Value::Null), more, v)
}

/// One person, family or source with its other details. Should some of them make no sense (a
/// record changed by hand), those are left out and the rest kept.
fn fill<T: Serialize + serde::de::DeserializeOwned + Default>(now: Option<&T>, list: &[(Vec<String>, Value)], lost: &mut usize) -> T {
    let start = now.and_then(|t| serde_json::to_value(t).ok()).unwrap_or_else(|| Value::Object(Map::new()));
    let mut all = start.clone();
    let ok = list.iter().all(|(s, v)| set(&mut all, s, v.clone()));
    if let Some(t) = ok.then_some(all).and_then(|v| serde_json::from_value(v).ok()) {
        return t;
    }
    let mut good = start;
    // one part (such as all of its events) at a time
    let mut i = 0;
    while i < list.len() {
        let n = list[i..].iter().take_while(|x| x.0.first() == list[i].0.first()).count();
        let mut test = good.clone();
        if list[i..i + n].iter().all(|(s, v)| set(&mut test, s, v.clone())) && serde_json::from_value::<T>(test.clone()).is_ok() {
            good = test;
        } else {
            *lost += n;
        }
        i += n;
    }
    serde_json::from_value(good).unwrap_or_default()
}

/// Puts the other details of a record back into the tree read from it. Returns how many could
/// not be used.
pub(crate) fn put_back(db: &mut Db, lines: impl Iterator<Item = String>) -> usize {
    let mut lost = 0;
    let mut groups: BTreeMap<String, Vec<(Vec<String>, Value)>> = BTreeMap::new();
    for l in lines {
        match parse(&l) {
            Some((mut s, v)) => {
                let first = s.remove(0);
                groups.entry(first).or_default().push((s, v));
            }
            None => lost += 1,
        }
    }
    for (who, list) in groups {
        let id = who.strip_prefix('[').and_then(|w| w.strip_suffix(']'));
        let gone = list.len() == 1 && list[0].0.is_empty() && list[0].1.is_null();
        if let Some(id) = id.and_then(|i| i.strip_prefix('F')).and_then(|i| i.parse::<u32>().ok()) {
            if gone {
                db.fams.remove(&id);
            } else {
                let f: Family = fill(db.fams.get(&id), &list, &mut lost);
                *db.fams.entry(id).or_default() = f;
            }
        } else if let Some(id) = id.and_then(|i| i.strip_prefix('S')).and_then(|i| i.parse::<u32>().ok()) {
            if gone {
                db.sources.remove(&id);
            } else {
                let s: SourceRec = fill(db.sources.get(&id), &list, &mut lost);
                db.sources.insert(id, s);
            }
        } else if let Some(id) = id.and_then(|i| i.parse::<u32>().ok()) {
            let p: Person = fill(db.people.get(&id), &list, &mut lost);
            db.people.insert(id, p);
        } else {
            // a part of the tree itself: the notepad, the journal, DNA results...
            let mut tree = Value::Object(tree_parts(db));
            let n = list.len();
            let ok = list.into_iter().all(|(mut s, v)| {
                s.insert(0, who.clone());
                set(&mut tree, &s, v)
            });
            match ok.then_some(tree).and_then(|t| serde_json::from_value::<Db>(t).ok()) {
                Some(new) => {
                    let old = std::mem::take(db);
                    *db = Db { people: old.people, fams: old.fams, sources: old.sources, notes: old.notes, history: old.history, next: old.next, sample: old.sample, ver: old.ver, ..new };
                }
                None => lost += n,
            }
        }
    }
    lost
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn details_are_written_and_put_back() {
        for v in [
            serde_json::json!({"a": "two  spaces, \"quotes\" and a\ttab", "b": ["1", "x y"], "c": 12.5, "d": "12", "e": "", "f": "null"}),
            serde_json::json!({"Leeds: old town > #1": [53.8, -1.5], "x": {"y": {"z": "line one\n\nline two"}}, "t": "1 NAME x\n2 CONT  y\n\n  indented \\n not a line\n"}),
            serde_json::json!({"list": [{"n": "one", "l": [["DYS393", "13"], ["DYS390", "24"]]}, {"n": "two"}], "flag": true}),
        ] {
            let mut out = Vec::new();
            diff(&v, &Value::Object(Map::new()), "", "", &mut out);
            // wrapped and joined again, as in the record
            let mut back = Value::Null;
            for l in out {
                let l = as_written(&l);
                let (s, x) = parse(&l).unwrap();
                assert!(set(&mut back, &s, x), "{l}");
            }
            assert_eq!(back, v);
        }
    }

    /// Every part of the tree the program has, filled in, comes back: also those the readable part
    /// of the record knows nothing about.
    #[test]
    fn everything_in_the_tree_comes_back() {
        let mut db = crate::sample::sample_family();
        let ids: Vec<u32> = db.people.keys().copied().collect();
        let (a, b) = (ids[0], ids[1]);
        db.notepad.push(crate::notepad::NotePage { id: 1, title: "Leeds trip".into(), day: "2026-12-24".into(), text: "Look for:\n\n- the 1851 census\n- St. Mary's: baptisms".into() });
        db.journal.push(Journal { date: "2026-12-24".into(), goal: "Find the marriage".into(), place: "Leeds library".into(), result: "nothing".into(), people: vec![a, b], ..Default::default() });
        db.theories.push(crate::theories::Theory { id: 1, title: "Same John?".into(), question: "Is he the one in Leeds?".into(), people: vec![a], evidence: vec![crate::theories::Evidence { for_it: true, text: "Same trade".into(), ..Default::default() }], ..Default::default() });
        db.letters.push(crate::theories::Letter { id: 1, who: "Archive".into(), subject: "Will of 1801".into(), sent: true, people: vec![b], ..Default::default() });
        db.albums.push(crate::albums::Album { id: 1, title: "Farm".into(), items: vec![Media { file: "1-2-farm.jpg".into(), name: "farm.jpg".into(), caption: "The  farm".into(), ..Default::default() }], ..Default::default() });
        db.dna.push(crate::dna::DnaTest { person: Some(a), company: "Test lab".into(), regions: vec![crate::dna::Region { name: "Scotland".into(), pct: 12.3, ..Default::default() }], line: crate::dna::LineTest { haplogroup: "R-L21".into(), markers: vec![("DYS393".into(), "13".into())], ..Default::default() }, ..Default::default() });
        db.repos.insert(9001, RepoRec { name: "County archive".into(), phone: "555-0100".into(), ..Default::default() });
        db.place_coords.insert("Leeds: old town, England".into(), [53.8, -1.55]);
        db.fact_types.push("Ship's crew list".into());
        let p = db.people.get_mut(&a).unwrap();
        p.todos.push(Todo { text: "Order the certificate".into(), added: "2026-12-24".into(), ..Default::default() });
        p.assoc.push(Assoc { other: b, role: "Godparent".into(), note: "1850".into() });
        p.contact.url = "https://example.com".into();
        p.extra.push(Raw { at: String::new(), text: "0 _FSID KW12-ABC\n".into() });
        p.events.push(Event { kind: "Occupation".into(), val: "Miller".into(), date: "Oct".into(), cause: "None".into(), age: "40".into(), ..Default::default() });
        p.media.push(Media { file: "1-3-p.jpg".into(), name: "P one.jpg".into(), caption: "By the gate".into(), faces: vec![Face { who: a, r: [0.1, 0.2, 0.3, 0.4] }], ..Default::default() });
        let f = db.fams.values_mut().next().unwrap();
        f.kind = "Civil Union".into();
        f.mx.note = "In the rain".into();
        for l in ["en", "de", "ru"] {
            let (back, _) = crate::i18n::with_language(l, || crate::recordread::read(&crate::familyrecord::family_record(&db))).unwrap();
            assert_eq!(other_details(&db, &back), Vec::<String>::new(), "{l}");
            assert_eq!(serde_json::to_value(&back.notepad).unwrap(), serde_json::to_value(&db.notepad).unwrap());
            assert_eq!(serde_json::to_value(&back.dna).unwrap(), serde_json::to_value(&db.dna).unwrap());
            assert_eq!((back.people[&a].todos[0].text.as_str(), back.people[&a].media.last().unwrap().caption.as_str(), back.albums[0].items[0].caption.as_str()), ("Order the certificate", "By the gate", "The  farm"));
        }
    }

    #[test]
    fn details_that_make_no_sense_are_left_out_alone() {
        let mut db = crate::sample::sample_family();
        let id = *db.people.keys().next().unwrap();
        let n = db.people.len();
        let lines = [format!("[{id}] > nick: Bud"), format!("[{id}] > events: nonsense"), format!("[{id}] > contact > url: https://example.com"), "notepad: 5".into(), "no colon here".into()];
        assert_eq!(put_back(&mut db, lines.into_iter()), 3);
        assert_eq!((db.people.len(), db.people[&id].nick.as_str(), db.people[&id].contact.url.as_str()), (n, "Bud", "https://example.com"));
    }
}
