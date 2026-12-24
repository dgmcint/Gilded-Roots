//! The window's own size: remembered while the window is an ordinary one, so that after filling the
//! screen it goes back to the size and place it had before, even when Gilded Roots was opened
//! already filling the screen (the system then has no earlier size to go back to).

use super::*;

/// A place on the screen and the size inside the frame, in the system's own points (so that they
/// still hold after the text size is changed).
type Spot = (egui::Pos2, egui::Vec2);

/// How the window is at the moment.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Now {
    spot: Spot,
    screen: egui::Vec2,
    max: bool,
    full: bool,
    minimized: bool,
}

impl Now {
    fn of(ctx: &egui::Context) -> Option<Now> {
        let z = ctx.zoom_factor();
        ctx.input(|i| {
            let v = i.viewport();
            let (inner, outer) = (v.inner_rect?, v.outer_rect?);
            Some(Now {
                spot: ((outer.min.to_vec2() * z).to_pos2(), inner.size() * z),
                screen: v.monitor_size.map_or(vec2(1440.0, 900.0), |m| m * z),
                max: v.maximized.unwrap_or(false),
                full: v.fullscreen.unwrap_or(false),
                minimized: v.minimized.unwrap_or(false),
            })
        })
    }

    /// Fills the screen with the menu bar showing. The Mac does not always say so itself.
    fn filled(&self) -> bool {
        !self.full && (self.max || !small(self.spot.1, self.screen))
    }
}

fn small(s: egui::Vec2, screen: egui::Vec2) -> bool {
    s.x < screen.x * 0.97 || s.y < screen.y * 0.88
}

/// What to ask of the system.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Ask {
    Full(bool),
    Max(bool),
    Size(egui::Vec2),
    At(egui::Pos2),
}

/// How the window should end up.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Goal {
    Filled,
    Own(Spot),
}

#[derive(Default)]
pub(crate) struct WinSize {
    /// The last ordinary size and place.
    own: Option<Spot>,
    /// A size just seen, taken as the window's own once it has stayed the same a moment (the
    /// window passes through many sizes as it grows or shrinks).
    seen: Option<(Spot, f64)>,
    /// Whether it filled the screen before it went to full screen.
    was_filled: bool,
    was_full: bool,
    /// Where it is going, since when, and how often it was asked for. Looked at again once the
    /// system has finished its own animation.
    goal: Option<(Goal, f64, u8)>,
}

/// How long the system takes to grow or shrink a window.
const SETTLE: f64 = 0.45;

impl WinSize {
    /// Each frame: note the window's size while it is an ordinary one, and see it to its goal.
    fn step(&mut self, v: Now, t: f64) -> Vec<Ask> {
        if v.full {
            // another way into full screen drops what was asked before, unless it is on its way out
            if !self.was_full {
                self.goal = None;
            }
            self.was_full = true;
            self.seen = None;
            return Vec::new();
        }
        if v.minimized {
            self.seen = None;
            return Vec::new();
        }
        if std::mem::take(&mut self.was_full) {
            // out of full screen: as it was before that, whatever the system makes of it
            let before = if self.was_filled { Some(Goal::Filled) } else { self.own.map(Goal::Own) };
            self.goal = self.goal.map(|g| g.0).or(before).map(|g| (g, t, 0));
            self.seen = None;
        }
        if let Some((goal, since, tries)) = self.goal {
            if t - since < SETTLE {
                return Vec::new();
            }
            let ask = match goal {
                Goal::Filled if v.filled() => vec![],
                Goal::Filled => vec![Ask::Max(true)],
                Goal::Own(_) if v.max => vec![Ask::Max(false)],
                Goal::Own(o) if (v.spot.0 - o.0).length() < 2.5 && (v.spot.1 - o.1).length() < 2.5 => vec![],
                Goal::Own(o) => vec![Ask::Size(o.1), Ask::At(o.0)],
            };
            if ask.is_empty() || tries >= 3 {
                self.goal = None;
                self.was_filled = v.filled();
                return Vec::new();
            }
            self.goal = Some((goal, t, tries + 1));
            return ask;
        }
        self.was_filled = v.filled();
        if v.filled() {
            self.seen = None;
            return Vec::new();
        }
        match self.seen {
            Some((s, when)) if s == v.spot => {
                if t - when > 0.6 {
                    self.own = Some(v.spot);
                }
            }
            _ => self.seen = Some((v.spot, t)),
        }
        Vec::new()
    }

    /// It filled the screen when it was last closed: it should again, if the system forgot.
    pub(crate) fn start_filled(&mut self, t: f64) {
        self.goal = Some((Goal::Filled, t, 0));
    }

    /// Something is still being waited for.
    fn waiting(&self) -> bool {
        self.goal.is_some() || self.seen.is_some_and(|s| Some(s.0) != self.own)
    }

