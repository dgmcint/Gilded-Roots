//! The Mac's own menu bar, at the top of the screen: the Gilded Roots menu (About, Settings, Hide,
//! Quit), File, Edit, View, Window and Help, the way every Mac program has them. The menus inside
//! the window stay as well, since they hold everything (Add, Search, Reports, Tools...).
//!
//! Only keys nothing else uses are given to the menu bar (Cmd+, Cmd+P Cmd+Q Cmd+W Cmd+H Cmd+M and
//! full screen): a Mac menu item with a key takes that key before the program sees it, so Cmd+C,
//! Cmd+V and Cmd+Z stay with the text boxes and the program, as now.
//!
//! On Windows and Linux this does nothing.

use super::*;

/// A command chosen from the Mac menu bar.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub(crate) fn run_command(app: &mut App, ctx: &egui::Context, id: &str, act: &mut Option<Action>) {
    match id {
        "about" => app.show_about = crate::winframe::ask("show_about"),
        "newversion" => app.check_for_new_version(),
        "settings" => app.x.settings_open = crate::winframe::ask("settings_open"),
        "quit" | "close" => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
        "trees" => app.x.trees_open = crate::winframe::ask("trees_open"),
        v if v.starts_with("recent:") => *act = Some(Action::OpenTree(v[7..].to_string())),
        "gedcom" => app.x.ged_open = crate::winframe::ask("ged_open"),
        "fill" => app.toggle_fill(ctx),
        "website" => app.web_open(),
        "arch_save" => app.save_archive_pick(),
        "record_save" => app.save_family_record_pick(),
        "record_rebuild" => app.rebuild_pick(),
        "arch_open" => app.open_archive_pick(),
        "title" => {
            app.x.title_edit = app.db.title.clone();
            app.x.title_open = crate::winframe::ask("title_open");
        }
        "backup" => {
            app.backup_now(true);
        }
        "backup_set" => app.x.backup_open = crate::winframe::ask("backup_open"),
        "backup_check" => app.run_verify(),
        "backup_restore" => app.restore_from_file(),
        "media_restore" => app.spawn_media_job(true),
        "media_find" => app.find_missing_pick(),
        "backup_folder" => open_folder(&data_dir().join("backups").join("x")),
        "replace" => app.x.nfr_open = crate::winframe::ask("nfr_open"),
        "letters" => app.x.letters_open = crate::winframe::ask("letters_open"),
        "edit_person" if app.sel.is_some() => *act = Some(Action::EditStart),
        "couple" => *act = app.shown_family().map(Action::Couple).or(act.take()),
        "parents_of" => *act = app.sel.map(Action::ParentsOf).or(act.take()),
        "papers" => *act = app.sel.map(|i| Action::Papers(i, None)).or(act.take()),
        "dups" => {
            app.dups = app.db.duplicate_pairs().into_iter().filter(|x| !app.dup_ignore.contains(&(x.0, x.1))).collect();
            app.dup_open = crate::winframe::ask("dup_open");
        }
        "fit" => *act = Some(Action::Fit),
        "where" => app.show_loc = crate::winframe::ask("show_loc"),
        v if v.starts_with("tree:") => {
            if let Ok(k) = v[5..].parse::<u8>() {
                *act = Some(Action::TreeView(k));
            }
        }
        "print" => {
            *act = Some(app.print_action())
        }
        "undo" => app.undo_action(),
        "redo" => app.redo_action(),
        "find" => app.find_open = crate::winframe::ask("find_open"),
        "advsearch" => app.x.adv_open = crate::winframe::ask("adv_open"),
        "searchall" => {
            app.x.sall_open = crate::winframe::ask("sall_open");
            app.x.sall_focus = true;
        }
        "jump" => {
            app.x.jump_open = crate::winframe::ask("jump_open");
            app.x.jump_q.clear();
            app.x.jump_sel = 0;
        }
        "guide" => app.help_open = crate::winframe::ask("help_open"),
        "owner" => {
            app.x.settings_page = crate::look::SETTINGS_PAGES.iter().position(|p| *p == "Tree, backups and microphone").unwrap_or(0);
            app.x.settings_open = crate::winframe::ask("settings_open");
        }
        "feedback" => app.x.feedback = crate::winframe::some("feedback", crate::feedback::Feedback::new()),
        "tour" => app.x.tour_list = true,
        "wiki" => ctx.open_url(egui::OpenUrl::new_tab("https://github.com/dgmcint/Gilded-Roots/wiki")),
        v if v.starts_with("view:") => {
            if let Some((_, view)) = TABS.iter().find(|(name, _)| *name == &v[5..]) {
                app.view = *view;
            }
        }
        _ => {}
    }
}

