//! frame_people: part of the frame loop (see update.rs).

use super::*;

impl App {
    /// The relationship calculator: how two people are related.
    pub(crate) fn relationship_window(&mut self, ctx: &egui::Context) {
        if self.rel_open {
            let mut open = true;
            let everyone = self.sorted_kept("");
            crate::look::window_of("rel_open", crate::look::wtitle(crate::i18n::tr("Relationship finder"))).open(&mut open).resizable(false).show(ctx, |ui| {
                ui.set_min_width(380.0);
                ui.label(crate::i18n::tr("Choose two people to see how they are related."));
                let ids: Vec<u32> = everyone.iter().copied().filter(|i| self.db.people.contains_key(i)).collect();
                for (title, which) in [("Person A", 0), ("Person B", 1)] {
                    ui.label(crate::i18n::trv(title));
                    let cur = if which == 0 { &mut self.rel_a } else { &mut self.rel_b };
                    let shown = (*cur).filter(|i| self.db.people.contains_key(i)).map(|i| self.db.label(i)).unwrap_or_else(|| "Choose...".to_string());
                    egui::ComboBox::from_id_salt(("rel", which)).selected_text(shown).width(340.0).show_ui(ui, |ui| {
                        for id in &ids {
                            if ui.selectable_label(*cur == Some(*id), self.db.label(*id)).clicked() {
                                *cur = Some(*id);
                            }
                        }
                    });
                }
                if let (Some(a), Some(b)) = (self.rel_a, self.rel_b) {
                    if self.db.people.contains_key(&a) && self.db.people.contains_key(&b) {
                        ui.separator();
                        ui.label(RichText::new(self.db.relationship(a, b)).strong());
                    }
                }
            });
            self.rel_open = open;
        }
    }

