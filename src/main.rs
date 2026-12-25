#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// Style choices kept on purpose: big egui windows take many arguments and some data types are long.
#![allow(clippy::type_complexity, clippy::too_many_arguments, clippy::field_reassign_with_default, clippy::needless_range_loop, clippy::format_in_format_args, clippy::module_inception)]
use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Rect, RichText, Rounding, Sense, Stroke};
use serde::{Deserialize, Serialize};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::{Path, PathBuf};

mod archive;
mod audioplay;
mod bookwindow;
mod census;
mod censuses;
mod clues;
mod forms;
mod charts;
mod designer;
mod dna;
mod dnaline;
mod haplos;
mod familyrecord;
mod recordread;
mod recordrest;
mod stats;
mod journal;
mod mapview;
mod pdfout;
mod pdfview;
mod wallchart;
mod table;
mod tombstone;
mod paf;
mod aq;
mod pedstyles;
mod homepage;
mod gedcom;
mod ged7;
mod website;
mod macmenu;
mod review;
mod sample;
mod temples;
use sample::sample_family;
use charts::ChartKind;
use gedcom::*;
use review::{ImportMerge, PersonReview};

// The main program, split by topic. Each file can see everything here.
mod model;
mod repair;
mod feedback;
mod slideshow;
mod genealogy;
mod settings;
mod soundlook;
mod sweep;
mod storage;
mod help;
mod media;
mod mediainfo;
mod albums;
mod memories;
mod mtseq;
mod mediafolders;
mod importopts;
mod toolbar;
mod look;
pub(crate) use look::*;
mod research;
mod notepad;
mod notepaper;
mod advsearch;
mod placedata;
mod richnote;
mod searchall;
mod theories;
mod sexfill;
mod couplewin;
mod mediafind;
mod sticky;
pub(crate) use importopts::*;
pub(crate) use mediafolders::*;
pub(crate) use memories::*;
mod reports;
mod reportwindow;
mod app;
mod filedrop;
mod files;
mod filewords;
mod windows;
mod jump;
mod views;
mod wallpaper;
mod winframe;
mod winsize;
mod person;
mod person_relationships;
mod person_edit;
mod person_read;
mod person_header;
mod person_lds;
mod personmore;
mod update;
mod toolbox;
mod lines;
mod bowtie;
mod fanclub;
mod lifeevents;
mod frame_sources;
mod frame_files;
mod frame_people;
mod frame_checks;
mod frame_dialogs;
mod frame_keys;
mod actions;
mod frame_menus;
mod letters;
mod groups;
mod lists;
mod books;
mod photobook;
mod tools;
mod notes;
mod docread;
mod docview;
mod newver;
mod templates;
mod i18n;
mod tour;

/// Tests that point HOME at a folder of their own hold this, so tests running at the same time
/// never write photos or settings into another test's folder.
#[cfg(test)]
pub(crate) static HOME_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[cfg(test)]
pub(crate) fn home_lock() -> std::sync::MutexGuard<'static, ()> {
    HOME_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}
#[cfg(test)]
mod bigtree;
#[cfg(test)]
mod fuzzread;
pub(crate) use model::*;
pub(crate) use genealogy::*;
pub(crate) use settings::*;
pub(crate) use storage::*;
pub(crate) use media::*;
pub(crate) use reports::*;
pub(crate) use app::*;
pub(crate) use views::*;

fn window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../icons/icon-256.png")).ok()?.into_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData { rgba: img.into_raw(), width, height })
}

