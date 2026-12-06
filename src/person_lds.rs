//! LDS ordinances on the Person page: the rows shown, and adding or removing them.

use super::*;

/// Under Facts, when this person has LDS ordinances recorded but the Ordinances tab is off.
pub(crate) fn lds_note(ui: &mut egui::Ui, settings: &mut Settings) {
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(crate::i18n::tr("LDS ordinances are recorded for this person.")).weak());
        if ui.link(crate::i18n::tr("Show the Ordinances tab")).clicked() {
            settings.show_lds = true;
            settings.person_tab = "ordinances".to_string();
            save_settings(settings);
        }
    });
}

/// One line of the LDS ordinances panel: which ordinance, and where its event is kept.
#[derive(Clone)]
pub(crate) struct LdsRow {
    pub(crate) label: String,
    /// The event kind ("LDS baptism", "LDS child sealing", "LDS spouse sealing"...).
    pub(crate) kind: &'static str,
    /// For a sealing: the family (the parents' family, or the couple's family).
    pub(crate) fam: Option<u32>,
    /// Where the event is now: its place in the person's events, or the family's for a spouse sealing.
    pub(crate) at: Option<usize>,
    pub(crate) event: Option<Event>,
}

/// The family a "sealed to parents" event is for, from its FAMC line.
fn sealing_family(e: &Event) -> Option<u32> {
    e.extra.iter().flat_map(|r| r.text.lines()).find_map(|l| {
        let rest = l.trim().strip_prefix("0 FAMC @F")?;
        rest.trim_end_matches('@').parse().ok()
    })
}

impl App {
    /// The ordinances shown for a person: the four personal ones, a sealing to each set of
    /// parents, and a sealing to each spouse.
    pub(crate) fn lds_rows(&self, id: u32) -> Vec<LdsRow> {
        let Some(p) = self.db.people.get(&id) else { return vec![] };
        let mut rows = vec![];
        for (kind, label) in [("LDS baptism", "Baptism"), ("LDS confirmation", "Confirmation"), ("LDS initiatory", "Initiatory"), ("LDS endowment", "Endowment")] {
            let at = p.events.iter().position(|e| e.kind == kind);
            rows.push(LdsRow { label: label.into(), kind, fam: None, at, event: at.map(|i| p.events[i].clone()) });
        }
        let name = |x: Option<u32>| x.and_then(|x| self.db.people.get(&x)).map(display_name);
        let parents = self.db.parent_families(id);
        let sealings: Vec<usize> = p.events.iter().enumerate().filter(|(_, e)| e.kind == "LDS child sealing").map(|(i, _)| i).collect();
        for f in &parents {
            let fam = &self.db.fams[f];
            let who: Vec<String> = [name(fam.h), name(fam.w)].into_iter().flatten().collect();
            let label = if who.is_empty() { "Sealed to parents".to_string() } else { format!("Sealed to parents: {}", who.join(" and ")) };
            // The sealing that names this family, or the only unnamed one when there is one set of parents.
            let at = sealings
                .iter()
                .copied()
                .find(|i| sealing_family(&p.events[*i]) == Some(*f))
                .or_else(|| if parents.len() == 1 { sealings.iter().copied().find(|i| sealing_family(&p.events[*i]).is_none()) } else { None });
            rows.push(LdsRow { label, kind: "LDS child sealing", fam: Some(*f), at, event: at.map(|i| p.events[i].clone()) });
        }
        if parents.is_empty() {
            let at = sealings.first().copied();
            rows.push(LdsRow { label: "Sealed to parents".into(), kind: "LDS child sealing", fam: None, at, event: at.map(|i| p.events[i].clone()) });
        }
        for f in self.db.fams_of(id) {
            let fam = &self.db.fams[&f];
            let spouse = if fam.h == Some(id) { fam.w } else { fam.h };
            let label = match name(spouse) {
                Some(n) => format!("Sealed to spouse: {n}"),
                None => "Sealed to spouse".to_string(),
            };
            let at = fam.events.iter().position(|e| e.kind == "LDS spouse sealing");
            rows.push(LdsRow { label, kind: "LDS spouse sealing", fam: Some(f), at, event: at.map(|i| fam.events[i].clone()) });
        }
        rows
    }

    pub(crate) fn lds_event_mut(&mut self, id: u32, r: &LdsRow) -> Option<&mut Event> {
        let i = r.at?;
        if r.kind == "LDS spouse sealing" {
            self.db.fams.get_mut(&r.fam?)?.events.get_mut(i)
        } else {
            self.db.people.get_mut(&id)?.events.get_mut(i)
        }
    }

    pub(crate) fn lds_add(&mut self, id: u32, r: &LdsRow) {
        let mut e = Event { kind: r.kind.to_string(), ..Default::default() };
        if r.kind == "LDS spouse sealing" {
            if let Some(f) = r.fam.and_then(|f| self.db.fams.get_mut(&f)) {
                f.events.push(e);
            }
            return;
        }
        if r.kind == "LDS child sealing" {
            if let Some(f) = r.fam {
                e.extra.push(Raw { at: String::new(), text: format!("0 FAMC @F{f}@\n") });
            }
        }
        if let Some(p) = self.db.people.get_mut(&id) {
            p.events.push(e);
        }
    }

    pub(crate) fn lds_remove(&mut self, id: u32, r: &LdsRow) {
        let Some(i) = r.at else { return };
        if r.kind == "LDS spouse sealing" {
            if let Some(f) = r.fam.and_then(|f| self.db.fams.get_mut(&f)) {
                if i < f.events.len() {
                    f.events.remove(i);
                }
            }
        } else if let Some(p) = self.db.people.get_mut(&id) {
            if i < p.events.len() {
                p.events.remove(i);
            }
        }
    }
}
