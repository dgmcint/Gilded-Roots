//! More about a person: never married, no warnings about them, cause of death, what they looked
//! like, their married name and what else they were called; and what the Family tab and the People
//! tab say about them (ages at marriage and death, the letters of their LDS ordinances).

use super::*;

/// The letters of the LDS ordinances, in order, with what each stands for.
pub(crate) const LDS_LETTERS: [(char, &str); 6] = [
    ('B', "LDS baptism"),
    ('C', "LDS confirmation"),
    ('I', "LDS initiatory"),
    ('E', "LDS endowment"),
    ('P', "LDS child sealing"),
    ('S', "LDS spouse sealing"),
];

/// Someone's age on a date: the years, and whether it is sure (both dates whole) or worked out
/// from the years alone. None when a year is missing or the dates cannot be right.
pub(crate) fn age_on(born: &str, on: &str) -> Option<(i32, bool)> {
    let (y, sure) = match (crate::tools::whole_date(born), crate::tools::whole_date(on)) {
        (Ok(a), Ok(b)) if is_plain(born) && is_plain(on) => {
            if b < a {
                return None;
            }
            (crate::tools::span(a, b).0, true)
        }
        _ => (parse_date(on).0? - parse_date(born).0?, false),
    };
    (0..=125).contains(&y).then_some((y, sure))
}

/// A date with nothing before the day ("about 3 May 1850" is not one).
fn is_plain(d: &str) -> bool {
    let d = d.trim().to_ascii_lowercase();
    d.starts_with(|c: char| c.is_ascii_digit()) || !["ab", "be", "af", "bet", "ca", "c.", "est", "cal", "from", "to", "int", "~"].iter().any(|w| d.starts_with(w))
}

/// "24", or "about 24" when only the years are known.
pub(crate) fn age_words((y, sure): (i32, bool)) -> String {
    if sure { y.to_string() } else { crate::i18n::trf("about {}", &["about ", ""], &[y.to_string()]) }
}

impl Person {
    /// Marked as never married: GEDCOM's "number of marriages", 0.
    pub(crate) fn never_married(&self) -> bool {
        self.events.iter().any(|e| e.kind == "Number of marriages" && e.val.trim() == "0")
    }

    pub(crate) fn set_never_married(&mut self, on: bool) {
        self.events.retain(|e| e.kind != "Number of marriages" || (!on && e.val.trim() != "0"));
        if on {
            self.events.push(Event { kind: "Number of marriages".into(), val: "0".into(), ..Default::default() });
        }
    }

    pub(crate) fn cause_of_death(&self) -> &str {
        self.fx.get("DEAT").map_or("", |e| e.cause.as_str())
    }

    pub(crate) fn set_cause_of_death(&mut self, v: &str) {
        if v.is_empty() && !self.fx.contains_key("DEAT") {
            return;
        }
        self.fx.entry("DEAT".into()).or_default().cause = v.to_string();
    }

    /// The first event of a kind that says something ("Occupation": "Farmer").
    pub(crate) fn event_value(&self, kind: &str) -> &str {
        self.events.iter().find(|e| e.kind == kind && !e.val.trim().is_empty()).map_or("", |e| e.val.as_str())
    }

    /// What they looked like. Emptied, the event goes too unless it holds something else.
    pub(crate) fn set_description(&mut self, v: &str) {
        let kind = "Physical description";
        let at = self.events.iter().position(|e| e.kind == kind && !e.val.trim().is_empty()).or_else(|| self.events.iter().position(|e| e.kind == kind));
        match at {
            Some(i) => {
                let e = &mut self.events[i];
                e.val = v.to_string();
                let bare = e.val.is_empty() && e.date.is_empty() && e.place.is_empty() && e.note.is_empty() && e.cites.is_empty() && e.note_refs.is_empty() && e.extra.is_empty();
                if bare {
                    self.events.remove(i);
                }
            }
            None if !v.is_empty() => self.events.push(Event { kind: kind.into(), val: v.to_string(), ..Default::default() }),
            None => {}
        }
    }

    /// The first other name of a kind ("married", "aka"): given names and surname.
    pub(crate) fn other_name(&self, kind: &str) -> (String, String) {
        self.alt_names.iter().find(|a| a.kind == kind).map(|a| (a.given.clone(), a.surname.clone())).unwrap_or_default()
    }

    /// Emptied, the name goes too unless it holds something else.
    pub(crate) fn set_other_name(&mut self, kind: &str, given: &str, surname: &str) {
        match self.alt_names.iter().position(|a| a.kind == kind) {
            Some(i) => {
                let a = &mut self.alt_names[i];
                a.given = given.to_string();
                a.surname = surname.to_string();
                let more = [&a.prefix, &a.suffix, &a.nick, &a.note].iter().any(|s| !s.is_empty()) || !a.cites.is_empty() || !a.note_refs.is_empty() || !a.extra.is_empty();
                if given.is_empty() && surname.is_empty() && !more {
                    self.alt_names.remove(i);
                }
            }
            None if !given.is_empty() || !surname.is_empty() => {
                self.alt_names.push(AltName { kind: kind.into(), given: given.into(), surname: surname.into(), ..Default::default() });
            }
            None => {}
        }
    }
}

