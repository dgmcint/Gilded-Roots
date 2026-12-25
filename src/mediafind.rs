//! Photos and files a tree names but does not have: finding them in a folder the user points to,
//! and keeping a copy of them beside a family record, so a tree rebuilt from the text on another
//! computer has them again.

use super::*;
use crate::i18n::tr;
use crate::website::trf;
use std::sync::mpsc::{Receiver, TryRecvError};

/// Enough for any family's folders, and a stop for a whole disk chosen by mistake.
const MOST_ENTRIES: usize = 400_000;
const DEEPEST: usize = 10;

/// The start of a stored file's name that no other file has ("1797482695292-27-"), with its kind.
/// Another program or computer may have changed the letters after it (accents, say).
fn key_of(name: &str) -> Option<String> {
    let mut it = name.splitn(3, '-');
    let (a, b) = (it.next()?, it.next()?);
    it.next()?;
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
    (a.len() >= 10 && digits(a) && digits(b)).then(|| format!("{a}-{b}.{}", ext_of(name)))
}

/// Looks for files by name in these folders and all the folders in them, the first folder first.
pub(crate) fn search(names: &[String], dirs: &[PathBuf]) -> Vec<(String, PathBuf)> {
    let mut left: HashMap<String, &String> = names.iter().map(|n| (n.clone(), n)).collect();
    let keys: HashMap<String, &String> = names.iter().filter_map(|n| Some((key_of(n)?, n))).collect();
    let mut found: BTreeMap<&String, PathBuf> = BTreeMap::new();
    let mut seen = 0usize;
    for d in dirs {
        let mut near: BTreeMap<&String, PathBuf> = BTreeMap::new();
        let mut todo = vec![(d.clone(), 0usize)];
        while let Some((dir, depth)) = todo.pop() {
            if left.is_empty() || seen > MOST_ENTRIES {
                break;
            }
            for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                seen += 1;
                let name = e.file_name().to_string_lossy().to_string();
                let Ok(kind) = e.file_type() else { continue };
                if kind.is_dir() {
                    if depth < DEEPEST && !name.starts_with('.') && name != "previews" {
                        todo.push((e.path(), depth + 1));
                    }
                } else if kind.is_file() {
                    if let Some(n) = left.remove(&name) {
                        found.insert(n, e.path());
                    } else if let Some(n) = key_of(&name).and_then(|k| keys.get(&k)) {
                        near.entry(n).or_insert_with(|| e.path());
                    }
                }
            }
        }
        for (n, p) in near {
            if left.remove(n).is_some() {
                found.insert(n, p);
            }
        }
    }
    found.into_iter().map(|(n, p)| (n.clone(), p)).collect()
}

/// The files a tree names that Gilded Roots can keep.
pub(crate) fn named(db: &Db) -> Vec<String> {
    let mut v: Vec<String> = crate::media::media_in_use(db).into_iter().filter(|f| is_media_name(f)).collect();
    v.sort();
    v
}

/// The folder of files kept beside a family record: "Family record 2026-12-24 files".
pub(crate) fn beside(record: &Path) -> PathBuf {
    let stem = record.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    record.with_file_name(format!("{stem} files"))
}

/// Where a record's files may be: beside it, in the media folders around it, and in the media
/// folders of the trees on this computer.
pub(crate) fn usual_places(record: Option<&Path>) -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(r) = record {
        v.push(beside(r));
        v.extend(r.ancestors().skip(1).take(2).map(|d| d.join("media")));
    }
    v.push(data_dir().join("backups/media"));
    let base = crate::storage::base_dir();
    v.extend([base.join("media"), base.join("backups/media")]);
    if let Ok(rd) = std::fs::read_dir(base.join("More trees")) {
        v.extend(rd.flatten().map(|e| e.path().join("media")));
    }
    v.retain(|d| d.is_dir());
    let mut had = HashSet::new();
    v.retain(|d| had.insert(d.clone()));
    v
}