/// The tabs, as the View menu lists them.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const TABS: [(&str, View); 9] = [
    ("Home", View::Home),
    ("Family", View::Family),
    ("Trees", View::Pedigree),
    ("Person", View::Person),
    ("Memories", View::Memories),
    ("Person list", View::Table),
    ("Map", View::Map),
    ("Research", View::Research),
    ("DNA", View::Dna),
];

#[cfg(target_os = "macos")]
mod mac {
    use super::TABS;
    use eframe::egui;
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use muda::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
    use std::cell::RefCell;
    use std::sync::mpsc::{channel, Receiver};
    use std::sync::Mutex;

    struct Bar {
        menu: Menu,
        lang: String,
        /// The trees under Open recent: folder name and title.
        recent: Vec<(String, String)>,
        /// "Fill the screen", which becomes "Back to the size it was before" once it does.
        fill: MenuItem,
        filled: bool,
    }

    thread_local! {
        static BAR: RefCell<Option<Bar>> = const { RefCell::new(None) };
    }
    static EVENTS: Mutex<Option<Receiver<String>>> = Mutex::new(None);

    fn tr(s: &'static str) -> String {
        crate::i18n::tr(s).to_string()
    }

    fn item(id: &str, text: &str, key: Option<(Modifiers, Code)>) -> MenuItem {
        MenuItem::with_id(id, text, true, key.map(|(m, c)| Accelerator::new(Some(m), c)))
    }

