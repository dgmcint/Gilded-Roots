//! The family record: the whole tree as plain text, to read without any program. It is written
//! with every backup (beside a GEDCOM copy), so that if the program, its files and its backups
//! were all lost or damaged, the family's history could still be read, printed or typed back in.
//!
//! It starts with the home person's ancestors as an Ahnentafel (father of no. n is 2n, mother
//! 2n+1), then lists everyone by surname, each with an ID number in [brackets] that leads to
//! their parents, spouses and children.

use super::*;
use crate::i18n::{tr, trf};

const WIDTH: usize = 92;

fn wrap_text(out: &mut String, indent: &str, text: &str) {
    wrap_as(out, indent, indent, indent, text)
}

/// Wrapped with a hanging indent: the lines a long entry runs on to are set in two more spaces,
/// so each entry can be told from the next (by eye, and when a tree is rebuilt from the record).
/// A new paragraph inside an entry starts four spaces in.
fn wrap_hang(out: &mut String, indent: &str, text: &str) {
    wrap_as(out, indent, &format!("{indent}    "), &format!("{indent}  "), text)
}

/// The same for notes, where every paragraph is an entry of its own.
fn wrap_note(out: &mut String, indent: &str, text: &str) {
    wrap_as(out, indent, indent, &format!("{indent}  "), text)
}

