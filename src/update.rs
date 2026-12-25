//! The frame loop: draws the whole program each frame.

use super::*;


impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // A tree opened or imported later may have Japanese, Chinese or Korean names.
        if crate::i18n::asian_check_due(ctx.input(|i| i.time)) && self.db.people.values().any(|p| crate::i18n::has_asian(&p.name)) {
            crate::i18n::add_asian_fonts(ctx);
        }
        self.frame(ctx);
        // a fact type made up (or forgotten) in a fact picker this frame
        if let Some((new, name)) = ctx.data_mut(|d| d.remove_temp::<(bool, String)>(egui::Id::new("kind_change"))) {
            if new {
                if !self.db.fact_types.contains(&name) {
                    self.db.fact_types.push(name);
                }
            } else {
                self.db.fact_types.retain(|k| *k != name);
            }
            self.dirty = true;
        }
    }

    /// Clear to nothing when the window is see-through, so the desktop shows behind.
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        if crate::settings::see_through_now(&self.settings) {
            [0.0; 4]
        } else {
            // (opaque, also when the panels are see-through over a wallpaper)
            let p = visuals.panel_fill;
            Color32::from_rgb(p.r(), p.g(), p.b()).to_normalized_gamma_f32()
        }
    }
}

impl App {
    /// What the Print window picks to start with, for the tab that is open (see `print_item` in reports.rs).
    pub(crate) fn print_pick_here(&self) -> usize {
        match self.view {
            View::Pedigree => match self.settings.ped_mode {
                3 => 1,
                1 => 2,
                2 => 3,
                8 => 9,
                _ => 0,
            },
            View::Descendants => 1,
            View::Charts => 2,
            View::Family => 4,
            View::Person => 7,
            _ => 0,
        }
    }

    /// Kept for the places that print straight away: the Print window.
    pub(crate) fn print_action(&self) -> Action {
        Action::PrintWindow
    }

