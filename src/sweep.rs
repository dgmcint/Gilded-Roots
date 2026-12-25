//! Every command and every page, one after another, on the sample family: none may stop the
//! program. `cargo test sweep -- --ignored --nocapture` (it takes a few minutes).

#![cfg(test)]
use super::*;

fn frames(app: &mut App, ctx: &egui::Context, n: usize) {
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1500.0, 950.0))), ..Default::default() };
    for _ in 0..n {
        let _ = ctx.run(input(), |c| app.frame(c));
    }
}

#[test]
#[ignore]
fn sweep_every_command_and_page() {
    // (away from the real folders)
    let home = std::env::temp_dir().join(format!("gr-sweep-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    std::env::set_var("HOME", &home);
    std::env::set_var("XDG_DATA_HOME", home.join("data"));
    std::env::set_var("XDG_CONFIG_HOME", home.join("config"));
    let ctx = egui::Context::default();
    let mut app = App::for_test(crate::sample::sample_family());
    app.settings.report_browser = true;
    app.sel = app.db.people.keys().copied().find(|k| app.db.people[k].media.is_empty()).or(app.sel);
    let mut bad: Vec<String> = Vec::new();
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let mut step = |name: String, app: &mut App, f: &mut dyn FnMut(&mut App)| {
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            f(app);
            frames(app, &ctx, 4);
        }));
        if let Err(e) = r {
            let why = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
            bad.push(format!("{name}: {why}"));
        }
    };
    frames(&mut app, &ctx, 3);
    // pages
    for v in [View::Home, View::Family, View::Pedigree, View::Descendants, View::Person, View::Gallery, View::Charts, View::Table, View::Map, View::Memories, View::Dna, View::Research] {
        step(format!("page {}", v as u8), &mut app, &mut |a| a.view = v);
    }
    for m in 0..9u8 {
        step(format!("tree {m}"), &mut app, &mut |a| {
            a.view = View::Pedigree;
            a.settings.ped_mode = m;
        });
    }
    for s in 0..6u8 {
        step(format!("pedigree style {s}"), &mut app, &mut |a| {
            a.view = View::Pedigree;
            a.settings.ped_mode = 0;
            a.settings.ped_style = s;
        });
    }
    for t in ["facts", "sources", "memories", "timeline", "notes", "research", "ordinances"] {
        step(format!("person tab {t}"), &mut app, &mut |a| {
            a.view = View::Person;
            a.settings.person_tab = t.to_string();
        });
    }
    for k in [0u8, 1, 2, 3, 4, 5, 6, crate::memories::ALBUMS] {
        step(format!("memories {k}"), &mut app, &mut |a| {
            a.view = View::Memories;
            a.settings.mem_kind = k;
        });
    }
    step("new album".into(), &mut app, &mut |a| {
        a.x.album = Some(a.db.album_new("Sweep"));
    });
    for t in 0..3u8 {
        step(format!("research {t}"), &mut app, &mut |a| {
            a.view = View::Research;
            a.x.research_tab = t;
        });
    }
    // every command quick jump offers, except those that ask for a file or write one out
    let skip = ["archive_save", "archive_open", "website", "ged7", "export", "backup_now", "practice", "import"];
    let cmds: Vec<(String, Jump)> = app.jump_results("").into_iter().filter(|c| c.1 == "command").map(|c| (c.0, c.2)).collect();
    println!("{} commands", cmds.len());
    for (name, j) in cmds {
        if matches!(j, Jump::Window(w) if skip.contains(&w)) {
            continue;
        }
        let mut j = Some(j);
        step(name.clone(), &mut app, &mut |a| {
            let mut act = None;
            if let Some(j) = j.take() {
                a.run_jump(j, &mut act);
            }
            if let Some(x) = act {
                a.apply_action(x);
            }
        });
        // shut what it opened, so windows don't pile up
        app.x = Default::default();
        (app.src_open, app.check_open, app.dup_open, app.rel_open, app.find_open, app.help_open, app.imp_open) = (false, false, false, false, false, false, false);
        app.home_pick = None;
    }
    std::panic::set_hook(hook);
    let _ = std::fs::remove_dir_all(&home);
    for b in &bad {
        println!("STOPPED: {b}");
    }
    assert!(bad.is_empty(), "{} stopped the program", bad.len());
}

#[test]
#[ignore]
/// The toolbar buttons are in the screen-reader tree, and pressing Home there goes home.
fn toolbar_heard_and_pressed() {
    let home = std::env::temp_dir().join(format!("gr-ak-{}", std::process::id()));
    std::fs::create_dir_all(&home).unwrap();
    std::env::set_var("HOME", &home);
    let ctx = egui::Context::default();
    ctx.enable_accesskit();
    let mut app = App::for_test(crate::sample::sample_family());
    app.view = View::Person;
    let input = || egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1500.0, 950.0))), ..Default::default() };
    let mut out = None;
    for _ in 0..3 { out = Some(ctx.run(input(), |c| app.frame(c))); }
    let up = out.unwrap().platform_output.accesskit_update.expect("tree");
    let mut home_id = None;
    for (id, n) in &up.nodes {
        let l = n.name().unwrap_or("");
        if ["Home", "Quick jump", "Undo", "Add person"].contains(&l) {
            eprintln!("{:?} {:?} {:?} {:?}", id, n.role(), l, n.bounds());
            if l == "Home" && n.role() == egui::accesskit::Role::Button { home_id = Some(*id); }
        }
    }
    if let Some(h) = home_id {
        let mut cur = h; let mut path = vec![];
        'up: loop {
            for (id, n) in &up.nodes { if n.children().contains(&cur) { path.push(format!("{:?}", n.role())); cur = *id; continue 'up; } }
            break;
        }
        eprintln!("PATH {:?} root {:?} reached_root {}", path, up.tree.as_ref().map(|t| t.root), up.tree.as_ref().map(|t| t.root) == Some(cur));
    }
    let first = app.db.home;
    eprintln!("home {:?} sel {:?}", first, app.sel);
    let other = app.db.people.keys().copied().find(|k| Some(*k) != first).unwrap();
    app.goto(other);
    for _ in 0..2 { let _ = ctx.run(input(), |c| app.frame(c)); }
    eprintln!("after goto sel {:?}", app.sel);
    let hid = home_id.expect("toolbar Home has no node");
    let mut i = input();
    i.events.push(egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest { action: egui::accesskit::Action::Default, target: hid, data: None }));
    let _ = ctx.run(i, |c| app.frame(c));
    for _ in 0..2 { let _ = ctx.run(input(), |c| app.frame(c)); }
    assert_eq!(app.sel, first, "the toolbar Home, pressed as a screen reader would, goes to the home person");
}

/// Writes the sample family as the tree in a fresh data folder, for screenshots.
/// `HOME=/tmp/shots cargo test write_sample_tree -- --ignored`
#[test]
#[ignore]
fn write_sample_tree() {
    let db = crate::sample::sample_family();
    let dir = crate::storage::base_dir();
    std::fs::create_dir_all(&dir).unwrap();
    crate::storage::save_db_to(&dir, &db).unwrap();
    eprintln!("WROTE {}", dir.display());
}
