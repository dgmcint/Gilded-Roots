//! Media folders sorted by person. Each file in the tree's media folder can sit in a folder
//! named after the person it belongs to ("Harwood, Thomas James (9)"), in "Shared" when it
//! belongs to several people, in "Sources" when only a source uses it, or in "Family" when
//! nothing in the tree uses it yet. Inside each of those,
//! files are kept by kind: "Photos", "Documents", "Audio", "Video" and "Research" (files kept on
//! the Research tab). A folder is written "Harwood, Thomas James (9)/Photos" in the index.
//!
//! The tree itself only stores each file's name (always unique: the program adds a number when
//! a file comes in), never its folder. The program finds a file wherever it is in the media
//! folder, so moving files never changes the tree: Undo, backups and older versions of the
//! program keep working, and a person's folder can follow their name.

use super::*;

/// Folders in the media folder that are not person folders.
const NOT_FOLDERS: [&str; 1] = ["previews"];

/// Which subfolder each file is in (files at the top of the media folder are not listed), for
/// one media folder.
static INDEX: Mutex<Option<(PathBuf, HashMap<String, String>)>> = Mutex::new(None);

fn scan(dir: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return map };
    for e in rd.flatten() {
        let folder = e.file_name().to_string_lossy().to_string();
        if folder.starts_with('.') || NOT_FOLDERS.contains(&folder.as_str()) || !e.path().is_dir() {
            continue;
        }
        if let Ok(inner) = std::fs::read_dir(e.path()) {
            for f in inner.flatten() {
                let name = f.file_name().to_string_lossy().to_string();
                if name.starts_with('.') {
                    continue;
                }
                let path = f.path();
                if path.is_file() {
                    map.insert(name, folder.clone());
                } else if path.is_dir() {
                    // a kind folder inside a person folder
                    if let Ok(deeper) = std::fs::read_dir(&path) {
                        for g in deeper.flatten() {
                            let n = g.file_name().to_string_lossy().to_string();
                            if !n.starts_with('.') && g.path().is_file() {
                                map.insert(n, format!("{folder}/{name}"));
                            }
                        }
                    }
                }
            }
        }
    }
    map
}

fn with_index<R>(dir: &Path, f: impl FnOnce(&mut HashMap<String, String>) -> R) -> R {
    let mut g = match INDEX.lock() {
        Ok(g) => g,
        Err(e) => e.into_inner(),
    };
    if g.as_ref().is_none_or(|x| x.0 != dir) {
        *g = Some((dir.to_path_buf(), scan(dir)));
    }
    f(&mut g.as_mut().unwrap().1)
}

/// A folder from the index ("Person (9)/Photos") inside a base folder, on any computer.
pub(crate) fn sub_dir(base: &Path, folder: &str) -> PathBuf {
    folder.split('/').filter(|p| !p.is_empty()).fold(base.to_path_buf(), |b, p| b.join(p))
}

/// The kind folder a file goes in, inside its person (or Shared or Sources) folder.
pub(crate) fn kind_folder(file: &str, research: bool) -> &'static str {
    if research {
        "Research"
    } else if is_image(file) {
        "Photos"
    } else if is_audio(file) {
        "Audio"
    } else if matches!(ext_of(file).as_str(), "mp4" | "mov" | "m4v" | "avi" | "mkv" | "wmv" | "mpg" | "mpeg" | "3gp" | "webm") {
        "Video"
    } else {
        "Documents"
    }
}

/// The subfolder a media file is in, if any.
pub(crate) fn media_folder_of(dir: &Path, file: &str) -> Option<String> {
    with_index(dir, |m| m.get(file).cloned())
}

/// The file is no longer in a person folder (moved out of the media folder, say).
pub(crate) fn forget_media_file(dir: &Path, file: &str) {
    with_index(dir, |m| m.remove(file));
}

/// Read the media folder again (after files were moved outside the program).
pub(crate) fn forget_media_index() {
    if let Ok(mut g) = INDEX.lock() {
        *g = None;
    }
}

