//! Notes across the tree: find and replace in every note (showing each match first, with a
//! tick box), topic tags for notes, and private lines (starting with ~) that stay off paper.

use super::*;

/// Where a note is kept.
#[derive(Clone, PartialEq, Debug)]
pub(crate) enum NoteAt {
    Person(u32),
    PersonFact(u32, String),
    PersonEvent(u32, usize),
    Family(u32),
    FamilyEvent(u32, usize),
    Shared(u32),
    Source(u32),
    Repo(u32),
    // not notes: the other words find and replace can look through
    PersonName(u32),
    /// 0 birth, 1 christening, 2 death, 3 burial
    PersonPlace(u32, u8),
    PersonEventPlace(u32, usize),
    PersonEventValue(u32, usize),
    FamilyPlace(u32),
    FamilyEventPlace(u32, usize),
    FamilyEventValue(u32, usize),
}

/// Where find and replace looks: notes, names, places, the details of facts and events.
#[derive(Clone, Copy)]
pub(crate) struct LookIn {
    pub(crate) notes: bool,
    pub(crate) names: bool,
    pub(crate) places: bool,
    pub(crate) facts: bool,
}

/// Every piece of text find and replace looks through, with where it is.
pub(crate) fn all_text(db: &Db, look: LookIn) -> Vec<(NoteAt, &String)> {
    let mut v: Vec<(NoteAt, &String)> = if look.notes { all_notes(db) } else { vec![] };
    for (id, p) in &db.people {
        if look.names {
            v.push((NoteAt::PersonName(*id), &p.name));
        }
        if look.places {
            for (k, s) in [(0u8, &p.bp), (1, &p.chp), (2, &p.dp), (3, &p.bup)] {
                v.push((NoteAt::PersonPlace(*id, k), s));
            }
        }
        for (i, e) in p.events.iter().enumerate() {
            if look.places {
                v.push((NoteAt::PersonEventPlace(*id, i), &e.place));
            }
            if look.facts {
                v.push((NoteAt::PersonEventValue(*id, i), &e.val));
            }
        }
    }
    for (id, f) in &db.fams {
        if look.places {
            v.push((NoteAt::FamilyPlace(*id), &f.mp));
        }
        for (i, e) in f.events.iter().enumerate() {
            if look.places {
                v.push((NoteAt::FamilyEventPlace(*id, i), &e.place));
            }
            if look.facts {
                v.push((NoteAt::FamilyEventValue(*id, i), &e.val));
            }
        }
    }
    v.retain(|(_, t)| !t.is_empty());
    v
}

/// Topic tags a note line can start with, so notes read in order and can be found by topic.
pub(crate) const NOTE_TAGS: &[&str] = &[
    "Birth", "Christening", "Marriage", "Death", "Burial", "Military", "Occupation", "Residence", "Immigration", "Religion", "Education", "Medical", "Research", "Story",
];

/// Every note in the tree, with where it is.
pub(crate) fn all_notes(db: &Db) -> Vec<(NoteAt, &String)> {
    let mut v: Vec<(NoteAt, &String)> = vec![];
    for (id, p) in &db.people {
        v.push((NoteAt::Person(*id), &p.notes));
        for (k, e) in &p.fx {
            v.push((NoteAt::PersonFact(*id, k.clone()), &e.note));
        }
        for (i, e) in p.events.iter().enumerate() {
            v.push((NoteAt::PersonEvent(*id, i), &e.note));
        }
    }
    for (id, f) in &db.fams {
        v.push((NoteAt::Family(*id), &f.notes));
        for (i, e) in f.events.iter().enumerate() {
            v.push((NoteAt::FamilyEvent(*id, i), &e.note));
        }
    }
    for (id, n) in &db.notes {
        v.push((NoteAt::Shared(*id), &n.text));
    }
    for (id, s) in &db.sources {
        v.push((NoteAt::Source(*id), &s.notes));
    }
    for (id, r) in &db.repos {
        v.push((NoteAt::Repo(*id), &r.notes));
    }
    v.retain(|(_, t)| !t.is_empty());
    v
}

