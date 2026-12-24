//! Photos, sound, documents and the Gallery.

use super::*;

/// The part of a picture to show in a frame of aspect `target` (width / height) without
/// stretching: the box `r` grown just enough, around its centre, to match.
pub(crate) fn crop_uv(r: [f32; 4], img_aspect: f32, target: f32) -> Rect {
    let [x, y, mut w, mut h] = r;
    let (cx, cy) = (x + w / 2.0, y + h / 2.0);
    let ia = if img_aspect > 0.0 { img_aspect } else { 1.0 };
    let cur = (w * ia) / h.max(1e-6);
    if cur > target {
        h = (w * ia / target).min(1.0);
    } else {
        w = (h * target / ia).min(1.0);
    }
    let x0 = (cx - w / 2.0).clamp(0.0, 1.0 - w);
    let y0 = (cy - h / 2.0).clamp(0.0, 1.0 - h);
    Rect::from_min_size(pos2(x0, y0), vec2(w, h))
}

/// Draw a picture (or the face part of it) filling `rect`, cropped rather than squashed.
pub(crate) fn put_photo(ui: &mut egui::Ui, rect: Rect, uri: &str, r: [f32; 4], rounding: f32) {
    let img = egui::Image::new(uri.to_string());
    let aspect = match img.load_for_size(ui.ctx(), rect.size()) {
        Ok(egui::load::TexturePoll::Ready { texture }) => texture.size.x / texture.size.y.max(1.0),
        _ => 1.0,
    };
    let uv = crop_uv(r, aspect, rect.width() / rect.height().max(1.0));
    ui.put(rect, egui::Image::new(uri.to_string()).uv(uv).maintain_aspect_ratio(false).fit_to_exact_size(rect.size()).rounding(rounding));
}

/// Draw the whole picture (or the whole of the part chosen for the portrait) as large as it goes
/// inside `frame`, nothing cut off. Returns where it was drawn.
pub(crate) fn put_whole_photo(ui: &mut egui::Ui, frame: Rect, uri: &str, r: [f32; 4], rounding: f32) -> Rect {
    let img = egui::Image::new(uri.to_string());
    let aspect = match img.load_for_size(ui.ctx(), frame.size()) {
        Ok(egui::load::TexturePoll::Ready { texture }) => texture.size.x / texture.size.y.max(1.0),
        _ => 1.0,
    };
    let at = Rect::from_center_size(frame.center(), size_inside(frame.size(), aspect * r[2] / r[3].max(1e-6)));
    let uv = Rect::from_min_size(pos2(r[0], r[1]), vec2(r[2], r[3]));
    ui.put(at, img.uv(uv).maintain_aspect_ratio(false).fit_to_exact_size(at.size()).rounding(rounding));
    at
}

/// The largest size of shape `aspect` (width / height) that fits in `room`.
fn size_inside(room: egui::Vec2, aspect: f32) -> egui::Vec2 {
    if room.x / room.y.max(1.0) > aspect { vec2(room.y * aspect, room.y) } else { vec2(room.x, room.x / aspect.max(1e-3)) }
}

#[cfg(test)]
#[test]
fn a_whole_picture_fits_its_frame() {
    assert_eq!(size_inside(vec2(112.0, 128.0), 0.5), vec2(64.0, 128.0));
    assert_eq!(size_inside(vec2(112.0, 128.0), 2.0), vec2(112.0, 56.0));
}

/// Which Gallery group a media item belongs to: 1 photo, 2 document or PDF, 3 recording, 4 story.
pub(crate) fn media_kind(m: &Media) -> u8 {
    let form = m.form.to_lowercase();
    if form == "story" || m.extra.iter().any(|r| r.text.contains("TYPE story")) {
        4
    } else if is_image(&m.file) || online_photo(m) {
        1
    } else if is_audio(&m.file) {
        3
    } else {
        2
    }
}

/// A story being written or read in the story window.
pub(crate) struct StoryEdit {
    pub(crate) who: u32,
    pub(crate) idx: Option<usize>,
    pub(crate) title: String,
    pub(crate) text: String,
}

/// A picture that lives on a website (Ancestry and others put links, not files, in their GEDCOM).
pub(crate) fn online_photo(m: &Media) -> bool {
    m.file.is_empty() && is_url(&m.path) && matches!(m.form.to_lowercase().as_str(), "jpg" | "jpeg" | "png" | "gif" | "bmp" | "tif" | "tiff" | "webp")
}

pub(crate) fn is_url(s: &str) -> bool {
    s.starts_with("http://") || s.starts_with("https://")
}

/// Take several photos, documents or recordings off the people they belong to, in one go.
/// The files are left in the media folder (and backups); a profile photo that was removed is
/// cleared so no box points at it. Returns how many were removed.
pub(crate) fn remove_media_items(db: &mut Db, sel: &HashSet<(u32, usize)>) -> usize {
    let mut by: HashMap<u32, Vec<usize>> = HashMap::new();
    for (who, i) in sel {
        by.entry(*who).or_default().push(*i);
    }
    let mut n = 0;
    for (who, mut idx) in by {
        let Some(p) = db.people.get_mut(&who) else { continue };
        idx.sort_unstable_by(|a, b| b.cmp(a));
        idx.dedup();
        for i in idx {
            if i == NOTE_ITEM {
                if !p.notes.trim().is_empty() {
                    p.notes.clear();
                    n += 1;
                }
            } else if i < p.media.len() {
                let m = p.media.remove(i);
                if !m.file.is_empty() && p.portrait == m.file {
                    p.portrait.clear();
                    p.face_portrait = None;
                    p.portrait_crop = None;
                }
                n += 1;
            }
        }
    }
    n
}

/// The round remove button in the corner of a card. True when it is clicked.
pub(crate) fn cross(ui: &egui::Ui, tile: Rect, id: egui::Id, hint: &str) -> bool {
    let c = pos2(tile.max.x - 15.0, tile.min.y + 15.0);
    let r = ui.interact(Rect::from_center_size(c, vec2(24.0, 24.0)), id, Sense::click()).on_hover_text(hint);
    crate::views::speak(&r, hint);
    ui.painter().circle_filled(c, 12.0, if r.hovered() { Color32::from_rgb(200, 60, 60) } else { Color32::from_black_alpha(170) });
    let st = Stroke::new(2.0_f32, Color32::WHITE);
    ui.painter().line_segment([c + vec2(-4.5, -4.5), c + vec2(4.5, 4.5)], st);
    ui.painter().line_segment([c + vec2(-4.5, 4.5), c + vec2(4.5, -4.5)], st);
    r.clicked()
}

/// The round button beside it that puts the card in an album.
fn plus(ui: &egui::Ui, tile: Rect, id: egui::Id, in_by: f32) -> bool {
    let c = pos2(tile.max.x - in_by, tile.min.y + 15.0);
    let r = ui.interact(Rect::from_center_size(c, vec2(24.0, 24.0)), id, Sense::click()).on_hover_text(crate::i18n::tr("Add to an album..."));
    crate::views::speak(&r, crate::i18n::tr("Add to an album..."));
    ui.painter().circle_filled(c, 12.0, if r.hovered() { Color32::from_rgb(60, 130, 70) } else { Color32::from_black_alpha(170) });
    let st = Stroke::new(2.0_f32, Color32::WHITE);
    ui.painter().line_segment([c - vec2(5.5, 0.0), c + vec2(5.5, 0.0)], st);
    ui.painter().line_segment([c - vec2(0.0, 5.5), c + vec2(0.0, 5.5)], st);
    r.clicked()
}

/// One card in Memories or the Gallery: (owner, media index or NOTE_ITEM, kind, title, owner name).
pub(crate) type MemItem = (u32, usize, u8, String, String);
/// What the list of cards depends on, besides the tree: (tree version, photos, kind, only the
/// selected person, selected person, filter).
pub(crate) type MemKey = (u64, bool, u8, bool, Option<u32>, String);

/// The key used for a person's note in the Memories selection (in place of a media index).
pub(crate) const NOTE_ITEM: usize = usize::MAX;

/// Every media file the tree still uses (photos, documents, recordings and profile pictures).
pub(crate) fn media_in_use(db: &Db) -> HashSet<String> {
    let mut used = HashSet::new();
    for p in db.people.values() {
        for m in &p.media {
            if !m.file.is_empty() {
                used.insert(m.file.clone());
            }
        }
        if !p.portrait.is_empty() {
            used.insert(p.portrait.clone());
        }
        if let Some(fp) = &p.face_portrait {
            if !fp.file.is_empty() {
                used.insert(fp.file.clone());
            }
        }
    }
    for f in db.fams.values() {
        used.extend(f.media.iter().filter(|m| !m.file.is_empty()).map(|m| m.file.clone()));
    }
    db.each_cite(&mut |_, _, c| used.extend(c.media.iter().filter(|m| !m.file.is_empty()).map(|m| m.file.clone())));
    used.extend(db.albums.iter().flat_map(|a| &a.items).filter(|m| !m.file.is_empty()).map(|m| m.file.clone()));
    for r in &db.research {
        if !r.file.is_empty() {
            used.insert(r.file.clone());
        }
        if let Some(e) = &r.email {
            used.extend(e.attachments.iter().map(|a| a.0.clone()));
        }
    }
    used
}

