//! The top of the Person page: photo, name, years and ID.

use super::*;

impl App {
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
                    crate::views::speak(&resp, if has { crate::i18n::tr("Change picture") } else { crate::i18n::tr("+ Add a picture") });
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
                        let mut sub = crate::i18n::trv(sex).to_string();
                        if !l.is_empty() {
                            sub = format!("{}   |   {}", l, sub);
                        }
                        if p.living {
                            sub = format!("{}   |   {}", sub, crate::i18n::tr("Living"));
                        }
                        ui.label(RichText::new(sub).size(16.0));
                        // when and where they were born and died, under the years
                        let born = (show_date(&p.bd), p.bp.trim().to_string());
                        let died = (show_date(&p.dd), p.dp.trim().to_string());
                        if [&born, &died].iter().any(|(d, pl)| !d.trim().is_empty() || !pl.is_empty()) {
                            egui::Grid::new(("hdr-vitals", id)).num_columns(2).spacing([10.0, 2.0]).show(ui, |ui| {
                                for (word, (d, pl)) in [(crate::i18n::tr("Born"), &born), (crate::i18n::tr("Died"), &died)] {
                                    if d.trim().is_empty() && pl.is_empty() {
                                        continue;
                                    }
                                    ui.label(RichText::new(word).size(15.0).weak());
                                    let both = match (d.trim().is_empty(), pl.is_empty()) {
                                        (false, false) => format!("{}  ·  {}", d.trim(), pl),
                                        (false, true) => d.trim().to_string(),
                                        _ => pl.clone(),
                                    };
                                    ui.label(RichText::new(both).size(15.0));
                                    ui.end_row();
                                }
                            });
                        }
                        if !p.nick.trim().is_empty() {
                            ui.label(RichText::new(crate::i18n::trf("Known as \"{}\"", &["Known as \"", "\""], &[(p.nick.trim()).to_string()])).size(15.0).italics());
                        }
                        let forms: Vec<String> = NAME_FORMS.iter().map(|f| name_form(&p, f.0)).filter(|(v, _)| !v.trim().is_empty()).map(|(v, t)| if t.trim().is_empty() { v } else { format!("{v} ({t})") }).collect();
                        if !forms.is_empty() {
                            ui.label(RichText::new(forms.join("  ·  ")).size(15.0));
                        }
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(crate::i18n::trf("Person ID #{}", &["Person ID #", ""], &[(id).to_string()])).small().weak());
                            if let Some(old) = old_id(&self.db.people[&id]) {
                                ui.label(RichText::new(crate::i18n::trf("(Old ID #{})", &["(Old ID #", ")"], std::slice::from_ref(&(old)))).small().weak()).on_hover_text(crate::i18n::tr("This person's number before the tree was renumbered (Tools > Renumber people)"));
                            }
                            if ui.small_button(crate::i18n::tr("+ Sticky note")).on_hover_text(crate::i18n::tr("Sticks a note on this person. It shows here, on their cards in the charts and on the Home tab.")).clicked() {
                                self.sticky_new(Some(id));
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
}
