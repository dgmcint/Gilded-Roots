//! Wallpaper: a picture behind the whole window (Settings > Appearance).
//!
//! The patron's own photos come first: one is turned the right way up, made no larger than a big
//! screen needs, and kept in the **backgrounds** folder beside the tree, so it goes with backups.
//! A small set comes with Gilded Roots (`BUILT_IN`). The picture is drawn behind everything and
//! the panels are made a little see-through over it, never so much that text is hard to read.
use crate::*;

/// What a setting for one of our own pictures starts with; anything else is a file's name.
const OURS: &str = "gr:";
/// What our copies of the patron's photos are named with.
const OWN: &str = "wallpaper-";
/// No picture is kept larger than this: plenty for a large screen, and safe for any graphics card.
const LARGEST: u32 = 2560;

/// A picture that comes with Gilded Roots: (key, name, what it is, the picture).
pub(crate) type BuiltIn = (&'static str, &'static str, &'static str, &'static [u8]);
pub(crate) static BUILT_IN: &[BuiltIn] = &[
    ("leather", "Leather", "The binding of an old family Bible", include_bytes!("../assets/wallpapers/leather.webp")),
    ("parchment", "Parchment", "An old sheet, darkened at the edges", include_bytes!("../assets/wallpapers/parchment.webp")),
];

pub(crate) fn default_show() -> f32 {
    0.5
}

/// How solid the panels are over the wallpaper (0 to 1). Even at the strongest, enough of the
/// window's own colour is left for text to be read over any picture.
pub(crate) fn veil(settings: &Settings) -> f32 {
    if settings.high_contrast {
        return 0.92;
    }
    // (the light looks keep a little more: their dark text needs a light ground, and the light glass
    // more again, as its panels are nearly clear)
    let mut least = if settings.dark { 0.46 } else if settings.glass.is_empty() { 0.56 } else { 0.66 };
    // a busy picture (a tartan, a crowded pattern) is veiled more than a quiet one
    if !settings.wallpaper.is_empty() {
        least += (0.92 - least) * 0.5 * busy(&settings.wallpaper);
    }
    let mut v = 0.92 - (0.92 - least) * settings.wallpaper_show.clamp(0.0, 1.0);
    // a dark look with a lighter background (Terracotta, say) needs more of it over a pale picture,
    // so its light text still reads
    if settings.dark {
        let b = settings.bg;
        let p = dim(settings) as f32;
        let at = |v: f32| Color32::from_rgb((b[0] as f32 * v + p * (1.0 - v)) as u8, (b[1] as f32 * v + p * (1.0 - v)) as u8, (b[2] as f32 * v + p * (1.0 - v)) as u8);
        while v < 0.97 && crate::settings::contrast(Color32::WHITE, at(v)) < 4.8 {
            v += 0.01;
        }
    }
    v
}

/// How bright a picture is drawn: in the dark looks it is dimmed a little, so a snow scene or a
/// white sky does not glare through.
fn dim(settings: &Settings) -> u8 {
    if settings.dark { 185 } else { 255 }
}

/// The picture's own tone, and how busy it is (see [`busy`]), worked out once for each.
fn looked_at(key: &str) -> Option<(Color32, f32)> {
    static KNOWN: std::sync::Mutex<Option<(String, Option<(Color32, f32)>)>> = std::sync::Mutex::new(None);
    let mut known = KNOWN.lock().ok()?;
    if let Some((k, c)) = known.as_ref() {
        if k == key {
            return *c;
        }
    }
    let c = opened(key).map(|i| {
        let small = i.thumbnail(64, 64).to_rgb8();
        (crate::views::average(&small), spread(&small))
    });
    *known = Some((key.to_string(), c));
    c
}

fn tone(key: &str) -> Option<Color32> {
    looked_at(key).map(|c| c.0)
}

/// How busy a picture is, from 0 (an even colour) to 1 (bold stripes or checks, like a tartan):
/// how far its brightness strays from the average, on a small copy.
pub(crate) fn busy(key: &str) -> f32 {
    looked_at(key).map(|c| c.1).unwrap_or(0.0)
}

