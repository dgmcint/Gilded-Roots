//! Memories: each person's photos, documents, stories and recordings on their Person page,
//! and the family-wide Memories tab (which took over from the old Gallery tab).

use super::*;

/// The filters on a person's Memories section (kind numbers as in `media_kind`).
pub(crate) const PERSON_KINDS: [(u8, &str); 7] = [(0, "All"), (1, "Photos"), (2, "Documents"), (4, "Stories"), (3, "Recordings"), (FROM_SOURCES, "From sources"), (FROM_RESEARCH, "Research")];

/// The Memories tab's albums (albums.rs).
pub(crate) const ALBUMS: u8 = 9;
pub(crate) const FROM_SOURCES: u8 = 7;
pub(crate) const FROM_RESEARCH: u8 = 8;

/// Cards from this number on are not the person's own memories but what is kept about them
/// elsewhere: the number after it is the place in `also`.
pub(crate) const ALSO: usize = usize::MAX / 2;

#[derive(Clone, PartialEq, Debug)]
pub(crate) enum Kept {
    /// A picture of a record, on one of the person's own sources.
    Source,
    /// The same, on the source of one of their facts or marriages.
    Fact,
    /// On one of their marriages or families.
    Family,
    /// A research file, by its number.
    Research(u32),
}

/// A fact in words: the main ones are stored by their GEDCOM tags.
pub(crate) fn fact_word(k: &str) -> String {
    let w = match k {
        "BIRT" => "Birth",
        "CHR" => "Christening",
        "DEAT" => "Death",
        "BURI" => "Burial",
        "NAME" => "Name",
        "SEX" => "Sex",
        "Marriage" => "Marriage",
        "Family" => "Family",
        "Other name" => "Other name",
        _ => return k.to_string(),
    };
    crate::i18n::trv(w).to_string()
}

/// Something kept about a person that is not among their own photos and documents.
#[derive(Clone)]
pub(crate) struct Also {
    pub(crate) from: Kept,
    pub(crate) media: Media,
    pub(crate) kind: u8,
    pub(crate) title: String,
    /// What it is about: the facts it supports.
    pub(crate) about: Vec<String>,
}

impl Db {
    /// Take a photo (its file or web address) out of a person's families. Returns how many went.
    pub(crate) fn remove_family_media(&mut self, id: u32, mark: &str) -> usize {
        let mut n = 0;
        for f in self.fams_of(id).to_vec() {
            if let Some(f) = self.fams.get_mut(&f) {
                let before = f.media.len();
                f.media.retain(|m| if m.file.is_empty() { m.path != mark } else { m.file != mark });
                n += before - f.media.len();
            }
        }
        n
    }

