//! Importing, exporting, backups, archives and switching trees.

use super::*;

impl App {
    pub(crate) fn spawn_media_job(&mut self, restore: bool) {
        if self.media_job.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel::<(bool, usize, usize, Option<String>)>();
        let live = media_dir();
        let copy = data_dir().join("backups").join("media");
        std::thread::spawn(move || {
            if !restore {
                crate::photobook::back_up_books();
            }
            let r = if restore { mirror_dir(&copy, &live, true, false) } else { mirror_dir(&live, &copy, false, false) };
            let _ = tx.send((restore, r.0, r.1, r.2));
        });
        self.media_job = Some(rx);
    }

    pub(crate) fn poll_media_job(&mut self) {
        let mut fin: Option<Option<(bool, usize, usize, Option<String>)>> = None;
        if let Some(rx) = &self.media_job {
            match rx.try_recv() {
                Ok(r) => fin = Some(Some(r)),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => fin = Some(None),
                Err(_) => {}
            }
        }
        if let Some(res) = fin {
            self.media_job = None;
            if let Some((restore, copied, failed, err)) = res {
                if failed > 0 {
                    let msg = format!("{} photo or recording file(s) could not be {}: {}", failed, if restore { "restored" } else { "backed up" }, err.unwrap_or_default());
                    self.status = msg.clone();
                    self.notice = Some(msg);
                } else if restore {
                    if copied > 0 {
                        crate::mediafolders::forget_media_index();
                        crate::mediafind::try_again(&mut self.db, true);
                        self.dirty = true;
                    }
                    let missing = self.files_missing().len();
                    self.x.files_short = missing;
                    self.status = if copied > 0 {
                        crate::i18n::trf("Restored {} missing photo or recording file(s) from the backup.", &["Restored ", " missing photo or recording file(s) from the backup."], &[(copied).to_string()])
                    } else if missing > 0 {
                        crate::website::trf("The backup does not have the {} missing photos and files either. Try File > Backups > Find missing photos and files.", &[&missing.to_string()])
                    } else {
                        crate::i18n::tr("Nothing to restore: every photo, document and recording of this tree is in its media folder.").to_string()
                    };
                    // said at the top, not only in the line at the bottom that is easy to miss
                    self.notice = Some(self.status.clone());
                } else if copied > 0 {
                    self.status = crate::i18n::trf("Backed up {} new photo or recording file(s).", &["Backed up ", " new photo or recording file(s)."], &[(copied).to_string()]);
                }
            }
        }
    }

    pub(crate) fn run_verify(&mut self) {
        self.verify_results = verify_all_backups();
        let gap = mirror_dir(&media_dir(), &data_dir().join("backups").join("media"), false, true).0;
        self.media_gap = if gap == 0 {
            "Photos and recordings: every file is in the backup.".to_string()
        } else {
            format!("Photos and recordings: {} file(s) are not in the backup yet. Use File > Back up now.", gap)
        };
        self.verify_open = crate::winframe::ask("verify_open");
    }

    pub(crate) fn read_ged(&mut self) -> Option<Db> {
        // No file-type filter: some programs and drives give GEDCOM files odd or missing extensions, and a filter greys them out.
        let path = rfd::FileDialog::new().set_title(crate::i18n::tr("Choose a GEDCOM file (.ged or .gdz), a PAF file (.paf), an Ancestral Quest file (.aq or .aqz) or a saved tree (.json)")).set_directory(start_dir()).pick_file()?;
        remember_dir(&path);
        match read_ged_file(&path) {
            Ok((db, rep)) => {
                self.report = Some(rep);
                self.report_open = crate::winframe::ask("report_open");
                Some(db)
            }
            Err(e) => {
                self.status = e;
                None
            }
        }
    }

    pub(crate) fn import(&mut self) {
        if let Some(db) = self.read_ged() {
            let n = db.people.len();
            self.sel = db.home.or_else(|| db.people.keys().next().copied());
            self.db = db;
            self.status = crate::i18n::trf("Imported {} people.", &["Imported ", " people."], &[(n).to_string()]);
            self.auto_log(&format!("Imported {} people", n), "Gilded Roots", None, "");
            self.dirty = true;
        }
    }

