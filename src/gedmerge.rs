//! Bringing one tree into another: matching the people in both, merging what they say, and
//! suggesting who might be the same person. Part of `gedcom.rs`, kept in a file of its own.

use super::*;

/// Lower-case names of a person's parents, spouses and children.
#[cfg(test)]
fn relative_names(db: &Db, id: u32) -> HashSet<String> {
    let mut out = HashSet::new();
    for f in db.fams.values() {
        let in_family = f.h == Some(id) || f.w == Some(id) || f.more.iter().any(|(_, x)| *x == id);
        let is_child = f.kids.contains(&id);
        if in_family {
            for x in f.h.iter().chain(f.w.iter()).chain(f.kids.iter()).chain(f.more.iter().map(|(_, x)| x)) {
                if *x != id {
                    if let Some(p) = db.people.get(x) {
                        out.insert(p.name.to_lowercase());
                    }
                }
            }
        }
        if is_child {
            for x in f.h.iter().chain(f.w.iter()) {
                if let Some(p) = db.people.get(x) {
                    out.insert(p.name.to_lowercase());
                }
            }
        }
    }
    out.remove("");
    out
}

/// Which incoming people look like people already in the tree, by the old automatic rule
/// (same name and birth year, or same name and a shared relative). Only used by tests now:
/// the app never merges two people without the user confirming each pair.
#[cfg(test)]
pub fn auto_pairs(dst: &Db, inc: &Db) -> HashMap<u32, u32> {
    let mut pairs: HashMap<u32, u32> = HashMap::new();
    let inc_rels: HashMap<u32, HashSet<String>> = inc.people.keys().map(|i| (*i, relative_names(inc, *i))).collect();
    for (id, p) in &inc.people {
        let name = p.name.to_lowercase();
        let (by, dy) = (year(&p.bd), year(&p.dd));
        if name.is_empty() {
            continue;
        }
        let found = dst
            .people
            .iter()
            .find(|(k, q)| {
                if q.name.to_lowercase() != name || pairs.values().any(|v| v == *k) {
                    return false;
                }
                let (qb, qd) = (year(&q.bd), year(&q.dd));
                if !by.is_empty() && !qb.is_empty() {
                    return by == qb;
                }
                if !dy.is_empty() && !qd.is_empty() && dy != qd {
                    return false;
                }
                !inc_rels[id].is_disjoint(&relative_names(dst, **k))
            })
            .map(|(k, _)| *k);
        if let Some(k) = found {
            pairs.insert(*id, k);
        }
    }
    pairs
}

#[cfg(test)]
pub fn merge_into(dst: &mut Db, inc: Db) -> (usize, usize) {
    let pairs = auto_pairs(dst, &inc);
    merge_into_pairs(dst, inc, &pairs)
}

/// Facts the incoming record gives that differ from what the tree already says.
fn differing(q: &Person, p: &Person) -> Vec<String> {
    let mut out = Vec::new();
    let norm = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    for (label, a, b) in [
        ("Given name", &q.given, &p.given),
        ("Surname", &q.surname, &p.surname),
        ("Maiden name", &q.maiden, &p.maiden),
        ("Sex", &q.sex, &p.sex),
        ("Born", &q.bd, &p.bd),
        ("Birthplace", &q.bp, &p.bp),
        ("Christened", &q.chd, &p.chd),
        ("Christening place", &q.chp, &p.chp),
        ("Died", &q.dd, &p.dd),
        ("Place of death", &q.dp, &p.dp),
        ("Buried", &q.bud, &p.bud),
        ("Burial place", &q.bup, &p.bup),
    ] {
        if !a.is_empty() && !b.is_empty() && norm(a) != norm(b) {
            // A fuller version of the same name is not a disagreement.
            let (wa, wb): (HashSet<String>, HashSet<String>) = (norm(a).split(' ').map(String::from).collect(), norm(b).split(' ').map(String::from).collect());
            if matches!(label, "Given name" | "Surname" | "Maiden name") && (wa.is_subset(&wb) || wb.is_subset(&wa)) {
                continue;
            }
            out.push(format!("{}: {}", label, b));
        }
    }
    out
}