fn spread(img: &image::RgbImage) -> f32 {
    let lum: Vec<f32> = img.pixels().map(|p| 0.2126 * p[0] as f32 + 0.7152 * p[1] as f32 + 0.0722 * p[2] as f32).collect();
    if lum.is_empty() {
        return 0.0;
    }
    let mean = lum.iter().sum::<f32>() / lum.len() as f32;
    let sd = (lum.iter().map(|l| (l - mean) * (l - mean)).sum::<f32>() / lum.len() as f32).sqrt();
    // a quiet texture strays by 10 or so; a bold tartan by 60 or more
    ((sd - 12.0) / 48.0).clamp(0.0, 1.0)
}

/// The colour of the panels over a wallpaper, for a window of colour `c`. In the light looks a
/// picture under a pale panel goes white, so the panels take on some of the picture's own tone: the
/// fainter the picture, the more.
pub(crate) fn ground(settings: &Settings, c: Color32) -> Color32 {
    if settings.dark || settings.high_contrast || settings.wallpaper.is_empty() || !settings.glass.is_empty() {
        return c;
    }
    let Some(t) = tone(&settings.wallpaper) else { return c };
    // (a dark picture's tone is lightened: dark text goes on it)
    let lift = (150.0 / t.r().max(t.g()).max(t.b()).max(1) as f32).max(1.0);
    let m = |x: u8| (x as f32 * lift).min(255.0) as u8;
    let t = Color32::from_rgb(m(t.r()), m(t.g()), m(t.b()));
    // never so much that black text could be lost over the darkest picture
    let mut much = 0.6 - 0.2 * settings.wallpaper_show.clamp(0.0, 1.0);
    while much > 0.0 && crate::settings::contrast(Color32::BLACK, worst(settings, crate::settings::mix(t, c, much))) < 4.7 {
        much -= 0.02;
    }
    crate::settings::mix(t, c, much.max(0.0))
}

fn opened(key: &str) -> Option<image::DynamicImage> {
    match key.strip_prefix(OURS) {
        Some(k) => BUILT_IN.iter().find(|b| b.0 == k).and_then(|b| image::load_from_memory(b.3).ok()),
        None => open_upright(&backgrounds_dir().join(key)),
    }
}

/// The least favourable colour a wallpaper could leave behind the text, for a panel of colour `c`:
/// a white picture in the dark looks, a black one in the light.
pub(crate) fn worst(settings: &Settings, c: Color32) -> Color32 {
    let (a, p) = (veil(settings), if settings.dark { dim(settings) as f32 } else { 0.0 });
    let m = |x: u8| (x as f32 * a + p * (1.0 - a)) as u8;
    Color32::from_rgb(m(c.r()), m(c.g()), m(c.b()))
}

/// Pictures of the patron's own that were chosen before, by file name.
fn own_pictures() -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(backgrounds_dir()).into_iter().flatten().flatten().map(|e| e.file_name().to_string_lossy().to_string()).filter(|n| n.starts_with(OWN) && n.ends_with(".jpg")).collect();
    v.sort();
    v
}

/// Open a picture file, the right way up.
pub(crate) fn open_upright(path: &std::path::Path) -> Option<image::DynamicImage> {
    use image::ImageDecoder;
    let mut d = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
    let o = d.orientation().ok();
    let mut img = image::DynamicImage::from_decoder(d).ok()?;
    if let Some(o) = o {
        img.apply_orientation(o);
    }
    Some(img)
}

/// Copy a photo into the backgrounds folder, ready to use. Returns its new name.
pub(crate) fn keep(path: &std::path::Path) -> Option<String> {
    let mut img = open_upright(path)?;
    if img.width().max(img.height()) > LARGEST {
        img = img.resize(LARGEST, LARGEST, image::imageops::FilterType::Triangle);
    }
    let stem: String = path.file_stem()?.to_string_lossy().chars().filter(|c| c.is_alphanumeric() || matches!(c, ' ' | '-' | '_')).take(60).collect();
    let stem = if stem.trim().is_empty() { "photo".to_string() } else { stem.trim().to_string() };
    let name = (1..).map(|n| if n == 1 { format!("{OWN}{stem}.jpg") } else { format!("{OWN}{stem} {n}.jpg") }).find(|n| !backgrounds_dir().join(n).exists())?;
    let mut out = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 88).encode_image(&img.to_rgb8()).ok()?;
    std::fs::write(backgrounds_dir().join(&name), out).ok()?;
    Some(name)
}