/// The files that removing `sel` would leave unused (so they could be taken out of the media folder).
pub(crate) fn files_freed_by(db: &Db, sel: &HashSet<(u32, usize)>) -> Vec<String> {
    let mut after = db.clone();
    remove_media_items(&mut after, sel);
    let still = media_in_use(&after);
    let mut out: Vec<String> = sel
        .iter()
        .filter_map(|(who, i)| db.people.get(who).and_then(|p| p.media.get(*i)))
        .map(|m| m.file.clone())
        .filter(|f| !f.is_empty() && !still.contains(f) && safe_media_path(f).map(|p| p.is_file()).unwrap_or(false))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// Move media files out of the media folder into "Removed files" in the data folder, rather than
/// deleting them, so nothing is lost by a slip. Returns how many were moved.
pub(crate) fn move_to_removed(files: &[String]) -> usize {
    let dir = data_dir().join("Removed files");
    if std::fs::create_dir_all(&dir).is_err() {
        return 0;
    }
    let mut n = 0;
    for f in files {
        let Some(src) = safe_media_path(f) else { continue };
        if !src.is_file() {
            continue;
        }
        let mut dst = dir.join(f);
        let mut k = 2;
        while dst.exists() {
            dst = dir.join(format!("{} ({})", f, k));
            k += 1;
        }
        if std::fs::rename(&src, &dst).is_ok() || (std::fs::copy(&src, &dst).is_ok() && std::fs::remove_file(&src).is_ok()) {
            n += 1;
            forget_media_file(&media_dir(), f);
        }
    }
    n
}

/// Take every link to a photo stored on a website (Ancestry and MyHeritage put these in their
/// GEDCOM files instead of the pictures) off everyone. Returns how many were removed.
pub(crate) fn remove_online_links(db: &mut Db) -> usize {
    let mut n = 0;
    for p in db.people.values_mut() {
        let before = p.media.len();
        p.media.retain(|m| !online_photo(m));
        n += before - p.media.len();
    }
    n
}

pub(crate) fn make_previews(src: &std::path::Path) -> Option<(String, String)> {
    use image::ImageDecoder;
    let reader = image::ImageReader::open(src).ok()?.with_guessed_format().ok()?;
    let mut decoder = reader.into_decoder().ok()?;
    let orient = decoder.orientation().ok();
    let mut img = image::DynamicImage::from_decoder(decoder).ok()?;
    if let Some(o) = orient {
        img.apply_orientation(o);
    }
    let dir = media_dir().join("previews");
    let _ = std::fs::create_dir_all(&dir);
    let id = stamp();
    let thumb = format!("{}-t.jpg", id);
    let mid = format!("{}-m.jpg", id);
    img.thumbnail(320, 320).to_rgb8().save(dir.join(&thumb)).ok()?;
    img.thumbnail(1600, 1600).to_rgb8().save(dir.join(&mid)).ok()?;
    Some((thumb, mid))
}

pub(crate) fn input_device_names() -> Vec<String> {
    cpal::default_host()
        .input_devices()
        .map(|d| d.filter_map(|x| x.name().ok()).collect())
        .unwrap_or_default()
}

pub(crate) fn try_device(dev: &cpal::Device, buf: &Arc<Mutex<Vec<i16>>>, peak: &Arc<AtomicU32>) -> Result<(cpal::Stream, u16, u32), String> {
    let cfg = match dev.default_input_config() {
        Ok(c) => c,
        Err(e1) => match dev.supported_input_configs() {
            Ok(mut it) => match it.next() {
                Some(r) => r.with_max_sample_rate(),
                None => return Err(e1.to_string()),
            },
            Err(e2) => return Err(format!("{} / {}", e1, e2)),
        },
    };
    let (sf, channels, rate) = (cfg.sample_format(), cfg.channels(), cfg.sample_rate().0);
    let config: cpal::StreamConfig = cfg.into();
    let b = buf.clone();
    let pk = peak.clone();
    let err_fn = |e: cpal::StreamError| eprintln!("audio error: {}", e);
    let stream = match sf {
        cpal::SampleFormat::F32 => dev.build_input_stream(
            &config,
            move |d: &[f32], _: &cpal::InputCallbackInfo| {
                let m = d.iter().fold(0f32, |a, x| a.max(x.abs()));
                pk.fetch_max((m * 32767.0) as u32, Ordering::Relaxed);
                if let Ok(mut v) = b.lock() {
                    v.extend(d.iter().map(|x| (x.clamp(-1.0, 1.0) * 32767.0) as i16));
                }
            },
            err_fn,
            None,
        ),
        cpal::SampleFormat::I16 => dev.build_input_stream(
            &config,
            move |d: &[i16], _: &cpal::InputCallbackInfo| {
                let m = d.iter().map(|x| x.unsigned_abs() as u32).max().unwrap_or(0);
                pk.fetch_max(m, Ordering::Relaxed);
                if let Ok(mut v) = b.lock() {
                    v.extend_from_slice(d);
                }
            },
            err_fn,
            None,
        ),
        cpal::SampleFormat::U16 => dev.build_input_stream(
            &config,
            move |d: &[u16], _: &cpal::InputCallbackInfo| {
                let m = d.iter().map(|x| (*x as i32 - 32768).unsigned_abs()).max().unwrap_or(0);
                pk.fetch_max(m, Ordering::Relaxed);
                if let Ok(mut v) = b.lock() {
                    v.extend(d.iter().map(|x| (*x as i32 - 32768) as i16));
                }
            },
            err_fn,
            None,
        ),
        _ => return Err("unsupported audio format".to_string()),
    }
    .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok((stream, channels, rate))
}

impl App {
    pub(crate) fn attach_files(&mut self, id: u32) {
        if let Some(paths) = rfd::FileDialog::new()
            .set_title(crate::i18n::tr("Add photos or documents"))
            .add_filter(crate::i18n::tr("Photos, PDFs, documents and recordings"), &["jpg", "jpeg", "png", "gif", "bmp", "webp", "heic", "heif", "tif", "tiff", "pdf", "doc", "docx", "pages", "rtf", "txt", "md", "odt", "xls", "xlsx", "ods", "csv", "numbers", "key", "htm", "html", "wav", "mp3", "m4a", "ogg", "opus", "flac", "aac", "aif", "aiff", "caf", "wma", "amr", "mp4", "mov"])
            .add_filter(crate::i18n::tr("All files"), &["*"])
            .pick_files()
        {
            self.attach_paths(id, paths);
        }
    }

    /// Copy these files in as someone's photos and documents.
    pub(crate) fn attach_paths(&mut self, id: u32, paths: Vec<PathBuf>) {
        let mut n = 0;
        let mut left = Vec::new();
        let first = self.db.people.get(&id).map(|p| p.media.len()).unwrap_or(0);
        let (paths, _) = crate::research::files_in(paths, is_media_name);
        for p in paths {
            let name = p.file_name().map(|x| x.to_string_lossy().to_string()).unwrap_or_default();
            match Some(&p).filter(|p| p.is_file()).and_then(|p| import_one(p, &name)) {
                Some((file, shown)) => {
                    if let Some(person) = self.db.people.get_mut(&id) {
                        let kind = crate::mediainfo::guess_kind(&file).to_string();
                        person.media.push(Media { file, name: shown, kind, ..Default::default() });
                        n += 1;
                    }
                }
                None => left.push(name),
            }
        }
        self.status = crate::i18n::trf("Added {} file(s).", &["Added ", " file(s)."], &[(n).to_string()]);
        if !left.is_empty() {
            self.status = format!("{} {}", self.status, crate::i18n::trf("These could not be kept: {}", &["These could not be kept: ", ""], &[left.join(", ")]));
        }
        self.dirty |= n > 0;
        // then a window to say what each one is, who is in it, when and where
        if n > 0 && self.settings.describe_new_media {
            self.x.media_info = Some(crate::mediainfo::MediaInfo::new(id, (first..first + n).collect()));
        }
    }

    pub(crate) fn ensure_previews(&mut self, id: u32) {
        let todo: Vec<(usize, String)> = match self.db.people.get(&id) {
            Some(p) => p.media.iter().enumerate().filter(|(_, m)| is_image(&m.file) && m.thumb.is_empty()).map(|(i, m)| (i, m.file.clone())).collect(),
            None => return,
        };
        if todo.is_empty() {
            return;
        }
        for (i, f) in todo {
            let r = make_previews(&mfile(&f));
            if let Some(m) = self.db.people.get_mut(&id).and_then(|p| p.media.get_mut(i)) {
                match r {
                    Some((t, mid)) => {
                        m.thumb = t;
                        m.mid = mid;
                    }
                    None => {
                        m.thumb = "-".to_string();
                    }
                }
            }
        }
        self.dirty = true;
    }

    /// Make previews for up to `max` photos (anywhere in the tree) that do not have one yet.
    /// Returns true if any were made (the screen should be drawn again).
    pub(crate) fn missing_previews(&mut self, max: usize) -> bool {
        let todo: Vec<(u32, usize, String)> = self
            .db
            .people
            .iter()
            .flat_map(|(id, p)| p.media.iter().enumerate().filter(|(_, m)| is_image(&m.file) && m.thumb.is_empty()).map(move |(i, m)| (*id, i, m.file.clone())))
            .take(max)
            .collect();
        if todo.is_empty() {
            return false;
        }
        for (id, i, f) in todo {
            let r = make_previews(&mfile(&f));
            if let Some(m) = self.db.people.get_mut(&id).and_then(|p| p.media.get_mut(i)) {
                match r {
                    Some((t, mid)) => {
                        m.thumb = t;
                        m.mid = mid;
                    }
                    None => m.thumb = "-".to_string(),
                }
            }
        }
        self.dirty = true;
        // ask for another frame either way, so the previews just made are drawn straight away
        true
    }

    pub(crate) fn viewer(&mut self, ctx: &egui::Context) {
        let Some((pid, idx)) = self.viewing else { return };
        let valid = self.db.people.get(&pid).map(|p| idx < p.media.len()).unwrap_or(false);
        if !valid {
            self.viewing = None;
            return;
        }
        let mut open = true;
        let mut nav: Option<usize> = None;
        let mut remove = false;
        let mut details = false;
        let mut slides = false;
        let mut portrait: Option<String> = None;
        let (mut tag_cancel, mut tag_pick, mut face_remove, mut face_portrait, mut face_go): (bool, Option<u32>, Option<usize>, Option<usize>, Option<usize>) = (false, None, None, None, None);
        let mut crop_pick: Option<[f32; 4]> = None;
        let tag_hits: Vec<(u32, String)> = if self.x.tag_box.is_some() {
            let q = self.x.tag_q.trim().to_lowercase();
            let words: Vec<&str> = q.split_whitespace().collect();
            let mut v: Vec<(u32, String)> = self
                .db
                .people
                .iter()
                .filter(|(_, p)| !words.is_empty() && words.iter().all(|w| p.name.to_lowercase().contains(w)))
                .map(|(i, _)| (*i, self.db.label(*i)))
                .take(8)
                .collect();
            if words.is_empty() {
                // the photo's owner and their close family are the likely ones
                let mut near = vec![pid];
                let (f, mo) = self.db.parents(pid);
                near.extend(f);
                near.extend(mo);
                near.extend(self.db.partners(pid));
                near.extend(self.db.children_of(pid));
                near.extend(self.db.siblings(pid));
                v = near.into_iter().filter(|i| self.db.people.contains_key(i)).take(12).map(|i| (i, self.db.label(i))).collect();
            }
            v
        } else {
            Vec::new()
        };
        let label_cache: HashMap<u32, String> = self.db.people.get(&pid).and_then(|p| p.media.get(idx)).map(|m| m.faces.iter().map(|f| (f.who, self.db.label(f.who))).collect()).unwrap_or_default();
        let lc = label_cache;
        crate::look::window_of("viewer", crate::look::wtitle(crate::i18n::tr("Photo"))).open(&mut open).default_size([720.0, 640.0]).show(ctx, |ui| {
            // the person can be gone (Undo, or deleted elsewhere) while their photo is open
            let Some(p) = self.db.people.get_mut(&pid) else { return };
            let imgs: Vec<usize> = p.media.iter().enumerate().filter(|(_, m)| is_image(&m.file)).map(|(i, _)| i).collect();
            let pos = imgs.iter().position(|&i| i == idx).unwrap_or(0);
            ui.horizontal(|ui| {
                if ui.add_enabled(pos > 0, egui::Button::new(crate::i18n::tr("< Previous"))).clicked() {
                    nav = Some(imgs[pos - 1]);
                }
                ui.label(crate::i18n::trf("{} of {}", &["", " of ", ""], &[(pos + 1).to_string(), (imgs.len()).to_string()]));
                if ui.add_enabled(pos + 1 < imgs.len(), egui::Button::new(crate::i18n::tr("Next >"))).clicked() {
                    nav = Some(imgs[pos + 1]);
                }
            });
            let full = mfile(&p.media[idx].file);
            let m = &mut p.media[idx];
            let uri = if m.mid.is_empty() || m.mid == "-" {
                img_uri(&full)
            } else {
                img_uri(&mprev(&m.mid))
            };
            let file_name = m.file.clone();
            let sense = if self.x.tag_mode || self.x.crop_mode { Sense::click_and_drag() } else { Sense::hover() };
            let resp = ui.add(egui::Image::new(uri).max_size(vec2(ui.available_width(), 480.0)).sense(sense));
            let ir = resp.rect;
            let to_img = |p: egui::Pos2| pos2(((p.x - ir.min.x) / ir.width()).clamp(0.0, 1.0), ((p.y - ir.min.y) / ir.height()).clamp(0.0, 1.0));
            let to_scr = |r: [f32; 4]| Rect::from_min_size(pos2(ir.min.x + r[0] * ir.width(), ir.min.y + r[1] * ir.height()), vec2(r[2] * ir.width(), r[3] * ir.height()));
            // drawing a new box
            if self.x.tag_mode || self.x.crop_mode {
                if resp.drag_started() {
                    if let Some(p) = resp.interact_pointer_pos() {
                        self.x.tag_drag = Some((p, p));
                        self.x.tag_box = None;
                    }
                }
                if resp.dragged() {
                    if let (Some(p), Some((a, _))) = (resp.interact_pointer_pos(), self.x.tag_drag) {
                        self.x.tag_drag = Some((a, p));
                    }
                }
                if resp.drag_stopped() {
                    if let Some((a, b)) = self.x.tag_drag.take() {
                        let (a, b) = (to_img(a), to_img(b));
                        let r = [a.x.min(b.x), a.y.min(b.y), (a.x - b.x).abs(), (a.y - b.y).abs()];
                        if r[2] > 0.015 && r[3] > 0.015 {
                            self.x.tag_box = Some(r);
                            self.x.tag_q.clear();
                        }
                    }
                }
            }
            let accent = ui.visuals().hyperlink_color;
            let names: Vec<(usize, Rect, String)> = m.faces.iter().enumerate().map(|(k, f)| (k, to_scr(f.r), lc.get(&f.who).cloned().unwrap_or_else(|| "(someone removed from the tree)".into()))).collect();
            let painter = ui.painter_at(ir);
            for (_, r, name) in &names {
                if r.width() < 1.0 || r.height() < 1.0 {
                    continue; // in the picture, but not marked on it
                }
                painter.rect_stroke(*r, 2.0_f32, Stroke::new(2.0_f32, Color32::WHITE));
                painter.rect_stroke(r.expand(1.0), 2.0_f32, Stroke::new(1.0_f32, Color32::BLACK));
                let g = painter.layout_no_wrap(name.clone(), FontId::proportional(13.0), Color32::WHITE);
                let lr = Rect::from_min_size(pos2(r.min.x, r.max.y + 2.0), g.size() + vec2(8.0, 4.0));
                painter.rect_filled(lr, 3.0_f32, Color32::from_black_alpha(170));
                painter.galley(lr.min + vec2(4.0, 2.0), g, Color32::WHITE);
            }
            if let Some((a, b)) = self.x.tag_drag {
                painter.rect_stroke(Rect::from_two_pos(a, b), 0.0_f32, Stroke::new(2.0_f32, accent));
            }
            if let Some(r) = self.x.tag_box {
                painter.rect_stroke(to_scr(r), 2.0_f32, Stroke::new(2.5_f32, accent));
            }
            ui.add(egui::TextEdit::singleline(&mut m.caption).hint_text(crate::i18n::tr("Caption")).desired_width(f32::INFINITY));
            {
                let mut bits: Vec<String> = Vec::new();
                for v in [&m.date, &m.place] {
                    if !v.trim().is_empty() {
                        bits.push(v.trim().to_string());
                    }
                }
                let unmarked: Vec<String> = m.faces.iter().filter(|f| f.r[2] <= 0.0 || f.r[3] <= 0.0).map(|f| lc.get(&f.who).cloned().unwrap_or_default()).filter(|s| !s.is_empty()).collect();
                if !unmarked.is_empty() {
                    bits.push(crate::i18n::trf("With {}", &["With ", ""], &[unmarked.join(", ")]));
                }
                if !bits.is_empty() {
                    ui.label(RichText::new(bits.join("  ·  ")).weak());
                }
                if !m.about.trim().is_empty() {
                    ui.label(m.about.trim());
                }
            }
            ui.horizontal(|ui| {
                if ui.button(crate::i18n::tr("Details...")).on_hover_text(crate::i18n::tr("What it is, who is in it, what it is about, when and where")).clicked() {
                    details = true;
                }
                if ui.button(crate::i18n::tr("Open full size")).clicked() {
                    crate::docview::open(&m.file, if m.caption.is_empty() { &m.name } else { &m.caption }, "");
                }
                if ui.button(crate::i18n::tr("Use as profile photo")).clicked() {
                    portrait = Some(file_name.clone());
                }
                if ui.selectable_label(self.x.crop_mode, crate::i18n::tr("Crop for profile photo")).on_hover_text(crate::i18n::tr("Drag a box around the part of the picture to show as the profile photo")).clicked() {
                    self.x.crop_mode = !self.x.crop_mode;
                    self.x.tag_mode = false;
                    self.x.tag_box = None;
                    self.x.tag_drag = None;
                }
                let lbl = if self.x.tag_mode { "Stop tagging faces" } else { "Tag faces" };
                if ui.selectable_label(self.x.tag_mode, crate::i18n::trv(lbl)).on_hover_text(crate::i18n::tr("Drag a box around someone's face, then choose who it is")).clicked() {
                    self.x.tag_mode = !self.x.tag_mode;
                    self.x.crop_mode = false;
                    self.x.tag_box = None;
                    self.x.tag_drag = None;
                }
                if ui.button(crate::i18n::tr("Slideshow")).on_hover_text(crate::i18n::tr("Shows this person's photos one at a time over the whole window")).clicked() {
                    slides = true;
                }
                if ui.button(crate::i18n::tr("Remove photo")).clicked() {
                    remove = true;
                }
            });
            if self.x.tag_mode && self.x.tag_box.is_none() {
                ui.label(RichText::new(crate::i18n::tr("Drag a box around a face on the picture.")).italics().weak());
            }
            if self.x.crop_mode {
                if self.x.tag_box.is_none() {
                    ui.label(RichText::new(crate::i18n::tr("Drag a box around the part to show as the profile photo.")).italics().weak());
                } else {
                    ui.horizontal(|ui| {
                        if ui.button(RichText::new(crate::i18n::tr("Use this part as the profile photo")).strong()).clicked() {
                            crop_pick = self.x.tag_box;
                        }
                        if ui.button(crate::i18n::tr("Cancel")).clicked() {
                            tag_cancel = true;
                        }
                    });
                }
            }
            if self.x.tag_mode && self.x.tag_box.is_some() {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(crate::i18n::tr("Who is this?")).strong());
                        ui.add(egui::TextEdit::singleline(&mut self.x.tag_q).hint_text(crate::i18n::tr("Type a name")).desired_width(220.0)).request_focus();
                        if ui.button(crate::i18n::tr("Cancel")).clicked() {
                            tag_cancel = true;
                        }
                    });
                    for (who, label) in &tag_hits {
                        if ui.button(label.as_str()).clicked() {
                            tag_pick = Some(*who);
                        }
                    }
                });
            }
            if !names.is_empty() {
                ui.add_space(4.0);
                ui.label(RichText::new(crate::i18n::tr("Tagged in this photo")).strong());
                for (k, _, name) in &names {
                    ui.horizontal(|ui| {
                        ui.label(name.as_str());
                        if ui.small_button(crate::i18n::tr("Go to")).clicked() {
                            face_go = Some(*k);
                        }
                        if ui.small_button(crate::i18n::tr("Use as their profile picture")).clicked() {
                            face_portrait = Some(*k);
                        }
                        if ui.small_button(crate::i18n::tr("Remove tag")).clicked() {
                            face_remove = Some(*k);
                        }
                    });
                }
            }
        });
        if tag_cancel {
            self.x.tag_box = None;
        }
        if let Some(r) = crop_pick {
            let file = self.db.people.get(&pid).and_then(|p| p.media.get(idx)).map(|m| m.file.clone());
            if let (Some(f), Some(p)) = (file, self.db.people.get_mut(&pid)) {
                p.portrait = f;
                p.portrait_crop = Some(r);
                p.face_portrait = None;
            }
            self.x.tag_box = None;
            self.x.crop_mode = false;
            self.dirty = true;
            self.status = crate::i18n::tr("Profile photo cropped.").to_string();
        }
        if let (Some(who), Some(r)) = (tag_pick, self.x.tag_box) {
            if let Some(m) = self.db.people.get_mut(&pid).and_then(|p| p.media.get_mut(idx)) {
                m.faces.push(Face { who, r });
            }
            self.x.tag_box = None;
            self.dirty = true;
            self.status = crate::i18n::trf("Tagged {}. The photo now shows on their page too.", &["Tagged ", ". The photo now shows on their page too."], &[(self.db.label(who)).to_string()]);
        }
        if let Some(k) = face_remove {
            if let Some(m) = self.db.people.get_mut(&pid).and_then(|p| p.media.get_mut(idx)) {
                if k < m.faces.len() {
                    m.faces.remove(k);
                }
            }
            self.dirty = true;
        }
        if let Some(k) = face_portrait {
            let info = self.db.people.get(&pid).and_then(|p| p.media.get(idx)).and_then(|m| m.faces.get(k).map(|f| (f.who, m.file.clone(), f.r)));
            if let Some((who, file, r)) = info {
                if let Some(q) = self.db.people.get_mut(&who) {
                    q.face_portrait = Some(FacePortrait { owner: pid, file, r });
                    q.portrait_crop = None;
                }
                self.dirty = true;
                self.status = crate::i18n::trf("Profile picture set for {}.", &["Profile picture set for ", "."], &[(self.db.label(who)).to_string()]);
            }
        }
        if let Some(k) = face_go {
            if let Some(w) = self.db.people.get(&pid).and_then(|p| p.media.get(idx)).and_then(|m| m.faces.get(k)).map(|f| f.who) {
                self.viewing = None;
                self.goto(w);
                self.view = View::Person;
                return;
            }
        }
        if !open {
            self.viewing = None;
        }
        if let Some(n) = nav {
            self.viewing = crate::winframe::some("viewer", (pid, n));
        }
        if let Some(f) = portrait {
            if let Some(p) = self.db.people.get_mut(&pid) {
                p.portrait = f;
                p.face_portrait = None;
                p.portrait_crop = None;
            }
            self.dirty = true;
            self.status = crate::i18n::tr("Profile photo set. It now shows in the pedigree boxes.").to_string();
        }
        if details {
            self.x.media_info = Some(crate::mediainfo::MediaInfo::new(pid, vec![idx]));
        }
        if slides {
            let media = self.db.people.get(&pid).map(|p| p.media.clone()).unwrap_or_default();
            let cur = media.get(idx).map(|m| m.file.clone()).unwrap_or_default();
            let list = crate::slideshow::slides_from(&media);
            let start = list.iter().position(|s| s.0 == cur).unwrap_or(0);
            self.viewing = None;
            self.start_slideshow(list, start);
        }
        if remove {
            if let Some(p) = self.db.people.get_mut(&pid) {
                if idx < p.media.len() {
                    p.media.remove(idx);
                }
            }
            self.viewing = None;
            self.dirty = true;
        }
    }

    pub(crate) fn start_recording(&mut self, person: u32) {
        let host = cpal::default_host();
        let mut cands: Vec<cpal::Device> = Vec::new();
        if !self.settings.mic.is_empty() {
            if let Ok(ds) = host.input_devices() {
                for d in ds {
                    if d.name().map(|n| n == self.settings.mic).unwrap_or(false) {
                        cands.push(d);
                    }
                }
            }
        }
        if let Some(d) = host.default_input_device() {
            cands.push(d);
        }
        if let Ok(ds) = host.input_devices() {
            for d in ds {
                cands.push(d);
            }
        }
        if cands.is_empty() {
            self.status = crate::i18n::tr("No microphone found. Check System Settings > Sound > Input, and that Gilded Roots is allowed under Privacy & Security > Microphone.").to_string();
            return;
        }
        let buf = Arc::new(Mutex::new(Vec::<i16>::new()));
        let peak = Arc::new(AtomicU32::new(0));
        let mut last = String::new();
        for dev in cands {
            let name = dev.name().unwrap_or_else(|_| "a microphone".to_string());
            match try_device(&dev, &buf, &peak) {
                Ok((stream, channels, rate)) => {
                    self.rec = Some(Recorder { _stream: stream, buf, channels, rate, started: std::time::Instant::now(), person, peak });
                    self.status = crate::i18n::trf("Recording from {}. Watch the level bar: if it stays empty when you talk, pick a different microphone.", &["Recording from ", ". Watch the level bar: if it stays empty when you talk, pick a different microphone."], std::slice::from_ref(&(name)));
                    return;
                }
                Err(e) => last = format!("{}: {}", name, e),
            }
        }
        self.status = crate::i18n::trf("Could not start any microphone (last error - {}). Check System Settings > Sound > Input for a working microphone, close other apps that use it, and check Privacy & Security > Microphone.", &["Could not start any microphone (last error - ", "). Check System Settings > Sound > Input for a working microphone, close other apps that use it, and check Privacy & Security > Microphone."], &[(last).to_string()]);
    }

    pub(crate) fn stop_recording(&mut self) {
        let Some(r) = self.rec.take() else { return };
        let Recorder { _stream, buf, channels, rate, person, .. } = r;
        drop(_stream);
        let samples = buf.lock().map(|v| v.clone()).unwrap_or_default();
        if samples.is_empty() {
            self.status = crate::i18n::tr("Nothing was recorded. Check your microphone settings.").to_string();
            return;
        }
        let top = samples.iter().map(|x| x.unsigned_abs()).max().unwrap_or(0);
        if top < 8 {
            self.status = crate::i18n::tr("The recording was completely silent, so it was not saved. On a Mac, open System Settings > Privacy & Security > Microphone and switch on Gilded Roots, then try again.").to_string();
            return;
        }
        let file = format!("{}-story.wav", stamp());
        let spec = hound::WavSpec { channels, sample_rate: rate, bits_per_sample: 16, sample_format: hound::SampleFormat::Int };
        let path = media_dir().join(&file);
        let ok = (|| -> Result<(), hound::Error> {
            let mut w = hound::WavWriter::create(&path, spec)?;
            for x in &samples {
                w.write_sample(*x)?;
            }
            w.finalize()
        })();
        match ok {
            Ok(_) => {
                if let Some(p) = self.db.people.get_mut(&person) {
                    p.media.push(Media { file, name: "Recorded story.wav".to_string(), caption: "Recorded story".to_string(), ..Default::default() });
                }
                self.status = crate::i18n::tr("Story saved. You'll find it under Photos, documents and stories.").to_string();
                self.dirty = true;
            }
            Err(e) => self.status = crate::i18n::trf("Could not save the recording: {}", &["Could not save the recording: ", ""], &[(e).to_string()]),
        }
    }
}

