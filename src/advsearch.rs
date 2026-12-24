//! Search > Advanced search: find people by several things at once ("born in Oregon between 1850
//! and 1880, with no burial place"), then go to them, print the list or keep them as a group.

use crate::*;

/// Whether something must be there, must be missing, or does not matter.
#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub(crate) enum Need {
    #[default]
    Any,
    Has,
    Missing,
}

/// What to look for. Empty boxes do not count.
#[derive(Clone, Default, PartialEq, Debug)]
pub(crate) struct AdvQuery {
    pub(crate) name: String,
    /// "" any, "M", "F", "U" not known.
    pub(crate) sex: String,
    pub(crate) born_from: String,
    pub(crate) born_to: String,
    pub(crate) born_in: String,
    pub(crate) died_from: String,
    pub(crate) died_to: String,
    pub(crate) died_in: String,
    pub(crate) buried_in: String,
    /// Any fact of theirs (birth, marriage, residence, census...) took place here.
    pub(crate) any_place: String,
    /// They have a fact of this type ("" = any).
    pub(crate) fact: String,
    /// 0 anyone, 1 living, 2 deceased.
    pub(crate) living: u8,
    pub(crate) birth_date: Need,
    pub(crate) death_date: Need,
    pub(crate) burial_place: Need,
    pub(crate) parents: Need,
    pub(crate) spouse: Need,
    pub(crate) children: Need,
    pub(crate) sources: Need,
    pub(crate) photo: Need,
}

fn has(s: &str, part: &str) -> bool {
    let part = part.trim().to_lowercase();
    part.is_empty() || s.to_lowercase().contains(&part)
}

fn year_in(date: &str, from: &str, to: &str) -> bool {
    let (from, to) = (from.trim().parse::<i32>().ok(), to.trim().parse::<i32>().ok());
    if from.is_none() && to.is_none() {
        return true;
    }
    let Some(y) = crate::reports::parse_date(date).0 else { return false };
    from.is_none_or(|f| y >= f) && to.is_none_or(|t| y <= t)
}

fn need(n: Need, there: bool) -> bool {
    match n {
        Need::Any => true,
        Need::Has => there,
        Need::Missing => !there,
    }
}

impl AdvQuery {
    /// Everyone who matches every part of the query, in name order.
    pub(crate) fn run(&self, db: &Db) -> Vec<u32> {
        let ix = db.index();
        let mut out: Vec<u32> = Vec::new();
        for (id, p) in &db.people {
            let born = if p.bd.trim().is_empty() { &p.chd } else { &p.bd };
            let born_at = if p.bp.trim().is_empty() { &p.chp } else { &p.bp };
            let fams = ix.partner_in.get(id).cloned().unwrap_or_default();
            let ok = has(&p.name, &self.name)
                && (self.sex.is_empty() || p.sex == self.sex || self.sex == "U" && p.sex != "M" && p.sex != "F")
                && year_in(born, &self.born_from, &self.born_to)
                && has(born_at, &self.born_in)
                && year_in(&p.dd, &self.died_from, &self.died_to)
                && has(&p.dp, &self.died_in)
                && has(&p.bup, &self.buried_in)
                && (self.any_place.trim().is_empty() || {
                    let q = self.any_place.trim().to_lowercase();
                    [&p.bp, &p.chp, &p.dp, &p.bup].iter().any(|x| x.to_lowercase().contains(&q))
                        || p.events.iter().any(|e| e.place.to_lowercase().contains(&q))
                        || fams.iter().filter_map(|f| db.fams.get(f)).any(|f| f.mp.to_lowercase().contains(&q) || f.events.iter().any(|e| e.place.to_lowercase().contains(&q)))
                })
                && (self.fact.is_empty() || p.events.iter().any(|e| e.kind == self.fact) || fams.iter().filter_map(|f| db.fams.get(f)).any(|f| f.events.iter().any(|e| e.kind == self.fact)))
                && match self.living {
                    1 => p.living,
                    2 => !p.living,
                    _ => true,
                }
                && need(self.birth_date, !born.trim().is_empty())
                && need(self.death_date, !p.dd.trim().is_empty())
                && need(self.burial_place, !p.bup.trim().is_empty())
                && need(self.parents, ix.child_of.get(id).is_some_and(|v| !v.is_empty()))
                && need(self.spouse, fams.iter().filter_map(|f| db.fams.get(f)).any(|f| f.h.is_some() && f.w.is_some()))
                && need(self.children, fams.iter().filter_map(|f| db.fams.get(f)).any(|f| !f.kids.is_empty()))
                && need(self.sources, !p.sources.is_empty() || p.events.iter().any(|e| !e.cites.is_empty()))
                && need(self.photo, p.media.iter().any(|m| crate::storage::is_image(&m.file)));
            if ok {
                out.push(*id);
            }
        }
        out.sort_by_key(|id| {
            let p = &db.people[id];
            (p.surname.to_lowercase(), p.given.to_lowercase(), *id)
        });
        out
    }