    /// Add people from a file to the open tree: straight in when nobody looks like anyone
    /// already there, otherwise through the review of possible matches.
    pub(crate) fn merge_incoming(&mut self, inc: Db, file: String) {
        {
            let im = ImportMerge::new(&self.db, inc, file);
            if im.order.is_empty() {
                // Nobody in the file looks like anyone in the tree, so there is nothing to decide.
                let ImportMerge { inc, .. } = im;
                if !self.backup() {
                    self.report_open = false;
                    return;
                }
                let (added, _) = merge_into_pairs(&mut self.db, inc, &HashMap::new());
                if self.sel.is_none() {
                    self.sel = self.db.people.keys().next().copied();
                }
                self.status = crate::i18n::trf("Added {} people. None of them looked like anyone already in your tree.", &["Added ", " people. None of them looked like anyone already in your tree."], &[(added).to_string()]);
                self.dirty = true;
            } else {
                self.imerge = Some(im);
                self.report_open = false;
            }
        }
    }

    /// The tree to write to a GEDCOM file: with the sticky notes as private notes, if chosen.
    pub(crate) fn ged_db(&self) -> std::borrow::Cow<'_, Db> {
        if self.settings.sticky_ged && !self.db.stickies.is_empty() {
            std::borrow::Cow::Owned(self.db.clone().with_stickies(true))
        } else {
            std::borrow::Cow::Borrowed(&self.db)
        }
    }

    pub(crate) fn export(&mut self, private: bool) {
        if let Some(path) = rfd::FileDialog::new().set_title(crate::i18n::tr("Save GEDCOM file")).set_directory(start_dir()).set_file_name("gilded-roots.ged").save_file() {
            remember_dir(&path);
            self.status = match write_gedcom(&self.ged_db(), &path, private) {
                Ok(s) | Err(s) => s,
            };
        }
    }

    /// The people File > GEDCOM > Part of the tree would export.
    pub(crate) fn part_people(&self) -> std::collections::BTreeSet<u32> {
        match self.x.part_kind {
            k @ 0..=3 => match self.sel.filter(|s| self.db.people.contains_key(s)) {
                Some(s) => crate::groups::related(&self.db, &self.db.index(), s, k, 0, !self.x.part_no_spouses, false),
                None => Default::default(),
            },
            n => self.db.groups.get(n - 4).map(|g| g.ids.iter().copied().filter(|i| self.db.people.contains_key(i)).collect()).unwrap_or_default(),
        }
    }

    /// Export part of the tree (File > GEDCOM > Part of the tree) in the format chosen there.
    pub(crate) fn export_part(&mut self, private: bool) {
        let ids = self.part_people();
        if ids.is_empty() {
            return;
        }
        let part = crate::groups::keep_only(&self.ged_db(), &ids);
        let stem = match self.x.part_kind {
            k @ 0..=3 => format!("{} - {}", self.sel.and_then(|s| self.db.people.get(&s)).map(|p| p.name.clone()).unwrap_or_default(), crate::groups::REL_KINDS[k].to_lowercase()),
            n => self.db.groups.get(n - 4).map(|g| g.name.clone()).unwrap_or_default(),
        };
        let stem = sanitize(&stem);
        let gedzip = self.x.part_fmt == 2;
        let file = format!("{}.{}", stem, if gedzip { "gdz" } else { "ged" });
        let Some(path) = rfd::FileDialog::new().set_title(crate::i18n::tr("Save part of the tree")).set_directory(start_dir()).set_file_name(&file).save_file() else { return };
        remember_dir(&path);
        let r = if self.x.part_fmt == 0 { write_gedcom(&part, &path, private) } else { write_gedcom7(&part, &path, private, gedzip) };
        self.status = match r {
            Ok(s) | Err(s) => s,
        };
    }

    /// Export as GEDCOM 7: a .ged file (photos in a folder beside it) or a GEDZIP (.gdz) file.
    pub(crate) fn export7(&mut self, private: bool, gedzip: bool) {
        let dlg = if gedzip {
            rfd::FileDialog::new().set_title(crate::i18n::tr("Save GEDZIP file")).set_directory(start_dir()).set_file_name("gilded-roots.gdz").add_filter(crate::i18n::tr("GEDZIP (GEDCOM 7 with photos)"), &["gdz"])
        } else {
            rfd::FileDialog::new().set_title(crate::i18n::tr("Save GEDCOM 7 file")).set_directory(start_dir()).set_file_name("gilded-roots.ged").add_filter("GEDCOM", &["ged"])
        };
        if let Some(path) = dlg.save_file() {
            remember_dir(&path);
            self.status = match write_gedcom7(&self.ged_db(), &path, private, gedzip) {
                Ok(s) | Err(s) => s,
            };
        }
    }

    pub(crate) fn create(&mut self, d: Dlg) {
        let nid = self.db.alloc();
        let full = d.name.trim().to_string();
        let (gn, sn) = split_name(&full);
        self.db.people.insert(nid, Person { name: full.clone(), given: gn, surname: sn, sex: d.sex.clone(), bd: d.bd.trim().to_string(), bp: d.bp.trim().to_string(), dd: d.dd.trim().to_string(), dp: d.dp.trim().to_string(), bud: d.bud.trim().to_string(), bup: d.bup.trim().to_string(), living: d.living && d.dd.trim().is_empty(), notes: d.notes.trim().to_string(), ..Default::default() });
        let me = d.target.or(self.sel);
        if !full.is_empty() {
            self.log_research(&format!("Added {full}"), Some(nid));
        }
        match d.kind {
            Kind::Person => {
                self.sel = Some(nid);
                self.view = View::Person;
            }
            Kind::Father | Kind::Mother => {
                let Some(me) = me else { return };
                let father = d.kind == Kind::Father;
                match self.db.famc(me) {
                    Some(f) => {
                        let fm = self.db.fams.get_mut(&f).unwrap();
                        if father { fm.h = Some(nid) } else { fm.w = Some(nid) }
                    }
                    None => {
                        let fid = self.db.alloc();
                        let mut fm = Family { kids: vec![me], ..Default::default() };
                        if father { fm.h = Some(nid) } else { fm.w = Some(nid) }
                        self.db.fams.insert(fid, fm);
                    }
                }
            }
            Kind::ParentIn(f, father) => {
                let Some(me) = me else { return };
                self.db.add_parent(me, Some(f), father, nid);
            }
            Kind::PartnerIn(f, husband) => {
                if let Some(fm) = self.db.fams.get_mut(&f) {
                    let slot = if husband { &mut fm.h } else { &mut fm.w };
                    if slot.is_none() {
                        *slot = Some(nid);
                    }
                }
            }
            Kind::NewParent(father) => {
                let Some(me) = me else { return };
                self.db.add_parent(me, None, father, nid);
            }
            Kind::Sibling => {
                let Some(me) = me else { return };
                match self.db.famc(me) {
                    Some(f) => self.db.fams.get_mut(&f).unwrap().kids.push(nid),
                    None => {
                        let fid = self.db.alloc();
                        self.db.fams.insert(fid, Family { kids: vec![me, nid], ..Default::default() });
                    }
                }
            }
            Kind::Spouse => {
                let Some(me) = me else { return };
                let me_f = self.db.people[&me].sex == "F";
                let fid = self.db.alloc();
                let (h, w) = if me_f { (nid, me) } else { (me, nid) };
                self.db.fams.insert(fid, Family { h: Some(h), w: Some(w), ..Default::default() });
            }
            Kind::Child(f) => {
                let Some(me) = me else { return };
                let fid = match f {
                    Some(f) => f,
                    None => {
                        let fid = self.db.alloc();
                        let me_f = self.db.people[&me].sex == "F";
                        let mut fm = Family::default();
                        if me_f { fm.w = Some(me) } else { fm.h = Some(me) }
                        self.db.fams.insert(fid, fm);
                        fid
                    }
                };
                self.db.fams.get_mut(&fid).unwrap().kids.push(nid);
            }
        }
    }

    pub(crate) fn is_pristine_sample(&self) -> bool {
        if !self.db.sample {
            return false;
        }
        let s = sample();
        s.people.len() == self.db.people.len()
            && s.fams.len() == self.db.fams.len()
            && s.people.values().all(|sp| {
                self.db.people.values().any(|p| p.name == sp.name && p.bd == sp.bd && p.bp == sp.bp && p.dd == sp.dd && p.notes.is_empty() && p.media.is_empty())
            })
    }

    pub(crate) fn backup(&mut self) -> bool {
        if self.db.people.is_empty() || self.x.practice.is_some() {
            return true;
        }
        let json = match serde_json::to_vec(&self.db) {
            Ok(j) => j,
            Err(e) => {
                self.status = crate::i18n::trf("Could not make a safety backup, so nothing was changed: {}", &["Could not make a safety backup, so nothing was changed: ", ""], &[(e).to_string()]);
                return false;
            }
        };
        match atomic_write(&backup_path(), &json) {
            Ok(_) => true,
            Err(e) => {
                let m = format!("Could not save a safety backup ({}), so nothing was changed.", io_msg(&e));
                self.status = m.clone();
                self.notice = Some(m);
                false
            }
        }
    }

    pub(crate) fn restore(&mut self) {
        match read_db(&backup_path()) {
            Ok(mut old) => {
                fix_names(&mut old);
                if !self.backup() {
                    return;
                }
                self.sel = old.people.keys().next().copied();
                self.db = old;
                self.back.clear();
                self.fwd.clear();
                self.dirty = true;
                self.status = crate::i18n::tr("Restored your previous tree. Your last tree was saved as the new backup.").to_string();
            }
            Err(_) => self.status = crate::i18n::tr("No usable backup found yet.").to_string(),
        }
    }

    pub(crate) fn request_wipe(&mut self, w: Wipe) {
        if w == Wipe::Restore || self.db.people.is_empty() || self.is_pristine_sample() {
            self.run_wipe(w);
        } else {
            self.wipe = Some(w);
        }
    }

    pub(crate) fn run_wipe(&mut self, w: Wipe) {
        if w == Wipe::Restore {
            self.restore();
            return;
        }
        if !self.backup() {
            return;
        }
        match w {
            Wipe::Sample => {
                self.db = sample();
                self.sel = self.db.home.or_else(|| self.db.people.keys().next().copied());
            }
            Wipe::Empty => {
                self.db = Db::default();
                self.sel = None;
            }
            Wipe::Import => self.import(),
            Wipe::Restore => {}
        }
        self.back.clear();
        self.fwd.clear();
        self.dirty = true;
    }
}

