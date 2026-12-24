//! Reports > Forms > Clan heritage poster: a framed poster of a family's surname line, father to
//! son from the earliest known ancestor down to one person, under the clan they belong to.
//!
//! The line comes from the tree. Everything about the clan (its name, motto, the branch the family
//! is believed to come from, a picture of the crest or badge, a tartan) is what the user types or
//! chooses: no clan facts come with the program, so it suits every clan and claims nothing the user
//! has not put in. A branch not yet proven is joined to the line by a dotted line marked
//! "believed, not proven". Drawn straight into a PDF with the DNA certificate's styles and sizes.

use super::cert::{border, circle, fit_text, look, mix, rect, seal, today_words, Look, POSTER, STYLES};
use super::*;
use image::ImageDecoder;

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub(crate) struct ClanOpts {
    pub(crate) style: u8,
    /// On its side (landscape).
    pub(crate) wide: bool,
    /// Printed as a poster: 18 x 24 inches with Letter paper chosen, A2 with A4.
    pub(crate) poster: bool,
    /// "Clan Mackintosh".
    pub(crate) clan: String,
    pub(crate) motto: String,
    /// The branch or sept the family comes from, or is believed to.
    pub(crate) branch: String,
    /// The link to the branch is proven: drawn as a solid line, not a dotted one.
    pub(crate) proven: bool,
    /// A picture of the crest or badge (a file on the computer).
    pub(crate) crest: String,
    /// A picture of the tartan, shown as a band at the top and the foot.
    pub(crate) tartan: String,
    pub(crate) years: bool,
    pub(crate) by: String,
    /// Whose line: false for the home person, true for the person chosen in the program.
    pub(crate) chosen: bool,
}

impl Default for ClanOpts {
    fn default() -> Self {
        ClanOpts { style: 0, wide: false, poster: false, clan: String::new(), motto: String::new(), branch: String::new(), proven: false, crest: String::new(), tartan: String::new(), years: true, by: String::new(), chosen: false }
    }
}

/// One person on the line: their name and their years.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Step {
    pub(crate) name: String,
    pub(crate) years: String,
}

/// What the poster shows, gathered from the tree.
#[derive(Clone, Debug)]
pub(crate) struct Clan {
    /// The person the line comes down to.
    pub(crate) who: String,
    pub(crate) surname: String,
    /// The line, earliest known ancestor first, the person last.
    pub(crate) line: Vec<Step>,
}

/// The surname line of a person in a tree: father to father as far as the tree goes, earliest first.
pub(crate) fn clan_of(db: &Db, shown: &Db, id: u32) -> Option<Clan> {
    let p = db.people.get(&id)?;
    let mut ids = crate::dnaline::direct_line(db, id, true);
    ids.reverse();
    let line = ids
        .iter()
        .map(|i| {
            // the person themself is always named (it is their poster); others as printing shows them
            let q = if *i == id { db.people.get(i) } else { shown.people.get(i) };
            match q {
                Some(q) => Step { name: crate::genealogy::display_name(q), years: crate::genealogy::life(q) },
                None => Step { name: tr("Living").to_string(), years: String::new() },
            }
        })
        .collect();
    let surname = if p.surname.trim().is_empty() { crate::genealogy::display_name(p).split_whitespace().last().unwrap_or_default().to_string() } else { p.surname.trim().to_string() };
    Some(Clan { who: crate::genealogy::display_name(p), surname, line })
}

/// A dotted line between two points.
fn dotted(sc: &mut Scene, a: (f32, f32), b: (f32, f32), ink: Rgb, w: f32) {
    sc.items.push(Item::Path { d: vec![Seg::M(a.0, a.1), Seg::L(b.0, b.1)], fill: None, line: Some((ink, w)), dash: true });
}

