//! The Person page's sections when reading (not editing): facts, events, sources, notes and the rest.

use super::*;

impl App {
    /// A relative on the Person page, as a small card like the pedigree's: their photo (or
    /// initial), name and years, and a note under it. A click goes to them; right-click gives
    /// the usual menu.
    pub(crate) fn rel_card(&self, ui: &mut egui::Ui, act: &mut Option<Action>, who: u32, note: &str) {
        let w = ui.available_width().min(420.0);
        self.rel_card_w(ui, act, who, note, w);
    }

    /// The same card at a given width (the Family tab's children run the width of the page).
    pub(crate) fn rel_card_w(&self, ui: &mut egui::Ui, act: &mut Option<Action>, who: u32, note: &str, w: f32) {
        self.rel_card_right(ui, act, who, note, w, "");
    }

    /// The same, with a few letters set in columns at the right end (LDS ordinances).
    pub(crate) fn rel_card_right(&self, ui: &mut egui::Ui, act: &mut Option<Action>, who: u32, note: &str, w: f32, right: &str) {
        let Some(p) = self.db.people.get(&who) else { return };
        let (_, edge, box_c, hover_c, ink_c, _, _) = self.chart_colors(ui);
        let h = if note.is_empty() { 46.0 } else { 54.0 };
        let (rect, resp) = ui.allocate_exact_size(vec2(w, h), Sense::click());
        crate::views::speak_person(&resp, &self.db, who);
        let hov = resp.hovered();
        crate::views::card(ui.painter(), rect, 8.0, if hov { hover_c } else { box_c }, edge, ui.visuals().dark_mode);
        let face = Rect::from_min_size(rect.min + vec2(5.0, 5.0), vec2(h - 10.0, h - 10.0));
        let back = ink_c.gamma_multiply(0.15);
        let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(face));
        self.ped_face(&mut sub, face, p, false, back, ink_c);
        let tx = face.max.x + 10.0;
        let mut words = rect.shrink(3.0);
        if !right.is_empty() {
            let r = ui.painter().text(pos2(rect.max.x - 10.0, rect.min.y + h * 0.27), Align2::RIGHT_CENTER, right, FontId::monospace(14.0), ink_c);
            // the name and years stop short of the letters
            words.max.x = r.min.x - 8.0;
        }
        let clip = ui.painter().with_clip_rect(words);
        let under = ui.painter().with_clip_rect(rect.shrink(3.0));
        let l = life(p);
        let name = styled_name(p);
        let weak = ink_c.gamma_multiply(0.82);
        if note.is_empty() {
            clip.text(pos2(tx, rect.min.y + h * 0.36), Align2::LEFT_CENTER, name, FontId::proportional(15.0), ink_c);
            clip.text(pos2(tx, rect.min.y + h * 0.72), Align2::LEFT_CENTER, l, FontId::proportional(12.5), weak);
        } else {
            clip.text(pos2(tx, rect.min.y + h * 0.27), Align2::LEFT_CENTER, name, FontId::proportional(15.0), ink_c);
            clip.text(pos2(tx, rect.min.y + h * 0.55), Align2::LEFT_CENTER, l, FontId::proportional(12.5), weak);
            under.text(pos2(tx, rect.min.y + h * 0.80), Align2::LEFT_CENTER, note, FontId::proportional(11.5), weak);
        }
        // the person you are on
        if self.sel == Some(who) {
            ui.painter().rect_stroke(rect.expand(1.5), 9.0, Stroke::new(2.5_f32, ui.visuals().selection.stroke.color));
        }
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
        resp.context_menu(|ui| self.person_menu(ui, who, act));
        if self.view == View::Family {
            self.family_click(ui, &resp, who, act);
        } else if resp.clicked() {
            *act = Some(Action::Select(who));
        }
        ui.add_space(2.0);
    }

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
                // the person's life as one dated list, like Ancestry's Facts
                self.life_list(ui, act, id);
            }
            "timeline" => {
                // their life down a line, like FamilySearch's timeline
                self.life_line(ui, act, id);
            }
            "relationships" => {
                // each relative as a small card like the pedigree's: photo or initial, name,
                // years, and a note (married when and where, adopted, the role)
                let link = |ui: &mut egui::Ui, act: &mut Option<Action>, who: u32, extra: &str| {
                    self.rel_card(ui, act, who, extra);
                };
                let pf = self.db.parent_families(id);
                ui.horizontal(|ui| {
                    lab(ui, if pf.len() > 1 { crate::i18n::tr("Parents (more than one set)") } else { crate::i18n::tr("Parents") });
                    if ui.small_button(crate::i18n::tr("Details...")).on_hover_text(crate::i18n::tr("Every set of parents, how each is related and how sure the link is")).clicked() {
                        *act = Some(Action::ParentsOf(id));
                    }
                });
                if pf.is_empty() {
                    none(ui, crate::i18n::tr("None recorded"));
                }
                for (n, fid) in pf.iter().enumerate() {
                    let f = self.db.fams[fid].clone();
                    if pf.len() > 1 {
                        ui.label(RichText::new(crate::i18n::trf("Set {}", &["Set ", ""], &[(n + 1).to_string()])).small().weak());
                    }
                    if let Some(s) = crate::couplewin::doubt(p.link_sure(*fid)) {
                        ui.label(RichText::new(s).small().color(ui.visuals().warn_fg_color));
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
                let n = self.db.spouses(id).len();
                lab(ui, &if n > 1 { crate::i18n::trf("Spouses ({}) and children", &["Spouses (", ") and children"], &[n.to_string()]) } else { crate::i18n::tr("Spouses and children").to_string() });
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
                    if ui.small_button(crate::i18n::tr("Marriage...")).on_hover_text(crate::i18n::tr("See or change everything about this marriage: date, place, how it ended, events, notes and sources")).clicked() {
                        *act = Some(Action::Couple(*fid));
                    }
                    // their children, set in under the couple with a line down the side
                    let kids: Vec<u32> = f.kids.iter().copied().filter(|k| self.db.people.contains_key(k)).collect();
                    if !kids.is_empty() {
                        let top = ui.cursor().min.y;
                        let x = ui.cursor().min.x + 9.0;
                        for k in &kids {
                            ui.horizontal(|ui| {
                                ui.add_space(22.0);
                                ui.vertical(|ui| link(ui, act, *k, self.db.child_note(*fid, *k).trim()));
                            });
                        }
                        let bot = ui.cursor().min.y - 26.0;
                        let st = ui.visuals().widgets.noninteractive.bg_stroke;
                        ui.painter().line_segment([pos2(x, top - 2.0), pos2(x, bot)], st);
                    }
                    ui.add_space(4.0);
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
                            ui.label(RichText::new(if e.kind.is_empty() { crate::i18n::tr("Other").to_string() } else { kind_shown(&e.kind) }).size(14.0).strong());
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
                    // formatted; ticking a box in a checklist ticks it in the note
                    if let Some(n) = crate::richnote::show(ui, p.notes.trim_end()) {
                        if let Some(q) = self.db.people.get_mut(&id) {
                            crate::richnote::toggle_todo(&mut q.notes, n);
                            self.dirty = true;
                        }
                    }
                }
                for nid in &p.note_refs {
                    let Some(text) = self.db.notes.get(nid).map(|n| n.text.clone()) else { continue };
                    if !text.trim().is_empty() {
                        any = true;
                        ui.add_space(4.0);
                        if let Some(n) = crate::richnote::show(ui, text.trim_end()) {
                            if let Some(note) = self.db.notes.get_mut(nid) {
                                crate::richnote::toggle_todo(&mut note.text, n);
                                self.dirty = true;
                            }
                        }
                    }
                }
                if !any && !self.db.stickies.iter().any(|s| s.person == Some(id)) {
                    none(ui, crate::i18n::tr("No notes."));
                }
                self.stickies_in_notes(ui, id, act);
            }
            "names" => {
                if p.alt_names.is_empty() {
                    none(ui, crate::i18n::tr("No other names."));
                }
                egui::Grid::new("read_names").num_columns(2).spacing([18.0, 6.0]).show(ui, |ui| {
                    for a in &p.alt_names {
                        lab(ui, &if a.kind.is_empty() { crate::i18n::tr("Other name").to_string() } else { crate::i18n::tr_dyn(&a.kind) });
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