/// Pictures that could not be shown because their file was missing are tried again once it is there.
/// `any`: also those that do not look like a picture this program reads (after files were brought
/// in); otherwise they would be tried in vain each time a tree is opened.
pub(crate) fn try_again(db: &mut Db, any: bool) {
    let again = |m: &mut Media| {
        if m.thumb == "-" && mfile(&m.file).is_file() && (any || image::image_dimensions(mfile(&m.file)).is_ok()) {
            m.thumb.clear();
            m.mid.clear();
        }
    };
    db.people.values_mut().flat_map(|p| p.media.iter_mut()).for_each(again);
    if db.fams.values().any(|f| f.media.iter().any(|m| m.thumb == "-")) {
        db.fams.values_mut().flat_map(|f| f.media.iter_mut()).for_each(again);
    }
}

fn copy_in(files: &[(String, PathBuf)], to: &Path) -> (usize, Option<String>) {
    if let Err(e) = std::fs::create_dir_all(to) {
        return (0, Some(io_msg(&e)));
    }
    let (mut n, mut err) = (0, None);
    for (name, from) in files {
        match std::fs::copy(from, to.join(name)) {
            Ok(_) => n += 1,
            Err(e) => err = Some(io_msg(&e)),
        }
    }
    (n, err)
}

/// A family record just saved, and the question whether to keep its files beside it.
pub(crate) struct RecordFiles {
    record: PathBuf,
    files: Vec<(String, PathBuf)>,
    bytes: u64,
    copying: Option<Receiver<(usize, Option<String>)>>,
}

impl App {
    /// The files the open tree names that are not in its media folder.
    pub(crate) fn files_missing(&self) -> Vec<String> {
        named(&self.db).into_iter().filter(|f| !mfile(f).is_file()).collect()
    }

    /// Files may have been copied into the media folder while the program was not looking: read
    /// it again, and try the pictures it had given up on. `opened`: a tree was just opened, so say
    /// when files are missing.
    pub(crate) fn look_for_files_again(&mut self, opened: bool) {
        if self.x.practice.is_some() || self.db.sample || (!opened && self.x.files_short == 0) {
            return;
        }
        crate::mediafolders::forget_media_index();
        let short = self.files_missing().len();
        let marks = |db: &Db| db.people.values().flat_map(|p| &p.media).chain(db.fams.values().flat_map(|f| &f.media)).filter(|m| m.thumb == "-").count();
        let before = marks(&self.db);
        if before > 0 {
            try_again(&mut self.db, false);
            let back = before - marks(&self.db);
            self.dirty |= back > 0;
            if back > 0 && self.notice.is_none() {
                self.notice = Some(trf("The files of {} pictures that could not be shown before are here now.", &[&back.to_string()]));
            }
        }
        if !opened && short < self.x.files_short {
            self.status = trf("Found {} photos and files that were missing.", &[&(self.x.files_short - short).to_string()]);
        }
        if opened && short > 0 && self.notice.is_none() {
            self.notice = Some(trf("{} photos and files of this tree are not in its media folder. File > Backups > Find missing photos and files brings them in.", &[&short.to_string()]));
        }
        self.x.files_short = short;
    }

    /// File > Backups > Find missing photos and files: looks in the media folders of the trees on
    /// this computer, then asks for the folder the rest are in.
    pub(crate) fn find_missing_pick(&mut self) {
        let missing = self.files_missing();
        if missing.is_empty() {
            self.status = tr("No photos or files are missing from this tree.").to_string();
            self.notice = Some(self.status.clone());
            return;
        }
        self.find_missing_in(&usual_places(None));
        let missing = self.files_missing();
        if missing.is_empty() {
            return;
        }
        let Some(dir) = rfd::FileDialog::new().set_title(trf("{} photos and files are missing. Choose the folder they are in", &[&missing.len().to_string()])).set_directory(start_dir()).pick_folder() else { return };
        self.find_missing_in(&[dir]);
    }