    fn build(recent: &[(String, String)], filled: bool) -> muda::Result<(Menu, MenuItem)> {
        let cmd = Modifiers::SUPER;
        let sep = PredefinedMenuItem::separator;
        let app = Submenu::with_items(
            "Gilded Roots",
            true,
            &[
                &item("about", &tr("About Gilded Roots"), None),
                &item("newversion", &tr("Check for a new version..."), None),
                &sep(),
                &item("settings", &tr("Settings..."), Some((cmd, Code::Comma))),
                &sep(),
                &PredefinedMenuItem::services(None),
                &sep(),
                &PredefinedMenuItem::hide(None),
                &PredefinedMenuItem::hide_others(None),
                &PredefinedMenuItem::show_all(None),
                &sep(),
                &item("quit", &tr("Quit Gilded Roots"), Some((cmd, Code::KeyQ))),
            ],
        )?;
        // File > Open Recent: the trees opened lately, as Mac programs list recent documents
        let open_recent = Submenu::new(tr("Open recent"), !recent.is_empty());
        for (name, title) in recent {
            open_recent.append(&item(&format!("recent:{}", name), title, None))?;
        }
        let backups = Submenu::with_items(
            tr("Backups"),
            true,
            &[
                &item("backup_set", &tr("Backup settings..."), None),
                &item("backup_check", &tr("Check backups..."), None),
                &item("backup_restore", &tr("Restore from a dated backup..."), None),
                &item("record_rebuild", &tr("Rebuild a tree from a family record (last resort)..."), None),
                &item("media_restore", &tr("Restore missing photos and recordings"), None),
                &item("media_find", &tr("Find missing photos and files..."), None),
                &item("backup_folder", &tr("Open backups folder"), None),
            ],
        )?;
        let file = Submenu::with_items(
            tr("File"),
            true,
            &[
                &item("trees", &tr("Family trees..."), None),
                &open_recent,
                &item("title", &tr("Tree title..."), None),
                &sep(),
                &item("gedcom", &tr("GEDCOM: import and export..."), None),
                &item("website", &tr("Make a family website..."), None),
                &sep(),
                &item("arch_save", &tr("Save Family Tree Archive..."), None),
                &item("arch_open", &tr("Open Family Tree Archive..."), None),
                &item("record_save", &tr("Save a family record (plain text)..."), None),
                &sep(),
                &item("backup", &tr("Back up now (data and photos)"), None),
                &backups,
                &item("owner", &tr("Your contact details (if this drive is lost)..."), None),
                &sep(),
                &item("print", &tr("Print..."), Some((cmd, Code::KeyP))),
                &sep(),
                &item("close", &tr("Close Window"), Some((cmd, Code::KeyW))),
            ],
        )?;
        // Undo and Redo without keys here: Cmd+Z and Cmd+Shift+Z keep working as they do now,
        // in text boxes too.
        let edit = Submenu::with_items(
            tr("Edit"),
            true,
            &[
                &item("undo", &tr("Undo"), None),
                &item("redo", &tr("Redo"), None),
                &sep(),
                &item("replace", &tr("Find and replace..."), None),
                &item("letters", &tr("Special letters (é, ñ, ß...)..."), None),
                &item("edit_person", &tr("Edit person"), None),
                &item("couple", &tr("Marriage..."), None),
                &item("parents_of", &tr("Parents..."), None),
                &item("papers", &tr("Notes and sources..."), None),
                &item("dups", &tr("Find duplicates and merge..."), None),
                &sep(),
                &item("find", &tr("Find a person..."), None),
                &item("searchall", &tr("Search everything..."), None),
                &item("advsearch", &tr("Advanced search..."), None),
                &item("jump", &tr("Quick jump..."), None),
            ],
        )?;
        let view = Submenu::new(tr("View"), true);
        for (name, _) in TABS {
            view.append(&item(&format!("view:{}", name), crate::i18n::trv(name), None))?;
        }
        view.append(&sep())?;
        view.append(&item("fit", &tr("Fit chart to window"), None))?;
        let tree = Submenu::new(tr("Tree"), true);
        for (k, name) in crate::lines::TREE_VIEWS.iter().enumerate() {
            tree.append(&item(&format!("tree:{k}"), crate::i18n::trv(name), None))?;
        }
        view.append(&tree)?;
        view.append(&sep())?;
        let fill = item("fill", crate::winsize::fill_label(filled), None);
        view.append(&fill)?;
        view.append(&PredefinedMenuItem::fullscreen(None))?;
        view.append(&sep())?;
        view.append(&item("where", &tr("Where my tree is kept..."), None))?;
        let window = Submenu::with_items(
            tr("Window"),
            true,
            &[&PredefinedMenuItem::minimize(None), &PredefinedMenuItem::maximize(None), &sep(), &PredefinedMenuItem::bring_all_to_front(None)],
        )?;
        let help = Submenu::with_items(
            tr("Help"),
            true,
            &[&item("guide", &tr("Gilded Roots User Guide"), None), &item("tour", &tr("Guided tour (step-by-step lessons)"), None), &sep(), &item("feedback", &tr("Send feedback..."), None), &item("wiki", &tr("Gilded Roots on the web (wiki)"), None)],
        )?;
        // Gilded Roots has one window, so no "Show Tab Bar" or "Show All Tabs" in the View menu.
        if let Some(mtm) = objc2::MainThreadMarker::new() {
            #[allow(unused_unsafe)]
            unsafe {
                objc2_app_kit::NSWindow::setAllowsAutomaticWindowTabbing(false, mtm);
            }
        }
        let menu = Menu::with_items(&[&app, &file, &edit, &view, &window, &help])?;
        menu.init_for_nsapp();
        window.set_as_windows_menu_for_nsapp();
        help.set_as_help_menu_for_nsapp();
        Ok((menu, fill))
    }