pub(crate) fn note_mut<'a>(db: &'a mut Db, at: &NoteAt) -> Option<&'a mut String> {
    match at {
        NoteAt::Person(id) => db.people.get_mut(id).map(|p| &mut p.notes),
        NoteAt::PersonFact(id, k) => db.people.get_mut(id).and_then(|p| p.fx.get_mut(k)).map(|e| &mut e.note),
        NoteAt::PersonEvent(id, i) => db.people.get_mut(id).and_then(|p| p.events.get_mut(*i)).map(|e| &mut e.note),
        NoteAt::Family(id) => db.fams.get_mut(id).map(|f| &mut f.notes),
        NoteAt::FamilyEvent(id, i) => db.fams.get_mut(id).and_then(|f| f.events.get_mut(*i)).map(|e| &mut e.note),
        NoteAt::Shared(id) => db.notes.get_mut(id).map(|n| &mut n.text),
        NoteAt::Source(id) => db.sources.get_mut(id).map(|s| &mut s.notes),
        NoteAt::Repo(id) => db.repos.get_mut(id).map(|r| &mut r.notes),
        NoteAt::PersonName(id) => db.people.get_mut(id).map(|p| &mut p.name),
        NoteAt::PersonPlace(id, k) => db.people.get_mut(id).map(|p| match k {
            0 => &mut p.bp,
            1 => &mut p.chp,
            2 => &mut p.dp,
            _ => &mut p.bup,
        }),
        NoteAt::PersonEventPlace(id, i) => db.people.get_mut(id).and_then(|p| p.events.get_mut(*i)).map(|e| &mut e.place),
        NoteAt::PersonEventValue(id, i) => db.people.get_mut(id).and_then(|p| p.events.get_mut(*i)).map(|e| &mut e.val),
        NoteAt::FamilyPlace(id) => db.fams.get_mut(id).map(|f| &mut f.mp),
        NoteAt::FamilyEventPlace(id, i) => db.fams.get_mut(id).and_then(|f| f.events.get_mut(*i)).map(|e| &mut e.place),
        NoteAt::FamilyEventValue(id, i) => db.fams.get_mut(id).and_then(|f| f.events.get_mut(*i)).map(|e| &mut e.val),
    }
}

/// Who or what a note belongs to, in words.
pub(crate) fn note_owner(db: &Db, at: &NoteAt) -> String {
    let who = |id: &u32| db.people.get(id).map(display_name).unwrap_or_default();
    let fam = |id: &u32| {
        db.fams
            .get(id)
            .map(|f| [f.h, f.w].into_iter().flatten().filter_map(|x| db.people.get(&x)).map(display_name).collect::<Vec<_>>().join(" & "))
            .unwrap_or_default()
    };
    match at {
        NoteAt::Person(id) => who(id),
        NoteAt::PersonFact(id, k) => format!("{} ({})", who(id), fact_name(k)),
        NoteAt::PersonEvent(id, i) => format!("{} ({})", who(id), db.people.get(id).and_then(|p| p.events.get(*i)).map(|e| e.kind.clone()).unwrap_or_default()),
        NoteAt::Family(id) => format!("Family: {}", fam(id)),
        NoteAt::FamilyEvent(id, i) => format!("Family: {} ({})", fam(id), db.fams.get(id).and_then(|f| f.events.get(*i)).map(|e| e.kind.clone()).unwrap_or_default()),
        NoteAt::Shared(id) => format!("Shared note #{}", id),
        NoteAt::Source(id) => format!("Source: {}", db.sources.get(id).map(source_title).unwrap_or_default()),
        NoteAt::Repo(id) => format!("Repository: {}", db.repos.get(id).map(|r| r.name.clone()).unwrap_or_default()),
        NoteAt::PersonName(id) => format!("{} (name)", who(id)),
        NoteAt::PersonPlace(id, k) => format!("{} ({} place)", who(id), ["birth", "christening", "death", "burial"][(*k as usize).min(3)]),
        NoteAt::PersonEventPlace(id, i) => format!("{} ({} place)", who(id), db.people.get(id).and_then(|p| p.events.get(*i)).map(|e| e.kind.to_lowercase()).unwrap_or_default()),
        NoteAt::PersonEventValue(id, i) => format!("{} ({})", who(id), db.people.get(id).and_then(|p| p.events.get(*i)).map(|e| e.kind.to_lowercase()).unwrap_or_default()),
        NoteAt::FamilyPlace(id) => format!("Family: {} (marriage place)", fam(id)),
        NoteAt::FamilyEventPlace(id, i) => format!("Family: {} ({} place)", fam(id), db.fams.get(id).and_then(|f| f.events.get(*i)).map(|e| e.kind.to_lowercase()).unwrap_or_default()),
        NoteAt::FamilyEventValue(id, i) => format!("Family: {} ({})", fam(id), db.fams.get(id).and_then(|f| f.events.get(*i)).map(|e| e.kind.to_lowercase()).unwrap_or_default()),
    }
}