/// Every media file in the media folder and its person folders: (name, size, last changed).
pub(crate) fn all_media_files(dir: &Path) -> Vec<(String, u64, std::time::SystemTime)> {
    let mut out = Vec::new();
    let mut add = |p: &Path| {
        if let Ok(rd) = std::fs::read_dir(p) {
            for e in rd.flatten() {
                let Ok(md) = e.metadata() else { continue };
                let name = e.file_name().to_string_lossy().to_string();
                if md.is_file() && !name.starts_with('.') && is_media_name(&name) {
                    out.push((name, md.len(), md.modified().unwrap_or(std::time::UNIX_EPOCH)));
                }
            }
        }
    };
    add(dir);
    let folders: HashSet<String> = with_index(dir, |m| m.values().cloned().collect());
    for f in folders {
        add(&sub_dir(dir, &f));
    }
    out
}

/// A folder name made from a person's name and ID, safe on every computer.
pub(crate) fn person_folder_name(id: u32, p: &Person) -> String {
    let (s, g) = (p.surname.trim(), p.given.trim());
    let base = match (s.is_empty(), g.is_empty()) {
        (false, false) => format!("{}, {}", s, g),
        (false, true) => s.to_string(),
        (true, false) => g.to_string(),
        (true, true) => {
            let n = p.name.trim();
            if n.is_empty() { "Person".to_string() } else { n.to_string() }
        }
    };
    let mut clean: String = base.chars().map(|c| if "/\\:*?\"<>|".contains(c) || c.is_control() { '-' } else { c }).collect();
    clean = clean.trim().trim_matches('.').trim().to_string();
    if clean.chars().count() > 80 {
        clean = clean.chars().take(80).collect::<String>().trim().to_string();
    }
    format!("{} ({})", clean, id)
}

/// One file to move: its name, the folder it is in now (None = the top of the media folder)
/// and the folder it belongs in.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct MediaMove {
    pub(crate) file: String,
    pub(crate) from: Option<String>,
    pub(crate) to: String,
}

/// Where every file the tree uses belongs: the folder of the one person it is on, "Shared"
/// when it is on several people (or on a couple), "Sources" when only a source uses it.
pub(crate) fn media_homes(db: &Db) -> HashMap<String, String> {
    let mut owners: HashMap<String, BTreeSet<u32>> = HashMap::new();
    for (id, p) in &db.people {
        let portrait = p.face_portrait.as_ref().map(|f| f.file.as_str()).into_iter().chain([p.portrait.as_str()]);
        for f in p.media.iter().map(|m| m.file.as_str()).chain(portrait) {
            if !f.is_empty() {
                owners.entry(f.to_string()).or_default().insert(*id);
            }
        }
    }
    for f in db.fams.values() {
        for m in &f.media {
            if !m.file.is_empty() {
                let e = owners.entry(m.file.clone()).or_default();
                e.extend(f.h.iter().chain(f.w.iter()));
                if e.len() < 2 {
                    // a couple's photo with only one partner recorded still counts as shared
                    e.insert(u32::MAX);
                }
            }
        }
    }
    // files kept on the Research tab, and attachments of emails there: with the people they are
    // about, in their Research folder ("Research" at the top when they are about no one yet)
    let mut research: HashMap<String, BTreeSet<u32>> = HashMap::new();
    for r in &db.research {
        let files = std::iter::once(r.file.clone()).chain(r.email.iter().flat_map(|e| e.attachments.iter().map(|a| a.0.clone())));
        for f in files.filter(|f| !f.is_empty()) {
            research.entry(f).or_default().extend(r.people.iter().copied());
        }
    }
    let mut homes = HashMap::new();
    for f in media_in_use(db) {
        if !owners.contains_key(&f) {
            if let Some(people) = research.get(&f) {
                let top = match people.len() {
                    0 => None,
                    1 => db.people.get(people.iter().next().unwrap()).map(|p| person_folder_name(*people.iter().next().unwrap(), p)),
                    _ => Some("Shared".to_string()),
                };
                homes.insert(f, match top {
                    Some(t) => format!("{t}/Research"),
                    None => "Research".to_string(),
                });
                continue;
            }
        }
        let home = match owners.get(&f) {
            Some(o) if o.len() == 1 => {
                let id = *o.iter().next().unwrap();
                match db.people.get(&id) {
                    Some(p) => person_folder_name(id, p),
                    None => "Shared".to_string(),
                }
            }
            Some(_) => "Shared".to_string(),
            None => "Sources".to_string(),
        };
        let kind = kind_folder(&f, false);
        homes.insert(f, format!("{home}/{kind}"));
    }
    homes
}

