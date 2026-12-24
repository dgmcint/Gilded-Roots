//! The window's own size: remembered while the window is an ordinary one, so that after filling the
//! screen it goes back to the size and place it had before, even when Gilded Roots was opened
//! already filling the screen (the system then has no earlier size to go back to).

use super::*;
use std::time::{Duration, Instant};

/// A place on the screen and the size inside the frame.
type Spot = (egui::Pos2, egui::Vec2);

#[derive(Default)]
pub(crate) struct WinSize {
    /// The last ordinary size and place.
    pub(crate) own: Option<Spot>,
    /// A size just seen, taken as the window's own once it has stayed the same a moment (the
    /// window passes through many sizes as it grows or shrinks).
    seen: Option<(Spot, Instant)>,
    /// Going back to it: asked for again once the system has finished its own animation.
    again: Option<(Spot, Instant)>,
}

/// Whether the window fills the screen (with the menu bar still showing).
pub(crate) fn filled(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

/// The View menu's words for it, here and in the Mac menu bar.
pub(crate) fn fill_label(filled: bool) -> &'static str {
    if filled { crate::i18n::tr("Back to the size it was before") } else { crate::i18n::tr("Fill the screen (keep the menu bar)") }
}

/// Where the window goes back to: its own last size, or the one kept from last time, or most of
/// the screen when neither is known or they fill the screen themselves.
fn back_to(own: Option<Spot>, kept: Option<[f32; 2]>, screen: egui::Vec2) -> Spot {
    let small = |s: egui::Vec2| s.x < screen.x * 0.97 || s.y < screen.y * 0.88;
    if let Some(o) = own.filter(|o| small(o.1)) {
        return o;
    }
    let size = kept.map(|k| vec2(k[0], k[1])).filter(|s| small(*s)).unwrap_or(vec2((screen.x * 0.85).clamp(800.0, 1800.0), (screen.y * 0.85).clamp(560.0, 1200.0)));
    (pos2((screen.x - size.x) / 2.0, ((screen.y - size.y) / 2.0).max(24.0)), size)
}

impl App {
    /// Each frame: note the window's size while it is an ordinary one.
    pub(crate) fn note_window_size(&mut self, ctx: &egui::Context) {
        let (inner, outer, max, full, small) = ctx.input(|i| {
            let v = i.viewport();
            (v.inner_rect, v.outer_rect, v.maximized.unwrap_or(false), v.fullscreen.unwrap_or(false), v.minimized.unwrap_or(false))
        });
        let w = &mut self.x.win_size;
        if let Some((spot, when)) = w.again {
            if when.elapsed() > Duration::from_millis(450) {
                w.again = None;
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(spot.1));
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(spot.0));
            }
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }
        let (Some(inner), Some(outer), false, false, false) = (inner, outer, max, full, small) else {
            w.seen = None;
            return;
        };
        let now = (outer.min, inner.size());
        match w.seen {
            Some((s, when)) if s == now => {
                if when.elapsed() > Duration::from_millis(600) {
                    w.own = Some(now);
                }
            }
            _ => {
                w.seen = Some((now, Instant::now()));
                ctx.request_repaint_after(Duration::from_millis(700));
            }
        }
    }

    /// View > Fill the screen, or back to the size and place the window had before.
    pub(crate) fn toggle_fill(&mut self, ctx: &egui::Context) {
        let (inner, outer, screen) = ctx.input(|i| (i.viewport().inner_rect, i.viewport().outer_rect, i.viewport().monitor_size.unwrap_or(vec2(1440.0, 900.0))));
        if filled(ctx) {
            let spot = back_to(self.x.win_size.own, self.settings.win, screen);
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(spot.1));
            ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(spot.0));
            self.x.win_size.again = Some((spot, Instant::now()));
            ctx.request_repaint_after(Duration::from_millis(100));
        } else {
            if let (Some(i), Some(o)) = (inner, outer) {
                self.x.win_size.own = Some((o.min, i.size()));
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_window_goes_back_to_the_size_it_had() {
        let screen = vec2(2560.0, 1440.0);
        let own = (pos2(100.0, 80.0), vec2(1300.0, 900.0));
        assert_eq!(back_to(Some(own), Some([1000.0, 700.0]), screen), own, "the size before, not an older one");
        // opened already filling the screen: the size kept from last time, in the middle
        assert_eq!(back_to(None, Some([1000.0, 700.0]), screen), (pos2(780.0, 370.0), vec2(1000.0, 700.0)));
        // nothing known, or a size as large as the screen: most of the screen
        for own in [None, Some((pos2(0.0, 25.0), vec2(2560.0, 1390.0)))] {
            let (at, size) = back_to(own, None, screen);
            assert_eq!(size, vec2(1800.0, 1200.0));
            assert!(at.x > 0.0 && at.y >= 24.0);
        }
    }

    #[test]
    fn filling_the_screen_remembers_the_size_first() {
        let mut app = App::for_test(crate::sample::sample_family());
        let ctx = egui::Context::default();
        let mut input = egui::RawInput::default();
        let v = input.viewports.entry(egui::ViewportId::ROOT).or_default();
        v.inner_rect = Some(Rect::from_min_size(pos2(50.0, 88.0), vec2(1200.0, 800.0)));
        v.outer_rect = Some(Rect::from_min_size(pos2(50.0, 60.0), vec2(1200.0, 828.0)));
        v.maximized = Some(false);
        let _ = ctx.run(input, |c| app.toggle_fill(c));
        assert_eq!(app.x.win_size.own, Some((pos2(50.0, 60.0), vec2(1200.0, 800.0))));
    }
}
