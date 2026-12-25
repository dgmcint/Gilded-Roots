//! frame_menus: part of the frame loop (see update.rs).

use super::*;

impl App {
    /// The menu bar at the top of the window, in the order family history programs use: File, Edit,
    /// View, Add, Lists, Search, Reports, Tools, Help.
    pub(crate) fn menu_bar(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        let (has_f, has_m) = self.sel.map(|s| self.db.parents(s)).map(|(f, m)| (f.is_some(), m.is_some())).unwrap_or((false, false));
        egui::TopBottomPanel::top("top").show(ctx, |ui| {
            egui::menu::bar(ui, |ui| {
                let mr = ui.menu_button(crate::i18n::tr("File"), |ui| {
                    if ui.button(crate::i18n::trf("Family trees... (open: {})", &["Family trees... (open: ", ")"], &[self.settings.title_of(&self.settings.current_tree)])).on_hover_text(crate::i18n::tr("Switch between separate trees, or start a new one")).clicked() {
                        self.x.trees_open = crate::winframe::ask("trees_open");
                        ui.close_menu();
                    }
                    let recent = recent_others(&self.settings.recent_trees, &self.settings.current_tree);
                    ui.add_enabled_ui(!recent.is_empty(), |ui| {
                        ui.menu_button(crate::i18n::tr("Open recent"), |ui| {
                            for name in &recent {
                                if ui.button(self.settings.title_of(name)).clicked() {
                                    *act = Some(Action::OpenTree(name.clone()));
                                    ui.close_menu();
                                }
                            }
                        })
                        .response
                        .on_disabled_hover_text(crate::i18n::tr("Trees you open with File > Family trees are listed here"));
                    });
                    if ui.button(crate::i18n::tr("Tree title...")).on_hover_text(crate::i18n::tr("A name for this tree, shown in the window's title bar: Gilded Roots - McIntosh Family Tree")).clicked() {
                        self.x.title_edit = self.db.title.clone();
                        self.x.title_open = crate::winframe::ask("title_open");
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
                    if ui.button(crate::i18n::tr("Save a family record (plain text)...")).on_hover_text(crate::i18n::tr("Everyone in the tree as plain text, to read or print without any program. A copy is also written with every backup.")).clicked() {
                        self.save_family_record_pick();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("Back up now (data and photos)")).clicked() {
                        self.backup_now(true);
                        ui.close_menu();
                    }
                    ui.menu_button(crate::i18n::tr("Backups"), |ui| self.tools_backups(ui));
                    if ui.button(crate::i18n::tr("Your contact details (if this drive is lost)...")).on_hover_text(crate::i18n::tr("Your name, phone and email, written beside Gilded Roots on a USB drive so whoever finds it can reach you")).clicked() {
                        self.x.settings_page = crate::look::SETTINGS_PAGES.iter().position(|p| *p == "Tree, backups and microphone").unwrap_or(0);
                        self.x.settings_open = crate::winframe::ask("settings_open");
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("GEDCOM: import and export...")).on_hover_text(crate::i18n::tr("Bring in a tree from another program or website, or send yours out in every GEDCOM form")).clicked() {
                        self.x.ged_open = crate::winframe::ask("ged_open");
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Make a family website...")).on_hover_text(crate::i18n::tr("Web pages for every person, to put on a USB stick or send to relatives. Living people are left out.")).clicked() {
                        self.web_open();
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add(menu_item(crate::i18n::tr("Print..."), if MAC { "Cmd+P" } else { "Ctrl+P" })).on_hover_text(crate::i18n::tr("The Print window: what to print, the paper, and keeping living people private")).clicked() {
                        *act = Some(Action::PrintWindow);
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
                    if ui.button(crate::i18n::tr("Find and replace...")).on_hover_text(crate::i18n::tr("Change words in notes, names, places or fact details across the whole tree, seeing each one first")).clicked() {
                        self.x.nfr_open = crate::winframe::ask("nfr_open");
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Special letters (é, ñ, ß...)...")).on_hover_text(crate::i18n::tr("Accented letters and symbols to put into names and places")).clicked() {
                        self.x.letters_open = crate::winframe::ask("letters_open");
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add_enabled(self.sel.is_some(), menu_item(crate::i18n::tr("Edit person"), "Cmd+E")).clicked() {
                        *act = Some(Action::EditStart);
                        ui.close_menu();
                    }
                    let fam = self.shown_family();
                    if ui.add_enabled(fam.is_some(), egui::Button::new(crate::i18n::tr("Marriage..."))).on_hover_text(crate::i18n::tr("The couple on the Family tab: date, place, how it ended, events, notes and sources")).clicked() {
                        *act = fam.map(Action::Couple);
                        ui.close_menu();
                    }
                    if ui.add_enabled(self.sel.is_some(), egui::Button::new(crate::i18n::tr("Parents..."))).on_hover_text(crate::i18n::tr("Every set of parents, how each is related and how sure the link is")).clicked() {
                        *act = self.sel.map(Action::ParentsOf);
                        ui.close_menu();
                    }
                    if ui.add_enabled(self.sel.is_some(), egui::Button::new(crate::i18n::tr("Notes and sources..."))).on_hover_text(crate::i18n::tr("The notes and sources of a person and their marriages, in one place")).clicked() {
                        *act = self.sel.map(|i| Action::Papers(i, None));
                        ui.close_menu();
                    }
                    if ui.add_enabled(fam.is_some(), egui::Button::new(crate::i18n::tr("Swap husband and wife..."))).on_hover_text(crate::i18n::tr("For a family entered the wrong way round (the family on the Family tab)")).clicked() {
                        if let Some(f) = fam {
                            // the Family tab asks first, below the children
                            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("swap_ask"), f));
                            self.view = View::Family;
                        }
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("Find duplicates and merge...")).on_hover_text(crate::i18n::tr("People who may have been entered twice, side by side, to merge or leave")).clicked() {
                        self.dups = self.db.duplicate_pairs().into_iter().filter(|x| !self.dup_ignore.contains(&(x.0, x.1))).collect();
                        self.dup_open = crate::winframe::ask("dup_open");
                        ui.close_menu();
                    }
                    // here on every computer (on a Mac it is in the Gilded Roots menu too, as Mac
                    // programs have it)
                    ui.separator();
                    if ui.add(menu_item(crate::i18n::tr("Settings..."), if MAC { "Cmd+," } else { "Ctrl+," })).clicked() {
                        self.x.settings_open = crate::winframe::ask("settings_open");
                        ui.close_menu();
                    }
                });
                ui.menu_button(crate::i18n::tr("View"), |ui| {
                    if ui.add(menu_item(crate::i18n::tr("Fit chart to window"), "F5")).clicked() {
                        *act = Some(Action::Fit);
                        ui.close_menu();
                    }
                    ui.menu_button(crate::i18n::tr("Tree"), |ui| self.tree_view_list(ui, act));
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
                        if ui.button(crate::winsize::fill_label(crate::winsize::filled(ctx))).clicked() {
                            self.toggle_fill(ctx);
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
                        self.show_loc = crate::winframe::ask("show_loc");
                        ui.close_menu();
                    }
                });
                ui.menu_button(crate::i18n::tr("Add"), |ui| {
                    if ui.add(menu_item(crate::i18n::tr("Person..."), "Cmd+N")).clicked() {
                        *act = Some(Action::Add(Kind::Person));
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add_enabled(!has_f, menu_item(crate::i18n::tr("Father..."), "Cmd+Shift+P")).clicked() {
                        *act = Some(Action::Add(Kind::Father));
                        ui.close_menu();
                    }
                    if ui.add_enabled(!has_m, egui::Button::new(crate::i18n::tr("Mother..."))).clicked() {
                        *act = Some(Action::Add(Kind::Mother));
                        ui.close_menu();
                    }
                    if ui.add(menu_item(crate::i18n::tr("Spouse..."), "Cmd+Shift+S")).clicked() {
                        *act = Some(Action::Add(Kind::Spouse));
                        ui.close_menu();
                    }
                    if ui.add(menu_item(crate::i18n::tr("Child..."), "Cmd+Shift+C")).clicked() {
                        let fid = self.sel.and_then(|s| self.db.fams_of(s).first().copied());
                        *act = Some(Action::Add(Kind::Child(fid)));
                        ui.close_menu();
                    }
                    if ui.add_enabled(self.sel.is_some(), egui::Button::new(crate::i18n::tr("Brother or sister..."))).clicked() {
                        *act = Some(Action::Add(Kind::Sibling));
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("Another set of parents (adoptive, step...)...")).clicked() {
                        *act = Some(Action::Add(Kind::NewParent(true)));
                        ui.close_menu();
                    }
                });
                ui.menu_button(crate::i18n::tr("Lists"), |ui| self.tools_lists(ui, act));
                ui.menu_button(crate::i18n::tr("Search"), |ui| {
                    if ui.add(menu_item(crate::i18n::tr("Find a person..."), "F3")).clicked() {
                        self.find_open = crate::winframe::ask("find_open");
                        self.x.find_mode = 0;
                        ui.close_menu();
                    }
                    if ui.add(menu_item(crate::i18n::tr("Search everything..."), "Cmd+Shift+F")).clicked() {
                        self.x.sall_open = crate::winframe::ask("sall_open");
                        self.x.sall_focus = true;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Advanced search...")).on_hover_text(crate::i18n::tr("Find people by several things at once, such as born in Oregon between 1850 and 1880 with no burial place")).clicked() {
                        self.x.adv_open = crate::winframe::ask("adv_open");
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Find by ID number...")).clicked() {
                        self.find_open = crate::winframe::ask("find_open");
                        self.x.find_mode = 1;
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Find a couple...")).clicked() {
                        self.find_open = crate::winframe::ask("find_open");
                        self.x.find_mode = 2;
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add(menu_item(crate::i18n::tr("Go to home person"), "Home")).clicked() {
                        *act = Some(Action::GoHome);
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Home person...")).on_hover_text(crate::i18n::tr("Choose who the Home button and Home key go back to")).clicked() {
                        self.home_pick = crate::winframe::some("home_pick", String::new());
                        ui.close_menu();
                    }
                    if ui.add(menu_item(crate::i18n::tr("Back"), "Alt+Left")).on_hover_text(crate::i18n::tr("The person you were on before")).clicked() {
                        *act = Some(Action::Back);
                        ui.close_menu();
                    }
                    if ui.add(menu_item(crate::i18n::tr("Forward"), "Alt+Right")).clicked() {
                        *act = Some(Action::Forward);
                        ui.close_menu();
                    }
                });
                let r = ui.menu_button(crate::i18n::tr("Reports"), |ui| {
                    self.tools_reports(ui, act);
                    self.tools_window_item(ui, 1);
                });
                crate::tour::mark("menu:Reports", r.response.rect);
                // Tools: research, calculators and checks, then the tree and backups
                let r = ui.menu_button(crate::i18n::tr("Tools"), |ui| {
                    ui.menu_button(crate::i18n::tr("Research"), |ui| self.tools_research(ui, act));
                    ui.separator();
                    self.tools_calc(ui, act);
                    ui.separator();
                    self.tools_tree(ui, act);
                    self.tools_window_item(ui, 3);
                });
                crate::tour::mark("menu:Tools", r.response.rect);
                ui.menu_button(crate::i18n::tr("Help"), |ui| {
                    if ui.button(crate::i18n::tr("About Gilded Roots")).clicked() {
                        self.show_about = crate::winframe::ask("show_about");
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Check for a new version...")).clicked() {
                        self.check_for_new_version();
                        ui.close_menu();
                    }
                    if ui.button(crate::i18n::tr("Send feedback...")).on_hover_text(crate::i18n::tr("Report a problem, suggest an idea or ask a question, with pictures")).clicked() {
                        self.x.feedback = crate::winframe::some("feedback", crate::feedback::Feedback::new());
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
                            self.help_open = crate::winframe::ask("help_open");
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
                    if ui.button(crate::i18n::tr("Open-source licenses")).clicked() {
                        self.x.licenses_open = crate::winframe::ask("licenses_open");
                        ui.close_menu();
                    }
                    ui.separator();
                    if ui.add(menu_item(crate::i18n::tr("User guide"), if MAC { "Cmd+?" } else { "F1" })).clicked() {
                        self.help_open = crate::winframe::ask("help_open");
                        ui.close_menu();
                    }
                    ui.menu_button(crate::i18n::tr("Keyboard shortcuts"), |ui| {
                        for (k, d) in [
                            ("F1  (Mac: Cmd+?)", "User guide"),
                            ("Ctrl/Cmd+,", "Settings"),
                            ("Ctrl/Cmd+P", "Print what the tab shows"),
                            ("Ctrl/Cmd+Q", "Quit (Mac and Linux)"),
                            ("F2  or  Ctrl/Cmd+E", "Edit the selected person"),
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
                            ("Ctrl/Cmd+Shift+C / S / P", "Add a child, spouse or parent"),
                            ("Alt+Left / Alt+Right", "Back and forward through the people you visited"),
                            ("Space", "Start the tree with the highlighted person"),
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
