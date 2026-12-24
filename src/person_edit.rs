//! The Person page's sections while editing.

use super::*;
use crate::person_lds::LdsRow;

impl App {
    pub(crate) fn person_section(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32, sec: &str) {
        let mut pdf_req: Option<(PathBuf, String)> = None;
        let before = self.db.people.get(&id).map(cited_sources).unwrap_or_default();
        self.person_section_inner(ui, act, id, sec, &mut pdf_req);
        // a source newly cited for this person goes in the research journal (when that is on)
        let after = self.db.people.get(&id).map(cited_sources).unwrap_or_default();
        for sid in after.difference(&before) {
            let title = self.db.sources.get(sid).map(source_title).unwrap_or_default();
            if !title.trim().is_empty() {
                let who = self.db.label(id);
                self.log_research(&format!("Cited \"{title}\" for {who}"), Some(id));
            }
        }
        if pdf_req.is_some() {
            self.x.pdf_req = pdf_req;
        }
    }

    pub(crate) fn person_section_inner(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32, sec: &str, pdf_req: &mut Option<(PathBuf, String)>) {
        match sec {
            "facts" => {
                let home = self.db.home;
                let mut tomb_req = false;
            {
                let Some(p) = self.db.people.get_mut(&id) else { return };
                egui::Grid::new("pg").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    ui.label(crate::i18n::tr("Given name(s)"));
                    let r1 = ui.add(egui::TextEdit::singleline(&mut p.given).desired_width(320.0));
                    ui.end_row();
                    ui.label(crate::i18n::tr("Surname"));
                    let r2 = ui.add(egui::TextEdit::singleline(&mut p.surname).desired_width(320.0));
                    ui.end_row();
                    if r1.changed() || r2.changed() {
                        p.name = compose_name(&p.given, &p.surname);
                    }
                    ui.label(crate::i18n::tr("Maiden name"));
                    ui.add(egui::TextEdit::singleline(&mut p.maiden).hint_text(crate::i18n::tr("if different from surname")).desired_width(320.0));
                    ui.end_row();
                    // the name in Latin letters and as it sounds (Chinese, Japanese, Korean names...)
                    for (tag, label, hint) in NAME_FORMS {
                        let (mut v, mut t) = name_form(p, tag);
                        ui.label(crate::i18n::trv(label));
                        ui.horizontal(|ui| {
                            let a = ui.add(egui::TextEdit::singleline(&mut v).desired_width(160.0));
                            let b = ui.add(egui::TextEdit::singleline(&mut t).hint_text(crate::i18n::trv(hint)).desired_width(152.0)).on_hover_text(format!("{} ({})", crate::i18n::tr("The writing system used"), crate::i18n::trv(hint)));
                            if a.changed() || b.changed() {
                                set_name_form(p, tag, &v, &t);
                            }
                        });
                        ui.end_row();
                    }
                    ui.label(crate::i18n::tr("Title / suffix / nickname"));
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut p.prefix).hint_text(crate::i18n::tr("Dr., Rev.")).desired_width(90.0));
                        ui.add(egui::TextEdit::singleline(&mut p.suffix).hint_text(crate::i18n::tr("Jr., III")).desired_width(90.0));
                        ui.add(egui::TextEdit::singleline(&mut p.nick).hint_text("nickname").desired_width(120.0));
                    });
                    ui.end_row();
                    crate::personmore::edit_rows(ui, p, false);
                    ui.label(crate::i18n::tr("Sex"));
                    let st = match p.sex.as_str() {
                        "M" => "Male",
                        "F" => "Female",
                        _ => "Unknown",
                    };
                    egui::ComboBox::from_id_salt("sex").selected_text(crate::i18n::trv(st)).show_ui(ui, |ui| {
                        ui.selectable_value(&mut p.sex, "M".to_string(), crate::i18n::tr("Male"));
                        ui.selectable_value(&mut p.sex, "F".to_string(), crate::i18n::tr("Female"));
                        ui.selectable_value(&mut p.sex, String::new(), crate::i18n::tr("Unknown"));
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("Person ID"));
                    ui.label(RichText::new(format!("#{}", id)).weak());
                    ui.end_row();
                    if home == Some(id) {
                        ui.label(crate::i18n::tr("Home person"));
                        ui.label(crate::i18n::tr("This is the home person (change it in Search > Home person...)"));
                        ui.end_row();
                    }
                    ui.label(crate::i18n::tr("Living"));
                    ui.vertical(|ui| {
                        ui.checkbox(&mut p.living, crate::i18n::tr("Living (kept private when printing or exporting)"));
                        if !p.living && crate::importopts::probably_living(p) {
                            ui.label(RichText::new(crate::i18n::tr("Kept private anyway: born in the last 110 years, with no death entered. If they have died, enter the date, or just \"deceased\".")).small().weak());
                        }
                    });
                    ui.end_row();
                    crate::personmore::edit_rows(ui, p, true);
                    ui.label(crate::i18n::tr("Born"));
                    ui.horizontal(|ui| {
                        ditto(ui, &mut p.bd, |t| t.hint_text(crate::i18n::tr("e.g. 12 Mar 1921, about 1850")).desired_width(320.0), &mut self.x.ditto_date);
                        let mut c = p.fx.get("BIRT").map(|e| e.conf.clone()).unwrap_or_default();
                        if conf_combo(ui, ("cf", "BIRT"), &mut c) {
                            p.fx.entry("BIRT".to_string()).or_default().conf = c;
                        }
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("Birthplace"));
                    ditto(ui, &mut p.bp, |t| t.desired_width(320.0), &mut self.x.ditto_place);
                    ui.end_row();
                    ui.label(crate::i18n::tr("Christened"));
                    ui.horizontal(|ui| {
                        ditto(ui, &mut p.chd, |t| t.desired_width(320.0), &mut self.x.ditto_date);
                        let mut c = p.fx.get("CHR").map(|e| e.conf.clone()).unwrap_or_default();
                        if conf_combo(ui, ("cf", "CHR"), &mut c) {
                            p.fx.entry("CHR".to_string()).or_default().conf = c;
                        }
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("Christening place"));
                    ditto(ui, &mut p.chp, |t| t.desired_width(320.0), &mut self.x.ditto_place);
                    ui.end_row();
                    ui.label(crate::i18n::tr("Died"));
                    ui.horizontal(|ui| {
                        ditto(ui, &mut p.dd, |t| t.desired_width(320.0), &mut self.x.ditto_date);
                        let mut c = p.fx.get("DEAT").map(|e| e.conf.clone()).unwrap_or_default();
                        if conf_combo(ui, ("cf", "DEAT"), &mut c) {
                            p.fx.entry("DEAT".to_string()).or_default().conf = c;
                        }
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("Place of death"));
                    ditto(ui, &mut p.dp, |t| t.desired_width(320.0), &mut self.x.ditto_place);
                    ui.end_row();
                    ui.label(crate::i18n::tr("Cause of death"));
                    let mut cause = p.cause_of_death().to_string();
                    if ui.add(egui::TextEdit::singleline(&mut cause).desired_width(320.0)).changed() {
                        p.set_cause_of_death(&cause);
                    }
                    ui.end_row();
                    ui.label(crate::i18n::tr("Buried"));
                    ui.horizontal(|ui| {
                        ditto(ui, &mut p.bud, |t| t.desired_width(320.0), &mut self.x.ditto_date);
                        let mut c = p.fx.get("BURI").map(|e| e.conf.clone()).unwrap_or_default();
                        if conf_combo(ui, ("cf", "BURI"), &mut c) {
                            p.fx.entry("BURI".to_string()).or_default().conf = c;
                        }
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("Burial place"));
                    ditto(ui, &mut p.bup, |t| t.desired_width(320.0), &mut self.x.ditto_place);
                    ui.end_row();
                    if !p.dd.trim().is_empty() || !p.bud.trim().is_empty() {
                        ui.label("");
                        if ui.small_button(crate::i18n::tr("Calculate birth from gravestone age...")).on_hover_text(crate::i18n::tr("Tombstone calculator: work out the birth date from the age at death")).clicked() {
                            tomb_req = true;
                        }
                        ui.end_row();
                    }
                });
            }
            if tomb_req {
                self.open_tombstone(Some(id));
            }
            }
            "relationships" => {
                self.edit_relationships(ui, act, id);
            }
            "names" => {
            {
                let Some(p) = self.db.people.get_mut(&id) else { return };
                let mut remove: Option<usize> = None;
                for (i, a) in p.alt_names.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        let kinds = ["", "birth", "married", "aka", "religious", "immigrant"];
                        let shown = if a.kind.is_empty() { "other name".to_string() } else { a.kind.clone() };
                        egui::ComboBox::from_id_salt(("alt", i)).selected_text(shown).width(100.0).show_ui(ui, |ui| {
                            for k in kinds {
                                ui.selectable_value(&mut a.kind, k.to_string(), if k.is_empty() { crate::i18n::tr("other name") } else { k });
                            }
                        });
                        ui.add(egui::TextEdit::singleline(&mut a.given).hint_text(crate::i18n::tr("given names")).desired_width(150.0));
                        ui.add(egui::TextEdit::singleline(&mut a.surname).hint_text("surname").desired_width(130.0));
                        if ui.button(crate::i18n::tr("Remove")).clicked() {
                            remove = Some(i);
                        }
                    });
                }
                if let Some(i) = remove {
                    p.alt_names.remove(i);
                }
                if ui.button(crate::i18n::tr("Add another name")).clicked() {
                    p.alt_names.push(AltName { kind: "aka".to_string(), ..Default::default() });
                }
            }
            }
            "notes" => {
            {
                let Some(p) = self.db.people.get_mut(&id) else { return };
                ui.horizontal(|ui| {
                    notes::note_tag_menu(ui, &mut p.notes);
                    ui.label(RichText::new(crate::i18n::tr("Lines starting with ~ are private: kept here, left off printouts.")).small().weak());
                });
                let out = crate::richnote::edit(ui, egui::Id::new(("person_notes", id)), &mut p.notes, 6, "");
                crate::views::ditto_note(ui, &out, &mut p.notes, &mut self.x.ditto_note);
            }
            {
                let refs: Vec<u32> = self.db.people.get(&id).map(|p| p.note_refs.clone()).unwrap_or_default();
                for nid in refs {
                    let uses = self.db.people.values().filter(|q| q.note_refs.contains(&nid)).count() + self.db.fams.values().filter(|f| f.note_refs.contains(&nid)).count();
                    if let Some(n) = self.db.notes.get_mut(&nid) {
                        ui.label(RichText::new(if uses > 1 { format!("Shared note (also used by {} other record(s); editing it changes all of them)", uses - 1) } else { "Linked note".to_string() }).small().weak());
                        let out = crate::richnote::edit(ui, egui::Id::new(("linked_note", nid)), &mut n.text, 3, "");
                        crate::views::ditto_note(ui, &out, &mut n.text, &mut self.x.ditto_note);
                    }
                }
            }
            self.stickies_in_notes(ui, id, act);
            }
            "contact" => {
                ui.label(RichText::new(crate::i18n::tr("How to reach a living relative. Living people, and these details, are left out of private copies and printouts that keep the living private.")).small().weak());
                let Some(p) = self.db.people.get_mut(&id) else { return };
                egui::Grid::new("edit_contact").num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                    ui.label(crate::i18n::tr("Address"));
                    ui.add(egui::TextEdit::multiline(&mut p.contact.addr).desired_rows(2).desired_width(260.0));
                    ui.end_row();
                    ui.label(crate::i18n::tr("Phone"));
                    ui.add(egui::TextEdit::singleline(&mut p.contact.phone).desired_width(260.0));
                    ui.end_row();
                    ui.label(crate::i18n::tr("Email"));
                    ui.add(egui::TextEdit::singleline(&mut p.contact.email).desired_width(260.0));
                    ui.end_row();
                    ui.label(crate::i18n::tr("Web page"));
                    ui.add(egui::TextEdit::singleline(&mut p.contact.url).hint_text(crate::i18n::tr("https://")).desired_width(260.0));
                    ui.end_row();
                });
            }
            "lds" => {
                ui.label(RichText::new(crate::i18n::tr("Baptism, confirmation, initiatory, endowment and sealings, with the temple and status, as in PAF. Choose a temple from the list, or search it by place or code.")).small().weak());
                let rows = self.lds_rows(id);
                let mut add: Option<LdsRow> = None;
                let mut remove: Option<LdsRow> = None;
                {
                    for (i, r) in rows.iter().enumerate() {
                        ui.add_space(4.0);
                        ui.label(RichText::new(&r.label).strong());
                        let mut search = std::mem::take(&mut self.x.temple_search);
                        let mut last_date = std::mem::take(&mut self.x.ditto_date);
                        ui.horizontal_wrapped(|ui| match self.lds_event_mut(id, r) {
                            Some(e) => {
                                ditto(ui, &mut e.date, |t| t.hint_text("date").desired_width(110.0), &mut last_date);
                                temples::temple_picker(ui, ("lds_t", i), &mut e.temp, &mut search);
                                temples::status_picker(ui, ("lds_s", i), &mut e.stat);
                                if ui.small_button(crate::i18n::tr("Remove")).clicked() {
                                    remove = Some(r.clone());
                                }
                            }
                            None => {
                                if ui.button(crate::i18n::tr("Add")).clicked() {
                                    add = Some(r.clone());
                                }
                            }
                        });
                        self.x.temple_search = search;
                        self.x.ditto_date = last_date;
                    }
                }
                if let Some(r) = add {
                    self.lds_add(id, &r);
                }
                if let Some(r) = remove {
                    self.lds_remove(id, &r);
                }
            }
            "events" => {
            {
                let custom = self.db.custom_kinds(false);
                let mut kind_change: Option<KindChange> = None;
                let Some(p) = self.db.people.get_mut(&id) else { return };
                let mut remove: Option<usize> = None;
                for (i, e) in p.events.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        if let Some(c) = kind_picker(ui, ("ev", i), &mut e.kind, EVENT_KINDS, &custom) {
                            kind_change = Some(c);
                        }
                        ditto(ui, &mut e.date, |t| t.hint_text("date").desired_width(110.0), &mut self.x.ditto_date);
                        ditto(ui, &mut e.place, |t| t.hint_text("place").desired_width(150.0), &mut self.x.ditto_place);
                        ui.add(egui::TextEdit::singleline(&mut e.val).hint_text("details").desired_width(150.0));
                        conf_combo(ui, ("evcf", i), &mut e.conf);
                        if ui.button(crate::i18n::tr("Remove")).clicked() {
                            remove = Some(i);
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(20.0);
                        ui.add(egui::TextEdit::singleline(&mut e.note).hint_text("note").desired_width(260.0));
                        if e.kind.starts_with("LDS") {
                            ui.add(egui::TextEdit::singleline(&mut e.temp).hint_text("temple").desired_width(70.0));
                            ui.add(egui::TextEdit::singleline(&mut e.stat).hint_text("status").desired_width(100.0));
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(20.0);
                        ui.vertical(|ui| {
                            cites_section(ui, ("evsrc", i), &mut e.cites, &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
                        });
                    });
                }
                if let Some(c) = kind_change.take() {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("kind_change"), match c { KindChange::New(n) => (true, n), KindChange::Forget(n) => (false, n) }));
                }
                if let Some(i) = remove {
                    p.events.remove(i);
                }
                if ui.button(crate::i18n::tr("Add event")).clicked() {
                    p.events.push(Event { kind: "Residence".to_string(), ..Default::default() });
                }
            }
            }
            "timeline" => {
                let tl = self.db.timeline(id);
            egui::CollapsingHeader::new(crate::i18n::tr("Timeline")).default_open(false).show(ui, |ui| {
                if tl.is_empty() {
                    ui.label(crate::i18n::tr("Add dates to see a timeline."));
                }
                for (d, t) in &tl {
                    ui.label(format!("{}   {}", if d.is_empty() { "-" } else { d.as_str() }, t));
                }
            });
            }
            "sources" => {
            ui.label(RichText::new(crate::i18n::tr("Pick a source you have used before, or add a new one. A source can back up many people and facts.")).small().weak());
            {
                let Some(p) = self.db.people.get_mut(&id) else { return };
                cite_list(ui, "psrc", &mut p.sources, Some(&FACTS), "General", &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
            }
            }
            "media" => {
                self.person_memories(ui, act, id, true, pdf_req);
            }
            "todo" => self.todo_panel(ui, id),
            "journal" => self.journal_panel(ui, id),
            "more" => {
            if ui.button(crate::i18n::tr("Merge with another person...")).on_hover_text(crate::i18n::tr("Use this when the same person is in your tree twice")).clicked() {
                self.merge_open = crate::winframe::ask("merge_open");
                self.merge_other = None;
                self.merge_id.clear();
            }
            ui.add_space(4.0);
            let label = if self.confirm { "Click again to delete" } else { "Delete person" };
            if ui.button(crate::i18n::trv(label)).clicked() {
                if self.confirm {
                    *act = Some(Action::Delete);
                } else {
                    self.confirm = true;
                }
            }
            }
            _ => {}
        }
    }
}