    /// Choosing the home person, Quick add and Find a person.
    pub(crate) fn person_windows(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        if self.home_pick.is_some() {
            let mut open = true;
            let mut chosen: Option<u32> = None;
            let cur = self.db.home.filter(|h| self.db.people.contains_key(h)).map(|h| self.db.label(h));
            let sel = self.sel;
            let sel_label = sel.map(|i| self.db.label(i));
            let q = self.home_pick.clone().unwrap_or_default();
            let ql = q.trim().to_lowercase();
            let mut hits: Vec<(u32, String)> = Vec::new();
            if !ql.is_empty() {
                for (i, p) in &self.db.people {
                    if p.name.to_lowercase().contains(&ql) || i.to_string() == ql {
                        hits.push((*i, self.db.label(*i)));
                        if hits.len() >= 200 {
                            break;
                        }
                    }
                }
                hits.sort_by(|a, b| a.1.cmp(&b.1));
            }
            let mut q2 = q.clone();
            crate::look::window_of("home_pick", crate::look::wtitle(crate::i18n::tr("Home person"))).open(&mut open).collapsible(false).default_width(420.0).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
                ui.label(crate::i18n::tr("The Home button and the Home key always come back to this person, and the tree opens on them."));
                ui.add_space(4.0);
                ui.label(RichText::new(crate::i18n::trf("Current home person: {}", &["Current home person: ", ""], &[(cur.clone().unwrap_or_else(|| "none chosen".into())).to_string()])).strong());
                ui.add_space(6.0);
                if let (Some(i), Some(l)) = (sel, sel_label.clone()) {
                    if ui.button(crate::i18n::trf("Use the person selected now: {}", &["Use the person selected now: ", ""], std::slice::from_ref(&(l)))).clicked() {
                        chosen = Some(i);
                    }
                    ui.add_space(4.0);
                }
                ui.add(egui::TextEdit::singleline(&mut q2).hint_text(crate::i18n::tr("Type a name or ID to search")).desired_width(f32::INFINITY));
                egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                    for (i, l) in &hits {
                        if ui.selectable_label(false, l.as_str()).clicked() {
                            chosen = Some(*i);
                        }
                    }
                    if !ql.is_empty() && hits.is_empty() {
                        ui.weak(crate::i18n::tr("No one matches."));
                    }
                });
            });
            self.home_pick = Some(q2);
            if let Some(i) = chosen {
                self.db.home = Some(i);
                self.dirty = true;
                self.status = crate::i18n::trf("Home person is now {}.", &["Home person is now ", "."], &[(self.db.label(i)).to_string()]);
                self.home_pick = None;
            } else if !open {
                self.home_pick = None;
            }
        }

        if self.quick.is_some() {
            let mut save = false;
            let mut close = false;
            let mut full: Option<u32> = None;
            if let Some(q) = self.quick.as_mut() {
                crate::look::window(crate::look::wtitle(crate::i18n::tr("Quick edit"))).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
                    egui::Grid::new("quick_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                        ui.label(crate::i18n::tr("Given name(s)"));
                        ui.add(egui::TextEdit::singleline(&mut q.given).desired_width(260.0));
                        ui.end_row();
                        ui.label(crate::i18n::tr("Surname"));
                        ui.add(egui::TextEdit::singleline(&mut q.surname).desired_width(260.0));
                        ui.end_row();
                        ui.label(crate::i18n::tr("Sex"));
                        let st = match q.sex.as_str() {
                            "M" => "Male",
                            "F" => "Female",
                            _ => "Unknown",
                        };
                        egui::ComboBox::from_id_salt("qsex").selected_text(crate::i18n::trv(st)).show_ui(ui, |ui| {
                            ui.selectable_value(&mut q.sex, "M".to_string(), crate::i18n::tr("Male"));
                            ui.selectable_value(&mut q.sex, "F".to_string(), crate::i18n::tr("Female"));
                            ui.selectable_value(&mut q.sex, String::new(), crate::i18n::tr("Unknown"));
                        });
                        ui.end_row();
                        ui.label(crate::i18n::tr("Born"));
                        ditto(ui, &mut q.bd, |t| t.desired_width(260.0), &mut self.x.ditto_date);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Birthplace"));
                        ditto(ui, &mut q.bp, |t| t.desired_width(260.0), &mut self.x.ditto_place);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Died"));
                        ditto(ui, &mut q.dd, |t| t.desired_width(260.0), &mut self.x.ditto_date);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Place of death"));
                        ditto(ui, &mut q.dp, |t| t.desired_width(260.0), &mut self.x.ditto_place);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Living"));
                        ui.checkbox(&mut q.living, crate::i18n::tr("Living (kept private when printing or exporting)"));
                        ui.end_row();
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::tr("Save")).clicked() {
                            save = true;
                        }
                        if ui.button(crate::i18n::tr("Cancel")).clicked() {
                            close = true;
                        }
                        if ui.button(crate::i18n::tr("Open full page")).clicked() {
                            full = Some(q.id);
                            close = true;
                        }
                    });
                    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        close = true;
                    }
                });
            }
            if save {
                if let Some(q) = self.quick.take() {
                    self.apply_quick(&q);
                    self.dirty = true;
                    self.status = crate::i18n::tr("Saved.").to_string();
                }
            } else if close {
                self.quick = None;
            }
            if let Some(i) = full {
                self.goto(i);
                self.view = View::Person;
            }
        }

        if self.find_open {
            let mut open = true;
            let mut couple: Option<(u32, u32)> = None;
            let found = if self.x.find_mode == 0 { self.sorted_kept(&self.search.clone()) } else { Default::default() };
            crate::look::window_of("find_open", crate::look::wtitle(crate::i18n::tr("Find a person"))).open(&mut open).default_width(320.0).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.x.find_mode, 0, crate::i18n::tr("Name or place"));
                    ui.selectable_value(&mut self.x.find_mode, 1, crate::i18n::tr("ID number"));
                    ui.selectable_value(&mut self.x.find_mode, 2, crate::i18n::tr("A couple"));
                });
                ui.separator();
                match self.x.find_mode {
                    1 => {
                        let r = ui.add(egui::TextEdit::singleline(&mut self.x.find_id).hint_text(crate::i18n::tr("ID number, e.g. 12")).desired_width(f32::INFINITY));
                        if r.changed() {
                            self.x.find_id.retain(|c| c.is_ascii_alphanumeric() || c == '#' || c == '@');
                        }
                        ui.label(RichText::new(crate::i18n::tr("Also finds the old number of someone renumbered with Tools > Renumber people.")).small().weak());
                        let found = self.db.find_by_number(&self.x.find_id);
                        if found.is_empty() && !self.x.find_id.trim().is_empty() {
                            ui.weak(crate::i18n::tr("Nobody has that number."));
                        }
                        for (id, old) in found {
                            let txt = if old { format!("{}   (Old ID; now #{})", self.db.label(id), id) } else { format!("#{}  {}", id, self.db.label(id)) };
                            if ui.selectable_label(self.sel == Some(id), txt).clicked() {
                                *act = Some(Action::Select(id));
                            }
                        }
                    }
                    2 => {
                        ui.add(egui::TextEdit::singleline(&mut self.x.find_a).hint_text(crate::i18n::tr("One partner's name, e.g. John Smith")).desired_width(f32::INFINITY));
                        ui.add(egui::TextEdit::singleline(&mut self.x.find_b).hint_text(crate::i18n::tr("The other partner's name, e.g. Mary")).desired_width(f32::INFINITY));
                        ui.label(RichText::new(crate::i18n::tr("Part of a name is enough; either order works. Leave one box empty to see every spouse of the other person.")).small().weak());
                        let fams = self.db.find_couples(&self.x.find_a, &self.x.find_b);
                        if fams.is_empty() && !(self.x.find_a.trim().is_empty() && self.x.find_b.trim().is_empty()) {
                            ui.weak(crate::i18n::tr("No couple matches."));
                        }
                        egui::ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
                            for f in fams.iter().take(200) {
                                let fm = &self.db.fams[f];
                                let nm = |x: Option<u32>| x.and_then(|i| self.db.people.get(&i)).map(display_name).unwrap_or_else(|| "(not recorded)".into());
                                let y = year(&fm.md);
                                let txt = format!("{}  &  {}{}", nm(fm.h), nm(fm.w), if y.is_empty() { String::new() } else { format!("   (married {y})") });
                                if ui.selectable_label(false, txt).clicked() {
                                    if let Some(p) = fm.h.or(fm.w) {
                                        couple = Some((p, *f));
                                    }
                                }
                            }
                        });
                    }
                    _ => {
                        ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(crate::i18n::tr("Name or place")).desired_width(f32::INFINITY));
                        ui.label(crate::i18n::trf("{} people", &["", " people"], &[(self.db.people.len()).to_string()]));
                        // only the rows in view are drawn, so a tree of any size scrolls smoothly
                        let h = ui.text_style_height(&egui::TextStyle::Button) + ui.spacing().item_spacing.y;
                        egui::ScrollArea::vertical().max_height(300.0).auto_shrink([false, true]).show_rows(ui, h, found.len(), |ui, range| {
                            for id in found[range].iter().copied() {
                                if !self.db.people.contains_key(&id) {
                                    continue;
                                }
                                let txt = self.db.label(id);
                                if ui.selectable_label(self.sel == Some(id), txt).clicked() {
                                    *act = Some(Action::Select(id));
                                }
                            }
                        });
                    }
                }
            });
            if let Some((p, f)) = couple {
                self.goto(p);
                self.view = View::Family;
                self.fx = self.db.fams_of(p).iter().position(|x| *x == f).unwrap_or(0);
            }
            self.find_open = open;
        }
    }
}