/// The files that are not in the folder they belong in. Files that are missing are left out.
pub(crate) fn media_plan(db: &Db) -> Vec<MediaMove> {
    let dir = media_dir();
    let mut plan: Vec<MediaMove> = Vec::new();
    for (file, to) in media_homes(db) {
        if safe_media_path(&file).is_none() {
            continue;
        }
        let from = media_folder_of(&dir, &file);
        if from.as_deref() == Some(to.as_str()) {
            continue;
        }
        let src = match &from {
            Some(f) => sub_dir(&dir, f).join(&file),
            None => dir.join(&file),
        };
        if src.is_file() {
            plan.push(MediaMove { file, from, to });
        }
    }
    plan.sort_by(|a, b| a.to.cmp(&b.to).then(a.file.cmp(&b.file)));
    plan
}

/// Everything to move when sorting: the files the tree uses (media_plan), and files loose at
/// the top of the media folder that nothing uses yet, into "Family", by kind.
pub(crate) fn media_plan_with_family(db: &Db) -> Vec<MediaMove> {
    let dir = media_dir();
    let mut plan = media_plan(db);
    // files nothing in the tree uses yet, loose at the top: into "Family", by kind
    let homes = media_homes(db);
    for (file, _, _) in all_media_files(&dir) {
        if homes.contains_key(&file) || safe_media_path(&file).is_none() || media_folder_of(&dir, &file).is_some() || !dir.join(&file).is_file() {
            continue;
        }
        let to = format!("{FAMILY}/{}", kind_folder(&file, false));
        plan.push(MediaMove { file, from: None, to });
    }
    plan
}

/// The folder for files that are in the media folder but not yet on anyone.
pub(crate) const FAMILY: &str = "Family";

/// Moves one file from one place to another in the same folder tree: renamed when possible,
/// otherwise copied, checked and then the old copy removed.
fn move_file(src: &Path, dst: &Path) -> Result<(), String> {
    if let Some(p) = dst.parent() {
        std::fs::create_dir_all(p).map_err(|e| io_msg(&e))?;
    }
    if std::fs::rename(src, dst).is_ok() {
        return Ok(());
    }
    let part = with_suffix(dst, ".part");
    std::fs::copy(src, &part).map_err(|e| io_msg(&e))?;
    let same = std::fs::metadata(src).map(|m| m.len()).ok() == std::fs::metadata(&part).map(|m| m.len()).ok();
    if !same {
        let _ = std::fs::remove_file(&part);
        return Err("the copy did not match".to_string());
    }
    std::fs::rename(&part, dst).map_err(|e| io_msg(&e))?;
    std::fs::remove_file(src).map_err(|e| io_msg(&e))
}