    /// The query in words, for the printed list and the group ("born 1850-1880 in Oregon, no
    /// burial place").
    pub(crate) fn describe(&self) -> String {
        let mut v: Vec<String> = Vec::new();
        let range = |a: &str, b: &str| match (a.trim(), b.trim()) {
            ("", "") => String::new(),
            (a, "") => format!(" from {a}"),
            ("", b) => format!(" up to {b}"),
            (a, b) => format!(" {a}-{b}"),
        };
        if !self.name.trim().is_empty() {
            v.push(format!("name has \"{}\"", self.name.trim()));
        }
        match self.sex.as_str() {
            "M" => v.push("male".into()),
            "F" => v.push("female".into()),
            "U" => v.push("sex not known".into()),
            _ => {}
        }
        let b = range(&self.born_from, &self.born_to);
        if !b.is_empty() || !self.born_in.trim().is_empty() {
            v.push(format!("born{}{}", b, if self.born_in.trim().is_empty() { String::new() } else { format!(" in {}", self.born_in.trim()) }));
        }
        let d = range(&self.died_from, &self.died_to);
        if !d.is_empty() || !self.died_in.trim().is_empty() {
            v.push(format!("died{}{}", d, if self.died_in.trim().is_empty() { String::new() } else { format!(" in {}", self.died_in.trim()) }));
        }
        if !self.buried_in.trim().is_empty() {
            v.push(format!("buried in {}", self.buried_in.trim()));
        }
        if !self.any_place.trim().is_empty() {
            v.push(format!("a fact in {}", self.any_place.trim()));
        }
        if !self.fact.is_empty() {
            v.push(format!("a {} fact", self.fact.to_lowercase()));
        }
        match self.living {
            1 => v.push("living".into()),
            2 => v.push("deceased".into()),
            _ => {}
        }
        for (n, what) in [
            (self.birth_date, "birth date"),
            (self.death_date, "death date"),
            (self.burial_place, "burial place"),
            (self.parents, "parents"),
            (self.spouse, "spouse"),
            (self.children, "children"),
            (self.sources, "sources"),
            (self.photo, "photo"),
        ] {
            match n {
                Need::Has => v.push(format!("with {what}")),
                Need::Missing => v.push(format!("no {what}")),
                Need::Any => {}
            }
        }
        if v.is_empty() { "everyone".into() } else { v.join(", ") }
    }
}

