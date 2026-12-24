//! Documents, spreadsheets and pictures in a window of the program's own, and a look at them
//! beside their details on the Research tab. Reading the file is docread.rs; PDFs are pdfview.rs.

use super::*;
use crate::docread::{Block, Doc, Para, Sheet};
use eframe::egui::FontFamily;
use std::sync::mpsc::Receiver;

/// A file someone asked to open: its path, what to call it, and words to look for in it.
static ASKED: Mutex<Option<(PathBuf, String, String)>> = Mutex::new(None);

/// Open a kept file here when its kind can be shown, in the computer's own program when not.
pub(crate) fn open(file: &str, title: &str, find: &str) {
    let Some(p) = safe_media_path(file).filter(|p| p.is_file()) else { return };
    if !is_media_name(file) {
        // a kind that is not opened, for safety: show where it is instead of doing nothing
        if let Some(d) = p.parent() {
            open_path(d);
        }
        return;
    }
    if is_pdf(file) || crate::audioplay::can_play(file) || crate::docread::can_show(file) {
        if let Ok(mut a) = ASKED.lock() {
            *a = Some((p, title.to_string(), find.to_string()));
        }
    } else {
        open_path(&p);
    }
}

enum State {
    Reading(Receiver<Result<Doc, String>>),
    Text(Vec<Block>),
    Sheets(Vec<Sheet>),
    Picture { image: egui::ColorImage, tex: Option<egui::TextureHandle> },
    Pdf(Arc<Vec<u8>>),
    Failed(String),
}

pub(crate) struct DocView {
    pub(crate) path: PathBuf,
    title: String,
    state: State,
    /// 1 is the usual size of letters; for a picture 0 fits it to the window.
    zoom: f32,
    find: String,
    /// The words last looked for, the paragraphs they are in, and which of those is shown.
    hits: (String, Vec<usize>),
    at: usize,
    goto: Option<usize>,
    /// How tall each paragraph turned out at this width and size.
    heights: (u32, u32, Vec<f32>),
    pictures: HashMap<usize, Option<egui::TextureHandle>>,
    sheet: usize,
    cell: Option<(usize, usize)>,
    widths: Vec<f32>,
    /// Which picture of how many this is (an album's), and the step to another that was asked for.
    nav: Option<(usize, usize)>,
    step: i32,
}

impl DocView {
    pub(crate) fn new(ctx: &egui::Context, path: PathBuf, title: &str, find: &str) -> DocView {
        let (tx, rx) = std::sync::mpsc::channel();
        let (p, c) = (path.clone(), ctx.clone());
        let started = std::thread::Builder::new().name("read".into()).stack_size(16 << 20).spawn(move || {
            let hook = crate::filewords::quiet();
            let r = std::panic::catch_unwind(|| crate::docread::read(&p)).unwrap_or_else(|_| Err(crate::i18n::tr("This file is damaged and could not be read.").into()));
            drop(hook);
            let _ = tx.send(r);
            c.request_repaint();
        });
        let state = if started.is_ok() { State::Reading(rx) } else { State::Failed(String::new()) };
        let zoom = if crate::docread::is_picture(&path.to_string_lossy()) { 0.0 } else { 1.0 };
        DocView { path, title: title.to_string(), state, zoom, find: find.to_string(), hits: Default::default(), at: 0, goto: None, heights: Default::default(), pictures: HashMap::new(), sheet: 0, cell: None, widths: Vec::new(), nav: None, step: 0 }
    }

    fn poll(&mut self) {
        if let State::Reading(rx) = &self.state {
            let r = match rx.try_recv() {
                Ok(r) => r,
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(_) => Err(String::new()),
            };
            self.state = match r {
                Ok(Doc::Text(v)) => State::Text(v),
                Ok(Doc::Sheets(v)) => State::Sheets(v),
                Ok(Doc::Picture(image)) => State::Picture { image, tex: None },
                Ok(Doc::Pdf(b)) => State::Pdf(Arc::new(b)),
                Err(e) => State::Failed(e),
            };
        }
    }

    /// The PDF this file holds of itself, when that is what it turned out to have.
    fn take_pdf(&mut self) -> Option<Arc<Vec<u8>>> {
        self.poll();
        match &self.state {
            State::Pdf(b) => Some(b.clone()),
            _ => None,
        }
    }

