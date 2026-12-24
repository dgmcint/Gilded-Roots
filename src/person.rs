//! The Person page and its sections.

use super::*;
use crate::person_lds::lds_note;

impl App {
    /// "+ Add to Facts": the sections this person does not have yet (other names; contact
    /// details for the living). Choosing one shows its box and opens it for editing.
    fn facts_add_row(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32, can_add: &[(&'static str, &'static str)], editing: bool) {
        if can_add.is_empty() {
            return;
        }
        ui.menu_button(crate::i18n::tr("+ Add to Facts"), |ui| {
            for (sec, title) in can_add {
                let tip = match *sec {
                    "names" => crate::i18n::tr("A birth name, married name, nickname or other name they were known by"),
                    _ => crate::i18n::tr("An address, phone, email or web page for a living relative"),
                };
                if ui.button(crate::i18n::trv(title)).on_hover_text(tip).clicked() {
                    self.x.facts_added.insert((id, sec.to_string()));
                    self.x.facts_scroll = Some((id, sec.to_string()));
                    if !editing {
                        self.sel = Some(id);
                        *act = Some(Action::EditStart);
                    }
                    ui.close_menu();
                }
            }
        })
        .response
        .on_hover_text(crate::i18n::tr("Add a section this person does not have yet, such as other names"));
    }


    pub(crate) fn person_view(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let Some(id) = self.sel.filter(|s| self.db.people.contains_key(s)) else { return };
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
                        self.merge_open = crate::winframe::ask("merge_open");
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
        let page = egui::CentralPanel::default().show_inside(ui, |ui| {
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
            // the boxes under Facts: events always; other names and contact details only when the
            // person has some (or they were just added with "+ Add to Facts"), so empty boxes do
            // not sit there. LDS ordinances have a tab of their own.
            let mut extra: Vec<(&str, &'static str)> = Vec::new();
            let mut can_add: Vec<(&'static str, &'static str)> = Vec::new();
            if let Some(p) = self.db.people.get(&id) {
                let added = |s: &str| self.x.facts_added.contains(&(id, s.to_string()));
                if !p.alt_names.is_empty() || added("names") {
                    extra.push(("names", "Other names"));
                } else {
                    can_add.push(("names", "Other names"));
                }
                // events are in the list of life events when reading; their own box for editing
                if editing {
                    extra.push(("events", "Events"));
                }
                if !p.contact.is_empty() || added("contact") {
                    extra.push(("contact", "Contact details"));
                } else if p.living {
                    // contact details are for living relatives
                    can_add.push(("contact", "Contact details"));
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
                "facts" if !editing && ui.available_width() > 900.0 && !extra.is_empty() => {
                    ui.columns(2, |c| {
                        boxed(&mut c[0], &mut |ui| self.person_read(ui, act, id, "facts"));
                        c[0].add_space(6.0);
                        // other names and contact details beside the list of life events
                        for (sec, title) in &extra {
                            titled(&mut c[1], title, &mut |ui| self.person_read(ui, act, id, sec));
                        }
                    });
                    self.facts_add_row(ui, act, id, &can_add, editing);
                    if hidden_lds {
                        lds_note(ui, &mut self.settings);
                    }
                }
                "facts" => {
                    boxed(ui, &mut |ui| if editing { self.person_section(ui, act, id, "facts") } else { self.person_read(ui, act, id, "facts") });
                    ui.add_space(6.0);
                    for (sec, title) in &extra {
                        let top = ui.cursor().min;
                        titled(ui, title, &mut |ui| if editing { self.person_section(ui, act, id, sec) } else { self.person_read(ui, act, id, sec) });
                        // just added with "+ Add to Facts": bring it into view
                        if self.x.facts_scroll.as_ref().is_some_and(|(p, s)| *p == id && s == sec) {
                            ui.scroll_to_rect(Rect::from_two_pos(top, ui.cursor().min + vec2(0.0, 40.0)), Some(egui::Align::Center));
                            self.x.facts_scroll = None;
                        }
                    }
                    self.facts_add_row(ui, act, id, &can_add, editing);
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
                    self.clue_panel(ui, id);
                    ui.add_space(12.0);
                    self.census_panel(ui, id);
                    ui.add_space(12.0);
                    ui.label(RichText::new(crate::i18n::tr("Research to-do")).size(17.0).strong());
                    ui.separator();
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
        self.stickies_on_page(ui, page.response.rect, id, act);
    }

}