/// The wallpaper's picture: loaded once, at full size or as a small one for Settings.
fn texture(ctx: &egui::Context, key: &str, small: bool) -> Option<egui::TextureHandle> {
    let id = egui::Id::new(("wallpaper", key, small));
    if let Some(t) = ctx.data(|d| d.get_temp::<Option<egui::TextureHandle>>(id)) {
        return t;
    }
    let t = opened(key).map(|img| {
        let img = if small { img.resize_to_fill(220, 138, image::imageops::FilterType::Triangle) } else if img.width().max(img.height()) > LARGEST { img.resize(LARGEST, LARGEST, image::imageops::FilterType::Triangle) } else { img };
        let px = img.to_rgb8();
        ctx.load_texture(format!("wallpaper {key} {small}"), egui::ColorImage::from_rgb([px.width() as usize, px.height() as usize], px.as_raw()), egui::TextureOptions::LINEAR)
    });
    // (a picture that cannot be read is remembered as that, and not tried again every frame)
    ctx.data_mut(|d| {
        if !small {
            // only the one in use is kept at full size
            let last = egui::Id::new("wallpaper in use");
            if let Some(old) = d.get_temp::<egui::Id>(last) {
                d.remove::<Option<egui::TextureHandle>>(old);
            }
            d.insert_temp(last, id);
        }
        d.insert_temp(id, t.clone());
    });
    t
}

/// The part of a picture that fills `r` without stretching it.
fn cover(size: egui::Vec2, r: Rect) -> Rect {
    let (ra, ia) = (r.width() / r.height().max(1.0), size.x / size.y.max(1.0));
    let (w, h) = if ia > ra { (ra / ia, 1.0) } else { (1.0, ia / ra) };
    Rect::from_center_size(pos2(0.5, 0.5), vec2(w, h))
}

/// Draw the wallpaper behind everything, at the start of a frame.
pub(crate) fn paint(ctx: &egui::Context, settings: &Settings) {
    if settings.wallpaper.is_empty() {
        return;
    }
    let Some(t) = texture(ctx, &settings.wallpaper, false) else { return };
    let r = ctx.screen_rect();
    let p = ctx.layer_painter(egui::LayerId::background());
    p.image(t.id(), r, cover(t.size_vec2(), r), Color32::from_gray(dim(settings)));
    // the glass looks have nearly clear panels of their own, so their colour goes on here
    if !settings.glass.is_empty() {
        let b = if settings.dark { settings.bg } else { settings.light_bg };
        p.rect_filled(r, 0.0, crate::settings::glass_rgba(b[0], b[1], b[2], (veil(settings) * 235.0) as u8));
    }
}

/// Draw the part of the wallpaper that is behind `r` again, over the panel's veil, so that it lines
/// up with the rest of it.
pub(crate) fn paint_part(ui: &egui::Ui, settings: &Settings, r: Rect, strength: f32) {
    if settings.wallpaper.is_empty() || strength <= 0.0 {
        return;
    }
    let Some(t) = texture(ui.ctx(), &settings.wallpaper, false) else { return };
    let all = ui.ctx().screen_rect();
    let r = r.intersect(all);
    if !r.is_positive() {
        return;
    }
    let uv = cover(t.size_vec2(), all);
    let at = |p: egui::Pos2| pos2(egui::remap(p.x, all.x_range(), uv.x_range()), egui::remap(p.y, all.y_range(), uv.y_range()));
    ui.painter().image(t.id(), r, Rect::from_min_max(at(r.min), at(r.max)), Color32::from_gray(dim(settings)).gamma_multiply(strength));
}