impl Db {
    /// Which LDS ordinances someone has, a place for each letter: "BC-EP-". An ordinance counts
    /// when it has a date, a temple or a status, as in the list of missing ordinances.
    pub(crate) fn lds_letters(&self, id: u32) -> String {
        let Some(p) = self.people.get(&id) else { return String::new() };
        let has = |k: &str| {
            if k == "LDS spouse sealing" {
                return self.fams_of(id).iter().filter_map(|f| self.fams.get(f)).any(|f| f.events.iter().any(|e| e.kind == k && crate::lists::ordinance_done(e)));
            }
            p.events.iter().any(|e| e.kind == k && crate::lists::ordinance_done(e))
        };
        LDS_LETTERS.iter().map(|(c, k)| if has(k) { *c } else { '-' }).collect()
    }

    /// The people someone has a family with, each once.
    pub(crate) fn spouses(&self, id: u32) -> Vec<u32> {
        let mut out = Vec::new();
        for f in self.fams_of(id).iter().filter_map(|f| self.fams.get(f)) {
            if let Some(o) = if f.h == Some(id) { f.w } else { f.h } {
                if self.people.contains_key(&o) && !out.contains(&o) {
                    out.push(o);
                }
            }
        }
        out
    }

    /// "24 when they married · died at 71": what the Family tab says under a husband or wife.
    pub(crate) fn ages_line(&self, id: u32, married: &str) -> String {
        let Some(p) = self.people.get(&id) else { return String::new() };
        let mut v = Vec::new();
        if let Some(a) = age_on(&p.bd, married) {
            v.push(crate::i18n::trf("Age at marriage: {}", &["Age at marriage: ", ""], &[age_words(a)]));
        }
        if let Some(a) = age_on(&p.bd, &p.dd) {
            v.push(crate::i18n::trf("Age at death: {}", &["Age at death: ", ""], &[age_words(a)]));
        }
        v.join("  \u{00b7}  ")
    }
}