    /// The window. Returns false when it was closed.
    pub(crate) fn show(&mut self, ctx: &egui::Context) -> bool {
        let tr = crate::i18n::tr;
        self.poll();
        let mut open = true;
        let screen = ctx.screen_rect().size();
        crate::look::window_of("doc", crate::look::wtitle(self.title.clone())).id(egui::Id::new("doc_viewer")).open(&mut open).default_size([(screen.x * 0.7).clamp(420.0, 900.0), (screen.y * 0.85).clamp(360.0, 960.0)]).show(ctx, |ui| {
            let picture = matches!(self.state, State::Picture { .. });
            ui.horizontal_wrapped(|ui| {
                if let Some((i, n)) = self.nav.filter(|x| x.1 > 1) {
                    let key = |k| ui.memory(|m| m.focused().is_none()) && ui.input(|i| i.key_pressed(k));
                    let (left, right) = (key(egui::Key::ArrowLeft), key(egui::Key::ArrowRight));
                    if ui.button("<").on_hover_text(tr("The one before (left arrow key)")).clicked() || left {
                        self.step = -1;
                    }
                    ui.label(format!("{} / {n}", i + 1));
                    if ui.button(">").on_hover_text(tr("The next one (right arrow key)")).clicked() || right {
                        self.step = 1;
                    }
                    ui.separator();
                }
                if !matches!(self.state, State::Reading(_) | State::Failed(_)) {
                    if picture && ui.selectable_label(self.zoom == 0.0, tr("Fit")).clicked() {
                        self.zoom = 0.0;
                    }
                    let now = if self.zoom == 0.0 { 1.0 } else { self.zoom };
                    if ui.button("-").on_hover_text(tr("Smaller")).clicked() {
                        self.zoom = (now / 1.2).max(if picture { 0.05 } else { 0.5 });
                    }
                    if ui.button("+").on_hover_text(tr("Bigger")).clicked() {
                        self.zoom = (now * 1.2).min(if picture { 8.0 } else { 3.0 });
                    }
                    if self.zoom > 0.0 {
                        ui.label(format!("{:.0}%", self.zoom * 100.0));
                    }
                }
                if let State::Picture { image, tex } = &mut self.state {
                    ui.separator();
                    if ui.button(tr("Turn left")).clicked() {
                        (*image, *tex) = (turned(image, false), None);
                    }
                    if ui.button(tr("Turn right")).clicked() {
                        (*image, *tex) = (turned(image, true), None);
                    }
                }
                if matches!(self.state, State::Text(_) | State::Sheets(_)) {
                    ui.separator();
                    let r = ui.add(egui::TextEdit::singleline(&mut self.find).hint_text(tr("Find in this file")).desired_width(170.0));
                    let enter = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    self.look();
                    let n = self.hits.1.len();
                    if !self.find.trim().is_empty() {
                        if n == 0 {
                            ui.label(RichText::new(tr("Not found")).weak());
                        } else {
                            let back = ui.button("<").clicked();
                            if ui.button(">").clicked() || enter {
                                self.at = (self.at + 1) % n;
                                self.goto = Some(self.hits.1[self.at]);
                            }
                            if back {
                                self.at = (self.at + n - 1) % n;
                                self.goto = Some(self.hits.1[self.at]);
                            }
                            ui.label(format!("{} / {n}", self.at + 1));
                        }
                        if enter {
                            r.request_focus();
                        }
                    }
                }
                ui.separator();
                if ui.button(tr("Open in its own program")).on_hover_text(tr("To change it, print it, or see it exactly as it was laid out")).clicked() {
                    open_path(&self.path);
                }
            });
            ui.separator();
            self.inside(ui, false);
        });
        open
    }

    /// Find the words again when they were changed.
    fn look(&mut self) {
        let q = self.find.trim().to_lowercase();
        if self.hits.0 == q {
            return;
        }
        let words: Vec<&str> = q.split_whitespace().collect();
        let has = |t: &str| {
            let t = t.to_lowercase();
            words.iter().any(|w| t.contains(w))
        };
        let mut v = Vec::new();
        if !words.is_empty() {
            match &self.state {
                State::Text(b) => {
                    v = (0..b.len())
                        .filter(|i| match &b[*i] {
                            Block::Para(p) => has(&whole(p)),
                            Block::Table(t) => t.iter().flatten().flatten().any(|p| has(&whole(p))),
                            _ => false,
                        })
                        .collect()
                }
                State::Sheets(s) => {
                    if let Some(s) = s.get(self.sheet) {
                        v = (0..s.rows.len()).filter(|r| s.rows[*r].iter().any(|c| has(c))).collect();
                    }
                }
                _ => return,
            }
        }
        self.goto = v.first().copied();
        self.at = 0;
        self.hits = (q, v);
    }