/// The poster, drawn. `crest` and `tartan` say whether those pictures are given: they are
/// pictures 0 and 1 of the list handed to the PDF writer.
pub(crate) fn clan_scene(c: &Clan, o: &ClanOpts, a4: bool, crest: bool, tartan: bool) -> Scene {
    let (w, h) = small_sheet(a4, o.wide);
    let lk = look(o.style);
    let mut sc = Scene { w, h, items: Vec::new() };
    sc.path(rect(0.0, 0.0, w, h), Some(lk.paper), None);
    border(&mut sc, w, h, &lk, o.style);
    let inner = 58.0;
    // the tartan bands, or a double rule where there is no tartan
    let band = 24.0;
    let (top_band, foot_band) = (inner, h - inner - band);
    for y in [top_band, foot_band] {
        if tartan {
            let r = rect(inner, y, w - 2.0 * inner, band);
            sc.items.push(Item::Clip { d: Some(r.clone()) });
            sc.items.push(Item::Pic { x: inner, y, w: w - 2.0 * inner, h: band, pic: 1, round: 0.0 });
            sc.items.push(Item::Clip { d: None });
            sc.path(r, None, Some((lk.gold, 1.0)));
        } else {
            sc.line((inner, y + band * 0.35), (w - inner, y + band * 0.35), lk.gold, 1.2);
            sc.line((inner, y + band * 0.65), (w - inner, y + band * 0.65), lk.gold, 0.5);
        }
    }
    // where the heading goes and where the line goes
    let (head, body) = if o.wide {
        let split = inner + (w - 2.0 * inner) * 0.42;
        ((inner + 10.0, top_band + band + 18.0, split - 20.0, foot_band - 18.0), (split + 10.0, top_band + band + 24.0, w - inner - 10.0, foot_band - 30.0))
    } else {
        ((inner + 10.0, top_band + band + 18.0, w - inner - 10.0, 0.0), (inner + 30.0, 0.0, w - inner - 30.0, foot_band - 30.0))
    };
    let hcx = (head.0 + head.2) / 2.0;
    let hw = head.2 - head.0;
    // the heading: clan name, motto, crest, and whose line it is
    let mut y = head.1 + 26.0;
    if o.wide {
        // in landscape the heading sits in the middle of its column
        let need = 34.0 + if o.motto.trim().is_empty() { 0.0 } else { 22.0 } + 150.0 + 40.0;
        y = head.1 + ((head.3 - head.1 - need) / 2.0).max(0.0) + 26.0;
    }
    let clan = if o.clan.trim().is_empty() { trf("The {} Family", &["The ", " Family"], std::slice::from_ref(&c.surname)) } else { o.clan.trim().to_string() };
    let mut z = 34.0;
    while z > 16.0 && text_w(Face::SerifBold, z, &clan) > hw - 10.0 {
        z -= 1.0;
    }
    sc.centred(hcx, y, z, Face::SerifBold, lk.accent, &fit_text(Face::SerifBold, z, &clan, hw - 10.0));
    y += 10.0;
    sc.line((hcx - 60.0, y), (hcx + 60.0, y), lk.gold, 0.8);
    if !o.motto.trim().is_empty() {
        y += 20.0;
        let m = format!("\u{201c}{}\u{201d}", o.motto.trim());
        sc.centred(hcx, y, 13.0, Face::SerifItalic, lk.soft, &fit_text(Face::SerifItalic, 13.0, &m, hw - 10.0));
    }
    y += 16.0;
    let r = 56.0;
    let cy = y + r;
    if crest {
        sc.path(circle(hcx, cy, r + 4.0), Some(mix(lk.paper, lk.gold, 0.12)), Some((lk.gold, 1.6)));
        sc.items.push(Item::Pic { x: hcx - r, y: cy - r, w: 2.0 * r, h: 2.0 * r, pic: 0, round: -1.0 });
        sc.path(circle(hcx, cy, r), None, Some((lk.gold, 0.8)));
    } else {
        let initial: String = c.surname.chars().next().map(|ch| ch.to_uppercase().collect()).unwrap_or_default();
        seal(&mut sc, hcx, cy, r * 0.9, &lk, &c.surname.to_uppercase(), &initial);
    }
    y = cy + r + 26.0;
    let sub = trf("The {} line of {}", &["The ", " line of ", ""], &[c.surname.clone(), c.who.clone()]);
    sc.centred(hcx, y, 13.0, Face::SerifItalic, lk.ink, &fit_text(Face::SerifItalic, 13.0, &sub, hw - 10.0));
    y += 18.0;
    let gens = c.line.len();
    let count = if gens <= 1 { tr("as far as the tree goes").to_string() } else { trf("{} generations, as far as the tree goes", &["", " generations, as far as the tree goes"], &[gens.to_string()]) };
    sc.centred(hcx, y, 9.5, Face::Serif, lk.soft, &count);
    // the line
    let body = if o.wide { body } else { (body.0, y + 26.0, body.2, body.3) };
    draw_line(&mut sc, &lk, body, c, o);
    // the foot
    let mut foot = trf("Prepared {} with Gilded Roots", &["Prepared ", " with Gilded Roots"], &[today_words()]);
    if !o.by.trim().is_empty() {
        foot = trf("{} by {}", &["", " by ", ""], &[foot, o.by.trim().to_string()]);
    }
    sc.centred(w / 2.0, foot_band + band + 16.0, 8.5, Face::SerifItalic, lk.soft, &foot);
    sc
}