impl App {
    pub(crate) fn adv_search_window(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        if !self.x.adv_open {
            return;
        }
        let tr = crate::i18n::tr;
        let mut open = true;
        let mut q = self.x.adv.clone();
        let mut run = false;
        let mut print = false;
        let mut group = false;
        let custom = self.db.custom_kinds(false);
        crate::look::window_of("adv_open", crate::look::wtitle(tr("Advanced search"))).open(&mut open).default_size([880.0, 560.0]).show(ctx, |ui| {
            ui.columns(2, |c| {
                let ui = &mut c[0];
                ui.label(RichText::new(tr("Find people who match all of these. Leave a box empty when it does not matter.")).small().color(crate::settings::soft_text(ui)));
                ui.add_space(4.0);
                let enter = |r: egui::Response| r.lost_focus() && r.ctx.input(|i| i.key_pressed(egui::Key::Enter));
                egui::Grid::new("adv_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    ui.label(tr("Name has"));
                    run |= enter(ui.add(egui::TextEdit::singleline(&mut q.name).hint_text(tr("part of a name")).desired_width(220.0)));
                    ui.end_row();
                    ui.label(tr("Sex"));
                    ui.horizontal(|ui| {
                        for (v, l) in [("", tr("Any")), ("M", tr("Male")), ("F", tr("Female")), ("U", tr("Not known"))] {
                            ui.radio_value(&mut q.sex, v.to_string(), l);
                        }
                    });
                    ui.end_row();
                    for (label, from, to, place) in [
                        (tr("Born"), &mut q.born_from, &mut q.born_to, &mut q.born_in),
                        (tr("Died"), &mut q.died_from, &mut q.died_to, &mut q.died_in),
                    ] {
                        ui.label(label);
                        ui.horizontal(|ui| {
                            ui.label(tr("from"));
                            run |= enter(ui.add(egui::TextEdit::singleline(from).hint_text(tr("year")).desired_width(48.0)));
                            ui.label(tr("to"));
                            run |= enter(ui.add(egui::TextEdit::singleline(to).hint_text(tr("year")).desired_width(48.0)));
                            ui.label(tr("in"));
                            run |= enter(ui.add(egui::TextEdit::singleline(place).hint_text(tr("place, e.g. Oregon")).desired_width(120.0)));
                        });
                        ui.end_row();
                    }
                    ui.label(tr("Buried in"));
                    run |= enter(ui.add(egui::TextEdit::singleline(&mut q.buried_in).hint_text(tr("place")).desired_width(220.0)));
                    ui.end_row();
                    ui.label(tr("Any fact in"));
                    run |= enter(ui.add(egui::TextEdit::singleline(&mut q.any_place).hint_text(tr("place of any fact: residence, census, marriage...")).desired_width(220.0)));
                    ui.end_row();
                    ui.label(tr("Has a fact"));
                    let shown = if q.fact.is_empty() { tr("Any or none").to_string() } else { q.fact.clone() };
                    egui::ComboBox::from_id_salt("adv_fact").selected_text(shown).width(220.0).show_ui(ui, |ui| {
                        ui.selectable_value(&mut q.fact, String::new(), tr("Any or none"));
                        for k in EVENT_KINDS.iter() {
                            ui.selectable_value(&mut q.fact, k.to_string(), crate::i18n::trv(k));
                        }
                        for (k, _) in &custom {
                            ui.selectable_value(&mut q.fact, k.clone(), k.as_str());
                        }
                    });
                    ui.end_row();
                    ui.label(tr("Living"));
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut q.living, 0, tr("Anyone"));
                        ui.radio_value(&mut q.living, 1, tr("Living"));
                        ui.radio_value(&mut q.living, 2, tr("Deceased"));
                    });
                    ui.end_row();
                });
                ui.add_space(6.0);
                egui::Grid::new("adv_need").num_columns(4).spacing([10.0, 4.0]).show(ui, |ui| {
                    ui.label("");
                    for h in [tr("Any"), tr("Has"), tr("Missing")] {
                        ui.label(RichText::new(h).small().color(crate::settings::soft_text(ui)));
                    }
                    ui.end_row();
                    for (label, n) in [
                        (tr("Birth date"), &mut q.birth_date),
                        (tr("Death date"), &mut q.death_date),
                        (tr("Burial place"), &mut q.burial_place),
                        (tr("Parents"), &mut q.parents),
                        (tr("Spouse"), &mut q.spouse),
                        (tr("Children"), &mut q.children),
                        (tr("Sources"), &mut q.sources),
                        (tr("Photo"), &mut q.photo),
                    ] {
                        ui.label(label);
                        for v in [Need::Any, Need::Has, Need::Missing] {
                            ui.radio_value(n, v, "");
                        }
                        ui.end_row();
                    }
                });
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(RichText::new(tr("Search")).strong()).clicked() {
                        run = true;
                    }
                    if ui.button(tr("Clear")).clicked() {
                        q = AdvQuery::default();
                        self.x.adv_found = None;
                    }
                });
                let ui = &mut c[1];
                match &self.x.adv_found {
                    None => {
                        ui.label(RichText::new(tr("Fill in what you know and press Search.")).italics().color(crate::settings::soft_text(ui)));
                    }
                    Some((what, found)) => {
                        ui.label(RichText::new(crate::i18n::trf("{} found", &["", " found"], &[found.len().to_string()])).strong().size(16.0));
                        ui.label(RichText::new(what.as_str()).small().color(crate::settings::soft_text(ui)));
                        ui.horizontal(|ui| {
                            if ui.add_enabled(!found.is_empty(), egui::Button::new(tr("Print the list"))).clicked() {
                                print = true;
                            }
                            if ui.add_enabled(!found.is_empty(), egui::Button::new(tr("Keep as a group"))).on_hover_text(tr("Make a group of these people (Lists > Groups), to print, export or come back to")).clicked() {
                                group = true;
                            }
                        });
                        ui.separator();
                        let h = ui.text_style_height(&egui::TextStyle::Button) + ui.spacing().item_spacing.y;
                        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, h, found.len(), |ui, range| {
                            for id in found[range].iter().copied() {
                                if !self.db.people.contains_key(&id) {
                                    continue;
                                }
                                let r = ui.selectable_label(self.sel == Some(id), self.db.label(id));
                                if r.clicked() {
                                    *act = Some(Action::Select(id));
                                }
                                if r.double_clicked() {
                                    *act = Some(Action::Open(id));
                                }
                            }
                        });
                    }
                }
            });
        });
        if run {
            let found = q.run(&self.db);
            self.x.adv_found = Some((q.describe(), found));
        }
        if let Some((what, found)) = self.x.adv_found.clone() {
            if print {
                let db = self.print_db();
                let rows: String = found
                    .iter()
                    .filter_map(|id| db.people.get(id).map(|p| (id, p)))
                    .map(|(id, p)| format!("<tr><td>{}</td><td>{}</td><td>{}</td><td>{}</td></tr>", id, crate::reports::esc(&display_name(p)), crate::reports::dp(&p.bd, &p.bp), crate::reports::dp(&p.dd, &p.dp)))
                    .collect();
                let body = format!("<p>{} people: {}.</p><table><tr><th>ID</th><th>Name</th><th>Born</th><th>Died</th></tr>{}</table>", found.len(), crate::reports::esc(&what), rows);
                let h = crate::reports::page("Search results", &body, false);
                self.open_print(h);
            }
            if group {
                let mut name = format!("Search: {}", what);
                if name.chars().count() > 60 {
                    name = name.chars().take(57).collect::<String>() + "...";
                }
                self.db.groups.push(Group { name: name.clone(), ids: found.iter().copied().collect(), how: vec![what.clone()] });
                self.x.next_label = Some(format!("Made the group \"{name}\""));
                self.dirty = true;
                self.status = crate::i18n::trf("Made the group \"{}\" (Lists > Groups).", &["Made the group \"", "\" (Lists > Groups)."], &[name]);
            }
        }
        self.x.adv = q;
        self.x.adv_open = open;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn born_in_a_place_between_years_with_no_burial() {
        let db = crate::sample::sample_family();
        let q = AdvQuery { born_in: "Idaho".into(), born_from: "1890".into(), born_to: "1935".into(), burial_place: Need::Missing, ..Default::default() };
        let found = q.run(&db);
        assert!(!found.is_empty());
        for id in &found {
            let p = &db.people[id];
            let y = crate::reports::parse_date(&p.bd).0.unwrap();
            assert!((1890..=1935).contains(&y) && p.bp.contains("Idaho") && p.bup.is_empty());
        }
        assert_eq!(q.describe(), "born 1890-1935 in Idaho, no burial place");
        // nothing asked: everyone
        assert_eq!(AdvQuery::default().run(&db).len(), db.people.len());
        // with parents and without are two halves of the tree
        let a = AdvQuery { parents: Need::Has, ..Default::default() }.run(&db).len();
        let b = AdvQuery { parents: Need::Missing, ..Default::default() }.run(&db).len();
        assert_eq!(a + b, db.people.len());
    }
}