fn fact_name(k: &str) -> String {
    match k {
        "BIRT" => "birth".into(),
        "CHR" => "christening".into(),
        "DEAT" => "death".into(),
        "BURI" => "burial".into(),
        _ => k.to_lowercase(),
    }
}

/// Where `find` occurs in `text` (byte ranges), ignoring case unless `case` is set. With
/// `whole`, only where it is a whole word.
pub(crate) fn find_in(text: &str, find: &str, case: bool, whole: bool) -> Vec<(usize, usize)> {
    if find.is_empty() {
        return vec![];
    }
    let mut out = vec![];
    let (hay, needle) = if case { (text.to_string(), find.to_string()) } else { (text.to_lowercase(), find.to_lowercase()) };
    // Lower-casing can change byte lengths for a few letters; then only exact-case matching is safe.
    if hay.len() != text.len() || needle.len() != find.len() {
        return if case { vec![] } else { find_in(text, find, true, whole) };
    }
    let mut from = 0;
    while let Some(i) = hay[from..].find(&needle) {
        let s = from + i;
        let e = s + needle.len();
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
        if !whole || (!word(text[..s].chars().next_back()) && !word(text[e..].chars().next())) {
            out.push((s, e));
        }
        from = e.max(s + 1);
        while from < text.len() && !text.is_char_boundary(from) {
            from += 1;
        }
    }
    out
}

/// `text` with every match of `find` replaced.
pub(crate) fn replace_in(text: &str, find: &str, with: &str, case: bool, whole: bool) -> String {
    let mut out = String::new();
    let mut last = 0;
    for (s, e) in find_in(text, find, case, whole) {
        out.push_str(&text[last..s]);
        out.push_str(with);
        last = e;
    }
    out.push_str(&text[last..]);
    out
}

/// A note without its private lines (lines starting with ~), for printing and private copies.
pub(crate) fn public_text(t: &str) -> String {
    if !t.contains('~') {
        return t.to_string();
    }
    t.lines().filter(|l| !l.trim_start().starts_with('~')).collect::<Vec<_>>().join("\n")
}

/// The tree with private note lines taken out.
pub(crate) fn without_private_notes(mut db: Db) -> Db {
    for p in db.people.values_mut() {
        p.notes = public_text(&p.notes);
        for e in p.fx.values_mut().chain(p.events.iter_mut()) {
            e.note = public_text(&e.note);
        }
    }
    for f in db.fams.values_mut() {
        f.notes = public_text(&f.notes);
        for e in f.events.iter_mut() {
            e.note = public_text(&e.note);
        }
    }
    for n in db.notes.values_mut() {
        n.text = public_text(&n.text);
    }
    for s in db.sources.values_mut() {
        s.notes = public_text(&s.notes);
    }
    db.each_cite_mut(&mut |c| c.note = public_text(&c.note));
    db
}