    /// The file itself. `small` is the look beside its details: no bigger than the room there is.
    pub(crate) fn inside(&mut self, ui: &mut egui::Ui, small: bool) {
        let tr = crate::i18n::tr;
        self.poll();
        self.look();
        match &self.state {
            State::Reading(_) => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(tr("Reading the file..."));
                });
            }
            State::Failed(e) => {
                ui.label(if e.is_empty() { tr("This file could not be shown here.") } else { e });
                if ui.button(tr("Open in its own program")).clicked() {
                    open_path(&self.path);
                }
            }
            State::Pdf(_) => {}
            State::Picture { .. } => self.picture(ui, small),
            State::Sheets(_) => self.sheets(ui),
            State::Text(_) => self.text(ui, small),
        }
    }

    fn picture(&mut self, ui: &mut egui::Ui, small: bool) {
        let State::Picture { image, tex } = &mut self.state else { return };
        let most = ui.input(|i| i.max_texture_side);
        let t = tex.get_or_insert_with(|| ui.ctx().load_texture("a kept picture", fitted(image, most), egui::TextureOptions::LINEAR)).clone();
        let full = vec2(image.size[0] as f32, image.size[1] as f32) / ui.ctx().pixels_per_point();
        let room = ui.available_size();
        let fit = (room.x / full.x).min(room.y / full.y).min(if small { 1.5 } else { 3.0 }).max(0.01);
        if small {
            ui.add(egui::Image::new((t.id(), full * fit)).rounding(4.0));
            return;
        }
        let z = if self.zoom == 0.0 { fit * 0.995 } else { self.zoom };
        let pinch = ui.input(|i| i.zoom_delta());
        if pinch != 1.0 && ui.rect_contains_pointer(ui.max_rect()) {
            self.zoom = (z * pinch).clamp(0.05, 8.0);
        }
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            let r = ui.add(egui::Image::new((t.id(), full * z)).sense(egui::Sense::click_and_drag()));
            if r.dragged() {
                ui.scroll_with_delta(r.drag_delta());
            }
            if r.double_clicked() {
                self.zoom = if self.zoom == 0.0 { 1.0f32.max(fit * 2.0).min(8.0) } else { 0.0 };
            }
        });
    }

    fn text(&mut self, ui: &mut egui::Ui, small: bool) {
        let State::Text(blocks) = &self.state else { return };
        let z = if small { 0.85 } else { self.zoom };
        let words: Vec<String> = self.hits.0.split_whitespace().map(str::to_string).collect();
        let goto = self.goto.take();
        egui::Frame::none().fill(ui.visuals().extreme_bg_color).inner_margin(if small { 10.0 } else { 18.0 }).rounding(4.0).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt(("doc text", small)).auto_shrink([false, false]).show(ui, |ui| {
                // lines of a length that is easy to read, in the middle of the window
                let w = ui.available_width().min(760.0 * z.max(1.0));
                let side = ((ui.available_width() - w) / 2.0).max(0.0);
                let key = (w as u32, (z * 100.0) as u32);
                if (self.heights.0, self.heights.1) != key || self.heights.2.len() != blocks.len() {
                    self.heights = (key.0, key.1, vec![-1.0; blocks.len()]);
                }
                ui.spacing_mut().item_spacing.y = 5.0 * z;
                let seen = ui.clip_rect().expand(200.0);
                for (i, b) in blocks.iter().enumerate() {
                    let top = ui.cursor().min;
                    // what is out of sight is only left room for: a long book stays quick
                    let h = self.heights.2[i];
                    if goto != Some(i) && (h >= 0.0 && top.y + h < seen.min.y || top.y > seen.max.y) {
                        ui.allocate_space(vec2(w, if h >= 0.0 { h } else { 20.0 * z }));
                        continue;
                    }
                    let r = ui
                        .horizontal_top(|ui| {
                            ui.add_space(side);
                            ui.vertical(|ui| {
                                ui.set_width(w);
                                match b {
                                    Block::Para(p) => paragraph(ui, p, z, &words),
                                    Block::Rule => {
                                        ui.separator();
                                    }
                                    Block::Table(t) => table(ui, t, z, &words, i),
                                    Block::Picture(bytes) => {
                                        let t = self.pictures.entry(i).or_insert_with(|| {
                                            let img = image::load_from_memory(bytes).ok()?;
                                            Some(ui.ctx().load_texture("in a document", crate::docread::to_color(img, 2048), egui::TextureOptions::LINEAR))
                                        });
                                        if let Some(t) = t {
                                            // no bigger than the picture's own dots (on a sharp screen two dots make one
                                            // point), unless zoomed in: stretched further it only gets blurry. A very small one is still
                                            // shown big enough to see
                                            let s = t.size_vec2();
                                            let ppp = ui.ctx().pixels_per_point().max(1.0);
                                            ui.add(egui::Image::new((t.id(), s * (w / s.x).min(900.0 / s.y).min((z / ppp).max(420.0 / s.x)))));
                                        }
                                    }
                                }
                            });
                        })
                        .response;
                    self.heights.2[i] = r.rect.height();
                    if goto == Some(i) {
                        ui.scroll_to_rect(r.rect, Some(egui::Align::Center));
                    }
                }
            });
        });
    }

    fn sheets(&mut self, ui: &mut egui::Ui) {
        let State::Sheets(sheets) = &self.state else { return };
        if sheets.len() > 1 {
            let mut to = self.sheet;
            ui.horizontal_wrapped(|ui| {
                for (i, s) in sheets.iter().enumerate() {
                    ui.selectable_value(&mut to, i, &s.name);
                }
            });
            if to != self.sheet {
                (self.sheet, self.cell) = (to, None);
                self.widths.clear();
                self.hits.0 = "\n".into();
            }
        }
        let Some(s) = sheets.get(self.sheet) else { return };
        let z = self.zoom.max(0.5);
        let font = FontId::proportional(13.0 * z);
        let cols = s.rows.iter().map(Vec::len).max().unwrap_or(0);
        if self.widths.len() != cols {
            let long = |c: usize| s.rows.iter().take(400).filter_map(|r| r.get(c)).map(|t| t.chars().count()).max().unwrap_or(0);
            self.widths = (0..cols).map(|c| (long(c) as f32 * 7.2 + 16.0).clamp(44.0, 320.0)).collect();
        }
        // a long cell is cut off in its place: the one that is clicked is shown in full
        if let Some(t) = self.cell.and_then(|(r, c)| s.rows.get(r)?.get(c)).filter(|t| !t.is_empty()) {
            ui.add(egui::Label::new(t.as_str()).wrap().selectable(true));
        }
        let words: Vec<String> = self.hits.0.split_whitespace().map(str::to_string).collect();
        let h = 22.0 * z;
        let left = 46.0 * z;
        let wide: f32 = left + self.widths.iter().sum::<f32>() * z;
        let (ink, weak, line, mark) = (ui.visuals().text_color(), ui.visuals().weak_text_color(), ui.visuals().widgets.noninteractive.bg_stroke, ui.visuals().selection.bg_fill);
        ui.spacing_mut().item_spacing.y = 0.0;
        let mut area = egui::ScrollArea::both().id_salt(("sheet", self.sheet)).auto_shrink([false, false]);
        if let Some(r) = self.goto.take() {
            area = area.vertical_scroll_offset((r as f32 * h - 80.0).max(0.0));
        }
        let mut picked = None;
        egui::Frame::none().fill(ui.visuals().extreme_bg_color).rounding(4.0).show(ui, |ui| {
            area.show_rows(ui, h, s.rows.len(), |ui, range| {
                for r in range {
                    let (rect, resp) = ui.allocate_exact_size(vec2(wide, h), egui::Sense::click());
                    let p = ui.painter();
                    p.text(rect.left_center() + vec2(left - 8.0, 0.0), Align2::RIGHT_CENTER, (r + 1).to_string(), FontId::proportional(10.5 * z), weak);
                    let mut x = rect.min.x + left;
                    for (c, w) in self.widths.iter().enumerate() {
                        let cell = Rect::from_min_size(pos2(x, rect.min.y), vec2(w * z, h));
                        x += w * z;
                        if !cell.intersects(ui.clip_rect()) {
                            continue;
                        }
                        let t = s.rows[r].get(c).map_or("", |t| t.as_str());
                        let low = if words.is_empty() { String::new() } else { t.to_lowercase() };
                        if self.cell == Some((r, c)) || words.iter().any(|w| low.contains(w.as_str())) {
                            p.rect_filled(cell.shrink(1.0), 2.0, mark.gamma_multiply(0.55));
                        }
                        p.rect_stroke(cell, 0.0, Stroke::new(0.5_f32, line.color));
                        if !t.is_empty() {
                            let short: String = t.chars().take(120).map(|c| if c.is_control() { ' ' } else { c }).collect();
                            p.with_clip_rect(cell.intersect(ui.clip_rect())).text(cell.left_center() + vec2(6.0, 0.0), Align2::LEFT_CENTER, short, font.clone(), ink);
                        }
                        if resp.clicked() && resp.interact_pointer_pos().is_some_and(|p| cell.contains(p)) {
                            picked = Some((r, c));
                        }
                    }
                }
            });
        });
        if picked.is_some() {
            self.cell = picked;
        }
    }
}

