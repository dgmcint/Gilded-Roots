//! The windows inside Gilded Roots, with the buttons people expect at the top right: minimize,
//! expand (or back to its size) and close. Built on egui's own window, whose title bar has only an
//! arrow and an X. A minimized window waits as a small bar at the bottom left, and comes back when
//! it is clicked or asked for again from a menu.

use super::*;
use std::cell::RefCell;

thread_local! {
    /// Windows just asked for from a menu, a button or a shortcut (see `ask`).
    static ASKED: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    /// Those that are minimized.
    static SMALL: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
}

/// To open a window: `self.x.notepad_open = ask("notepad_open")`. If it is open already, it comes to
/// the front, and back if it was minimized. Always true.
pub(crate) fn ask(name: &'static str) -> bool {
    ASKED.with_borrow_mut(|v| {
        if !v.contains(&name) {
            v.push(name);
        }
    });
    true
}

/// The same for a window that is open while something is set.
pub(crate) fn some<T>(name: &'static str, v: T) -> Option<T> {
    ask(name);
    Some(v)
}

/// For a key that opens a window and closes it again: a minimized one comes back instead.
pub(crate) fn toggle(name: &'static str, open: bool) -> bool {
    if open && !SMALL.with_borrow(|v| v.contains(&name)) { false } else { ask(name) }
}

fn was_asked(name: &str) -> bool {
    ASKED.with_borrow_mut(|v| v.iter().position(|n| *n == name).map(|i| v.swap_remove(i)).is_some())
}

/// How a window is being shown, kept while it is open.
#[derive(Clone, Copy, Default)]
struct State {
    small: bool,
    /// Filling the program's window; where it was before.
    big: Option<Rect>,
    /// Its place and size are to be put back, and for how many frames more: egui keeps a window on
    /// the screen by the size it had, so the place is right only once the size is.
    back: Option<(Rect, u8)>,
    /// When it was last shown, to start afresh after it was closed.
    seen: u64,
}

/// The size of the buttons, and the room each takes.
const BTN: f32 = 14.0;
const STEP: f32 = 24.0;
const BAR: egui::Vec2 = vec2(220.0, 28.0);

#[derive(Clone, Copy, PartialEq)]
enum Sign {
    Minimize,
    Expand,
    Restore,
    Close,
}

pub(crate) struct Win<'o> {
    name: &'static str,
    title: egui::WidgetText,
    id: egui::Id,
    inner: egui::Window<'static>,
    open: Option<&'o mut bool>,
    pivot: Align2,
    resizable: bool,
    can_minimize: bool,
    title_bar: bool,
}

pub(crate) fn new<'o>(name: &'static str, title: impl Into<egui::WidgetText>) -> Win<'o> {
    let title = title.into();
    Win { name, id: egui::Id::new(title.text()), inner: egui::Window::new(title.clone()).collapsible(false), title, open: None, pivot: Align2::LEFT_TOP, resizable: true, can_minimize: true, title_bar: true }
}

