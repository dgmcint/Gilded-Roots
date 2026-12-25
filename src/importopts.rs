//! The Import options window: choosing a GEDCOM (or .paf, or saved tree) file reads it and shows
//! what is in it, then lets you choose where it goes, which people and what kinds of details to
//! bring in, before anything is imported. The original file is never changed.

use super::*;
use crate::website::trf;
use crate::groups::{keep_only, related};

/// LDS ordinance tags in GEDCOM.
const LDS_TAGS: [&str; 7] = ["BAPL", "CONL", "INIT", "ENDL", "SLGC", "SLGS", "WAC"];
/// Contact details on a person in GEDCOM.
const CONTACT_TAGS: [&str; 5] = ["ADDR", "PHON", "EMAIL", "WWW", "FAX"];

/// What to bring in from a file. Remembered for next time.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
#[serde(default)]
pub(crate) struct ImportChoices {
    /// 0 add to the open tree, 1 replace the open tree, 2 a new tree of its own.
    pub(crate) place: u8,
    /// 0 everyone, 1 ancestors of a person, 2 descendants, 3 both.
    pub(crate) who: u8,
    pub(crate) no_living: bool,
    pub(crate) notes: bool,
    pub(crate) sources: bool,
    /// Photos and documents found next to the file (copied in).
    pub(crate) files: bool,
    /// Links to photos on websites (Ancestry, MyHeritage).
    pub(crate) links: bool,
    pub(crate) lds: bool,
    pub(crate) contact: bool,
    pub(crate) tasks: bool,
    /// Details only the program that made the file understands (kept so they go back out on export).
    pub(crate) other: bool,
    /// Open the Places window afterwards to tidy place names.
    pub(crate) tidy_places: bool,
}

impl Default for ImportChoices {
    fn default() -> Self {
        ImportChoices { place: 0, who: 0, no_living: false, notes: true, sources: true, files: true, links: true, lds: true, contact: true, tasks: true, other: true, tidy_places: false }
    }
}