impl App {
    pub(crate) fn change_data_folder(&mut self) {
        let Some(parent) = rfd::FileDialog::new().set_title(crate::i18n::tr("Choose where to keep your tree (a folder named Gilded Roots is made inside it)")).set_directory(std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from).unwrap_or_else(start_dir)).pick_folder() else {
            return;
        };
        let target = parent.join("Gilded Roots");
        let src = data_dir();
        if target == src {
            return;
        }
        if target.join("tree.json").exists() {
            self.status = crate::i18n::tr("That folder already holds a tree. Choose a different place.").to_string();
            return;
        }
        self.persist();
        match copy_dir(&src, &target) {
            Ok(_) if std::fs::read(src.join("tree.json")).ok() == std::fs::read(target.join("tree.json")).ok() => {
                if std::fs::write(config_dir().join("location.txt"), target.to_string_lossy().as_bytes()).is_ok() {
                    self.status = crate::i18n::trf("Your tree is now kept in {}. The old folder was left untouched.", &["Your tree is now kept in ", ". The old folder was left untouched."], &[(target.display()).to_string()]);
                } else {
                    self.status = crate::i18n::tr("Copied, but could not save the new location, so the old folder is still in use.").to_string();
                }
            }
            _ => {
                self.status = crate::i18n::tr("Could not copy your data to that folder, so nothing was changed.").to_string();
            }
        }
    }

    pub(crate) fn make_portable(&mut self) {
        let Some(target) = portable_dir() else {
            self.status = crate::i18n::tr("Could not find where the app is stored.").to_string();
            return;
        };
        if target.is_dir() {
            self.status = crate::i18n::tr("This copy is already portable.").to_string();
            return;
        }
        self.persist();
        // every tree comes along (the main one and those under More trees)
        let src = base_dir();
        match copy_dir(&src, &target) {
            Ok(_) => {
                self.status = crate::i18n::tr("Portable mode is on. Your data is now kept in the FamilyTreeData folder next to the app.").to_string();
            }
            Err(e) => {
                let _ = std::fs::remove_dir_all(&target);
                self.status = crate::i18n::trf("Could not create a folder next to the app ({}). Try moving the app to a folder you can write to, such as your Desktop or a USB stick.", &["Could not create a folder next to the app (", "). Try moving the app to a folder you can write to, such as your Desktop or a USB stick."], &[(e).to_string()]);
            }
        }
    }
}

