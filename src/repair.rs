//! Repairing broken links: places in the tree that point at a person, family, source, repository
//! or shared note that is no longer there (left behind by an old file or a program that wrote it
//! badly). The data checker lists them first; repairing takes the dead links out, with Undo.

use super::*;

fn keep_notes(v: &mut Vec<u32>, notes: &BTreeMap<u32, NoteRec>, n: &mut usize) {
    let before = v.len();
    v.retain(|i| notes.contains_key(i));
    *n += before - v.len();
}

fn fix_cite(c: &mut Source, sources: &BTreeMap<u32, SourceRec>, notes: &BTreeMap<u32, NoteRec>, src: &mut usize, nts: &mut usize) {
    if c.sid.is_some_and(|s| !sources.contains_key(&s)) {
        c.sid = None;
        *src += 1;
    }
    keep_notes(&mut c.note_refs, notes, nts);
}

fn fix_event(e: &mut Event, sources: &BTreeMap<u32, SourceRec>, notes: &BTreeMap<u32, NoteRec>, src: &mut usize, nts: &mut usize) {
    keep_notes(&mut e.note_refs, notes, nts);
    for c in e.cites.iter_mut() {
        fix_cite(c, sources, notes, src, nts);
    }
}

/// Takes the broken links out of the tree and says what was done, one line per kind.
/// Run it on a copy to see what it would do.
pub(crate) fn repair_links(db: &mut Db) -> Vec<String> {
    let people: BTreeSet<u32> = db.people.keys().copied().collect();
    let fam_ids: BTreeSet<u32> = db.fams.keys().copied().collect();
    let sources = std::mem::take(&mut db.sources);
    let notes = std::mem::take(&mut db.notes);
    let repos: BTreeSet<u32> = db.repos.keys().copied().collect();
    let (mut fam_people, mut src, mut nts, mut rep, mut other, mut empty) = (0usize, 0usize, 0usize, 0usize, 0usize, 0usize);

    // families: partners and children who are not in the tree
    let fixes: Vec<u32> = db
        .fams
        .iter()
        .filter(|(_, f)| f.h.is_some_and(|i| !people.contains(&i)) || f.w.is_some_and(|i| !people.contains(&i)) || f.kids.iter().chain(f.more.iter().map(|m| &m.1)).any(|i| !people.contains(i)))
        .map(|(k, _)| *k)
        .collect();
    for k in fixes {
        let f = db.fams.get_mut(&k).unwrap();
        for side in [&mut f.h, &mut f.w] {
            if side.is_some_and(|i| !people.contains(&i)) {
                *side = None;
                fam_people += 1;
            }
        }
        let before = f.kids.len() + f.more.len();
        f.kids.retain(|i| people.contains(i));
        f.more.retain(|m| people.contains(&m.1));
        fam_people += before - f.kids.len() - f.more.len();
        f.pedi.retain(|i, _| people.contains(i));
        f.frel.retain(|i, _| people.contains(i));
        f.mrel.retain(|i, _| people.contains(i));
    }
    // a family left with nobody in it at all
    let gone: Vec<u32> = db.fams.iter().filter(|(_, f)| f.h.is_none() && f.w.is_none() && f.kids.is_empty() && f.more.is_empty()).map(|(k, _)| *k).collect();
    for k in &gone {
        db.fams.remove(k);
        empty += 1;
    }

    for p in db.people.values_mut() {
        keep_notes(&mut p.note_refs, &notes, &mut nts);
        for c in p.sources.iter_mut() {
            fix_cite(c, &sources, &notes, &mut src, &mut nts);
        }
        for e in p.fx.values_mut().chain(p.events.iter_mut()) {
            fix_event(e, &sources, &notes, &mut src, &mut nts);
        }
        for a in p.alt_names.iter_mut() {
            keep_notes(&mut a.note_refs, &notes, &mut nts);
            for c in a.cites.iter_mut() {
                fix_cite(c, &sources, &notes, &mut src, &mut nts);
            }
        }
        if p.pref_parents.is_some_and(|f| !fam_ids.contains(&f) || gone.contains(&f)) {
            p.pref_parents = None;
            other += 1;
        }
        let before = p.fam_order.len() + p.assoc.len();
        p.fam_order.retain(|f| fam_ids.contains(f) && !gone.contains(f));
        p.assoc.retain(|a| people.contains(&a.other));
        other += before - p.fam_order.len() - p.assoc.len();
    }
    for f in db.fams.values_mut() {
        keep_notes(&mut f.note_refs, &notes, &mut nts);
        for c in f.cites.iter_mut().chain(f.mx.cites.iter_mut()) {
            fix_cite(c, &sources, &notes, &mut src, &mut nts);
        }
        keep_notes(&mut f.mx.note_refs, &notes, &mut nts);
        for e in f.events.iter_mut() {
            fix_event(e, &sources, &notes, &mut src, &mut nts);
        }
    }
    db.sources = sources;
    db.notes = notes;
    for s in db.sources.values_mut() {
        if s.repo.is_some_and(|r| !repos.contains(&r)) {
            s.repo = None;
            rep += 1;
        }
        keep_notes(&mut s.note_refs, &db.notes, &mut nts);
    }
    for r in db.repos.values_mut() {
        keep_notes(&mut r.note_refs, &db.notes, &mut nts);
    }
    let before = db.bookmarks.len();
    db.bookmarks.retain(|i| people.contains(i));
    other += before - db.bookmarks.len();
    if db.home.is_some_and(|h| !people.contains(&h)) {
        db.home = None;
        other += 1;
    }
    for g in db.groups.iter_mut() {
        let before = g.ids.len();
        g.ids.retain(|i| people.contains(i));
        other += before - g.ids.len();
    }

    let mut out = Vec::new();
    if fam_people > 0 {
        out.push(crate::i18n::trf("{} family links to people no longer in the tree", &["", " family links to people no longer in the tree"], &[fam_people.to_string()]));
    }
    if empty > 0 {
        out.push(crate::i18n::trf("{} families left with nobody in them", &["", " families left with nobody in them"], &[empty.to_string()]));
    }
    if src > 0 {
        out.push(crate::i18n::trf("{} citations of sources no longer in the tree", &["", " citations of sources no longer in the tree"], &[src.to_string()]));
    }
    if nts > 0 {
        out.push(crate::i18n::trf("{} links to shared notes no longer in the tree", &["", " links to shared notes no longer in the tree"], &[nts.to_string()]));
    }
    if rep > 0 {
        out.push(crate::i18n::trf("{} sources pointing to a repository no longer in the tree", &["", " sources pointing to a repository no longer in the tree"], &[rep.to_string()]));
    }
    if other > 0 {
        out.push(crate::i18n::trf("{} other links (bookmarks, groups, ties between people, the home person)", &["", " other links (bookmarks, groups, ties between people, the home person)"], &[other.to_string()]));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn broken_links_are_found_and_taken_out() {
        let mut db = Db::default();
        let mut p = Person { name: "Ann Lee".into(), ..Default::default() };
        p.sources.push(Source { sid: Some(77), ..Default::default() });
        p.note_refs = vec![5];
        db.people.insert(1, p);
        db.fams.insert(10, Family { h: Some(1), w: Some(99), kids: vec![1, 98], ..Default::default() });
        db.fams.insert(11, Family { h: Some(97), ..Default::default() });
        db.bookmarks = vec![1, 96];
        let mut copy = db.clone();
        let said = repair_links(&mut copy);
        assert_eq!(said.len(), 5, "{said:?}");
        assert!(said[0].starts_with("3 family links"));
        assert_eq!(copy.fams[&10].w, None);
        assert_eq!(copy.fams[&10].kids, vec![1]);
        assert!(!copy.fams.contains_key(&11));
        assert_eq!(copy.people[&1].sources[0].sid, None);
        assert!(copy.people[&1].note_refs.is_empty());
        assert_eq!(copy.bookmarks, vec![1]);
        // a sound tree is left alone
        assert!(repair_links(&mut copy).is_empty());
    }
}