    pub(crate) fn find_missing_in(&mut self, dirs: &[PathBuf]) -> usize {
        let missing = self.files_missing();
        let found = search(&missing, dirs);
        let (n, err) = if found.is_empty() { (0, None) } else { copy_in(&found, &media_dir()) };
        if n > 0 {
            crate::mediafolders::forget_media_index();
            try_again(&mut self.db, true);
            self.dirty = true;
            self.tidy_media();
            if let Some(r) = self.report.as_mut().filter(|r| r.rebuilt) {
                r.media_found += n;
                r.media_missing = r.media_missing.saturating_sub(n);
            }
        }
        self.x.files_short = missing.len() - n;
        self.status = match err {
            Some(e) => trf("Some of the files could not be copied: {}", &[&e]),
            None if n == 0 => tr("None of the missing photos and files are in that folder.").to_string(),
            None => trf("Found {} of the {} missing photos and files, and copied them into this tree.", &[&n.to_string(), &missing.len().to_string()]),
        };
        self.notice = Some(self.status.clone());
        n
    }

    /// After File > Save a family record: its files can be kept beside it. Not asked in the
    /// backups folder, where they already are.
    pub(crate) fn ask_record_files(&mut self, record: &Path) {
        if record.parent().is_some_and(|d| d == data_dir().join("backups")) {
            return;
        }
        let files: Vec<(String, PathBuf)> = named(&self.db).into_iter().map(|f| (f.clone(), mfile(&f))).filter(|(_, p)| p.is_file()).collect();
        if files.is_empty() {
            return;
        }
        let bytes = files.iter().filter_map(|(_, p)| std::fs::metadata(p).ok()).map(|m| m.len()).sum();
        self.x.record_files = Some(RecordFiles { record: record.to_path_buf(), files, bytes, copying: None });
    }