/// Moves the files as planned, in the media folder and in the backup copy of it. Returns how
/// many moved and what went wrong with any that did not. Person folders left empty are removed.
pub(crate) fn apply_media_plan(plan: &[MediaMove]) -> (usize, Vec<String>) {
    let dir = media_dir();
    let backup = data_dir().join("backups").join("media");
    let mut moved = 0;
    let mut problems = Vec::new();
    let mut emptied: HashSet<String> = HashSet::new();
    for mv in plan {
        let at = |base: &Path, folder: &Option<String>| match folder {
            Some(f) => sub_dir(base, f).join(&mv.file),
            None => base.join(&mv.file),
        };
        let (src, dst) = (at(&dir, &mv.from), sub_dir(&dir, &mv.to).join(&mv.file));
        if !src.is_file() {
            continue;
        }
        if dst.exists() {
            // the same file is already where it belongs (put back from a backup, say)
            let same = std::fs::metadata(&src).map(|m| m.len()).ok() == std::fs::metadata(&dst).map(|m| m.len()).ok();
            if same {
                with_index(&dir, |m| m.insert(mv.file.clone(), mv.to.clone()));
                continue;
            }
            problems.push(format!("{}: a different file with that name is already in \"{}\"", mv.file, mv.to));
            continue;
        }
        match move_file(&src, &dst) {
            Ok(()) => {
                moved += 1;
                with_index(&dir, |m| m.insert(mv.file.clone(), mv.to.clone()));
                if let Some(f) = &mv.from {
                    emptied.insert(f.clone());
                }
                // the backup copy follows, so it does not end up with two copies of every file
                let (bsrc, bdst) = (at(&backup, &mv.from), sub_dir(&backup, &mv.to).join(&mv.file));
                if bsrc.is_file() && !bdst.exists() {
                    let _ = move_file(&bsrc, &bdst);
                }
            }
            Err(e) => problems.push(format!("{}: {}", mv.file, e)),
        }
    }
    for f in emptied {
        for base in [&dir, &backup] {
            // the kind folder, then the person folder above it, if either is left empty
            let mut p = sub_dir(base, &f);
            while p.starts_with(base) && p != **base {
                if std::fs::read_dir(&p).map(|mut r| r.next().is_none()).unwrap_or(false) {
                    let _ = std::fs::remove_dir(&p);
                } else {
                    break;
                }
                match p.parent() {
                    Some(q) => p = q.to_path_buf(),
                    None => break,
                }
            }
        }
    }
    (moved, problems)
}

impl App {
    /// Keeps the media folders sorted, when the tree is set to: run after changes are saved
    /// (a renamed person's files move to their new folder, a photo added to a second person moves
    /// to Shared).
    pub(crate) fn tidy_media(&mut self) {
        if !self.db.media_folders || self.x.practice.is_some() {
            return;
        }
        if self.media_job.is_some() {
            // a backup is copying the media folder: wait until it is done
            self.x.tidy_pending = true;
            return;
        }
        self.x.tidy_pending = false;
        let plan = media_plan_with_family(&self.db);
        if plan.is_empty() {
            return;
        }
        let (moved, problems) = apply_media_plan(&plan);
        self.x.unlinked = None;
        if moved > 0 {
            self.status = crate::i18n::trf("Moved {} file(s) to their person folders in the media folder.", &["Moved ", " file(s) to their person folders in the media folder."], &[(moved).to_string()]);
        }
        if let Some(p) = problems.first() {
            self.status = crate::i18n::trf("Could not move {} file(s) to their folder: {}", &["Could not move ", " file(s) to their folder: ", ""], &[(problems.len()).to_string(), (p).to_string()]);
        }
    }

    /// New trees keep their media sorted by person from the start. An older tree that has files
    /// and was never sorted is asked once (Tools > Sort media into person folders stays for later).
    pub(crate) fn media_folders_check(&mut self) {
        static TIDIED: std::sync::Once = std::sync::Once::new();
        if self.x.practice.is_none() && !self.db.sample {
            TIDIED.call_once(|| crate::sample::tidy_old_sample_files(&self.db));
        }
        if self.db.media_folders || self.db.media_asked || self.db.sample || self.x.practice.is_some() || self.x.media_check == Some(self.x.data_ver) {
            return;
        }
        self.x.media_check = Some(self.x.data_ver);
        forget_media_index();
        let plan = media_plan(&self.db);
        if plan.is_empty() {
            // nothing to move: sort from now on, without asking
            self.db.media_folders = true;
            self.db.media_asked = true;
            if !self.db.people.is_empty() {
                self.dirty = true;
            }
        } else {
            self.x.media_ask = Some(plan.len());
        }
    }

