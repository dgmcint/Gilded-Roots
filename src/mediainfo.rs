//! The window that comes up when photos, documents or recordings are added to someone: for each
//! file, what kind of thing it is, a title, who is in it, what it is about, and when and where.
//! Everything is optional; Skip leaves a file as it came. Opened again from a photo's Details.

use super::*;
use crate::i18n::{tr, trf, trv};

/// The kinds of thing a file can be, shown through `trv`.
pub(crate) const KINDS: [&str; 10] = ["Photo", "Document", "Certificate", "Letter", "Newspaper clipping", "Record page", "Map", "Recording", "Video", "Other"];

/// What a file most likely is, from its name.
pub(crate) fn guess_kind(file: &str) -> &'static str {
    let ext = file.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if is_image(file) {
        "Photo"
    } else if is_audio(file) {
        "Recording"
    } else if matches!(ext.as_str(), "mp4" | "mov" | "m4v" | "avi" | "mkv" | "webm") {
        "Video"
    } else {
        "Document"
    }
}

pub(crate) struct MediaInfo {
    /// Whose files they are.
    owner: u32,
    /// Which of the owner's files, by place in their list.
    items: Vec<usize>,
    at: usize,
    /// The name being typed to add someone who is in it.
    find: String,
}

impl MediaInfo {
    pub(crate) fn new(owner: u32, items: Vec<usize>) -> Self {
        MediaInfo {
            owner,
            items,
            at: 0,
            find: String::new(),
        }
    }
}