fn wrap_as(out: &mut String, first: &str, para_start: &str, rest: &str, text: &str) {
    for (n, para) in text.lines().enumerate() {
        let mut line = String::new();
        let mut indent = if n == 0 { first } else { para_start };
        for w in para.split_whitespace() {
            if !line.is_empty() && indent.len() + line.chars().count() + 1 + w.chars().count() > WIDTH {
                out.push_str(indent);
                out.push_str(&line);
                out.push('\n');
                line.clear();
                indent = rest;
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(w);
        }
        if !line.is_empty() || para.trim().is_empty() {
            out.push_str(indent);
            out.push_str(&line);
            out.push('\n');
        }
    }
}

fn when_where(date: &str, place: &str) -> String {
    let d = show_date(date.trim());
    match (d.is_empty(), place.trim().is_empty()) {
        (false, false) => format!("{d}, {}", place.trim()),
        (false, true) => d,
        (true, false) => place.trim().to_string(),
        (true, true) => String::new(),
    }
}

fn name_of(db: &Db, id: u32) -> String {
    match db.people.get(&id) {
        Some(p) => {
            let n = display_name(p);
            format!("{} [{id}]", if n.trim().is_empty() { "(no name)".to_string() } else { n })
        }
        None => format!("[{id}]"),
    }
}

/// "Name [ID] (1850-1920)"
fn name_years(db: &Db, id: u32) -> String {
    let Some(p) = db.people.get(&id) else { return format!("[{id}]") };
    let y = |d: &str| d.split(|c: char| !c.is_ascii_digit()).rfind(|t| t.len() == 4).unwrap_or("").to_string();
    let (b, d) = (y(&p.bd), y(&p.dd));
    if b.is_empty() && d.is_empty() { name_of(db, id) } else { format!("{} ({b}-{d})", name_of(db, id)) }
}

/// `numbers` puts each source's own number after its title ("[S12]"), as the list at the end has it.
pub(crate) fn sources_line(db: &Db, cites: &[Source], numbers: bool) -> Vec<String> {
    cites
        .iter()
        .filter_map(|c| {
            let title = c.sid.and_then(|s| db.sources.get(&s)).map(|s| s.title.trim().to_string()).filter(|t| !t.is_empty()).unwrap_or_else(|| c.text.lines().next().unwrap_or("").trim().to_string());
            let mut s = match c.sid.filter(|x| numbers && db.sources.contains_key(x)) {
                Some(x) => format!("{title} [S{x}]").trim().to_string(),
                None => title,
            };
            if !c.page.trim().is_empty() {
                s = if s.is_empty() { c.page.trim().to_string() } else { format!("{s}, {}", c.page.trim()) };
            }
            (!s.is_empty()).then_some(s)
        })
        .collect()
}

/// What each of some events is called when a source is said to be about it: "Residence 1900", and
/// "Residence 1900 (2)" for a second one of the same name and date.
pub(crate) fn event_labels(events: &[Event]) -> Vec<String> {
    let mut seen: HashMap<String, usize> = HashMap::new();
    events
        .iter()
        .map(|e| {
            let kind = if e.kind.trim().is_empty() { tr("Other").to_string() } else { crate::i18n::tr_dyn(e.kind.trim()) };
            let base = format!("{kind} {}", show_date(e.date.trim())).split_whitespace().collect::<Vec<_>>().join(" ");
            let n = seen.entry(base.clone()).or_insert(0);
            *n += 1;
            if *n == 1 { base } else { format!("{base} ({n})") }
        })
        .collect()
}

/// "Other name", "Other name (2)"...
pub(crate) fn other_name_tag(n: usize) -> String {
    if n == 0 { tr("Other name").to_string() } else { format!("{} ({})", tr("Other name"), n + 1) }
}

/// The facts of a person that are not in their list of events, as (tag, name).
pub(crate) const VITALS: [(&str, &str); 5] = [("NAME", "Name"), ("BIRT", "Birth"), ("CHR", "Christening"), ("DEAT", "Death"), ("BURI", "Burial")];

/// A person's sources, each once, with the facts it is about in {curly brackets}: their own
/// facts, and their marriages and family events, which carry the partner's ID ("Marriage [3]").
pub(crate) fn sources_with_facts(db: &Db, id: u32, numbers: bool) -> Vec<String> {
    let Some(p) = db.people.get(&id) else { return Vec::new() };
    let mut all: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut add = |cites: &[Source], label: Option<&str>| {
        for c in cites {
            for s in sources_line(db, std::slice::from_ref(c), numbers) {
                let about = label.map(str::to_string).unwrap_or_else(|| crate::i18n::tr_dyn(if c.about.trim().is_empty() { "General" } else { c.about.trim() }));
                let v = all.entry(s).or_default();
                if !v.contains(&about) {
                    v.push(about);
                }
            }
        }
    };
    add(&p.sources, None);
    for (tag, name) in VITALS {
        if let Some(e) = p.fx.get(tag) {
            add(&e.cites, Some(&crate::i18n::tr_dyn(name)));
        }
    }
    for (e, l) in p.events.iter().zip(event_labels(&p.events)) {
        add(&e.cites, Some(&l));
    }
    for (n, a) in p.alt_names.iter().enumerate() {
        add(&a.cites, Some(&other_name_tag(n)));
    }
    for fid in db.fams_of(id) {
        let Some(f) = db.fams.get(&fid) else { continue };
        let with = family_tag(f, id);
        add(&f.cites, Some(&format!("{}{with}", tr("Family"))));
        add(&f.mx.cites, Some(&format!("{}{with}", tr("Marriage"))));
        for (e, l) in f.events.iter().zip(event_labels(&f.events)) {
            add(&e.cites, Some(&format!("{l}{with}")));
        }
    }
    let general = tr("General").to_string();
    all.into_iter().map(|(s, about)| if about == [general.clone()] { s } else { format!("{s} {{{}}}", about.join(" | ")) }).collect()
}

/// " [3]", the partner's ID after the name of a family's fact ("" with no partner recorded).
pub(crate) fn family_tag(f: &Family, id: u32) -> String {
    let other = if f.h == Some(id) { f.w } else { f.h };
    other.map(|x| format!(" [{x}]")).unwrap_or_default()
}

/// The father and mother through the family the charts show for this person.
fn parents(db: &Db, id: u32) -> (Option<u32>, Option<u32>) {
    match db.famc(id).and_then(|f| db.fams.get(&f)) {
        Some(f) => (f.h, f.w),
        None => (None, None),
    }
}

/// "Residence: value (date, place). note"
fn event_text(e: &Event) -> String {
    let mut s = if e.kind.trim().is_empty() { tr("Other").to_string() } else { crate::i18n::tr_dyn(e.kind.trim()) };
    if !e.val.trim().is_empty() {
        s.push_str(&format!(": {}", e.val.trim()));
    }
    let w = when_where(&e.date, &e.place);
    if !w.is_empty() {
        s.push_str(&format!(" ({w})"));
    }
    if !e.note.trim().is_empty() {
        s.push_str(&format!(". {}", e.note.trim()));
    }
    s
}

/// One person's part of the record: names, events, parents, marriages and children, notes and
/// sources. `full` adds what only belongs in the user's own backup: their files and contact details.
fn person_text(db: &Db, id: u32, o: &mut String, full: bool) {
    let Some(p) = db.people.get(&id) else { return };
    let sex = match p.sex.as_str() {
        "M" => format!(" ({})", tr("male")),
        "F" => format!(" ({})", tr("female")),
        _ => String::new(),
    };
    o.push_str(&format!("{}{}{}\n", name_of(db, id), sex, if p.living { format!(", {}", tr("living")) } else { String::new() }));
    let mut also: Vec<String> = Vec::new();
    if !p.maiden.trim().is_empty() {
        also.push(trf("maiden name {}", &["maiden name ", ""], &[p.maiden.trim().to_string()]));
    }
    if !p.nick.trim().is_empty() {
        also.push(trf("known as \"{}\"", &["known as \"", "\""], &[p.nick.trim().to_string()]));
    }
    for a in &p.alt_names {
        let n = format!("{} {}", a.given.trim(), a.surname.trim()).trim().to_string();
        if !n.is_empty() {
            also.push(n);
        }
    }
    if !also.is_empty() {
        wrap_hang(o, "  ", &trf("Also: {}", &["Also: ", ""], &[also.join("; ")]));
    }
    for (label, d, pl, tag) in [(tr("Born"), &p.bd, &p.bp, "BIRT"), (tr("Christened"), &p.chd, &p.chp, "CHR"), (tr("Died"), &p.dd, &p.dp, "DEAT"), (tr("Buried"), &p.bud, &p.bup, "BURI")] {
        let w = when_where(d, pl);
        let note = p.fx.get(tag).map(|e| e.note.trim()).unwrap_or("");
        if !w.is_empty() || !note.is_empty() {
            o.push_str(&format!("  {label}: {w}\n"));
        }
        if !note.is_empty() {
            // a paragraph under it
            wrap_as(o, "      ", "      ", "    ", note);
        }
    }
    for e in &p.events {
        wrap_hang(o, "  ", &event_text(e));
    }
    let (f, m) = parents(db, id);
    if f.is_some() || m.is_some() {
        let who: Vec<String> = [f, m].iter().flatten().map(|x| name_years(db, *x)).collect();
        wrap_hang(o, "  ", &trf("Parents: {}", &["Parents: ", ""], &[who.join(&format!(" {} ", tr("and")))]));
    }
    // other sets of parents (adoptive, step...)
    let main = db.famc(id);
    for fid in db.parent_families(id) {
        if Some(fid) == main {
            continue;
        }
        if let Some(fam) = db.fams.get(&fid) {
            let who: Vec<String> = [fam.h, fam.w].iter().flatten().map(|x| name_years(db, *x)).collect();
            if !who.is_empty() {
                let how = fam.pedi.get(&id).cloned().unwrap_or_default();
                let who = who.join(&format!(" {} ", tr("and")));
                wrap_hang(o, "  ", &if how.is_empty() { trf("Other parents: {}", &["Other parents: ", ""], &[who]) } else { trf("Other parents ({}): {}", &["Other parents (", "): ", ""], &[crate::i18n::tr_dyn(&how).to_lowercase(), who]) });
            }
        }
    }
    for fid in db.fams_of(id) {
        let Some(fam) = db.fams.get(&fid) else { continue };
        let spouse = if fam.h == Some(id) { fam.w } else { fam.h };
        let mut s = match spouse {
            Some(sp) => trf("Married {}", &["Married ", ""], &[name_years(db, sp)]),
            None => tr("Family with an unknown partner").to_string(),
        };
        if full {
            s.push_str(&format!(" [F{fid}]"));
        }
        let w = when_where(&fam.md, &fam.mp);
        if !w.is_empty() {
            s.push_str(&format!(", {w}"));
        }
        wrap_hang(o, "  ", &s);
        if !fam.kids.is_empty() {
            let kids: Vec<String> = fam.kids.iter().map(|k| name_years(db, *k)).collect();
            wrap_hang(o, "      ", &trf("Children: {}", &["Children: ", ""], &[kids.join("; ")]));
        }
        for e in &fam.events {
            wrap_hang(o, "      ", &event_text(e));
        }
        if !fam.notes.trim().is_empty() {
            wrap_hang(o, "      ", &trf("Family note: {}", &["Family note: ", ""], &[fam.notes.trim().to_string()]));
        }
    }
    let mut notes: Vec<String> = Vec::new();
    if !p.notes.trim().is_empty() {
        notes.push(p.notes.trim().to_string());
    }
    notes.extend(p.note_refs.iter().filter_map(|r| db.notes.get(r)).map(|n| n.text.trim().to_string()).filter(|t| !t.is_empty()));
    if !notes.is_empty() {
        o.push_str(&format!("  {}\n", tr("Notes:")));
        for n in notes {
            wrap_note(o, "    ", &n);
        }
    }
    let src = sources_with_facts(db, id, full);
    if !src.is_empty() {
        // one to a line: titles and pages are full of commas and semicolons themselves
        o.push_str(&format!("  {}\n", trf("Sources: {}", &["Sources: ", ""], &[String::new()]).trim_end()));
        for s in &src {
            wrap_hang(o, "      ", s);
        }
    }
    if !full {
        return;
    }
    let files: Vec<String> = p.media.iter().filter(|m| !m.file.is_empty()).map(|m| if m.file == p.portrait { format!("{} ({})", m.file, tr("profile photo")) } else { m.file.clone() }).collect();
    if !files.is_empty() {
        wrap_hang(o, "  ", &trf("Files: {}", &["Files: ", ""], &[files.join(", ")]));
    }
    let c = &p.contact;
    let contact: Vec<&str> = [c.addr.as_str(), c.phone.as_str(), c.email.as_str()].into_iter().map(str::trim).filter(|s| !s.is_empty()).collect();
    if !contact.is_empty() {
        wrap_hang(o, "  ", &trf("Contact: {}", &["Contact: ", ""], &[contact.join("; ")]));
    }
}

/// The whole tree as plain text, in the language the program is set to.
pub(crate) fn family_record(db: &Db) -> String {
    let mut o = String::new();
    let title = if db.title.trim().is_empty() { tr("Family tree").to_string() } else { db.title.trim().to_string() };
    o.push_str(&format!("{}\n", trf("FAMILY RECORD: {}", &["FAMILY RECORD: ", ""], &[title.to_uppercase()])));
    o.push_str(&trf("Written by Gilded Roots on {}. {} people, {} families.", &["Written by Gilded Roots on ", ". ", " people, ", " families."], &[today(), db.people.len().to_string(), db.fams.len().to_string()]));
    o.push_str("\n\n");
    wrap_text(&mut o, "", tr("A plain-text copy of the family tree, to read without any program. Each person has an ID number in [brackets]: look it up below to follow parents, spouses and children. The GEDCOM file written at the same time can be brought back into Gilded Roots or any other family history program. Photos, documents and recordings are not in this file; their file names are listed under each person, and the files are in the media folder, in a folder named after the person."));
    wrap_text(&mut o, "", tr("After a source, the facts it is about are in curly brackets { }. The list of sources at the end gives the ID numbers of the people each one is used for."));
    o.push('\n');

    // the home person's ancestors
    let home = db.home.filter(|h| db.people.contains_key(h)).or_else(|| db.people.keys().next().copied());
    if let Some(h) = home {
        o.push_str(&"=".repeat(WIDTH));
        o.push('\n');
        o.push_str(tr("ANCESTORS OF THE HOME PERSON (Ahnentafel: the father of no. n is 2n, the mother 2n+1)"));
        o.push('\n');
        o.push_str(&"=".repeat(WIDTH));
        o.push_str("\n\n");
        let mut row: Vec<(u64, u32)> = vec![(1, h)];
        let mut seen = HashSet::new();
        let mut gen = 1;
        while !row.is_empty() && gen <= 40 {
            o.push_str(&trf("Generation {}", &["Generation ", ""], &[gen.to_string()]));
            o.push('\n');
            let mut next = Vec::new();
            for (n, id) in &row {
                let p = &db.people[id];
                let mut line = format!("  {n}. {}", name_of(db, *id));
                let b = when_where(&p.bd, &p.bp);
                let d = when_where(&p.dd, &p.dp);
                if !b.is_empty() {
                    line.push_str(&format!("; {} {b}", tr("b.")));
                }
                if !d.is_empty() {
                    line.push_str(&format!("; {} {d}", tr("d.")));
                }
                if !seen.insert(*id) {
                    line.push_str(&format!(" ({})", tr("also above")));
                    o.push_str(&line);
                    o.push('\n');
                    continue;
                }
                o.push_str(&line);
                o.push('\n');
                let (f, m) = parents(db, *id);
                if let Some(f) = f.filter(|f| db.people.contains_key(f)) {
                    next.push((n * 2, f));
                }
                if let Some(m) = m.filter(|m| db.people.contains_key(m)) {
                    next.push((n * 2 + 1, m));
                }
            }
            o.push('\n');
            next.sort();
            row = next;
            gen += 1;
        }
    }

    // everyone
    o.push_str(&"=".repeat(WIDTH));
    o.push('\n');
    o.push_str(tr("EVERYONE, BY SURNAME"));
    o.push('\n');
    o.push_str(&"=".repeat(WIDTH));
    o.push('\n');
    let mut ids: Vec<u32> = db.people.keys().copied().collect();
    let key = |id: &u32| {
        let p = &db.people[id];
        (p.surname.trim().to_lowercase(), p.given.trim().to_lowercase(), *id)
    };
    ids.sort_by_key(key);
    let mut last_surname: Option<String> = None;
    for id in ids {
        let p = &db.people[&id];
        let sur = p.surname.trim().to_uppercase();
        if last_surname.as_deref() != Some(sur.as_str()) {
            o.push_str(&format!("\n---- {} ----\n", if sur.is_empty() { tr("(NO SURNAME)").to_string() } else { sur.clone() }));
            last_surname = Some(sur);
        }
        o.push('\n');
        person_text(db, id, &mut o, true);
    }

    // bookmarks and groups
    let heading = |o: &mut String, t: &str| {
        o.push_str(&format!("\n{0}\n{t}\n{0}\n", "=".repeat(WIDTH)));
    };
    let ids_of = |v: &mut dyn Iterator<Item = u32>| v.map(|i| format!("[{i}]")).collect::<Vec<_>>().join(", ");
    if !db.bookmarks.is_empty() || !db.groups.is_empty() {
        heading(&mut o, tr("BOOKMARKS AND GROUPS"));
        wrap_hang(&mut o, "  ", &format!("{}: {}", tr("Bookmarks"), ids_of(&mut db.bookmarks.iter().copied())));
        for g in &db.groups {
            wrap_hang(&mut o, "  ", &format!("{}: {}", g.name.trim(), ids_of(&mut g.ids.iter().copied())));
        }
    }
    // the Research tab's files: the title, then the file, its date, whom it is about and its tags,
    // then any transcription
    if !db.research.is_empty() {
        heading(&mut o, tr("RESEARCH FILES"));
        for r in &db.research {
            let title = [&r.title, &r.name, &r.file].into_iter().map(|t| t.trim()).find(|t| !t.is_empty()).unwrap_or("-");
            let mut facts: Vec<String> = [r.file.trim().to_string(), r.date.trim().to_string(), ids_of(&mut r.people.iter().copied())].into_iter().filter(|t| !t.is_empty()).collect();
            facts.extend(r.tags.iter().map(|t| format!("#{}", t.trim())));
            wrap_hang(&mut o, "  ", format!("{}\n| {}\n{}", title.replace('\n', " "), facts.join(" | "), r.text.trim()).trim_end());
        }
    }

    // sources
    let mut used: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
    db.each_cite(&mut |who, _, c| {
        if let Some(s) = c.sid {
            let u = used.entry(s).or_default();
            match who {
                Owner::Person(i) => {
                    u.insert(i);
                }
                Owner::Family(f) => u.extend(db.fams.get(&f).into_iter().flat_map(|f| [f.h, f.w]).flatten()),
            }
        }
    });
    if !db.sources.is_empty() {
        o.push('\n');
        o.push_str(&"=".repeat(WIDTH));
        o.push('\n');
        o.push_str(tr("SOURCES"));
        o.push('\n');
        o.push_str(&"=".repeat(WIDTH));
        o.push('\n');
        for (sid, s) in &db.sources {
            // the title, then its author and publication facts as paragraphs under it
            let mut parts: Vec<&str> = [&s.title, &s.author, &s.publ].into_iter().map(|x| x.trim()).filter(|x| !x.is_empty()).collect();
            let who = used.get(sid).map(|u| ids_of(&mut u.iter().copied())).unwrap_or_default();
            if parts.is_empty() {
                parts.push("-");
            }
            if !who.is_empty() {
                parts.push(&who);
            }
            wrap_hang(&mut o, "  ", &format!("S{sid}. {}", parts.join("\n")));
        }
    }
    // whatever is not in the text so far: read it back and see
    if let Some((back, _)) = crate::recordread::read(&o) {
        let more = crate::recordrest::other_details(db, &back);
        if !more.is_empty() {
            heading(&mut o, tr("OTHER DETAILS"));
            for l in more {
                wrap_hang(&mut o, "  ", &l);
            }
        }
    }
    o.push('\n');
    o.push_str(tr("(end of the family record)"));
    o.push('\n');
    if cfg!(target_os = "windows") { o.replace('\n', "\r\n") } else { o }
}

/// A person, written out to paste into an AI chat of the user's own choosing: what the tree says
/// about them, with a short request at the top. Gilded Roots itself sends nothing anywhere. Their
/// files, contact details and private note lines (those starting with ~) are left out, and living
/// people are left out as the printing settings say (`db` is the tree as it prints).
pub(crate) fn ai_summary(db: &Db, id: u32) -> String {
    let db = crate::notes::without_private_notes(db.clone());
    let mut o = String::new();
    let who = db.people.get(&id).map(display_name).unwrap_or_default();
    wrap_text(&mut o, "", &trf("Here is what my family tree says about {}. Please help me with my research: which records might confirm or add to it, what else to look for, and whether anything looks unlikely or inconsistent. These are my notes and may contain mistakes. The numbers in [brackets] are IDs in my tree.", &["Here is what my family tree says about ", ". Please help me with my research: which records might confirm or add to it, what else to look for, and whether anything looks unlikely or inconsistent. These are my notes and may contain mistakes. The numbers in [brackets] are IDs in my tree."], &[who]));
    o.push('\n');
    person_text(&db, id, &mut o, false);
    // the parents, so their dates and places are there too
    let (f, m) = parents(&db, id);
    for x in [f, m].into_iter().flatten() {
        o.push('\n');
        person_text(&db, x, &mut o, false);
    }
    without_id_numbers(&o)
}

/// Social Security style numbers (123-45-6789) taken out of text that leaves the program, such as
/// the summary for an AI chat; sources often carry them from death indexes.
pub(crate) fn without_id_numbers(t: &str) -> String {
    let c: Vec<char> = t.chars().collect();
    let shape = [3usize, 2, 4];
    let mut out = String::new();
    let mut i = 0;
    while i < c.len() {
        let starts = i == 0 || !c[i - 1].is_ascii_alphanumeric();
        if starts {
            let mut j = i;
            let mut ok = true;
            for (k, n) in shape.iter().enumerate() {
                for _ in 0..*n {
                    if j < c.len() && c[j].is_ascii_digit() {
                        j += 1;
                    } else {
                        ok = false;
                    }
                }
                if k < 2 {
                    if ok && j < c.len() && c[j] == '-' {
                        j += 1;
                    } else {
                        ok = false;
                    }
                }
                if !ok {
                    break;
                }
            }
            if ok && (j == c.len() || !c[j].is_ascii_alphanumeric()) {
                out.push_str(crate::i18n::tr("[number left out]"));
                i = j;
                continue;
            }
        }
        out.push(c[i]);
        i += 1;
    }
    out
}

/// Writes today's family record and a GEDCOM copy into a folder, keeping the newest few.
pub(crate) fn write_record_in(dir: &Path, db: &Db, keep: usize) -> Result<(), String> {
    std::fs::create_dir_all(dir).map_err(|e| io_msg(&e))?;
    let day = today();
    atomic_write(&dir.join(format!("Family record {day}.txt")), family_record(db).as_bytes()).map_err(|e| io_msg(&e))?;
    atomic_write(&dir.join(format!("Family record {day}.ged")), crate::gedcom::to_ged(db).as_bytes()).map_err(|e| io_msg(&e))?;
    for ext in ["txt", "ged"] {
        let mut v: Vec<PathBuf> = std::fs::read_dir(dir)
            .map(|r| r.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.file_name().map(|n| n.to_string_lossy().starts_with("Family record ") && n.to_string_lossy().ends_with(&format!(".{ext}"))).unwrap_or(false)).collect())
            .unwrap_or_default();
        v.sort();
        while v.len() > keep.max(1) {
            let _ = std::fs::remove_file(v.remove(0));
        }
    }
    Ok(())
}

