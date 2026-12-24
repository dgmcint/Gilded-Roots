//! The built-in PDF viewer. Pages are drawn by `hayro` (pure Rust, no outside programs) on a
//! background thread, so a large page never freezes the window.

use super::*;
use hayro::hayro_interpret::InterpreterSettings;
use hayro::hayro_syntax::Pdf;
use hayro::{render, PixmapSettings, RenderCache, RenderSettings};
use std::sync::mpsc::{channel, Receiver};

type Rendered = Result<(usize, egui::ColorImage), String>;

pub struct PdfView {
    pub path: PathBuf,
    pub title: String,
    bytes: Arc<Vec<u8>>,
    pub pages: usize,
    pub page: usize,
    /// 0 = fit to the window width; otherwise a zoom factor (1.0 = actual size).
    pub zoom: f32,
    /// Size of each page in PDF points, for working out the zoom.
    sizes: Vec<(f32, f32)>,
    tex: Option<(usize, u32, egui::TextureHandle)>,
    job: Option<(usize, u32, Receiver<Rendered>)>,
    pub error: Option<String>,
}

/// Draw one page at `scale` (pixels per PDF point).
pub fn render_page(bytes: &Arc<Vec<u8>>, page: usize, scale: f32) -> Rendered {
    let pdf = Pdf::new(bytes.clone()).map_err(|e| format!("{:?}", e))?;
    let pages = pdf.pages();
    let p = pages.get(page).ok_or_else(|| "no such page".to_string())?;
    let cache = RenderCache::new();
    let px = render(
        p,
        &cache,
        &InterpreterSettings::default(),
        &RenderSettings::default(),
        &PixmapSettings { x_scale: scale, y_scale: scale, bg_color: hayro::vello_cpu::color::palette::css::WHITE },
    );
    let (w, h) = (px.width() as usize, px.height() as usize);
    Ok((page, egui::ColorImage::from_rgba_premultiplied([w, h], px.data_as_u8_slice())))
}