impl App {
    pub(crate) fn media_info_window(&mut self, ctx: &egui::Context) {
        let Some(mi) = self.x.media_info.as_mut() else { return };
        let owner = mi.owner;
        // the files can be gone (Undo, or the person deleted) while the window is open
        let items: Vec<usize> = match self.db.people.get(&owner) {
            Some(p) => mi.items.iter().copied().filter(|i| *i < p.media.len()).collect(),
            None => Vec::new(),
        };
        if items.is_empty() {
            self.x.media_info = None;
            return;
        }
        mi.items = items.clone();
        mi.at = mi.at.min(items.len() - 1);
        let (at, n) = (mi.at, items.len());
        let idx = items[at];
        let mut find = std::mem::take(&mut mi.find);
        let owner_name = self.db.label(owner);
        // people to choose from: those whose names hold every word typed, or the owner's family
        let words: Vec<String> = find.to_lowercase().split_whitespace().map(|w| w.to_string()).collect();
        let already: Vec<u32> = self.db.people[&owner].media[idx].faces.iter().map(|f| f.who).collect();
        let hits: Vec<(u32, String)> = if words.is_empty() {
            let mut near = vec![owner];
            let (f, m) = self.db.parents(owner);
            near.extend(f);
            near.extend(m);
            near.extend(self.db.partners(owner));
            near.extend(self.db.children_of(owner));
            near.extend(self.db.siblings(owner));
            near.into_iter()
                .filter(|i| self.db.people.contains_key(i) && !already.contains(i))
                .take(8)
                .map(|i| (i, self.db.label(i)))
                .collect()
        } else {
            let mut v: Vec<(u32, String)> = self
                .db
                .people
                .iter()
                .filter(|(i, p)| !already.contains(i) && words.iter().all(|w| p.name.to_lowercase().contains(w.as_str())))
                .map(|(i, _)| (*i, self.db.label(*i)))
                .collect();
            v.sort_by(|a, b| a.1.cmp(&b.1));
            v.truncate(8);
            v
        };
        let names: Vec<(u32, String)> = already.iter().map(|w| (*w, self.db.label(*w))).collect();
        let mut open = true;
        let mut go: Option<usize> = None;
        let mut done = false;
        let mut same_for_rest = false;
        let mut add: Option<u32> = None;
        let mut take_off: Option<u32> = None;
        let mut changed = false;
        let title = if n > 1 {
            trf("Describe the files ({} of {})", &["Describe the files (", " of ", ")"], &[(at + 1).to_string(), n.to_string()])
        } else {
            tr("Describe this file").to_string()
        };
        crate::look::window(crate::look::wtitle(&title))
            .id(egui::Id::new("media-info"))
            .open(&mut open)
            .default_size([700.0, 470.0])
            .min_width(560.0)
            .show(ctx, |ui| {
                let Some(p) = self.db.people.get_mut(&owner) else { return };
                let m = &mut p.media[idx];
                ui.label(RichText::new(trf("Added to {}: {}", &["Added to ", ": ", ""], &[owner_name.clone(), m.name.clone()])).weak());
                ui.add_space(4.0);
                let body_h = (ui.available_height() - 44.0).max(160.0);
                egui::ScrollArea::vertical().max_height(body_h).auto_shrink([false, true]).show(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        // a look at the file
                        ui.vertical(|ui| {
                            ui.set_width(220.0);
                            if is_image(&m.file) {
                                let path = if m.mid.is_empty() || m.mid == "-" { mfile(&m.file) } else { mprev(&m.mid) };
                                ui.add(egui::Image::new(img_uri(&path)).max_size(vec2(220.0, 260.0)));
                            } else {
                                ui.add_space(30.0);
                                ui.label(RichText::new(m.name.as_str()).strong());
                            }
                            if ui.small_button(tr("Open full size")).clicked() {
                                crate::docview::open(&m.file, if m.caption.is_empty() { &m.name } else { &m.caption }, "");
                            }
                        });
                        ui.separator();
                        ui.vertical(|ui| {
                            egui::Grid::new("media-info-grid").num_columns(2).spacing([10.0, 8.0]).show(ui, |ui| {
                                ui.label(tr("What it is"));
                                let shown = if m.kind.is_empty() { trv(guess_kind(&m.file)).to_string() } else { crate::i18n::tr_dyn(&m.kind) };
                                egui::ComboBox::from_id_salt("media-kind").selected_text(shown).width(200.0).show_ui(ui, |ui| {
                                    for k in KINDS {
                                        if ui.selectable_label(m.kind == k, trv(k)).clicked() {
                                            m.kind = k.to_string();
                                            changed = true;
                                        }
                                    }
                                });
                                ui.end_row();
                                ui.label(tr("Title"));
                                changed |= ui
                                    .add(egui::TextEdit::singleline(&mut m.caption).hint_text(tr("e.g. Grandpa's first car")).desired_width(f32::INFINITY))
                                    .changed();
                                ui.end_row();
                                ui.label(tr("What it is about"));
                                changed |= ui
                                    .add(
                                        egui::TextEdit::multiline(&mut m.about)
                                            .hint_text(tr("The story behind it, what it shows, who gave it to you..."))
                                            .desired_rows(3)
                                            .desired_width(f32::INFINITY),
                                    )
                                    .changed();
                                ui.end_row();
                                ui.label(tr("Date"));
                                changed |= ui
                                    .add(egui::TextEdit::singleline(&mut m.date).hint_text(tr("e.g. 4 Jul 1952, or about 1950")).desired_width(200.0))
                                    .changed();
                                ui.end_row();
                                ui.label(tr("Place"));
                                changed |= ui
                                    .add(egui::TextEdit::singleline(&mut m.place).hint_text(tr("e.g. Twin Falls, Idaho")).desired_width(f32::INFINITY))
                                    .changed();
                                ui.end_row();
                            });
                            ui.add_space(6.0);
                            ui.label(RichText::new(if is_image(&m.file) { tr("Who is in it") } else { tr("Who it is about") }).strong());
                            {
                                ui.horizontal_wrapped(|ui| {
                                    for (w, nm) in &names {
                                        if ui.button(format!("{nm}  ×")).on_hover_text(tr("Take them off")).clicked() {
                                            take_off = Some(*w);
                                        }
                                    }
                                    if names.is_empty() {
                                        ui.label(RichText::new(tr("Nobody yet")).weak());
                                    }
                                });
                                ui.add(egui::TextEdit::singleline(&mut find).hint_text(tr("Type a name to add someone")).desired_width(240.0));
                                ui.horizontal_wrapped(|ui| {
                                    for (w, nm) in &hits {
                                        if ui.small_button(format!("+ {nm}")).clicked() {
                                            add = Some(*w);
                                        }
                                    }
                                });
                                if is_image(&m.file) {
                                    ui.label(RichText::new(tr("To mark where each face is, open the photo later and use Tag faces.")).small().weak());
                                }
                            }
                        });
                    });
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if n > 1 {
                        if ui.add_enabled(at > 0, egui::Button::new(tr("< Previous"))).clicked() {
                            go = Some(at - 1);
                        }
                        if at + 1 < n {
                            if ui.button(RichText::new(tr("Next >")).strong()).clicked() {
                                go = Some(at + 1);
                            }
                            if ui
                                .button(tr("Use these details for the rest"))
                                .on_hover_text(tr("Gives every file after this one the same kind, date, place, description and people (each keeps its own title)"))
                                .clicked()
                            {
                                same_for_rest = true;
                            }
                        } else if ui.button(RichText::new(tr("Done")).strong()).clicked() {
                            done = true;
                        }
                        if at + 1 < n && ui.button(tr("Skip the rest")).clicked() {
                            done = true;
                        }
                    } else if ui.button(RichText::new(tr("Done")).strong()).clicked() {
                        done = true;
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let mut ask = self.settings.describe_new_media;
                        if ui.checkbox(&mut ask, tr("Ask when files are added")).changed() {
                            self.settings.describe_new_media = ask;
                        }
                    });
                });
            });
        if let Some(p) = self.db.people.get_mut(&owner) {
            let m = &mut p.media[idx];
            if let Some(w) = add {
                if !m.faces.iter().any(|f| f.who == w) {
                    m.faces.push(Face { who: w, r: [0.0; 4] });
                    changed = true;
                }
                find.clear();
            }
            if let Some(w) = take_off {
                m.faces.retain(|f| f.who != w);
                changed = true;
            }
            if same_for_rest {
                let src = m.clone();
                for &j in &items[at + 1..] {
                    if let Some(t) = p.media.get_mut(j) {
                        t.kind = src.kind.clone();
                        t.date = src.date.clone();
                        t.place = src.place.clone();
                        t.about = src.about.clone();
                        for f in &src.faces {
                            if !t.faces.iter().any(|g| g.who == f.who) {
                                t.faces.push(Face { who: f.who, r: [0.0; 4] });
                            }
                        }
                    }
                }
                changed = true;
                done = true;
            }
        }
        if changed {
            self.dirty = true;
        }
        match self.x.media_info.as_mut() {
            Some(mi) if open && !done => {
                mi.find = find;
                if let Some(g) = go {
                    mi.at = g;
                    mi.find.clear();
                }
            }
            _ => {
                self.x.media_info = None;
                if n > 1 {
                    self.status = trf("Details kept for {} file(s).", &["Details kept for ", " file(s)."], &[n.to_string()]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_from_names() {
        assert_eq!(guess_kind("a/b/Grandpa.JPG"), "Photo");
        assert_eq!(guess_kind("will.pdf"), "Document");
        assert_eq!(guess_kind("story.m4a"), "Recording");
        assert_eq!(guess_kind("wedding.mov"), "Video");
    }

    #[test]
    fn the_window_works() {
        let mut db = Db::default();
        let (a, b) = (1, 2);
        db.people.insert(
            a,
            Person {
                name: "Ann Smith".into(),
                sex: "F".into(),
                ..Default::default()
            },
        );
        db.people.insert(
            b,
            Person {
                name: "Bob Smith".into(),
                sex: "M".into(),
                ..Default::default()
            },
        );
        for f in ["one.jpg", "two.jpg", "three.pdf"] {
            db.people.get_mut(&a).unwrap().media.push(Media {
                file: f.into(),
                name: f.into(),
                ..Default::default()
            });
        }
        let mut app = App::for_test(db);
        app.x.media_info = Some(MediaInfo::new(a, vec![0, 1, 2]));
        let ctx = egui::Context::default();
        let input = || egui::RawInput {
            screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1200.0, 800.0))),
            ..Default::default()
        };
        let _ = ctx.run(input(), |ctx| app.media_info_window(ctx));
        assert!(app.x.media_info.is_some());
        // fill in the first and give the rest the same details
        {
            let m = &mut app.db.people.get_mut(&a).unwrap().media[0];
            m.date = "1952".into();
            m.faces.push(Face { who: b, r: [0.0; 4] });
        }
        let mut mi = MediaInfo::new(a, vec![0, 1, 2]);
        mi.at = 0;
        app.x.media_info = Some(mi);
        let _ = ctx.run(input(), |ctx| app.media_info_window(ctx));
        // gone files are dropped, and the window closes when none are left
        app.db.people.get_mut(&a).unwrap().media.clear();
        let _ = ctx.run(input(), |ctx| app.media_info_window(ctx));
        assert!(app.x.media_info.is_none());
    }
}
