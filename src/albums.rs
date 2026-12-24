//! Albums: named collections such as "Reunion 1985" that hold photos, documents and recordings from
//! any number of people, or from nobody in particular, in an order of your own. An album points to
//! the files the tree already keeps, so putting something in one never makes a second copy of it.

use super::*;

#[derive(Serialize, Deserialize, Clone, Default)]
#[serde(default)]
pub(crate) struct Album {
    pub(crate) id: u32,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) title: String,
    /// What it is about, in the user's own words.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) about: String,
    /// In the order shown. Only the file (or web address), its name and its caption are used.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub(crate) items: Vec<Media>,
    /// The picture on the front, when one was chosen: its file or address.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) cover: String,
}

/// What tells one kept thing from another: its file, or the web address of one stored online.
pub(crate) fn mark(m: &Media) -> &str {
    if m.file.is_empty() { &m.path } else { &m.file }
}

/// What to call it under its picture.
fn called(m: &Media) -> &str {
    [m.caption.as_str(), m.name.as_str()].into_iter().find(|t| !t.trim().is_empty()).unwrap_or_else(|| m.path.rsplit('/').next().unwrap_or(""))
}

/// Where a file is among people's memories, and the people it shows.
#[derive(Default, Clone)]
pub(crate) struct Place {
    at: Option<(u32, usize)>,
    people: Vec<u32>,
    caption: String,
}

impl Db {
    pub(crate) fn album(&self, id: u32) -> Option<&Album> {
        self.albums.iter().find(|a| a.id == id)
    }

    fn album_mut(&mut self, id: u32) -> Option<&mut Album> {
        self.albums.iter_mut().find(|a| a.id == id)
    }

    pub(crate) fn album_new(&mut self, title: &str) -> u32 {
        let id = self.albums.iter().map(|a| a.id).max().unwrap_or(0) + 1;
        self.albums.push(Album { id, title: title.trim().to_string(), ..Default::default() });
        id
    }

    /// Put these in an album, leaving out what is in it already. Returns how many went in.
    pub(crate) fn album_add(&mut self, id: u32, what: &[Media]) -> usize {
        let Some(a) = self.album_mut(id) else { return 0 };
        let before = a.items.len();
        for m in what {
            if !mark(m).is_empty() && !a.items.iter().any(|x| mark(x) == mark(m)) {
                // (previews, face tags and the like stay with the person they belong to)
                a.items.push(Media { file: m.file.clone(), path: if m.file.is_empty() { m.path.clone() } else { String::new() }, name: m.name.clone(), caption: m.caption.clone(), form: m.form.clone(), ..Default::default() });
            }
        }
        a.items.len() - before
    }

    /// The albums that hold any of these files.
    pub(crate) fn albums_with(&self, marks: &HashSet<String>) -> Vec<(u32, String)> {
        self.albums.iter().filter(|a| a.items.iter().any(|m| marks.contains(mark(m)))).map(|a| (a.id, a.title.clone())).collect()
    }

    /// Where each file in an album is kept among people's memories.
    fn places(&self) -> HashMap<String, Place> {
        let wanted: HashSet<&str> = self.albums.iter().flat_map(|a| &a.items).map(mark).collect();
        let mut out: HashMap<String, Place> = HashMap::new();
        for (id, p) in &self.people {
            for (i, m) in p.media.iter().enumerate().filter(|(_, m)| wanted.contains(mark(m))) {
                let e = out.entry(mark(m).to_string()).or_default();
                e.at.get_or_insert((*id, i));
                if e.caption.is_empty() {
                    e.caption = m.caption.clone();
                }
                for who in std::iter::once(*id).chain(m.faces.iter().map(|f| f.who)) {
                    if !e.people.contains(&who) && self.people.contains_key(&who) {
                        e.people.push(who);
                    }
                }
            }
        }
        out
    }

    /// The same file, if the tree keeps it already (for a person or in an album).
    fn kept_copy(&self, p: &Path) -> Option<Media> {
        let name = p.file_name()?.to_string_lossy().to_string();
        let size = std::fs::metadata(p).ok()?.len();
        self.people.values().flat_map(|x| &x.media).chain(self.albums.iter().flat_map(|a| &a.items)).filter(|m| m.name == name && !m.file.is_empty()).find(|m| {
            let kept = mfile(&m.file);
            std::fs::metadata(&kept).is_ok_and(|x| x.is_file() && x.len() == size) && matches!((std::fs::read(&kept), std::fs::read(p)), (Ok(a), Ok(b)) if a == b)
        }).cloned()
    }
}