impl App {
    pub(crate) fn restore_from_file(&mut self) {
        let dir = data_dir().join("backups");
        let Some(path) = rfd::FileDialog::new().set_directory(dir).add_filter(crate::i18n::tr("Backup"), &["json"]).pick_file() else { return };
        self.restore_path(&path);
    }

    pub(crate) fn restore_path(&mut self, path: &Path) {
        let path = path.to_path_buf();
        if let Err(e) = verify_backup(&path) {
            self.status = crate::i18n::trf("That backup is damaged and was not used: {}", &["That backup is damaged and was not used: ", ""], std::slice::from_ref(&(e)));
            self.notice = Some(self.status.clone());
            return;
        }
        match read_db(&path) {
            Ok(mut old) => {
                fix_names(&mut old);
                if !self.backup() {
                    return;
                }
                self.sel = old.people.keys().next().copied();
                self.db = old;
                self.dirty = true;
                self.status = crate::i18n::tr("Restored from that backup. Your previous tree was saved as the last backup.").to_string();
                self.spawn_media_job(true);
            }
            Err(e) => self.status = crate::i18n::trf("That file could not be read as a backup: {}", &["That file could not be read as a backup: ", ""], std::slice::from_ref(&(e))),
        }
    }
}

impl App {
    /// File > Save Family Tree Archive: first the window that asks about a password.
    pub(crate) fn save_archive_pick(&mut self) {
        if self.x.practice.is_some() {
            self.status = crate::i18n::tr("This is the sample family; go back to your tree to archive it.").into();
            return;
        }
        self.x.arch_save = Some((false, String::new(), String::new()));
    }