/// A short bit of the note around a match, for the list of matches.
fn context(text: &str, s: usize, e: usize) -> (String, String, String) {
    let mut a = s.saturating_sub(40);
    while !text.is_char_boundary(a) {
        a -= 1;
    }
    let mut b = (e + 40).min(text.len());
    while !text.is_char_boundary(b) {
        b += 1;
    }
    let pre = format!("{}{}", if a > 0 { "..." } else { "" }, &text[a..s]).replace('\n', " ");
    let post = format!("{}{}", &text[e..b], if b < text.len() { "..." } else { "" }).replace('\n', " ");
    (pre, text[s..e].to_string(), post)
}

/// True for a name typed all in capitals ("HARWOOD"), with at least two letters.
pub(crate) fn shouting(s: &str) -> bool {
    // initials alone ("W J", "J. H.") are not shouting: some word must have two letters or more
    s.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().count() >= 2) && s.chars().any(|c| c.is_uppercase()) && !s.chars().any(|c| c.is_lowercase())
}

/// A name in capitals turned to mixed case: "MCINTOSH" -> "McIntosh", "O'BRIEN" -> "O'Brien",
/// "SMITH-JONES" -> "Smith-Jones", "VAN BUREN" -> "Van Buren". Other names are left as they are.
pub(crate) fn mixed_case(s: &str) -> String {
    if !shouting(s) {
        return s.to_string();
    }
    let mut out = String::new();
    let mut start = true;
    let mut word = String::new();
    for c in s.chars() {
        if c.is_alphabetic() {
            out.extend(if start { c.to_uppercase().collect::<Vec<_>>() } else { c.to_lowercase().collect() });
            word.push(c);
            start = false;
            // "Mc" is followed by a capital
            if word == "MC" {
                start = true;
            }
        } else {
            out.push(c);
            word.clear();
            start = true;
        }
    }
    out
}

/// People with a given name or surname typed all in capitals, with the names they would get.
pub(crate) fn names_in_capitals(db: &Db) -> Vec<(u32, String, String)> {
    db.people
        .iter()
        .filter(|(_, p)| shouting(&p.given) || shouting(&p.surname))
        .map(|(id, p)| (*id, crate::genealogy::compose_name(&p.given, &p.surname), crate::genealogy::compose_name(&mixed_case(&p.given), &mixed_case(&p.surname))))
        .filter(|(_, was, now)| was != now)
        .collect()
}

