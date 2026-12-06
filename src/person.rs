//! The Person page and its sections.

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

    /// The top of the Person page: the photo (click it to add or change the picture), the
    /// name, years and ID. It stays in place above the tabs.
    pub(crate) fn person_header(&mut self, ui: &mut egui::Ui, id: u32) {
        let Some(p) = self.db.people.get(&id).cloned() else { return };
        let mut pick = false;
        let mut to_memories = false;
                ui.horizontal(|ui| {
                    let k = match self.settings.photo_size { 0 => 0.75, 2 => 1.45, 3 => 2.0, _ => 1.0 };
                    let sz = vec2(110.0 * k, 130.0 * k);
                    // the photo: click to add one, or to change it
                    let (r, resp) = ui.allocate_exact_size(sz, Sense::click());
                    let has = match self.portrait_src(&p) {
                        Some((uri, fr)) => {
                            put_photo(ui, r, &uri, fr, 6.0);
                            true
                        }
                        None => {
                            ui.painter().rect_filled(r, 6.0, ui.visuals().faint_bg_color);
                            ui.painter().rect_stroke(r, 6.0, ui.visuals().widgets.noninteractive.bg_stroke);
                            let ini = p.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".into());
                            ui.painter().text(r.center() - vec2(0.0, 10.0), Align2::CENTER_CENTER, ini, FontId::proportional(42.0), ui.visuals().weak_text_color());
                            ui.painter().text(pos2(r.center().x, r.max.y - 14.0), Align2::CENTER_CENTER, crate::i18n::tr("+ Add a picture"), FontId::proportional(12.0), ui.visuals().hyperlink_color);
                            false
                        }
                    };
                    if resp.hovered() {
                        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        if has {
                            let band = Rect::from_min_max(pos2(r.min.x, r.max.y - 24.0), r.max);
                            ui.painter().rect_filled(band, egui::Rounding { nw: 0.0, ne: 0.0, sw: 6.0, se: 6.0 }, Color32::from_black_alpha(150));
                            ui.painter().text(band.center(), Align2::CENTER_CENTER, crate::i18n::tr("Change picture"), FontId::proportional(12.0), Color32::WHITE);
                        }
                    }
                    let resp = resp.on_hover_text(if has { crate::i18n::tr("Choose a different picture for this person") } else { crate::i18n::tr("Choose a picture of this person from your computer") });
                    if resp.clicked() {
                        pick = true;
                    }
                    resp.context_menu(|ui| {
                        if ui.button(crate::i18n::tr("Choose a picture from the computer...")).clicked() {
                            pick = true;
                            ui.close_menu();
                        }
                        if ui.button(crate::i18n::tr("Choose from their memories")).clicked() {
                            to_memories = true;
                            ui.close_menu();
                        }
                    });
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        let mut full = String::new();
                        for part in [p.prefix.trim(), p.name.trim(), p.suffix.trim()] {
                            if !part.is_empty() {
                                if !full.is_empty() {
                                    full.push(' ');
                                }
                                full.push_str(part);
                            }
                        }
                        if full.is_empty() {
                            full = "(no name)".into();
                        }
                        ui.label(RichText::new(full).size(26.0).strong());
                        let l = life(&p);
                        let sex = match p.sex.as_str() {
                            "M" => "Male",
                            "F" => "Female",
                            _ => "Sex not recorded",
                        };
                        let mut sub = sex.to_string();
                        if !l.is_empty() {
                            sub = format!("{}   |   {}", l, sub);
                        }
                        if p.living {
                            sub.push_str("   |   Living");
                        }
                        ui.label(RichText::new(sub).size(16.0));
                        if !p.nick.trim().is_empty() {
                            ui.label(RichText::new(crate::i18n::trf("Known as \"{}\"", &["Known as \"", "\""], &[(p.nick.trim()).to_string()])).size(15.0).italics());
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(crate::i18n::trf("Person ID #{}", &["Person ID #", ""], &[(id).to_string()])).small().weak());
                            if let Some(old) = old_id(&self.db.people[&id]) {
                                ui.label(RichText::new(crate::i18n::trf("(Old ID #{})", &["(Old ID #", ")"], &[(old).to_string()])).small().weak()).on_hover_text(crate::i18n::tr("This person's number before the tree was renumbered (Tools > Renumber people)"));
                            }
                            if self.db.home == Some(id) {
                                ui.label(RichText::new(crate::i18n::tr("Home person")).small().weak());
                            }
                        });
                    });
                });
        if pick {
            self.pick_portrait(id);
        }
        if to_memories {
            self.settings.person_tab = "media".to_string();
            save_settings(&self.settings);
        }
    }

    /// Choose a picture from the computer, keep it with the person's memories, and make it their
    /// profile photo.
    pub(crate) fn pick_portrait(&mut self, id: u32) {
        let Some(path) = rfd::FileDialog::new()
            .set_title(crate::i18n::tr("Choose a picture"))
            .add_filter(crate::i18n::tr("Pictures"), &["jpg", "jpeg", "png", "gif", "bmp", "webp", "heic", "heif", "tif", "tiff"])
            .pick_file()
        else {
            return;
        };
        let name = path.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
        let Some((file, shown)) = import_one(&path, &name) else {
            self.status = crate::i18n::tr("That picture could not be added.").to_string();
            return;
        };
        if let Some(p) = self.db.people.get_mut(&id) {
            if !p.media.iter().any(|m| m.file == file) {
                p.media.push(Media { file: file.clone(), name: shown, ..Default::default() });
            }
            p.portrait = file;
            p.portrait_crop = None;
            p.face_portrait = None;
        }
        self.ensure_previews(id);
        self.dirty = true;
        self.status = crate::i18n::tr("Profile photo set. It now shows in the pedigree boxes.").to_string();
    }

    pub(crate) fn person_section(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32, sec: &str) {
        let mut pdf_req: Option<(PathBuf, String)> = None;
        self.person_section_inner(ui, act, id, sec, &mut pdf_req);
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
                let p = self.db.people.get_mut(&id).unwrap();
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
                    ui.label(crate::i18n::tr("Title / suffix / nickname"));
                    ui.horizontal(|ui| {
                        ui.add(egui::TextEdit::singleline(&mut p.prefix).hint_text(crate::i18n::tr("Dr., Rev.")).desired_width(90.0));
                        ui.add(egui::TextEdit::singleline(&mut p.suffix).hint_text(crate::i18n::tr("Jr., III")).desired_width(90.0));
                        ui.add(egui::TextEdit::singleline(&mut p.nick).hint_text("nickname").desired_width(120.0));
                    });
                    ui.end_row();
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
                        ui.label(crate::i18n::tr("This is the home person (change it in Tools > Home person...)"));
                        ui.end_row();
                    }
                    ui.label(crate::i18n::tr("Living"));
                    ui.checkbox(&mut p.living, crate::i18n::tr("Living (kept private when printing or exporting)"));
                    ui.end_row();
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
        let (fa, mo) = self.db.parents(id);
        let fl = fa.map(|i| (i, self.db.label(i)));
        let ml = mo.map(|i| (i, self.db.label(i)));
        let fams: Vec<(u32, Option<(u32, String)>, Vec<(u32, String)>)> = self
            .db
            .fams_of(id)
            .into_iter()
            .map(|fid| {
                let f = &self.db.fams[&fid];
                let sp = if f.h == Some(id) { f.w } else { f.h };
                (fid, sp.map(|s| (s, self.db.label(s))), f.kids.iter().map(|k| (*k, format!("{}{}", self.db.label(*k), self.db.child_note(fid, *k)))).collect())
            })
            .collect();
            ui.heading(crate::i18n::tr("Parents"));
            let pfams: Vec<(u32, Option<(u32, String)>, Option<(u32, String)>, String, String)> = self
                .db
                .parent_families(id)
                .into_iter()
                .map(|fid| {
                    let f = &self.db.fams[&fid];
                    (fid, f.h.map(|i| (i, self.db.label(i))), f.w.map(|i| (i, self.db.label(i))), f.rel_to(id, true), f.rel_to(id, false))
                })
                .collect();
            let shown_fam = self.db.famc(id);
            if pfams.is_empty() {
                for (role, link, kind) in [("Father", &fl, Kind::Father), ("Mother", &ml, Kind::Mother)] {
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::trv(role));
                        match link {
                            Some((i, l)) => {
                                if ui.link(l.as_str()).clicked() {
                                    *act = Some(Action::Select(*i));
                                }
                            }
                            None => {
                                if ui.button(crate::i18n::trf("Add {}", &["Add ", ""], &[(role.to_lowercase()).to_string()])).clicked() {
                                    *act = Some(Action::Add(kind));
                                }
                                if ui.button(crate::i18n::tr("Link existing person")).clicked() {
                                    self.link = Some(LinkReq { child: id, fid: None, father: kind == Kind::Father, q: String::new() });
                                }
                            }
                        }
                    });
                }
            }
            let many = pfams.len() > 1;
            for (n, (fid, h, w, frel, mrel)) in pfams.iter().enumerate() {
                ui.group(|ui| {
                    let bio = rel_is_bio(frel) && rel_is_bio(mrel);
                    let mut title = if many { format!("Set of parents {}", n + 1) } else { "Parents".to_string() };
                    title.push_str(if bio { " - biological" } else { " - not both biological" });
                    if many && shown_fam == Some(*fid) {
                        title.push_str(" (shown on the chart)");
                    }
                    ui.label(RichText::new(title).strong());
                    for (role, slot, cur, father) in [("Father", h, frel, true), ("Mother", w, mrel, false)] {
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::trv(role));
                            match slot {
                                Some((i, l)) => {
                                    if ui.link(l.as_str()).clicked() {
                                        *act = Some(Action::Select(*i));
                                    }
                                    if let Some(newv) = rel_combo(ui, ("prel", *fid, father), cur) {
                                        if let Some(f) = self.db.fams.get_mut(fid) {
                                            let m = if father { &mut f.frel } else { &mut f.mrel };
                                            if newv.is_empty() { m.remove(&id); } else { m.insert(id, newv); }
                                        }
                                    }
                                }
                                None => {
                                    if ui.button(crate::i18n::trf("Add {}", &["Add ", ""], &[(role.to_lowercase()).to_string()])).clicked() {
                                        *act = Some(Action::Add(Kind::ParentIn(*fid, father)));
                                    }
                                    if ui.button(crate::i18n::tr("Link existing person")).clicked() {
                                        self.link = Some(LinkReq { child: id, fid: Some(*fid), father, q: String::new() });
                                    }
                                }
                            }
                        });
                    }
                    ui.horizontal(|ui| {
                        if many && shown_fam != Some(*fid) && ui.button(crate::i18n::tr("Show these parents on the chart")).clicked() {
                            if let Some(p) = self.db.people.get_mut(&id) {
                                p.pref_parents = Some(*fid);
                            }
                        }
                        if many && ui.button(crate::i18n::tr("Remove from this family")).on_hover_text(crate::i18n::tr("The people stay; only this person's link to this set of parents is removed.")).clicked() {
                            self.db.remove_from_family(id, *fid);
                        }
                    });
                });
            }
            if !pfams.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Another set of parents (adoptive, step, foster, guardian...):"));
                    if ui.button(crate::i18n::tr("Add father")).clicked() {
                        *act = Some(Action::Add(Kind::NewParent(true)));
                    }
                    if ui.button(crate::i18n::tr("Add mother")).clicked() {
                        *act = Some(Action::Add(Kind::NewParent(false)));
                    }
                    if ui.button(crate::i18n::tr("Link existing person")).clicked() {
                        self.link = Some(LinkReq { child: id, fid: None, father: true, q: String::new() });
                    }
                });
                ui.label(RichText::new(crate::i18n::tr("Choose how each parent is related (biological, adopted, step, foster, guardian) in the drop-downs above. Biological and legal parents are kept as separate sets.")).small().weak());
            }
            ui.add_space(10.0);
            ui.heading(crate::i18n::tr("Family groups"));
            for (fid, sp, kids) in &fams {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::tr("Spouse"));
                        match sp {
                            Some((s, l)) => {
                                if ui.link(l.as_str()).clicked() {
                                    *act = Some(Action::Select(*s));
                                }
                            }
                            None => {
                                ui.weak(crate::i18n::tr("not recorded"));
                            }
                        }
                    });
                    if let Some(f) = self.db.fams.get_mut(fid) {
                        egui::Grid::new(("mg", *fid)).num_columns(2).show(ui, |ui| {
                            ui.label(crate::i18n::tr("Married"));
                            ditto(ui, &mut f.md, |t| t, &mut self.x.ditto_date);
                            ui.end_row();
                            ui.label(crate::i18n::tr("Place"));
                            ditto(ui, &mut f.mp, |t| t, &mut self.x.ditto_place);
                            ui.end_row();
                            ui.label(crate::i18n::tr("Partnership"));
                            let shown = if f.kind.is_empty() { "Not stated" } else { f.kind.as_str() };
                            egui::ComboBox::from_id_salt(("pkind", *fid)).selected_text(shown).show_ui(ui, |ui| {
                                if ui.selectable_label(f.kind.is_empty(), crate::i18n::tr("Not stated")).clicked() {
                                    f.kind.clear();
                                }
                                for k in PARTNER_KINDS {
                                    if ui.selectable_label(f.kind == *k, crate::i18n::trv(*k)).clicked() {
                                        f.kind = k.to_string();
                                    }
                                }
                            });
                            ui.end_row();
                        });
                    }
                    ui.label(crate::i18n::tr("Children"));
                    for (k, l) in kids {
                        ui.horizontal(|ui| {
                            if ui.link(l.as_str()).clicked() {
                                *act = Some(Action::Select(*k));
                            }
                            if let Some(f) = self.db.fams.get_mut(fid) {
                                let cur = f.pedi.get(k).cloned().unwrap_or_default();
                                let shown = if cur.is_empty() { "birth child".to_string() } else { format!("{} child", cur) };
                                egui::ComboBox::from_id_salt(("pedi", *fid, *k)).selected_text(shown).width(110.0).show_ui(ui, |ui| {
                                    for (v, lbl) in [("", "birth child"), ("adopted", "adopted child"), ("foster", "foster child"), ("sealing", "sealed child")] {
                                        if ui.selectable_label(cur == v, crate::i18n::trv(lbl)).clicked() {
                                            if v.is_empty() {
                                                f.pedi.remove(k);
                                            } else {
                                                f.pedi.insert(*k, v.to_string());
                                            }
                                        }
                                    }
                                });
                                for (father, who) in [(true, if f.h.is_some() { "father" } else { "" }), (false, if f.w.is_some() { "mother" } else { "" })] {
                                    if who.is_empty() {
                                        continue;
                                    }
                                    let cur = f.rel_to(*k, father);
                                    ui.label(RichText::new(crate::i18n::trv(who)).small().weak());
                                    if let Some(nv) = rel_combo(ui, ("crel", *fid, *k, father), &cur) {
                                        let m = if father { &mut f.frel } else { &mut f.mrel };
                                        if nv.is_empty() { m.remove(k); } else { m.insert(*k, nv); }
                                    }
                                }
                            }
                        });
                    }
                    if ui.button(crate::i18n::tr("Add child")).clicked() {
                        *act = Some(Action::Add(Kind::Child(Some(*fid))));
                    }
                    if let Some(f) = self.db.fams.get_mut(fid) {
                        egui::CollapsingHeader::new(crate::i18n::tr("Marriage details, family events and notes")).id_salt(("fmore", *fid)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(crate::i18n::tr("Kind of marriage"));
                                ui.add(egui::TextEdit::singleline(&mut f.mx.typ).hint_text(crate::i18n::tr("civil, religious...")).desired_width(160.0));
                            });
                            ui.label(crate::i18n::tr("Note about the marriage"));
                            ui.add(egui::TextEdit::multiline(&mut f.mx.note).desired_rows(2).desired_width(f32::INFINITY));
                            ui.label(crate::i18n::tr("Sources for the marriage"));
                            cites_section(ui, ("msrc", *fid), &mut f.mx.cites, &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
                            ui.label(crate::i18n::tr("Sources for this family as a whole"));
                            cites_section(ui, ("fsrc", *fid), &mut f.cites, &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
                            let mut remove: Option<usize> = None;
                            for (i, e) in f.events.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    egui::ComboBox::from_id_salt(("fev", *fid, i)).selected_text(if e.kind.is_empty() { crate::i18n::tr("Other") } else { e.kind.as_str() }).width(140.0).show_ui(ui, |ui| {
                                        for k in FAM_KINDS.iter() {
                                            ui.selectable_value(&mut e.kind, k.to_string(), crate::i18n::trv(*k));
                                        }
                                    });
                                    ditto(ui, &mut e.date, |t| t.hint_text("date").desired_width(100.0), &mut self.x.ditto_date);
                                    ditto(ui, &mut e.place, |t| t.hint_text("place").desired_width(130.0), &mut self.x.ditto_place);
                                    ui.add(egui::TextEdit::singleline(&mut e.note).hint_text("note").desired_width(130.0));
                                    if ui.button(crate::i18n::tr("Remove")).clicked() {
                                        remove = Some(i);
                                    }
                                });
                                cites_section(ui, ("fevsrc", *fid, i), &mut e.cites, &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
                            }
                            if let Some(i) = remove {
                                f.events.remove(i);
                            }
                            if ui.button(crate::i18n::tr("Add family event")).clicked() {
                                f.events.push(Event { kind: "Divorce".to_string(), ..Default::default() });
                            }
                            ui.label(crate::i18n::tr("Notes about this family"));
                            ui.add(egui::TextEdit::multiline(&mut f.notes).desired_rows(3).desired_width(f32::INFINITY));
                            for nid in f.note_refs.clone() {
                                if let Some(n) = self.db.notes.get_mut(&nid) {
                                    ui.label(RichText::new(crate::i18n::tr("Shared note")).small().weak());
                                    ui.add(egui::TextEdit::multiline(&mut n.text).desired_rows(2).desired_width(f32::INFINITY));
                                }
                            }
                        });
                    }
                });
            }
            ui.horizontal(|ui| {
                if ui.button(crate::i18n::tr("Add spouse")).clicked() {
                    *act = Some(Action::Add(Kind::Spouse));
                }
                if fams.is_empty() && ui.button(crate::i18n::tr("Add child")).clicked() {
                    *act = Some(Action::Add(Kind::Child(None)));
                }
            });
            ui.add_space(10.0);
            ui.heading(crate::i18n::tr("Step and half family"));
            {
                let kin = self.db.kin_extras(id);
                let lines: [(&str, &Vec<u32>); 4] = [("Step-parents", &kin.step_parents), ("Half-siblings", &kin.half_siblings), ("Step-siblings", &kin.step_siblings), ("Step-children", &kin.step_children)];
                let mut any = false;
                for (lbl, ids) in lines {
                    if ids.is_empty() {
                        continue;
                    }
                    any = true;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(crate::i18n::trv(lbl)).strong());
                        for i in ids {
                            if let Some(p) = self.db.people.get(i) {
                                if ui.link(display_name(p)).clicked() {
                                    *act = Some(Action::Select(*i));
                                }
                            }
                        }
                    });
                }
                if !any {
                    ui.weak(crate::i18n::tr("None found. These are worked out from the families above, so nothing needs to be entered."));
                }
            }
            ui.add_space(10.0);
            ui.heading(crate::i18n::tr("Other relationships"));
            ui.label(RichText::new(crate::i18n::tr("Guardians, godparents, foster carers and anyone else connected to this person who is not a parent or spouse.")).small().weak());
            {
                let kin_of = self.db.kin_extras(id).assoc_of;
                for (o, role) in &kin_of {
                    if let Some(p) = self.db.people.get(o) {
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::tr("Is the"));
                            ui.label(RichText::new(role.as_str()).strong());
                            ui.label("of");
                            if ui.link(display_name(p)).clicked() {
                                *act = Some(Action::Select(*o));
                            }
                        });
                    }
                }
                let names: BTreeMap<u32, String> = self.db.people.iter().map(|(k, p)| (*k, display_name(p))).collect();
                let mut remove: Option<usize> = None;
                if let Some(p) = self.db.people.get_mut(&id) {
                    for (i, a) in p.assoc.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::tr("Has"));
                            if ui.link(names.get(&a.other).cloned().unwrap_or_else(|| "(missing)".into())).clicked() {
                                *act = Some(Action::Select(a.other));
                            }
                            ui.label("as");
                            egui::ComboBox::from_id_salt(("arole", i)).selected_text(a.role.clone()).width(120.0).show_ui(ui, |ui| {
                                for r in ASSOC_ROLES {
                                    ui.selectable_value(&mut a.role, r.to_string(), crate::i18n::trv(*r));
                                }
                            });
                            ui.add(egui::TextEdit::singleline(&mut a.role).desired_width(100.0));
                            ui.add(egui::TextEdit::singleline(&mut a.note).hint_text("note").desired_width(160.0));
                            if ui.button(crate::i18n::tr("Remove")).clicked() {
                                remove = Some(i);
                            }
                        });
                    }
                    if let Some(i) = remove {
                        p.assoc.remove(i);
                    }
                }
                ui.horizontal(|ui| {
                    ui.label(crate::i18n::tr("Add:"));
                    egui::ComboBox::from_id_salt("newarole").selected_text(self.assoc_role.clone()).width(120.0).show_ui(ui, |ui| {
                        for r in ASSOC_ROLES {
                            ui.selectable_value(&mut self.assoc_role, r.to_string(), crate::i18n::trv(*r));
                        }
                    });
                    ui.add(egui::TextEdit::singleline(&mut self.assoc_q).hint_text(crate::i18n::tr("search for the person")).desired_width(180.0));
                });
                if !self.assoc_q.trim().is_empty() {
                    let cands: Vec<(u32, String)> = self.db.sorted(&self.assoc_q).into_iter().filter(|i| *i != id).take(6).map(|i| (i, self.db.label(i))).collect();
                    for (i, lbl) in cands {
                        if ui.link(format!("+ {}", lbl)).clicked() {
                            let role = self.assoc_role.clone();
                            if let Some(p) = self.db.people.get_mut(&id) {
                                p.assoc.push(Assoc { other: i, role, note: String::new() });
                            }
                            self.assoc_q.clear();
                        }
                    }
                }
            }
            }
            "names" => {
            {
                let p = self.db.people.get_mut(&id).unwrap();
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
                let p = self.db.people.get_mut(&id).unwrap();
                ui.horizontal(|ui| {
                    notes::note_tag_menu(ui, &mut p.notes);
                    ui.label(RichText::new(crate::i18n::tr("Lines starting with ~ are private: kept here, left off printouts.")).small().weak());
                });
                ui.add(egui::TextEdit::multiline(&mut p.notes).desired_rows(6).desired_width(f32::INFINITY));
            }
            {
                let refs: Vec<u32> = self.db.people.get(&id).map(|p| p.note_refs.clone()).unwrap_or_default();
                for nid in refs {
                    let uses = self.db.people.values().filter(|q| q.note_refs.contains(&nid)).count() + self.db.fams.values().filter(|f| f.note_refs.contains(&nid)).count();
                    if let Some(n) = self.db.notes.get_mut(&nid) {
                        ui.label(RichText::new(if uses > 1 { format!("Shared note (also used by {} other record(s); editing it changes all of them)", uses - 1) } else { "Linked note".to_string() }).small().weak());
                        ui.add(egui::TextEdit::multiline(&mut n.text).desired_rows(3).desired_width(f32::INFINITY));
                    }
                }
            }
            }
            "contact" => {
                ui.label(RichText::new(crate::i18n::tr("How to reach a living relative. Living people, and these details, are left out of private copies and printouts that keep the living private.")).small().weak());
                let p = self.db.people.get_mut(&id).unwrap();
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
                let p = self.db.people.get_mut(&id).unwrap();
                let mut remove: Option<usize> = None;
                for (i, e) in p.events.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt(("ev", i)).selected_text(if e.kind.is_empty() { crate::i18n::tr("Other") } else { e.kind.as_str() }).width(140.0).show_ui(ui, |ui| {
                            for k in EVENT_KINDS.iter() {
                                ui.selectable_value(&mut e.kind, k.to_string(), crate::i18n::trv(*k));
                            }
                        });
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
                let p = self.db.people.get_mut(&id).unwrap();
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
                self.merge_open = true;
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

    pub(crate) fn person_view(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let id = self.sel.unwrap();
        let editing = matches!(&self.editing, Some(e) if e.id == id);
        self.nav_bar(ui, act);
        ui.add_space(2.0);
        if editing {
            egui::Frame::group(ui.style()).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(crate::i18n::tr("Editing. Changes are only kept when you press Save.")).strong());
                    let r = ui.button(crate::i18n::tr("Save"));
                    crate::tour::mark("page_save", r.rect);
                    if r.clicked() {
                        *act = Some(Action::EditSave);
                    }
                    if ui.button(crate::i18n::tr("Cancel")).on_hover_text(crate::i18n::tr("Put this person back exactly as they were before you pressed Edit")).clicked() {
                        *act = Some(Action::EditCancel);
                    }
                });
            });
        } else {
            ui.horizontal(|ui| {
                let r = ui.button(crate::i18n::tr("Edit")).on_hover_text(crate::i18n::tr("Unlock this page to make changes"));
                crate::tour::mark("page_edit", r.rect);
                if r.clicked() {
                    *act = Some(Action::EditStart);
                }
                // merging and deleting are rare and cannot be taken lightly, so they are kept in a
                // menu rather than on the page
                ui.menu_button(crate::i18n::tr("More..."), |ui| {
                    if ui.button(crate::i18n::tr("Merge with another person...")).on_hover_text(crate::i18n::tr("Use this when the same person is in your tree twice")).clicked() {
                        self.merge_open = true;
                        self.merge_other = None;
                        self.merge_id.clear();
                        ui.close_menu();
                    }
                    ui.separator();
                    let label = if self.confirm { crate::i18n::tr("Click again to delete this person") } else { crate::i18n::tr("Delete person...") };
                    if ui.button(RichText::new(label).color(ui.visuals().error_fg_color)).on_hover_text(crate::i18n::tr("Takes them out of the tree. Undo (Ctrl+Z) brings them back.")).clicked() {
                        if self.confirm {
                            *act = Some(Action::Delete);
                            ui.close_menu();
                        } else {
                            self.confirm = true;
                        }
                    }
                });
                ui.label(RichText::new(crate::i18n::tr("Locked. Press Edit to change anything.")).weak());
            });
        }
        self.problem_flags(ui, id);
        ui.add_space(4.0);
        // Relationships stay on the right; everything else is a tab
        let wide = ui.available_width() > 820.0;
        if wide {
            egui::SidePanel::right("person_dock").resizable(true).default_width(self.settings.dock_w).width_range(280.0..=720.0).show_inside(ui, |ui| {
                ui.label(RichText::new(crate::i18n::tr("Relationships")).size(17.0).strong());
                ui.separator();
                egui::ScrollArea::vertical().id_salt("person_dock_scroll").auto_shrink([false, false]).show(ui, |ui| {
                    if editing { self.person_section(ui, act, id, "relationships") } else { self.person_read(ui, act, id, "relationships") }
                });
            });
        }
        egui::CentralPanel::default().show_inside(ui, |ui| {
            self.person_header(ui, id);
            ui.add_space(8.0);
            // the Ordinances tab only when it is turned on in Settings
            let mut tabs: Vec<&str> = PERSON_TABS.iter().copied().filter(|t| *t != "ordinances" || self.settings.show_lds).collect();
            if !wide {
                tabs.insert(1, "relationships");
            }
            let mut tab = self.settings.person_tab.clone();
            if !tabs.contains(&tab.as_str()) {
                tab = "facts".to_string();
            }
            let labels: Vec<(&str, &str)> = tabs.iter().map(|t| (*t, if *t == "ordinances" { crate::i18n::tr("Ordinances") } else { crate::i18n::trv(person_tab_title(t)) })).collect();
            crate::look::folder_tabs(ui, &labels, &mut tab);
            if tab != self.settings.person_tab {
                self.settings.person_tab = tab.clone();
                save_settings(&self.settings);
            }
            ui.add_space(8.0);
            // each tab's contents in a titled box, as in a desktop program's panels
            let boxed = |ui: &mut egui::Ui, add: &mut dyn FnMut(&mut egui::Ui)| {
                egui::Frame::group(ui.style()).rounding(6.0).inner_margin(egui::Margin::symmetric(14.0, 10.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    add(ui);
                });
            };
            // the boxes under Facts: other names and events always; contact details for the living
            // (or when some are kept). LDS ordinances have a tab of their own.
            let mut extra: Vec<(&str, &'static str)> = vec![("names", "Other names"), ("events", "Events")];
            if let Some(p) = self.db.people.get(&id) {
                if p.living || !p.contact.is_empty() {
                    extra.push(("contact", "Contact details"));
                }
            }
            // with the Ordinances tab turned off, say so if this person has ordinances recorded,
            // so they are never hidden without a word
            let hidden_lds = !self.settings.show_lds && self.lds_rows(id).iter().any(|r| r.event.is_some());
            let titled = |ui: &mut egui::Ui, title: &'static str, add: &mut dyn FnMut(&mut egui::Ui)| {
                egui::Frame::group(ui.style()).rounding(6.0).inner_margin(egui::Margin::symmetric(14.0, 10.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(crate::i18n::trv(title)).size(17.0).strong());
                    ui.separator();
                    add(ui);
                });
                ui.add_space(6.0);
            };
            // Timeline: the person's life, or the family's lifespans side by side
            if tab == "timeline" && !editing {
                ui.horizontal(|ui| {
                    for (k, l) in [(0u8, crate::i18n::tr("Their life")), (1, crate::i18n::tr("Family lifespans"))] {
                        let r = ui.selectable_label(self.settings.tl_mode == k, l);
                        if k == 1 {
                            crate::tour::mark("tl:Lifespans", r.rect);
                        }
                        if r.clicked() {
                            self.settings.tl_mode = k;
                            save_settings(&self.settings);
                        }
                    }
                });
                if self.settings.tl_mode == 1 {
                    self.lifespans(ui, act);
                    return;
                }
            }
            // Memories: the cards scroll by themselves (only the rows in view are drawn)
            if tab == "media" {
                if editing { self.person_section(ui, act, id, "media") } else { self.person_read(ui, act, id, "media") }
                return;
            }
            egui::ScrollArea::vertical().id_salt(("person_tab", tab.as_str())).auto_shrink([false, false]).show(ui, |ui| match tab.as_str() {
                // Facts: the vital facts and other names on the left, events (and contact details,
                // LDS ordinances) on the right; the timeline has its own tab, as on FamilySearch
                "facts" if !editing && ui.available_width() > 900.0 => {
                    ui.columns(2, |c| {
                        boxed(&mut c[0], &mut |ui| self.person_read(ui, act, id, "facts"));
                        c[0].add_space(6.0);
                        for (k, (sec, title)) in extra.iter().enumerate() {
                            let col = if k == 0 { 0 } else { 1 };
                            titled(&mut c[col], title, &mut |ui| self.person_read(ui, act, id, sec));
                        }
                    });
                    if hidden_lds {
                        lds_note(ui, &mut self.settings);
                    }
                }
                "facts" => {
                    boxed(ui, &mut |ui| if editing { self.person_section(ui, act, id, "facts") } else { self.person_read(ui, act, id, "facts") });
                    ui.add_space(6.0);
                    for (sec, title) in &extra {
                        titled(ui, title, &mut |ui| if editing { self.person_section(ui, act, id, sec) } else { self.person_read(ui, act, id, sec) });
                    }
                    if hidden_lds {
                        lds_note(ui, &mut self.settings);
                    }
                }
                "ordinances" => {
                    egui::Frame::group(ui.style()).rounding(6.0).inner_margin(egui::Margin::symmetric(14.0, 10.0)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        if editing { self.person_section(ui, act, id, "lds") } else { self.person_read(ui, act, id, "lds") }
                    });
                }
                "research" => {
                    self.todo_panel(ui, id);
                    ui.add_space(12.0);
                    self.person_research(ui, id);
                    ui.add_space(12.0);
                    ui.label(RichText::new(crate::i18n::tr("Research journal")).size(17.0).strong());
                    ui.separator();
                    self.journal_panel(ui, id);
                }
                t => boxed(ui, &mut |ui| {
                    if editing { self.person_section(ui, act, id, t) } else { self.person_read(ui, act, id, t) }
                }),
            });
        });
    }

}

/// Under Facts, when this person has LDS ordinances recorded but the Ordinances tab is off.
fn lds_note(ui: &mut egui::Ui, settings: &mut Settings) {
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
pub(crate) fn sealing_family(e: &Event) -> Option<u32> {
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