    /// Choose where to save the archive, then make it (locked when a password is given).
    pub(crate) fn save_archive_to(&mut self, password: Option<String>) {
        let name = format!("Gilded Roots archive {}.zip", today());
        if let Some(path) = rfd::FileDialog::new().set_title(crate::i18n::tr("Save Family Tree Archive")).set_directory(start_dir()).set_file_name(&name).add_filter(crate::i18n::tr("Family Tree Archive"), &["zip"]).save_file() {
            remember_dir(&path);
            let db = self.db.clone();
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let locked = password.is_some();
                let r = archive::write_archive_locked(&db, &path, password.as_deref()).map(|i| {
                    format!(
                        "Saved the Family Tree Archive {} ({} people, {} families, {} photos and documents){}. Keep a copy somewhere safe.",
                        path.display(),
                        i.people,
                        i.families,
                        i.media,
                        if locked { ", locked with your password" } else { "" }
                    )
                });
                let _ = tx.send(r);
            });
            self.x.arch_job = Some(rx);
            self.status = crate::i18n::tr("Making the Family Tree Archive...").into();
        }
    }

    pub(crate) fn open_archive_pick(&mut self) {
        if let Some(path) = rfd::FileDialog::new().set_title(crate::i18n::tr("Open Family Tree Archive")).set_directory(start_dir()).add_filter(crate::i18n::tr("Family Tree Archive"), &["zip"]).pick_file() {
            remember_dir(&path);
            if archive::is_locked(&path) {
                self.x.arch_unlock = Some((path, String::new(), String::new()));
                return;
            }
            self.x.arch_pw = None;
            match archive::read_info(&path) {
                Ok(info) => self.x.arch_confirm = Some((path, info)),
                Err(e) => {
                    self.status = e.clone();
                    self.notice = Some(e);
                }
            }
        }
    }
}