impl<'o> Win<'o> {
    fn with(mut self, f: impl FnOnce(egui::Window<'static>) -> egui::Window<'static>) -> Self {
        self.inner = f(self.inner);
        self
    }

    pub(crate) fn id(mut self, id: egui::Id) -> Self {
        self.id = id;
        self.with(|w| w.id(id))
    }

    pub(crate) fn open(mut self, open: &'o mut bool) -> Self {
        self.open = Some(open);
        self
    }

    /// Not to be minimized: a question to answer before going on.
    pub(crate) fn collapsible(mut self, on: bool) -> Self {
        self.can_minimize = on;
        self
    }

    pub(crate) fn resizable(mut self, on: bool) -> Self {
        self.resizable = on;
        self.with(|w| w.resizable(on))
    }

    pub(crate) fn title_bar(mut self, on: bool) -> Self {
        self.title_bar = on;
        self.with(|w| w.title_bar(on))
    }

    pub(crate) fn pivot(mut self, p: Align2) -> Self {
        self.pivot = p;
        self.with(|w| w.pivot(p))
    }

    pub(crate) fn default_pos(self, p: impl Into<egui::Pos2>) -> Self {
        self.with(|w| w.default_pos(p))
    }

    pub(crate) fn default_size(self, s: impl Into<egui::Vec2>) -> Self {
        self.with(|w| w.default_size(s))
    }

    pub(crate) fn default_width(self, x: f32) -> Self {
        self.with(|w| w.default_width(x))
    }

    pub(crate) fn min_width(self, x: f32) -> Self {
        self.with(|w| w.min_width(x))
    }

    pub(crate) fn fixed_size(mut self, s: impl Into<egui::Vec2>) -> Self {
        self.resizable = false;
        self.with(|w| w.fixed_size(s))
    }

    pub(crate) fn anchor(self, a: Align2, off: impl Into<egui::Vec2>) -> Self {
        self.with(|w| w.anchor(a, off))
    }

    pub(crate) fn frame(self, f: egui::Frame) -> Self {
        self.with(|w| w.frame(f))
    }

    pub(crate) fn order(self, o: egui::Order) -> Self {
        self.with(|w| w.order(o))
    }

    pub(crate) fn show<R>(self, ctx: &egui::Context, add: impl FnOnce(&mut egui::Ui) -> R) -> Option<egui::InnerResponse<Option<R>>> {
        let Win { name, title, id, mut inner, open, pivot, resizable, can_minimize, title_bar } = self;
        if matches!(open, Some(false)) {
            return None;
        }
        if !title_bar {
            return inner.show(ctx, add);
        }
        let key = id.with("winframe");
        let now = ctx.cumulative_pass_nr();
        let mut st: State = ctx.data(|d| d.get_temp(key)).unwrap_or_default();
        let asked = was_asked(name);
        if now > st.seen + 2 {
            // closed since: it opens again at its ordinary size
            st = State { back: st.big.map(|r| (r, 2)).or(st.back), ..Default::default() };
        }
        st.seen = now;
        if asked {
            st.small = false;
        }
        SMALL.with_borrow_mut(|v| {
            v.retain(|n| *n != name);
            if st.small {
                v.push(name);
            }
        });
        if st.small {
            let (back, close) = bar(ctx, id, &title, open.is_some());
            if back {
                st.small = false;
                ctx.request_repaint();
            }
            ctx.data_mut(|d| d.insert_temp(key, st));
            if close {
                if let Some(o) = open {
                    *o = false;
                }
            }
            return None;
        }

        let can_expand = resizable && can_minimize;
        let n = open.is_some() as usize + can_minimize as usize + can_expand as usize;
        let style = ctx.style();
        let edge = style.spacing.window_margin;
        // the title is in the middle, so it needs the same room on both sides
        let title_size = title_size(ctx, &title);
        let need = title_size.x + 2.0 * (n as f32 * STEP + 4.0);
        let mut fill = None;
        if st.big.is_some() {
            let all = ctx.screen_rect().shrink(5.0);
            // the title's own height, and egui's space under it
            let bar_h = title_size.y.max(style.spacing.interact_size.y) + edge.top + edge.bottom;
            let size = (all.size() - vec2(edge.left + edge.right, bar_h + edge.top + edge.bottom)).max(vec2(80.0, 60.0));
            inner = inner.pivot(Align2::LEFT_TOP).current_pos(all.min).fixed_size(size).movable(false);
            fill = Some(size);
        } else if let Some((r, left)) = st.back.take() {
            st.back = (left > 1).then_some((r, left - 1));
            // the size kept is the inside's
            inner = inner.current_pos(pivot.pos_in_rect(&r));
            if let Some(s) = ctx.data(|d| d.get_temp::<egui::Vec2>(key.with("size"))) {
                inner = inner.default_size(s).min_size(s).max_size(s);
            }
            ctx.request_repaint();
        }
        let free = fill.is_none();
        let out = inner.show(ctx, |ui| {
            // a window moves by its title only: a drag that lands on nothing inside it does nothing
            ui.interact(ui.max_rect().expand(6.0), key.with("inside"), Sense::drag());
            match fill {
                Some(s) => ui.set_min_size(s),
                None => ui.set_min_width(need),
            }
            if free && resizable {
                // what to come back to, should it be expanded
                let s = ui.available_size_before_wrap();
                ui.data_mut(|d| d.insert_temp(key.with("size"), s));
            }
            add(ui)
        })?;
        let layer = out.response.layer_id;
        if asked {
            ctx.move_to_top(layer);
        }

        // the buttons, over the title bar
        let r = out.response.rect;
        let h = 2.0 * edge.top + title_size.y.max(style.spacing.interact_size.y);
        let top = Rect::from_min_size(r.min, vec2(r.width(), h));
        let mut ui = egui::Ui::new(ctx.clone(), layer, id.with("winframe_ui"), egui::UiBuilder::new().max_rect(top));
        let mut x = top.max.x - STEP * 0.5 - 4.0;
        let mut put = |ui: &mut egui::Ui, s: Sign| {
            let c = pos2(x, top.center().y);
            x -= STEP;
            button(ui, id, c, s)
        };
        let mut shut = false;
        if open.is_some() && put(&mut ui, Sign::Close) {
            shut = true;
        }
        let mut turn = can_expand && put(&mut ui, if st.big.is_some() { Sign::Restore } else { Sign::Expand });
        if can_minimize && put(&mut ui, Sign::Minimize) {
            st.small = true;
            ctx.request_repaint();
        }
        if can_expand {
            // a double click on the title does the same
            let mid = Rect::from_min_max(pos2(top.min.x + 8.0, top.min.y + 5.0), pos2(top.max.x - n as f32 * STEP - 8.0, top.max.y));
            turn |= ctx.input(|i| i.pointer.button_double_clicked(egui::PointerButton::Primary) && i.pointer.interact_pos().is_some_and(|p| mid.contains(p) && ctx.layer_id_at(p) == Some(layer)));
        }
        if turn {
            match st.big.take() {
                Some(r) => st.back = Some((r, 2)),
                None => st.big = Some(r),
            }
            ctx.request_repaint();
        }
        ctx.data_mut(|d| d.insert_temp(key, st));
        if shut {
            if let Some(o) = open {
                *o = false;
            }
        }
        Some(out)
    }
}

fn title_size(ctx: &egui::Context, title: &egui::WidgetText) -> egui::Vec2 {
    let job = title.clone().into_layout_job(&ctx.style(), egui::FontSelection::Default, egui::Align::Center);
    ctx.fonts(|f| f.layout_job(job)).size()
}

fn button(ui: &mut egui::Ui, id: egui::Id, c: egui::Pos2, s: Sign) -> bool {
    let tr = crate::i18n::tr;
    let label = match s {
        Sign::Minimize => tr("Minimize"),
        Sign::Expand => tr("Expand"),
        Sign::Restore => tr("Back to its size"),
        Sign::Close => tr("Close"),
    };
    let r = Rect::from_center_size(c, vec2(STEP - 2.0, 20.0));
    let resp = ui.interact(r, id.with(("winframe_button", if s == Sign::Restore { Sign::Expand as u8 } else { s as u8 })), Sense::click());
    crate::views::speak(&resp, label);
    let v = ui.visuals();
    let mut ink = v.text_color();
    if resp.hovered() || resp.has_focus() {
        let back = if s == Sign::Close { Color32::from_rgb(200, 52, 44) } else { v.widgets.hovered.weak_bg_fill };
        if s == Sign::Close {
            ink = Color32::WHITE;
        }
        ui.painter().rect_filled(r, 4.0, back);
    }
    let line = Stroke::new(1.4_f32, ink);
    let k = Rect::from_center_size(c, vec2(BTN - 4.0, BTN - 4.0));
    let p = ui.painter();
    match s {
        Sign::Minimize => {
            p.line_segment([pos2(k.min.x, c.y + 0.5), pos2(k.max.x, c.y + 0.5)], line);
        }
        Sign::Expand => {
            p.rect_stroke(k, 1.5, line);
        }
        Sign::Restore => {
            let front = Rect::from_min_max(k.min + vec2(0.0, 2.5), k.max - vec2(2.5, 0.0));
            p.rect_stroke(front, 1.0, line);
            p.add(egui::Shape::line(vec![pos2(k.min.x + 2.5, k.min.y + 0.5), pos2(k.max.x, k.min.y + 0.5), pos2(k.max.x, k.max.y - 2.5)], line));
        }
        Sign::Close => {
            p.line_segment([k.left_top(), k.right_bottom()], line);
            p.line_segment([k.right_top(), k.left_bottom()], line);
        }
    }
    resp.on_hover_text(label).clicked()
}

/// A minimized window: its title on a small bar at the bottom left, beside the others. Gives
/// whether to bring it back, and whether to close it.
fn bar(ctx: &egui::Context, id: egui::Id, title: &egui::WidgetText, can_close: bool) -> (bool, bool) {
    // its place among those minimized; ones that have come back or closed make room
    let list = egui::Id::new("winframe_bars");
    let now = ctx.cumulative_pass_nr();
    let mut v: Vec<(egui::Id, u64)> = ctx.data(|d| d.get_temp(list)).unwrap_or_default();
    v.retain(|b| now <= b.1 + 2);
    let at = match v.iter_mut().position(|b| b.0 == id) {
        Some(i) => {
            v[i].1 = now;
            i
        }
        None => {
            v.push((id, now));
            v.len() - 1
        }
    };
    ctx.data_mut(|d| d.insert_temp(list, v));
    let screen = ctx.screen_rect();
    let per_row = (((screen.width() - 12.0) / (BAR.x + 6.0)).floor() as usize).max(1);
    let min = pos2(screen.min.x + 8.0 + (at % per_row) as f32 * (BAR.x + 6.0), screen.max.y - 34.0 - BAR.y - (at / per_row) as f32 * (BAR.y + 5.0));
    let (mut back, mut close) = (false, false);
    egui::Area::new(id.with("winframe_bar")).order(egui::Order::Foreground).fixed_pos(min).constrain(false).show(ctx, |ui| {
        let (r, resp) = ui.allocate_exact_size(BAR, Sense::click());
        let v = ui.visuals().clone();
        let fill = if resp.hovered() { v.widgets.hovered.weak_bg_fill } else { v.window_fill };
        ui.painter().add(egui::epaint::Shadow { offset: vec2(1.0, 3.0), blur: 8.0, spread: 0.0, color: Color32::from_black_alpha(70) }.as_shape(r, 6.0));
        ui.painter().rect(r, 6.0, fill, v.window_stroke);
        let mut job = egui::text::LayoutJob::simple_singleline(title.text().to_string(), FontId::proportional(13.0), v.text_color());
        job.wrap = egui::text::TextWrapping::truncate_at_width(r.width() - if can_close { 40.0 } else { 20.0 });
        let g = ui.fonts(|f| f.layout_job(job));
        ui.painter().galley(pos2(r.min.x + 10.0, r.center().y - g.size().y / 2.0), g, v.text_color());
        crate::views::speak(&resp, title.text());
        close = can_close && button(ui, id.with("bar"), pos2(r.max.x - 15.0, r.center().y), Sign::Close);
        back = resp.on_hover_text(crate::i18n::trf("Open {}", &["Open ", ""], &[title.text().to_string()])).clicked() && !close;
    });
    (back, close)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: egui::Vec2 = vec2(1000.0, 700.0);

    fn frame(ctx: &egui::Context, open: &mut bool, title: &str, events: Vec<egui::Event>) -> Option<Rect> {
        let mut r = None;
        let _ = ctx.run(egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), SCREEN)), events, ..Default::default() }, |ctx| {
            r = new("test_open", title.to_string()).id(egui::Id::new("t")).open(open).default_size([400.0, 300.0]).default_pos([100.0, 100.0]).show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| ui.label("Hello"));
            }).map(|o| o.response.rect);
        });
        r
    }

    fn click(ctx: &egui::Context, open: &mut bool, p: egui::Pos2) -> Option<Rect> {
        let b = |pressed| egui::Event::PointerButton { pos: p, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        frame(ctx, open, "A window", vec![egui::Event::PointerMoved(p)]);
        frame(ctx, open, "A window", vec![b(true)]);
        frame(ctx, open, "A window", vec![b(false)]);
        frame(ctx, open, "A window", vec![egui::Event::PointerGone]);
        for _ in 0..3 {
            frame(ctx, open, "A window", vec![]);
        }
        frame(ctx, open, "A window", vec![])
    }

    /// The middle of the button this many from the right.
    fn at(r: Rect, n: f32) -> egui::Pos2 {
        pos2(r.max.x - STEP * 0.5 - 4.0 - n * STEP, r.min.y + 13.0)
    }

    #[test]
    fn expands_and_goes_back_minimizes_and_comes_back_and_closes() {
        let ctx = egui::Context::default();
        let mut open = true;
        for _ in 0..4 {
            frame(&ctx, &mut open, "A window", vec![]);
        }
        let was = frame(&ctx, &mut open, "A window", vec![]).unwrap();
        // expand: it fills the program's window
        let big = click(&ctx, &mut open, at(was, 1.0)).unwrap();
        assert!(big.width() > 980.0 && big.height() > 670.0 && big.max.y <= 700.0 && big.max.x <= 1000.0, "{big:?}");
        // and back to just where it was
        let back = click(&ctx, &mut open, at(big, 1.0)).unwrap();
        assert!((back.min - was.min).length() < 2.0 && (back.size() - was.size()).length() < 3.0, "{was:?} {back:?}");
        // minimize: only the bar is left; a click on it brings the window back
        assert_eq!(click(&ctx, &mut open, at(back, 2.0)), None);
        assert!(open);
        let again = click(&ctx, &mut open, pos2(60.0, SCREEN.y - 34.0 - 14.0)).unwrap();
        assert!((again.min - was.min).length() < 2.0);
        // so does asking for it from a menu
        assert_eq!(click(&ctx, &mut open, at(again, 2.0)), None);
        assert!(ask("test_open"));
        assert!(frame(&ctx, &mut open, "A window", vec![]).is_some());
        // close
        click(&ctx, &mut open, at(again, 0.0));
        assert!(!open);
    }

    #[test]
    fn one_closed_while_expanded_opens_at_its_ordinary_size() {
        let ctx = egui::Context::default();
        let mut open = true;
        for _ in 0..4 {
            frame(&ctx, &mut open, "A window", vec![]);
        }
        let was = frame(&ctx, &mut open, "A window", vec![]).unwrap();
        let big = click(&ctx, &mut open, at(was, 1.0)).unwrap();
        click(&ctx, &mut open, at(big, 0.0));
        assert!(!open);
        for _ in 0..4 {
            let _ = ctx.run(Default::default(), |_| {});
        }
        open = true;
        for _ in 0..3 {
            frame(&ctx, &mut open, "A window", vec![]);
        }
        let r = frame(&ctx, &mut open, "A window", vec![]).unwrap();
        assert!((r.size() - was.size()).length() < 3.0, "{was:?} {r:?}");
    }
}