/// The boxes of the line, earliest at the top, joined by lines; the branch above them if one is given.
fn draw_line(sc: &mut Scene, lk: &Look, r: (f32, f32, f32, f32), c: &Clan, o: &ClanOpts) {
    let branch = o.branch.trim();
    let mut nodes: Vec<(String, String, u8)> = Vec::new(); // name, years, kind: 0 branch, 1 ancestor, 2 the person
    if !branch.is_empty() {
        nodes.push((branch.to_string(), String::new(), 0));
    }
    let last = c.line.len().saturating_sub(1);
    for (i, s) in c.line.iter().enumerate() {
        nodes.push((s.name.clone(), if o.years { s.years.clone() } else { String::new() }, if i == last { 2 } else { 1 }));
    }
    if nodes.is_empty() {
        return;
    }
    let (x0, y0, x1, y1) = r;
    let avail_h = (y1 - y0).max(40.0);
    let avail_w = (x1 - x0).max(80.0);
    // the size of each box: as large as fits, in one column if it can, else two or three
    let n = nodes.len();
    let mut cols = 1;
    let (mut bh, mut gap, mut fs);
    loop {
        let per = n.div_ceil(cols);
        bh = (avail_h / (per as f32 * 1.5 - 0.5)).min(42.0);
        gap = bh * 0.5;
        fs = (bh * 0.32).min(12.5);
        if fs >= 8.0 || cols == 3 {
            break;
        }
        cols += 1;
    }
    let fs = fs.max(6.5);
    let two_lines = bh >= fs * 2.6;
    let col_gap = 24.0;
    let bw = ((avail_w - col_gap * (cols - 1) as f32) / cols as f32).min(310.0);
    let per = n.div_ceil(cols);
    let total_w = bw * cols as f32 + col_gap * (cols - 1) as f32;
    let left = x0 + (avail_w - total_w) / 2.0;
    let place = |i: usize| -> (f32, f32) {
        let (col, row) = (i / per, i % per);
        (left + col as f32 * (bw + col_gap), y0 + row as f32 * (bh + gap))
    };
    for (i, (name, years, kind)) in nodes.iter().enumerate() {
        let (bx, by) = place(i);
        let believed = *kind == 0 && !o.proven;
        // the join to the box before
        if i > 0 {
            let (px, py) = place(i - 1);
            let from = (px + bw / 2.0, py + bh);
            let to = (bx + bw / 2.0, by);
            let first_after_branch = i == 1 && nodes[0].2 == 0;
            let ink = lk.gold;
            if px == bx {
                if first_after_branch && !o.proven {
                    dotted(sc, from, to, ink, 1.2);
                    let mid = (from.1 + to.1) / 2.0 + 3.0;
                    sc.text(from.0 + 8.0, mid, (fs * 0.72).max(6.0), Face::SerifItalic, lk.soft, tr("believed, not proven"));
                } else {
                    sc.line(from, to, ink, 1.2);
                }
            } else {
                // down from the foot of one column and over to the top of the next
                let below = from.1 + gap * 0.5;
                let above = to.1 - gap * 0.5;
                let d = vec![Seg::M(from.0, from.1), Seg::L(from.0, below), Seg::L(from.0 + bw / 2.0 + col_gap / 2.0, below), Seg::L(from.0 + bw / 2.0 + col_gap / 2.0, above), Seg::L(to.0, above), Seg::L(to.0, to.1)];
                let dash = first_after_branch && !o.proven;
                sc.items.push(Item::Path { d, fill: None, line: Some((ink, 1.2)), dash });
            }
        }
        let shape = round_rect(bx, by, bw, bh, (bh * 0.18).min(6.0));
        let (fill, edge, ink) = match kind {
            0 => (mix(lk.paper, lk.gold, 0.1), lk.gold, lk.accent),
            2 => (mix(lk.paper, lk.accent, 0.16), lk.accent, lk.ink),
            _ => (mix(lk.paper, [255, 255, 255], 0.35), mix(lk.gold, lk.paper, 0.25), lk.ink),
        };
        if believed {
            sc.items.push(Item::Path { d: shape, fill: Some(fill), line: Some((edge, 1.0)), dash: true });
        } else {
            sc.path(shape, Some(fill), Some((edge, if *kind == 2 { 1.4 } else { 0.9 })));
        }
        let cx = bx + bw / 2.0;
        let face = if *kind == 1 { Face::Serif } else { Face::SerifBold };
        let name_s = fit_text(face, fs, name, bw - 12.0);
        if two_lines && !years.is_empty() {
            sc.centred(cx, by + bh * 0.46, fs, face, ink, &name_s);
            sc.centred(cx, by + bh * 0.46 + fs * 1.15, (fs * 0.82).max(6.0), Face::Serif, lk.soft, years);
        } else if !years.is_empty() {
            let both = fit_text(face, fs, &format!("{name}  {years}"), bw - 12.0);
            sc.centred(cx, by + bh / 2.0 + fs * 0.35, fs, face, ink, &both);
        } else {
            sc.centred(cx, by + bh / 2.0 + fs * 0.35, fs, face, ink, &name_s);
        }
    }
}