    /// Draws the whole program once. This is the body of the frame loop; tests call it
    /// without a window to time how long each screen takes to draw.
    pub(crate) fn frame(&mut self, ctx: &egui::Context) {
        // Automatic: light or dark as the computer is set, changing when it changes
        if self.settings.auto_dark {
            if let Some(t) = ctx.system_theme() {
                let want = t == egui::Theme::Dark;
                if want != self.settings.dark {
                    self.settings.set_dark(want);
                    apply_theme(ctx, &self.settings);
                    save_settings(&self.settings);
                }
            }
        }
        // light or dark may be chosen somewhere that cannot repaint the colours itself (the floating
        // toolbar on the Trees tab)
        if (ctx.theme() == egui::Theme::Dark) != self.settings.dark {
            apply_theme(ctx, &self.settings);
        }
        crate::look::note_screen(ctx);
        paint_glass_backdrop(ctx, &self.settings);
        crate::wallpaper::paint(ctx, &self.settings);
        let mut act: Option<Action> = None;
        self.type_pending_letter(ctx);
        crate::views::CHART_SPEED.store((self.settings.chart_speed.clamp(0.1, 2.0) * 100.0) as u32, Ordering::Relaxed);
        crate::views::CHART_HOLD.store(self.settings.chart_hold, Ordering::Relaxed);
        NAME_STYLE.store(self.settings.name_style, Ordering::Relaxed);
        DATE_STYLE.store(self.settings.date_style, Ordering::Relaxed);
        PAPER_A4.store(self.settings.paper_a4, Ordering::Relaxed);
        REPORT_FONT.store(self.settings.report_font, Ordering::Relaxed);
        MAP_STYLE.store(self.settings.map_style, Ordering::Relaxed);
        let rgb = |c: [u8; 3]| (c[0] as u32) << 16 | (c[1] as u32) << 8 | c[2] as u32;
        APP_BG.store(rgb(self.settings.bg), Ordering::Relaxed);
        APP_ACCENT.store(rgb(self.settings.accent), Ordering::Relaxed);
        let scale = self.settings.ui_scale.clamp(0.7, 2.0);
        if (ctx.zoom_factor() - scale).abs() > 0.001 {
            ctx.set_zoom_factor(scale);
        }
        // egui's default (0.3 s) is quicker than most people double-click, especially on a Mac.
        ctx.options_mut(|o| {
            if o.input_options.max_double_click_delay < 0.5 {
                o.input_options.max_double_click_delay = 0.5;
            }
        });

        self.menu_bar(ctx, &mut act);
        if self.x.practice.is_some() {
            let mut leave = false;
            egui::TopBottomPanel::top("practice").frame(egui::Frame::default().fill(Color32::from_rgb(196, 152, 40)).inner_margin(egui::Margin::symmetric(10.0, 6.0))).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(crate::i18n::tr("Practice mode: you are exploring the made-up sample family. Nothing here is saved, and your own tree is safe.")).color(Color32::BLACK).strong());
                    let r = ui.button(crate::i18n::tr("Back to my tree"));
                    crate::tour::mark("practice_back", r.rect);
                    if r.clicked() {
                        leave = true;
                    }
                    if self.x.tour.is_none() && ui.button(crate::i18n::tr("Guided tour")).clicked() {
                        self.x.tour_list = true;
                    }
                });
            });
            if leave {
                self.end_practice();
            }
        }
        // the window's title bar: Gilded Roots, and the tree's title when it has one
        {
            let t = if !self.db.title.trim().is_empty() {
                format!("Gilded Roots - {}", self.db.title.trim())
            } else if !self.settings.current_tree.is_empty() {
                format!("Gilded Roots - {}", self.settings.current_tree)
            } else {
                "Gilded Roots".to_string()
            };
            if t != self.x.win_title {
                ctx.send_viewport_cmd(egui::ViewportCommand::Title(t.clone()));
                self.x.win_title = t;
            }
        }
        if self.x.title_open {
            let mut open = true;
            let mut done = false;
            crate::look::window_of("title_open", crate::look::wtitle(crate::i18n::tr("Tree title"))).id(egui::Id::new("tree_title_win")).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label(crate::i18n::tr("A name for this tree, shown in the window's title bar and on the Home tab."));
                let r = ui.add(egui::TextEdit::singleline(&mut self.x.title_edit).hint_text(crate::i18n::tr("e.g. McIntosh Family Tree")).desired_width(320.0));
                // the typing goes straight into the box when the window opens
                let fid = egui::Id::new("tree_title_focused");
                if !ui.ctx().data(|d| d.get_temp::<bool>(fid).unwrap_or(false)) {
                    r.request_focus();
                    ui.ctx().data_mut(|d| d.insert_temp(fid, true));
                }
                let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(crate::i18n::tr("Save")).clicked() || enter {
                        done = true;
                    }
                    if ui.button(crate::i18n::tr("Cancel")).clicked() {
                        self.x.title_open = false;
                    }
                });
            });
            if done || !open || !self.x.title_open {
                ctx.data_mut(|d| d.remove::<bool>(egui::Id::new("tree_title_focused")));
            }
            if done {
                let t = self.x.title_edit.trim().to_string();
                if t != self.db.title {
                    self.db.title = t;
                    self.dirty = true;
                }
                self.x.title_open = false;
            }
            if !open {
                self.x.title_open = false;
            }
        }
        if let Some(p) = ctx.input(|i| i.pointer.latest_pos()) {
            self.x.last_pointer = p;
        }
        // a person double-clicked on a tree: start the tree with them, or open their page
        if let Some((pid, at)) = self.x.dbl_pick {
            let mut keep = true;
            let mut choice: Option<Action> = None;
            let area = egui::Area::new(egui::Id::new("tree_dbl_pick")).order(egui::Order::Foreground).fixed_pos(at + egui::vec2(8.0, 8.0)).show(ctx, |ui| {
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.set_min_width(250.0);
                    ui.label(egui::RichText::new(self.db.label(pid)).strong());
                    ui.separator();
                    if ui.button(crate::i18n::tr("Start the tree with them (first generation)")).clicked() {
                        choice = Some(Action::Select(pid));
                    }
                    if ui.button(crate::i18n::tr("Open their page")).clicked() {
                        choice = Some(Action::Open(pid));
                    }
                    ui.separator();
                    let mut always = false;
                    ui.horizontal(|ui| {
                        ui.label(egui::RichText::new(crate::i18n::tr("Always:")).small().weak());
                        if ui.small_button(crate::i18n::tr("start the tree")).on_hover_text(crate::i18n::tr("Double-click always starts the tree with the person. Change it in Settings > Charts")).clicked() {
                            self.settings.tree_dbl = 1;
                            always = true;
                            choice = Some(Action::Select(pid));
                        }
                        if ui.small_button(crate::i18n::tr("open the page")).on_hover_text(crate::i18n::tr("Double-click always opens the person's page. Change it in Settings > Charts")).clicked() {
                            self.settings.tree_dbl = 2;
                            always = true;
                            choice = Some(Action::Open(pid));
                        }
                    });
                    if always {
                        save_settings(&self.settings);
                    }
                });
            });
            if choice.is_some() {
                act = choice;
                keep = false;
            } else if ctx.input(|i| i.key_pressed(egui::Key::Escape)) || (ctx.input(|i| i.pointer.any_pressed()) && !area.response.contains_pointer()) {
                keep = false;
            }
            if !keep {
                self.x.dbl_pick = None;
            }
        }
        if let Some(on) = self.x.fs_cmd.take() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
        }
        if self.x.chart_only {
            // left some other way (Esc, the green button, F11): the toolbars come back
            let fs = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
            if fs {
                self.x.chart_only_seen = true;
            } else if self.x.chart_only_seen {
                self.x.chart_only = false;
            }
            if ctx.input(|i| i.key_pressed(egui::Key::Escape)) && !self.find_open && !self.x.settings_open {
                act = Some(Action::ChartOnly(false));
            }
        }
        if self.settings.tb_main && !self.x.chart_only {
            egui::TopBottomPanel::top("main_toolbar").show(ctx, |ui| {
                ui.add_space(2.0);
                self.main_toolbar(ui, &mut act);
                ui.add_space(1.0);
            });
        }
        egui::TopBottomPanel::top("tabs").show(ctx, |ui| {
            ui.horizontal(|ui| {
                for (v, l) in [(View::Home, "Home"), (View::Family, "Family"), (View::Pedigree, "Trees"), (View::Person, "Person"), (View::Memories, "Memories"), (View::Table, "Person list"), (View::Map, "Map"), (View::Research, "Research"), (View::Dna, "DNA")] {
                    let mut t = RichText::new(crate::i18n::trv(l)).size(16.0);
                    if self.view == v {
                        t = t.strong();
                    }
                    let r = ui.selectable_label(self.view == v, t);
                    crate::tour::mark(match v { View::Family => "tab:Family", View::Pedigree => "tab:Pedigree", View::Descendants => "tab:Descendants", View::Person => "tab:Individual", View::Memories => "tab:Memories", View::Charts => "tab:Charts", View::Table => "tab:People", View::Map => "tab:Map", View::Research => "tab:Research", View::Home => "tab:Home", _ => "tab:DNA" }, r.rect);
                    if r.clicked() {
                        self.view = v;
                    }
                }
            });
        });

        if self.settings.tb_tab && self.has_tab_toolbar() && !self.x.chart_only {
            egui::TopBottomPanel::top("tab_toolbar").show(ctx, |ui| {
                ui.add_space(1.0);
                self.tab_toolbar(ui, &mut act);
                ui.add_space(1.0);
            });
        }

        if let Some(err) = self.save_error.clone() {
            egui::TopBottomPanel::top("save_err").show(ctx, |ui| {
                ui.colored_label(
                    Color32::from_rgb(225, 70, 70),
                    crate::i18n::trf("Your latest changes could not be saved: {}. Your tree is still open in the app and it will keep trying. Free up space or fix the folder, and use File > GEDCOM: import and export now to keep a copy.", &["Your latest changes could not be saved: ", ". Your tree is still open in the app and it will keep trying. Free up space or fix the folder, and use File > GEDCOM: import and export now to keep a copy."], std::slice::from_ref(&(err))),
                );
            });
        }
        let mut dismiss = false;
        if let Some(n) = self.notice.clone() {
            egui::TopBottomPanel::top("notice").show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.colored_label(Color32::from_rgb(230, 170, 40), n.as_str());
                    if ui.button(crate::i18n::tr("Dismiss")).clicked() {
                        dismiss = true;
                    }
                });
            });
        }
        if dismiss {
            self.notice = None;
        }

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                let msg = if self.status.is_empty() {
                    "For help, press F1. Double-click a person to open their page."
                } else {
                    self.status.as_str()
                };
                ui.label(msg);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.save_error.is_some() {
                        ui.colored_label(Color32::from_rgb(225, 70, 70), "NOT SAVED");
                    } else if self.dirty {
                        ui.label(crate::i18n::tr("Saving..."));
                    } else if let Some(t) = self.last_saved {
                        ui.label(crate::i18n::trf("Saved {}", &["Saved ", ""], &[(ago(t.elapsed())).to_string()]));
                    } else {
                        ui.label(crate::i18n::tr("All changes saved"));
                    }
                });
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            let ok = self.sel.map(|s| self.db.people.contains_key(&s)).unwrap_or(false);
            if !ok {
                self.welcome(ui, &mut act);
                return;
            }
            // the old Charts tab: the fan chart and hourglass are on the Trees tab now, and the
            // lifespans on a person's Timeline tab
            // the old Descendants tab is a choice on the Trees tab now
            if self.view == View::Descendants {
                self.view = View::Pedigree;
                self.settings.ped_mode = 3;
            }
            if self.view == View::Charts {
                if self.x.chart == ChartKind::Lifespans {
                    self.view = View::Person;
                    self.settings.person_tab = "timeline".to_string();
                    self.settings.tl_mode = 1;
                } else {
                    self.view = View::Pedigree;
                    if !matches!(self.settings.ped_mode, 1 | 2) {
                        self.settings.ped_mode = 1;
                    }
                }
            }
            match self.view {
                View::Pedigree if matches!(self.settings.ped_mode, 3 | 6) => self.descendants(ui, &mut act),
                View::Pedigree if matches!(self.settings.ped_mode, 4 | 5) => self.line_chart(ui, &mut act),
                View::Pedigree if self.settings.ped_mode == 7 => self.bowtie_chart(ui, &mut act),
                View::Pedigree if self.settings.ped_mode == 8 => self.fanclub_chart(ui, &mut act),
                View::Pedigree if self.settings.ped_mode != 0 => self.charts_view(ui, &mut act),
                View::Pedigree => self.pedigree(ui, &mut act),
                View::Family => self.family_view(ui, &mut act),
                View::Descendants => self.descendants(ui, &mut act),
                View::Person => self.person_view(ui, &mut act),
                View::Gallery => self.gallery_view(ui, &mut act),
                View::Charts => self.charts_view(ui, &mut act),
                View::Table => self.table_view(ui, &mut act),
                View::Map => self.map_view(ui, &mut act),
                View::Memories => self.memories_view(ui, &mut act),
                View::Dna => self.dna_view(ui, &mut act),
                View::Research => self.research_view(ui, &mut act),
                View::Home => self.home_view(ui, &mut act),
            }
        });

        // Leaving a person (or the Person tab) while editing: keep, discard or stay.
        if let Some(e) = &self.editing {
            let leaving = self.view != View::Person || self.sel != Some(e.id);
            if leaving {
                let changed = serde_json::to_string(&self.db).map(|c| c != e.snapshot).unwrap_or(true);
                if !changed {
                    self.editing = None;
                } else {
                    let name = self.db.people.get(&e.id).map(display_name).unwrap_or_default();
                    let mut choice = 0u8;
                    egui::Area::new(egui::Id::new("leave_edit_block")).order(egui::Order::Foreground).fixed_pos(pos2(0.0, 0.0)).show(ctx, |ui| {
                        let r = ctx.screen_rect();
                        ui.allocate_rect(r, Sense::click_and_drag());
                        ui.painter().rect_filled(r, 0.0_f32, Color32::from_black_alpha(110));
                    });
                    crate::look::window(crate::look::wtitle(crate::i18n::tr("Unsaved changes"))).collapsible(false).resizable(false).order(egui::Order::Tooltip).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
                        ui.set_max_width(380.0);
                        ui.label(crate::i18n::trf("You have changed {} and not pressed Save.", &["You have changed ", " and not pressed Save."], std::slice::from_ref(&(name))));
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            if ui.button(crate::i18n::tr("Save")).clicked() {
                                choice = 1;
                            }
                            if ui.button(crate::i18n::tr("Discard changes")).clicked() {
                                choice = 2;
                            }
                            if ui.button(crate::i18n::tr("Keep editing")).clicked() {
                                choice = 3;
                            }
                        });
                    });
                    match choice {
                        1 => {
                            self.editing = None;
                            self.dirty = true;
                        }
                        2 => {
                            if let Some(e) = self.editing.take() {
                                self.load_snapshot(e.snapshot);
                                self.dirty = true;
                            }
                        }
                        3 => {
                            if let Some(e) = &self.editing {
                                self.sel = Some(e.id);
                            }
                            self.view = View::Person;
                        }
                        _ => {}
                    }
                }
            }
        }

        self.global_keys(ctx, &mut act);
        self.mac_menu(ctx, &mut act);
        self.help_window(ctx);

        self.jump_window(ctx, &mut act);
        self.doc_window(ctx);
        self.album_ask(ctx);
        if let Some((p, t)) = self.x.pdf_req.take() {
            match pdfview::PdfView::open(&p, &t) {
                Ok(v) => self.x.pdf = crate::winframe::some("pdf", v),
                Err(e) => {
                    self.status = crate::i18n::trf("{} Opening it in your PDF app instead.", &["", " Opening it in your PDF app instead."], std::slice::from_ref(&(e)));
                    open_path(&p);
                }
            }
        }
        if let Some(v) = self.x.pdf.as_mut() {
            if !v.show(ctx) {
                self.x.pdf = None;
            }
        }
        self.todo_window(ctx, &mut act);
        self.notepad_window(ctx);
        self.sticky_window(ctx, &mut act);
        self.search_all_window(ctx, &mut act);
        self.places_window(ctx, &mut act);
        self.adv_search_window(ctx, &mut act);
        self.tombstone_window(ctx);
        self.census_window(ctx);
        self.history_window(ctx);
        self.archive_windows(ctx);
        self.web_window(ctx);
        self.gedcom_window(ctx);
        self.print_window(ctx, &mut act);
        self.focus_ring(ctx);
        self.journal_window(ctx, &mut act);
        self.history_events_window(ctx);
        self.stats_window(ctx, &mut act);
        self.trees_window(ctx);
        self.designer_window(ctx);
        self.wallchart_window(ctx);
        self.file_drop(ctx);
        self.new_version_window(ctx);
        self.feedback_window(ctx);
        self.record_form_window(ctx);
        self.dna_certificate_window(ctx);
        self.clan_poster_window(ctx);
        self.media_info_window(ctx);
        self.story_window(ctx);
        self.media_folders_check();
        self.media_folders_window(ctx);
        self.media_folders_question(ctx);
        self.import_window(ctx);
        self.settings_window(ctx, &mut act);
        if self.x.tidy_pending && self.media_job.is_none() {
            self.tidy_media();
        }
        self.versions_window(ctx);
        self.renumber_window(ctx);
        self.person_windows(ctx, &mut act);

        self.review_window(ctx);
        self.import_merge_window(ctx);
        self.letters_window(ctx);
        self.groups_window(ctx, &mut act);
        self.tools_window(ctx, &mut act);
        self.tools_windows(ctx);
        self.notes_replace_window(ctx, &mut act);
        self.sexfill_window(ctx, &mut act);
        self.family_windows(ctx, &mut act);
        self.record_files_window(ctx);
        self.source_windows(ctx, &mut act);

        self.file_windows(ctx);

        self.relationship_window(ctx);

        if self.view == View::Person {
            if let Some(id) = self.sel {
                self.ensure_previews(id);
            }
        }
        if matches!(self.view, View::Gallery | View::Memories | View::Person) && self.missing_previews(4) {
            // new previews were made: draw again straight away (and make the next few), so new
            // photos appear without having to leave the tab and come back
            ctx.request_repaint();
        }
        self.viewer(ctx);
        self.slideshow_window(ctx);

        self.check_windows(ctx, &mut act);

        self.question_dialog(ctx);

        self.frame_keys(ctx, &mut act);

        if let Some(a) = &act {
            self.tour_saw(a);
        }
        if let Some(a) = act {
            self.apply_action(a);
        }

        let changed = ctx.input(|i| {
            i.pointer.any_released()
                || i.events.iter().any(|e| matches!(e, egui::Event::Text(_) | egui::Event::Key { pressed: true, .. }))
        });
        // Whether the clicks or typing changed anything is checked once they pause: on a big
        // tree that check takes a moment, too long to repeat on every keystroke.
        let now = std::time::Instant::now();
        if changed {
            self.x.track_at = Some(now + std::time::Duration::from_millis(250));
            ctx.request_repaint_after(std::time::Duration::from_millis(300));
        }
        if self.x.track_at.is_some_and(|t| now >= t) {
            self.x.track_at = None;
            if self.track() {
                self.dirty = true;
            }
            self.backup_if_due(ctx.input(|i| i.time));
        } else if self.x.track_at.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(300));
        }
        if !self.x.sized {
            self.x.sized = true;
            if self.settings.win_max {
                self.x.win_size.start_filled(ctx.input(|i| i.time));
            }
            if self.settings.win.is_none() {
                if let Some(m) = ctx.input(|i| i.viewport().monitor_size) {
                    if m.x > 100.0 && m.y > 100.0 {
                        let w = (m.x * 0.85).clamp(800.0, 1800.0);
                        let h = (m.y * 0.85).clamp(560.0, 1200.0);
                        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(w, h)));
                        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(pos2((m.x - w) / 2.0, ((m.y - h) / 2.0).max(24.0))));
                    }
                }
            }
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            if let Some((size, big)) = self.x.win_size.to_keep(ctx) {
                self.settings.win = Some(size);
                self.settings.win_max = big;
            } else {
                self.settings.win_max = crate::winsize::filled(ctx);
            }
            save_settings(&self.settings);
        }
        self.note_window_size(ctx);
        self.poll_save();
        if ctx.input(|i| i.viewport().close_requested()) && (self.dirty || self.x.track_at.is_some() || self.x.save_job.is_some()) {
            if self.persist() {
                self.dirty = false;
            } else if !self.close_warned {
                self.close_warned = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                self.status = crate::i18n::tr("Your latest changes could not be saved, so the app was not closed. Fix the problem shown in red, or export a GEDCOM copy first. Close again to quit anyway.").to_string();
            }
        }
        if self.dirty && self.x.track_at.is_none() && std::time::Instant::now() >= self.next_save {
            self.autosave();
        }
        if self.x.save_job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        // back from another program (Finder, say): files may have been copied in meanwhile
        let focused = ctx.input(|i| i.viewport().focused.unwrap_or(true));
        if focused && !self.x.was_focused && self.startup_done {
            self.look_for_files_again(false);
        }
        self.x.was_focused = focused;
        if !self.startup_done {
            self.startup_done = true;
            self.look_for_files_again(true);
            self.spawn_media_job(false);
            // for testing the Import options window without a file picker
            if let Some(p) = std::env::var_os("GILDED_ROOTS_TEST_IMPORT") {
                self.open_import(Path::new(&p));
            }
        }
        self.poll_media_job();
        if self.media_job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(500));
        }
        ctx.request_repaint_after(std::time::Duration::from_secs(if self.save_error.is_some() { 3 } else { 10 }));
        self.note_text_focus(ctx);
        self.tour_frame(ctx);
    }
}
