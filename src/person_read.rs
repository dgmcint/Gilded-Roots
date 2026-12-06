//! The Person page's sections when reading (not editing): facts, events, sources, notes and the rest.

use super::*;

impl App {
    /// One block of the Person page. The big blocks live in the dock on the right.
    /// The Person page while it is locked: plain, readable text instead of greyed-out boxes.
    pub(crate) fn person_read(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32, sec: &str) {
        let Some(p) = self.db.people.get(&id).cloned() else { return };
        let mut pdf_req: Option<(PathBuf, String)> = None;
        // the width of the box this is shown in (the Facts tab has two side by side)
        let box_w = ui.available_width();
        // A value laid out at a set width (wrapping only text longer than that), so inside a grid
        // it keeps its width; a plain wrapping label there shrinks to one word per line.
        let val = |ui: &mut egui::Ui, t: &str| {
            let w = (box_w - 250.0).clamp(140.0, 720.0);
            let g = ui.fonts(|f| f.layout(t.to_string(), FontId::proportional(15.0), ui.visuals().text_color(), w));
            ui.add(egui::Label::new(g));
        };
        let lab = |ui: &mut egui::Ui, t: &str| {
            ui.label(RichText::new(t).size(14.0).weak());
        };
        let both = |d: &str, pl: &str| -> String {
            match (d.trim().is_empty(), pl.trim().is_empty()) {
                (true, true) => String::new(),
                (false, true) => show_date(d),
                (true, false) => format!("in {}", pl.trim()),
                (false, false) => format!("{}  -  {}", show_date(d), pl.trim()),
            }
        };
        let none = |ui: &mut egui::Ui, t: &str| {
            ui.label(RichText::new(t).italics().weak());
        };
        match sec {
            "facts" => {
                ui.label(RichText::new(crate::i18n::tr("Vital facts")).size(17.0).strong());
                ui.separator();
                let cf = |t: &str| p.fx.get(t).map(|e| e.conf.clone()).unwrap_or_default();
                let rows: Vec<(&str, String, String)> = vec![
                    ("Born", both(&p.bd, &p.bp), cf("BIRT")),
                    (if p.chtag == "BAPM" { "Baptised" } else { "Christened" }, both(&p.chd, &p.chp), cf("CHR")),
                    ("Died", both(&p.dd, &p.dp), cf("DEAT")),
                    ("Buried", both(&p.bud, &p.bup), cf("BURI")),
                    ("Maiden name", p.maiden.trim().to_string(), String::new()),
                ];
                let shown: Vec<_> = rows.into_iter().filter(|r| !r.1.is_empty()).collect();
                if shown.is_empty() {
                    none(ui, crate::i18n::tr("No dates or places yet. Press Edit to add them."));
                } else {
                    egui::Grid::new("read_facts").num_columns(3).spacing([24.0, 8.0]).show(ui, |ui| {
                        for (k, v, c) in &shown {
                            lab(ui, k);
                            val(ui, v);
                            conf_badge(ui, c);
                            ui.end_row();
                        }
                    });
                }
            }
            "timeline" => {
                let tl = self.db.timeline(id);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(crate::i18n::tr("Timeline")).size(17.0).strong());
                    if ui.checkbox(&mut self.settings.show_history, crate::i18n::tr("with historical events")).changed() {
                        save_settings(&self.settings);
                    }
                });
                ui.separator();
                if tl.is_empty() {
                    none(ui, crate::i18n::tr("Add dates to see a timeline."));
                } else {
                    // the person's own events, with historical events slotted in by year
                    let mut rows: Vec<(i32, bool, String, String)> = tl.iter().enumerate().map(|(i, (d, t))| (parse_date(d).0.unwrap_or(i32::MIN + i as i32), false, d.clone(), t.clone())).collect();
                    if self.settings.show_history {
                        for (y, t) in self.history_for(&p) {
                            rows.push((y, true, String::new(), t));
                        }
                    }
                    rows.sort_by_key(|r| (r.0, r.1));
                    egui::Grid::new("read_tl").num_columns(2).striped(true).spacing([24.0, 6.0]).show(ui, |ui| {
                        for (_, hist, d, t) in &rows {
                            if *hist {
                                ui.label("");
                                ui.add(egui::Label::new(RichText::new(t.as_str()).italics().weak()).wrap());
                            } else {
                                ui.label(RichText::new(if d.is_empty() { "-".to_string() } else { show_date(d) }).size(14.0).strong());
                                val(ui, t);
                            }
                            ui.end_row();
                        }
                    });
                }
            }
            "relationships" => {
                let link = |ui: &mut egui::Ui, act: &mut Option<Action>, who: u32, extra: &str| {
                    ui.horizontal(|ui| {
                        if ui.link(RichText::new(self.db.label(who)).size(15.0)).clicked() {
                            *act = Some(Action::Select(who));
                        }
                        if !extra.is_empty() {
                            ui.label(RichText::new(extra).small().weak());
                        }
                    });
                };
                let pf = self.db.parent_families(id);
                lab(ui, if pf.len() > 1 { "Parents (more than one set)" } else { "Parents" });
                if pf.is_empty() {
                    none(ui, crate::i18n::tr("None recorded"));
                }
                for (n, fid) in pf.iter().enumerate() {
                    let f = self.db.fams[fid].clone();
                    if pf.len() > 1 {
                        ui.label(RichText::new(crate::i18n::trf("Set {}", &["Set ", ""], &[(n + 1).to_string()])).small().weak());
                    }
                    for (who, father) in [(f.h, true), (f.w, false)] {
                        if let Some(w) = who.filter(|w| self.db.people.contains_key(w)) {
                            let r = f.rel_to(id, father);
                            let extra = if rel_is_bio(&r) { String::new() } else { format!("({})", r.to_lowercase()) };
                            link(ui, act, w, &extra);
                        }
                    }
                }
                ui.add_space(6.0);
                let fams = self.db.fams_of(id);
                lab(ui, crate::i18n::tr("Spouses and children"));
                if fams.is_empty() {
                    none(ui, crate::i18n::tr("None recorded"));
                }
                for fid in &fams {
                    let f = self.db.fams[fid].clone();
                    let other = if f.h == Some(id) { f.w } else { f.h };
                    let m = both(&f.md, &f.mp);
                    match other.filter(|o| self.db.people.contains_key(o)) {
                        Some(o) => link(ui, act, o, &if m.is_empty() { String::new() } else { format!("married {}", m) }),
                        None => {
                            ui.label(RichText::new(crate::i18n::tr("Unknown partner")).italics());
                        }
                    }
                    for k in &f.kids {
                        if self.db.people.contains_key(k) {
                            ui.horizontal(|ui| {
                                ui.add_space(18.0);
                                link(ui, act, *k, self.db.child_note(*fid, *k).trim());
                            });
                        }
                    }
                }
                let sibs = self.db.siblings(id);
                if !sibs.is_empty() {
                    ui.add_space(6.0);
                    lab(ui, crate::i18n::tr("Brothers and sisters"));
                    for s2 in sibs {
                        link(ui, act, s2, "");
                    }
                }
                if !p.assoc.is_empty() {
                    ui.add_space(6.0);
                    lab(ui, crate::i18n::tr("Other ties"));
                    for a in &p.assoc {
                        if self.db.people.contains_key(&a.other) {
                            link(ui, act, a.other, &format!("({})", a.role));
                        }
                    }
                }
            }
            "contact" => {
                let c = &p.contact;
                if c.is_empty() {
                    none(ui, crate::i18n::tr("No contact details. Press Edit to add an address, phone or email."));
                } else {
                    egui::Grid::new("read_contact").num_columns(2).spacing([18.0, 4.0]).show(ui, |ui| {
                        for (label, v) in [("Address", &c.addr), ("Phone", &c.phone), ("Email", &c.email), ("Web page", &c.url)] {
                            if v.trim().is_empty() {
                                continue;
                            }
                            ui.label(RichText::new(crate::i18n::trv(label)).weak());
                            if label == "Email" {
                                ui.hyperlink_to(v.trim(), format!("mailto:{}", v.trim()));
                            } else if label == "Web page" && (v.starts_with("http://") || v.starts_with("https://")) {
                                ui.hyperlink_to(v.trim(), v.trim());
                            } else {
                                val(ui, v.trim());
                            }
                            ui.end_row();
                        }
                    });
                    if !p.living {
                        ui.label(RichText::new(crate::i18n::tr("This person is not marked as living.")).small().weak());
                    }
                }
            }
            "lds" => {
                let rows = self.lds_rows(id);
                if rows.iter().all(|r| r.event.is_none()) {
                    none(ui, crate::i18n::tr("No ordinances recorded. Press Edit to add them."));
                }
                egui::Grid::new("read_lds").num_columns(2).striped(true).spacing([18.0, 6.0]).show(ui, |ui| {
                    for r in &rows {
                        let Some(e) = &r.event else { continue };
                        ui.label(RichText::new(&r.label).size(14.0).strong());
                        ui.vertical(|ui| {
                            let mut parts = vec![];
                            if !e.date.trim().is_empty() {
                                parts.push(show_date(&e.date));
                            }
                            if !e.temp.trim().is_empty() {
                                parts.push(temples::temple_label(&e.temp));
                            }
                            val(ui, if parts.is_empty() { "-".to_string() } else { parts.join("  -  ") }.as_str());
                            if !e.stat.trim().is_empty() {
                                ui.label(RichText::new(temples::status_label(&e.stat)).small().weak());
                            }
                        });
                        ui.end_row();
                    }
                });
            }
            "events" => {
                if p.events.is_empty() {
                    none(ui, crate::i18n::tr("No other events."));
                } else {
                    egui::Grid::new("read_ev").num_columns(2).striped(true).spacing([18.0, 6.0]).show(ui, |ui| {
                        for e in &p.events {
                            ui.label(RichText::new(if e.kind.is_empty() { crate::i18n::tr("Other") } else { e.kind.as_str() }).size(14.0).strong());
                            ui.vertical(|ui| {
                                let mut line = both(&e.date, &e.place);
                                if !e.val.trim().is_empty() {
                                    line = if line.is_empty() { e.val.trim().to_string() } else { format!("{}  -  {}", e.val.trim(), line) };
                                }
                                val(ui, if line.is_empty() { "-" } else { line.as_str() });
                                if !e.note.trim().is_empty() {
                                    ui.add(egui::Label::new(RichText::new(e.note.trim()).small().weak()).wrap());
                                }
                                if !e.cites.is_empty() {
                                    ui.label(RichText::new(crate::i18n::trf("{} source(s)", &["", " source(s)"], &[(e.cites.len()).to_string()])).small().weak());
                                }
                                conf_badge(ui, &e.conf);
                            });
                            ui.end_row();
                        }
                    });
                }
            }
            "sources" => {
                if p.sources.is_empty() {
                    none(ui, crate::i18n::tr("No sources yet."));
                }
                for c in &p.sources {
                    ui.vertical(|ui| {
                        let title = if c.text.trim().is_empty() { "(untitled source)" } else { c.text.trim() };
                        val(ui, title);
                        let mut bits: Vec<String> = Vec::new();
                        if !c.about.trim().is_empty() {
                            bits.push(format!("for {}", c.about.trim()));
                        }
                        if !c.page.trim().is_empty() {
                            bits.push(format!("page {}", c.page.trim()));
                        }
                        if !c.quality.trim().is_empty() {
                            bits.push(format!("quality {}", c.quality.trim()));
                        }
                        if !bits.is_empty() {
                            ui.label(RichText::new(bits.join("  |  ")).small().weak());
                        }
                    });
                    ui.add_space(4.0);
                }
            }
            "notes" => {
                let mut any = false;
                if !p.notes.trim().is_empty() {
                    any = true;
                    val(ui, p.notes.trim());
                }
                for nid in &p.note_refs {
                    if let Some(n) = self.db.notes.get(nid) {
                        if !n.text.trim().is_empty() {
                            any = true;
                            ui.add_space(4.0);
                            val(ui, n.text.trim());
                        }
                    }
                }
                if !any {
                    none(ui, crate::i18n::tr("No notes."));
                }
            }
            "names" => {
                if p.alt_names.is_empty() {
                    none(ui, crate::i18n::tr("No other names."));
                }
                egui::Grid::new("read_names").num_columns(2).spacing([18.0, 6.0]).show(ui, |ui| {
                    for a in &p.alt_names {
                        lab(ui, if a.kind.is_empty() { "Other name" } else { a.kind.as_str() });
                        val(ui, &compose_name(&a.given, &a.surname));
                        ui.end_row();
                    }
                });
            }
            "media" => {
                self.person_memories(ui, act, id, false, &mut pdf_req);
            }
            "more" => {
                none(ui, crate::i18n::tr("Press Edit to merge or delete this person."));
            }
            "todo" => self.todo_panel(ui, id),
            "journal" => self.journal_panel(ui, id),
            other => {
                ui.add_enabled_ui(false, |ui| self.person_section(ui, act, id, other));
            }
        }
        if pdf_req.is_some() {
            self.x.pdf_req = pdf_req;
        }
    }
}