impl App {
    /// Where a person's profile picture comes from: the picture's address and the part of it
    /// to show (the whole picture, or a tagged face).
    pub(crate) fn portrait_src(&self, p: &Person) -> Option<(String, [f32; 4])> {
        if let Some(fp) = &p.face_portrait {
            if let Some(m) = self.db.people.get(&fp.owner).and_then(|o| o.media.iter().find(|m| m.file == fp.file)) {
                // a face is a small part of the picture, so use the larger preview
                for f in [&m.mid, &m.thumb] {
                    if !f.is_empty() && f != "-" {
                        let t = mprev(f);
                        if t.is_file() {
                            return Some((img_uri(&t), fp.r));
                        }
                    }
                }
                let full = mfile(&m.file);
                if full.is_file() {
                    return Some((img_uri(&full), fp.r));
                }
            }
        }
        if p.portrait.is_empty() {
            return None;
        }
        let m = p.media.iter().find(|m| m.file == p.portrait)?;
        let crop = p.portrait_crop.unwrap_or([0.0, 0.0, 1.0, 1.0]);
        // a cropped photo needs the larger preview to stay sharp
        let order = if p.portrait_crop.is_some() { [&m.mid, &m.thumb] } else { [&m.thumb, &m.mid] };
        for f in order {
            if !f.is_empty() && f != "-" {
                let t = mprev(f);
                if t.is_file() {
                    return Some((img_uri(&t), crop));
                }
            }
        }
        // no small copy yet (or it was lost): use the photo itself
        let full = mfile(&m.file);
        if full.is_file() && is_image(&m.file) {
            Some((img_uri(&full), crop))
        } else {
            None
        }
    }