    /// Fill the screen, or back to the size and place it had, also from full screen.
    fn toggle(&mut self, v: Now, kept: Option<[f32; 2]>, t: f64) -> Ask {
        if v.full || v.filled() {
            self.goal = Some((Goal::Own(back_to(self.own, kept, v.screen)), t, 0));
            return if v.full { Ask::Full(false) } else { Ask::Max(false) };
        }
        // halfway back to its own size, that size stays the one to go back to
        if self.goal.is_none() {
            self.own = Some(v.spot);
        }
        self.goal = Some((Goal::Filled, t, 0));
        Ask::Max(true)
    }

    /// For the next start: the ordinary size, and whether it fills the screen.
    pub(crate) fn to_keep(&self, ctx: &egui::Context) -> Option<([f32; 2], bool)> {
        let v = Now::of(ctx)?;
        let big = if v.full { self.was_filled } else { v.filled() };
        let size = if v.full || big { self.own.map(|o| o.1) } else { Some(v.spot.1) };
        size.map(|s| ([s.x, s.y], big))
    }
}

/// Whether the window is larger than its own size: it fills the screen, or is in full screen.
pub(crate) fn filled(ctx: &egui::Context) -> bool {
    Now::of(ctx).is_some_and(|v| v.full || v.filled())
}

/// The View menu's words for it, here and in the Mac menu bar.
pub(crate) fn fill_label(filled: bool) -> &'static str {
    if filled { crate::i18n::tr("Back to the size it was before") } else { crate::i18n::tr("Fill the screen (keep the menu bar)") }
}

/// Where the window goes back to: its own last size, or the one kept from last time, or most of
/// the screen when neither is known or they fill the screen themselves.
fn back_to(own: Option<Spot>, kept: Option<[f32; 2]>, screen: egui::Vec2) -> Spot {
    if let Some(o) = own.filter(|o| small(o.1, screen)) {
        return o;
    }
    let size = kept.map(|k| vec2(k[0], k[1])).filter(|s| small(*s, screen)).unwrap_or(vec2((screen.x * 0.85).clamp(800.0, 1800.0), (screen.y * 0.85).clamp(560.0, 1200.0)));
    (pos2((screen.x - size.x) / 2.0, ((screen.y - size.y) / 2.0).max(24.0)), size)
}

fn send(ctx: &egui::Context, ask: Ask) {
    use egui::ViewportCommand as C;
    let z = ctx.zoom_factor();
    ctx.send_viewport_cmd(match ask {
        Ask::Full(on) => C::Fullscreen(on),
        Ask::Max(on) => C::Maximized(on),
        Ask::Size(s) => C::InnerSize(s / z),
        Ask::At(p) => C::OuterPosition((p.to_vec2() / z).to_pos2()),
    });
    ctx.request_repaint_after(std::time::Duration::from_millis(100));
}

impl App {
    /// Each frame: keep track of the window's size.
    pub(crate) fn note_window_size(&mut self, ctx: &egui::Context) {
        let Some(v) = Now::of(ctx) else { return };
        for a in self.x.win_size.step(v, ctx.input(|i| i.time)) {
            send(ctx, a);
        }
        if self.x.win_size.waiting() {
            ctx.request_repaint_after(std::time::Duration::from_millis(150));
        }
    }