    /// The one-time question for an older tree with files.
    pub(crate) fn media_folders_question(&mut self, ctx: &egui::Context) {
        let Some(n) = self.x.media_ask else { return };
        let mut answer: Option<u8> = None;
        crate::look::window(crate::look::wtitle(crate::i18n::tr("Keep photos sorted by person?"))).id(egui::Id::new("media_ask")).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).default_width(460.0).show(ctx, |ui| {
            ui.label(crate::i18n::tr("Gilded Roots can put each person's photos, documents and recordings in a folder named after them, inside the media folder, and keep them sorted from now on. Then you can find anyone's files on your computer, or on the drive, without the program."));
            ui.add_space(4.0);
            ui.label(RichText::new(crate::i18n::trf("{} file(s) would move. Nothing is deleted and your tree is not changed.", &["", " file(s) would move. Nothing is deleted and your tree is not changed."], &[n.to_string()])).small().weak());
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(RichText::new(crate::i18n::tr("Sort them")).strong()).clicked() {
                    answer = Some(0);
                }
                if ui.button(crate::i18n::tr("Show me first...")).clicked() {
                    answer = Some(1);
                }
                if ui.button(crate::i18n::tr("Not now")).on_hover_text(crate::i18n::tr("You can do it later with Tools > Sort media into person folders")).clicked() {
                    answer = Some(2);
                }
            });
        });
        let Some(a) = answer else { return };
        self.x.media_ask = None;
        self.db.media_asked = true;
        self.dirty = true;
        match a {
            0 if self.media_job.is_none() => {
                let plan = media_plan_with_family(&self.db);
                self.db.media_folders = true;
                let (moved, problems) = apply_media_plan(&plan);
                self.x.unlinked = None;
                self.status = if problems.is_empty() {
                    format!("Moved {} file(s) into person folders. New files will be sorted too.", moved)
                } else {
                    format!("Moved {} file(s); {} could not be moved: {}", moved, problems.len(), problems[0])
                };
            }
            0 | 1 => self.x.folders_open = crate::winframe::ask("folders_open"),
            _ => {}
        }
    }

    /// Tools > Sort media into person folders.
    pub(crate) fn media_folders_window(&mut self, ctx: &egui::Context) {
        if !self.x.folders_open {
            return;
        }
        let mut open = true;
        let mut go = false;
        let mut stop = false;
        if self.x.folders_plan.is_none() {
            forget_media_index();
            self.x.folders_plan = Some(media_plan_with_family(&self.db));
        }
        let plan = self.x.folders_plan.clone().unwrap_or_default();
        let on = self.db.media_folders;
        crate::look::window_of("folders_open", crate::look::wtitle(crate::i18n::tr("Sort media into person folders"))).id(egui::Id::new("media_folders")).open(&mut open).collapsible(false).default_width(560.0).show(ctx, |ui| {
            ui.label(crate::i18n::tr("Puts each photo, document and recording in a folder named after the person it belongs to, inside the media folder, so you can find a person's files on your computer."));
            ui.add_space(4.0);
            ui.label(RichText::new(crate::i18n::tr("- One person's files go in a folder like \"Harwood, Thomas James (9)\" (the ID number keeps two people with the same name apart).\n- A file on several people, or on a couple, goes in \"Shared\".\n- A file only a source uses goes in \"Sources\".\n- Inside each, files are kept in Photos, Documents, Audio, Video and Research.\n- After this, it stays sorted: new files go to their folder, a person's folder follows their name, and a file added to a second person moves to Shared.")).small());
            ui.label(RichText::new(crate::i18n::tr("- A file that is in the media folder but not yet on anyone goes in \"Family\".")).small());
            ui.label(RichText::new(crate::i18n::tr("Nothing is deleted and your tree is not changed: files are only moved, and the backup copy of the media folder is sorted the same way. Undo does not need to move anything back.")).small().weak());
            ui.separator();
            if plan.is_empty() {
                ui.label(if on { crate::i18n::tr("Everything is already in its folder.") } else { crate::i18n::tr("No files need moving (there may be no files yet).") });
            } else {
                let folders: HashSet<&str> = plan.iter().map(|m| m.to.as_str()).collect();
                ui.label(RichText::new(crate::i18n::trf("{} file(s) will move into {} folder(s):", &["", " file(s) will move into ", " folder(s):"], &[(plan.len()).to_string(), (folders.len()).to_string()])).strong());
                egui::ScrollArea::vertical().max_height(220.0).show(ui, |ui| {
                    for m in plan.iter().take(200) {
                        ui.label(RichText::new(format!("{}  ->  {}", m.file, m.to)).small().monospace());
                    }
                    if plan.len() > 200 {
                        ui.label(RichText::new(crate::i18n::trf("... and {} more", &["... and ", " more"], &[(plan.len() - 200).to_string()])).small().weak());
                    }
                });
            }
            if self.media_job.is_some() {
                ui.label(RichText::new(crate::i18n::tr("A backup is copying the media folder. Wait a moment for it to finish.")).small().weak());
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                let label = if on { "Sort now" } else { "Sort the files and keep them sorted" };
                if ui.add_enabled(self.media_job.is_none() && (!plan.is_empty() || !on), egui::Button::new(RichText::new(crate::i18n::trv(label)).strong())).clicked() {
                    go = true;
                }
                if on && ui.button(crate::i18n::tr("Stop keeping them sorted")).on_hover_text(crate::i18n::tr("Files stay where they are now; new files go in the top of the media folder")).clicked() {
                    stop = true;
                }
                if ui.button(crate::i18n::tr("Open media folder")).clicked() {
                    open_path(&media_dir());
                }
            });
        });
        if go {
            self.db.media_folders = true;
            self.dirty = true;
            let (moved, problems) = apply_media_plan(&plan);
            self.x.unlinked = None;
            self.status = if problems.is_empty() {
                format!("Moved {} file(s) into person folders. New files will be sorted too.", moved)
            } else {
                format!("Moved {} file(s); {} could not be moved: {}", moved, problems.len(), problems[0])
            };
            open = false;
        }
        if stop {
            self.db.media_folders = false;
            self.dirty = true;
            self.status = crate::i18n::tr("Media files will no longer be sorted into person folders. They stay where they are.").to_string();
            open = false;
        }
        if !open {
            self.x.folders_open = false;
            self.x.folders_plan = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_names_are_safe_and_tell_people_apart() {
        let p = Person { given: "Thomas James".into(), surname: "Harwood".into(), ..Default::default() };
        assert_eq!(person_folder_name(9, &p), "Harwood, Thomas James (9)");
        let odd = Person { given: "A/B: \"C\"".into(), surname: "".into(), ..Default::default() };
        let n = person_folder_name(3, &odd);
        assert!(!n.contains('/') && !n.contains(':') && !n.contains('"') && n.ends_with("(3)"), "{n}");
        assert_eq!(person_folder_name(4, &Person::default()), "Person (4)");
    }

    #[test]
    fn files_belong_with_their_person_or_in_shared() {
        let mut db = Db::default();
        let m = |f: &str| Media { file: f.into(), ..Default::default() };
        db.people.insert(1, Person { given: "Ann".into(), surname: "Lee".into(), media: vec![m("a.jpg"), m("both.jpg")], ..Default::default() });
        db.people.insert(2, Person { given: "Bob".into(), surname: "Lee".into(), media: vec![m("both.jpg")], ..Default::default() });
        db.fams.insert(5, Family { h: Some(2), w: Some(1), media: vec![m("wedding.jpg")], ..Default::default() });
        let h = media_homes(&db);
        assert_eq!(h["a.jpg"], "Lee, Ann (1)/Photos");
        assert_eq!(h["both.jpg"], "Shared/Photos");
        assert_eq!(h["wedding.jpg"], "Shared/Photos");
        assert_eq!((kind_folder("will.pdf", false), kind_folder("talk.m4a", false), kind_folder("home.mov", false), kind_folder("x.eml", true)), ("Documents", "Audio", "Video", "Research"));
        db.research.push(crate::research::ResearchItem { id: 1, file: "letter.eml".into(), people: vec![1], ..Default::default() });
        db.research.push(crate::research::ResearchItem { id: 2, file: "loose.pdf".into(), ..Default::default() });
        let h = media_homes(&db);
        assert_eq!(h["letter.eml"], "Lee, Ann (1)/Research");
        assert_eq!(h["loose.pdf"], "Research");
    }
}

#[cfg(test)]
mod ask_tests {
    use super::*;

    #[test]
    fn a_new_tree_is_sorted_from_the_start_and_an_old_one_is_asked_once() {
        let mut app = App::for_test(Db::default());
        app.media_folders_check();
        assert!(app.db.media_folders && app.db.media_asked && app.x.media_ask.is_none());
        // an older tree that was asked before is left alone
        let mut app = App::for_test(Db { media_asked: true, ..Default::default() });
        app.media_folders_check();
        assert!(!app.db.media_folders);
    }
}