    /// Photos in other people's albums where this person is tagged: (owner, index, face box).
    pub(crate) fn tagged_in(&self, id: u32) -> Vec<(u32, usize, [f32; 4])> {
        let mut v = Vec::new();
        for (oid, o) in &self.db.people {
            for (i, m) in o.media.iter().enumerate() {
                for f in &m.faces {
                    if f.who == id && *oid != id {
                        v.push((*oid, i, f.r));
                    }
                }
            }
        }
        v
    }
}

impl App {
    /// The Gallery: every photo, document, PDF, recording, story and note in the tree, with
    /// filters by kind and an Add menu.
    /// The old Gallery tab: now the Memories tab showing photos.
    pub(crate) fn gallery_view(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        self.view = View::Memories;
        self.settings.mem_kind = 1;
        save_settings(&self.settings);
        self.media_hub(ui, act);
    }

    pub(crate) fn memories_view(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        self.media_hub(ui, act);
    }

    /// The Memories tab: everything kept in the tree (photos, documents, stories, recordings and
    /// notes), with a filter, optionally grouped under each person, plus files in the media
    /// folder that nobody uses yet.
    pub(crate) fn media_hub(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let sel_name = self.sel.map(|s| self.db.label(s)).unwrap_or_default();
        let kind = self.settings.mem_kind;
        // how many of each kind, for the filter buttons (kept until the tree changes)
        if self.x.mem_counts.0 != self.x.data_ver || self.x.mem_counts.0 == 0 {
            let mut c = [0usize; 7];
            for p in self.db.people.values() {
                for m in &p.media {
                    c[media_kind(m) as usize] += 1;
                }
                if !p.notes.trim().is_empty() {
                    c[5] += 1;
                }
            }
            c[0] = c[1] + c[2] + c[3] + c[4] + c[5];
            self.x.mem_counts = (self.x.data_ver.max(1), c);
        }
        let counts = self.x.mem_counts.1;
        ui.horizontal_wrapped(|ui| {
            ui.heading(crate::i18n::tr("Memories"));
            ui.add_space(8.0);
            // (an album has a button of its own, so this one is not taken for it)
            if kind != crate::memories::ALBUMS {
                ui.add_enabled_ui(self.sel.is_some(), |ui| {
                    ui.menu_button(RichText::new(crate::i18n::tr("+ Add")).strong(), |ui| {
                        ui.label(RichText::new(crate::i18n::trf("For {}", &["For ", ""], std::slice::from_ref(&(sel_name)))).small().weak());
                        if ui.button(crate::i18n::tr("Photos, documents or recordings...")).clicked() {
                            *act = Some(Action::AttachFiles);
                            ui.close_menu();
                        }
                        if ui.button(crate::i18n::tr("Write a story...")).clicked() {
                            if let Some(s) = self.sel {
                                self.x.story = crate::winframe::some("story", StoryEdit { who: s, idx: None, title: String::new(), text: String::new() });
                            }
                            ui.close_menu();
                        }
                        if ui.button(crate::i18n::tr("Record a spoken story")).clicked() {
                            *act = Some(Action::StartRec);
                            self.view = View::Person;
                            self.settings.person_tab = "media".to_string();
                            ui.close_menu();
                        }
                        if ui.button(crate::i18n::tr("Write a note...")).clicked() {
                            self.view = View::Person;
                            self.settings.person_tab = "notes".to_string();
                            *act = Some(Action::EditStart);
                            ui.close_menu();
                        }
                    });
                })
                .response
                .on_disabled_hover_text(crate::i18n::tr("Select a person first"));
            }
            ui.separator();
            for (k, l) in TAB_KINDS {
                let label = if k == crate::memories::ALBUMS { format!("{} ({})", crate::i18n::trv(l), self.db.albums.len()) } else if k == 6 { l.to_string() } else { format!("{} ({})", l, counts[k as usize]) };
                if ui.selectable_label(kind == k, label).clicked() {
                    self.settings.mem_kind = k;
                    self.x.album = None;
                    self.x.gal_pick = false;
                    self.x.gal_sel.clear();
                    save_settings(&self.settings);
                }
            }
        });
        if kind == crate::memories::ALBUMS {
            self.albums_view(ui, act);
            return;
        }
        if kind == 6 {
            self.unlinked_view(ui, act);
            return;
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.gal_only, crate::i18n::tr("Only the selected person"));
            ui.add(egui::TextEdit::singleline(&mut self.gal_find).hint_text(crate::i18n::tr("Filter by name or caption")).desired_width(220.0));
            ui.separator();
            if !self.x.gal_pick
                && ui.button(crate::i18n::tr("Select...")).on_hover_text(crate::i18n::tr("Click several items to tick them, then remove them in one go")).clicked() {
                    self.x.gal_pick = true;
                    self.x.gal_sel.clear();
                }
            ui.separator();
            if ui.checkbox(&mut self.settings.mem_group, crate::i18n::tr("Group by person")).on_hover_text(crate::i18n::tr("Under each person's name, the home person's family first; untick for one even grid")).changed() {
                save_settings(&self.settings);
            }
            ui.label(crate::i18n::tr("Size:"));
            for (k, l) in [(0u8, crate::i18n::tr("Small")), (1, crate::i18n::tr("Medium")), (2, crate::i18n::tr("Large"))] {
                if ui.selectable_label(self.settings.mem_tile == k, l).clicked() {
                    self.settings.mem_tile = k;
                    save_settings(&self.settings);
                }
            }
            let online = self.db.people.values().map(|p| p.media.iter().filter(|m| online_photo(m)).count()).sum::<usize>();
            if online > 0 && ui.button(crate::i18n::trf("Remove online links ({})...", &["Remove online links (", ")..."], &[(online).to_string()])).on_hover_text(crate::i18n::tr("Take off every link to a photo stored on a website (Ancestry, MyHeritage...). Nothing on your computer is deleted.")).clicked() {
                self.x.gal_online_confirm = true;
            }
        });
        let q = self.gal_find.trim().to_lowercase();
        let key: MemKey = (self.x.data_ver, false, kind, self.gal_only, self.sel, q.clone());
        let items = match &self.x.mem_cache {
            Some((k, items)) if *k == key => items.clone(),
            _ => {
                // the home person's line first: their own memories, then their parents',
                // grandparents' and so on back; then everyone else by name
                let mut rank: HashMap<u32, usize> = HashMap::new();
                if let Some(root) = self.db.home.or(self.sel).filter(|r| self.db.people.contains_key(r)) {
                    for (slot, who) in crate::charts::ahnen(&self.db, root, 14).into_iter().enumerate() {
                        if let Some(w) = who {
                            rank.entry(w).or_insert(slot);
                        }
                    }
                }
                self.x.mem_rank = std::sync::Arc::new(rank);
                let items = std::sync::Arc::new(self.memory_items(kind, &q));
                self.x.mem_cache = Some((key, items.clone()));
                items
            }
        };
        // under each person's name (the home person's family first), or one even grid
        let group = self.settings.mem_group;
        self.memory_cards(ui, act, &items, group);
    }

    /// Files in the media folder that are not on anyone yet, to add to the selected person.
    fn unlinked_view(&mut self, ui: &mut egui::Ui, _act: &mut Option<Action>) {
        // reading the folder takes a moment with thousands of files: done when the tree changes
        // or Refresh is pressed
        if self.x.unlinked.as_ref().is_none_or(|u| u.0 != self.x.data_ver) {
            self.x.unlinked = Some((self.x.data_ver, std::sync::Arc::new(unlinked_files(&self.db))));
        }
        let files = self.x.unlinked.as_ref().map(|u| u.1.clone()).unwrap_or_default();
        ui.horizontal(|ui| {
            ui.label(RichText::new(crate::i18n::trf("{} file(s) in the media folder that no one in the tree uses.", &["", " file(s) in the media folder that no one in the tree uses."], &[(files.len()).to_string()])).weak());
            if ui.button(crate::i18n::tr("Refresh")).clicked() {
                self.x.unlinked = None;
                forget_media_index();
            }
            if ui.button(crate::i18n::tr("Open media folder")).clicked() {
                open_path(&media_dir());
            }
        });
        let who = self.sel.filter(|s| self.db.people.contains_key(s));
        ui.label(RichText::new(match who {
            Some(s) => format!("Add a file to {} with its Add button, or select someone else first.", self.db.label(s)),
            None => "Select a person (Search > Find, or another tab) to add these files to them.".to_string(),
        }).small().weak());
        ui.separator();
        if files.is_empty() {
            ui.label(crate::i18n::tr("Every file in the media folder is linked to someone."));
            return;
        }
        let mut add: Option<String> = None;
        let mut remove: Option<String> = None;
        let h = ui.spacing().interact_size.y + ui.spacing().item_spacing.y;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_rows(ui, h, files.len(), |ui, range| {
            for (name, size) in &files[range] {
                ui.horizontal(|ui| {
                    let k = media_kind(&Media { file: name.clone(), ..Default::default() });
                    let badge = match k {
                        1 => "Photo",
                        3 => "Recording",
                        _ if is_pdf(name) => "PDF",
                        _ => "Document",
                    };
                    fixed_label(ui, 70.0, RichText::new(crate::i18n::trv(badge)).small().color(ui.visuals().hyperlink_color));
                    let (r, _) = ui.allocate_exact_size(vec2(22.0, ui.spacing().interact_size.y), Sense::hover());
                    crate::docview::thumb(ui, r, name);
                    fixed_label(ui, 360.0, name.as_str());
                    fixed_label(ui, 70.0, RichText::new(size_words(*size)).small().weak());
                    if ui.small_button(crate::i18n::tr("Open")).clicked() {
                        open_media(name);
                    }
                    if ui.add_enabled(who.is_some(), egui::Button::new(crate::i18n::tr("Add")).small()).on_hover_text(crate::i18n::tr("Put this file on the selected person")).clicked() {
                        add = Some(name.clone());
                    }
                    if ui.small_button(crate::i18n::tr("Move to Removed files")).on_hover_text(crate::i18n::tr("Moved to the Removed files folder in your Gilded Roots folder, not deleted")).clicked() {
                        remove = Some(name.clone());
                    }
                });
            }
        });
        if let (Some(f), Some(s)) = (add, who) {
            if let Some(p) = self.db.people.get_mut(&s) {
                let shown = f.split_once('-').filter(|(a, _)| a.chars().all(|c| c.is_ascii_digit())).map(|(_, b)| b.to_string()).unwrap_or_else(|| f.clone());
                p.media.push(Media { file: f.clone(), name: shown, ..Default::default() });
                self.dirty = true;
                self.status = crate::i18n::trf("Added {} to {}.", &["Added ", " to ", "."], &[(f).to_string(), (self.db.label(s)).to_string()]);
                self.x.unlinked = None;
            }
        }
        if let Some(f) = remove {
            let n = move_to_removed(std::slice::from_ref(&f));
            self.status = if n == 1 { format!("Moved {} to the Removed files folder.", f) } else { format!("Could not move {}.", f) };
            self.x.unlinked = None;
        }
    }

    /// One person's memories as cards: their own, then photos of other people they are tagged in.
    pub(crate) fn person_memory_items(&self, id: u32, want: u8) -> Vec<MemItem> {
        let mut items: Vec<MemItem> = Vec::new();
        for (oid, p) in &self.db.people {
            for (i, m) in p.media.iter().enumerate() {
                if *oid != id && !m.faces.iter().any(|f| f.who == id) {
                    continue;
                }
                let kind = media_kind(m);
                if want != 0 && want != kind {
                    continue;
                }
                let title = if !m.caption.is_empty() { m.caption.clone() } else if !m.name.is_empty() { m.name.clone() } else { m.path.rsplit('/').next().unwrap_or("").to_string() };
                items.push((*oid, i, kind, title, styled_name(p)));
            }
        }
        items.sort_by(|a, b| (a.0 != id).cmp(&(b.0 != id)).then(a.4.cmp(&b.4)).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)));
        items
    }

    /// Every card to show, in order of the owner's name.
    fn memory_items(&self, want: u8, q: &str) -> Vec<MemItem> {
        let mut items: Vec<MemItem> = Vec::new();
        for (id, p) in &self.db.people {
            for (i, m) in p.media.iter().enumerate() {
                if self.gal_only && self.sel != Some(*id) && !m.faces.iter().any(|f| Some(f.who) == self.sel) {
                    continue;
                }
                let kind = media_kind(m);
                if want != 0 && want != kind {
                    continue;
                }
                let title = if !m.caption.is_empty() { m.caption.clone() } else if !m.name.is_empty() { m.name.clone() } else { m.path.rsplit('/').next().unwrap_or("").to_string() };
                if !q.is_empty() && !p.name.to_lowercase().contains(q) && !title.to_lowercase().contains(q) {
                    continue;
                }
                items.push((*id, i, kind, title, styled_name(p)));
            }
            if (want == 0 || want == 5) && !p.notes.trim().is_empty() && (!self.gal_only || self.sel == Some(*id)) {
                let first: String = p.notes.trim().chars().take(140).collect();
                if q.is_empty() || p.name.to_lowercase().contains(q) || p.notes.to_lowercase().contains(q) {
                    items.push((*id, NOTE_ITEM, 5, first, styled_name(p)));
                }
            }
        }
        let rank = self.x.mem_rank.clone();
        let r = |id: &u32| rank.get(id).copied().unwrap_or(usize::MAX);
        items.sort_by(|a, b| r(&a.0).cmp(&r(&b.0)).then(a.4.cmp(&b.4)).then(a.0.cmp(&b.0)).then(a.2.cmp(&b.2)).then(a.1.cmp(&b.1)));
        items
    }

    /// Where someone stands in the home person's line, for the Memories tab's headings.
    fn line_word(&self, id: u32) -> Option<String> {
        let slot = *self.x.mem_rank.get(&id)?;
        let tr = crate::i18n::tr;
        let gen = (usize::BITS - 1 - slot.leading_zeros()) as usize;
        let male = slot % 2 == 0;
        Some(match gen {
            0 => tr("Home person").to_string(),
            1 => (if male { tr("Father") } else { tr("Mother") }).to_string(),
            2 => (if male { tr("Grandfather") } else { tr("Grandmother") }).to_string(),
            3 => (if male { tr("Great-grandfather") } else { tr("Great-grandmother") }).to_string(),
            g => crate::i18n::trf("Ancestor, {} generations back", &["Ancestor, ", " generations back"], &[g.to_string()]),
        })
    }

    pub(crate) fn memory_cards(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, items: &[MemItem], group: bool) {
        ui.separator();
        if items.is_empty() {
            ui.label(crate::i18n::tr("Nothing here yet. Select a person and use + Add."));
            return;
        }
        if self.x.gal_pick {
            // only keep ticks for items still listed
            // (and not for what is kept elsewhere: it is removed there)
            let shown: HashSet<(u32, usize)> = items.iter().filter(|x| x.1 < crate::memories::ALSO || x.1 == NOTE_ITEM).map(|x| (x.0, x.1)).collect();
            self.x.gal_sel.retain(|k| shown.contains(k));
            ui.horizontal(|ui| {
                ui.label(RichText::new(crate::i18n::trf("{} selected", &["", " selected"], &[(self.x.gal_sel.len()).to_string()])).strong());
                if ui.button(crate::i18n::tr("Select all")).clicked() {
                    self.x.gal_sel = shown.clone();
                }
                if ui.button(crate::i18n::tr("Select none")).clicked() {
                    self.x.gal_sel.clear();
                }
                if ui.add_enabled(!self.x.gal_sel.is_empty(), egui::Button::new(crate::i18n::tr("Remove selected..."))).clicked() {
                    self.x.gal_confirm = true;
                    self.x.gal_freed = files_freed_by(&self.db, &self.x.gal_sel);
                }
                let notes = self.x.gal_sel.iter().all(|k| k.1 == NOTE_ITEM);
                if ui.add_enabled(!notes, egui::Button::new(crate::i18n::tr("Add to an album..."))).clicked() {
                    // (in the order shown)
                    self.x.album_add = Some(items.iter().filter(|x| self.x.gal_sel.contains(&(x.0, x.1))).filter_map(|x| self.db.people.get(&x.0)?.media.get(x.1)).cloned().collect());
                }
                if ui.button(crate::i18n::tr("Done")).clicked() {
                    self.x.gal_pick = false;
                    self.x.gal_sel.clear();
                }
            });
            ui.add_space(4.0);
        }
        let mut pdf_req: Option<(PathBuf, String)> = None;
        let mut story_open: Option<(u32, usize)> = None;
        // A grid that fits the window: as many columns as fit, with the cards stretched to
        // fill each row, so nothing runs off the right edge.
        let gap = 12.0;
        let avail = (ui.available_width() - 4.0 - ui.spacing().scroll.bar_width).max(130.0);
        // Small, Medium or Large tiles (the Memories tab's Size)
        let (want, most) = match self.settings.mem_tile {
            0 => (125.0, 190.0),
            2 => (250.0, 380.0),
            _ => (170.0, 260.0),
        };
        let cols = (((avail + gap) / (want + gap)).floor() as usize).max(1);
        let cw = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).clamp(110.0, most);
        // every row is the same height (room for a two-line name), so only the rows in view
        // need drawing, however many memories there are
        let row_h = (cw * 0.76).round() + 64.0;
        // what to draw, line by line: a person's name (when grouped by person) or a row of cards
        let head_h = 30.0;
        let mut lines: Vec<(Option<(u32, String, usize)>, std::ops::Range<usize>)> = Vec::new();
        if group {
            let mut s = 0;
            while s < items.len() {
                let mut e = s;
                while e < items.len() && items[e].0 == items[s].0 {
                    e += 1;
                }
                lines.push((Some((items[s].0, items[s].4.clone(), e - s)), s..s));
                let mut r = s;
                while r < e {
                    lines.push((None, r..(r + cols).min(e)));
                    r += cols;
                }
                s = e;
            }
        } else {
            let mut r = 0;
            while r < items.len() {
                lines.push((None, r..(r + cols).min(items.len())));
                r += cols;
            }
        }
        let mut tops: Vec<f32> = Vec::with_capacity(lines.len() + 1);
        let mut y = 0.0;
        for l in &lines {
            tops.push(y);
            y += if l.0.is_some() { head_h } else { row_h };
        }
        let total = y;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show_viewport(ui, |ui, vp| {
            ui.set_height(total);
            let origin = ui.min_rect().min;
            let width = ui.available_width();
            // only the lines in view are drawn, however many memories there are
            let first = tops.partition_point(|t| *t <= vp.min.y).saturating_sub(1);
            for li in first..lines.len() {
                let top = tops[li];
                if top > vp.max.y {
                    break;
                }
                let h = if lines[li].0.is_some() { head_h } else { row_h };
                let rect = Rect::from_min_size(origin + vec2(0.0, top), vec2(width, h));
                let (head, range) = &lines[li];
                ui.allocate_new_ui(egui::UiBuilder::new().max_rect(rect), |ui| {
                    if let Some((id, name, n)) = head {
                        ui.add_space(6.0);
                        ui.horizontal(|ui| {
                            if ui.link(RichText::new(name.as_str()).strong().size(15.0)).on_hover_text(crate::i18n::tr("Open their page")).clicked() {
                                *act = Some(Action::Open(*id));
                            }
                            if let Some(w) = self.line_word(*id) {
                                ui.label(RichText::new(w).size(13.5).color(ui.visuals().text_color().gamma_multiply(0.75)));
                            }
                            ui.label(RichText::new(crate::i18n::trf("{} item(s)", &["", " item(s)"], &[(n).to_string()])).small().weak());
                        });
                    } else {
                        ui.horizontal_top(|ui| {
                            ui.spacing_mut().item_spacing.x = gap;
                            for it in &items[range.clone()] {
                                ui.vertical(|ui| self.memory_card(ui, act, it, cw, &mut pdf_req, &mut story_open));
                            }
                        });
                    }
                });
            }
        });
        if pdf_req.is_some() {
            self.x.pdf_req = pdf_req;
        }
        if self.x.gal_confirm {
            let n = self.x.gal_sel.len();
            let mut go = false;
            let mut cancel = false;
            let freed = self.x.gal_freed.clone();
            let notes = self.x.gal_sel.iter().filter(|k| k.1 == NOTE_ITEM).count();
            let del = &mut self.x.gal_del_files;
            crate::look::window(crate::look::wtitle(crate::i18n::tr("Remove selected items"))).id(egui::Id::new("gal_remove")).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ui.ctx().screen_rect().center()).show(ui.ctx(), |ui| {
                ui.label(crate::i18n::trf("Remove {} item(s) from the people they belong to?", &["Remove ", " item(s) from the people they belong to?"], &[(n).to_string()]));
                if notes > 0 {
                    ui.label(RichText::new(crate::i18n::trf("{} of them are notes: the whole of each person's Notes box is cleared.", &["", " of them are notes: the whole of each person's Notes box is cleared."], &[(notes).to_string()])).small());
                }
                if freed.is_empty() {
                    ui.label(RichText::new(crate::i18n::tr("Undo (Ctrl+Z) brings them back. Files that are still used by someone else stay where they are.")).small().weak());
                } else {
                    ui.add_space(4.0);
                    ui.checkbox(del, crate::i18n::trf("Also take the {} file(s) out of the media folder", &["Also take the ", " file(s) out of the media folder"], &[(freed.len()).to_string()]));
                    ui.label(RichText::new(crate::i18n::tr("Only files that no one else in the tree uses. They are moved to the \"Removed files\" folder in your Gilded Roots folder, not deleted, so you can put one back or delete them yourself later.")).small().weak());
                    ui.label(RichText::new(if *del { crate::i18n::tr("Undo (Ctrl+Z) brings the items back; moved files go back from the Removed files folder.") } else { crate::i18n::tr("Left unticked, the files stay in your media folder and Undo (Ctrl+Z) brings everything back.") }).small().weak());
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(RichText::new(crate::i18n::tr("Remove")).strong()).clicked() {
                        go = true;
                    }
                    if ui.button(crate::i18n::tr("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
            if cancel {
                self.x.gal_confirm = false;
            }
            if go {
                self.x.gal_confirm = false;
                let removed = remove_media_items(&mut self.db, &self.x.gal_sel);
                // only files nothing uses any more, checked again after the removal
                let still = media_in_use(&self.db);
                let moved = if self.x.gal_del_files { move_to_removed(&freed.into_iter().filter(|f| !still.contains(f)).collect::<Vec<_>>()) } else { 0 };
                self.x.gal_sel.clear();
                self.x.gal_pick = false;
                self.viewing = None;
                self.dirty = true;
                self.status = if moved > 0 {
                    format!("Removed {} item(s) and moved {} file(s) to the Removed files folder.", removed, moved)
                } else {
                    format!("Removed {} item(s). Undo (Ctrl+Z) brings them back.", removed)
                };
            }
        }
        if let Some((who, mark)) = self.x.also_remove.clone() {
            let (mut go, mut cancel) = (false, false);
            crate::look::window(crate::look::wtitle(crate::i18n::tr("Remove this from the family..."))).id(egui::Id::new("also_remove")).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ui.ctx().screen_rect().center()).show(ui.ctx(), |ui| {
                ui.label(crate::i18n::tr("It is taken off the pages of everyone in that family. The file stays in your media folder, and Undo (Ctrl+Z) brings it back."));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    go = ui.button(RichText::new(crate::i18n::tr("Remove")).strong()).clicked();
                    cancel = ui.button(crate::i18n::tr("Cancel")).clicked();
                });
            });
            if go {
                self.db.remove_family_media(who, &mark);
                self.x.also = None;
                self.dirty = true;
            }
            if go || cancel {
                self.x.also_remove = None;
            }
        }
        if self.x.gal_online_confirm {
            let online = self.db.people.values().map(|p| p.media.iter().filter(|m| online_photo(m)).count()).sum::<usize>();
            let people = self.db.people.values().filter(|p| p.media.iter().any(online_photo)).count();
            let (mut go, mut cancel) = (false, false);
            crate::look::window(crate::look::wtitle(crate::i18n::tr("Remove online links"))).id(egui::Id::new("gal_online")).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ui.ctx().screen_rect().center()).show(ui.ctx(), |ui| {
                ui.label(crate::i18n::trf("Remove all {} links to photos stored on websites, from {} people?", &["Remove all ", " links to photos stored on websites, from ", " people?"], &[(online).to_string(), (people).to_string()]));
                ui.label(RichText::new(crate::i18n::tr("These came with a tree from Ancestry, MyHeritage or a similar site: the file held a web address instead of the picture. Nothing on your computer is deleted, and Undo (Ctrl+Z) brings the links back.")).small().weak());
                ui.label(RichText::new(crate::i18n::tr("To keep a picture, download it from the website first and add it with + Add.")).small().weak());
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(RichText::new(crate::i18n::tr("Remove links")).strong()).clicked() {
                        go = true;
                    }
                    if ui.button(crate::i18n::tr("Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
            if cancel || online == 0 {
                self.x.gal_online_confirm = false;
            }
            if go {
                self.x.gal_online_confirm = false;
                let n = remove_online_links(&mut self.db);
                self.x.gal_sel.clear();
                self.viewing = None;
                self.dirty = true;
                self.status = crate::i18n::trf("Removed {} online photo link(s). Undo (Ctrl+Z) brings them back.", &["Removed ", " online photo link(s). Undo (Ctrl+Z) brings them back."], &[(n).to_string()]);
            }
        }
        if let Some((who, i)) = story_open {
            if let Some(m) = self.db.people.get(&who).and_then(|p| p.media.get(i)) {
                let text = safe_media_path(&m.file).and_then(|p| std::fs::read_to_string(p).ok()).unwrap_or_default();
                self.x.story = crate::winframe::some("story", StoryEdit { who, idx: Some(i), title: m.caption.clone(), text });
            }
        }
    }

    /// The card of something kept elsewhere about the person: a source's picture, a family photo or
    /// a research file. It says where it is, and the words under it go there.
    fn also_card(&mut self, ui: &mut egui::Ui, i: usize, size: egui::Vec2) {
        use crate::memories::Kept;
        let tr = crate::i18n::tr;
        let Some(a) = self.x.also.as_ref().and_then(|x| x.2.get(i)).cloned() else { return };
        let mail = matches!(a.from, Kept::Research(_)) && matches!(ext_of(&a.media.file).as_str(), "eml" | "msg");
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let v = ui.visuals().clone();
        ui.painter().rect(rect, 6.0_f32, if resp.hovered() { v.widgets.hovered.bg_fill } else { v.faint_bg_color }, v.widgets.noninteractive.bg_stroke);
        if a.media.file.is_empty() || mail || !crate::docview::thumb(ui, rect.shrink(6.0), &a.media.file) {
            let sign = if a.media.file.is_empty() { tr("Open online") } else if a.kind == 3 { "\u{266A}" } else if mail { tr("Email") } else { "" };
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, sign, FontId::proportional(if a.kind == 3 { 28.0 } else { 15.0 }), v.hyperlink_color);
        }
        let place = match a.from {
            Kept::Source | Kept::Fact => tr("Source"),
            Kept::Family => tr("Family"),
            Kept::Research(_) => tr("Research"),
        };
        // where it is kept, in the corner, in the accent colour so it stands apart from their own
        let g = ui.painter().layout_no_wrap(place.to_string(), FontId::proportional(10.5), v.selection.stroke.color);
        let r = Rect::from_min_size(rect.left_bottom() + vec2(6.0, -23.0), g.size() + vec2(12.0, 5.0));
        ui.painter().rect(r, 4.0, v.window_fill, Stroke::NONE);
        ui.painter().rect(r, 4.0, v.selection.bg_fill, Stroke::NONE);
        ui.painter().galley(r.min + vec2(6.0, 2.5), g, v.selection.stroke.color);
        if ui.rect_contains_pointer(rect) && plus(ui, rect, egui::Id::new(("also_album", i)), if a.from == Kept::Family { 43.0 } else { 15.0 }) {
            self.x.album_add = Some(vec![Media { caption: a.title.clone(), ..a.media.clone() }]);
            return;
        }
        let opened = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(a.title.as_str()).clicked();
        ui.add(egui::Label::new(RichText::new(a.title.as_str()).small()).truncate());
        // the facts it supports, or only where it is
        let about: Vec<String> = a.about.iter().map(|k| crate::memories::fact_word(k)).collect();
        let words = if about.is_empty() { place.to_string() } else { about.join(", ") };
        // (a family's photos have no page of their own to go to: they are shown and removed here)
        let go = if a.from == Kept::Family {
            ui.add(egui::Label::new(RichText::new(words).small().weak()).truncate());
            if ui.rect_contains_pointer(rect) && cross(ui, rect, egui::Id::new(("also_remove", i)), tr("Remove this from the family...")) {
                self.x.also_remove = Some((self.sel.unwrap_or(0), if a.media.file.is_empty() { a.media.path.clone() } else { a.media.file.clone() }));
            }
            false
        } else {
            ui.add(egui::Label::new(RichText::new(words).small().color(v.hyperlink_color)).truncate().sense(Sense::click())).on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(tr("Go to where this is kept")).clicked()
        };
        if opened && !mail {
            if a.media.file.is_empty() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(a.media.path.clone()));
            } else {
                crate::docview::open(&a.media.file, &a.title, "");
            }
        } else if go || opened {
            match a.from {
                Kept::Source => self.settings.person_tab = "sources".to_string(),
                Kept::Fact => self.settings.person_tab = "facts".to_string(),
                Kept::Family => {}
                Kept::Research(id) => {
                    self.x.research_sel = Some(id);
                    self.x.research_tab = 0;
                    self.view = View::Research;
                }
            }
        }
    }

    /// One card on the Memories tab: a photo, or a badge for a document, story, recording or note.
    fn memory_card(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, it: &MemItem, cw: f32, pdf_req: &mut Option<(PathBuf, String)>, story_open: &mut Option<(u32, usize)>) {
        let (id, i, kind, title, name) = (&it.0, &it.1, &it.2, &it.3, &it.4);
                ui.set_width(cw);
                ui.set_max_width(cw);
                let size = vec2(cw, (cw * 0.76).round());
                let tile = Rect::from_min_size(ui.cursor().min, size);
                if *i != NOTE_ITEM && *i >= crate::memories::ALSO {
                    return self.also_card(ui, *i - crate::memories::ALSO, size);
                }
                if *i == NOTE_ITEM {
                    // a note: show its first lines on a card
                    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
                    crate::views::speak(&resp, title);
                    ui.painter().rect(rect, 6.0_f32, ui.visuals().faint_bg_color, ui.visuals().widgets.noninteractive.bg_stroke);
                    let g = ui.painter().layout(title.clone(), FontId::proportional(12.0), ui.visuals().text_color(), rect.width() - 16.0);
                    ui.painter().with_clip_rect(rect.shrink(6.0)).galley(rect.min + vec2(8.0, 8.0), g, ui.visuals().text_color());
                    let key = (*id, NOTE_ITEM);
                    if self.x.gal_sel.contains(&key) {
                        ui.painter().rect_stroke(rect.expand(2.0), 7.0_f32, Stroke::new(3.0_f32, ui.visuals().hyperlink_color));
                    }
                    if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                        if self.x.gal_pick {
                            if !self.x.gal_sel.remove(&key) {
                                self.x.gal_sel.insert(key);
                            }
                        } else {
                            *act = Some(Action::Open(*id));
                        }
                    }
                    if self.x.gal_pick {
                        let mut on = self.x.gal_sel.contains(&key);
                        if ui.checkbox(&mut on, RichText::new(crate::i18n::tr("Note")).small()).changed() {
                            if on {
                                self.x.gal_sel.insert(key);
                            } else {
                                self.x.gal_sel.remove(&key);
                            }
                        }
                    } else {
                        ui.label(RichText::new(crate::i18n::tr("Note")).small().weak());
                    }
                } else {
                    // gone since the list was made (just removed): skip until it is redone
                    let Some(m) = self.db.people.get(id).and_then(|p| p.media.get(*i)) else { return };
                    if *kind == 1 && online_photo(m) {
                        let picked = self.x.gal_sel.contains(&(*id, *i));
                        if ui.add_sized(size, egui::Button::new(crate::i18n::tr("Photo stored online\nClick to open in browser")).selected(picked)).clicked() {
                            if self.x.gal_pick {
                                if !self.x.gal_sel.remove(&(*id, *i)) {
                                    self.x.gal_sel.insert((*id, *i));
                                }
                            } else {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(m.path.clone()));
                            }
                        }
                    } else if let Some(uri) = photo_tile_src(m, *kind, cw > 200.0) {
                        // the photo fills the tile, cut to fit rather than squeezed, as on the
                        // genealogy websites
                        let uv = match ui.ctx().try_load_texture(&uri, egui::TextureOptions::LINEAR, egui::SizeHint::default()) {
                            Ok(egui::load::TexturePoll::Ready { texture }) => cover_uv(size, texture.size),
                            _ => Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        };
                        let r = ui.add(egui::Image::new(uri).uv(uv).maintain_aspect_ratio(false).fit_to_exact_size(size).rounding(4.0).sense(Sense::click()));
                        if self.x.gal_sel.contains(&(*id, *i)) {
                            ui.painter().rect_stroke(r.rect.expand(2.0), 5.0_f32, Stroke::new(3.0_f32, ui.visuals().hyperlink_color));
                        }
                        if r.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            if self.x.gal_pick {
                                // choosing several: a click ticks or unticks the photo
                                if !self.x.gal_sel.remove(&(*id, *i)) {
                                    self.x.gal_sel.insert((*id, *i));
                                }
                            } else {
                                self.viewing = crate::winframe::some("viewer", (*id, *i));
                            }
                        }
                    } else {
                        let (badge, hint) = match *kind {
                            1 => ("PHOTO", "Open"),
                            3 => ("\u{266A}", "Play"),
                            4 => ("STORY", "Read"),
                            _ if is_pdf(&m.file) => ("PDF", "Read"),
                            _ => ("DOC", "Open"),
                        };
                        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
                        crate::views::speak(&resp, if title.is_empty() { name.as_str() } else { title.as_str() });
                        let hov = resp.hovered();
                        ui.painter().rect(rect, 6.0_f32, if hov { ui.visuals().widgets.hovered.bg_fill } else { ui.visuals().faint_bg_color }, ui.visuals().widgets.noninteractive.bg_stroke);
                        let online = m.file.is_empty() && is_url(&m.path);
                        if !m.file.is_empty() && crate::docview::thumb(ui, rect.shrink(6.0), &m.file) {
                            // what it is, small in the corner
                            let v = ui.visuals();
                            let g = ui.painter().layout_no_wrap(badge.to_string(), FontId::proportional(10.0), v.strong_text_color());
                            let r = Rect::from_min_size(rect.left_bottom() + vec2(6.0, -22.0), g.size() + vec2(10.0, 4.0));
                            ui.painter().rect_filled(r, 4.0, v.window_fill);
                            ui.painter().galley(r.min + vec2(5.0, 2.0), g, v.strong_text_color());
                        } else {
                            ui.painter().text(rect.center() - vec2(0.0, 12.0), Align2::CENTER_CENTER, badge, FontId::proportional(28.0), ui.visuals().hyperlink_color);
                            ui.painter().text(rect.center() + vec2(0.0, 26.0), Align2::CENTER_CENTER, if online { "Open online" } else { hint }, FontId::proportional(12.0), ui.visuals().weak_text_color());
                        }
                        if self.x.gal_sel.contains(&(*id, *i)) {
                            ui.painter().rect_stroke(rect.expand(2.0), 7.0_f32, Stroke::new(3.0_f32, ui.visuals().hyperlink_color));
                        }
                        if resp.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                            if self.x.gal_pick {
                                if !self.x.gal_sel.remove(&(*id, *i)) {
                                    self.x.gal_sel.insert((*id, *i));
                                }
                            } else if online {
                                ui.ctx().open_url(egui::OpenUrl::new_tab(m.path.clone()));
                            } else if *kind == 4 && m.file.ends_with(".txt") {
                                *story_open = Some((*id, *i));
                            } else if is_pdf(&m.file) {
                                *pdf_req = Some((mfile(&m.file), title.clone()));
                            } else if *kind == 1 && m.thumb.is_empty() && !m.file.is_empty() {
                                self.viewing = crate::winframe::some("viewer", (*id, *i));
                            } else if !m.file.is_empty() {
                                crate::docview::open(&m.file, title, "");
                            }
                        }
                    }
                    if self.x.gal_pick {
                        let key = (*id, *i);
                        let mut on = self.x.gal_sel.contains(&key);
                        if ui.checkbox(&mut on, RichText::new(title.as_str()).small()).changed() {
                            if on {
                                self.x.gal_sel.insert(key);
                            } else {
                                self.x.gal_sel.remove(&key);
                            }
                        }
                    } else {
                        ui.add(egui::Label::new(RichText::new(title.as_str()).small()).truncate());
                    }
                }
                if ui.link(RichText::new(name.as_str()).small()).clicked() {
                    *act = Some(Action::Open(*id));
                }
                // a remove button on the card itself, so nothing has to be opened first
                if !self.x.gal_pick && ui.rect_contains_pointer(tile) {
                    if *i != NOTE_ITEM && plus(ui, tile, egui::Id::new(("mem_album", *id, *i)), 43.0) {
                        self.x.album_add = self.db.people.get(id).and_then(|p| p.media.get(*i)).map(|m| vec![m.clone()]);
                    }
                    if cross(ui, tile, egui::Id::new(("mem_remove", *id, *i)), crate::i18n::tr("Remove this from the person...")) {
                        self.x.gal_sel.clear();
                        self.x.gal_sel.insert((*id, *i));
                        self.x.gal_freed = files_freed_by(&self.db, &self.x.gal_sel);
                        self.x.gal_confirm = true;
                    }
                }
    }

    /// Write or read a story. Stories are kept as plain text files in the media folder, so they
    /// are backed up and exported like any other document.
    pub(crate) fn story_window(&mut self, ctx: &egui::Context) {
        let Some(st) = self.x.story.as_mut() else { return };
        let mut open = true;
        let mut save = false;
        let who = self.db.people.get(&st.who).map(styled_name).unwrap_or_default();
        crate::look::window_of("story", crate::look::wtitle(crate::i18n::trf("Story about {}", &["Story about ", ""], std::slice::from_ref(&(who))))).id(egui::Id::new("story_win")).open(&mut open).default_size([620.0, 520.0]).show(ctx, |ui| {
            ui.add(egui::TextEdit::singleline(&mut st.title).hint_text(crate::i18n::tr("Title, for example \"How Grandpa met Grandma\"")).font(egui::TextStyle::Heading).desired_width(f32::INFINITY));
            ui.add_space(4.0);
            egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
                ui.add(egui::TextEdit::multiline(&mut st.text).desired_rows(18).desired_width(f32::INFINITY).font(egui::TextStyle::Body));
            });
            ui.horizontal(|ui| {
                if ui.add_enabled(!st.text.trim().is_empty(), egui::Button::new(crate::i18n::tr("Save story"))).clicked() {
                    save = true;
                }
                ui.label(RichText::new(crate::i18n::tr("Saved as a text file with this person's photos and documents.")).small().weak());
            });
        });
        if save {
            let st = self.x.story.take().unwrap();
            let title = if st.title.trim().is_empty() { "Story".to_string() } else { st.title.trim().to_string() };
            let file = match st.idx.and_then(|i| self.db.people.get(&st.who).and_then(|p| p.media.get(i)).map(|m| m.file.clone())) {
                Some(f) if !f.is_empty() => f,
                _ => format!("{}-{}.txt", stamp(), sanitize(&title)),
            };
            let Some(target) = safe_media_path(&file) else {
                self.status = crate::i18n::tr("Could not save the story: its file name is not allowed.").to_string();
                return;
            };
            match atomic_write(&target, st.text.as_bytes()) {
                Ok(_) => {
                    if let Some(p) = self.db.people.get_mut(&st.who) {
                        match st.idx.and_then(|i| p.media.get_mut(i)) {
                            Some(m) => m.caption = title.clone(),
                            None => p.media.push(Media { file, name: format!("{}.txt", title), caption: title.clone(), form: "story".into(), ..Default::default() }),
                        }
                    }
                    self.dirty = true;
                    self.status = crate::i18n::trf("Saved the story \"{}\".", &["Saved the story \"", "\"."], std::slice::from_ref(&(title)));
                }
                Err(e) => self.status = crate::i18n::trf("Could not save the story: {}", &["Could not save the story: ", ""], &[(e).to_string()]),
            }
        } else if !open {
            self.x.story = None;
        }
    }
}