fn whole(p: &Para) -> String {
    p.runs.iter().map(|r| r.text.as_str()).collect()
}

/// Where any of these words are in the text. (Letters that change length in lower case are left.)
fn places(t: &str, words: &[String]) -> Vec<(usize, usize)> {
    let low = t.to_lowercase();
    if words.is_empty() || low.len() != t.len() {
        return Vec::new();
    }
    let mut v: Vec<(usize, usize)> = words.iter().flat_map(|w| low.match_indices(w.as_str()).map(|(i, m)| (i, i + m.len()))).filter(|(a, b)| t.is_char_boundary(*a) && t.is_char_boundary(*b)).collect();
    v.sort();
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (a, b) in v {
        match out.last_mut() {
            Some(l) if a <= l.1 => l.1 = l.1.max(b),
            _ => out.push((a, b)),
        }
    }
    out
}

fn paragraph(ui: &mut egui::Ui, p: &Para, z: f32, words: &[String]) {
    let size = z * match p.level {
        0 => 15.0,
        1 => 25.0,
        2 => 21.0,
        3 => 18.0,
        _ => 16.0,
    };
    let bold = crate::look::bold_family(ui.ctx());
    let (ink, strong, mark) = (ui.visuals().text_color(), ui.visuals().strong_text_color(), ui.visuals().selection.bg_fill.gamma_multiply(0.6));
    let mut job = egui::text::LayoutJob::default();
    let found = places(&whole(p), words);
    let mut at = 0;
    for r in &p.runs {
        let heavy = r.bold || p.level > 0;
        let color = if heavy { strong } else { ink };
        let f = egui::TextFormat {
            font_id: FontId::new(size, if heavy { bold.clone() } else { FontFamily::Proportional }),
            color,
            italics: r.italic,
            underline: if r.under { Stroke::new(1.0_f32, color) } else { Stroke::NONE },
            strikethrough: if r.strike { Stroke::new(1.0_f32, color) } else { Stroke::NONE },
            ..Default::default()
        };
        // cut where found words begin and end
        let end = at + r.text.len();
        let mut i = at;
        while i < end {
            let hit = found.iter().find(|(_, b)| *b > i);
            let (to, on) = match hit {
                Some((a, b)) if *a <= i => ((*b).min(end), true),
                Some((a, _)) => ((*a).min(end), false),
                None => (end, false),
            };
            job.append(&r.text[i - at..to - at], 0.0, egui::TextFormat { background: if on { mark } else { Color32::TRANSPARENT }, ..f.clone() });
            i = to;
        }
        at = end;
    }
    if job.text.is_empty() {
        ui.add_space(size * 0.6);
        return;
    }
    if p.level > 0 {
        ui.add_space(size * 0.35);
    }
    let label = egui::Label::new(job).wrap().selectable(true);
    if p.indent > 0 || !p.mark.is_empty() {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let step = 24.0 * z;
            let (r, _) = ui.allocate_exact_size(vec2(step * p.indent.max(1) as f32, size), egui::Sense::hover());
            ui.painter().text(r.right_top(), Align2::RIGHT_TOP, &p.mark, FontId::proportional(size), ink);
            ui.add(label);
        });
    } else {
        match p.align {
            1 => ui.vertical_centered(|ui| ui.add(label)).inner,
            2 => ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| ui.add(label)).inner,
            _ => ui.add(label),
        };
    }
}

