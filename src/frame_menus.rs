//! frame_menus: part of the frame loop (see update.rs).

use super::*;

impl App {
    /// The menu bar at the top of the window: File, Edit, Add, View, Search, Reports, Tools, Help.
    pub(crate) fn menu_bar(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        let (has_f, has_m) = self.sel.map(|s| self.db.parents(s)).map(|(f, m)| (f.is_some(), m.is_some())).unwrap_or((false, false));
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                let mr = ui.menu_button(crate::i18n::tr("File"), |ui| {
                    if ui.button(crate::i18n::trf("Family trees... (open: {})", &["Family trees... (open: ", ")"], &[(tree_title(&self.settings.current_tree)).to_string()])).on_hover_text(crate::i18n::tr("Switch between separate trees, or start a new one")).clicked() {
                        self.x.trees_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Open Family Tree Archive...")).on_hover_text(crate::i18n::tr("Restore everything from an archive file (tree, photos, documents, stories)")).clicked() {
                        self.open_archive_pick();
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Save Family Tree Archive...")).on_hover_text(crate::i18n::tr("One file with your whole tree, every photo, document, story and recording, and a GEDCOM copy")).clicked() {
                        self.save_archive_pick();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("Home person...")).on_hover_text(crate::i18n::tr("Choose who the Home button and Home key go back to")).clicked() {
                        self.home_pick = Some(String::new());
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("GEDCOM: import and export...")).on_hover_text(crate::i18n::tr("Bring in a tree from another program or website, or send yours out in every GEDCOM form")).clicked() {
                        self.x.ged_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Make a family website...")).on_hover_text(crate::i18n::tr("Web pages for every person, to put on a USB stick or send to relatives. Living people are left out.")).clicked() {
                        self.web_open();
                        ui.close_menu();
                    }
                    {
                        let fs = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                        if ui.add(menu_item(if fs { crate::i18n::tr("Leave full screen") } else { crate::i18n::tr("Full screen") }, if MAC { "Ctrl+Cmd+F" } else { "F11" })).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fs));
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    if ui.add_enabled(self.sel.is_some(), menu_item(crate::i18n::tr("Print pedigree chart..."), if self.view == View::Pedigree { "Cmd+P" } else { "" })).clicked() {
                        *act = Some(Action::PrintPedigree);
                        ui.close_menu();
                    }
                    if ui.add_enabled(self.sel.is_some(), menu_item(crate::i18n::tr("Print family group sheet..."), if self.view == View::Family { "Cmd+P" } else { "" })).clicked() {
                        *act = Some(Action::PrintFamily);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add(egui::Button::new(quit_label()).shortcut_text(quit_keys())).clicked() {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                });
                crate::tour::mark("menu:File", mr.response.rect);
                ui.menu_button(crate::i18n::tr("Edit"), |ui| {
                    if ui.add_enabled(!self.undo.is_empty(), menu_item(crate::i18n::tr("Undo"), "Cmd+Z")).clicked() {
                        self.undo_action();
                        ui.close_menu();
                    }
                    if ui.add_enabled(!self.redo.is_empty(), menu_item(crate::i18n::tr("Redo"), if MAC { "Cmd+Shift+Z" } else { "Cmd+Y" })).clicked() {
                        self.redo_action();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("Find and replace in notes...")).on_hover_text(crate::i18n::tr("Change words in every note at once, seeing each one first")).clicked() {
                        self.x.nfr_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Special letters (é, ñ, ß...)...")).on_hover_text(crate::i18n::tr("Accented letters and symbols to put into names and places")).clicked() {
                        self.x.letters_open = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("Edit person")).clicked() {
                        self.view = View::Person;
                        ui.close_menu();
                    }
                    // here on every computer (on a Mac it is in the Gilded Roots menu too, as Mac
                    // programs have it)
                    ui.separator();
                    if ui.add(menu_item(crate::i18n::tr("Settings..."), if MAC { "Cmd+," } else { "Ctrl+," })).clicked() {
                        self.x.settings_open = true;
                        ui.close_menu();
                    }
                });
                ui.menu_button(crate::i18n::tr("Add"), |ui| {
                    if ui.button(crate::i18n::tr("Person...")).clicked() {
                        *act = Some(Action::Add(Kind::Person));
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Spouse...")).clicked() {
                        *act = Some(Action::Add(Kind::Spouse));
                        ui.close_menu();
                    }
                    if ui.add_enabled(!has_f, egui::Button::new(crate::i18n::tr("Father..."))).clicked() {
                        *act = Some(Action::Add(Kind::Father));
                        ui.close_menu();
                    }
                    if ui.add_enabled(!has_m, egui::Button::new(crate::i18n::tr("Mother..."))).clicked() {
                        *act = Some(Action::Add(Kind::Mother));
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Child...")).clicked() {
                        let fid = self.sel.and_then(|s| self.db.fams_of(s).first().copied());
                        *act = Some(Action::Add(Kind::Child(fid)));
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Another set of parents (adoptive, step...)...")).clicked() {
                        *act = Some(Action::Add(Kind::NewParent(true)));
                        ui.close_menu();
                    }
                });
                ui.menu_button(crate::i18n::tr("View"), |ui| {
                    if ui.add(menu_item(crate::i18n::tr("Go to home person"), "Home")).clicked() {
                        *act = Some(Action::GoHome);
                        ui.close_menu();
                    }
                    if ui.add(menu_item(crate::i18n::tr("Fit chart to window"), "F5")).clicked() {
                        *act = Some(Action::Fit);
                        ui.close_menu();
                    }
                    ui.menu_button(crate::i18n::tr("Go to tab"), |ui| {
                        for (v, l) in [(View::Home, "Home"), (View::Family, "Family"), (View::Pedigree, "Trees"), (View::Person, "Person"), (View::Memories, "Memories"), (View::Table, "Person list"), (View::Map, "Map"), (View::Research, "Research"), (View::Dna, "DNA")] {
                            if ui.selectable_label(self.view == v, crate::i18n::trv(l)).clicked() {
                                self.view = v;
                                ui.close_menu();
                            }
                        }
                    });
                    ui.separator();
                    if ui.checkbox(&mut self.settings.float_tb, crate::i18n::tr("Floating toolbar beside the charts")).changed() {
                        save_settings(&self.settings);
                    }
                    ui.separator();
                    {
                        let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                        if ui.button(if max { crate::i18n::tr("Back to the window's own size") } else { crate::i18n::tr("Fill the screen (keep the menu bar)") }).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!max));
                            ui.close_menu();
                        }
                        let fs = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                        if ui.add(menu_item(if fs { crate::i18n::tr("Leave full screen") } else { crate::i18n::tr("Full screen") }, if MAC { "Ctrl+Cmd+F" } else { "F11" })).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fs));
                            ui.close_menu();
                        }
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("Where my tree is kept...")).clicked() {
                        self.show_loc = true;
                        ui.close_menu();
                    }
                });
                ui.menu_button(crate::i18n::tr("Search"), |ui| {
                    if ui.add(menu_item(crate::i18n::tr("Find a person..."), "F3")).clicked() {
                        self.find_open = true;
                        self.x.find_mode = 0;
                        ui.close_menu();
                    }
                    if ui.add(menu_item(crate::i18n::tr("Search everything..."), "Cmd+Shift+F")).clicked() {
                        self.x.sall_open = true;
                        self.x.sall_focus = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Find by ID number...")).clicked() {
                        self.find_open = true;
                        self.x.find_mode = 1;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Find a couple...")).clicked() {
                        self.find_open = true;
                        self.x.find_mode = 2;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("Groups (focus and filter)...")).on_hover_text(crate::i18n::tr("Pick out a set of people by relationship or by what is recorded, then show, print, export or split them off")).clicked() {
                        self.x.groups_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Relationship finder...")).clicked() {
                        self.rel_open = true;
                        if self.rel_a.is_none() {
                            self.rel_a = self.sel;
                        }
                        ui.close_menu();
                    }
                });
                let mr = ui.menu_button(crate::i18n::tr("Reports"), |ui| {
                    if ui.checkbox(&mut self.settings.hide_living, crate::i18n::tr("Keep living people private")).on_hover_text(crate::i18n::tr("Printed charts, sheets and reports show living people as \"Living\" with no dates or places")).changed() {
                        save_settings(&self.settings);
                    }
                    ui.menu_button(if self.settings.paper_a4 { crate::i18n::tr("Paper: A4") } else { crate::i18n::tr("Paper: US Letter") }, |ui| {
                        for (v, l) in [(false, "US Letter (8.5 x 11 in)"), (true, "A4 (210 x 297 mm)")] {
                            if ui.selectable_label(self.settings.paper_a4 == v, crate::i18n::trv(l)).clicked() {
                                self.settings.paper_a4 = v;
                                PAPER_A4.store(v, Ordering::Relaxed);
                                save_settings(&self.settings);
                                ui.close_menu();
                            }
                        }
                        ui.label(RichText::new(crate::i18n::tr("Also choose the same paper in the print window.")).small().weak());
                    });
                    ui.separator();
                    if ui.button(crate::i18n::tr("Report designer (make your own)...")).clicked() {
                        self.x.designer_open = true;
                        ui.close_menu();
                    }
                    ui.menu_button(crate::i18n::tr("Forms (blank, to fill in by hand)"), |ui| {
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
                        ui.separator();
                        if ui.button(crate::i18n::tr("Census forms...")).on_hover_text(crate::i18n::tr("United States 1790-1950, Canada 1851-1931, United Kingdom 1841-1921")).clicked() {
                            self.x.census.open = true;
                            ui.close_menu();
                        }
                    });
                    ui.menu_button(crate::i18n::tr("Lists"), |ui| {
                        for (i, (l, tip)) in lists::LISTS.iter().enumerate() {
                            if ui.button(crate::i18n::trv(*l)).on_hover_text(crate::i18n::trv(*tip)).clicked() {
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
                        ("Family book...", Action::ReportBook),
                        ("Ancestor book (with index)...", Action::ReportAncestorBook),
                        ("Descendant book (with index)...", Action::ReportDescendantBook),
                        ("Source list (bibliography)...", Action::ReportSources),
                    ] {
                        if ui.add_enabled(has, egui::Button::new(crate::i18n::trv(label))).clicked() {
                            *act = Some(k);
                            ui.close_menu();
                        }
                    }
                });
                crate::tour::mark("menu:Reports", mr.response.rect);
                ui.menu_button(crate::i18n::tr("Tools"), |ui| {
                    if ui.button(crate::i18n::tr("Sources and repositories...")).clicked() {
                        self.src_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Date calculator...")).on_hover_text(crate::i18n::tr("Age on a date, birth year from an age, days between dates, day of the week")).clicked() {
                        self.x.calc_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Sort media into person folders...")).on_hover_text(crate::i18n::tr("Put each person's photos, documents and recordings in a folder named after them, inside the media folder")).clicked() {
                        self.x.folders_open = true;
                        self.x.folders_plan = None;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Soundex...")).on_hover_text(crate::i18n::tr("The sound-alike code of a surname, and the surnames in this tree that share it")).clicked() {
                        self.x.soundex_open = true;
                        if self.x.soundex_q.is_empty() {
                            if let Some(p) = self.sel.and_then(|i| self.db.people.get(&i)) {
                                self.x.soundex_q = p.surname.clone();
                            }
                        }
                        ui.close_menu();
                    }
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
                    ui.separator();
                    if ui.button(crate::i18n::tr("Home person...")).on_hover_text(crate::i18n::tr("Choose who the Home button and Home key go back to")).clicked() {
                        self.home_pick = Some(String::new());
                        ui.close_menu();
                    }
                    if ui.add_enabled(!self.db.people.is_empty(), egui::Button::new(crate::i18n::tr("Renumber people..."))).on_hover_text(crate::i18n::tr("Give everyone new ID numbers 1, 2, 3..., starting with the home person")).clicked() {
                        self.x.renum_open = true;
                        self.x.renum_preview = None;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add_enabled(backup_path().exists(), egui::Button::new(crate::i18n::tr("Restore previous tree"))).clicked() {
                        self.request_wipe(Wipe::Restore);
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add(menu_item(crate::i18n::tr("Research to-do list..."), "F8")).clicked() {
                        self.x.todo_open = true;
                        ui.close_menu();
                    }
                    if ui.add(menu_item(crate::i18n::tr("Research notepad..."), "F10")).clicked() {
                        self.x.notepad_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Research journal...")).clicked() {
                        self.x.journal_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Family statistics...")).clicked() {
                        self.x.stats_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Historical events...")).clicked() {
                        self.x.hist_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Places...")).clicked() {
                        self.x.places_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Tombstone calculator...")).on_hover_text(crate::i18n::tr("Work out a birth date from the death date and the age on a gravestone")).clicked() {
                        self.open_tombstone(self.sel);
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("History of changes...")).clicked() {
                        self.x.history_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Saved versions (daily copies)...")).clicked() {
                        self.x.ver_open = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add(menu_item(crate::i18n::tr("Data checker..."), "F7")).clicked() {
                        self.check_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Find duplicates...")).clicked() {
                        self.dups = self.db.duplicate_pairs().into_iter().filter(|x| !self.dup_ignore.contains(&(x.0, x.1))).collect();
                        self.dup_open = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("Backup settings...")).clicked() {
                        self.x.backup_open = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Restore from a dated backup...")).clicked() {
                        self.restore_from_file();
                        ui.close_menu();
                    }
                    if !is_portable() && self.settings.current_tree.is_empty() && ui.button(crate::i18n::tr("Move my data folder...")).on_hover_text(crate::i18n::tr("Keep your tree somewhere other than Documents")).clicked() {
                        self.move_data = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Open backups folder")).clicked() {
                        open_folder(&data_dir().join("backups").join("x"));
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Back up now (data and photos)")).clicked() {
                        self.backup_now(true);
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Check backups...")).clicked() {
                        self.run_verify();
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Restore missing photos and recordings")).clicked() {
                        self.spawn_media_job(true);
                        ui.close_menu();
                    }
                    ui.separator();
                    if is_portable() {
                        ui.add_enabled(false, egui::Button::new(crate::i18n::tr("Portable mode is on")));
                    } else if ui.button(crate::i18n::tr("Make portable (keep data next to the app)")).clicked() {
                        self.make_portable();
                        ui.close_menu();
                    }
                });
                ui.menu_button(crate::i18n::tr("Help"), |ui| {
                    if ui.button(crate::i18n::tr("About Gilded Roots")).clicked() {
                        self.show_about = true;
                        ui.close_menu();
                    }
                    ui.menu_button(crate::i18n::tr("Tutorials"), |ui| {
                        if ui.button(crate::i18n::tr("Guided tour (step-by-step lessons)")).clicked() {
                            self.x.tour_list = true;
                            ui.close_menu();
                        }
                        ui.separator();
                        let mut start = None;
                        for (i, l) in crate::tour::LESSONS.iter().enumerate() {
                            let done = self.settings.tour_done.iter().any(|d| d == l.id);
                            let label = crate::i18n::trf("{}. {}", &["", ". ", ""], &[(i + 1).to_string(), crate::i18n::trv(l.title).to_string()]);
                            if ui.button(if done { format!("{}  \u{2714}", label) } else { label }).on_hover_text(crate::i18n::trv(l.about)).clicked() {
                                start = Some(i);
                                ui.close_menu();
                            }
                        }
                        ui.separator();
                        if ui.button(crate::i18n::tr("Your first family tree, step by step (User guide)")).clicked() {
                            self.help_open = true;
                            self.x.help_goto = crate::help::chapter_for("#your-first-family-tree-step-by-step");
                            ui.close_menu();
                        }
                        if let Some(i) = start {
                            self.tour_start(i);
                        }
                    });
                    if ui.add_enabled(self.x.practice.is_none(), egui::Button::new(crate::i18n::tr("Explore the sample family (practice)"))).clicked() {
                        self.start_practice();
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Open-source licences")).clicked() {
                        self.x.licenses_open = true;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add(menu_item(crate::i18n::tr("User guide"), if MAC { "Cmd+?" } else { "F1" })).clicked() {
                        self.help_open = true;
                        ui.close_menu();
                    }
                    ui.menu_button(crate::i18n::tr("Keyboard shortcuts"), |ui| {
                        for (k, d) in [
                            ("F1  (Mac: Cmd+?)", "User guide"),
                            ("Ctrl/Cmd+,", "Settings"),
                            ("Ctrl/Cmd+P", "Print what the tab shows"),
                            ("Ctrl/Cmd+Q", "Quit (Mac and Linux)"),
                            ("F2", "Edit the selected person"),
                            ("F3", "Find a person"),
                            ("F4  or  Ctrl/Cmd+K", "Quick jump"),
                            ("F5", "Fit the chart to the window"),
                            ("F6", "Next tab"),
                            ("F7", "Data checker"),
                            ("F8", "Research to-do list"),
                            ("F9", "Places"),
                            ("F10", "Research notepad"),
                            ("Ctrl/Cmd+Shift+F", "Search everything: notes, sources, stories, research files, the notepad"),
                            ("F11  (Mac: Ctrl+Cmd+F)", "Full screen"),
                            ("F12", "History of changes"),
                            ("Arrow keys", "Move around the chart"),
                            ("Home", "Go to the home person"),
                            ("Ctrl/Cmd+1..9", "Family, Trees, Descendants, Person, Memories, Fan chart, Person list, Map, DNA"),
                            ("Ctrl/Cmd + / -", "Zoom the chart"),
                        ] {
                            ui.horizontal(|ui| {
                                ui.add_sized([170.0, 18.0], egui::Label::new(RichText::new(crate::i18n::trv(k)).strong()));
                                ui.label(crate::i18n::trv(d));
                            });
                        }
                        ui.label(RichText::new(crate::i18n::tr("On a Mac, hold fn to use the F keys.")).small().weak());
                    });
                    if ui.button(crate::i18n::tr("Open data folder")).clicked() {
                        open_folder(&store_path());
                        ui.close_menu();
                    }
                });
            });
        });

    }
}