impl App {
    /// Make a backup now: the checked copy in the backups folder, the photos mirror, and (when a
    /// second folder is chosen) a Family Tree Archive there.
    pub(crate) fn backup_now(&mut self, force: bool) {
        if self.x.practice.is_some() || self.db.people.is_empty() {
            return;
        }
        BACKUP_KEEP.store(self.settings.backup_keep, Ordering::Relaxed);
        BACKUP_HOURLY.store(self.settings.backup_every == 1, Ordering::Relaxed);
        match dated_backup_in(&data_dir().join("backups"), &self.db, force) {
            Ok(made) => {
                if force {
                    self.status = crate::i18n::tr("Backup saved and checked.").to_string();
                }
                if made || force {
                    self.spawn_media_job(false);
                    crate::settings::write_found_file(&self.settings);
                    // the plain-text family record and a GEDCOM copy, beside the backups and in
                    // the second folder, in case the backups themselves are ever damaged
                    {
                        let db = self.db.clone();
                        let mut dirs = vec![data_dir().join("backups")];
                        let extra = PathBuf::from(self.settings.backup_extra.trim());
                        if !self.settings.backup_extra.trim().is_empty() && extra.is_dir() {
                            dirs.push(extra);
                        }
                        let keep = self.settings.backup_keep.clamp(3, 14);
                        std::thread::spawn(move || {
                            for d in dirs {
                                let _ = crate::familyrecord::write_record_in(&d, &db, keep);
                            }
                        });
                    }
                    let extra = self.settings.backup_extra.trim().to_string();
                    if !extra.is_empty() && self.x.arch_job.is_none() {
                        let dir = PathBuf::from(&extra);
                        if dir.is_dir() {
                            let db = self.db.clone();
                            let keep = self.settings.backup_keep;
                            let (tx, rx) = std::sync::mpsc::channel();
                            std::thread::spawn(move || {
                                let path = dir.join(format!("Gilded Roots archive {}.zip", today()));
                                let r = archive::write_archive(&db, &path).map(|_| format!("Backup saved, and an archive copy was saved in {}", dir.display()));
                                // keep only the newest archives there too
                                if let Ok(rd) = std::fs::read_dir(&dir) {
                                    let mut v: Vec<PathBuf> = rd.filter_map(|e| e.ok()).map(|e| e.path()).filter(|p| p.file_name().map(|n| n.to_string_lossy().starts_with("Gilded Roots archive ") && n.to_string_lossy().ends_with(".zip")).unwrap_or(false)).collect();
                                    v.sort();
                                    while v.len() > keep.max(3) {
                                        let _ = std::fs::remove_file(v.remove(0));
                                    }
                                }
                                let _ = tx.send(r);
                            });
                            self.x.arch_job = Some(rx);
                        } else {
                            self.status = crate::i18n::trf("Backup saved, but the second-copy folder {} is not available (is the drive plugged in?).", &["Backup saved, but the second-copy folder ", " is not available (is the drive plugged in?)."], std::slice::from_ref(&(extra)));
                        }
                    }
                }
            }
            Err(e) => {
                self.status = crate::i18n::trf("Backup failed: {}", &["Backup failed: ", ""], std::slice::from_ref(&(e)));
                self.notice = Some(self.status.clone());
            }
        }
    }

    /// Called after changes: makes a backup when one is due by the chosen frequency.
    pub(crate) fn backup_if_due(&mut self, now: f64) {
        if now - self.x.backup_check < 60.0 {
            return;
        }
        self.x.backup_check = now;
        let bdir = data_dir().join("backups");
        let newest = list_backups(&bdir).into_iter().filter_map(|n| std::fs::metadata(bdir.join(n)).and_then(|m| m.modified()).ok()).max();
        let age = newest.and_then(|t| t.elapsed().ok()).map(|d| d.as_secs()).unwrap_or(u64::MAX);
        let due = match self.settings.backup_every {
            1 => age >= 3600,
            2 => age >= 7 * 86400,
            _ => today() != self.last_backup_day || age >= 86400,
        };
        if due {
            self.backup_now(false);
            self.last_backup_day = today();
        }
    }