fn table(ui: &mut egui::Ui, t: &[Vec<Vec<Para>>], z: f32, words: &[String], salt: usize) {
    let cols = t.iter().map(Vec::len).max().unwrap_or(1).max(1);
    // each column as wide as its longest words ask for, and the long ones share what is left
    let room = ui.available_width() - 10.0 * cols as f32;
    let mut ask = vec![0.0f32; cols];
    // and never narrower than its longest single word, so a word is never broken in two
    let mut word = vec![0.0f32; cols];
    for r in t.iter().take(300) {
        for (i, c) in r.iter().enumerate() {
            let n = c.iter().map(|p| whole(p).chars().count()).max().unwrap_or(0);
            ask[i] = ask[i].max(n as f32 * 7.6 * z + 8.0);
            let w = c.iter().flat_map(|p| whole(p).split_whitespace().map(|w| w.chars().count()).collect::<Vec<_>>()).max().unwrap_or(0);
            word[i] = word[i].max(w as f32 * 7.6 * z + 8.0);
        }
    }
    let even = (room / cols as f32).max(50.0);
    if ask.iter().sum::<f32>() > room {
        let small: f32 = ask.iter().filter(|a| **a <= even).sum();
        let big = ask.iter().filter(|a| **a > even).count().max(1) as f32;
        ask.iter_mut().filter(|a| **a > even).for_each(|a| *a = a.min(((room - small) / big).max(50.0)));
    }
    for (a, w) in ask.iter_mut().zip(&word) {
        *a = a.max(*w);
    }
    let line = ui.visuals().widgets.noninteractive.bg_stroke;
    egui::ScrollArea::horizontal().id_salt(("doc table", salt)).show(ui, |ui| {
        egui::Grid::new(("doc table", salt)).num_columns(cols).spacing([10.0, 6.0]).striped(true).show(ui, |ui| {
            for row in t.iter().take(3000) {
                for (i, c) in row.iter().enumerate() {
                    ui.vertical(|ui| {
                        ui.set_width(ask[i].max(24.0));
                        c.iter().for_each(|p| paragraph(ui, p, z * 0.93, words));
                    });
                }
                ui.end_row();
            }
        });
    });
    let r = ui.min_rect();
    ui.painter().hline(r.x_range(), r.max.y, line);
}