/// Add the people, families, sources and notes of `inc` to `dst`. `pairs` says which incoming people
/// are the same person as someone already in the tree (incoming number -> tree number); everyone else
/// is added as a new person. Nothing is matched by guesswork here: the caller decides.
/// A matched person only gets what they were missing; where the incoming record disagrees, the tree's
/// value is kept and the other value is written into the person's notes so nothing is lost.
/// Returns (people added, people matched).
pub fn merge_into_pairs(dst: &mut Db, inc: Db, pairs: &HashMap<u32, u32>) -> (usize, usize) {
    let mut inc = inc;
    let (mut added, mut matched) = (0usize, 0usize);
    // People
    let mut pmap: HashMap<u32, u32> = HashMap::new();
    let mut is_match: HashSet<u32> = HashSet::new();
    let mut used: HashSet<u32> = HashSet::new();
    for id in inc.people.keys() {
        match pairs.get(id).filter(|k| dst.people.contains_key(k) && !used.contains(k)) {
            Some(k) => {
                used.insert(*k);
                pmap.insert(*id, *k);
                is_match.insert(*id);
                matched += 1;
            }
            None => {
                pmap.insert(*id, dst.alloc());
                added += 1;
            }
        }
    }
    // Families
    let mut fmap: HashMap<u32, u32> = HashMap::new();
    let mut fam_match: HashSet<u32> = HashSet::new();
    for (fid, f) in &inc.fams {
        let h = f.h.and_then(|x| pmap.get(&x).copied());
        let w = f.w.and_then(|x| pmap.get(&x).copied());
        // The same couple, or one that only lacked a partner in one of the two trees.
        let compat = |a: Option<u32>, b: Option<u32>| a.is_none() || b.is_none() || a == b;
        let ex = if h.is_none() && w.is_none() {
            None
        } else {
            dst.fams
                .iter()
                .find(|(k, e)| compat(e.h, h) && compat(e.w, w) && ((h.is_some() && e.h == h) || (w.is_some() && e.w == w)) && !fmap.values().any(|v| v == *k))
                .map(|(k, _)| *k)
        };
        match ex {
            Some(k) => {
                fmap.insert(*fid, k);
                fam_match.insert(*fid);
            }
            None => {
                fmap.insert(*fid, dst.alloc());
            }
        }
    }
    // Sources and notes
    let mut smap: HashMap<u32, u32> = HashMap::new();
    let mut new_src: HashSet<u32> = HashSet::new();
    for (id, s) in &inc.sources {
        let found = dst.sources.iter().find(|(_, e)| e.title == s.title && e.author == s.author && e.publ == s.publ && e.abbr == s.abbr).map(|(k, _)| *k);
        match found {
            Some(k) => {
                smap.insert(*id, k);
            }
            None => {
                smap.insert(*id, dst.alloc());
                new_src.insert(*id);
            }
        }
    }
    let mut rmap: HashMap<u32, u32> = HashMap::new();
    let mut new_repo: HashSet<u32> = HashSet::new();
    for (id, r) in &inc.repos {
        let found = dst.repos.iter().find(|(_, e)| e.name.to_lowercase() == r.name.to_lowercase() && e.addr == r.addr).map(|(k, _)| *k);
        match found {
            Some(k) => {
                rmap.insert(*id, k);
            }
            None => {
                rmap.insert(*id, dst.alloc());
                new_repo.insert(*id);
            }
        }
    }
    let mut nmap: HashMap<u32, u32> = HashMap::new();
    let mut new_note: HashSet<u32> = HashSet::new();
    for (id, n) in &inc.notes {
        let found = dst.notes.iter().find(|(_, e)| e.text == n.text && e.extra.is_empty() && n.extra.is_empty()).map(|(k, _)| *k);
        match found {
            Some(k) => {
                nmap.insert(*id, k);
            }
            None => {
                nmap.insert(*id, dst.alloc());
                new_note.insert(*id);
            }
        }
    }
    // Whole records
    let mut xm: HashMap<String, String> = HashMap::new();
    for (o, n) in &pmap {
        xm.insert(format!("I{}", o), format!("I{}", n));
    }
    for (o, n) in &fmap {
        xm.insert(format!("F{}", o), format!("F{}", n));
    }
    for (o, n) in &smap {
        xm.insert(format!("S{}", o), format!("S{}", n));
    }
    for (o, n) in &nmap {
        xm.insert(format!("N{}", o), format!("N{}", n));
    }
    for (o, n) in &rmap {
        xm.insert(format!("R{}", o), format!("R{}", n));
    }
    let has_subm = dst.records.iter().any(|r| r.contains(" SUBM"));
    let mut new_records: Vec<String> = Vec::new();
    for r in std::mem::take(&mut inc.records) {
        let first = r.lines().next().unwrap_or("").to_string();
        let mut it = first.split_whitespace();
        let _ = it.next();
        let (x, tag) = match (it.next(), it.next()) {
            (Some(a), Some(b)) if a.starts_with('@') => (a.trim_matches('@').to_string(), b.to_string()),
            _ => (String::new(), String::new()),
        };
        if tag == "SUBM" && has_subm {
            continue;
        }
        if x.is_empty() {
            new_records.push(r);
            continue;
        }
        let nx = format!("X{}", dst.alloc());
        xm.insert(x.clone(), nx.clone());
        new_records.push(r.replacen(&format!("@{}@", x), &format!("@{}@", nx), 1));
    }
    inc.records = new_records;
    walk(&mut inc, &mut Remap { xm: &xm, nmap: &nmap, smap: &smap, rmap: &rmap });

    for (id, s) in std::mem::take(&mut inc.sources) {
        if new_src.contains(&id) {
            dst.sources.insert(smap[&id], s);
        }
    }
    for (id, r) in std::mem::take(&mut inc.repos) {
        if new_repo.contains(&id) {
            dst.repos.insert(rmap[&id], r);
        }
    }
    for (id, n) in std::mem::take(&mut inc.notes) {
        if new_note.contains(&id) {
            dst.notes.insert(nmap[&id], n);
        }
    }
    dst.records.extend(std::mem::take(&mut inc.records));

    for (id, mut p) in std::mem::take(&mut inc.people) {
        let k = pmap[&id];
        for a in p.assoc.iter_mut() {
            a.other = pmap.get(&a.other).copied().unwrap_or(0);
        }
        p.assoc.retain(|a| a.other != 0 && a.other != k);
        p.pref_parents = p.pref_parents.and_then(|f| fmap.get(&f).copied());
        p.fam_order = p.fam_order.iter().filter_map(|f| fmap.get(f).copied()).collect();
        for m in p.media.iter_mut() {
            for f in m.faces.iter_mut() {
                f.who = pmap.get(&f.who).copied().unwrap_or(0);
            }
            m.faces.retain(|f| f.who != 0);
        }
        if let Some(fp) = p.face_portrait.take() {
            p.face_portrait = pmap.get(&fp.owner).map(|o| FacePortrait { owner: *o, ..fp });
        }
        if !is_match.contains(&id) {
            dst.people.insert(k, p);
            continue;
        }
        let q = dst.people.get_mut(&k).unwrap();
        let diffs = differing(q, &p);
        if !diffs.is_empty() {
            push_note(&mut q.notes, &format!("A merged record of this person disagreed on: {}. (The values above were kept.)", diffs.join("; ")));
        }
        fill(&mut q.given, &p.given);
        fill(&mut q.surname, &p.surname);
        fill(&mut q.maiden, &p.maiden);
        fill(&mut q.prefix, &p.prefix);
        fill(&mut q.suffix, &p.suffix);
        fill(&mut q.nick, &p.nick);
        fill(&mut q.sex, &p.sex);
        for (a, b) in [(&mut q.bd, &p.bd), (&mut q.bp, &p.bp), (&mut q.dd, &p.dd), (&mut q.dp, &p.dp), (&mut q.chd, &p.chd), (&mut q.chp, &p.chp), (&mut q.bud, &p.bud), (&mut q.bup, &p.bup)] {
            fill(a, b);
        }
        fill(&mut q.chtag, &p.chtag);
        for (key, e) in &p.fx {
            match q.fx.get_mut(key) {
                Some(mine) => merge_event_details(mine, e),
                None => {
                    q.fx.insert(key.clone(), e.clone());
                }
            }
        }
        for (key, v) in &p.fvals {
            q.fvals.entry(key.clone()).or_insert_with(|| v.clone());
        }
        add_unique(&mut q.assoc, &p.assoc, |a, b| a.other == b.other && a.role == b.role);
        if q.pref_parents.is_none() {
            q.pref_parents = p.pref_parents;
        }
        q.no_warn |= p.no_warn;
        if q.fam_order.is_empty() {
            q.fam_order = p.fam_order.clone();
        }
        if q.contact.is_empty() {
            q.contact = p.contact.clone();
        }
        add_unique(&mut q.alt_names, &p.alt_names, |a, b| a.kind == b.kind && a.given == b.given && a.surname == b.surname);
        add_unique(&mut q.events, &p.events, same_event);
        add_unique(&mut q.sources, &p.sources, same_cite);
        add_unique(&mut q.media, &p.media, |a, b| (!a.file.is_empty() && a.file == b.file) || (a.file.is_empty() && b.file.is_empty() && a.path == b.path && a.name == b.name));
        add_unique(&mut q.note_refs, &p.note_refs, |a, b| a == b);
        add_unique(&mut q.extra, &p.extra, |a, b| a.at == b.at && a.text == b.text);
        if !p.notes.is_empty() && !q.notes.contains(&p.notes) {
            push_note(&mut q.notes, &p.notes);
        }
        q.name = compose_name(&q.given, &q.surname);
    }
    for (fid, f) in std::mem::take(&mut inc.fams) {
        let m = |x: Option<u32>| x.and_then(|i| pmap.get(&i).copied());
        let frel: BTreeMap<u32, String> = f.frel.iter().filter_map(|(c, v)| pmap.get(c).map(|n| (*n, v.clone()))).collect();
        let mrel: BTreeMap<u32, String> = f.mrel.iter().filter_map(|(c, v)| pmap.get(c).map(|n| (*n, v.clone()))).collect();
        let kids: Vec<u32> = f.kids.iter().filter_map(|k| pmap.get(k).copied()).collect();
        let more: Vec<(String, u32)> = f.more.iter().filter_map(|(r, i)| pmap.get(i).map(|n| (r.clone(), *n))).collect();
        let pedi: BTreeMap<u32, String> = f.pedi.iter().filter_map(|(c, v)| pmap.get(c).map(|n| (*n, v.clone()))).collect();
        let k = fmap[&fid];
        if !fam_match.contains(&fid) {
            dst.fams.insert(k, Family { h: m(f.h), w: m(f.w), kids, more, pedi, frel, mrel, ..f });
            continue;
        }
        let e = dst.fams.get_mut(&k).unwrap();
        absorb_family(e, Family { h: m(f.h), w: m(f.w), kids, more, pedi, frel, mrel, ..f });
    }
    dst.sample = false;
    (added, matched)
}