/// Settings > Appearance > Wallpaper. Returns whether anything changed.
pub(crate) fn settings_ui(ui: &mut egui::Ui, settings: &mut Settings, status: &mut String) -> bool {
    let tr = crate::i18n::tr;
    let mut changed = false;
    let mut pick: Option<String> = None;
    let mut gone: Option<String> = None;
    let accent = Color32::from_rgb(settings.accent[0], settings.accent[1], settings.accent[2]);
    let ctx = ui.ctx().clone();
    let size = vec2(112.0, 70.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(10.0, 10.0);
        let mut tile = |ui: &mut egui::Ui, key: &str, name: &str, tip: &str, own: bool| {
            ui.allocate_ui(vec2(size.x, size.y + 22.0), |ui| {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = vec2(2.0, 3.0);
                    let (r, resp) = ui.allocate_exact_size(size, Sense::click());
                    let on = settings.wallpaper == key;
                    match (key.is_empty(), texture_if(&ctx, key)) {
                        (false, Some(t)) => {
                            egui::Image::new((t.id(), t.size_vec2())).uv(cover(t.size_vec2(), r)).rounding(6.0).paint_at(ui, r);
                        }
                        _ => {
                            ui.painter().rect_filled(r, 6.0, ui.visuals().extreme_bg_color);
                        }
                    }
                    let edge = if on { Stroke::new(3.0_f32, accent) } else if resp.hovered() || resp.has_focus() { Stroke::new(2.0_f32, ui.visuals().text_color()) } else { ui.visuals().widgets.noninteractive.bg_stroke };
                    ui.painter().rect_stroke(r, 6.0, edge);
                    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, name));
                    let resp = if tip.is_empty() { resp } else { resp.on_hover_text(tip) };
                    if resp.clicked() {
                        pick = Some(key.to_string());
                    }
                    ui.horizontal(|ui| {
                        ui.set_max_width(size.x);
                        ui.add(egui::Label::new(RichText::new(name).small()).truncate());
                        if own && ui.small_button("x").on_hover_text(tr("Remove this picture")).clicked() {
                            gone = Some(key.to_string());
                        }
                    });
                });
            });
        };
        tile(ui, "", tr("None"), "", false);
        for n in own_pictures() {
            let name = n.trim_start_matches(OWN).trim_end_matches(".jpg").to_string();
            tile(ui, &n, &name, "", true);
        }
        for (k, name, what, _) in BUILT_IN {
            tile(ui, &format!("{OURS}{k}"), crate::i18n::trv(name), crate::i18n::trv(what), false);
        }
    });
    ui.add_space(4.0);
    ui.horizontal_wrapped(|ui| {
        if ui.button(tr("Use your own photo...")).clicked() {
            if let Some(p) = rfd::FileDialog::new().set_title(tr("Choose a picture")).add_filter(tr("Pictures"), &["jpg", "jpeg", "png", "webp", "bmp", "gif"]).pick_file() {
                match keep(&p) {
                    Some(n) => pick = Some(n),
                    None => *status = tr("That picture could not be added.").to_string(),
                }
            }
        }
        if !settings.wallpaper.is_empty() {
            ui.separator();
            ui.label(tr("Faint"));
            changed |= ui.add(egui::Slider::new(&mut settings.wallpaper_show, 0.0..=1.0).show_value(false)).changed();
            ui.label(tr("Strong"));
        }
    });
    ui.label(RichText::new(tr("A picture behind the whole window. Your own photos are copied into the backgrounds folder beside your tree; the originals are not touched.")).small().color(crate::settings::soft_text(ui)));
    if let Some(n) = gone {
        // only ever a copy made by `keep`
        if n.starts_with(OWN) && !n.contains(['/', '\\']) {
            let _ = std::fs::remove_file(backgrounds_dir().join(&n));
            if settings.wallpaper == n {
                settings.wallpaper.clear();
                changed = true;
            }
        }
    } else if let Some(n) = pick {
        changed |= settings.wallpaper != n;
        settings.wallpaper = n;
    }
    changed
}