    /// Switch to another tree ("" = the main tree). The open one is saved first.
    /// Remember the open tree's title and size for the list of trees.
    pub(crate) fn note_tree_info(&mut self) {
        let info = (self.db.title.trim().to_string(), self.db.people.len());
        if self.x.practice.is_none() && self.settings.tree_info.get(&self.settings.current_tree) != Some(&info) {
            self.settings.tree_info.insert(self.settings.current_tree.clone(), info);
            save_settings(&self.settings);
        }
    }

    pub(crate) fn switch_tree(&mut self, name: &str) {
        if self.x.practice.is_some() {
            self.end_practice();
        }
        if self.dirty && !self.persist() {
            self.status = crate::i18n::tr("Your changes could not be saved, so the tree was not switched.").into();
            return;
        }
        self.editing = None;
        self.note_tree_info();
        if let Ok(mut g) = CURRENT_TREE.lock() {
            *g = if name.is_empty() { None } else { Some(name.to_string()) };
        }
        let _ = std::fs::create_dir_all(data_dir());
        let (mut db, notice) = load_from(&data_dir());
        fix_names(&mut db);
        self.db = db;
        self.db.home = self.db.home.filter(|h| self.db.people.contains_key(h));
        self.sel = self.db.home.or_else(|| self.db.people.keys().next().copied());
        self.settings.current_tree = name.to_string();
        note_recent_tree(&mut self.settings.recent_trees, name, unix_secs());
        save_settings(&self.settings);
        self.back.clear();
        self.fwd.clear();
        self.undo.clear();
        self.redo.clear();
        self.viewing = None;
        self.x.album = None;
        self.hl = None;
        self.dirty = false;
        self.last_json = serde_json::to_string(&self.db).unwrap_or_default();
        self.tree_replaced();
        self.remember_state();
        self.x.geo_cache.clear();
        self.x.stats = None;
        self.last_backup_day = String::new();
        self.status = if notice.is_empty() { format!("Opened {}.", if self.db.title.trim().is_empty() { tree_title(name) } else { self.db.title.trim().to_string() }) } else { notice };
        self.look_for_files_again(true);
    }
}