/// The picture for a photo's tile: its small preview (the larger one for big tiles) when it is
/// there, or the photo itself when the previews were lost (after a restore or a move), so a
/// tile never shows a broken picture. None for anything that is not a photo on this computer.
pub(crate) fn photo_tile_src(m: &Media, kind: u8, big: bool) -> Option<String> {
    if kind != 1 || online_photo(m) || m.file.is_empty() {
        return None;
    }
    let order = if big { [&m.mid, &m.thumb] } else { [&m.thumb, &m.mid] };
    for f in order {
        if !f.is_empty() && f != "-" {
            let t = mprev(f);
            if t.is_file() {
                return Some(img_uri(&t));
            }
        }
    }
    let full = mfile(&m.file);
    full.is_file().then(|| img_uri(&full))
}

/// The part of a picture of `img` size that fills a tile of `tile` size, cut evenly from both
/// sides (the middle kept), as texture coordinates.
pub(crate) fn cover_uv(tile: egui::Vec2, img: egui::Vec2) -> Rect {
    let (ta, ia) = (tile.x / tile.y.max(1.0), img.x.max(1.0) / img.y.max(1.0));
    if ia > ta {
        let w = ta / ia;
        Rect::from_min_max(pos2((1.0 - w) / 2.0, 0.0), pos2((1.0 + w) / 2.0, 1.0))
    } else {
        let h = ia / ta;
        Rect::from_min_max(pos2(0.0, (1.0 - h) / 2.0), pos2(1.0, (1.0 + h) / 2.0))
    }
}