/* ------------------------------------------------------------------ */
/* Suggesting who might be the same person                             */
/* ------------------------------------------------------------------ */

/// A suggestion that an incoming person is someone already in the tree. It is only a clue.
#[derive(Clone)]
pub struct MatchCand {
    pub inc: u32,
    pub dst: u32,
    pub score: i32,
    pub why: Vec<String>,
    pub against: Vec<String>,
}

impl MatchCand {
    pub fn strength(&self) -> &'static str {
        if !self.against.is_empty() {
            "Doubtful"
        } else if self.score >= 12 {
            "Strong"
        } else if self.score >= 8 {
            "Fair"
        } else {
            "Weak (little to go on)"
        }
    }
}

fn alnum(s: &str) -> String {
    s.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect()
}

fn name_key(p: &Person) -> (Vec<String>, String) {
    let words: Vec<&str> = p.name.split_whitespace().collect();
    let surname = if !p.surname.is_empty() { alnum(&p.surname) } else { words.last().map(|w| alnum(w)).unwrap_or_default() };
    let given: Vec<String> = if !p.given.is_empty() { p.given.split_whitespace().map(alnum).collect() } else { words.iter().take(words.len().saturating_sub(1)).map(|w| alnum(w)).collect() };
    (given.into_iter().filter(|g| !g.is_empty()).collect(), surname)
}