/// The rows of the person editor for these details; `rest` false gives the names, true the rest.
pub(crate) fn edit_rows(ui: &mut egui::Ui, p: &mut Person, rest: bool) {
    let tr = crate::i18n::tr;
    if rest {
        ui.label(tr("Physical description"));
        let mut v = p.event_value("Physical description").to_string();
        if ui.add(egui::TextEdit::singleline(&mut v).hint_text(tr("e.g. tall, red hair, blue eyes")).desired_width(320.0)).changed() {
            p.set_description(&v);
        }
        ui.end_row();
        ui.label("");
        ui.vertical(|ui| {
            let mut never = p.never_married();
            if ui.checkbox(&mut never, tr("Never married")).changed() {
                p.set_never_married(never);
            }
            ui.checkbox(&mut p.no_warn, tr("Don't warn me about this person")).on_hover_text(tr("The data checker leaves them out, for someone who looks wrong but is right (a mother at 12, a life of 112 years). Mistakes in the family links are still shown."));
        });
        ui.end_row();
        return;
    }
    for (kind, label) in [("married", "Married name"), ("aka", "Also known as")] {
        let (mut g, mut s) = p.other_name(kind);
        let new = g.is_empty() && s.is_empty();
        ui.label(crate::i18n::trv(label));
        ui.horizontal(|ui| {
            let a = ui.add(egui::TextEdit::singleline(&mut g).hint_text(tr("given names")).desired_width(160.0));
            let b = ui.add(egui::TextEdit::singleline(&mut s).hint_text(tr("surname")).desired_width(152.0));
            if a.changed() || b.changed() {
                // a married name keeps the given names unless others are typed
                if kind == "married" && new && b.changed() && !s.is_empty() {
                    g = p.given.clone();
                }
                p.set_other_name(kind, &g, &s);
            }
        });
        ui.end_row();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Db {
        let mut db = Db::default();
        db.people.insert(1, Person { name: "Tom Lee".into(), given: "Tom".into(), surname: "Lee".into(), sex: "M".into(), bd: "3 May 1850".into(), dd: "2 May 1920".into(), ..Default::default() });
        db.people.insert(2, Person { name: "Ann Ray".into(), given: "Ann".into(), surname: "Ray".into(), sex: "F".into(), bd: "1855".into(), ..Default::default() });
        db.people.insert(3, Person { name: "Kit Lee".into(), given: "Kit".into(), surname: "Lee".into(), bd: "1840".into(), ..Default::default() });
        db.fams.insert(1, Family { h: Some(1), w: Some(2), md: "3 May 1875".into(), kids: vec![3], ..Default::default() });
        db
    }

    #[test]
    fn ages_are_exact_only_with_whole_dates() {
        assert_eq!(age_on("3 May 1850", "2 May 1920"), Some((69, true)));
        assert_eq!(age_on("3 May 1850", "3 May 1920"), Some((70, true)));
        assert_eq!(age_on("1850", "3 May 1920"), Some((70, false)));
        assert_eq!(age_on("about 3 May 1850", "3 May 1920"), Some((70, false)));
        assert_eq!(age_on("ABT 3 MAY 1850", "3 MAY 1920"), Some((70, false)));
        assert_eq!(age_on("3 May 1920", "3 May 1850"), None);
        assert_eq!(age_on("", "3 May 1850"), None);
        let db = tree();
        assert_eq!(db.ages_line(1, "3 May 1875"), "Age at marriage: 25  \u{00b7}  Age at death: 69");
        assert_eq!(db.ages_line(2, "3 May 1875"), "Age at marriage: about 20");
    }

    #[test]
    fn the_new_details_come_back_from_a_gedcom_and_a_family_record() {
        let mut db = tree();
        {
            let p = db.people.get_mut(&1).unwrap();
            p.set_never_married(true);
            p.set_never_married(true);
            assert_eq!(p.events.len(), 1);
            p.no_warn = true;
            p.set_cause_of_death("Pneumonia");
            p.set_description("Tall, red hair");
            p.set_other_name("aka", "Red", "Lee");
        }
        db.people.get_mut(&2).unwrap().set_other_name("married", "Ann", "Lee");
        let ged = to_ged(&db);
        for want in ["1 NMR 0", "2 CAUS Pneumonia", "1 DSCR Tall, red hair", "1 _NOWARN Y"] {
            assert!(ged.contains(want), "{want}\n{ged}");
        }
        let back = parse_ged(&ged);
        let p = back.people.values().find(|p| p.given == "Tom").unwrap();
        assert!(p.never_married() && p.no_warn);
        assert_eq!((p.cause_of_death(), p.event_value("Physical description")), ("Pneumonia", "Tall, red hair"));
        assert_eq!(p.other_name("aka"), ("Red".to_string(), "Lee".to_string()));
        let a = back.people.values().find(|p| p.given == "Ann").unwrap();
        assert_eq!(a.other_name("married"), ("Ann".to_string(), "Lee".to_string()));
        // and the plain-text record
        let txt = crate::familyrecord::family_record(&db);
        let (rb, _) = crate::recordread::to_db(&txt).unwrap();
        let p = &rb.people[&1];
        assert!(p.never_married() && p.no_warn, "{txt}");
        assert_eq!(p.cause_of_death(), "Pneumonia");
    }

    #[test]
    fn emptied_details_leave_nothing_behind() {
        let mut p = Person::default();
        p.set_description("Tall");
        p.set_description("");
        p.set_other_name("aka", "Red", "");
        p.set_other_name("aka", "", "");
        p.set_never_married(true);
        p.set_never_married(false);
        p.set_cause_of_death("");
        assert!(p.events.is_empty() && p.alt_names.is_empty() && p.fx.is_empty());
        // but a dated description stays
        p.events.push(Event { kind: "Physical description".into(), val: "Tall".into(), date: "1917".into(), ..Default::default() });
        p.set_description("");
        assert_eq!(p.events.len(), 1);
        p.set_description("Short");
        assert_eq!((p.events.len(), p.events[0].val.as_str()), (1, "Short"));
    }

    #[test]
    fn someone_not_to_warn_about_is_left_out_of_the_checker() {
        let mut db = tree();
        assert!(db.check().iter().any(|(i, m)| *i == 3 && m.contains("before")), "born before his parents");
        db.people.get_mut(&3).unwrap().no_warn = true;
        assert!(!db.check().iter().any(|(i, _)| *i == 3));
        // a loop is a mistake in the links, and still shown
        db.fams.insert(2, Family { h: Some(3), kids: vec![1], ..Default::default() });
        assert!(db.check().iter().any(|(i, m)| *i == 3 && m.contains("own ancestor")));
        // never married, but with a wedding
        db.people.get_mut(&1).unwrap().set_never_married(true);
        assert!(db.check().iter().any(|(i, m)| *i == 1 && m.contains("never married")));
    }

    #[test]
    fn ordinance_letters_keep_their_places() {
        let mut db = tree();
        let ev = |k: &str, d: &str| Event { kind: k.into(), date: d.into(), ..Default::default() };
        db.people.get_mut(&1).unwrap().events = vec![ev("LDS baptism", "1 Jan 1930"), ev("LDS endowment", ""), ev("LDS child sealing", "1931")];
        db.fams.get_mut(&1).unwrap().events.push(ev("LDS spouse sealing", "1931"));
        assert_eq!(db.lds_letters(1), "B---PS");
        assert_eq!(db.lds_letters(3), "------");
        assert_eq!(db.spouses(1), vec![2]);
    }
}