/// A picture made ready for the PDF: turned the right way up, any see-through parts laid on the
/// paper colour, and cut to the shape it fills (`want` is width over height) when `cover` is set.
fn picture(path: &str, want: f32, px: u32, paper: Rgb, cover: bool) -> Option<Jpeg> {
    if path.trim().is_empty() {
        return None;
    }
    let mut d = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
    let o = d.orientation().ok();
    let mut i = image::DynamicImage::from_decoder(d).ok()?;
    if let Some(o) = o {
        i.apply_orientation(o);
    }
    let (iw, ih) = (i.width() as f32, i.height() as f32);
    let part = if cover {
        let (mut x, mut y, mut cw, mut chh) = (0.0, 0.0, iw, ih);
        if cw / chh > want {
            let n = chh * want;
            x = (cw - n) / 2.0;
            cw = n;
        } else {
            let n = cw / want;
            y = (chh - n) / 2.0;
            chh = n;
        }
        i.crop_imm(x as u32, y as u32, (cw as u32).max(1), (chh as u32).max(1))
    } else {
        i
    };
    let pw = px.min(part.width().max(8));
    let ph = ((pw as f32 / want).round() as u32).max(8);
    let small = part.resize_exact(pw, ph, image::imageops::FilterType::CatmullRom).to_rgba8();
    let mut rgb = image::RgbImage::new(pw, ph);
    for (x, y, p) in small.enumerate_pixels() {
        let a = p[3] as f32 / 255.0;
        let ch = |k: usize| (p[k] as f32 * a + paper[k] as f32 * (1.0 - a)).round() as u8;
        rgb.put_pixel(x, y, image::Rgb([ch(0), ch(1), ch(2)]));
    }
    let mut data = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut data, 92).encode_image(&rgb).ok()?;
    Some(Jpeg { data, w: pw, h: ph })
}

/// A tartan band: the picture repeated along the band at a size where the pattern still reads
/// (the picture shown four times the band's height, about what a photo of a tartan shows of a
/// sett or two), rather than one thin slice stretched.
fn tartan_band(path: &str, want: f32, px: u32, paper: Rgb) -> Option<Jpeg> {
    if path.trim().is_empty() {
        return None;
    }
    let mut d = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.into_decoder().ok()?;
    let o = d.orientation().ok();
    let mut i = image::DynamicImage::from_decoder(d).ok()?;
    if let Some(o) = o {
        i.apply_orientation(o);
    }
    let pw = px.max(64);
    let ph = ((pw as f32 / want).round() as u32).max(8);
    let th = ph * 4;
    let tw = ((i.width() as f32 / i.height().max(1) as f32) * th as f32).round().max(4.0) as u32;
    let tile = i.resize_exact(tw, th, image::imageops::FilterType::CatmullRom).to_rgba8();
    let mut rgb = image::RgbImage::new(pw, ph);
    let off = th / 3;
    for y in 0..ph {
        for x in 0..pw {
            let p = tile.get_pixel(x % tw, (y + off) % th);
            let a = p[3] as f32 / 255.0;
            let ch = |k: usize| (p[k] as f32 * a + paper[k] as f32 * (1.0 - a)).round() as u8;
            rgb.put_pixel(x, y, image::Rgb([ch(0), ch(1), ch(2)]));
        }
    }
    let mut data = Vec::new();
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut data, 92).encode_image(&rgb).ok()?;
    Some(Jpeg { data, w: pw, h: ph })
}