#[cfg(test)]
mod tile_tests {
    use super::*;

    #[test]
    fn cover_cuts_the_long_side_evenly() {
        // a wide picture in a square tile: the middle half across, all of it down
        let uv = cover_uv(vec2(100.0, 100.0), vec2(200.0, 100.0));
        assert!((uv.min.x - 0.25).abs() < 1e-5 && (uv.max.x - 0.75).abs() < 1e-5);
        assert!(uv.min.y == 0.0 && uv.max.y == 1.0);
        // a tall picture in a wide tile: all of it across, the middle down
        let uv = cover_uv(vec2(200.0, 100.0), vec2(100.0, 200.0));
        assert!(uv.min.x == 0.0 && uv.max.x == 1.0);
        assert!((uv.min.y - 0.375).abs() < 1e-5 && (uv.max.y - 0.625).abs() < 1e-5);
    }

    #[test]
    fn a_photo_without_previews_uses_itself_and_nothing_breaks() {
        // no such file anywhere: no tile picture rather than a broken one
        let m = Media { file: "no-such-photo-anywhere.jpg".into(), thumb: "gone-t.jpg".into(), ..Default::default() };
        assert!(photo_tile_src(&m, 1, false).is_none());
        // not a photo: never a tile picture
        assert!(photo_tile_src(&m, 2, false).is_none());
    }
}