fn turned(i: &egui::ColorImage, right: bool) -> egui::ColorImage {
    let [w, h] = i.size;
    let mut out = egui::ColorImage::new([h, w], Color32::TRANSPARENT);
    for y in 0..h {
        for x in 0..w {
            let (nx, ny) = if right { (h - 1 - y, x) } else { (y, w - 1 - x) };
            out.pixels[ny * h + nx] = i.pixels[y * w + x];
        }
    }
    out
}

/// No bigger than the graphics card takes: every second or third dot is enough then.
fn fitted(i: &egui::ColorImage, most: usize) -> egui::ColorImage {
    let k = i.size[0].max(i.size[1]).div_ceil(most.max(1));
    if k <= 1 {
        return i.clone();
    }
    let (w, h) = (i.size[0] / k, i.size[1] / k);
    let mut out = egui::ColorImage::new([w, h], Color32::TRANSPARENT);
    for y in 0..h {
        for x in 0..w {
            out.pixels[y * w + x] = i.pixels[y * k * i.size[0] + x * k];
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------
// Small pictures of files: the first page of a PDF or document, wherever files are listed

enum Thumb {
    Waiting,
    Page(egui::TextureHandle),
    /// A document begins with these words.
    Words(String),
    /// A recording, with the picture it holds.
    Sound(Arc<(crate::soundlook::Inside, Option<egui::TextureHandle>)>),
    Nothing,
}

static THUMBS: Mutex<Option<HashMap<PathBuf, Thumb>>> = Mutex::new(None);
static ORDERS: std::sync::OnceLock<Mutex<std::sync::mpsc::Sender<(PathBuf, egui::Context)>>> = std::sync::OnceLock::new();

/// Made one at a time, on a thread that waits for more: a page of two hundred PDFs stays quick.
fn order(p: PathBuf, ctx: egui::Context) {
    let tx = ORDERS.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<(PathBuf, egui::Context)>();
        let _ = std::thread::Builder::new().name("thumbs".into()).stack_size(16 << 20).spawn(move || {
            for (p, ctx) in rx {
                let hook = crate::filewords::quiet();
                let t = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| make_thumb(&p, &ctx))).unwrap_or(Thumb::Nothing);
                drop(hook);
                if let Ok(mut m) = THUMBS.lock() {
                    m.get_or_insert_with(HashMap::new).insert(p, t);
                }
                ctx.request_repaint();
            }
        });
        Mutex::new(tx)
    });
    if let Ok(tx) = tx.lock() {
        let _ = tx.send((p, ctx));
    }
}

fn make_thumb(p: &Path, ctx: &egui::Context) -> Thumb {
    let page = |img: egui::ColorImage| Thumb::Page(ctx.load_texture("a small page", img, egui::TextureOptions::LINEAR));
    let small = |i: image::DynamicImage| page(crate::docread::to_color(i, 420));
    let pdf = |b: Vec<u8>| crate::pdfview::first_page(b, 420.0).map_or(Thumb::Nothing, page);
    let name = p.to_string_lossy().to_string();
    if is_pdf(&name) {
        return std::fs::read(p).map_or(Thumb::Nothing, pdf);
    }
    if is_audio(&name) {
        let i = crate::soundlook::Inside::read(p);
        let t = i.picture.as_ref().and_then(|b| image::load_from_memory(b).ok()).map(|i| ctx.load_texture("in a recording", crate::docread::to_color(i, 420), egui::TextureOptions::LINEAR));
        return if i.shape.is_empty() && i.says.is_empty() && i.words.is_empty() && t.is_none() { Thumb::Nothing } else { Thumb::Sound(Arc::new((i, t))) };
    }
    match crate::docread::read(p) {
        Ok(Doc::Pdf(b)) => pdf(b),
        Ok(Doc::Picture(c)) => image::RgbaImage::from_raw(c.size[0] as u32, c.size[1] as u32, c.pixels.iter().flat_map(|c| c.to_srgba_unmultiplied()).collect()).map_or(Thumb::Nothing, |i| small(i.into())),
        Ok(Doc::Text(v)) => {
            let mut t = String::new();
            for b in &v {
                match b {
                    // (a Pages file begins with a picture of its first page)
                    Block::Picture(b) if t.is_empty() => {
                        if let Ok(i) = image::load_from_memory(b) {
                            return small(i);
                        }
                    }
                    Block::Para(p) => {
                        t.push_str(&whole(p));
                        t.push('\n');
                    }
                    Block::Table(r) => r.iter().take(20).for_each(|r| {
                        t.push_str(&r.iter().flatten().map(whole).collect::<Vec<_>>().join("   "));
                        t.push('\n');
                    }),
                    _ => {}
                }
                if t.len() > 1500 {
                    break;
                }
            }
            Thumb::Words(t.chars().take(1500).collect())
        }
        Ok(Doc::Sheets(v)) => Thumb::Words(v.iter().flat_map(|s| &s.rows).take(30).map(|r| r.iter().take(6).cloned().collect::<Vec<_>>().join("   ")).collect::<Vec<_>>().join("\n")),
        Err(_) => Thumb::Nothing,
    }
}