/// Leaves out of a GEDCOM file's text the kinds of details not wanted: a line goes with
/// everything under it. The header (which names the program) is never touched.
pub(crate) fn filter_ged(text: &str, c: &ImportChoices) -> String {
    if c.notes && c.sources && (c.files || c.links) && c.lds && c.contact && c.tasks {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut skip_below: Option<u32> = None;
    let mut record = String::new();
    for line in text.lines() {
        let t = line.trim_start_matches(['\u{feff}', ' ', '\t']);
        let mut parts = t.split_whitespace();
        let Some(level) = parts.next().and_then(|l| l.parse::<u32>().ok()) else {
            if skip_below.is_none() {
                out.push_str(line);
                out.push('\n');
            }
            continue;
        };
        if let Some(s) = skip_below {
            if level > s {
                continue;
            }
            skip_below = None;
        }
        let first = parts.next().unwrap_or("");
        let tag = if first.starts_with('@') { parts.next().unwrap_or("") } else { first };
        if level == 0 {
            record = tag.to_string();
        }
        let drop = record != "HEAD"
            && ((!c.notes && tag == "NOTE")
                || (!c.sources && (tag == "SOUR" || tag == "REPO"))
                || (!c.files && !c.links && tag == "OBJE")
                || (!c.lds && LDS_TAGS.contains(&tag))
                || (!c.contact && level == 1 && record == "INDI" && CONTACT_TAGS.contains(&tag))
                || (!c.tasks && tag == "_TODO"));
        if drop {
            skip_below = Some(level);
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

/// The choices that are easier to carry out on the tree once it is read: photos and links,
/// and details only another program understands.
pub(crate) fn after_import_choices(db: &mut Db, c: &ImportChoices) {
    let keep = |m: &Media| {
        let online = m.file.is_empty() && is_url(&m.path);
        if online { c.links } else { c.files }
    };
    for p in db.people.values_mut() {
        p.media.retain(keep);
    }
    for f in db.fams.values_mut() {
        f.media.retain(keep);
    }
    db.each_cite_mut(&mut |ct| ct.media.retain(keep));
    if !c.other {
        // every "extra" (pieces kept for the program that made the file) except on photos and
        // documents, where they can say what kind of item it is (a story, say)
        fn strip(v: &mut serde_json::Value) {
            match v {
                serde_json::Value::Object(o) => {
                    let is_media = o.contains_key("file") || o.contains_key("form") || o.contains_key("path");
                    if !is_media {
                        o.remove("extra");
                    }
                    o.remove("records");
                    for x in o.values_mut() {
                        strip(x);
                    }
                }
                serde_json::Value::Array(a) => a.iter_mut().for_each(strip),
                _ => {}
            }
        }
        if let Ok(mut v) = serde_json::to_value(&*db) {
            strip(&mut v);
            if let Ok(d) = serde_json::from_value::<Db>(v) {
                *db = d;
            }
        }
    }
}

/// The people to keep from a file: everyone, or a person's ancestors and/or descendants, with
/// or without living people.
pub(crate) fn import_people(db: &Db, c: &ImportChoices, root: Option<u32>) -> Option<BTreeSet<u32>> {
    let mut keep: BTreeSet<u32> = match (c.who, root) {
        (1..=3, Some(r)) if db.people.contains_key(&r) => {
            let ix = db.index();
            let mut s = related(db, &ix, r, (c.who - 1) as usize, 0, false, false);
            s.insert(r);
            s
        }
        _ => db.people.keys().copied().collect(),
    };
    if c.no_living {
        keep.retain(|id| db.people.get(id).is_some_and(|p| !probably_living(p)));
    }
    if keep.len() == db.people.len() {
        None
    } else {
        Some(keep)
    }
}

/// Someone to leave out as living: marked living, or with no death or burial recorded and
/// born within the last 110 years (other programs' files do not mark who is living).
pub(crate) fn probably_living(p: &Person) -> bool {
    if p.living {
        return true;
    }
    if !p.dd.trim().is_empty() || !p.dp.trim().is_empty() || !p.bud.trim().is_empty() || !p.bup.trim().is_empty() || p.fx.contains_key("DEAT") || p.fx.contains_key("BURI") {
        return false;
    }
    let this_year: i32 = today().get(..4).and_then(|y| y.parse().ok()).unwrap_or(2026);
    match parse_date(&p.bd).0.or_else(|| parse_date(&p.chd).0) {
        Some(y) => y > this_year - 110,
        None => p.name.trim().eq_ignore_ascii_case("living") || p.given.trim().eq_ignore_ascii_case("living"),
    }
}

pub(crate) fn is_lds(e: &Event) -> bool {
    e.kind.starts_with("LDS ") || LDS_TAGS.contains(&e.kind.as_str()) || LDS_TAGS.contains(&e.tag.as_str())
}

/// The tree with no LDS ordinances in it: what is printed and shown when they are turned off in
/// Settings. The tree itself always keeps them.
pub(crate) fn without_lds(mut db: Db) -> Db {
    db.people.values_mut().for_each(|p| p.events.retain(|e| !is_lds(e)));
    db.fams.values_mut().for_each(|f| f.events.retain(|e| !is_lds(e)));
    db
}

/// What is in a file, for the window.
#[derive(Default, Clone)]
pub(crate) struct ImportCounts {
    pub(crate) living: usize,
    pub(crate) notes: usize,
    pub(crate) lds: usize,
    pub(crate) files_found: usize,
    pub(crate) files_missing: usize,
    pub(crate) links: usize,
    pub(crate) contacts: usize,
    pub(crate) tasks: usize,
}

pub(crate) fn import_counts(db: &Db, base: &Path) -> ImportCounts {
    let mut n = ImportCounts::default();
    let mut media = |m: &Media| {
        if m.file.is_empty() && is_url(&m.path) {
            n.links += 1;
        } else if find_media_source(&m.path, base).is_some() {
            n.files_found += 1;
        } else {
            n.files_missing += 1;
        }
    };
    for p in db.people.values() {
        p.media.iter().for_each(&mut media);
    }
    for f in db.fams.values() {
        f.media.iter().for_each(&mut media);
    }
    for p in db.people.values() {
        n.living += probably_living(p) as usize;
        n.notes += !p.notes.trim().is_empty() as usize + p.events.iter().chain(p.fx.values()).filter(|e| !e.note.trim().is_empty()).count();
        n.lds += p.events.iter().filter(|e| is_lds(e)).count();
        n.contacts += !p.contact.is_empty() as usize;
        n.tasks += p.todos.len();
    }
    n.notes += db.notes.len();
    for f in db.fams.values() {
        n.notes += !f.notes.trim().is_empty() as usize;
        n.lds += f.events.iter().filter(|e| is_lds(e)).count();
    }
    n
}

/// A file read and waiting for the choices.
pub(crate) struct ImportPending {
    pub(crate) src: ImportSource,
    pub(crate) preview: Db,
    pub(crate) rep: ImportReport,
    pub(crate) counts: ImportCounts,
    pub(crate) root: Option<u32>,
    pub(crate) root_q: String,
    pub(crate) tree_name: String,
    pub(crate) error: String,
    /// For a tree rebuilt from a family record: the photos and files found, and how many it names.
    pub(crate) files: Vec<(String, PathBuf)>,
    pub(crate) files_named: usize,
}

impl App {
    /// File > Import: choose a file, read it, and open the options window.
    pub(crate) fn start_import(&mut self) {
        // No file-type filter: some programs and drives give GEDCOM files odd or missing extensions, and a filter greys them out.
        let Some(path) = rfd::FileDialog::new().set_title(crate::i18n::tr("Choose a GEDCOM file (.ged or .gdz), a PAF file (.paf), an Ancestral Quest file (.aq or .aqz) or a saved tree (.json)")).set_directory(start_dir()).pick_file() else { return };
        remember_dir(&path);
        self.open_import(&path);
    }

    /// Read a file and show what is in it, with the choices (nothing is brought in yet).
    pub(crate) fn open_import(&mut self, path: &Path) {
        match load_import(path) {
            Ok(src) => {
                let (preview, rep) = parse_import(&src, &ImportChoices::default(), false);
                let counts = import_counts(&preview, path.parent().unwrap_or(Path::new(".")));
                let root = preview.home.filter(|h| preview.people.contains_key(h)).or_else(|| preview.people.keys().next().copied());
                let stem = path.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
                // a tree rebuilt from a family record comes in whole, as a new tree beside the others
                let mut c = if src.rebuilt { ImportChoices { place: 2, ..Default::default() } } else { self.settings.import.clone() };
                if self.is_pristine_sample() || self.db.people.is_empty() {
                    // nothing to add to: the file becomes the tree
                    if c.place == 0 || src.rebuilt {
                        c.place = 1;
                    }
                }
                self.x.import_choices = c;
                let files = if src.rebuilt { crate::recordread::find_files(&preview, path, None) } else { Vec::new() };
                let files_named = if src.rebuilt { crate::mediafind::named(&preview).len() } else { 0 };
                self.x.import = Some(ImportPending { files, files_named, src, preview, rep, counts, root, root_q: String::new(), tree_name: sanitize_tree_name(&stem), error: String::new() });
            }
            Err(e) => self.status = e,
        }
    }

    pub(crate) fn import_window(&mut self, ctx: &egui::Context) {
        let Some(pend) = self.x.import.as_mut() else { return };
        let mut open = true;
        let mut cancel = false;
        let mut go = false;
        let c = &mut self.x.import_choices;
        let json = pend.src.json.is_some();
        let empty_here = self.db.people.is_empty() || self.db.sample;
        crate::look::window(crate::look::wtitle(crate::i18n::tr("Import options"))).id(egui::Id::new("import_opts")).open(&mut open).collapsible(false).default_width(600.0).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
            let r = &pend.rep;
            let n = &pend.counts;
            ui.label(RichText::new(&r.file).strong().size(16.0));
            ui.label(RichText::new(format!("{}{}", if r.program.is_empty() { "GEDCOM file".to_string() } else { format!("From {}", r.program) }, if r.gedcom_version.is_empty() { String::new() } else { format!(" (GEDCOM {})", r.gedcom_version) })).weak());
            ui.add_space(4.0);
            egui::Grid::new("imp_counts").num_columns(4).spacing([18.0, 3.0]).show(ui, |ui| {
                let cell = |ui: &mut egui::Ui, n: usize, what: &str| {
                    ui.label(RichText::new(format!("{}", n)).strong());
                    ui.label(what);
                };
                cell(ui, r.people, "people");
                cell(ui, r.families, "families");
                ui.end_row();
                cell(ui, r.sources, "sources");
                cell(ui, r.citations, "citations");
                ui.end_row();
                cell(ui, n.notes, "notes");
                cell(ui, r.events, "events");
                ui.end_row();
                cell(ui, n.files_found + n.files_missing, crate::i18n::tr("photos and documents"));
                cell(ui, n.links, crate::i18n::tr("links to photos on websites"));
                ui.end_row();
                cell(ui, n.lds, crate::i18n::tr("LDS ordinances"));
                cell(ui, n.living, crate::i18n::tr("living people"));
                ui.end_row();
                if n.tasks > 0 || n.contacts > 0 || r.kept_total() > 0 {
                    cell(ui, n.tasks, crate::i18n::tr("research tasks"));
                    cell(ui, r.kept_total(), crate::i18n::tr("other details"));
                    ui.end_row();
                }
            });
            if !json && n.files_found + n.files_missing > 0 {
                ui.label(RichText::new(crate::i18n::trf("{} of the photo and document files were found next to the file; {} were not.", &["", " of the photo and document files were found next to the file; ", " were not."], &[(n.files_found).to_string(), (n.files_missing).to_string()])).small().weak());
            }
            if pend.files_named > 0 {
                let missing = pend.files_named - pend.files.len();
                let words = trf("Photos and files: {} of the {} it names were found on this computer.", &[&pend.files.len().to_string(), &pend.files_named.to_string()]);
                if missing == 0 {
                    ui.label(words);
                } else {
                    ui.label(RichText::new(words).color(ui.visuals().warn_fg_color));
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(crate::i18n::tr("Choose the folder they are in...")).on_hover_text(crate::i18n::tr("A media folder or a copy of one, on a USB drive for example. The folders inside it are looked in too.")).clicked() {
                            if let Some(dir) = rfd::FileDialog::new().set_title(crate::i18n::tr("Choose the folder they are in")).set_directory(pend.src.path.parent().unwrap_or(Path::new("."))).pick_folder() {
                                let had = pend.files.len();
                                pend.files = crate::recordread::find_files(&pend.preview, &pend.src.path, Some(&dir));
                                pend.error = if pend.files.len() == had { crate::i18n::tr("None of the missing photos and files are in that folder.").to_string() } else { String::new() };
                            }
                        }
                        ui.label(RichText::new(crate::i18n::tr("Or import without them, and use File > Backups > Find missing photos and files later.")).small().weak());
                    });
                }
            }
            ui.separator();

            ui.label(RichText::new(crate::i18n::tr("Where")).strong());
            ui.add_enabled_ui(!empty_here, |ui| {
                ui.radio_value(&mut c.place, 0, crate::i18n::tr("Add to my tree (you check and confirm every possible match)"));
            });
            ui.radio_value(&mut c.place, 1, if empty_here { crate::i18n::tr("Make it my tree") } else { crate::i18n::tr("Replace my tree with it (a backup is made first)") });
            ui.horizontal(|ui| {
                ui.radio_value(&mut c.place, 2, crate::i18n::tr("A new tree of its own, named"));
                ui.add_enabled(c.place == 2, egui::TextEdit::singleline(&mut pend.tree_name).desired_width(200.0));
            });
            if c.place == 2 {
                ui.label(RichText::new(crate::i18n::tr("Kept under File > Trees. Your open tree is saved and left as it is.")).small().weak());
            }
            ui.add_space(4.0);

            ui.label(RichText::new(crate::i18n::tr("People")).strong());
            ui.horizontal_wrapped(|ui| {
                for (k, l) in [(0u8, "Everyone"), (1, "Ancestors of..."), (2, "Descendants of..."), (3, "Ancestors and descendants of...")] {
                    ui.radio_value(&mut c.who, k, crate::i18n::trv(l));
                }
            });
            if c.who != 0 {
                let who = pend.root.and_then(|r| pend.preview.people.get(&r)).map(|p| format!("{} {}", p.name, life(p))).unwrap_or_else(|| "nobody chosen".to_string());
                ui.horizontal(|ui| {
                    ui.label(crate::i18n::tr("Person:"));
                    ui.label(RichText::new(who).strong());
                    ui.add(egui::TextEdit::singleline(&mut pend.root_q).hint_text(crate::i18n::tr("Type a name to choose someone else")).desired_width(220.0));
                });
                let q = pend.root_q.trim().to_lowercase();
                if !q.is_empty() {
                    let mut hits: Vec<(&u32, &Person)> = pend.preview.people.iter().filter(|(_, p)| p.name.to_lowercase().contains(&q)).take(8).collect();
                    hits.sort_by(|a, b| a.1.name.cmp(&b.1.name));
                    for (id, p) in hits {
                        if ui.selectable_label(pend.root == Some(*id), format!("{} {}", p.name, life(p))).clicked() {
                            pend.root = Some(*id);
                            pend.root_q.clear();
                        }
                    }
                }
            }
            ui.checkbox(&mut c.no_living, crate::i18n::trf("Leave out living people ({})", &["Leave out living people (", ")"], &[(n.living).to_string()]));
            ui.add_space(4.0);

            ui.label(RichText::new(crate::i18n::tr("What to include")).strong());
            if json {
                ui.label(RichText::new(if pend.src.rebuilt { crate::i18n::tr("The tree is rebuilt from the text: everything that could be read comes in. A GEDCOM file of it is saved beside the family record.") } else { crate::i18n::tr("This is a tree saved by Gilded Roots: everything in it comes in.") }).small().weak());
            }
            ui.add_enabled_ui(!json, |ui| {
                egui::Grid::new("imp_what").num_columns(2).spacing([24.0, 2.0]).show(ui, |ui| {
                    ui.checkbox(&mut c.notes, crate::i18n::tr("Notes"));
                    ui.checkbox(&mut c.sources, crate::i18n::tr("Sources and citations"));
                    ui.end_row();
                    ui.checkbox(&mut c.files, crate::i18n::tr("Photos and documents found with the file"));
                    ui.checkbox(&mut c.links, crate::i18n::tr("Links to photos on websites (Ancestry, MyHeritage)"));
                    ui.end_row();
                    ui.checkbox(&mut c.lds, crate::i18n::tr("LDS ordinances"));
                    ui.checkbox(&mut c.contact, crate::i18n::tr("Addresses and contact details"));
                    ui.end_row();
                    ui.checkbox(&mut c.tasks, crate::i18n::tr("Research tasks"));
                    ui.checkbox(&mut c.other, crate::i18n::tr("Other details from the program that made it")).on_hover_text(crate::i18n::tr("Details Gilded Roots has no place for. Kept, so they go back out when you export a GEDCOM file."));
                    ui.end_row();
                });
            });
            ui.checkbox(&mut c.tidy_places, crate::i18n::tr("Open the Places window afterwards, to tidy place names (such as \"USA\" and \"United States\")"));
            ui.separator();

            // what will happen, in a sentence
            let keep = import_people(&pend.preview, c, pend.root);
            let people = keep.as_ref().map_or(pend.preview.people.len(), |k| k.len());
            let left_out: Vec<&str> = [(c.notes, "notes"), (c.sources, "sources"), (c.files, "photo files"), (c.links, "photo links"), (c.lds, "LDS ordinances"), (c.contact, "contact details"), (c.tasks, "research tasks"), (c.other, "other details")]
                .iter()
                .filter(|x| !x.0 && !json)
                .map(|x| x.1)
                .collect();
            let place = match c.place {
                0 => "added to your tree".to_string(),
                1 if empty_here => "made your tree".to_string(),
                1 => "will replace your tree".to_string(),
                _ => format!("go in a new tree called \"{}\"", pend.tree_name.trim()),
            };
            let verb = if c.place == 1 && !empty_here { "" } else if c.place == 2 { "will " } else { "will be " };
            ui.label(format!("{} {} {}{}.{}", people, if people == 1 { "person" } else { "people" }, verb, place, if left_out.is_empty() { String::new() } else { format!(" Left out: {}.", left_out.join(", ")) }));
            if !pend.error.is_empty() {
                ui.label(RichText::new(&pend.error).color(ui.visuals().error_fg_color));
            }
            ui.label(RichText::new(crate::i18n::tr("The file itself is not changed. A report of what came in follows.")).small().weak());
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                if ui.add_enabled(people > 0, egui::Button::new(RichText::new(crate::i18n::tr("Import")).strong())).clicked() {
                    go = true;
                }
                if ui.button(crate::i18n::tr("Cancel")).clicked() {
                    cancel = true;
                }
            });
        });
        if cancel {
            open = false;
        }
        if go {
            self.run_import();
            return;
        }
        if !open {
            self.x.import = None;
        }
    }

    /// Bring the file in as chosen.
    pub(crate) fn run_import(&mut self) {
        let c = self.x.import_choices.clone();
        let Some(pend) = self.x.import.as_mut() else { return };
        let name = sanitize_tree_name(pend.tree_name.trim());
        if c.place == 2 {
            if name.is_empty() {
                pend.error = "Type a name for the new tree.".to_string();
                return;
            }
            if base_dir().join("More trees").join(&name).exists() {
                pend.error = format!("There is already a tree called \"{}\". Choose another name.", name);
                return;
            }
        }
        let pend = self.x.import.take().unwrap();
        if !pend.src.rebuilt {
            self.settings.import = c.clone();
            save_settings(&self.settings);
        }
        let (mut db, mut rep) = parse_import(&pend.src, &c, false);
        // (found when the file was read, while the open tree's media folder was the one looked in)
        let kept_files = pend.files;
        if let Some(keep) = import_people(&db, &c, pend.root.filter(|r| db.people.contains_key(r))) {
            let n = db.people.len() - keep.len();
            db = keep_only(&db, &keep);
            rep.warnings.insert(0, if n == 1 { "1 person was left out, as chosen.".to_string() } else { format!("{} people were left out, as chosen.", n) });
            rep.people = db.people.len();
            rep.families = db.fams.len();
        }
        if c.place == 2 {
            let dir = base_dir().join("More trees").join(&name);
            if let Err(e) = std::fs::create_dir_all(&dir) {
                self.status = crate::i18n::trf("Could not make the new tree: {}", &["Could not make the new tree: ", ""], &[(io_msg(&e)).to_string()]);
                return;
            }
            // switching saves the open tree first; then photos are copied into the new tree's own folder
            self.switch_tree(&name);
            if self.settings.current_tree != name {
                return;
            }
        } else if c.place == 1 && !self.is_pristine_sample() && !self.db.people.is_empty() && !self.backup() {
            return;
        }
        if c.files && pend.src.json.is_none() {
            resolve_media(&mut db, pend.src.path.parent().unwrap_or(Path::new(".")), &mut rep);
        }
        if pend.src.rebuilt {
            crate::recordread::bring_files(&db, &kept_files, &mut rep);
            // beside the tree it came from, so the two can be told apart
            if c.place == 2 {
                db.title = crate::i18n::trf("{} (rebuilt)", &["", " (rebuilt)"], &[db.title.clone()]);
            }
            match crate::recordread::save_ged_beside(&pend.src.path, &db) {
                Ok(p) => rep.warnings.push(crate::i18n::trf("A GEDCOM file of the rebuilt tree was saved: {}", &["A GEDCOM file of the rebuilt tree was saved: ", ""], &[p.display().to_string()])),
                Err(e) => rep.warnings.push(crate::i18n::trf("A GEDCOM file of the rebuilt tree could not be saved beside the family record: {}", &["A GEDCOM file of the rebuilt tree could not be saved beside the family record: ", ""], &[e])),
            }
        }
        let file = rep.file.clone();
        self.report = Some(rep);
        self.report_open = crate::winframe::ask("report_open");
        match c.place {
            0 if !self.db.people.is_empty() && !self.db.sample => self.merge_incoming(db, file),
            _ => {
                let n = db.people.len();
                self.sel = db.home.filter(|h| db.people.contains_key(h)).or_else(|| db.people.keys().next().copied());
                // a tree brought in whole starts with its files sorted by person
                db.media_folders = true;
                db.media_asked = true;
                self.db = db;
                self.x.files_short = self.files_missing().len();
                self.back.clear();
                self.fwd.clear();
                self.dirty = true;
                self.status = if c.place == 2 { format!("Imported {} people into the new tree \"{}\".", n, name) } else { format!("Imported {} people.", n) };
                self.auto_log(&format!("Imported {} people from {}", n, file), "Gilded Roots", None, "");
            }
        }
        if c.tidy_places {
            self.x.places_open = crate::winframe::ask("places_open");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GED: &str = "0 HEAD\n1 SOUR PAF\n0 @I1@ INDI\n1 NAME Ann /Lee/\n1 BIRT\n2 DATE 1900\n2 SOUR @S1@\n1 NOTE Kind and funny\n2 CONT second line\n1 BAPL\n2 DATE 1910\n2 TEMP SLAKE\n1 ADDR 1 Main St\n1 _TODO Find census\n1 _ODD something\n1 OBJE\n2 FILE https://example.com/a.jpg\n2 FORM jpg\n1 FAMS @F1@\n0 @I2@ INDI\n1 NAME Bob /Lee/\n1 FAMS @F1@\n0 @I3@ INDI\n1 NAME Cal /Lee/\n1 BIRT\n2 DATE 1990\n1 FAMC @F1@\n0 @F1@ FAM\n1 HUSB @I2@\n1 WIFE @I1@\n1 CHIL @I3@\n0 @S1@ SOUR\n1 TITL Parish register\n0 @N1@ NOTE A shared note\n0 TRLR\n";

    fn src() -> ImportSource {
        ImportSource { path: PathBuf::from("/nowhere/test.ged"), text: Some(GED.to_string()), json: None, charset: "UTF-8".into(), program: String::new(), warnings: vec![], rebuilt: false, tmp: None }
    }

    #[test]
    fn everything_comes_in_by_default() {
        let (db, rep) = parse_import(&src(), &ImportChoices::default(), false);
        assert_eq!(rep.people, 3);
        let ann = db.people.values().find(|p| p.given == "Ann").unwrap();
        assert!(ann.notes.contains("Kind"), "notes {:?}", ann.notes);
        assert!(ann.events.iter().any(is_lds), "lds");
        assert_eq!(import_counts(&db, Path::new("/nowhere")).lds, 1);
        assert!(!ann.contact.is_empty(), "contact");
        assert!(!ann.todos.is_empty(), "todos");
        assert_eq!(ann.media.len(), 1, "media");
        assert!(!db.sources.is_empty());
    }

    #[test]
    fn unticked_details_are_left_out() {
        let c = ImportChoices { notes: false, sources: false, links: false, lds: false, contact: false, tasks: false, other: false, ..Default::default() };
        let (db, rep) = parse_import(&src(), &c, false);
        assert_eq!(rep.people, 3, "people still come in");
        let ann = db.people.values().find(|p| p.given == "Ann").unwrap();
        assert!(ann.notes.is_empty() && db.notes.is_empty(), "no notes");
        assert!(db.sources.is_empty() && ann.fx.get("BIRT").is_none_or(|e| e.cites.is_empty()), "no sources");
        assert!(!ann.events.iter().any(is_lds), "no LDS");
        assert!(ann.contact.is_empty() && ann.todos.is_empty() && ann.media.is_empty());
        assert!(ann.extra.is_empty(), "other details left out: {:?}", ann.extra.iter().map(|r| &r.text).collect::<Vec<_>>());
        assert_eq!(ann.bd, "1900", "facts stay");
        assert!(rep.lost.is_empty(), "what was left out on purpose is not reported as lost: {:?}", rep.lost);
        // the header is never touched (it names the program)
        assert!(filter_ged(GED, &c).starts_with("0 HEAD\n1 SOUR PAF\n"));
    }

    #[test]
    fn people_can_be_chosen() {
        let (db, _) = parse_import(&src(), &ImportChoices::default(), false);
        let cal = *db.people.iter().find(|(_, p)| p.given == "Cal").unwrap().0;
        let ann = *db.people.iter().find(|(_, p)| p.given == "Ann").unwrap().0;
        assert!(import_people(&db, &ImportChoices { who: 1, ..Default::default() }, Some(cal)).is_none(), "Cal and both parents: everyone");
        assert_eq!(import_people(&db, &ImportChoices { who: 1, ..Default::default() }, Some(ann)).unwrap().len(), 1, "Ann has no parents here");
        let desc = import_people(&db, &ImportChoices { who: 2, ..Default::default() }, Some(ann)).unwrap();
        assert_eq!(desc.len(), 2, "Ann and Cal");
        assert!(probably_living(&db.people[&cal]), "born 1990, no death: living");
        assert!(!probably_living(&db.people[&ann]), "born 1900: not living");
        let alive = import_people(&db, &ImportChoices { no_living: true, ..Default::default() }, None).unwrap();
        assert!(!alive.contains(&cal) && alive.contains(&ann));
        let mut db2 = db.clone();
        db2.people.get_mut(&cal).unwrap().living = true;
        let alive = import_people(&db2, &ImportChoices { no_living: true, ..Default::default() }, None).unwrap();
        assert!(!alive.contains(&cal) && alive.len() == 2);
        assert!(import_people(&db, &ImportChoices::default(), None).is_none(), "everyone: nothing to cut");
    }
}

#[cfg(test)]
#[test]
fn a_private_copy_hides_everyone_who_may_be_living_marked_or_not() {
    let year: i32 = today().get(..4).and_then(|y| y.parse().ok()).unwrap_or(2026);
    let mut db = Db::default();
    let who = |given: &str, bd: String, dd: &str, living: bool| Person { name: format!("{given} Test"), given: given.into(), surname: "Test".into(), bd, dd: dd.into(), living, ..Default::default() };
    db.people.insert(1, who("Young", format!("6 Nov {}", year - 50), "", false));
    db.people.insert(2, who("Old", (year - 150).to_string(), "", false));
    db.people.insert(3, who("Gone", (year - 50).to_string(), "deceased", false));
    db.people.insert(4, who("Marked", String::new(), "", true));
    db.fams.insert(1, Family { h: Some(1), w: Some(3), md: "5 May 1998".into(), ..Default::default() });
    let d = db.sanitized();
    let names: Vec<&str> = [1, 2, 3, 4].iter().map(|i| d.people[i].name.as_str()).collect();
    assert_eq!(names, ["Living", "Old Test", "Gone Test", "Living"]);
    assert!(d.people[&1].bd.is_empty() && d.fams[&1].md.is_empty(), "no dates of theirs either");
    let ged = to_ged(&d);
    assert!(!ged.contains("Young") && !ged.contains("Marked"));
}
