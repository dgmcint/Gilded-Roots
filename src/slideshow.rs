//! Slideshow: photos shown one at a time over the whole window, moving on by themselves or with
//! the arrow keys. Started from a person's photos, a person's Memories or an album.

use super::*;

/// A slideshow that is playing: the pictures (file, caption), where it is, and whether it moves on.
#[derive(Clone, Default)]
pub(crate) struct Slideshow {
    pub(crate) slides: Vec<(String, String)>,
    pub(crate) at: usize,
    pub(crate) playing: bool,
    /// Seconds each picture shows.
    pub(crate) secs: f64,
    /// When the picture now showing came up.
    pub(crate) shown_at: f64,
}

/// The pictures among some media, as slides: only photos kept as files, each once, in order.
pub(crate) fn slides_from(media: &[Media]) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    media
        .iter()
        .filter(|m| !m.file.is_empty() && is_image(&m.file) && seen.insert(m.file.clone()))
        .map(|m| (m.file.clone(), if m.caption.trim().is_empty() { plain_name(&m.name) } else { m.caption.trim().to_string() }))
        .collect()
}

/// A file name as a caption: without its ending, and with _ shown as spaces ("1980_Christmas_08.png"
/// becomes "1980 Christmas 08").
pub(crate) fn plain_name(n: &str) -> String {
    let n = n.trim();
    let stem = match n.rsplit_once('.') {
        Some((a, e)) if !a.is_empty() && e.len() <= 4 && e.chars().all(|c| c.is_ascii_alphanumeric()) => a,
        _ => n,
    };
    stem.replace('_', " ")
}

impl Slideshow {
    pub(crate) fn new(slides: Vec<(String, String)>, start: usize) -> Option<Slideshow> {
        if slides.is_empty() {
            return None;
        }
        let at = start.min(slides.len() - 1);
        Some(Slideshow { slides, at, playing: true, secs: 5.0, shown_at: 0.0 })
    }
    /// Moves by `d` pictures, going round at the ends.
    pub(crate) fn step(&mut self, d: isize, now: f64) {
        let n = self.slides.len() as isize;
        self.at = (((self.at as isize + d) % n + n) % n) as usize;
        self.shown_at = now;
    }
}

impl App {
    /// Starts a slideshow of these pictures; says so when there are none.
    pub(crate) fn start_slideshow(&mut self, slides: Vec<(String, String)>, start: usize) {
        match Slideshow::new(slides, start) {
            Some(s) => self.x.slideshow = Some(s),
            None => self.status = crate::i18n::tr("No photos to show.").to_string(),
        }
    }

    pub(crate) fn slideshow_window(&mut self, ctx: &egui::Context) {
        let Some(mut s) = self.x.slideshow.take() else { return };
        let now = ctx.input(|i| i.time);
        if s.shown_at == 0.0 {
            s.shown_at = now;
        }
        let mut close = false;
        ctx.input(|i| {
            if i.key_pressed(egui::Key::Escape) {
                close = true;
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                s.step(1, now);
            }
            if i.key_pressed(egui::Key::ArrowLeft) {
                s.step(-1, now);
            }
            if i.key_pressed(egui::Key::Space) {
                s.playing = !s.playing;
                s.shown_at = now;
            }
        });
        if s.playing && now - s.shown_at >= s.secs && s.slides.len() > 1 {
            s.step(1, now);
        }
        if s.playing {
            ctx.request_repaint_after(std::time::Duration::from_millis(200));
        }
        let tr = crate::i18n::tr;
        let screen = ctx.screen_rect();
        egui::Area::new(egui::Id::new("slideshow")).order(egui::Order::Foreground).fixed_pos(screen.min).show(ctx, |ui| {
            ui.set_min_size(screen.size());
            ui.painter().rect_filled(screen, 0.0, Color32::from_gray(8));
            let (file, caption) = s.slides[s.at].clone();
            let room = Rect::from_min_max(screen.min + vec2(24.0, 24.0), screen.max - vec2(24.0, 96.0));
            let img = egui::Image::new(img_uri(&mfile(&file))).max_size(room.size()).maintain_aspect_ratio(true);
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(room).layout(egui::Layout::centered_and_justified(egui::Direction::TopDown)), |ui| {
                let r = ui.add(img.sense(Sense::click()));
                // a click on the picture moves on
                if r.clicked() {
                    s.step(1, now);
                }
            });
            let bar = Rect::from_min_max(pos2(screen.min.x, screen.max.y - 92.0), screen.max);
            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(bar.shrink(10.0)), |ui| {
                ui.vertical_centered(|ui| {
                    let light = Color32::from_gray(230);
                    if !caption.is_empty() {
                        ui.label(RichText::new(&caption).size(18.0).color(light));
                    }
                    ui.horizontal(|ui| {
                        let w = 520.0;
                        ui.add_space(((ui.available_width() - w) / 2.0).max(0.0));
                        if ui.button(tr("< Previous")).clicked() {
                            s.step(-1, now);
                        }
                        let play = if s.playing { tr("Pause") } else { tr("Play") };
                        if ui.button(play).on_hover_text(tr("Space bar")).clicked() {
                            s.playing = !s.playing;
                            s.shown_at = now;
                        }
                        if ui.button(tr("Next >")).clicked() {
                            s.step(1, now);
                        }
                        ui.label(RichText::new(crate::i18n::trf("{} of {}", &["", " of ", ""], &[(s.at + 1).to_string(), s.slides.len().to_string()])).color(light));
                        egui::ComboBox::from_id_salt("slide_secs").selected_text(crate::i18n::trf("{} seconds", &["", " seconds"], &[s.secs.to_string()])).width(110.0).show_ui(ui, |ui| {
                            for v in [3.0, 5.0, 8.0, 12.0] {
                                if ui.selectable_label(s.secs == v, crate::i18n::trf("{} seconds", &["", " seconds"], &[v.to_string()])).clicked() {
                                    s.secs = v;
                                }
                            }
                        });
                        if ui.button(tr("Close (Esc)")).clicked() {
                            close = true;
                        }
                    });
                });
            });
        });
        if !close {
            self.x.slideshow = Some(s);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_slideshow_takes_each_photo_once_and_goes_round() {
        let m = |f: &str, c: &str| Media { file: f.into(), caption: c.into(), ..Default::default() };
        let slides = slides_from(&[m("a.jpg", "Ann"), m("letter.pdf", ""), m("b.png", ""), m("a.jpg", "again")]);
        assert_eq!(slides.len(), 2);
        assert_eq!(slides[0].1, "Ann");
        let mut s = Slideshow::new(slides, 9).unwrap();
        assert_eq!(s.at, 1);
        s.step(1, 1.0);
        assert_eq!(s.at, 0);
        s.step(-1, 2.0);
        assert_eq!(s.at, 1);
        assert!(Slideshow::new(Vec::new(), 0).is_none());
        assert_eq!(plain_name("1980_Christmas_08.png"), "1980 Christmas 08");
        assert_eq!(plain_name("Mr. Smith"), "Mr. Smith");
    }
}