fn rel_keys(db: &Db, id: u32) -> (Vec<String>, Vec<String>, Vec<String>) {
    // (parents, spouses, children) as lower-case names
    let nm = |i: &u32| db.people.get(i).map(|p| p.name.to_lowercase()).filter(|n| !n.is_empty());
    let (f, m) = db.parents(id);
    let parents: Vec<String> = [f, m].iter().flatten().filter_map(&nm).collect();
    let mut spouses = Vec::new();
    let mut kids = Vec::new();
    for fid in db.fams_of(id) {
        let fam = &db.fams[&fid];
        for s in [fam.h, fam.w].iter().flatten().filter(|s| **s != id) {
            if let Some(n) = nm(s) {
                spouses.push(n);
            }
        }
        for k in &fam.kids {
            if let Some(n) = nm(k) {
                kids.push(n);
            }
        }
    }
    (parents, spouses, kids)
}

/// For each incoming person, the people in the tree who might be the same person, best first.
pub fn merge_candidates(dst: &Db, inc: &Db) -> Vec<MatchCand> {
    let mut buckets: HashMap<String, Vec<u32>> = HashMap::new();
    for (id, p) in &dst.people {
        let (_, sn) = name_key(p);
        if !sn.is_empty() {
            buckets.entry(sn).or_default().push(*id);
        }
        let mn = alnum(&p.maiden);
        if !mn.is_empty() {
            buckets.entry(mn).or_default().push(*id);
        }
    }
    let dst_rels: HashMap<u32, (Vec<String>, Vec<String>, Vec<String>)> = dst.people.keys().map(|i| (*i, rel_keys(dst, *i))).collect();
    let mut out: Vec<MatchCand> = Vec::new();
    for (iid, ip) in &inc.people {
        let (ig, isn) = name_key(ip);
        let mut keys = vec![isn.clone()];
        let imn = alnum(&ip.maiden);
        if !imn.is_empty() {
            keys.push(imn);
        }
        let mut seen: HashSet<u32> = HashSet::new();
        let irel = rel_keys(inc, *iid);
        let mut mine: Vec<MatchCand> = Vec::new();
        for k in keys.iter().filter(|k| !k.is_empty()) {
            for did in buckets.get(k).into_iter().flatten() {
                if !seen.insert(*did) {
                    continue;
                }
                let dp = &dst.people[did];
                let (dg, _) = name_key(dp);
                let (mut score, mut why, mut against) = (0i32, Vec::<String>::new(), Vec::<String>::new());
                match (ig.first(), dg.first()) {
                    (Some(a), Some(b)) if a == b => {
                        score += 3;
                        why.push("same first name".into());
                        if ig == dg {
                            score += 2;
                            why.push("same given names".into());
                        } else if ig.iter().all(|x| dg.contains(x)) || dg.iter().all(|x| ig.contains(x)) {
                            score += 2;
                            why.push("one record has a fuller name".into());
                        }
                    }
                    (Some(a), Some(b)) if a.chars().count() <= 2 && b.starts_with(a.as_str()) || b.chars().count() <= 2 && a.starts_with(b.as_str()) => {
                        score += 1;
                        why.push("first name is an initial of the other".into());
                    }
                    (None, _) | (_, None) => {}
                    _ => continue,
                }
                if !ip.sex.is_empty() && !dp.sex.is_empty() && ip.sex != dp.sex {
                    continue;
                }
                let (by, dy) = (year(&ip.bd), year(&dp.bd));
                if let (Ok(a), Ok(b)) = (by.parse::<i32>(), dy.parse::<i32>()) {
                    if a == b {
                        score += 4;
                        why.push("same birth year".into());
                    } else if (a - b).abs() <= 2 {
                        score += 1;
                        why.push("birth years within 2".into());
                    } else {
                        score -= 6;
                        against.push(format!("born {} and {}", a, b));
                    }
                }
                let (iy, dyr) = (year(&ip.dd), year(&dp.dd));
                if let (Ok(a), Ok(b)) = (iy.parse::<i32>(), dyr.parse::<i32>()) {
                    if a == b {
                        score += 2;
                        why.push("same death year".into());
                    } else if (a - b).abs() > 2 {
                        score -= 4;
                        against.push(format!("died {} and {}", a, b));
                    }
                }
                if !ip.bp.is_empty() && alnum(&ip.bp) == alnum(&dp.bp) {
                    score += 1;
                    why.push("same birthplace".into());
                }
                let drel = &dst_rels[did];
                let shared = |a: &Vec<String>, b: &Vec<String>| a.iter().filter(|x| b.contains(x)).count() as i32;
                let sp = shared(&irel.0, &drel.0);
                if sp > 0 {
                    score += 3 * sp;
                    why.push(if sp > 1 { "same parents' names".into() } else { "a parent has the same name".into() });
                } else if !irel.0.is_empty() && !drel.0.is_empty() {
                    score -= 2;
                    against.push("their parents are named differently".into());
                }
                let ss = shared(&irel.1, &drel.1);
                if ss > 0 {
                    score += 2;
                    why.push("a spouse has the same name".into());
                }
                let sk = shared(&irel.2, &drel.2).min(3);
                if sk > 0 {
                    score += sk;
                    why.push("children with the same names".into());
                }
                if score >= 5 || (score >= 3 && !against.is_empty()) {
                    mine.push(MatchCand { inc: *iid, dst: *did, score, why, against });
                }
            }
        }
        mine.sort_by(|a, b| b.score.cmp(&a.score).then(a.dst.cmp(&b.dst)));
        mine.truncate(5);
        out.extend(mine);
    }
    out.sort_by(|a, b| b.score.cmp(&a.score).then(a.inc.cmp(&b.inc)));
    out
}