/// For a copy of the tree made for others: only what the people left in it have themselves.
pub(crate) fn only_shared(d: &mut Db) {
    let mut all = std::mem::take(&mut d.albums);
    if all.is_empty() {
        return;
    }
    let mut used = media_in_use(d);
    used.extend(d.people.values().flat_map(|p| &p.media).filter(|m| m.file.is_empty()).map(|m| m.path.clone()));
    for a in all.iter_mut() {
        a.items.retain(|m| used.contains(mark(m)));
    }
    all.retain(|a| !a.items.is_empty());
    d.albums = all;
}

/// Move an item to another place in the row, the others closing up.
fn shift(v: &mut Vec<Media>, from: usize, to: usize) {
    if from < v.len() && from != to {
        let m = v.remove(from);
        v.insert(to.min(v.len()), m);
    }
}

/// The picture on a card, or a sign for what has none.
fn face(ui: &egui::Ui, room: Rect, m: &Media) {
    if !m.file.is_empty() && crate::docview::thumb(ui, room, &m.file) {
        return;
    }
    let tr = crate::i18n::tr;
    let k = media_kind(m);
    let sign = if m.file.is_empty() { tr("Open online").to_string() } else if k == 3 { "\u{266A}".to_string() } else { ext_of(&m.file).to_uppercase() };
    let size = if k == 3 { room.height() * 0.28 } else { (room.height() * 0.14).clamp(9.0, 16.0) };
    ui.painter().with_clip_rect(room).text(room.center(), Align2::CENTER_CENTER, sign, FontId::proportional(size), ui.visuals().hyperlink_color);
}

impl App {
    /// The Memories tab's Albums: all of them, or the one that is open.
    pub(crate) fn albums_view(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        match self.x.album.filter(|i| self.db.album(*i).is_some()) {
            Some(id) => self.album_page(ui, act, id),
            None => self.album_shelf(ui),
        }
    }

    /// Open an album on the Memories tab.
    pub(crate) fn album_go(&mut self, id: u32) {
        self.view = View::Memories;
        self.settings.mem_kind = crate::memories::ALBUMS;
        self.x.album = Some(id);
        self.x.gal_pick = false;
        self.x.gal_sel.clear();
    }

    /// Card width and how many fit, by the Memories tab's Size.
    fn album_grid(&self, ui: &egui::Ui) -> (f32, usize) {
        let gap = 12.0;
        let avail = (ui.available_width() - 4.0 - ui.spacing().scroll.bar_width).max(130.0);
        let (want, most) = match self.settings.mem_tile {
            0 => (125.0, 190.0),
            2 => (250.0, 380.0),
            _ => (170.0, 260.0),
        };
        let cols = (((avail + gap) / (want + gap)).floor() as usize).max(1);
        (((avail - gap * (cols as f32 - 1.0)) / cols as f32).clamp(110.0, most), cols)
    }

    fn size_choice(&mut self, ui: &mut egui::Ui) {
        let tr = crate::i18n::tr;
        ui.label(tr("Size:"));
        for (k, l) in [(0u8, tr("Small")), (1, tr("Medium")), (2, tr("Large"))] {
            if ui.selectable_label(self.settings.mem_tile == k, l).clicked() {
                self.settings.mem_tile = k;
                save_settings(&self.settings);
            }
        }
    }