fn main() -> eframe::Result<()> {
    storage::find_time_zone();
    // the photo book's window is a second copy of the program (see bookwindow.rs)
    bookwindow::run_if_asked();
    reportwindow::run_if_asked();
    // if anything goes badly wrong, say so (and keep a note of it) instead of vanishing
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        // a damaged document that could not be read: expected, and dealt with
        if filewords::is_quiet() {
            return;
        }
        let log = note_failure(&format!("Stopped: {info}"));
        // a message box only from the main thread (on a Mac, a dialog from another thread is
        // not allowed); a stop elsewhere is still written to the problems file
        if std::thread::current().name() != Some("main") {
            default_hook(info);
            return;
        }
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Gilded Roots stopped")
            .set_description(format!("Something went wrong and Gilded Roots had to stop. Your tree is saved as it was at the last change.\n\n{info}\n\nThe details are saved in:\n{}", log.display()))
            .show();
        default_hook(info);
    }));
    // Open at the size it was last closed at; the first time, a good size that is then fitted
    // to the screen on the first frame (most of the screen, centred, not full screen).
    let st = load_settings();
    i18n::set_language(&st.language);
    if !st.current_tree.is_empty() && base_dir().join("More trees").join(&st.current_tree).is_dir() {
        if let Ok(mut g) = CURRENT_TREE.lock() {
            *g = Some(st.current_tree.clone());
        }
    }
    let size = st.win.map(|w| [w[0].max(800.0), w[1].max(560.0)]).unwrap_or([1400.0, 880.0]);
    let mut vb = egui::ViewportBuilder::default().with_inner_size(size).with_min_inner_size([800.0, 560.0]).with_title(if st.current_tree.is_empty() { "Gilded Roots".to_string() } else { format!("Gilded Roots - {}", st.current_tree) });
    // on Linux, the name the desktop matches with gilded-roots.desktop, so the dock shows our icon
    vb = vb.with_app_id("gilded-roots");
    if st.win_max {
        vb = vb.with_maximized(true);
    }
    // see-through, when chosen with a glass look (the desktop shows behind the window)
    if st.see_through && !st.glass.is_empty() {
        vb = vb.with_transparent(true);
        settings::WINDOW_SEE_THROUGH.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if let Some(icon) = window_icon() {
        vb = vb.with_icon(icon);
    }
    let wgpu = st.gfx_wgpu || std::env::args().any(|a| a == "--wgpu");
    let renderer = if wgpu { eframe::Renderer::Wgpu } else { eframe::Renderer::Glow };
    let opts = eframe::NativeOptions { viewport: vb, renderer, ..Default::default() };
    let result = eframe::run_native(
        "Gilded Roots",
        opts,
        Box::new(|cc| {
            let app = App::new();
            egui_extras::install_image_loaders(&cc.egui_ctx);
            set_use_system_font(app.settings.system_font);
            install_fonts(&cc.egui_ctx);
            if matches!(i18n::language().as_str(), "ja" | "zh" | "ko") || app.db.people.values().any(|p| i18n::has_asian(&p.name)) {
                i18n::add_asian_fonts(&cc.egui_ctx);
            }
            apply_theme(&cc.egui_ctx, &app.settings);
            Ok(Box::new(app))
        }),
    );
    if let Err(e) = &result {
        let why = e.to_string();
        if !wgpu {
            // the usual way to draw (OpenGL) did not work on this computer: remember to use the
            // second way (DirectX 12 on Windows), and start again with it
            let mut st = load_settings();
            st.gfx_wgpu = true;
            save_settings(&st);
            note_failure(&format!("Could not open the window with OpenGL: {why}. Trying the second graphics mode."));
            if let Ok(exe) = std::env::current_exe() {
                if std::process::Command::new(exe).arg("--wgpu").spawn().is_ok() {
                    return Ok(());
                }
            }
        }
        let log = note_failure(&format!("Could not open the window: {why}"));
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Gilded Roots could not open")
            .set_description(format!("Gilded Roots could not open its window on this computer.\n\n{why}\n\nUpdating the computer's graphics (display) driver usually fixes this. The details are saved in:\n{}", log.display()))
            .show();
    }
    result
}

/// Writes a line to "Startup problems.txt" in the Gilded Roots data folder (or beside the
/// program when that folder cannot be written), and gives its path.
fn note_failure(text: &str) -> std::path::PathBuf {
    use std::io::Write;
    let line = format!("{}  {}  (Gilded Roots {}, {})\n", storage::today(), text, env!("CARGO_PKG_VERSION"), std::env::consts::OS);
    let mut places = vec![storage::base_dir()];
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
        places.push(dir);
    }
    places.push(std::env::temp_dir());
    for dir in places {
        let path = dir.join("Startup problems.txt");
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
            if f.write_all(line.as_bytes()).is_ok() {
                return path;
            }
        }
    }
    std::path::PathBuf::from("Startup problems.txt")
}



#[cfg(test)]
mod tests;

/// For leaving empty yes/no fields out of the saved tree.
pub(crate) fn is_false(b: &bool) -> bool {
    !*b
}