fn texture_if(ctx: &egui::Context, key: &str) -> Option<egui::TextureHandle> {
    if key.is_empty() { None } else { texture(ctx, key, true) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn own_photos_are_made_ready_and_ours_open() {
        for (k, _, _, b) in BUILT_IN {
            let i = image::load_from_memory(b).unwrap_or_else(|e| panic!("{k}: {e}"));
            assert!(i.width() >= 1600 && i.width() <= LARGEST, "{k} is {} wide", i.width());
        }
        let _g = crate::home_lock();
        let dir = std::env::temp_dir().join(format!("gr-wall-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("Gran's house, 1931.png");
        image::RgbImage::from_pixel(4000, 2000, image::Rgb([200, 120, 40])).save(&p).unwrap();
        let (a, b) = (keep(&p).unwrap(), keep(&p).unwrap());
        assert_ne!(a, b, "a second photo of the same name does not replace the first");
        let i = image::open(backgrounds_dir().join(&a)).unwrap();
        assert_eq!((i.width(), i.height()), (2560, 1280));
        assert!(p.exists());
        std::fs::write(dir.join("not a picture.jpg"), b"hello").unwrap();
        assert!(keep(&dir.join("not a picture.jpg")).is_none());
        for n in [a, b] {
            let _ = std::fs::remove_file(backgrounds_dir().join(n));
        }
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_tartan_is_busy_and_a_plain_texture_is_not() {
        let mut tartan = image::RgbImage::new(64, 64);
        for (x, y, p) in tartan.enumerate_pixels_mut() {
            let band = |v: u32| (v / 8) % 2 == 0;
            *p = match (band(x), band(y)) {
                (true, true) => image::Rgb([20, 30, 90]),
                (false, false) => image::Rgb([220, 200, 60]),
                _ => image::Rgb([150, 20, 30]),
            };
        }
        assert!(spread(&tartan) > 0.7, "{}", spread(&tartan));
        let plain = image::RgbImage::from_fn(64, 64, |x, y| image::Rgb([200 + ((x + y) % 7) as u8, 190, 170]));
        assert_eq!(spread(&plain), 0.0);
    }

    #[test]
    fn switching_light_and_dark_keeps_glass_readable() {
        let mut s = Settings::default();
        let light = crate::settings::SCHEMES.iter().find(|x| x.name == "Light Glass").unwrap();
        s.use_scheme(light);
        s.set_dark(true);
        assert_eq!((s.glass.as_str(), s.dark), ("Dark Glass", true));
        s.set_dark(false);
        assert_eq!((s.glass.as_str(), s.dark), ("Light Glass", false));
        // the bright yellow accent of the high-contrast dark look still reads when switched to light
        let hc = crate::settings::SCHEMES.iter().find(|x| x.name == "High contrast dark").unwrap();
        s.use_scheme(hc);
        s.set_dark(false);
        let ctx = egui::Context::default();
        crate::settings::apply_theme(&ctx, &s);
        let v = ctx.style().visuals.clone();
        assert!(crate::settings::contrast(v.hyperlink_color, v.panel_fill) >= 4.4);
    }

    #[test]
    fn text_stays_readable_over_any_wallpaper() {
        let mut s = Settings { wallpaper: "gr:leather".into(), ..Default::default() };
        for (dark, show) in [(true, 1.0), (false, 1.0), (true, 0.0), (false, 0.0), (false, 0.5)] {
            s.set_dark(dark);
            s.wallpaper_show = show;
            let ctx = egui::Context::default();
            crate::settings::apply_theme(&ctx, &s);
            let v = ctx.style().visuals.clone();
            let b = if dark { s.bg } else { s.light_bg };
            let back = worst(&s, ground(&s, Color32::from_rgb(b[0], b[1], b[2])));
            let faint = crate::settings::contrast(v.weak_text_color(), back);
            assert!(faint >= 2.6, "dark {dark}, strength {show}: faint text only {faint}");
            for w in [&v.widgets.noninteractive, &v.widgets.inactive] {
                let c = crate::settings::contrast(w.fg_stroke.color, back);
                assert!(c >= 4.4, "dark {dark}, strength {show}: contrast only {c}");
            }
        }
    }
}