    fn album_shelf(&mut self, ui: &mut egui::Ui) {
        let tr = crate::i18n::tr;
        ui.horizontal(|ui| {
            if ui.button(RichText::new(tr("+ New album")).strong()).clicked() {
                self.x.album = Some(self.db.album_new(tr("New album")));
                self.x.album_name = true;
                self.dirty = true;
            }
            ui.separator();
            self.size_choice(ui);
        });
        ui.separator();
        if self.db.albums.is_empty() {
            ui.label(tr("An album gathers photos, documents and recordings from any number of people: a reunion, a house, a trip, a war. Make one here, then drop files on it, or choose things on the other lists and add them to it."));
            return;
        }
        let (cw, cols) = self.album_grid(ui);
        let h = (cw * 0.76).round();
        let mut go = None;
        // (in order of their names)
        let mut order: Vec<usize> = (0..self.db.albums.len()).collect();
        order.sort_by_key(|i| self.db.albums[*i].title.to_lowercase());
        let rows = order.len().div_ceil(cols);
        egui::ScrollArea::vertical().id_salt("album_shelf").auto_shrink([false, false]).show_rows(ui, h + 50.0, rows, |ui, range| {
            for r in range {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for i in order.iter().skip(r * cols).take(cols) {
                        let a = &self.db.albums[*i];
                        ui.allocate_ui(vec2(cw, h + 44.0), |ui| {
                            ui.vertical(|ui| {
                                ui.set_width(cw);
                                let (rect, resp) = ui.allocate_exact_size(vec2(cw, h), Sense::click());
                                crate::views::speak(&resp, &a.title);
                                let v = ui.visuals();
                                // (the edge of a page behind, so it reads as a pile and not one photo)
                                ui.painter().rect(rect.translate(vec2(3.0, 3.0)).intersect(ui.clip_rect()), 6.0, v.faint_bg_color, v.widgets.noninteractive.bg_stroke);
                                ui.painter().rect(rect, 6.0, if resp.hovered() { v.widgets.hovered.bg_fill } else { v.panel_fill }, v.widgets.noninteractive.bg_stroke);
                                let room = rect.shrink(6.0);
                                let cover = a.items.iter().find(|m| !a.cover.is_empty() && mark(m) == a.cover);
                                if let Some(m) = cover.or(if a.items.len() < 4 { a.items.first() } else { None }) {
                                    face(ui, room, m);
                                } else {
                                    let half = (room.size() - vec2(6.0, 6.0)) * 0.5;
                                    for (k, m) in a.items.iter().take(4).enumerate() {
                                        let at = room.min + vec2((k % 2) as f32 * (half.x + 6.0), (k / 2) as f32 * (half.y + 6.0));
                                        face(ui, Rect::from_min_size(at, half), m);
                                    }
                                }
                                if resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(if a.about.is_empty() { a.title.as_str() } else { a.about.as_str() }).clicked() {
                                    go = Some(a.id);
                                }
                                ui.add(egui::Label::new(RichText::new(a.title.as_str()).strong()).truncate());
                                ui.label(RichText::new(crate::i18n::trf("{} item(s)", &["", " item(s)"], &[a.items.len().to_string()])).small().weak());
                            });
                        });
                    }
                });
            }
        });
        if go.is_some() {
            self.x.album = go;
        }
    }

    fn album_page(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32) {
        let tr = crate::i18n::tr;
        if self.x.album_places.as_ref().map(|p| p.0) != Some(self.x.data_ver) {
            self.x.album_places = Some((self.x.data_ver, std::sync::Arc::new(self.db.places())));
        }
        let places = self.x.album_places.as_ref().map(|p| p.1.clone()).unwrap_or_default();
        let n = self.db.album(id).map_or(0, |a| a.items.len());
        let (mut add, mut delete, mut changed) = (false, false, false);
        ui.horizontal(|ui| {
            if ui.button(format!("< {}", tr("All albums"))).clicked() {
                self.x.album = None;
            }
            ui.separator();
            if let Some(a) = self.db.album_mut(id) {
                let r = ui.add(egui::TextEdit::singleline(&mut a.title).hint_text(tr("Name of the album")).font(FontId::proportional(18.0)).desired_width(320.0));
                if std::mem::take(&mut self.x.album_name) {
                    r.request_focus();
                    // the stand-in name is picked out, so typing replaces it
                    if let Some(mut s) = egui::TextEdit::load_state(ui.ctx(), r.id) {
                        s.cursor.set_char_range(Some(egui::text::CCursorRange::two(egui::text::CCursor::new(0), egui::text::CCursor::new(a.title.chars().count()))));
                        s.store(ui.ctx(), r.id);
                    }
                }
                changed |= r.changed();
            }
            ui.label(RichText::new(crate::i18n::trf("{} item(s)", &["", " item(s)"], &[n.to_string()])).small().weak());
            ui.separator();
            add = ui.button(RichText::new(tr("+ Add files...")).strong()).clicked();
            if ui.add_enabled(n > 0, egui::Button::new(tr("Slideshow"))).on_hover_text(tr("Shows the album's photos one at a time over the whole window")).clicked() {
                let items = self.db.album(id).map(|a| a.items.clone()).unwrap_or_default();
                self.start_slideshow(crate::slideshow::slides_from(&items), 0);
            }
            delete = ui.button(tr("Delete album...")).clicked();
            ui.separator();
            self.size_choice(ui);
        });
        if let Some(a) = self.db.album_mut(id) {
            changed |= ui.add(egui::TextEdit::multiline(&mut a.about).hint_text(tr("What this album is about: the place, the day, who was there...")).desired_rows(1).desired_width(f32::INFINITY)).changed();
        }
        self.dirty |= changed;
        ui.separator();
        if add {
            self.album_pick(id);
        }
        if delete {
            self.x.album_confirm = true;
        }
        if n == 0 {
            ui.label(tr("Nothing in this album yet. Drop files here, use + Add files, or press + on any card in Memories."));
        }
        let (cw, cols) = self.album_grid(ui);
        let h = (cw * 0.76).round();
        let sel = self.sel.filter(|s| self.db.people.contains_key(s));
        let items = self.db.album(id).map(|a| a.items.clone()).unwrap_or_default();
        let cover = self.db.album(id).map(|a| a.cover.clone()).unwrap_or_default();
        // what a click on a card asked for, done once the cards are drawn
        enum Do {
            Open(usize),
            Out(usize),
            Cover(usize),
            Move(usize, usize),
            Give(usize, u32),
        }
        let mut todo: Option<Do> = None;
        let drag = self.x.album_drag;
        let let_go = ui.input(|i| i.pointer.any_released());
        egui::ScrollArea::vertical().id_salt(("album", id)).auto_shrink([false, false]).show_rows(ui, h + 52.0, items.len().div_ceil(cols), |ui, range| {
            for r in range {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for (i, m) in items.iter().enumerate().skip(r * cols).take(cols) {
                        ui.push_id(i, |ui| {
                            ui.allocate_ui(vec2(cw, h + 46.0), |ui| {
                                ui.vertical(|ui| {
                                    ui.set_width(cw);
                                    let place = places.get(mark(m));
                                    let title = place.map(|p| p.caption.as_str()).filter(|c| !c.is_empty()).unwrap_or_else(|| called(m));
                                    let (rect, resp) = ui.allocate_exact_size(vec2(cw, h), Sense::click_and_drag());
                                    let v = ui.visuals().clone();
                                    ui.painter().rect(rect, 6.0, if resp.hovered() { v.widgets.hovered.bg_fill } else { v.faint_bg_color }, v.widgets.noninteractive.bg_stroke);
                                    face(ui, rect.shrink(6.0), m);
                                    if drag == Some(i) {
                                        ui.painter().rect_filled(rect, 6.0, v.panel_fill.gamma_multiply(0.6));
                                    }
                                    if resp.drag_started() {
                                        self.x.album_drag = Some(i);
                                    }
                                    if let Some(from) = drag.filter(|d| *d != i && ui.rect_contains_pointer(rect)) {
                                        // where it would land
                                        let x = if from < i { rect.right() + 6.0 } else { rect.left() - 6.0 };
                                        ui.painter().vline(x, rect.y_range(), Stroke::new(3.0_f32, v.hyperlink_color));
                                        if let_go {
                                            todo = Some(Do::Move(from, i));
                                        }
                                    }
                                    if drag.is_none() && ui.rect_contains_pointer(rect) && cross(ui, rect, ui.id().with("out"), tr("Take this out of the album")) {
                                        todo = Some(Do::Out(i));
                                    } else if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                                        todo = Some(Do::Open(i));
                                    }
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 4.0;
                                        ui.allocate_ui(vec2(cw - 30.0, 18.0), |ui| ui.add(egui::Label::new(RichText::new(title).small()).truncate()).on_hover_text(title));
                                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                            ui.menu_button("...", |ui| {
                                                let mut say = |ui: &mut egui::Ui, on: bool, l: String, d: Do| {
                                                    if ui.add_enabled(on, egui::Button::new(l)).clicked() {
                                                        todo = Some(d);
                                                        ui.close_menu();
                                                    }
                                                };
                                                say(ui, mark(m) != cover, tr("Use on the front of the album").to_string(), Do::Cover(i));
                                                say(ui, i > 0, tr("Move to the start").to_string(), Do::Move(i, 0));
                                                say(ui, i + 1 < items.len(), tr("Move to the end").to_string(), Do::Move(i, items.len()));
                                                if let Some(s) = sel.filter(|s| !self.db.people[s].media.iter().any(|x| mark(x) == mark(m))) {
                                                    say(ui, true, crate::i18n::trf("Also add to {}", &["Also add to ", ""], &[self.db.label(s)]), Do::Give(i, s));
                                                }
                                                if let Some(at) = place.and_then(|p| p.at).filter(|_| media_kind(m) == 1 && !m.file.is_empty()) {
                                                    if ui.button(tr("Tag the people in it...")).clicked() {
                                                        self.viewing = crate::winframe::some("viewer", at);
                                                        ui.close_menu();
                                                    }
                                                }
                                                say(ui, true, tr("Take this out of the album").to_string(), Do::Out(i));
                                            });
                                        });
                                    });
                                    // who it shows
                                    if let Some(p) = place {
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 4.0;
                                            for (k, who) in p.people.iter().take(2).enumerate() {
                                                let name = self.db.people.get(who).map(styled_name).unwrap_or_default();
                                                let room = ui.available_width() - if p.people.len() > k + 1 { 30.0 } else { 0.0 };
                                                if room > 24.0 && ui.scope(|ui| { ui.set_max_width(room); ui.add(egui::Label::new(RichText::new(name).small().color(v.hyperlink_color)).truncate().sense(Sense::click())) }).inner.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tr("Open their page")).clicked() {
                                                    *act = Some(Action::Open(*who));
                                                }
                                            }
                                            if p.people.len() > 2 {
                                                ui.label(RichText::new(format!("+{}", p.people.len() - 2)).small().weak());
                                            }
                                        });
                                    }
                                });
                            });
                        });
                    }
                });
            }
        });
        if let_go {
            self.x.album_drag = None;
        }
        match todo {
            Some(Do::Open(i)) => self.album_open(ui.ctx(), &items, i, &places),
            Some(Do::Out(i)) => {
                if let Some(a) = self.db.album_mut(id).filter(|a| i < a.items.len()) {
                    a.items.remove(i);
                    self.dirty = true;
                    self.status = tr("Taken out of the album. The file is still kept, and Undo (Ctrl+Z) puts it back.").to_string();
                }
            }
            Some(Do::Cover(i)) => {
                if let Some(a) = self.db.album_mut(id) {
                    a.cover = mark(&items[i]).to_string();
                    self.dirty = true;
                }
            }
            Some(Do::Move(from, to)) => {
                if let Some(a) = self.db.album_mut(id) {
                    shift(&mut a.items, from, to);
                    self.dirty = true;
                }
            }
            Some(Do::Give(i, who)) => {
                if let Some(p) = self.db.people.get_mut(&who) {
                    p.media.push(items[i].clone());
                    self.dirty = true;
                    self.status = crate::i18n::trf("Added {} to {}.", &["Added ", " to ", "."], &[called(&items[i]).to_string(), self.db.label(who)]);
                }
            }
            None => {}
        }
        if self.x.album_confirm {
            let (mut yes, mut no) = (false, false);
            let title = self.db.album(id).map(|a| a.title.clone()).unwrap_or_default();
            crate::look::window(crate::look::wtitle(tr("Delete album"))).id(egui::Id::new("album_delete")).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ui.ctx().screen_rect().center()).show(ui.ctx(), |ui| {
                ui.label(crate::i18n::trf("Delete the album \"{}\"?", &["Delete the album \"", "\"?"], &[title]));
                ui.label(RichText::new(tr("Only the album goes. Everything in it stays in your media folder and on the people it belongs to, and Undo (Ctrl+Z) brings the album back.")).small().weak());
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    yes = ui.button(RichText::new(tr("Delete")).strong()).clicked();
                    no = ui.button(tr("Cancel")).clicked();
                });
            });
            if yes {
                self.db.albums.retain(|a| a.id != id);
                self.x.album = None;
                self.dirty = true;
            }
            if yes || no {
                self.x.album_confirm = false;
            }
        }
    }

    /// Open one item; a picture opens with arrows to the album's other pictures.
    fn album_open(&mut self, ctx: &egui::Context, items: &[Media], i: usize, places: &HashMap<String, Place>) {
        let Some(m) = items.get(i) else { return };
        let title = |m: &Media| places.get(mark(m)).map(|p| p.caption.clone()).filter(|c| !c.is_empty()).unwrap_or_else(|| called(m).to_string());
        if m.file.is_empty() {
            ctx.open_url(egui::OpenUrl::new_tab(m.path.clone()));
        } else if crate::docread::is_picture(&m.file) {
            let show: Vec<(String, String)> = items.iter().filter(|x| crate::docread::is_picture(&x.file) && mfile(&x.file).is_file()).map(|x| (x.file.clone(), title(x))).collect();
            let at = show.iter().position(|x| x.0 == m.file);
            crate::docview::open(&m.file, &title(m), "");
            self.x.slides = at.map(|at| (show, at));
        } else {
            crate::docview::open(&m.file, &title(m), "");
        }
    }

    /// The album open on the Memories tab, when it is what is being looked at.
    pub(crate) fn album_shown(&self) -> Option<u32> {
        let on = self.view == View::Memories && self.settings.mem_kind == crate::memories::ALBUMS;
        self.x.album.filter(|a| on && self.db.album(*a).is_some())
    }

    /// Choose files for an album.
    pub(crate) fn album_pick(&mut self, id: u32) {
        let Some(v) = rfd::FileDialog::new().set_title(crate::i18n::tr("Choose photos, documents or recordings for this album")).set_directory(start_dir()).pick_files() else { return };
        if let Some(p) = v.first() {
            remember_dir(p);
        }
        self.album_paths(id, v);
    }

    /// Copy these files in and put them in an album; a folder brings in the files inside it. A file
    /// the tree has already is used as it is.
    pub(crate) fn album_paths(&mut self, id: u32, from: Vec<PathBuf>) {
        let (paths, more) = crate::research::files_in(from, is_media_name);
        let (mut new, mut left) = (Vec::new(), Vec::new());
        for p in paths {
            let name = p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            match self.db.kept_copy(&p).or_else(|| import_one(&p, &name).map(|(file, name)| Media { file, name, ..Default::default() })) {
                Some(m) => new.push(m),
                None => left.push(name),
            }
        }
        self.album_put(id, &new);
        if !left.is_empty() {
            self.status = format!("{} {}", self.status, crate::i18n::trf("These could not be kept: {}", &["These could not be kept: ", ""], &[left.join(", ")]));
        }
        if more {
            self.status = format!("{} {}", self.status, crate::i18n::trf("Only the first {} files were taken.", &["Only the first ", " files were taken."], &[crate::research::MOST_AT_ONCE.to_string()]));
        }
    }

    fn album_put(&mut self, id: u32, what: &[Media]) {
        let n = self.db.album_add(id, what);
        let title = self.db.album(id).map(|a| a.title.clone()).unwrap_or_default();
        self.status = crate::i18n::trf("Added {} to the album \"{}\".", &["Added ", " to the album \"", "\"."], &[n.to_string(), title]);
        if what.len() > n {
            self.status = format!("{} {}", self.status, crate::i18n::trf("{} already here.", &["", " already here."], &[(what.len() - n).to_string()]));
        }
        if n > 0 {
            self.dirty = true;
            self.x.album_places = None;
            self.x.also = None;
        }
    }

    /// "Add to an album": asked from a card's + or for the things chosen in Memories.
    pub(crate) fn album_ask(&mut self, ctx: &egui::Context) {
        let Some(what) = self.x.album_add.clone() else { return };
        let tr = crate::i18n::tr;
        let (mut open, mut to, mut make) = (true, None, false);
        crate::look::window(crate::look::wtitle(tr("Add to an album"))).id(egui::Id::new("album_add")).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
            ui.label(match what.as_slice() {
                [m] => called(m).to_string(),
                v => crate::i18n::trf("{} item(s)", &["", " item(s)"], &[v.len().to_string()]),
            });
            ui.add_space(4.0);
            let mut order: Vec<&Album> = self.db.albums.iter().collect();
            order.sort_by_key(|a| a.title.to_lowercase());
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for a in order {
                    let all = what.iter().all(|m| a.items.iter().any(|x| mark(x) == mark(m)));
                    let words = format!("{} ({})", a.title, a.items.len());
                    if ui.add_enabled(!all, egui::Button::new(words).min_size(vec2(360.0, 0.0))).on_disabled_hover_text(tr("Already in this album")).clicked() {
                        to = Some(a.id);
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut self.x.album_title).hint_text(tr("New album, for example \"Reunion 1985\"")).desired_width(300.0));
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                let ok = !self.x.album_title.trim().is_empty();
                make = (ui.add_enabled(ok, egui::Button::new(tr("Make it"))).clicked() || enter) && ok;
            });
        });
        if make {
            to = Some(self.db.album_new(&std::mem::take(&mut self.x.album_title)));
        }
        if let Some(id) = to {
            self.album_put(id, &what);
            self.x.gal_pick = false;
            self.x.gal_sel.clear();
        }
        if to.is_some() || !open {
            self.x.album_add = None;
            self.x.album_title.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pic(f: &str) -> Media {
        Media { file: f.into(), name: f.into(), ..Default::default() }
    }

    #[test]
    fn albums_hold_things_from_many_people_once() {
        let mut db = Db::default();
        db.people.insert(1, Person { name: "Ann".into(), media: vec![pic("a.jpg"), Media { caption: "At the lake".into(), faces: vec![Face { who: 2, r: [0.0; 4] }], ..pic("b.jpg") }], ..Default::default() });
        db.people.insert(2, Person { name: "Bob".into(), media: vec![pic("c.pdf")], ..Default::default() });
        let id = db.album_new(" Reunion 1985 ");
        let link = Media { path: "https://a.b/c.jpg".into(), ..Default::default() };
        let what: Vec<Media> = db.people.values().flat_map(|p| p.media.clone()).chain([link, pic("nobody.jpg"), Media::default()]).collect();
        assert_eq!((db.album_add(id, &what), db.album_add(id, &what)), (5, 0));
        let a = db.album(id).unwrap();
        assert_eq!(a.title, "Reunion 1985");
        assert!(a.items.iter().all(|m| m.faces.is_empty()));
        // its files count as used, so clearing up never takes them
        assert!(media_in_use(&db).contains("nobody.jpg"));
        let p = db.places();
        assert_eq!((p["b.jpg"].at, p["b.jpg"].people.clone(), p["b.jpg"].caption.as_str()), (Some((1, 1)), vec![1, 2], "At the lake"));
        assert_eq!(db.albums_with(&["c.pdf".to_string()].into()), [(id, "Reunion 1985".to_string())]);
        // saved and read back
        let back: Db = serde_json::from_str(&serde_json::to_string(&db).unwrap()).unwrap();
        assert_eq!(back.album(id).unwrap().items.len(), 5);
        // taken off the person, it stays in the album
        db.people.get_mut(&1).unwrap().media.clear();
        assert!(media_in_use(&db).contains("a.jpg"));
        assert_ne!(db.album_new("Another"), id);
    }

    #[test]
    fn a_copy_for_others_holds_nothing_of_people_left_out() {
        let mut db = Db::default();
        db.people.insert(1, Person { name: "Ann".into(), media: vec![pic("a.jpg")], ..Default::default() });
        db.people.insert(2, Person { name: "Bob".into(), living: true, media: vec![pic("b.jpg")], ..Default::default() });
        let id = db.album_new("Both");
        db.album_add(id, &[pic("a.jpg"), pic("b.jpg"), pic("nobody.jpg")]);
        let other = db.album_new("Bob only");
        db.album_add(other, &[pic("b.jpg")]);
        for d in [db.sanitized(), crate::groups::keep_only(&db, &[1].into())] {
            assert_eq!(d.albums.len(), 1);
            assert_eq!(d.albums[0].items.iter().map(mark).collect::<Vec<_>>(), ["a.jpg"]);
        }
    }

    #[test]
    fn items_move() {
        let names = |v: &[Media]| v.iter().map(|m| m.file.clone()).collect::<String>();
        let mut v: Vec<Media> = ["a", "b", "c", "d"].map(pic).into();
        shift(&mut v, 0, 2);
        assert_eq!(names(&v), "bcad");
        shift(&mut v, 3, 0);
        assert_eq!(names(&v), "dbca");
        shift(&mut v, 1, 9);
        assert_eq!(names(&v), "dcab");
        shift(&mut v, 9, 0);
        assert_eq!(names(&v), "dcab");
    }
}
