//! What is in the Research, Reports and Tools menus, and the same in a window of its own (the
//! pages down the left as in Settings) for those who like it to stay open while they work.

use super::*;

/// The pages of the Tools window.
pub(crate) const TOOL_PAGES: [&str; 4] = ["Research", "Reports", "Lists", "Tools"];

impl App {
    pub(crate) fn tools_window(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        if !self.x.tools_open {
            return;
        }
        let mut open = true;
        let (w, h) = (760.0, 560.0);
        crate::look::window_of("tools_open", crate::look::wtitle(crate::i18n::tr("Tools")))
            .id(egui::Id::new("tools_window"))
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .fixed_size([w, h])
            .show(ctx, |ui| {
                ui.horizontal_top(|ui| {
                    // the pages, down the left, as in Settings
                    egui::Frame::none().fill(ui.visuals().faint_bg_color).rounding(6.0).inner_margin(6.0).show(ui, |ui| {
                        ui.allocate_ui_with_layout(vec2(190.0, h - 12.0), egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                            ui.set_width(190.0);
                            ui.set_min_height(h - 12.0);
                            ui.spacing_mut().button_padding = vec2(10.0, 6.0);
                            ui.spacing_mut().item_spacing.y = 2.0;
                            for (i, p) in TOOL_PAGES.iter().enumerate() {
                                if ui.selectable_label(self.x.tools_page == i, RichText::new(crate::i18n::trv(p)).size(15.0)).clicked() {
                                    self.x.tools_page = i;
                                }
                            }
                        });
                    });
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        ui.set_width(w - 216.0);
                        let page = self.x.tools_page.min(TOOL_PAGES.len() - 1);
                        ui.label(RichText::new(crate::i18n::trv(TOOL_PAGES[page])).size(17.0).strong());
                        ui.add_space(6.0);
                        egui::ScrollArea::vertical().max_height(h - 40.0).auto_shrink([false, true]).show(ui, |ui| {
                            // each tool a full-width row, like a menu that stays open
                            ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| {
                                ui.spacing_mut().button_padding = vec2(8.0, 5.0);
                                match page {
                                    0 => self.tools_research(ui, act),
                                    1 => self.tools_reports(ui, act),
                                    2 => self.tools_lists(ui, act),
                                    _ => {
                                        self.tools_calc(ui, act);
                                        ui.separator();
                                        self.tools_tree(ui, act);
                                        ui.menu_button(crate::i18n::tr("Backups"), |ui| self.tools_backups(ui));
                                    }
                                }
                            });
                        });
                    });
                });
            });
        if !open {
            self.x.tools_open = false;
        }
    }


    /// The last entry of the Research, Reports and Tools menus: the same things in a window
    /// that stays open, at this page.
    pub(crate) fn tools_window_item(&mut self, ui: &mut egui::Ui, page: usize) {
        ui.separator();
        if ui.button(crate::i18n::tr("Open in a window that stays open")).clicked() {
            self.x.tools_open = crate::winframe::ask("tools_open");
            self.x.tools_page = page;
            ui.close_menu();
        }
    }

    /// Research: the Research tab's parts, the to-do list, journal and notepad, sources, history, websites.
    pub(crate) fn tools_research(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        for (i, l) in [crate::i18n::tr("Research files..."), crate::i18n::tr("Theories and evidence..."), crate::i18n::tr("Letters and correspondence...")].into_iter().enumerate() {
            if ui.button(l).clicked() {
                self.view = View::Research;
                self.x.research_tab = i as u8;
                ui.close_menu();
            }
        }
        ui.separator();
        if ui.add(menu_item(crate::i18n::tr("Research to-do list..."), "F8")).clicked() {
            self.x.todo_open = crate::winframe::ask("todo_open");
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Research journal...")).clicked() {
            self.x.journal_open = crate::winframe::ask("journal_open");
            ui.close_menu();
        }
        if ui.add(menu_item(crate::i18n::tr("Research notepad..."), "F10")).clicked() {
            self.x.notepad_open = crate::winframe::ask("notepad_open");
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Sticky notes...")).clicked() {
            self.x.sticky_board_open = crate::winframe::ask("sticky_board_open");
            ui.close_menu();
        }
        ui.separator();
        let who = self.sel.and_then(|i| self.db.people.get(&i)).cloned();
        ui.add_enabled_ui(who.is_some(), |ui| {
            ui.menu_button(crate::i18n::tr("Search websites for this person"), |ui| {
                if let Some(p) = &who {
                    ui.label(RichText::new(crate::i18n::trf("{} — opens in your web browser", &["", " — opens in your web browser"], &[(display_name(p)).to_string()])).small().weak());
                    for (site, url) in tools::search_links(p) {
                        if ui.button(crate::i18n::trv(site)).clicked() {
                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                            if let Some(i) = self.sel {
                                *act = Some(Action::Searched(site, i));
                            }
                            ui.close_menu();
                        }
                    }
                }
            });
        });
    }

    /// Reports: printed lists, books, charts and forms.
    pub(crate) fn tools_reports(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        // privacy and paper are chosen in the Print window (File > Print), with everything
        // else about printing
        if ui.button(crate::i18n::tr("Report designer (make your own)...")).clicked() {
            self.x.designer_open = crate::winframe::ask("designer_open");
            ui.close_menu();
        }
        ui.menu_button(crate::i18n::tr("Forms"), |ui| {
            ui.label(RichText::new(crate::i18n::tr("Filled in from your tree, or empty")).small().weak());
            for (label, kind) in [("Pedigree chart (PDF)...", 0), ("Family group record (PDF)...", 1), ("Portrait pedigree (PDF)...", 2), ("Portrait family (PDF)...", 3)] {
                if ui.add_enabled(self.sel.is_some(), egui::Button::new(crate::i18n::trv(label))).clicked() {
                    *act = Some(Action::RecordForm(kind));
                    ui.close_menu();
                }
            }
            if ui.add_enabled(!self.db.dna.is_empty(), egui::Button::new(crate::i18n::tr("DNA certificate (PDF)..."))).on_hover_text(crate::i18n::tr("A framed certificate of a Y-DNA, mtDNA or ethnicity result, to print and hang")).clicked() {
                *act = Some(Action::DnaCertificate);
                ui.close_menu();
            }
            if ui.button(crate::i18n::tr("Clan heritage poster (PDF)...")).on_hover_text(crate::i18n::tr("The surname line from the earliest known ancestor, under the clan name, motto and crest you enter")).clicked() {
                *act = Some(Action::ClanPoster);
                ui.close_menu();
            }
            ui.separator();
            ui.label(RichText::new(crate::i18n::tr("Blank, to fill in by hand")).small().weak());
            if ui.button(crate::i18n::tr("Family group sheet")).clicked() {
                self.open_print(forms::blank_family_group());
                ui.close_menu();
            }
            if ui.button(crate::i18n::tr("Pedigree chart, 4 generations")).clicked() {
                self.open_print(forms::blank_pedigree(4));
                ui.close_menu();
            }
            if ui.button(crate::i18n::tr("Pedigree chart, 5 generations")).clicked() {
                self.open_print(forms::blank_pedigree(5));
                ui.close_menu();
            }
            if self.settings.show_lds {
                ui.separator();
                if ui.button(crate::i18n::tr("Family group sheet with LDS ordinances")).clicked() {
                    self.open_print(forms::blank_family_group_lds());
                    ui.close_menu();
                }
                if ui.button(crate::i18n::tr("Pedigree chart with LDS ordinances, 4 generations")).clicked() {
                    self.open_print(forms::blank_pedigree_lds(4));
                    ui.close_menu();
                }
                if ui.button(crate::i18n::tr("Pedigree chart with LDS ordinances, 5 generations")).clicked() {
                    self.open_print(forms::blank_pedigree_lds(5));
                    ui.close_menu();
                }
            }
            ui.separator();
            if ui.button(crate::i18n::tr("Census forms...")).on_hover_text(crate::i18n::tr("United States 1790-1950, Canada 1851-1931, United Kingdom 1841-1921")).clicked() {
                self.x.census.open = crate::winframe::ask("census.open");
                ui.close_menu();
            }
        });
        ui.menu_button(crate::i18n::tr("Lists"), |ui| {
            for (i, (l, tip)) in lists::LISTS.iter().enumerate().filter(|(_, x)| self.settings.show_lds || !x.0.contains("LDS")).collect::<Vec<_>>() {
                if ui.button(crate::i18n::trv(l)).on_hover_text(crate::i18n::trv(tip)).clicked() {
                    let html = self.list_html(i);
                    self.open_print(html);
                    ui.close_menu();
                }
            }
        });
        ui.separator();
        let has = self.sel.is_some();
        for (label, k) in [
            ("Ancestor list...", Action::ReportAncestors),
            ("Descendant list...", Action::ReportDescendants),
            ("Descendant chart...", Action::PrintDescendants),
            ("Birthdays and anniversaries...", Action::ReportBirthdays),
            ("Family calendar (month by month)...", Action::ReportCalendar),
            ("Individual summary...", Action::ReportIndividual),
            ("Family book...", Action::ReportBook),
            ("Photo book...", Action::PhotoBook),
            ("Wall chart...", Action::WallChart),
            ("Ancestor book (with index)...", Action::ReportAncestorBook),
            ("Descendant book (with index)...", Action::ReportDescendantBook),
            ("Register book (numbered descendants)...", Action::ReportRegister(false)),
            ("NGSQ book (numbered descendants)...", Action::ReportRegister(true)),
            ("Source list (bibliography)...", Action::ReportSources),
        ] {
            if ui.add_enabled(has, egui::Button::new(crate::i18n::trv(label))).clicked() {
                *act = Some(k);
                ui.close_menu();
            }
        }
        ui.add_enabled_ui(has, |ui| {
            ui.menu_button(crate::i18n::tr("Scrapbook pages"), |ui| {
                ui.label(RichText::new(crate::i18n::tr("The selected person's photos, with captions, ready to print")).small().weak());
                for (n, label) in [(1, crate::i18n::tr("One large photo to a page")), (2, crate::i18n::tr("Two photos to a page")), (4, crate::i18n::tr("Four photos to a page")), (6, crate::i18n::tr("Six photos to a page"))] {
                    if ui.button(label).clicked() {
                        *act = Some(Action::ReportScrapbook(n));
                        ui.close_menu();
                    }
                }
            });
        });
        if ui.button(crate::i18n::tr("Kinship list...")).on_hover_text(crate::i18n::tr("Everyone related to the home person, and exactly how: grandparents, cousins, in-laws and so on")).clicked() {
            let html = self.list_html(7);
            self.open_print(html);
            ui.close_menu();
        }
    }

    /// Calculators and checks: dates, gravestones, Soundex, statistics, places, the data checker
    /// and duplicates.
    pub(crate) fn tools_calc(&mut self, ui: &mut egui::Ui, _act: &mut Option<Action>) {
        if ui.button(crate::i18n::tr("Date calculator...")).on_hover_text(crate::i18n::tr("Age on a date, birth year from an age, days between dates, day of the week")).clicked() {
            self.x.calc_open = crate::winframe::ask("calc_open");
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Tombstone calculator...")).on_hover_text(crate::i18n::tr("Work out a birth date from the death date and the age on a gravestone")).clicked() {
            self.open_tombstone(self.sel);
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Soundex...")).on_hover_text(crate::i18n::tr("The sound-alike code of a surname, and the surnames in this tree that share it")).clicked() {
            self.x.soundex_open = crate::winframe::ask("soundex_open");
            if self.x.soundex_q.is_empty() {
                if let Some(p) = self.sel.and_then(|i| self.db.people.get(&i)) {
                    self.x.soundex_q = p.surname.clone();
                }
            }
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Relationship calculator...")).on_hover_text(crate::i18n::tr("How two people are related: 2nd cousin, once removed and so on")).clicked() {
            self.rel_open = crate::winframe::ask("rel_open");
            if self.rel_a.is_none() {
                self.rel_a = self.sel;
            }
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Family statistics...")).clicked() {
            self.x.stats_open = crate::winframe::ask("stats_open");
            ui.close_menu();
        }
        ui.separator();
        if ui.add(menu_item(crate::i18n::tr("Data checker..."), "F7")).clicked() {
            self.check_open = crate::winframe::ask("check_open");
            ui.close_menu();
        }
    }

    /// Lists: the things stored once and used by many people: sources and repositories,
    /// places, memories, groups and historical events.
    pub(crate) fn tools_lists(&mut self, ui: &mut egui::Ui, _act: &mut Option<Action>) {
        if ui.button(crate::i18n::tr("Sources and repositories...")).clicked() {
            self.src_open = crate::winframe::ask("src_open");
            ui.close_menu();
        }
        if ui.add(menu_item(crate::i18n::tr("Places..."), "F9")).clicked() {
            self.x.places_open = crate::winframe::ask("places_open");
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Memories (photos, documents, stories)")).clicked() {
            self.view = View::Memories;
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Groups (focus and filter)...")).on_hover_text(crate::i18n::tr("Pick out a set of people by relationship or by what is recorded, then show, print, export or split them off")).clicked() {
            self.x.groups_open = crate::winframe::ask("groups_open");
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Historical events...")).clicked() {
            self.x.hist_open = crate::winframe::ask("hist_open");
            ui.close_menu();
        }
        if ui.add(menu_item(crate::i18n::tr("Research to-do list..."), "F8")).clicked() {
            self.x.todo_open = crate::winframe::ask("todo_open");
            ui.close_menu();
        }
    }

    /// The tree and its backups: the home person, numbering, media folders, history, saved
    /// versions, backups and where the tree is kept.
    pub(crate) fn tools_tree(&mut self, ui: &mut egui::Ui, _act: &mut Option<Action>) {
        if ui.add_enabled(!self.db.people.is_empty(), egui::Button::new(crate::i18n::tr("Fill in missing sex..."))).on_hover_text(crate::i18n::tr("Suggests male or female for everyone who has neither, from their marriages and first names")).clicked() {
            self.open_sexfill();
            ui.close_menu();
        }
        if ui.add_enabled(!self.db.people.is_empty(), egui::Button::new(crate::i18n::tr("Renumber people..."))).on_hover_text(crate::i18n::tr("Give everyone new ID numbers 1, 2, 3..., starting with the home person")).clicked() {
            self.x.renum_open = crate::winframe::ask("renum_open");
            self.x.renum_preview = None;
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Sort media into person folders...")).on_hover_text(crate::i18n::tr("Put each person's photos, documents and recordings in a folder named after them, inside the media folder")).clicked() {
            self.x.folders_open = crate::winframe::ask("folders_open");
            self.x.folders_plan = None;
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("History of changes...")).clicked() {
            self.x.history_open = crate::winframe::ask("history_open");
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Saved versions (daily copies)...")).clicked() {
            self.x.ver_open = crate::winframe::ask("ver_open");
            ui.close_menu();
        }
        if ui.add_enabled(backup_path().exists(), egui::Button::new(crate::i18n::tr("Restore previous tree"))).clicked() {
            self.request_wipe(Wipe::Restore);
            ui.close_menu();
        }
        if !is_portable() && self.settings.current_tree.is_empty() && ui.button(crate::i18n::tr("Move my data folder...")).on_hover_text(crate::i18n::tr("Keep your tree somewhere other than Documents")).clicked() {
            self.move_data = true;
            ui.close_menu();
        }
        ui.separator();
        if is_portable() {
            ui.add_enabled(false, egui::Button::new(crate::i18n::tr("Portable mode is on")));
        } else if ui.button(crate::i18n::tr("Make portable (keep data next to the app)")).clicked() {
            self.make_portable();
            ui.close_menu();
        }
    }

    /// Backups: settings, checking, restoring, the backups folder (File > Backups).
    pub(crate) fn tools_backups(&mut self, ui: &mut egui::Ui) {
        // Back up now sits just above this menu in File, so it is not repeated here
        if ui.button(crate::i18n::tr("Backup settings...")).clicked() {
            self.x.backup_open = crate::winframe::ask("backup_open");
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Check backups...")).clicked() {
            self.run_verify();
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Restore from a dated backup...")).clicked() {
            self.restore_from_file();
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Rebuild a tree from a family record (last resort)...")).on_hover_text(crate::i18n::tr("When no backup and no GEDCOM file will open: reads the plain-text family record saved with every backup and makes a new tree from it. Your open tree is not changed.")).clicked() {
            self.rebuild_pick();
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Restore missing photos and recordings")).clicked() {
            self.spawn_media_job(true);
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Find missing photos and files...")).on_hover_text(crate::i18n::tr("For photos and files this tree names but does not have. Looks in the media folders on this computer first, then in a folder you choose.")).clicked() {
            self.find_missing_pick();
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Open backups folder")).clicked() {
            open_folder(&data_dir().join("backups").join("x"));
            ui.close_menu();
        }
    }
}