    /// Put the menu bar up (again when the language or the recent trees change), and return the
    /// commands chosen.
    pub(crate) fn poll(ctx: &egui::Context, recent: Vec<(String, String)>, filled: bool) -> Vec<String> {
        let lang = crate::i18n::language();
        BAR.with(|b| {
            let mut b = b.borrow_mut();
            if b.as_ref().map_or(true, |bar| bar.lang != lang || bar.recent != recent) {
                if b.is_none() {
                    // menu clicks wake the program up, so they are seen at once
                    let (tx, rx) = channel();
                    if let Ok(mut g) = EVENTS.lock() {
                        *g = Some(rx);
                    }
                    let ctx = ctx.clone();
                    let tx = Mutex::new(tx);
                    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
                        let _ = tx.lock().map(|t| t.send(e.id.0.clone()));
                        ctx.request_repaint();
                    }));
                }
                if let Some(old) = b.take() {
                    old.menu.remove_for_nsapp();
                }
                if let Ok((menu, fill)) = build(&recent, filled) {
                    *b = Some(Bar { menu, lang: lang.clone(), recent: recent.clone(), fill, filled });
                }
            } else if let Some(bar) = b.as_mut().filter(|bar| bar.filled != filled) {
                bar.fill.set_text(crate::winsize::fill_label(filled));
                bar.filled = filled;
            }
        });
        let mut out = Vec::new();
        if let Ok(guard) = EVENTS.lock() {
            if let Some(rx) = guard.as_ref() {
                while let Ok(id) = rx.try_recv() {
                    out.push(id);
                }
            }
        }
        out
    }
}

impl App {
    /// Each frame: the Mac menu bar's chosen commands (nothing elsewhere).
    pub(crate) fn mac_menu(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        #[cfg(target_os = "macos")]
        for id in mac::poll(ctx, recent_others(&self.settings.recent_trees, &self.settings.current_tree).into_iter().map(|n| (n.clone(), self.settings.title_of(&n))).collect(), crate::winsize::filled(ctx)) {
            run_command(self, ctx, &id, act);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (ctx, act);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every Mac menu command does what it says, tested here on any computer.
    #[test]
    fn mac_menu_commands_work() {
        let mut app = App::for_test(crate::sample::sample_family());
        let ctx = egui::Context::default();
        let mut act = None;
        for (id, check) in [
            ("about", (|a: &App| a.show_about) as fn(&App) -> bool),
            ("settings", |a| a.x.settings_open),
            ("trees", |a| a.x.trees_open),
            ("gedcom", |a| a.x.ged_open),
            ("find", |a| a.find_open),
            ("searchall", |a| a.x.sall_open),
            ("advsearch", |a| a.x.adv_open),
            ("jump", |a| a.x.jump_open),
            ("guide", |a| a.help_open),
            ("tour", |a| a.x.tour_list),
            ("website", |a| a.x.web.is_some()),
            ("title", |a| a.x.title_open),
            ("backup_set", |a| a.x.backup_open),
            ("replace", |a| a.x.nfr_open),
            ("letters", |a| a.x.letters_open),
            ("dups", |a| a.dup_open),
            ("where", |a| a.show_loc),
        ] {
            run_command(&mut app, &ctx, id, &mut act);
            assert!(check(&app), "{id}");
        }
        for (name, view) in TABS {
            run_command(&mut app, &ctx, &format!("view:{name}"), &mut act);
            assert!(app.view == view, "{name}");
        }
        run_command(&mut app, &ctx, "tree:3", &mut act);
        assert!(matches!(act, Some(Action::TreeView(3))));
        run_command(&mut app, &ctx, "fit", &mut act);
        assert!(matches!(act, Some(Action::Fit)));
        run_command(&mut app, &ctx, "print", &mut act);
        assert!(act.is_some());
        run_command(&mut app, &ctx, "recent:Client tree", &mut act);
        assert!(matches!(act, Some(Action::OpenTree(ref n)) if n == "Client tree"));
        // the tab names are ones the program already translates
        for (name, _) in TABS {
            assert!(!crate::i18n::trv(name).is_empty());
        }
    }
}