    /// What is kept about a person elsewhere in the tree: the pictures of records on the sources of
    /// their facts and marriages, their families' photos, and research files. Each file once.
    pub(crate) fn also_about(&self, id: u32) -> Vec<Also> {
        let Some(p) = self.people.get(&id) else { return Vec::new() };
        let mark = |m: &Media| if m.file.is_empty() { m.path.clone() } else { m.file.clone() };
        let mut seen: HashMap<String, Option<usize>> = p.media.iter().map(|m| (mark(m), None)).collect();
        // (those of others that they are tagged in are shown already)
        seen.extend(self.people.values().flat_map(|o| &o.media).filter(|m| m.faces.iter().any(|f| f.who == id)).map(|m| (mark(m), None)));
        let mut out: Vec<Also> = Vec::new();
        let mut add = |from: Kept, m: &Media, title: &str, about: &str| {
            if m.file.is_empty() && !is_url(&m.path) {
                return;
            }
            match seen.entry(mark(m)) {
                std::collections::hash_map::Entry::Occupied(e) => {
                    // the same page supports another fact as well
                    if let Some(a) = e.get().and_then(|i| out.get_mut(i)) {
                        if !about.is_empty() && !a.about.iter().any(|x| x == about) {
                            a.about.push(about.to_string());
                        }
                    }
                }
                std::collections::hash_map::Entry::Vacant(e) => {
                    e.insert(Some(out.len()));
                    let title = [m.caption.as_str(), title, m.name.as_str()].into_iter().find(|t| !t.trim().is_empty()).unwrap_or("").to_string();
                    out.push(Also { from, media: m.clone(), kind: media_kind(m), title, about: if about.is_empty() { Vec::new() } else { vec![about.to_string()] } });
                }
            }
        };
        let mut cites = |from: Kept, what: &str, v: &[Source]| {
            for c in v {
                let title = c.sid.and_then(|s| self.sources.get(&s)).map(|s| s.title.as_str()).filter(|t| !t.is_empty()).unwrap_or(&c.text);
                c.media.iter().for_each(|m| add(from.clone(), m, title, if c.about.is_empty() { what } else { &c.about }));
            }
        };
        cites(Kept::Source, "", &p.sources);
        p.fx.iter().for_each(|(k, e)| cites(Kept::Fact, k, &e.cites));
        p.events.iter().for_each(|e| cites(Kept::Fact, &e.kind, &e.cites));
        p.alt_names.iter().for_each(|a| cites(Kept::Fact, "Other name", &a.cites));
        let fams: Vec<&Family> = self.fams_of(id).iter().filter_map(|f| self.fams.get(f)).collect();
        for f in &fams {
            cites(Kept::Fact, "Family", &f.cites);
            cites(Kept::Fact, "Marriage", &f.mx.cites);
            f.events.iter().for_each(|e| cites(Kept::Fact, &e.kind, &e.cites));
        }
        for f in &fams {
            // (under it, the other parent or spouse in that family)
            let with = [f.h, f.w].into_iter().flatten().find(|x| *x != id).and_then(|x| self.people.get(&x)).filter(|x| !x.name.is_empty()).map(styled_name).unwrap_or_else(|| "Family".into());
            f.media.iter().for_each(|m| add(Kept::Family, m, "", &with));
        }
        for r in self.research_for(id) {
            let m = Media { file: r.file.clone(), name: r.name.clone(), caption: r.title.clone(), ..Default::default() };
            if !r.file.is_empty() {
                add(Kept::Research(r.id), &m, "", "");
            }
        }
        out
    }
}

/// The filters on the Memories tab: the person filters plus notes and files nobody uses.
pub(crate) const TAB_KINDS: [(u8, &str); 8] = [(0, "All"), (1, "Photos"), (2, "Documents"), (4, "Stories"), (3, "Recordings"), (5, "Notes"), (ALBUMS, "Albums"), (6, "Not linked to anyone")];