/// A drawn page at `size`, with its corner on a whole pixel of the screen. A page drawn at just
/// that many pixels then comes out crisp: half a pixel out, and every letter is softened.
pub fn sharp(ui: &mut egui::Ui, tex: &egui::TextureHandle, size: egui::Vec2) -> egui::Response {
    let ppp = ui.ctx().pixels_per_point();
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let exact = tex.size_vec2() / ppp;
    let size = if (exact - size).abs().max_elem() * ppp < 3.0 { exact } else { size };
    let at = (rect.min.to_vec2() * ppp).round() / ppp;
    ui.painter().image(tex.id(), Rect::from_min_size(at.to_pos2(), size), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    resp
}

/// Where on the page it was double-clicked, as parts of its width and height.
pub fn doubled(r: &egui::Response) -> Option<(f32, f32)> {
    let p = r.interact_pointer_pos().filter(|_| r.double_clicked())?;
    Some(((p.x - r.rect.left()) / r.rect.width().max(1.0), (p.y - r.rect.top()) / r.rect.height().max(1.0)))
}

/// The first page, so wide, for a small picture of the file.
pub(crate) fn first_page(b: Vec<u8>, wide: f32) -> Option<egui::ColorImage> {
    let b = Arc::new(b);
    let (w, h) = Pdf::new(b.clone()).ok()?.pages().first()?.render_dimensions();
    render_page(&b, 0, (wide / w.max(h).max(1.0)).clamp(0.02, 3.0)).ok().map(|r| r.1)
}

impl PdfView {
    pub fn open(path: &Path, title: &str) -> Result<PdfView, String> {
        Self::from_bytes(Arc::new(std::fs::read(path).map_err(|e| io_msg(&e))?), path, title)
    }

    /// The same for a PDF that was inside another file, `path`.
    pub(crate) fn from_bytes(bytes: Arc<Vec<u8>>, path: &Path, title: &str) -> Result<PdfView, String> {
        let pdf = Pdf::new(bytes.clone()).map_err(|e| match format!("{:?}", e) {
            s if s.to_lowercase().contains("encrypt") || s.to_lowercase().contains("password") => "This PDF is password-protected, so it can only be opened in your PDF app.".to_string(),
            s => format!("This file could not be read as a PDF ({})", s),
        })?;
        let sizes: Vec<(f32, f32)> = pdf.pages().iter().map(|p| p.render_dimensions()).collect();
        if sizes.is_empty() {
            return Err("This PDF has no pages.".into());
        }
        Ok(PdfView { path: path.to_path_buf(), title: title.to_string(), bytes, pages: sizes.len(), page: 0, zoom: 0.0, sizes, tex: None, job: None, error: None })
    }

    /// Show the viewer. Returns false when the window was closed.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        let mut open = true;
        let title = format!("{}  (page {} of {})", self.title, self.page + 1, self.pages);
        crate::look::window_of("pdf", crate::look::wtitle(title)).id(egui::Id::new("pdf_viewer")).open(&mut open).default_size([760.0, 860.0]).show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(self.page > 0, egui::Button::new(crate::i18n::tr("< Previous"))).clicked() {
                    self.page -= 1;
                }
                let mut shown = (self.page + 1) as u32;
                ui.label(crate::i18n::tr("Page"));
                if ui.add(egui::DragValue::new(&mut shown).range(1..=self.pages as u32)).changed() {
                    self.page = (shown as usize).saturating_sub(1).min(self.pages - 1);
                }
                ui.label(crate::i18n::trf("of {}", &["of ", ""], &[(self.pages).to_string()]));
                if ui.add_enabled(self.page + 1 < self.pages, egui::Button::new(crate::i18n::tr("Next >"))).clicked() {
                    self.page += 1;
                }
                ui.separator();
                if ui.selectable_label(self.zoom == 0.0, crate::i18n::tr("Fit width")).clicked() {
                    self.zoom = 0.0;
                }
                if ui.selectable_label((self.zoom - 1.0).abs() < 0.01, crate::i18n::tr("Actual size")).clicked() {
                    self.zoom = 1.0;
                }
                if ui.button("-").clicked() {
                    self.zoom = (self.current_zoom(ui.available_width()) / 1.25).max(0.25);
                }
                if ui.button("+").clicked() {
                    self.zoom = (self.current_zoom(ui.available_width()) * 1.25).min(5.0);
                }
                ui.label(format!("{:.0}%", self.current_zoom(ui.available_width()) * 100.0));
                ui.separator();
                if ui.button(crate::i18n::tr("Open in my PDF app")).on_hover_text(crate::i18n::tr("To print, search the text or fill in forms")).clicked() {
                    open_path(&self.path);
                }
            });
            // keyboard: arrows and Page Up/Down turn pages when nothing else is typing
            if !ui.ctx().wants_keyboard_input() {
                let (next, prev) = ui.input(|i| (i.key_pressed(egui::Key::PageDown) || i.key_pressed(egui::Key::ArrowRight), i.key_pressed(egui::Key::PageUp) || i.key_pressed(egui::Key::ArrowLeft)));
                if next && self.page + 1 < self.pages {
                    self.page += 1;
                }
                if prev && self.page > 0 {
                    self.page -= 1;
                }
            }
            ui.separator();
            let avail_w = ui.available_width();
            let z = self.current_zoom(avail_w);
            let ppp = ui.ctx().pixels_per_point();
            // render a little sharper than the screen needs, capped so huge pages stay quick
            let scale = (z * ppp).clamp(0.2, 6.0);
            self.draw(ui.ctx(), scale);
            if let Some(e) = &self.error {
                ui.colored_label(Color32::from_rgb(220, 120, 90), e);
                if ui.button(crate::i18n::tr("Open in my PDF app instead")).clicked() {
                    open_path(&self.path);
                }
            }
            let mut flip = false;
            egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
                match &self.tex {
                    Some((p, _, t)) if *p == self.page => {
                        let (pw, ph) = self.sizes[self.page];
                        let size = vec2(pw * z, ph * z);
                        flip = doubled(&sharp(ui, t, size)).is_some();
                    }
                    Some((_, _, t)) => {
                        // the old page stays faintly on screen while the new one is drawn
                        let (pw, ph) = self.sizes[self.page];
                        ui.add(egui::Image::new((t.id(), vec2(pw * z, ph * z))).tint(Color32::from_white_alpha(90)));
                        ui.spinner();
                    }
                    None if self.error.is_none() => {
                        ui.spinner();
                        ui.label(crate::i18n::tr("Drawing the page..."));
                    }
                    None => {}
                }
            });
            // a double click looks closer, and another goes back
            if flip {
                self.zoom = if self.zoom == 0.0 { (z * 2.0).min(5.0) } else { 0.0 };
            }
        });
        open
    }

    /// One page to fit the room there is, beside the details of the file.
    pub(crate) fn small(&mut self, ui: &mut egui::Ui) {
        if self.pages > 1 {
            ui.horizontal(|ui| {
                if ui.add_enabled(self.page > 0, egui::Button::new("<").small()).clicked() {
                    self.page -= 1;
                }
                ui.label(RichText::new(crate::i18n::trf("Page {} of {}", &["Page ", " of ", ""], &[(self.page + 1).to_string(), self.pages.to_string()])).small());
                if ui.add_enabled(self.page + 1 < self.pages, egui::Button::new(">").small()).clicked() {
                    self.page += 1;
                }
            });
        }
        let (pw, ph) = self.sizes[self.page];
        let room = ui.available_size();
        let z = (room.x / pw.max(1.0)).min(room.y / ph.max(1.0)).clamp(0.05, 3.0);
        // (drawn in steps of size, so dragging the window does not draw it over and over)
        let scale = ((z * ui.ctx().pixels_per_point() * 4.0).ceil() / 4.0).clamp(0.25, 4.0);
        self.draw(ui.ctx(), scale);
        match (&self.tex, &self.error) {
            (Some((p, _, t)), _) if *p == self.page => {
                ui.add(egui::Image::new((t.id(), vec2(pw * z, ph * z))));
            }
            (_, Some(e)) => {
                ui.label(RichText::new(e.as_str()).weak());
            }
            _ => {
                ui.spinner();
            }
        }
    }

    /// Have this page drawn at this scale, on a thread, unless it is already.
    fn draw(&mut self, ctx: &egui::Context, scale: f32) {
        let key = (scale * 100.0) as u32;
        let have = self.tex.as_ref().map(|t| (t.0, t.1)) == Some((self.page, key));
        if !have && self.job.as_ref().map(|j| (j.0, j.1)) != Some((self.page, key)) {
            let (tx, rx) = channel();
            let bytes = self.bytes.clone();
            let page = self.page;
            let ctx2 = ctx.clone();
            std::thread::spawn(move || {
                let r = std::panic::catch_unwind(|| render_page(&bytes, page, scale)).unwrap_or_else(|_| Err("This page could not be drawn.".into()));
                let _ = tx.send(r);
                ctx2.request_repaint();
            });
            self.job = Some((self.page, key, rx));
        }
        if let Some((p, k, rx)) = &self.job {
            if let Ok(r) = rx.try_recv() {
                match r {
                    Ok((_, img)) => {
                        let t = ctx.load_texture(format!("pdf-{}-{}", p, k), img, egui::TextureOptions::LINEAR);
                        self.tex = Some((*p, *k, t));
                        self.error = None;
                    }
                    Err(e) => self.error = Some(e),
                }
                self.job = None;
            }
        }
    }

    fn current_zoom(&self, avail_w: f32) -> f32 {
        if self.zoom > 0.0 {
            return self.zoom;
        }
        let (pw, _) = self.sizes[self.page];
        ((avail_w - 16.0) / pw.max(1.0)).clamp(0.25, 5.0)
    }
}