    pub(crate) fn record_files_window(&mut self, ctx: &egui::Context) {
        let Some(r) = &mut self.x.record_files else { return };
        let to = beside(&r.record);
        let mut close = false;
        if let Some(rx) = &r.copying {
            match rx.try_recv() {
                Ok((n, err)) => {
                    self.status = match err {
                        Some(e) => trf("Some of the files could not be copied: {}", &[&e]),
                        None => trf("Copied {} photos and files to {}", &[&n.to_string(), &to.display().to_string()]),
                    };
                    self.notice = Some(self.status.clone());
                    close = true;
                }
                Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(200)),
                Err(TryRecvError::Disconnected) => close = true,
            }
        }
        crate::look::window(crate::look::wtitle(tr("Photos and files"))).id(egui::Id::new("record_files")).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
            ui.set_width(460.0);
            ui.label(RichText::new(tr("The family record is saved.")).strong());
            ui.add_space(4.0);
            ui.label(trf("It names {} photos and files ({} MB), but they are not in the text. Keep a copy of them beside it, and a tree rebuilt from it has them again, on any computer.", &[&r.files.len().to_string(), &r.bytes.div_ceil(1_000_000).to_string()]));
            ui.label(RichText::new(trf("They go in a folder called \"{}\". Keep it with the text.", &[&to.file_name().unwrap_or_default().to_string_lossy()])).small().weak());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if r.copying.is_some() {
                    ui.spinner();
                    ui.label(tr("Copying..."));
                    return;
                }
                if ui.button(RichText::new(tr("Copy the photos and files too")).strong()).clicked() {
                    let (tx, rx) = std::sync::mpsc::channel();
                    let files = r.files.clone();
                    std::thread::spawn(move || {
                        let _ = tx.send(copy_in(&files, &to));
                    });
                    r.copying = Some(rx);
                }
                if ui.button(tr("Only the text")).clicked() {
                    close = true;
                }
            });
        });
        if close {
            self.x.record_files = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_found_by_name_in_any_folder_below() {
        let dir = std::env::temp_dir().join(format!("gr-mediafind-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let put = |p: &str| {
            let p = dir.join(p);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "x").unwrap();
        };
        put("one/Lee, Ann (1)/Photos/1797482695292-1-ann.jpg");
        put("one/previews/1797482695292-2-bob.jpg");
        // the same file, its accent written another way by another computer
        put("two/1797482695292-3-Rene\u{301}.JPG");
        put("two/deep/1797482695292-1-ann.jpg");
        put("two/farm.jpg");
        let names: Vec<String> = ["1797482695292-1-ann.jpg", "1797482695292-2-bob.jpg", "1797482695292-3-Ren\u{e9}.jpg", "house.jpg"].map(String::from).to_vec();
        let got = search(&names, &[dir.join("one"), dir.join("two"), dir.join("nowhere")]);
        assert_eq!(got.iter().map(|g| g.0.as_str()).collect::<Vec<_>>(), [names[0].as_str(), names[2].as_str()]);
        assert!(got[0].1.starts_with(dir.join("one")), "the first folder is used first");
        // and copied in under the name the tree knows
        assert_eq!(copy_in(&got, &dir.join("in")), (2, None));
        assert!(dir.join("in").join(&names[2]).is_file());
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(key_of("12-3-short.jpg"), None);
        assert_eq!(beside(Path::new("/a/Family record 2026-12-24.txt")), Path::new("/a/Family record 2026-12-24 files"));
    }

    #[test]
    fn a_picture_given_up_on_is_tried_again_when_its_file_is_there() {
        let name = format!("{}-7-back.png", 1_797_482_000_000u64 + std::process::id() as u64);
        let mut app = App::for_test(Db::default());
        app.db.people.insert(1, Person { name: "Ann Lee".into(), media: vec![Media { file: name.clone(), thumb: "-".into(), ..Default::default() }], ..Default::default() });
        assert_eq!(app.files_missing(), std::slice::from_ref(&name));
        let dir = std::env::temp_dir().join(format!("gr-mediaback-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("some/where")).unwrap();
        assert_eq!(app.find_missing_in(std::slice::from_ref(&dir)), 0);
        std::fs::write(dir.join("some/where").join(&name), "x").unwrap();
        assert_eq!(app.find_missing_in(std::slice::from_ref(&dir)), 1);
        assert!(app.files_missing().is_empty() && app.db.people[&1].media[0].thumb.is_empty());
        // put into the media folder by hand while the program is open: seen when it is used again
        let _ = std::fs::remove_file(mfile(&name));
        app.db.people.get_mut(&1).unwrap().media[0].thumb = "-".into();
        app.look_for_files_again(true);
        assert!(app.x.files_short == 1 && app.notice.is_some() && app.db.people[&1].media[0].thumb == "-");
        let by_hand = media_dir().join("Lee, Ann (1)").join("Photos");
        std::fs::create_dir_all(&by_hand).unwrap();
        image::RgbImage::new(4, 4).save(by_hand.join(&name)).unwrap();
        app.look_for_files_again(false);
        assert!(app.x.files_short == 0 && app.db.people[&1].media[0].thumb.is_empty());
        std::fs::remove_file(by_hand.join(&name)).unwrap();
        crate::mediafolders::forget_media_index();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_records_files_are_copied_beside_it() {
        let name = format!("{}-8-side.png", 1_797_483_000_000u64 + std::process::id() as u64);
        let mut app = App::for_test(Db::default());
        app.db.people.insert(1, Person { name: "Ann Lee".into(), media: vec![Media { file: name.clone(), ..Default::default() }], ..Default::default() });
        let dir = std::env::temp_dir().join(format!("gr-beside-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let record = dir.join("Family record 2026-12-24.txt");
        app.ask_record_files(&record);
        assert!(app.x.record_files.is_none(), "nothing to ask about without files");
        std::fs::create_dir_all(media_dir()).unwrap();
        std::fs::write(media_dir().join(&name), "x").unwrap();
        crate::mediafolders::forget_media_index();
        app.ask_record_files(&record);
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| app.record_files_window(ctx));
        let r = app.x.record_files.as_mut().unwrap();
        let (tx, rx) = std::sync::mpsc::channel();
        tx.send(copy_in(&r.files, &beside(&r.record))).unwrap();
        r.copying = Some(rx);
        let _ = ctx.run(Default::default(), |ctx| app.record_files_window(ctx));
        assert!(app.x.record_files.is_none() && app.notice.is_some());
        // and a tree rebuilt from the record finds them there
        std::fs::remove_file(media_dir().join(&name)).unwrap();
        crate::mediafolders::forget_media_index();
        assert_eq!(crate::recordread::find_files(&app.db, &record, None).len(), 1);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