/// The sources a person's facts and events cite.
pub(crate) fn cited_sources(p: &Person) -> BTreeSet<u32> {
    p.sources.iter().chain(p.fx.values().chain(p.events.iter()).flat_map(|e| e.cites.iter())).chain(p.alt_names.iter().flat_map(|a| a.cites.iter())).filter_map(|c| c.sid).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_in_latin_letters_and_as_it_sounds_round_trips() {
        let mut db = parse_ged("0 HEAD\n1 CHAR UTF-8\n0 @I1@ INDI\n1 NAME 张 /伟/\n2 ROMN Zhang /Wei/\n3 TYPE pinyin\n0 TRLR\n");
        let p = db.people.values_mut().next().unwrap();
        assert_eq!(name_form(p, "ROMN"), ("Zhang /Wei/".to_string(), "pinyin".to_string()));
        set_name_form(p, "FONE", "ㄓㄤ ㄨㄟ", "bopomofo");
        set_name_form(p, "ROMN", "Zhang Wei", "pinyin");
        let out = to_ged(&db);
        assert!(out.contains("2 ROMN Zhang Wei\n3 TYPE pinyin\n"), "{out}");
        assert!(out.contains("2 FONE ㄓㄤ ㄨㄟ\n3 TYPE bopomofo\n"), "{out}");
        let back = parse_ged(&out);
        let q = back.people.values().next().unwrap();
        assert_eq!(name_form(q, "FONE").1, "bopomofo");
        let p = db.people.values_mut().next().unwrap();
        set_name_form(p, "FONE", "", "");
        assert_eq!(name_form(p, "FONE").0, "");
    }
}