    /// View > Fill the screen, or back to the size and place the window had before.
    pub(crate) fn toggle_fill(&mut self, ctx: &egui::Context) {
        if let Some(v) = Now::of(ctx) {
            let ask = self.x.win_size.toggle(v, self.settings.win, ctx.input(|i| i.time));
            send(ctx, ask);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: egui::Vec2 = vec2(2560.0, 1440.0);

    #[test]
    fn the_window_goes_back_to_the_size_it_had() {
        let own = (pos2(100.0, 80.0), vec2(1300.0, 900.0));
        assert_eq!(back_to(Some(own), Some([1000.0, 700.0]), SCREEN), own, "the size before, not an older one");
        // opened already filling the screen: the size kept from last time, in the middle
        assert_eq!(back_to(None, Some([1000.0, 700.0]), SCREEN), (pos2(780.0, 370.0), vec2(1000.0, 700.0)));
        // nothing known, or a size as large as the screen: most of the screen
        for own in [None, Some((pos2(0.0, 25.0), vec2(2560.0, 1390.0)))] {
            let (at, size) = back_to(own, None, SCREEN);
            assert_eq!(size, vec2(1800.0, 1200.0));
            assert!(at.x > 0.0 && at.y >= 24.0);
        }
    }

    /// A Mac window as the window library handles it, its odd ways included: it keeps its own
    /// idea of whether the window is zoomed, which a double click on the title does not change,
    /// and puts that back on leaving full screen.
    struct Mac {
        spot: Spot,
        user: Spot,
        thinks_zoomed: bool,
        /// Full screen, and what it was before.
        full: Option<Spot>,
        /// Whether the system says so when the window is zoomed.
        tells: bool,
        app: WinSize,
        t: f64,
    }

    const BIG: Spot = (pos2(0.0, 25.0), vec2(2560.0, 1387.0));

    impl Mac {
        fn now(&self) -> Now {
            Now { spot: self.spot, screen: SCREEN, max: self.tells && self.full.is_none() && self.spot == BIG, full: self.full.is_some(), minimized: false }
        }
        fn zoom(&mut self) {
            if self.spot == BIG {
                self.spot = self.user;
            } else {
                self.user = self.spot;
                self.spot = BIG;
            }
        }
        fn set_max(&mut self, on: bool) {
            if self.now().max == on {
                return;
            }
            self.thinks_zoomed = on;
            if self.full.is_none() {
                self.zoom();
            }
        }
        fn set_full(&mut self, on: bool) {
            if on == self.full.is_some() {
                return;
            }
            if on {
                self.full = Some(self.spot);
                self.spot = (pos2(0.0, 0.0), SCREEN);
            } else {
                self.spot = self.full.take().unwrap();
                self.set_max(self.thinks_zoomed);
            }
        }
        fn ask(&mut self, a: Ask) {
            assert!(self.full.is_none() || a == Ask::Full(false), "{a:?} in full screen");
            match a {
                Ask::Full(on) => self.set_full(on),
                Ask::Max(on) => self.set_max(on),
                Ask::Size(s) => self.spot.1 = s,
                Ask::At(p) => self.spot.0 = p,
            }
        }
        fn wait(&mut self, secs: f64) {
            let end = self.t + secs;
            while self.t < end {
                self.t += 0.1;
                for a in self.app.step(self.now(), self.t) {
                    self.ask(a);
                }
            }
        }
        fn menu(&mut self) {
            let a = self.app.toggle(self.now(), Some([1000.0, 700.0]), self.t);
            self.ask(a);
        }
    }

    #[test]
    fn every_order_of_filling_and_full_screen_comes_back() {
        for tells in [true, false] {
            let mut seed = 7_u32;
            let mut rnd = |n: u32| {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                seed % n
            };
            for round in 0..3000 {
                let start = (pos2(120.0, 90.0), vec2(1300.0, 900.0));
                let opened_big = round % 3 == 0;
                let mut m = Mac { spot: if opened_big { BIG } else { start }, user: start, thinks_zoomed: opened_big, full: None, tells, app: WinSize::default(), t: 0.0 };
                m.wait(1.5);
                // what a person would expect: their own size, whether it is filled, in full screen
                let mut own = if opened_big { back_to(None, Some([1000.0, 700.0]), SCREEN) } else { start };
                let (mut big, mut full) = (opened_big, false);
                let mut did = vec![];
                for _ in 0..8 {
                    let op = rnd(4);
                    did.push(op);
                    match op {
                        0 => {
                            m.menu();
                            big = !(big || full);
                            full = false;
                        }
                        1 => {
                            m.set_full(!full);
                            full = !full;
                        }
                        // a double click on the title: only for an ordinary window, or back again
                        2 if !full && !big => {
                            m.zoom();
                            big = true;
                        }
                        3 if !full && !big => {
                            own = (pos2(50.0 + rnd(300) as f32, 60.0 + rnd(200) as f32), vec2(900.0 + rnd(900) as f32, 600.0 + rnd(500) as f32));
                            m.spot = own;
                        }
                        _ => {}
                    }
                    m.wait(2.5);
                    assert_eq!(m.full.is_some(), full, "{did:?}");
                    if !full {
                        let want = if big { BIG } else { own };
                        assert!((m.spot.0 - want.0).length() < 3.0 && (m.spot.1 - want.1).length() < 3.0, "tells {tells}, big first {opened_big}, {did:?}: {:?}, not {want:?}", m.spot);
                    }
                }
            }
        }
    }

    #[test]
    fn a_change_of_text_size_does_not_change_the_window() {
        let ctx = egui::Context::default();
        let mut input = egui::RawInput::default();
        let v = input.viewports.entry(egui::ViewportId::ROOT).or_default();
        v.native_pixels_per_point = Some(1.0);
        v.inner_rect = Some(Rect::from_min_size(pos2(50.0, 88.0), vec2(1000.0, 800.0)));
        v.outer_rect = Some(Rect::from_min_size(pos2(50.0, 60.0), vec2(1000.0, 828.0)));
        ctx.set_zoom_factor(1.25);
        let mut got = None;
        for _ in 0..2 {
            let _ = ctx.run(input.clone(), |c| got = Now::of(c));
        }
        assert_eq!(got.unwrap().spot, (pos2(62.5, 75.0), vec2(1250.0, 1000.0)));
    }
}