impl App {
    /// File > GEDCOM: every way to bring a tree in or send it out, in one window.
    pub(crate) fn gedcom_window(&mut self, ctx: &egui::Context) {
        if !self.x.ged_open {
            return;
        }
        let tr = crate::i18n::tr;
        let mut open = true;
        let mut close = false;
        crate::look::window_of("ged_open", crate::look::wtitle(tr("GEDCOM: import and export"))).id(egui::Id::new("gedcom_window")).open(&mut open).collapsible(false).resizable(false).default_width(520.0).show(ctx, |ui| {
            ui.label(RichText::new(tr("GEDCOM is the file every family history program and website can read and write.")).small().weak());
            ui.add_space(6.0);
            let section = |ui: &mut egui::Ui, title: &str, note: &str, add: &mut dyn FnMut(&mut egui::Ui)| {
                egui::Frame::group(ui.style()).rounding(6.0).inner_margin(egui::Margin::symmetric(12.0, 8.0)).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.label(RichText::new(title).strong());
                    if !note.is_empty() {
                        ui.label(RichText::new(note).small().weak());
                    }
                    ui.add_space(2.0);
                    ui.horizontal_wrapped(|ui| add(ui));
                });
                ui.add_space(6.0);
            };
            // two clearly separate halves: what comes in, and what goes out
            let head = |ui: &mut egui::Ui, title: &str, note: &str| {
                ui.add_space(4.0);
                ui.label(RichText::new(title).size(19.0).strong().color(ui.visuals().hyperlink_color));
                ui.label(RichText::new(note).small().weak());
                ui.add_space(4.0);
            };
            head(ui, tr("Import: bring a tree in"), tr("Adds people from another program or website's file to Gilded Roots."));
            section(ui, tr("From a file"), tr("A GEDCOM file (5.5, 5.5.1 or 7), a GEDZIP, or another program's file."), &mut |ui| {
                if ui.button(tr("Import a tree...")).clicked() {
                    self.imp_open = crate::winframe::ask("imp_open");
                    close = true;
                }
            });
            ui.add_space(4.0);
            ui.separator();
            head(ui, tr("Export: save your tree for another program"), tr("Makes a file of your tree to open in another program, upload to a website or send to family. Your tree here is not changed."));
            section(ui, tr("GEDCOM 5.5.1"), tr("Works with nearly every program and website. If in doubt, use this."), &mut |ui| {
                if ui.button(tr("Export everything...")).clicked() {
                    self.export(false);
                    close = true;
                }
                if ui.button(tr("Export, living people private...")).clicked() {
                    self.export(true);
                    close = true;
                }
            });
            section(ui, tr("GEDCOM 7"), tr("The newer GEDCOM. Some programs can't read it yet."), &mut |ui| {
                if ui.button(tr("Export everything...")).clicked() {
                    self.export7(false, false);
                    close = true;
                }
                if ui.button(tr("Export, living people private...")).clicked() {
                    self.export7(true, false);
                    close = true;
                }
            });
            section(ui, tr("GEDZIP with photos"), tr("One .gdz file holding the GEDCOM 7 file and every photo and document."), &mut |ui| {
                if ui.button(tr("Export everything...")).clicked() {
                    self.export7(false, true);
                    close = true;
                }
                if ui.button(tr("Export, living people private...")).clicked() {
                    self.export7(true, true);
                    close = true;
                }
            });
            // part of the tree: one person's line, or a saved group
            egui::Frame::group(ui.style()).rounding(6.0).inner_margin(egui::Margin::symmetric(12.0, 8.0)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(RichText::new(tr("Part of the tree")).strong());
                ui.label(RichText::new(tr("Only some people: one person's ancestors or descendants, or a group you made in Lists > Groups.")).small().weak());
                ui.add_space(2.0);
                let who = self.sel.filter(|s| self.db.people.contains_key(s));
                let label = |k: usize| -> String {
                    match k {
                        0..=3 => format!("{} {}", crate::i18n::trv(crate::groups::REL_KINDS[k]), who.map(|w| format!("({})", self.db.label(w))).unwrap_or_default()),
                        n => self.db.groups.get(n - 4).map(|g| format!("{}: {}", tr("Group"), g.name)).unwrap_or_default(),
                    }
                };
                let mut k = self.x.part_kind;
                if k >= 4 && self.db.groups.get(k - 4).is_none() {
                    k = 0;
                }
                ui.horizontal(|ui| {
                    ui.label(tr("Who:"));
                    egui::ComboBox::from_id_salt("part_kind").width(300.0).selected_text(label(k)).show_ui(ui, |ui| {
                        for i in 0..4 + self.db.groups.len() {
                            if ui.selectable_label(k == i, label(i)).clicked() {
                                k = i;
                            }
                        }
                    });
                });
                self.x.part_kind = k;
                if k < 4 {
                    let mut with = !self.x.part_no_spouses;
                    if ui.checkbox(&mut with, tr("with their husbands and wives")).changed() {
                        self.x.part_no_spouses = !with;
                    }
                }
                let ids = self.part_people();
                ui.horizontal(|ui| {
                    ui.label(tr("Format:"));
                    for (f, l) in [(0u8, "GEDCOM 5.5.1"), (1, "GEDCOM 7"), (2, "GEDZIP")] {
                        ui.radio_value(&mut self.x.part_fmt, f, l);
                    }
                });
                ui.label(RichText::new(crate::i18n::trf("{} people", &["", " people"], &[ids.len().to_string()])).small().weak());
                ui.horizontal_wrapped(|ui| {
                    let ok = !ids.is_empty();
                    if ui.add_enabled(ok, egui::Button::new(tr("Export everything..."))).clicked() {
                        self.export_part(false);
                        close = true;
                    }
                    if ui.add_enabled(ok, egui::Button::new(tr("Export, living people private..."))).clicked() {
                        self.export_part(true);
                        close = true;
                    }
                });
            });
            ui.add_space(6.0);
            ui.label(RichText::new(tr("Living people private: living people are shown as \"Living\", with no dates or places.")).small().weak());
        });
        if !open || close {
            self.x.ged_open = false;
        }
    }
}
