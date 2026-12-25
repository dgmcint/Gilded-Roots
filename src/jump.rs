//! Keyboard shortcuts and the quick-jump search.

use super::*;

impl App {
    /// Keys that work anywhere. On a Mac the top-row keys are brightness and volume unless fn is
    /// held, so help and full screen also have the usual Mac shortcuts.
    ///   F1 help   F2 edit person   F3 find   F4 quick jump   F5 fit chart   F6 next tab
    ///   F7 data checker   F8 research to-do   F9 places   F11 full screen   F12 history
    pub(crate) fn global_keys(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        use egui::{Key, Modifiers as M};
        let typing = ctx.wants_keyboard_input();
        let pressed = ctx.input_mut(|i| {
            let mut v: Vec<u8> = Vec::new();
            for (n, k) in [(1u8, Key::F1), (2, Key::F2), (3, Key::F3), (4, Key::F4), (5, Key::F5), (6, Key::F6), (7, Key::F7), (8, Key::F8), (9, Key::F9), (10, Key::F10), (11, Key::F11), (12, Key::F12)] {
                if i.consume_key(M::NONE, k) {
                    v.push(n);
                }
            }
            if i.consume_key(M::COMMAND | M::SHIFT, Key::Slash) || i.consume_key(M::COMMAND, Key::Questionmark) || i.consume_key(M::COMMAND | M::SHIFT, Key::Questionmark) {
                v.push(1);
            }
            // full screen is Ctrl+Cmd+F on a Mac (on other computers Ctrl+F would match this too,
            // and that is Find; they use F11)
            if MAC && i.consume_key(M::COMMAND | M::CTRL, Key::F) {
                v.push(11);
            }
            // Settings (Cmd+, on a Mac, Ctrl+, elsewhere), Print, and Quit (Ctrl+Q on Linux;
            // a Mac's Cmd+Q is handled by its own menu)
            if i.consume_key(M::COMMAND, Key::Comma) {
                v.push(100);
            }
            if i.consume_key(M::COMMAND, Key::P) {
                v.push(101);
            }
            if !cfg!(target_os = "windows") && i.consume_key(M::COMMAND, Key::Q) {
                v.push(102);
            }
            v
        });
        for n in pressed {
            match n {
                100 => self.x.settings_open = crate::winframe::toggle("settings_open", self.x.settings_open),
                101 => {
                    *act = Some(self.print_action())
                }
                102 => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                1 => self.help_open = crate::winframe::toggle("help_open", self.help_open),
                2 if self.sel.is_some() && self.editing.is_none() => *act = Some(Action::EditStart),
                3 => self.find_open = crate::winframe::ask("find_open"),
                4 => {
                    self.x.jump_open = !self.x.jump_open;
                    self.x.jump_q.clear();
                    self.x.jump_sel = 0;
                }
                5 if !typing => *act = Some(Action::Fit),
                6 => {
                    self.view = match self.view {
                        View::Family => View::Pedigree,
                        View::Pedigree | View::Descendants => View::Person,
                        View::Person | View::Gallery => View::Memories,
                        View::Memories | View::Charts => View::Table,
                        View::Table => View::Map,
                        View::Map => View::Research,
                        View::Research => View::Dna,
                        View::Dna => View::Home,
                        View::Home => View::Family,
                    }
                }
                7 => self.check_open = crate::winframe::ask("check_open"),
                8 => self.x.todo_open = crate::winframe::toggle("todo_open", self.x.todo_open),
                9 => self.x.places_open = crate::winframe::toggle("places_open", self.x.places_open),
                10 => self.x.notepad_open = crate::winframe::toggle("notepad_open", self.x.notepad_open),
                11 => {
                    let fs = ctx.input(|i| i.viewport().fullscreen.unwrap_or(false));
                    ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(!fs));
                }
                12 => self.x.history_open = crate::winframe::toggle("history_open", self.x.history_open),
                _ => {}
            }
        }
    }

    /// Everything quick jump can offer for the text typed so far: people first, then commands.
    pub(crate) fn jump_results(&self, q: &str) -> Vec<(String, String, Jump)> {
        let q = q.trim().to_lowercase();
        let words: Vec<&str> = q.split_whitespace().collect();
        let mut out: Vec<(String, String, Jump)> = Vec::new();
        let sel = self.sel;
        let mut cmds: Vec<(&str, Jump)> = vec![
            ("Go to home person", Jump::Act(Action::GoHome)),
            ("Add a new person", Jump::Act(Action::Add(Kind::Person))),
            ("Family view", Jump::View(View::Family)),
            ("Trees view (pedigree charts)", Jump::View(View::Pedigree)),
            ("Descendants view", Jump::View(View::Descendants)),
            ("Person page", Jump::View(View::Person)),
            ("Photos (Memories tab)", Jump::View(View::Gallery)),
            ("Fan chart and hourglass (Trees tab)", Jump::View(View::Charts)),
            ("Person list (everyone in a list)", Jump::View(View::Table)),
            ("Map of places", Jump::View(View::Map)),
            ("Memories: photos, stories, recordings, documents, notes", Jump::View(View::Memories)),
            ("Home: home person, on this day, to-do list, backup", Jump::View(View::Home)),
            ("Research: archived emails, scans, recordings, documents", Jump::View(View::Research)),
            ("DNA: ethnicity estimate and matches", Jump::View(View::Dna)),
            ("Write a story", Jump::Window("story")),
            ("Research to-do list", Jump::Window("todo")),
            ("Research notepad", Jump::Window("notepad")),
            ("Sticky notes", Jump::Window("stickies")),
            ("Search everything", Jump::Window("searchall")),
            ("Places", Jump::Window("places")),
            ("History of changes", Jump::Window("history")),
            ("Research journal", Jump::Window("journal")),
            ("Family statistics", Jump::Window("stats")),
            ("Tombstone calculator (birth from age at death)", Jump::Window("tomb")),
            ("Blank census forms", Jump::Window("census")),
            ("Report designer", Jump::Window("designer")),
            ("Family trees (switch or create)", Jump::Window("trees")),
            ("Historical events", Jump::Window("hist")),
            ("Save Family Tree Archive", Jump::Window("archive_save")),
            ("Save a family record (plain text)", Jump::Window("record_save")),
            ("Rebuild a tree from a family record (last resort)", Jump::Window("record_rebuild")),
            ("Find missing photos and files", Jump::Window("media_find")),
            ("Make a family website", Jump::Window("website")),
            ("Export GEDCOM 7", Jump::Window("ged7")),
            ("Open Family Tree Archive", Jump::Window("archive_open")),
            ("Backup settings", Jump::Window("backup")),
            ("Explore the sample family (practice)", Jump::Window("practice")),
            ("Saved versions (daily copies)", Jump::Window("versions")),
            ("Sources and repositories", Jump::Window("sources")),
            ("Data checker", Jump::Window("check")),
            ("Send feedback", Jump::Window("feedback")),
            ("Find duplicates", Jump::Window("dups")),
            ("Relationship calculator", Jump::Window("rel")),
            ("Home person (choose)", Jump::Window("home")),
            ("Renumber people", Jump::Window("renum")),
            ("Special letters: accents and symbols (é, ñ, ß, †)", Jump::Window("letters")),
            ("Find by ID number", Jump::Window("find_id")),
            ("Find a couple", Jump::Window("find_couple")),
            ("Groups: focus and filter", Jump::Window("groups")),
            ("Date calculator", Jump::Window("calc")),
            ("Find and replace (notes, names, places)", Jump::Window("nfr")),
            ("Fill in missing sex", Jump::Window("sexfill")),
            ("Soundex", Jump::Window("soundex")),
            ("GEDCOM: import and export", Jump::Window("gedcom")),
            ("Import a tree (GEDCOM, PAF, Ancestral Quest)", Jump::Window("import")),
            ("Export GEDCOM", Jump::Window("gedcom")),
            ("Advanced search", Jump::Window("adv")),
            ("Settings", Jump::Act(Action::OpenSettings(0))),
            ("Wallpaper", Jump::Act(Action::OpenSettings(0))),
            ("Tree title", Jump::Window("title")),
            ("Back up now", Jump::Window("backup_now")),
            ("Report: family group sheet", Jump::Act(Action::PrintFamily)),
            ("Report: ancestors", Jump::Act(Action::ReportAncestors)),
            ("Report: descendants", Jump::Act(Action::ReportDescendants)),
            ("Report: individual summary", Jump::Act(Action::ReportIndividual)),
            ("Report: family book", Jump::Act(Action::ReportBook)),
            ("Report: photo book", Jump::Act(Action::PhotoBook)),
            ("Report: pedigree chart (PDF)", Jump::Act(Action::RecordForm(0))),
            ("Report: family group record (PDF)", Jump::Act(Action::RecordForm(1))),
            ("Report: portrait pedigree (PDF)", Jump::Act(Action::RecordForm(2))),
            ("Report: portrait family (PDF)", Jump::Act(Action::RecordForm(3))),
            ("Report: DNA certificate (PDF)", Jump::Act(Action::DnaCertificate)),
            ("Report: clan heritage poster (PDF)", Jump::Act(Action::ClanPoster)),
            ("Report: wall chart", Jump::Act(Action::WallChart)),
            ("Report: ancestor book", Jump::Act(Action::ReportAncestorBook)),
            ("Report: descendant book", Jump::Act(Action::ReportDescendantBook)),
            ("Report: Register book (numbered descendants)", Jump::Act(Action::ReportRegister(false))),
            ("Report: NGSQ book (numbered descendants)", Jump::Act(Action::ReportRegister(true))),
            ("Report: birthdays and anniversaries", Jump::Act(Action::ReportBirthdays)),
            ("Report: family calendar", Jump::Act(Action::ReportCalendar)),
            ("Report: sources", Jump::Act(Action::ReportSources)),
            ("User guide / help", Jump::Window("help")),
            ("Fit chart to window", Jump::Act(Action::Fit)),
            ("Undo", Jump::Window("undo")),
            ("Redo", Jump::Window("redo")),
            ("Albums", Jump::Window("albums")),
        ];
        if let Some(i) = sel {
            cmds.push(("Edit this person", Jump::Act(Action::EditStart)));
            cmds.push(("Quick edit this person", Jump::Act(Action::QuickEdit(i))));
            if let Some(f) = self.db.fams_of(i).first() {
                cmds.push(("Marriage (date, place, events, notes)", Jump::Act(Action::Couple(*f))));
            }
            cmds.push(("Parents of this person", Jump::Act(Action::ParentsOf(i))));
            cmds.push(("Notes and sources of this person", Jump::Act(Action::Papers(i, None))));
            cmds.push(("Add father", Jump::Act(Action::AddFor(i, Kind::Father))));
            cmds.push(("Add mother", Jump::Act(Action::AddFor(i, Kind::Mother))));
            cmds.push(("Add spouse or partner", Jump::Act(Action::AddFor(i, Kind::Spouse))));
            cmds.push(("Add child", Jump::Act(Action::AddFor(i, Kind::Child(self.db.fams_of(i).first().copied())))));
            cmds.push(("Add brother or sister", Jump::Act(Action::AddFor(i, Kind::Sibling))));
            cmds.push(("Add a research task for this person", Jump::Window("todo_add")));
            cmds.push(("Add photos or documents", Jump::Act(Action::AttachFiles)));
        }
        // the lists and the trees, as many as there are
        let mut more: Vec<(String, String, Jump)> = Vec::new();
        for (i, (l, _)) in crate::lists::LISTS.iter().enumerate().filter(|(_, x)| self.settings.show_lds || !x.0.contains("LDS")) {
            let w = ["list0", "list1", "list2", "list3", "list4", "list5", "list6", "list7", "list8", "list9"].get(i).copied().unwrap_or("list0");
            more.push((format!("{}: {}", crate::i18n::tr("List"), crate::i18n::trv(l)), format!("list: {}", l), Jump::Window(w)));
        }
        for (k, l) in crate::lines::TREE_VIEWS.iter().enumerate() {
            more.push((format!("{}: {}", crate::i18n::tr("Tree"), crate::i18n::trv(l)), format!("tree: {}", l), Jump::Act(Action::TreeView(k as u8))));
        }
        for name in recent_others(&self.settings.recent_trees, &self.settings.current_tree) {
            more.push((format!("{}: {}", crate::i18n::tr("Open tree"), self.settings.title_of(&name)), format!("open tree: {} {}", self.settings.title_of(&name), tree_title(&name)).to_lowercase(), Jump::Act(Action::OpenTree(name))));
        }
        let hit = |hay: &str| words.iter().all(|w| hay.contains(w));
        if words.is_empty() {
            for b in self.db.bookmarks.iter().filter(|b| self.db.people.contains_key(b)) {
                out.push((format!("\u{2605} {}", self.db.label(*b)), "person".into(), Jump::Act(Action::Select(*b))));
            }
        }
        if !words.is_empty() {
            let mut people: Vec<(i32, u32, String)> = Vec::new();
            for (id, p) in &self.db.people {
                let l = life(p);
                let hay = format!("{} {} #{} {}", p.name.to_lowercase(), l, id, p.nick.to_lowercase());
                if hit(&hay) {
                    // names that start with what was typed come first
                    let score = if p.name.to_lowercase().starts_with(words[0]) { 0 } else { 1 };
                    people.push((score, *id, if l.is_empty() { p.name.clone() } else { format!("{}  ({})", p.name, l) }));
                }
            }
            people.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
            // A number typed on its own finds that ID number first.
            if words.len() == 1 {
                for (id, old) in self.db.find_by_number(words[0]).into_iter().rev() {
                    people.retain(|x| x.1 != id);
                    let tag = if old { format!("Old ID {}", words[0].trim_start_matches('#')) } else { format!("#{id}") };
                    people.insert(0, (0, id, format!("{}   {}", self.db.label(id), tag)));
                }
            }
            for (_, id, label) in people.into_iter().take(30) {
                out.push((label, "person".into(), Jump::Act(Action::Select(id))));
            }
        }
        // commands match in English and in the language shown, and are shown in that language
        for (label, j) in cmds {
            let shown = crate::i18n::trv(label).to_string();
            if words.is_empty() || hit(&label.to_lowercase()) || hit(&shown.to_lowercase()) {
                out.push((shown, "command".into(), j));
            }
        }
        for (shown, english, j) in more {
            if words.is_empty() || hit(&english.to_lowercase()) || hit(&shown.to_lowercase()) {
                out.push((shown, "command".into(), j));
            }
        }
        out
    }

    pub(crate) fn run_jump(&mut self, j: Jump, act: &mut Option<Action>) {
        match j {
            Jump::Act(a) => *act = Some(a),
            Jump::View(v) => {
                if v == View::Pedigree && self.settings.ped_mode == 3 {
                    self.settings.ped_mode = 0;
                }
                self.view = v
            }
            Jump::Window(w) => match w {
                "todo" => self.x.todo_open = crate::winframe::ask("todo_open"),
                "notepad" => self.x.notepad_open = crate::winframe::ask("notepad_open"),
                "stickies" => self.x.sticky_board_open = crate::winframe::ask("sticky_board_open"),
                "searchall" => {
                    self.x.sall_open = crate::winframe::ask("sall_open");
                    self.x.sall_focus = true;
                }
                "todo_add" => {
                    self.x.todo_open = crate::winframe::ask("todo_open");
                    self.view = View::Person;
                }
                "places" => self.x.places_open = crate::winframe::ask("places_open"),
                "history" => self.x.history_open = crate::winframe::ask("history_open"),
                "versions" => self.x.ver_open = crate::winframe::ask("ver_open"),
                "journal" => self.x.journal_open = crate::winframe::ask("journal_open"),
                "stats" => self.x.stats_open = crate::winframe::ask("stats_open"),
                "tomb" => self.open_tombstone(self.sel),
                "census" => self.x.census.open = crate::winframe::ask("census.open"),
                "designer" => self.x.designer_open = crate::winframe::ask("designer_open"),
                "trees" => self.x.trees_open = crate::winframe::ask("trees_open"),
                "hist" => self.x.hist_open = crate::winframe::ask("hist_open"),
                "archive_save" => self.save_archive_pick(),
                "record_save" => self.save_family_record_pick(),
                "record_rebuild" => self.rebuild_pick(),
                "media_find" => self.find_missing_pick(),
                "website" => self.web_open(),
                "ged7" => self.export7(false, false),
                "archive_open" => self.open_archive_pick(),
                "backup" => self.x.backup_open = crate::winframe::ask("backup_open"),
                "practice" => self.start_practice(),
                "story" => {
                    if let Some(s) = self.sel {
                        self.x.story = crate::winframe::some("story", StoryEdit { who: s, idx: None, title: String::new(), text: String::new() });
                    }
                }
                "sources" => self.src_open = crate::winframe::ask("src_open"),
                "check" => self.check_open = crate::winframe::ask("check_open"),
                "feedback" => self.x.feedback = crate::winframe::some("feedback", crate::feedback::Feedback::new()),
                "dups" => {
                    self.dups = self.db.duplicate_pairs().into_iter().filter(|x| !self.dup_ignore.contains(&(x.0, x.1))).collect();
                    self.dup_open = crate::winframe::ask("dup_open");
                }
                "rel" => self.rel_open = crate::winframe::ask("rel_open"),
                "home" => self.home_pick = crate::winframe::some("home_pick", String::new()),
                "letters" => self.x.letters_open = crate::winframe::ask("letters_open"),
                "albums" => {
                    self.view = View::Memories;
                    self.settings.mem_kind = crate::memories::ALBUMS;
                    self.x.album = None;
                }
                "groups" => self.x.groups_open = crate::winframe::ask("groups_open"),
                "calc" => self.x.calc_open = crate::winframe::ask("calc_open"),
                "nfr" => self.x.nfr_open = crate::winframe::ask("nfr_open"),
                "sexfill" => self.open_sexfill(),
                "soundex" => self.x.soundex_open = crate::winframe::ask("soundex_open"),
                w if w.starts_with("list") => {
                    if let Ok(i) = w[4..].parse::<usize>() {
                        let html = self.list_html(i);
                        self.open_print(html);
                    }
                }
                "find_id" => {
                    self.find_open = crate::winframe::ask("find_open");
                    self.x.find_mode = 1;
                }
                "find_couple" => {
                    self.find_open = crate::winframe::ask("find_open");
                    self.x.find_mode = 2;
                }
                "renum" => {
                    self.x.renum_open = crate::winframe::ask("renum_open");
                    self.x.renum_preview = None;
                }
                "import" => self.imp_open = crate::winframe::ask("imp_open"),
                "gedcom" => self.x.ged_open = crate::winframe::ask("ged_open"),
                "adv" => self.x.adv_open = crate::winframe::ask("adv_open"),
                "title" => self.x.title_open = crate::winframe::ask("title_open"),
                "backup_now" => self.backup_now(true),
                "export" => self.export(false),
                "help" => self.help_open = crate::winframe::ask("help_open"),
                "undo" => self.undo_action(),
                "redo" => self.redo_action(),
                _ => {}
            },
        }
    }

    /// Ctrl/Cmd+K: type a name or a command, arrows to choose, Enter to go.
    pub(crate) fn jump_window(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::K)) {
            self.x.jump_open = !self.x.jump_open;
            self.x.jump_q.clear();
            self.x.jump_sel = 0;
        }
        if !self.x.jump_open {
            return;
        }
        let mut q = self.x.jump_q.clone();
        let results = self.jump_results(&q);
        let n = results.len();
        let (down, up, enter, esc) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter),
                i.consume_key(egui::Modifiers::NONE, egui::Key::Escape),
            )
        });
        if down && n > 0 {
            self.x.jump_sel = (self.x.jump_sel + 1).min(n - 1);
        }
        if up {
            self.x.jump_sel = self.x.jump_sel.saturating_sub(1);
        }
        let mut pick: Option<usize> = if enter && n > 0 { Some(self.x.jump_sel.min(n - 1)) } else { None };
        let mut close = esc;
        let cur = self.x.jump_sel;
        crate::look::window_of("jump_open", crate::look::wtitle(crate::i18n::tr("Quick jump")))
            .title_bar(false)
            .collapsible(false)
            .resizable(false)
            .fixed_size([520.0, 0.0])
            .anchor(Align2::CENTER_TOP, [0.0, 70.0])
            .order(egui::Order::Foreground)
            .show(ctx, |ui| {
                let r = ui.add(egui::TextEdit::singleline(&mut q).hint_text(crate::i18n::tr("Type a name, a year, an ID, or what you want to do...")).desired_width(f32::INFINITY).font(egui::TextStyle::Heading));
                r.request_focus();
                ui.add_space(4.0);
                // as tall as the results, up to 380 points; then it scrolls
                egui::ScrollArea::vertical().max_height(380.0).min_scrolled_height(380.0).show(ui, |ui| {
                    let mut last_kind = String::new();
                    for (k, (label, kind, _)) in results.iter().enumerate() {
                        if *kind != last_kind {
                            ui.label(RichText::new(if kind == "person" { crate::i18n::tr("People") } else { crate::i18n::tr("Commands") }).small().weak());
                            last_kind = kind.clone();
                        }
                        let rr = ui.selectable_label(k == cur, RichText::new(label.as_str()).size(15.0));
                        if k == cur {
                            rr.scroll_to_me(None);
                        }
                        if rr.clicked() {
                            pick = Some(k);
                        }
                    }
                    if results.is_empty() {
                        ui.label(RichText::new(crate::i18n::tr("Nothing matches.")).italics().weak());
                    }
                });
                ui.label(RichText::new(crate::i18n::tr("Up/Down to choose, Enter to go, Esc to close")).small().weak());
            });
        if q != self.x.jump_q {
            self.x.jump_sel = 0;
        }
        self.x.jump_q = q;
        if let Some(k) = pick {
            let mut results = results;
            let (_, _, j) = results.swap_remove(k);
            self.x.jump_open = false;
            self.run_jump(j, act);
        } else if close {
            self.x.jump_open = false;
        }
        let _ = &mut close;
    }
}