impl App {
    /// File > Save a family record: the text copy, wherever the user likes.
    pub(crate) fn save_family_record_pick(&mut self) {
        let name = format!("Family record {}.txt", today());
        if let Some(path) = rfd::FileDialog::new().set_title(crate::i18n::tr("Save a family record (plain text)")).set_directory(start_dir()).set_file_name(name).add_filter("Text", &["txt"]).save_file() {
            remember_dir(&path);
            self.status = match atomic_write(&path, family_record(&self.db).as_bytes()) {
                Ok(_) => {
                    self.ask_record_files(&path);
                    crate::i18n::trf("Saved: {}", &["Saved: ", ""], &[path.display().to_string()])
                }
                Err(e) => io_msg(&e),
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_numbers_are_left_out_of_the_ai_summary() {
        assert_eq!(without_id_numbers("Number: 507-38-2017; Issue State"), "Number: [number left out]; Issue State");
        assert_eq!(without_id_numbers("Roll: T627_1245; 1914-1992; 56-66"), "Roll: T627_1245; 1914-1992; 56-66");
    }

    #[test]
    fn everyone_is_in_the_record_with_their_family() {
        let db = crate::genealogy::sample();
        let t = family_record(&db);
        for (id, p) in &db.people {
            assert!(t.contains(&format!("[{id}]")), "{} missing", p.name);
        }
        assert!(t.contains("ANCESTORS OF THE HOME PERSON") && t.contains("EVERYONE, BY SURNAME"));
        assert!(t.contains("Parents: ") && t.contains("Children: ") && t.contains("Married "));
        assert!(t.lines().all(|l| l.chars().count() <= WIDTH + 40), "lines are wrapped");
    }

    #[test]
    fn written_with_a_gedcom_copy_and_only_the_newest_kept() {
        let db = crate::genealogy::sample();
        let dir = std::env::temp_dir().join(format!("gr-record-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        for old in ["2026-01-01", "2026-01-02", "2026-01-03"] {
            std::fs::write(dir.join(format!("Family record {old}.txt")), "old").unwrap();
        }
        write_record_in(&dir, &db, 2).unwrap();
        let day = today();
        assert!(dir.join(format!("Family record {day}.txt")).is_file() && dir.join(format!("Family record {day}.ged")).is_file());
        let txt = std::fs::read_dir(&dir).unwrap().filter(|e| e.as_ref().unwrap().file_name().to_string_lossy().ends_with(".txt")).count();
        assert_eq!(txt, 2);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
#[test]
fn the_ai_summary_leaves_out_files_contacts_and_private_lines() {
    let mut db = crate::genealogy::sample();
    let id = *db.people.keys().find(|k| db.famc(**k).is_some()).unwrap();
    {
        let p = db.people.get_mut(&id).unwrap();
        p.notes = "Worked at the mill.\n~ Ask Aunt Ruth about the quarrel".into();
        p.contact.phone = "555-0199".into();
        p.media.push(crate::model::Media { file: "letter-1890.jpg".into(), ..Default::default() });
    }
    let s = ai_summary(&db, id);
    assert!(s.contains("Worked at the mill"));
    assert!(!s.contains("Aunt Ruth"), "private lines stay out");
    assert!(!s.contains("555-0199"), "contact details stay out");
    assert!(!s.contains("letter-1890"), "file names stay out");
    assert!(s.contains("Please help me with my research"));
    // the backup record still has everything
    let full = family_record(&db);
    assert!(full.contains("555-0199") && full.contains("letter-1890"));
}

#[cfg(test)]
#[test]
#[ignore]
fn write_sample_record() {
    std::fs::write("/tmp/family-record-sample.txt", family_record(&crate::genealogy::sample())).unwrap();
}

/// GR_TREE=<tree.json> writes its record to /tmp/family-record.txt, for a look.
#[cfg(test)]
#[test]
#[ignore]
fn write_a_record_of_a_tree() {
    let db: Db = serde_json::from_slice(&std::fs::read(std::env::var("GR_TREE").unwrap()).unwrap()).unwrap();
    std::fs::write("/tmp/family-record.txt", family_record(&db)).unwrap();
}