impl App {
    pub(crate) fn notes_replace_window(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        if !self.x.nfr_open {
            return;
        }
        let mut open = true;
        let mut apply = false;
        let mut caps_apply = false;
        crate::look::window_of("nfr_open", crate::look::wtitle(crate::i18n::tr("Find and replace"))).open(&mut open).default_size([640.0, 520.0]).show(ctx, |ui| {
            egui::Grid::new("nfr").num_columns(2).show(ui, |ui| {
                ui.label(crate::i18n::tr("Find"));
                let r = ui.add(egui::TextEdit::singleline(&mut self.x.nfr_find).desired_width(320.0));
                if r.changed() {
                    self.x.nfr_skip.clear();
                }
                // typing goes straight into Find when the window opens
                let fid = egui::Id::new("nfr_focused");
                if !ui.ctx().data(|d| d.get_temp::<bool>(fid).unwrap_or(false)) {
                    r.request_focus();
                    ui.ctx().data_mut(|d| d.insert_temp(fid, true));
                }
                ui.end_row();
                ui.label(crate::i18n::tr("Replace with"));
                ui.add(egui::TextEdit::singleline(&mut self.x.nfr_with).hint_text(crate::i18n::tr("leave empty to delete the words")).desired_width(320.0));
                ui.end_row();
            });
            ui.horizontal(|ui| {
                if ui.checkbox(&mut self.x.nfr_case, crate::i18n::tr("Match capitals")).changed() || ui.checkbox(&mut self.x.nfr_whole, crate::i18n::tr("Whole words only")).changed() {
                    self.x.nfr_skip.clear();
                }
            });
            ui.horizontal(|ui| {
                ui.label(crate::i18n::tr("Look in:"));
                let mut notes = !self.x.nfr_no_notes;
                let mut ch = ui.checkbox(&mut notes, crate::i18n::tr("Notes")).changed();
                self.x.nfr_no_notes = !notes;
                ch |= ui.checkbox(&mut self.x.nfr_names, crate::i18n::tr("Names")).changed();
                ch |= ui.checkbox(&mut self.x.nfr_places, crate::i18n::tr("Places")).on_hover_text(crate::i18n::tr("Birth, christening, death, burial, marriage and event places. A renamed place keeps its map pin.")).changed();
                ch |= ui.checkbox(&mut self.x.nfr_facts, crate::i18n::tr("Fact details")).on_hover_text(crate::i18n::tr("What an event says, such as an occupation, a religion or a description")).changed();
                if ch {
                    self.x.nfr_skip.clear();
                }
            });
            let caps = names_in_capitals(&self.db);
            if !caps.is_empty() {
                egui::CollapsingHeader::new(crate::i18n::trf("Names typed in CAPITALS ({})", &["Names typed in CAPITALS (", ")"], &[caps.len().to_string()])).id_salt("nfr_caps").show(ui, |ui| {
                    ui.weak(crate::i18n::tr("Turns names like HARWOOD into Harwood. Untick any to leave as it is."));
                    let ticked = caps.iter().filter(|c| !self.x.caps_skip.contains(&c.0)).count();
                    if ui.add_enabled(ticked > 0, egui::Button::new(crate::i18n::trf("Change {} ticked to mixed case", &["Change ", " ticked to mixed case"], &[ticked.to_string()]))).clicked() {
                        caps_apply = true;
                    }
                    egui::ScrollArea::vertical().id_salt("nfr_caps_list").max_height(180.0).show(ui, |ui| {
                        for (id, was, now) in &caps {
                            ui.horizontal(|ui| {
                                let mut on = !self.x.caps_skip.contains(id);
                                if ui.checkbox(&mut on, "").changed() {
                                    if on {
                                        self.x.caps_skip.remove(id);
                                    } else {
                                        self.x.caps_skip.insert(*id);
                                    }
                                }
                                ui.label(RichText::new(was).weak());
                                ui.label("->");
                                if ui.link(RichText::new(now).strong()).clicked() {
                                    *act = Some(Action::Select(*id));
                                }
                            });
                        }
                    });
                });
                ui.separator();
            }
            let look = LookIn { notes: !self.x.nfr_no_notes, names: self.x.nfr_names, places: self.x.nfr_places, facts: self.x.nfr_facts };
            ui.separator();
            let hits: Vec<(NoteAt, usize, (String, String, String))> = all_text(&self.db, look)
                .into_iter()
                .flat_map(|(at, t)| {
                    find_in(t, &self.x.nfr_find, self.x.nfr_case, self.x.nfr_whole).into_iter().map(move |(s, e)| (at.clone(), s, context(t, s, e)))
                })
                .collect();
            if self.x.nfr_find.is_empty() {
                ui.weak(crate::i18n::tr("Type the words to find, and tick where to look. Notes covers every note: people, families, events, shared notes, sources and repositories."));
                return;
            }
            let notes_hit: Vec<&NoteAt> = {
                let mut v: Vec<&NoteAt> = hits.iter().map(|h| &h.0).collect();
                v.dedup();
                v
            };
            ui.label(crate::i18n::trf("{} matches in {} places. Untick any to leave it as it is.", &["", " matches in ", " places. Untick any to leave it as it is."], &[(hits.len()).to_string(), (notes_hit.len()).to_string()]));
            let ticked = notes_hit.iter().filter(|a| !self.x.nfr_skip.contains(&format!("{:?}", a))).count();
            ui.horizontal(|ui| {
                if ui.add_enabled(ticked > 0, egui::Button::new(crate::i18n::trf("Replace in {} ticked", &["Replace in ", " ticked"], &[(ticked).to_string()]))).clicked() {
                    apply = true;
                }
                ui.label(RichText::new(crate::i18n::tr("Undo (Ctrl+Z) puts them back.")).small().weak());
            });
            ui.separator();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                let mut last: Option<&NoteAt> = None;
                for (at, _, (pre, m, post)) in hits.iter().take(1000) {
                    if last != Some(at) {
                        last = Some(at);
                        let key = format!("{:?}", at);
                        ui.horizontal(|ui| {
                            let mut on = !self.x.nfr_skip.contains(&key);
                            if ui.checkbox(&mut on, "").changed() {
                                if on {
                                    self.x.nfr_skip.remove(&key);
                                } else {
                                    self.x.nfr_skip.insert(key.clone());
                                }
                            }
                            let owner = note_owner(&self.db, at);
                            let person = match at {
                                NoteAt::Person(i) | NoteAt::PersonFact(i, _) | NoteAt::PersonEvent(i, _) | NoteAt::PersonName(i) | NoteAt::PersonPlace(i, _) | NoteAt::PersonEventPlace(i, _) | NoteAt::PersonEventValue(i, _) => Some(*i),
                                NoteAt::Family(f) | NoteAt::FamilyEvent(f, _) | NoteAt::FamilyPlace(f) | NoteAt::FamilyEventPlace(f, _) | NoteAt::FamilyEventValue(f, _) => self.db.fams.get(f).and_then(|f| f.h.or(f.w)),
                                _ => None,
                            };
                            match person {
                                Some(p) => {
                                    if ui.link(RichText::new(owner).strong()).clicked() {
                                        *act = Some(Action::Select(p));
                                    }
                                }
                                None => {
                                    ui.label(RichText::new(owner).strong());
                                }
                            }
                        });
                    }
                    ui.horizontal_wrapped(|ui| {
                        ui.add_space(28.0);
                        ui.spacing_mut().item_spacing.x = 0.0;
                        ui.label(RichText::new(pre).weak());
                        ui.label(RichText::new(m).strong().background_color(ui.visuals().selection.bg_fill));
                        ui.label(RichText::new(format!("  ->  {}  ", self.x.nfr_with)).italics());
                        ui.label(RichText::new(post).weak());
                    });
                }
                if hits.len() > 1000 {
                    ui.weak(crate::i18n::trf("...and {} more matches (all are replaced).", &["...and ", " more matches (all are replaced)."], &[(hits.len() - 1000).to_string()]));
                }
            });
        });
        if caps_apply {
            let mut n = 0;
            for (id, _, _) in names_in_capitals(&self.db) {
                if self.x.caps_skip.contains(&id) {
                    continue;
                }
                if let Some(p) = self.db.people.get_mut(&id) {
                    p.given = mixed_case(&p.given);
                    p.surname = mixed_case(&p.surname);
                    p.name = crate::genealogy::compose_name(&p.given, &p.surname);
                    n += 1;
                }
            }
            self.x.caps_skip.clear();
            self.x.next_label = Some(format!("Names in capitals to mixed case ({n})"));
            self.dirty = true;
            self.status = crate::i18n::trf("{} names changed to mixed case.", &["", " names changed to mixed case."], &[n.to_string()]);
        }
        if apply {
            let targets: Vec<NoteAt> = {
                let mut v: Vec<NoteAt> = all_text(&self.db, LookIn { notes: !self.x.nfr_no_notes, names: self.x.nfr_names, places: self.x.nfr_places, facts: self.x.nfr_facts })
                    .into_iter()
                    .filter(|(at, t)| !find_in(t, &self.x.nfr_find, self.x.nfr_case, self.x.nfr_whole).is_empty() && !self.x.nfr_skip.contains(&format!("{:?}", at)))
                    .map(|(at, _)| at)
                    .collect();
                v.dedup();
                v
            };
            let (f, w, c, wh) = (self.x.nfr_find.clone(), self.x.nfr_with.clone(), self.x.nfr_case, self.x.nfr_whole);
            let mut n = 0;
            for at in &targets {
                if let Some(t) = note_mut(&mut self.db, at) {
                    *t = replace_in(t, &f, &w, c, wh);
                    n += 1;
                }
                // a name is kept three ways: the whole name and its two halves
                if let NoteAt::PersonName(id) = at {
                    if let Some(p) = self.db.people.get_mut(id) {
                        p.given = replace_in(&p.given, &f, &w, c, wh);
                        p.surname = replace_in(&p.surname, &f, &w, c, wh);
                    }
                }
            }
            // a renamed place keeps its map pin
            if self.x.nfr_places {
                let moved: Vec<(String, String)> = self.db.place_coords.keys().map(|k| (k.clone(), replace_in(k, &f, &w, c, wh))).filter(|(a, b)| a != b).collect();
                for (a, b) in moved {
                    if let Some(v) = self.db.place_coords.remove(&a) {
                        self.db.place_coords.entry(b).or_insert(v);
                    }
                }
            }
            self.x.next_label = Some(format!("Replaced \"{}\" in {} places", f, n));
            self.dirty = true;
            self.status = crate::i18n::trf("Replaced \"{}\" with \"{}\" in {} places.", &["Replaced \"", "\" with \"", "\" in ", " places."], &[(f).to_string(), (w).to_string(), (n).to_string()]);
        }
        if !open {
            ctx.data_mut(|d| d.remove::<bool>(egui::Id::new("nfr_focused")));
        }
        self.x.nfr_open = open;
    }
}