/// What is in a recording, once it was looked at.
pub(crate) fn sound(ctx: &egui::Context, path: &Path) -> Option<Arc<(crate::soundlook::Inside, Option<egui::TextureHandle>)>> {
    let mut m = THUMBS.lock().ok()?;
    let m = m.get_or_insert_with(HashMap::new);
    match m.get(path) {
        Some(Thumb::Sound(s)) => Some(s.clone()),
        Some(_) => None,
        None => {
            if path.is_file() {
                m.insert(path.to_path_buf(), Thumb::Waiting);
                order(path.to_path_buf(), ctx.clone());
            }
            None
        }
    }
}

/// Draw the first page of a kept file in this room. False when there is nothing to draw (yet).
pub(crate) fn thumb(ui: &egui::Ui, room: Rect, file: &str) -> bool {
    if !(is_pdf(file) || is_audio(file) || crate::docread::can_show(file)) || !ui.is_rect_visible(room) {
        return false;
    }
    let path = mfile(file);
    let Ok(mut m) = THUMBS.lock() else { return false };
    let m = m.get_or_insert_with(HashMap::new);
    if m.len() > 500 {
        m.retain(|_, t| matches!(t, Thumb::Waiting));
    }
    match m.get(&path) {
        None => {
            let there = path.is_file();
            m.insert(path.clone(), if there { Thumb::Waiting } else { Thumb::Nothing });
            if there {
                order(path, ui.ctx().clone());
            }
            false
        }
        Some(Thumb::Page(t)) => {
            let s = t.size_vec2();
            let at = Rect::from_center_size(room.center(), s * (room.width() / s.x).min(room.height() / s.y));
            ui.painter().rect_filled(at, 1.0, Color32::WHITE);
            ui.painter().image(t.id(), at, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            ui.painter().rect_stroke(at, 1.0, Stroke::new(0.5_f32, Color32::from_gray(130)));
            true
        }
        Some(Thumb::Words(t)) => {
            let at = Rect::from_center_size(room.center(), vec2(8.5, 11.0) * (room.width() / 8.5).min(room.height() / 11.0));
            let p = ui.painter().with_clip_rect(at.intersect(ui.clip_rect()));
            p.rect(at, 1.0, Color32::WHITE, Stroke::new(0.5_f32, Color32::from_gray(130)));
            let edge = at.width() * 0.08;
            let g = p.layout(t.clone(), FontId::proportional((at.width() / 24.0).max(2.5)), Color32::from_gray(50), at.width() - 2.0 * edge);
            p.galley(at.min + vec2(edge, edge), g, Color32::from_gray(50));
            true
        }
        Some(Thumb::Sound(s)) => {
            let v = ui.visuals();
            let p = ui.painter().with_clip_rect(room.intersect(ui.clip_rect()));
            let tall = room.height() > 50.0 && room.width() > 60.0;
            if let Some(t) = &s.1 {
                let z = t.size_vec2();
                let at = Rect::from_center_size(room.center(), z * (room.width() / z.x).min(room.height() / z.y));
                p.image(t.id(), at, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            } else if !s.0.shape.is_empty() {
                let at = if tall { room.shrink2(vec2(4.0, room.height() * 0.24)) } else { room };
                s.0.draw(&p, at, v.hyperlink_color);
            } else {
                return false;
            }
            // how long it is, in the corner
            if tall && s.0.long.is_some() {
                let g = p.layout_no_wrap(s.0.clock(), FontId::proportional(10.5), v.strong_text_color());
                let r = Rect::from_min_size(room.right_bottom() - g.size() - vec2(10.0, 4.0), g.size() + vec2(8.0, 4.0));
                p.rect_filled(r, 4.0, v.window_fill);
                p.galley(r.min + vec2(4.0, 2.0), g, v.strong_text_color());
            }
            true
        }
        Some(_) => false,
    }
}

/// A look at a file beside its details.
pub(crate) struct Peek {
    file: String,
    what: What,
}

enum What {
    Doc(Box<DocView>),
    Pdf(Box<crate::pdfview::PdfView>),
    /// There is nothing to show, and why.
    Nothing(String),
}

impl App {
    /// Open what was asked for, and draw the window of the file that is open.
    pub(crate) fn doc_window(&mut self, ctx: &egui::Context) {
        let asked = ASKED.lock().ok().and_then(|mut a| a.take());
        if let Some((p, title, find)) = asked {
            if is_pdf(&p.to_string_lossy()) {
                self.x.pdf_req = Some((p, title));
            } else if is_audio(&p.to_string_lossy()) {
                self.x.player = Some(crate::audioplay::Player::new(p, &title));
            } else {
                let mut d = DocView::new(ctx, p, &title, &find);
                // (the pictures to go through, unless something else was opened since)
                if let Some((v, i)) = self.x.slides.as_ref().filter(|(v, i)| v.get(*i).is_some_and(|x| mfile(&x.0) == d.path)) {
                    d.nav = Some((*i, v.len()));
                }
                self.x.doc = crate::winframe::some("doc", d);
            }
        }
        if self.x.player.as_mut().is_some_and(|p| !p.show(ctx)) {
            self.x.player = None;
        }
        let Some(d) = self.x.doc.as_mut() else { return };
        if let Some(b) = d.take_pdf() {
            match crate::pdfview::PdfView::from_bytes(b, &d.path, &d.title) {
                Ok(v) => {
                    self.x.pdf = crate::winframe::some("pdf", v);
                    self.x.doc = None;
                    return;
                }
                Err(e) => d.state = State::Failed(e),
            }
        }
        // (Escape closes it, once nothing is being typed)
        let esc = ctx.memory(|m| m.focused().is_none()) && ctx.input(|i| i.key_pressed(egui::Key::Escape));
        if !d.show(ctx) || esc {
            self.x.doc = None;
            self.x.slides = None;
        } else if d.step != 0 {
            if let Some((v, i)) = self.x.slides.as_mut().filter(|x| !x.0.is_empty()) {
                *i = (*i as i64 + d.step as i64).rem_euclid(v.len() as i64) as usize;
                let nav = Some((*i, v.len()));
                let mut next = DocView::new(ctx, mfile(&v[*i].0), &v[*i].1, "");
                next.nav = nav;
                self.x.doc = crate::winframe::some("doc", next);
            }
        }
    }

    /// The look at a kept file beside its details. A double click opens it.
    pub(crate) fn peek(&mut self, ui: &mut egui::Ui, file: &str, title: &str, find: &str) {
        let tr = crate::i18n::tr;
        if self.x.peek.as_ref().map(|p| p.file.as_str()) != Some(file) {
            let p = mfile(file);
            let what = if !p.is_file() {
                What::Nothing(tr("The file is not in the media folder.").into())
            } else if is_pdf(file) {
                crate::pdfview::PdfView::open(&p, title).map_or_else(What::Nothing, |v| What::Pdf(Box::new(v)))
            } else if crate::docread::can_show(file) {
                What::Doc(Box::new(DocView::new(ui.ctx(), p, title, find)))
            } else {
                What::Nothing(tr("There is no preview for this kind of file.").into())
            };
            self.x.peek = Some(Peek { file: file.to_string(), what });
        }
        let Some(p) = self.x.peek.as_mut() else { return };
        let mut pdf = None;
        if let What::Doc(d) = &mut p.what {
            if let Some(b) = d.take_pdf() {
                pdf = Some(crate::pdfview::PdfView::from_bytes(b, &d.path, title).map_or_else(What::Nothing, |v| What::Pdf(Box::new(v))));
            }
        }
        if let Some(w) = pdf {
            p.what = w;
        }
        let room = ui.available_rect_before_wrap();
        match &mut p.what {
            What::Doc(d) => {
                if d.find != find {
                    d.find = find.to_string();
                }
                d.inside(ui, true);
            }
            What::Pdf(v) => v.small(ui),
            What::Nothing(_) if is_audio(file) => {
                let s = sound(ui.ctx(), &mfile(file));
                if s.is_some() {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(460.0), 190.0), Sense::hover());
                    ui.painter().rect_filled(r, 6.0, ui.visuals().faint_bg_color);
                    thumb(ui, r.shrink(8.0), file);
                }
                let play = ui.button(RichText::new(tr("Play")).size(16.0)).on_hover_text(tr("It keeps playing while you type out what is said")).clicked();
                if let Some(s) = s {
                    ui.add_space(4.0);
                    s.0.show(ui, (ui.available_height() - 60.0).max(120.0));
                }
                if play {
                    open(file, title, "");
                }
            }
            What::Nothing(e) => {
                ui.label(RichText::new(e.as_str()).weak());
            }
        }
        // (looked at rather than sensed, so the words can still be selected and the pages turned)
        let twice = ui.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary));
        let buttons = room.with_max_y(room.min.y + 24.0);
        let on_buttons = matches!(p.what, What::Pdf(_)) && ui.rect_contains_pointer(buttons);
        if twice && ui.rect_contains_pointer(room) && !on_buttons {
            open(file, title, find);
        }
    }
}