/// The finished PDF.
pub(crate) fn clan_pdf(c: &Clan, o: &ClanOpts, a4: bool) -> Result<Vec<u8>, String> {
    let lk = look(o.style);
    let (w, _) = small_sheet(a4, o.wide);
    let k = if o.poster { 3.0 } else { 1.0 };
    let crest = picture(&o.crest, 1.0, (600.0 * k) as u32, lk.paper, true);
    let band_w = w - 116.0;
    let tartan = tartan_band(&o.tartan, band_w / 24.0, (2400.0 * k) as u32, lk.paper);
    let mut sc = clan_scene(c, o, a4, crest.is_some(), tartan.is_some());
    if o.poster {
        let (pw, ph) = super::cert::poster_sheet(a4, o.wide);
        sc.enlarge(pw, ph);
    }
    let empty = || Jpeg { data: Vec::new(), w: 0, h: 0 };
    let pics = vec![crest.unwrap_or_else(empty), tartan.unwrap_or_else(empty)];
    pdfout::write(&sc, &pics, tr("Clan heritage poster"), Sheets::One)
}

type Pic = Result<egui::ColorImage, String>;
type Key = (ClanOpts, Option<u32>, bool, u64, u32);

#[derive(Default)]
pub(crate) struct ClanState {
    pub(crate) open: bool,
    job: Option<(Receiver<Pic>, Key)>,
    drawn: Option<Key>,
    tex: Option<egui::TextureHandle>,
    scale: u32,
    error: String,
}

impl App {
    pub(crate) fn open_clan_poster(&mut self) {
        self.x.clan = ClanState { open: crate::winframe::ask("clan.open"), ..Default::default() };
    }

    /// The person whose line is shown.
    fn clan_person(&self, o: &ClanOpts) -> Option<u32> {
        let home = self.settings.home.filter(|h| self.db.people.contains_key(h));
        let chosen = self.sel.filter(|s| self.db.people.contains_key(s));
        if o.chosen { chosen.or(home) } else { home.or(chosen) }
    }

