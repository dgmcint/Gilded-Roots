//! frame_sources: part of the frame loop (see update.rs).

use super::*;

impl App {
    /// The Sources window (with the source picked from elsewhere opening it).
    pub(crate) fn source_windows(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        if let Some(id) = self.src_pick.take() {
            if self.db.sources.contains_key(&id) {
                self.src_open = crate::winframe::ask("src_open");
                self.src_tab = 0;
                self.src_sel = Some(id);
                self.src_confirm = false;
            }
        }
        if self.src_open {
            let mut open = true;
            let mut go: Option<u32> = None;
            let mut del_src: Option<u32> = None;
            let mut merge: Option<(u32, u32)> = None;
            let mut del_repo: Option<u32> = None;
            let mut new_repo_for: Option<u32> = None;
            let counts = self.db.source_counts();
            let mut by_title: Vec<(u32, String)> = self.db.sources.iter().map(|(k, s)| (*k, source_title(s))).collect();
            by_title.sort_by_key(|t| t.1.to_lowercase());
            let mut repo_list: Vec<(u32, String)> = self.db.repos.iter().map(|(k, r)| (*k, if r.name.is_empty() { "(unnamed repository)".to_string() } else { r.name.clone() })).collect();
            repo_list.sort_by_key(|t| t.1.to_lowercase());
            let repo_use: HashMap<u32, usize> = {
                let mut n = HashMap::new();
                for s in self.db.sources.values() {
                    if let Some(r) = s.repo {
                        *n.entry(r).or_insert(0) += 1;
                    }
                }
                n
            };
            crate::look::window_of("src_open", crate::look::wtitle(crate::i18n::tr("Sources and repositories"))).open(&mut open).default_size([900.0, 560.0]).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.selectable_label(self.src_tab == 0, crate::i18n::trf("Sources ({})", &["Sources (", ")"], &[(self.db.sources.len()).to_string()])).clicked() {
                        self.src_tab = 0;
                        self.src_confirm = false;
                    }
                    if ui.selectable_label(self.src_tab == 1, crate::i18n::trf("Repositories ({})", &["Repositories (", ")"], &[(self.db.repos.len()).to_string()])).clicked() {
                        self.src_tab = 1;
                        self.src_confirm = false;
                    }
                });
                ui.separator();
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        ui.set_width(270.0);
                        if self.src_tab == 0 {
                            ui.horizontal(|ui| {
                                ui.add(egui::TextEdit::singleline(&mut self.src_filter).hint_text(crate::i18n::tr("search sources")).desired_width(160.0));
                                if ui.button(crate::i18n::tr("New source")).clicked() {
                                    let id = self.db.alloc();
                                    self.db.sources.insert(id, SourceRec::default());
                                    self.src_sel = Some(id);
                                    self.src_filter.clear();
                                }
                            });
                            let f = self.src_filter.to_lowercase();
                            egui::ScrollArea::vertical().id_salt("srclist").max_height(440.0).show(ui, |ui| {
                                for (id, t) in &by_title {
                                    let s = &self.db.sources[id];
                                    if !f.is_empty() && !format!("{} {} {}", t, s.author, s.abbr).to_lowercase().contains(&f) {
                                        continue;
                                    }
                                    let n = counts.get(id).copied().unwrap_or(0);
                                    let label = format!("{}  ({})", t, n);
                                    if ui.selectable_label(self.src_sel == Some(*id), label).clicked() {
                                        self.src_sel = Some(*id);
                                        self.src_confirm = false;
                                        self.src_merge = None;
                                    }
                                }
                            });
                        } else {
                            if ui.button(crate::i18n::tr("New repository")).clicked() {
                                let id = self.db.alloc();
                                self.db.repos.insert(id, RepoRec::default());
                                self.repo_sel = Some(id);
                            }
                            egui::ScrollArea::vertical().id_salt("repolist").max_height(440.0).show(ui, |ui| {
                                for (id, t) in &repo_list {
                                    let n = repo_use.get(id).copied().unwrap_or(0);
                                    if ui.selectable_label(self.repo_sel == Some(*id), format!("{}  ({})", t, n)).clicked() {
                                        self.repo_sel = Some(*id);
                                        self.src_confirm = false;
                                    }
                                }
                            });
                        }
                    });
                    ui.separator();
                    ui.vertical(|ui| {
                        ui.set_min_width(560.0);
                        egui::ScrollArea::vertical().id_salt("srcedit").max_height(470.0).show(ui, |ui| {
                            if self.src_tab == 0 {
                                let Some(sel) = self.src_sel.filter(|s| self.db.sources.contains_key(s)) else {
                                    ui.label(crate::i18n::tr("Choose a source on the left, or make a new one."));
                                    ui.label(RichText::new(crate::i18n::tr("A source is a book, census, record set, website or person. Write it down once here, then cite it from any number of people, facts and events (each citation adds its own page, transcription and quality).")).weak());
                                    return;
                                };
                                let uses = self.db.source_uses(sel);
                                {
                                    let s = self.db.sources.get_mut(&sel).unwrap();
                                    egui::Grid::new("srcgrid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                                        ui.label(crate::i18n::tr("Title"));
                                        ui.add(egui::TextEdit::singleline(&mut s.title).desired_width(380.0));
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Author or creator"));
                                        ui.add(egui::TextEdit::singleline(&mut s.author).desired_width(380.0));
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Short title"));
                                        ui.add(egui::TextEdit::singleline(&mut s.abbr).hint_text(crate::i18n::tr("used in short lists")).desired_width(380.0));
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Type of source"));
                                        egui::ComboBox::from_id_salt("srckind").selected_text(if s.kind.is_empty() { crate::i18n::tr("not set") } else { s.kind.as_str() }).width(200.0).show_ui(ui, |ui| {
                                            ui.selectable_value(&mut s.kind, String::new(), crate::i18n::tr("not set"));
                                            for k in SOURCE_KINDS {
                                                ui.selectable_value(&mut s.kind, k.to_string(), crate::i18n::trv(k));
                                            }
                                        });
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Publication details"));
                                        ui.add(egui::TextEdit::singleline(&mut s.publ).hint_text(crate::i18n::tr("publisher, place, year, volume")).desired_width(380.0));
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Web address"));
                                        ui.horizontal(|ui| {
                                            ui.add(egui::TextEdit::singleline(&mut s.url).hint_text(crate::i18n::tr("https://...")).desired_width(310.0));
                                            if is_url(&s.url) {
                                                ui.hyperlink_to(crate::i18n::tr("Open"), s.url.clone());
                                            }
                                        });
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Kept at"));
                                        ui.horizontal(|ui| {
                                            let shown = s.repo.and_then(|r| repo_list.iter().find(|t| t.0 == r)).map(|t| t.1.clone()).unwrap_or_else(|| "no repository".to_string());
                                            egui::ComboBox::from_id_salt("srcrepo").selected_text(shown).width(260.0).show_ui(ui, |ui| {
                                                if ui.selectable_label(s.repo.is_none(), crate::i18n::tr("no repository")).clicked() {
                                                    s.repo = None;
                                                }
                                                for (rid, t) in &repo_list {
                                                    if ui.selectable_label(s.repo == Some(*rid), t.as_str()).clicked() {
                                                        s.repo = Some(*rid);
                                                    }
                                                }
                                                ui.separator();
                                                if ui.selectable_label(false, crate::i18n::tr("+ New repository...")).clicked() {
                                                    new_repo_for = Some(sel);
                                                }
                                            });
                                            if let Some(r) = s.repo {
                                                if ui.small_button(crate::i18n::tr("Open repository")).clicked() {
                                                    self.repo_sel = Some(r);
                                                    self.src_tab = 1;
                                                }
                                            }
                                        });
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Call number"));
                                        ui.horizontal(|ui| {
                                            ui.add(egui::TextEdit::singleline(&mut s.call).hint_text(crate::i18n::tr("shelf, film or reference number")).desired_width(220.0));
                                            ui.add(egui::TextEdit::singleline(&mut s.medium).hint_text(crate::i18n::tr("book, microfilm, digital...")).desired_width(150.0));
                                        });
                                        ui.end_row();
                                    });
                                    templates::template_ui(ui, s, &mut self.x.tpl_which, &mut self.x.tpl_vals);
                                    ui.label(crate::i18n::tr("Description, or text of the whole source"));
                                    ui.add(egui::TextEdit::multiline(&mut s.text).desired_rows(3).desired_width(f32::INFINITY));
                                    ui.label(crate::i18n::tr("Your notes on this source (how reliable it is, where you found it)"));
                                    let out = crate::richnote::edit(ui, egui::Id::new(("source_notes", sel)), &mut s.notes, 3, "");
                                    crate::views::ditto_note(ui, &out, &mut s.notes, &mut self.x.ditto_note);
                                }
                                ui.add_space(6.0);
                                ui.separator();
                                ui.label(RichText::new(crate::i18n::trf("Cited {} time(s)", &["Cited ", " time(s)"], &[(uses.len()).to_string()])).strong());
                                egui::ScrollArea::vertical().id_salt("srcuses").max_height(150.0).show(ui, |ui| {
                                    for (o, what, when, page) in uses.iter().take(300) {
                                        ui.horizontal(|ui| {
                                            let who = self.db.owner_label(*o);
                                            if ui.link(who).clicked() {
                                                go = match o {
                                                    Owner::Person(i) => Some(*i),
                                                    Owner::Family(i) => self.db.fams.get(i).and_then(|f| f.h.or(f.w)),
                                                };
                                            }
                                            let mut t = what.clone();
                                            if !when.is_empty() {
                                                t = format!("{} {}", t, when);
                                            }
                                            if !page.is_empty() {
                                                t = format!("{}  -  {}", t, page);
                                            }
                                            ui.label(RichText::new(t).weak());
                                        });
                                    }
                                    if uses.len() > 300 {
                                        ui.label(crate::i18n::trf("...and {} more", &["...and ", " more"], &[(uses.len() - 300).to_string()]));
                                    }
                                });
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    let shown = self.src_merge.filter(|m| *m != sel).and_then(|m| by_title.iter().find(|t| t.0 == m)).map(|t| t.1.clone()).unwrap_or_else(|| "Merge into...".to_string());
                                    egui::ComboBox::from_id_salt("srcmerge").selected_text(shown).width(230.0).show_ui(ui, |ui| {
                                        for (id, t) in &by_title {
                                            if *id != sel && ui.selectable_label(self.src_merge == Some(*id), t.as_str()).clicked() {
                                                self.src_merge = Some(*id);
                                            }
                                        }
                                    });
                                    if let Some(target) = self.src_merge.filter(|m| *m != sel && self.db.sources.contains_key(m)) {
                                        if ui.button(crate::i18n::tr("Merge (same source, entered twice)")).clicked() {
                                            merge = Some((target, sel));
                                        }
                                    }
                                });
                                let label = if self.src_confirm { "Click again to delete this source" } else { "Delete source" };
                                if ui.button(crate::i18n::trv(label)).on_hover_text(crate::i18n::tr("Citations that used it keep its name as typed text")).clicked() {
                                    if self.src_confirm {
                                        del_src = Some(sel);
                                    } else {
                                        self.src_confirm = true;
                                    }
                                }
                            } else {
                                let Some(sel) = self.repo_sel.filter(|s| self.db.repos.contains_key(s)) else {
                                    ui.label(crate::i18n::tr("Choose a repository on the left, or make a new one."));
                                    ui.label(RichText::new(crate::i18n::tr("A repository is where sources are kept: a library, archive, courthouse, church, website or a relative's attic.")).weak());
                                    return;
                                };
                                {
                                    let r = self.db.repos.get_mut(&sel).unwrap();
                                    egui::Grid::new("repogrid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                                        ui.label(crate::i18n::tr("Name"));
                                        ui.add(egui::TextEdit::singleline(&mut r.name).desired_width(380.0));
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Address"));
                                        ui.add(egui::TextEdit::multiline(&mut r.addr).desired_rows(3).desired_width(380.0));
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Phone"));
                                        ui.add(egui::TextEdit::singleline(&mut r.phone).desired_width(380.0));
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Email"));
                                        ui.add(egui::TextEdit::singleline(&mut r.email).desired_width(380.0));
                                        ui.end_row();
                                        ui.label(crate::i18n::tr("Web address"));
                                        ui.horizontal(|ui| {
                                            ui.add(egui::TextEdit::singleline(&mut r.url).hint_text(crate::i18n::tr("https://...")).desired_width(310.0));
                                            if is_url(&r.url) {
                                                ui.hyperlink_to(crate::i18n::tr("Open"), r.url.clone());
                                            }
                                        });
                                        ui.end_row();
                                    });
                                    ui.label(crate::i18n::tr("Notes (opening hours, how to request records)"));
                                    ui.add(egui::TextEdit::multiline(&mut r.notes).desired_rows(3).desired_width(f32::INFINITY));
                                }
                                ui.add_space(6.0);
                                ui.separator();
                                ui.label(RichText::new(crate::i18n::tr("Sources kept here")).strong());
                                let here: Vec<(u32, String)> = by_title.iter().filter(|(id, _)| self.db.sources[id].repo == Some(sel)).cloned().collect();
                                if here.is_empty() {
                                    ui.label(RichText::new(crate::i18n::tr("None yet. Choose this repository in a source's \"Kept at\" box.")).weak());
                                }
                                for (id, t) in here {
                                    if ui.link(t).clicked() {
                                        self.src_sel = Some(id);
                                        self.src_tab = 0;
                                    }
                                }
                                ui.add_space(6.0);
                                let label = if self.src_confirm { "Click again to delete this repository" } else { "Delete repository" };
                                if ui.button(crate::i18n::trv(label)).on_hover_text(crate::i18n::tr("Its sources stay, they just no longer say where they are kept")).clicked() {
                                    if self.src_confirm {
                                        del_repo = Some(sel);
                                    } else {
                                        self.src_confirm = true;
                                    }
                                }
                            }
                        });
                    });
                });
            });
            self.src_open = open;
            if let Some(src) = new_repo_for {
                let rid = self.db.alloc();
                self.db.repos.insert(rid, RepoRec::default());
                if let Some(s) = self.db.sources.get_mut(&src) {
                    s.repo = Some(rid);
                }
                self.repo_sel = Some(rid);
                self.src_tab = 1;
            }
            if let Some((keep, gone)) = merge {
                self.db.merge_sources(keep, gone);
                self.src_sel = Some(keep);
                self.src_merge = None;
                self.dirty = true;
                self.status = crate::i18n::tr("Merged the two sources. Everything that cited either now cites the one source.").to_string();
            }
            if let Some(id) = del_src {
                self.db.delete_source(id);
                self.src_sel = None;
                self.src_confirm = false;
                self.dirty = true;
            }
            if let Some(id) = del_repo {
                self.db.delete_repo(id);
                self.repo_sel = None;
                self.src_confirm = false;
                self.dirty = true;
            }
            if let Some(p) = go {
                *act = Some(Action::Open(p));
            }
        }
    }
}