/// Files in the media folder that nobody in the tree uses (for "Not linked to anyone"),
/// newest first. Previews, removed files and backups are not included.
pub(crate) fn unlinked_files(db: &Db) -> Vec<(String, u64)> {
    let used = media_in_use(db);
    let mut out: Vec<(String, u64, std::time::SystemTime)> = all_media_files(&media_dir()).into_iter().filter(|(n, _, _)| !used.contains(n)).collect();
    out.sort_by(|a, b| b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
    out.into_iter().map(|(n, s, _)| (n, s)).collect()
}

/// A label in a box of fixed width, lined up on the left (cut short with ... if too long), so
/// lists line up in columns.
pub(crate) fn fixed_label(ui: &mut egui::Ui, w: f32, text: impl Into<egui::WidgetText>) {
    ui.allocate_ui_with_layout(vec2(w, ui.spacing().interact_size.y), egui::Layout::left_to_right(egui::Align::Center), |ui| {
        ui.set_width(w);
        ui.add(egui::Label::new(text).truncate());
    });
}

/// A file size in words people use.
pub(crate) fn size_words(n: u64) -> String {
    if n >= 1_000_000 {
        format!("{:.1} MB", n as f64 / 1_000_000.0)
    } else if n >= 1_000 {
        format!("{} KB", n / 1_000)
    } else {
        format!("{} bytes", n)
    }
}

impl App {
    /// The Memories section of the Person page: everything kept for one person, with a
    /// filter, one Add button that takes any kind of file, and photos shown as pictures.
    /// `editing` adds captions to type into and Remove buttons.
    pub(crate) fn person_memories(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32, editing: bool, pdf_req: &mut Option<(PathBuf, String)>) {
        let Some(p) = self.db.people.get(&id) else { return };
        let media: Vec<(usize, Media, u8)> = p.media.iter().cloned().enumerate().map(|(i, m)| {
            let k = media_kind(&m);
            (i, m, k)
        }).collect();
        let tagged = self.tagged_in(id).len();
        let also = match &self.x.also {
            Some((v, who, a)) if (*v, *who) == (self.x.data_ver, id) => a.clone(),
            _ => {
                let a = std::sync::Arc::new(self.db.also_about(id));
                let own = self.db.people.values().flat_map(|o| &o.media).filter(|m| m.faces.iter().any(|f| f.who == id)).chain(media.iter().map(|x| &x.1));
                let marks = own.chain(a.iter().map(|x| &x.media)).map(|m| crate::albums::mark(m).to_string()).collect();
                self.x.in_albums = self.db.albums_with(&marks);
                a
            }
        };
        self.x.also = Some((self.x.data_ver, id, also.clone()));
        let fits = |a: &Also, k: u8| match k {
            0 => true,
            FROM_SOURCES => matches!(a.from, Kept::Source | Kept::Fact),
            FROM_RESEARCH => matches!(a.from, Kept::Research(_)),
            k => a.kind == k,
        };
        let count = |k: u8| if k == 0 { media.len() } else { media.iter().filter(|x| x.2 == k).count() } + also.iter().filter(|a| fits(a, k)).count();
        let mut kind = self.settings.pmem_kind;
        if kind != 0 && count(kind) == 0 && !(kind == 1 && tagged > 0) {
            kind = 0;
        }
        ui.horizontal_wrapped(|ui| {
            for (k, l) in PERSON_KINDS {
                let n = count(k);
                if k != 0 && n == 0 && !(k == 1 && tagged > 0) {
                    continue;
                }
                if ui.selectable_label(kind == k, format!("{} ({})", crate::i18n::trv(l), n)).clicked() {
                    self.settings.pmem_kind = k;
                    save_settings(&self.settings);
                }
            }
            ui.separator();
            if !media.is_empty() && !self.x.gal_pick && ui.button(crate::i18n::tr("Choose several...")).on_hover_text(crate::i18n::tr("Tick several memories to remove them together")).clicked() {
                self.x.gal_pick = true;
                self.x.gal_sel.clear();
            }
            ui.menu_button(RichText::new(crate::i18n::tr("+ Add")).strong(), |ui| {
                if ui.button(crate::i18n::tr("Photos, documents or recordings...")).on_hover_text(crate::i18n::tr("Any file: photos, PDFs, letters, certificates, sound or video")).clicked() {
                    *act = Some(Action::AttachFiles);
                    ui.close_menu();
                }
                if ui.button(crate::i18n::tr("Write a story...")).clicked() {
                    self.x.story = crate::winframe::some("story", StoryEdit { who: id, idx: None, title: String::new(), text: String::new() });
                    ui.close_menu();
                }
                if self.rec.is_none() && ui.button(crate::i18n::tr("Record a spoken story")).clicked() {
                    *act = Some(Action::StartRec);
                    ui.close_menu();
                }
            });
            if let Some(r) = &self.rec {
                let secs = r.started.elapsed().as_secs();
                if ui.button(crate::i18n::trf("Stop recording ({}:{:02})", &["Stop recording (", ":", ")"], &[(secs / 60).to_string(), format!("{:02}", secs % 60)])).clicked() {
                    *act = Some(Action::StopRec);
                }
                let level = (r.peak.swap(0, Ordering::Relaxed) as f32 / 32768.0).sqrt().clamp(0.0, 1.0);
                ui.add(egui::ProgressBar::new(level).desired_width(120.0).text("mic level"));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
            }
            if editing {
                // their own folder, once the media folder is sorted by person
                let own = self.db.people.get(&id).map(|p| media_dir().join(person_folder_name(id, p))).filter(|d| self.db.media_folders && d.is_dir());
                let target = own.unwrap_or_else(media_dir);
                if ui.button(if self.db.media_folders { crate::i18n::tr("Open their folder") } else { crate::i18n::tr("Open media folder") }).on_hover_text(format!("{}", target.display())).clicked() {
                    open_path(&target);
                }
                if self.rec.is_none() {
                    let cur = if self.settings.mic.is_empty() { "Microphone: system default".to_string() } else { format!("Microphone: {}", self.settings.mic) };
                    egui::ComboBox::from_id_salt("mic").selected_text(cur).show_ui(ui, |ui| {
                        if ui.selectable_label(self.settings.mic.is_empty(), crate::i18n::tr("System default")).clicked() {
                            self.settings.mic.clear();
                            save_settings(&self.settings);
                        }
                        for n in input_device_names() {
                            if ui.selectable_label(self.settings.mic == n, n.as_str()).clicked() {
                                self.settings.mic = n.clone();
                                save_settings(&self.settings);
                            }
                        }
                    });
                }
            }
        });
        if media.is_empty() && tagged == 0 && also.is_empty() {
            ui.label(RichText::new(crate::i18n::tr("Nothing here yet. Use + Add for photos, documents, stories and recordings.")).italics().weak());
            return;
        }
        if !self.x.in_albums.is_empty() {
            let mut go = None;
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(crate::i18n::tr("In albums:")).small().weak());
                for (a, title) in &self.x.in_albums {
                    if ui.link(RichText::new(title).small()).clicked() {
                        go = Some(*a);
                    }
                }
            });
            if let Some(a) = go {
                self.album_go(a);
            }
        }
        let photos = self.db.people.get(&id).map(|p| crate::slideshow::slides_from(&p.media)).unwrap_or_default();
        if photos.len() > 1 && ui.small_button(crate::i18n::tr("Slideshow")).on_hover_text(crate::i18n::tr("Shows this person's photos one at a time over the whole window")).clicked() {
            self.start_slideshow(photos, 0);
        }
        // the same cards as the Memories tab, each with a remove button
        let _ = pdf_req;
        let mut items = self.person_memory_items(id, kind);
        // then what is kept about them elsewhere, each marked with where it is
        let name = self.db.people.get(&id).map(styled_name).unwrap_or_default();
        items.extend(also.iter().enumerate().filter(|(_, a)| fits(a, kind)).map(|(i, a)| (id, ALSO + i, a.kind, a.title.clone(), name.clone())));
        self.memory_cards(ui, act, &items, false);
        if editing {
            ui.label(RichText::new(crate::i18n::tr("Photos, documents and recordings are kept on this computer only, in the media folder.")).small().weak());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::research::ResearchItem;

    #[test]
    fn everything_kept_about_a_person_is_found_once() {
        let pic = |f: &str| Media { file: f.into(), ..Default::default() };
        let cite = |f: &str| Source { text: "1881 census".into(), media: vec![pic(f)], ..Default::default() };
        let mut db = Db::default();
        let mut p = Person { name: "Ann".into(), media: vec![pic("own.jpg")], sources: vec![cite("page.jpg"), cite("own.jpg")], ..Default::default() };
        // one page for two facts, and a picture that is only an address
        p.events.push(Event { kind: "Residence".into(), cites: vec![cite("page.jpg"), Source { media: vec![Media { path: "https://a.b/c.jpg".into(), form: "jpg".into(), ..Default::default() }, Media { path: "C:\\gone.jpg".into(), ..Default::default() }], ..Default::default() }], ..Default::default() });
        db.people.insert(1, p);
        db.people.insert(2, Person { name: "Bob".into(), sources: vec![cite("his.jpg")], ..Default::default() });
        db.fams.insert(1, Family { h: Some(2), w: Some(1), media: vec![pic("wedding.jpg")], cites: vec![cite("licence.pdf")], ..Default::default() });
        db.research.push(ResearchItem { id: 5, file: "letter.docx".into(), title: "Letter".into(), people: vec![1], ..Default::default() });
        db.research.push(ResearchItem { id: 6, file: "other.docx".into(), people: vec![2], ..Default::default() });
        let v = db.also_about(1);
        let files: Vec<&str> = v.iter().map(|a| if a.media.file.is_empty() { a.media.path.as_str() } else { a.media.file.as_str() }).collect();
        assert_eq!(files, ["page.jpg", "https://a.b/c.jpg", "licence.pdf", "wedding.jpg", "letter.docx"]);
        assert_eq!((v[0].title.as_str(), v[0].about.clone(), v[0].kind), ("1881 census", vec!["Residence".to_string()], 1));
        assert_eq!((v[3].from.clone(), v[4].from.clone(), v[4].title.as_str()), (Kept::Family, Kept::Research(5), "Letter"));
        assert_eq!((v[0].from.clone(), v[1].from.clone(), v[2].from.clone()), (Kept::Source, Kept::Fact, Kept::Fact));
        assert_eq!(v[3].about, ["Bob"]);
        assert!(db.also_about(9).is_empty());
        // a family's photo can be taken out, by either of them
        assert_eq!((db.remove_family_media(2, "wedding.jpg"), db.remove_family_media(2, "wedding.jpg")), (1, 0));
        assert_eq!(db.also_about(1).len(), 4);
    }
}