    pub(crate) fn clan_poster_window(&mut self, ctx: &egui::Context) {
        if !self.x.clan.open {
            return;
        }
        let mut o = self.settings.clan.clone();
        let a4 = self.settings.paper_a4;
        let mut open = true;
        let mut out: Option<bool> = None;
        let who = self.clan_person(&o);
        let room = ctx.screen_rect().size() - vec2(60.0, 90.0);
        crate::look::window_of("clan.open", crate::look::wtitle(tr("Clan heritage poster"))).open(&mut open).default_size([room.x.min(980.0), room.y.min(780.0)]).min_width(620.0).show(ctx, |ui| {
            let full = ui.available_rect_before_wrap();
            ui.allocate_rect(full, Sense::hover());
            let (lr, rr) = full.split_left_right_at_x(full.left() + 280.0);
            {
                let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(lr.shrink2(vec2(4.0, 0.0))));
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.label(RichText::new(tr("Whose line")).strong());
                    pick(ui, &mut o.chosen, &[(false, "The home person"), (true, "The person chosen")]);
                    if let Some(p) = who.and_then(|p| self.db.people.get(&p)) {
                        ui.label(RichText::new(crate::genealogy::display_name(p)).small().weak());
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new(tr("The clan")).strong());
                    ui.label(RichText::new(tr("Typed by you: nothing about the clan comes with the program.")).small().weak());
                    ui.add(egui::TextEdit::singleline(&mut o.clan).hint_text(tr("Clan name, such as Clan Mackintosh")).desired_width(250.0));
                    ui.add(egui::TextEdit::singleline(&mut o.motto).hint_text(tr("Motto, if you like")).desired_width(250.0));
                    ui.add(egui::TextEdit::singleline(&mut o.branch).hint_text(tr("Branch or sept the family comes from")).desired_width(250.0));
                    if !o.branch.trim().is_empty() {
                        ui.checkbox(&mut o.proven, tr("The link to this branch is proven")).on_hover_text(tr("Off: the branch is joined to the line by a dotted line marked \"believed, not proven\""));
                    }
                    ui.add_space(6.0);
                    for (label, path, what) in [(tr("Crest or badge picture"), &mut o.crest, "crest"), (tr("Tartan picture"), &mut o.tartan, "tartan")] {
                        ui.horizontal(|ui| {
                            ui.label(label);
                            if ui.small_button(tr("Choose...")).clicked() {
                                if let Some(p) = rfd::FileDialog::new().add_filter(tr("Pictures"), &["jpg", "jpeg", "png", "webp", "gif", "bmp", "tif", "tiff", "heic"]).pick_file() {
                                    *path = p.display().to_string();
                                }
                            }
                            if !path.is_empty() && ui.small_button("\u{2715}").on_hover_text(tr("Leave it out")).clicked() {
                                path.clear();
                            }
                        });
                        if !path.is_empty() {
                            let name = std::path::Path::new(path.as_str()).file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default();
                            ui.label(RichText::new(name).small().weak());
                        } else if what == "crest" {
                            ui.label(RichText::new(tr("Without one, a seal with the surname is drawn.")).small().weak());
                        }
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new(tr("Style")).strong());
                    let styles: Vec<(u8, &'static str)> = STYLES.iter().enumerate().map(|(i, s)| (i as u8, *s)).collect();
                    pick(ui, &mut o.style, &styles);
                    ui.add_space(6.0);
                    pick(ui, &mut o.wide, &[(false, "Portrait"), (true, "Landscape")]);
                    ui.horizontal(|ui| {
                        ui.label(tr("Paper:"));
                        pick(ui, &mut self.settings.paper_a4, &[(false, "Letter"), (true, "A4")]);
                    });
                    ui.horizontal(|ui| {
                        ui.label(tr("Size:"));
                        let big = POSTER[self.settings.paper_a4 as usize];
                        pick(ui, &mut o.poster, &[(false, "Standard"), (true, big)]);
                    });
                    ui.checkbox(&mut o.years, tr("Years of birth and death"));
                    ui.add_space(6.0);
                    ui.label(tr("Prepared by"));
                    ui.add(egui::TextEdit::singleline(&mut o.by).hint_text(tr("Your name, if you like")).desired_width(240.0));
                    ui.add_space(10.0);
                    if ui.button(RichText::new(tr("Save as PDF...")).strong()).clicked() {
                        out = Some(false);
                    }
                    if ui.button(tr("Open to print")).on_hover_text(tr("Opens the PDF in your PDF app, where you can print it")).clicked() {
                        out = Some(true);
                    }
                    ui.label(RichText::new(if o.poster { tr("A poster is for a print shop or a large-format printer. 18 \u{d7} 24 in and A2 fit a standard poster frame.") } else { tr("Print at actual size (100%) on good paper or card. Letter and A4 fit a standard frame.") }).small().weak());
                    if !self.x.clan.error.is_empty() {
                        ui.colored_label(ui.visuals().error_fg_color, &self.x.clan.error);
                    }
                });
            }
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(rr.shrink2(vec2(6.0, 0.0))));
            if who.is_none() {
                ui.label(tr("Choose a person, or set the home person, to make a poster of their line."));
                return;
            }
            if self.x.clan.job.is_some() {
                ui.spinner();
            }
            egui::ScrollArea::both().id_salt("clan-page").auto_shrink([false, false]).show(ui, |ui| {
                let (w, h) = small_sheet(a4, o.wide);
                let k = (ui.available_width() / w).min((ui.available_height() - 4.0).max(200.0) / h).clamp(0.3, 1.6);
                self.x.clan.scale = (k * ui.ctx().pixels_per_point() * 1000.0) as u32;
                if let Some(t) = &self.x.clan.tex {
                    pdfview::sharp(ui, t, vec2(w, h) * k);
                }
            });
        });
        self.x.clan.open = open;
        if o != self.settings.clan {
            self.settings.clan = o.clone();
        }
        let key: Key = (o.clone(), who, a4, self.x.last_hash ^ self.settings.hide_living as u64, self.x.clan.scale.max(300));
        let s = &mut self.x.clan;
        if let Some((job, k)) = s.job.take() {
            match job.try_recv() {
                Ok(Ok(img)) => {
                    s.tex = Some(ctx.load_texture("clan-poster", img, egui::TextureOptions::LINEAR));
                    s.drawn = Some(k);
                    s.error.clear();
                }
                Ok(Err(e)) => (s.error, s.drawn) = (e, Some(k)),
                Err(TryRecvError::Empty) => s.job = Some((job, k)),
                Err(TryRecvError::Disconnected) => (s.error, s.drawn) = (tr("The poster could not be drawn.").to_string(), Some(k)),
            }
        }
        if s.job.is_none() && s.drawn.as_ref() != Some(&key) {
            if let Some(c) = who.and_then(|p| clan_of(&self.db, &self.print_db(), p)) {
                let (tx, rx) = channel();
                let (ctx2, o2, scale) = (ctx.clone(), o.clone(), key.4 as f32 / 1000.0);
                // the preview is drawn at the standard size; the poster is the same drawing made larger
                let o3 = ClanOpts { poster: false, ..o2 };
                std::thread::spawn(move || {
                    let r = clan_pdf(&c, &o3, a4).and_then(|b| pdfview::render_page(&Arc::new(b), 0, scale).map(|(_, i)| i));
                    let _ = tx.send(r);
                    ctx2.request_repaint();
                });
                self.x.clan.job = Some((rx, key));
            }
        }
        if self.x.clan.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
        if let Some(print) = out {
            self.save_clan_poster(&o, a4, print);
        }
    }

    fn save_clan_poster(&mut self, o: &ClanOpts, a4: bool, print: bool) {
        let Some(c) = self.clan_person(o).and_then(|p| clan_of(&self.db, &self.print_db(), p)) else { return };
        let safe: String = format!("{} - {}.pdf", tr("Clan heritage poster"), c.who).chars().map(|ch| if "/\\:*?\"<>|".contains(ch) || ch.is_control() { ' ' } else { ch }).collect();
        let path = if print {
            let dir = data_dir().join("print");
            let _ = std::fs::create_dir_all(&dir);
            dir.join("gilded-roots-clan-poster.pdf")
        } else {
            match rfd::FileDialog::new().set_title(tr("Save the poster")).set_file_name(safe).add_filter("PDF", &["pdf"]).save_file() {
                Some(p) if p.extension().is_some() => p,
                Some(p) => p.with_extension("pdf"),
                None => return,
            }
        };
        match clan_pdf(&c, o, a4).and_then(|b| std::fs::write(&path, b).map_err(|e| io_msg(&e))) {
            Ok(()) => {
                self.status = trf("Saved: {}", &["Saved: ", ""], &[path.display().to_string()]);
                if print {
                    open_path(&path);
                }
            }
            Err(e) => self.x.clan.error = e,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn family() -> (Db, u32) {
        let mut db = Db::default();
        let mut prev: Option<u32> = None;
        let mut last = 0;
        for (i, (g, y)) in [("William", "1780"), ("John", "1810"), ("Hugh", "1840"), ("Robert", "1870"), ("George", "1906"), ("Doyle", "1935"), ("Doyle Jr", "1976")].iter().enumerate() {
            let id = db.alloc();
            let mut p = Person { given: g.to_string(), surname: "McIntosh".into(), sex: "M".into(), bd: y.to_string(), ..Default::default() };
            p.name = format!("{g} McIntosh");
            if i < 6 {
                p.dd = format!("{}", y.parse::<u32>().unwrap() + 70);
            } else {
                p.living = true;
            }
            db.people.insert(id, p);
            if let Some(f) = prev {
                let fid = db.alloc();
                db.fams.insert(fid, Family { h: Some(f), kids: vec![id], ..Default::default() });
            }
            prev = Some(id);
            last = id;
        }
        (db, last)
    }

    #[test]
    fn the_line_runs_from_the_earliest_ancestor_down_to_the_person() {
        let (db, me) = family();
        let c = clan_of(&db, &db, me).unwrap();
        assert_eq!(c.surname, "McIntosh");
        assert_eq!(c.line.len(), 7);
        assert!(c.line[0].name.starts_with("William"));
        assert!(c.line[6].name.starts_with("Doyle Jr"));
        assert_eq!(c.line[0].years, "1780-1850");
    }

    fn words(sc: &Scene) -> Vec<String> {
        sc.items.iter().filter_map(|i| if let Item::Text { s, .. } = i { Some(s.clone()) } else { None }).collect()
    }

    #[test]
    fn a_believed_branch_is_dotted_and_says_so_and_a_proven_one_is_not() {
        let (db, me) = family();
        let c = clan_of(&db, &db, me).unwrap();
        let mut o = ClanOpts { clan: "Clan Mackintosh".into(), motto: "Touch not the cat bot a glove".into(), branch: "Glen branch".into(), ..Default::default() };
        let sc = clan_scene(&c, &o, false, false, false);
        let w = words(&sc);
        assert!(w.iter().any(|s| s == "Clan Mackintosh"));
        assert!(w.iter().any(|s| s.contains("Touch not the cat")));
        assert!(w.iter().any(|s| s == "Glen branch"));
        assert!(w.iter().any(|s| s == "believed, not proven"));
        let dashed = sc.items.iter().filter(|i| matches!(i, Item::Path { dash: true, .. })).count();
        assert!(dashed >= 2, "the join and the branch's box are dotted");
        o.proven = true;
        let sc = clan_scene(&c, &o, false, false, false);
        assert!(!words(&sc).iter().any(|s| s == "believed, not proven"));
        assert_eq!(sc.items.iter().filter(|i| matches!(i, Item::Path { dash: true, .. })).count(), 0);
        // without a branch nothing is claimed at all
        o.branch.clear();
        o.proven = false;
        let sc = clan_scene(&c, &o, false, false, false);
        assert!(!words(&sc).iter().any(|s| s == "believed, not proven"));
    }

    #[test]
    fn every_box_stays_on_the_sheet_however_long_the_line() {
        let (mut db, _) = family();
        // a line of forty generations
        let mut prev: Option<u32> = None;
        let mut last = 0;
        for i in 0..40 {
            let id = db.alloc();
            db.people.insert(id, Person { name: format!("Generation {i} McIntosh"), given: format!("Generation {i}"), surname: "McIntosh".into(), sex: "M".into(), bd: format!("{}", 1000 + i * 25), ..Default::default() });
            if let Some(f) = prev {
                let fid = db.alloc();
                db.fams.insert(fid, Family { h: Some(f), kids: vec![id], ..Default::default() });
            }
            prev = Some(id);
            last = id;
        }
        let c = clan_of(&db, &db, last).unwrap();
        assert_eq!(c.line.len(), 40);
        for wide in [false, true] {
            for a4 in [false, true] {
                let o = ClanOpts { wide, branch: "A branch".into(), ..Default::default() };
                let sc = clan_scene(&c, &o, a4, true, true);
                for it in &sc.items {
                    if let Item::Text { x, y, size, face, s, .. } = it {
                        assert!(*x >= 20.0 && *y <= sc.h - 20.0 && *y >= 20.0, "{s} at {x},{y}");
                        assert!(x + text_w(*face, *size, s) <= sc.w - 20.0 + 0.5, "{s} runs off the sheet");
                        assert!(*size >= 6.0, "{s} at {size} pt is too small to read");
                    }
                }
            }
        }
    }

    #[test]
    fn the_poster_is_a_real_pdf_and_poster_size_is_larger() {
        let (db, me) = family();
        let c = clan_of(&db, &db, me).unwrap();
        let o = ClanOpts { clan: "Clan Mackintosh".into(), ..Default::default() };
        let small = clan_pdf(&c, &o, false).unwrap();
        assert!(small.starts_with(b"%PDF"));
        let big = clan_pdf(&c, &ClanOpts { poster: true, ..o }, false).unwrap();
        let size = |b: &Vec<u8>| pdfview::render_page(&Arc::new(b.clone()), 0, 0.1).map(|(_, i)| i.size).unwrap();
        let (s, l) = (size(&small), size(&big));
        assert!(l[0] > s[0] * 2 && l[1] > s[1] * 2, "{s:?} {l:?}");
    }

    #[test]
    fn pictures_are_laid_on_the_paper_and_cut_to_fit() {
        let dir = std::env::temp_dir().join(format!("gr-clan-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("crest.png");
        // a see-through picture, wider than tall
        let mut img = image::RgbaImage::new(300, 100);
        for (x, _, px) in img.enumerate_pixels_mut() {
            *px = if x < 150 { image::Rgba([200, 0, 0, 255]) } else { image::Rgba([0, 0, 0, 0]) };
        }
        img.save(&p).unwrap();
        let j = picture(&p.display().to_string(), 1.0, 200, [250, 240, 220], true).unwrap();
        assert_eq!(j.w, j.h, "cut square for the round crest");
        assert!(picture("", 1.0, 200, [0, 0, 0], true).is_none());
        assert!(picture("/no/such/file.png", 1.0, 200, [0, 0, 0], true).is_none());
    }
}