/// A menu of topic tags for a note: picking one starts a new line "Tag: " at the end.
pub(crate) fn note_tag_menu(ui: &mut egui::Ui, text: &mut String) {
    ui.menu_button(crate::i18n::tr("Add a tag"), |ui| {
        ui.label(RichText::new(crate::i18n::tr("Starts a new line with the topic, e.g. \"Military: \"")).small().weak());
        for t in NOTE_TAGS {
            if ui.button(crate::i18n::trv(t)).clicked() {
                if !text.is_empty() && !text.ends_with('\n') {
                    text.push('\n');
                }
                text.push_str(&format!("{}: ", t));
                ui.close_menu();
            }
        }
        ui.separator();
        if ui.button(crate::i18n::tr("Private line (~)")).on_hover_text(crate::i18n::tr("A line starting with ~ is kept in the tree but left off printouts and private copies")).clicked() {
            if !text.is_empty() && !text.ends_with('\n') {
                text.push('\n');
            }
            text.push_str("~ ");
            ui.close_menu();
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_in_capitals_turn_to_mixed_case() {
        assert_eq!(mixed_case("MCINTOSH"), "McIntosh");
        assert_eq!(mixed_case("O'BRIEN"), "O'Brien");
        assert_eq!(mixed_case("SMITH-JONES"), "Smith-Jones");
        assert_eq!(mixed_case("VAN BUREN"), "Van Buren");
        assert_eq!(mixed_case("ÅSTRÖM"), "Åström");
        assert_eq!(mixed_case("MacDonald"), "MacDonald");
        assert_eq!(mixed_case("J"), "J");
        assert!(!shouting("Harwood") && shouting("HARWOOD") && !shouting("J."));
        // initials are left alone
        assert!(!shouting("W J") && !shouting("J. H.") && shouting("J. H. MILLER"));
        assert_eq!(mixed_case("M H"), "M H");
    }

    #[test]
    fn finding_and_replacing_words() {
        let t = "Twin Falls, ID. Moved from twin falls in 1950. Twin Fallsville is elsewhere.";
        assert_eq!(find_in(t, "twin falls", false, false).len(), 3);
        assert_eq!(find_in(t, "twin falls", false, true).len(), 2, "not inside Twin Fallsville");
        assert_eq!(find_in(t, "Twin Falls", true, false).len(), 2);
        assert_eq!(replace_in(t, "twin falls", "Twin Falls, Idaho", false, true), "Twin Falls, Idaho, ID. Moved from Twin Falls, Idaho in 1950. Twin Fallsville is elsewhere.");
        assert_eq!(replace_in("aaa", "a", "b", true, false), "bbb");
        assert!(find_in("x", "", false, false).is_empty());
        // letters outside plain ASCII
        assert_eq!(find_in("Müller und müller", "MÜLLER", false, false).len(), 2);
    }

    #[test]
    fn replacing_across_the_tree_reaches_every_kind_of_note() {
        let t = "0 HEAD\n0 @I1@ INDI\n1 NAME Ann /Lee/\n1 NOTE Lived in Twin Falls.\n1 BIRT\n2 DATE 1900\n2 NOTE Born in Twin Falls\n0 @F1@ FAM\n1 HUSB @I1@\n1 NOTE Farm near Twin Falls\n0 @S1@ SOUR\n1 TITL Twin Falls Times\n1 NOTE Twin Falls paper\n0 @N1@ NOTE Shared: Twin Falls\n0 TRLR\n";
        let mut db = gedcom::parse_ged(t);
        let all = all_notes(&db);
        let hits: usize = all.iter().map(|(_, t)| find_in(t, "twin falls", false, false).len()).sum();
        assert_eq!(hits, 5, "{:?}", all.iter().map(|(a, t)| (a, t.to_string())).collect::<Vec<_>>());
        let ats: Vec<NoteAt> = all.into_iter().map(|(a, _)| a).collect();
        for at in &ats {
            let t = note_mut(&mut db, at).unwrap();
            *t = replace_in(t, "twin falls", "Twin Falls, Idaho", false, true);
        }
        let after: usize = all_notes(&db).iter().map(|(_, t)| find_in(t, "Twin Falls, Idaho", true, false).len()).sum();
        assert_eq!(after, 5);
        assert!(ats.iter().all(|a| !note_owner(&db, a).is_empty()));
    }

    #[test]
    fn private_lines_stay_off_paper() {
        assert_eq!(public_text("Kept.\n~ Not for printing.\nAlso kept."), "Kept.\nAlso kept.");
        assert_eq!(public_text("No tilde"), "No tilde");
        let mut db = Db::default();
        db.people.insert(1, Person { name: "A".into(), notes: "Open\n~secret".into(), ..Default::default() });
        let d = without_private_notes(db);
        assert_eq!(d.people[&1].notes, "Open");
    }
}

#[cfg(test)]
mod look_in_tests {
    use super::*;

    #[test]
    fn places_names_and_facts_are_found_only_when_asked() {
        let mut db = Db::default();
        db.people.insert(1, Person { name: "Ann USA Lee".into(), bp: "Boise, Idaho, USA".into(), notes: "Born in the USA".into(), events: vec![Event { kind: "Occupation".into(), val: "USA mail".into(), place: "Ohio, USA".into(), ..Default::default() }], ..Default::default() });
        db.fams.insert(9, Family { h: Some(1), mp: "Utah, USA".into(), ..Default::default() });
        let count = |l: LookIn| all_text(&db, l).into_iter().filter(|(_, t)| !find_in(t, "USA", true, true).is_empty()).count();
        let none = LookIn { notes: false, names: false, places: false, facts: false };
        assert_eq!(count(LookIn { notes: true, ..none }), 1);
        assert_eq!(count(LookIn { places: true, ..none }), 3, "birth, event and marriage places");
        assert_eq!(count(LookIn { names: true, ..none }), 1);
        assert_eq!(count(LookIn { facts: true, ..none }), 1);
        // and each can be changed where it is
        let at = NoteAt::FamilyPlace(9);
        let t = note_mut(&mut db, &at).unwrap();
        *t = replace_in(t, "USA", "United States", true, true);
        assert_eq!(db.fams[&9].mp, "Utah, United States");
    }
}
