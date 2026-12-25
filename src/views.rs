//! The main screens: menus, navigation, pedigree and family views, charts.

use super::*;

fn pan_id(key: impl std::hash::Hash) -> egui::Id {
    egui::Id::new(("hand_pan", key))
}

/// A chart on a canvas that fills the rest of the window, as on the genealogy websites: drag
/// anywhere on it to move the chart (a click on a person still goes to them), or use the scroll wheel or
/// trackpad. The chart starts centred, and stays where it is put until another person is chosen
/// or the zoom changes (the key holds both). `add` draws the chart from the child's top-left.
/// Returns the canvas rectangle.
/// Where a chart starts, in from the left so the floating toolbar does not cover it.
pub(crate) const CHART_LEFT: f32 = 70.0;
/// The room a chart leaves across the window when fitted: the toolbar's space at the left and
/// a margin at the right, so nothing runs off the edge.
pub(crate) const FIT_SPARE: f32 = CHART_LEFT + 36.0;

/// Put the chart back where it starts (as Centre on the side toolbar does).
pub(crate) fn recentre(ctx: &egui::Context) {
    let id = egui::Id::new("recentre");
    ctx.data_mut(|d| {
        let n = d.get_temp::<u32>(id).unwrap_or(0);
        d.insert_temp(id, n.wrapping_add(1));
    });
}
/// A chart much taller than the window opens with this height of it in the middle, not at its top.
pub(crate) fn open_at(ui: &egui::Ui, key: impl std::hash::Hash, tall: f32, y: f32) {
    let round = ui.ctx().data(|d| d.get_temp::<u32>(egui::Id::new("recentre"))).unwrap_or(0);
    let id = pan_id((key, round));
    let view = ui.available_rect_before_wrap().height();
    if tall > view && ui.ctx().data(|d| d.get_temp::<egui::Vec2>(id)).is_none() {
        ui.ctx().data_mut(|d| d.insert_temp(id, vec2(0.0, view / 2.0 - 8.0 - y)));
    }
}


/// How far the charts move for the mouse or trackpad, in hundredths.
pub(crate) static CHART_SPEED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(100);
/// "Hold the chart still": no dragging or pinching; scrolling goes only as far as the chart's edges.
pub(crate) static CHART_HOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Where a held chart is after scrolling by `by`, one way across or down: like a page, it stops at
/// its edges, and doesn't move at all when it fits. `at` is how far it is moved now, `lo` and `hi`
/// how far it may be.
fn held_scroll(at: f32, by: f32, chart: (f32, f32), view: (f32, f32)) -> f32 {
    let lo = (view.1 - 8.0 - chart.1).min(0.0).min(at);
    let hi = (view.0 + 8.0 - chart.0).max(0.0).max(at);
    (at + by).clamp(lo, hi)
}

fn chart_speed() -> f32 {
    CHART_SPEED.load(Ordering::Relaxed) as f32 / 100.0
}

/// Pinching, or the wheel with Ctrl or Cmd, at the speed chosen for the charts.
pub(crate) fn chart_pinch(ui: &egui::Ui) -> f32 {
    if CHART_HOLD.load(Ordering::Relaxed) {
        return 1.0;
    }
    ui.input(|i| i.zoom_delta()).powf(chart_speed())
}

pub(crate) fn chart_canvas(ui: &mut egui::Ui, key: impl std::hash::Hash, size: egui::Vec2, add: impl FnOnce(&mut egui::Ui)) -> Rect {
    // Centre (on the side toolbar) starts every chart afresh
    let round = ui.ctx().data(|d| d.get_temp::<u32>(egui::Id::new("recentre"))).unwrap_or(0);
    let id = pan_id((key, round));
    let view = ui.available_rect_before_wrap();
    // under the chart: boxes keep their clicks, and a drag that starts anywhere moves the chart
    let bg = ui.interact(view, id.with("bg"), Sense::drag());
    let mut pan = ui.ctx().data(|d| d.get_temp::<egui::Vec2>(id)).unwrap_or(egui::Vec2::ZERO);
    let mut moved = false;
    let speed = chart_speed();
    let held = CHART_HOLD.load(Ordering::Relaxed);
    if bg.dragged() && !held {
        // (a drag keeps to the pointer, whatever the speed)
        pan += bg.drag_delta();
        moved = true;
    }
    // at the left, centred from top to bottom while it fits (otherwise from the top)
    let base = pos2(view.min.x + CHART_LEFT, if size.y < view.height() { view.center().y - size.y / 2.0 } else { view.min.y + 8.0 });
    let clamp = |pan: &mut egui::Vec2| {
        let chart = Rect::from_min_size(base, size);
        let keep = 80.0;
        let (lo_x, hi_x) = (view.min.x + keep - chart.max.x, view.max.x - keep - chart.min.x);
        let (lo_y, hi_y) = (view.min.y + keep - chart.max.y, view.max.y - keep - chart.min.y);
        pan.x = pan.x.max(lo_x).min(hi_x.max(lo_x));
        pan.y = pan.y.max(lo_y).min(hi_y.max(lo_y));
    };
    clamp(&mut pan);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_size(base + pan, size)));
    child.set_clip_rect(view.intersect(ui.clip_rect()));
    let panel_id = egui::Id::new("ped_family_panel_rect");
    ui.ctx().data_mut(|d| d.remove::<Rect>(panel_id));
    add(&mut child);
    // the scroll wheel or trackpad moves the chart (after the chart, so a list inside it that
    // scrolls, such as Siblings, keeps the scrolling for itself). Over the family panel under the
    // main card the chart stays still, even when its list has come to the end
    let over_panel = ui.ctx().data(|d| d.get_temp::<Rect>(panel_id)).is_some_and(|r| ui.rect_contains_pointer(r.intersect(view)));
    if over_panel {
        ui.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
    } else if ui.rect_contains_pointer(view) {
        let sd = ui.input(|i| i.smooth_scroll_delta);
        if sd != egui::Vec2::ZERO {
            if held {
                pan.x = held_scroll(pan.x, sd.x * speed, (base.x, base.x + size.x), (view.min.x, view.max.x));
                pan.y = held_scroll(pan.y, sd.y * speed, (base.y, base.y + size.y), (view.min.y, view.max.y));
            } else {
                pan += sd * speed;
            }
            moved = true;
            ui.input_mut(|i| i.smooth_scroll_delta = egui::Vec2::ZERO);
        }
    }
    if bg.dragged() && !held {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    }
    if moved {
        clamp(&mut pan);
        ui.ctx().data_mut(|d| d.insert_temp(id, pan));
    }
    ui.allocate_rect(view, Sense::hover());
    view
}

impl App {
    /// The panel fastened under the main person's card, the card's own width: Spouse & children
    /// and Siblings, each opening and closing with a click (both open at first) and staying as
    /// they are from person to person.
    pub(crate) fn family_panel(&self, ui: &mut egui::Ui, card: Rect, w: f32, id: u32, label_sc: String, label_sib: String, act: &mut Option<Action>) {
        // either part can be turned off in the floating toolbar's options
        let (show_sc, show_sib) = (self.settings.ped_family, self.settings.ped_siblings);
        if !show_sc && !show_sib {
            return;
        }
        let r = Rect::from_min_size(pos2(card.min.x, card.max.y + 2.0), vec2(w, 4000.0));
        let shown = ui.allocate_new_ui(egui::UiBuilder::new().max_rect(r), |ui| {
            egui::Frame::popup(ui.style()).rounding(egui::Rounding { nw: 2.0, ne: 2.0, sw: 8.0, se: 8.0 }).inner_margin(8.0).show(ui, |ui| {
                // exactly the card's width, so it never reaches the lines to the parents; long
                // names are cut short, and a long list scrolls inside its own part
                ui.set_width(w - 16.0);
                ui.set_max_width(w - 16.0);
                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Truncate);
                ui.spacing_mut().item_spacing.y = 1.0;
                // the names and Add entries as even rows, the full width, like a menu: no box
                // round each one, only a highlight under the pointer
                ui.style_mut().visuals.button_frame = false;
                ui.spacing_mut().button_padding = vec2(6.0, 3.0);
                // "Show all" lets a long list run to its full length (and back)
                let all_id = egui::Id::new("ped_list_all");
                let mut all = ui.ctx().data(|d| d.get_temp::<bool>(all_id)).unwrap_or(false);
                let (h_sc, h_sib) = if all { (f32::INFINITY, f32::INFINITY) } else { (190.0, 150.0) };
                let mut long = false;
                if show_sc {
                    egui::CollapsingHeader::new(RichText::new(label_sc).strong()).id_salt("ped_sc").default_open(true).show(ui, |ui| {
                        let o = egui::ScrollArea::vertical().id_salt("ped_sc_list").max_height(h_sc).show(ui, |ui| ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| self.spouse_children_menu(ui, id, act)));
                        long |= o.content_size.y > 190.0;
                    });
                }
                if show_sib {
                    egui::CollapsingHeader::new(RichText::new(label_sib).strong()).id_salt("ped_sib").default_open(true).show(ui, |ui| {
                        let o = egui::ScrollArea::vertical().id_salt("ped_sib_list").max_height(h_sib).show(ui, |ui| ui.with_layout(egui::Layout::top_down_justified(egui::Align::LEFT), |ui| self.siblings_menu(ui, id, act)));
                        long |= o.content_size.y > 150.0;
                    });
                }
                if long || all {
                    ui.add_space(5.0);
                }
                if (long || all)
                    && ui.link(RichText::new(if all { crate::i18n::tr("Show fewer") } else { crate::i18n::tr("Show all") }).small()).clicked() {
                        all = !all;
                        ui.ctx().data_mut(|d| d.insert_temp(all_id, all));
                    }
            })
            .response
            .rect
        });
        // so the chart under it does not move while the pointer is over the panel
        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("ped_family_panel_rect"), shown.inner));
    }
}

impl App {
    /// The floating toolbar down the left of a chart: put it back in its place, the home person,
    /// bigger, smaller, fit and print. Turned on and off in Settings > Toolbars (or View). While it is on, it is the one
    /// place for the zoom.
    pub(crate) fn float_bar(&self, ui: &mut egui::Ui, view: Rect, act: &mut Option<Action>) {
        if !self.settings.float_tb {
            return;
        }
        use crate::toolbar::{paint_icon, Icon};
        let z = self.zoom();
        let tr = crate::i18n::tr;
        let opts_id = egui::Id::new("float_bar_options");
        let opts_open = ui.memory(|m| m.is_popup_open(opts_id));
        let trees_id = egui::Id::new("float_bar_trees");
        let trees_open = ui.memory(|m| m.is_popup_open(trees_id));
        let items: [(Option<Icon>, bool, String); 11] = [
            (Some(Icon::Tree), trees_open, tr("Choose the tree: pedigree, fan chart, hourglass, descendants, first ancestor, father's or mother's line").to_string()),
            (Some(Icon::Centre), false, tr("Put the chart back in its place").to_string()),
            (Some(Icon::Home), false, tr("Go to the home person").to_string()),
            (None, false, String::new()),
            (Some(Icon::ZoomIn), false, tr("Bigger").to_string()),
            (Some(Icon::ZoomOut), false, tr("Smaller").to_string()),
            (Some(Icon::Fit), false, tr("Fit the whole chart in the window").to_string()),
            (None, false, String::new()),
            (Some(Icon::Print), false, tr("Print this chart, or save it as a PDF").to_string()),
            (None, false, String::new()),
            (Some(Icon::Options), opts_open, tr("What the chart shows, light or dark, full screen").to_string()),
        ];
        let size = 34.0;
        let h: f32 = items.iter().map(|(i, _, _)| if i.is_some() { size } else { 9.0 }).sum::<f32>() + 12.0;
        let r = Rect::from_min_size(pos2(view.min.x + 10.0, view.min.y + 12.0), vec2(size + 12.0, h));
        let v = ui.visuals().clone();
        let fill = if v.dark_mode { Color32::from_rgba_premultiplied(40, 42, 46, 235) } else { Color32::from_rgba_premultiplied(250, 250, 252, 240) };
        let p = ui.painter().clone().with_clip_rect(view);
        p.add(egui::Shape::from(v.popup_shadow.as_shape(r, 10.0)));
        p.rect_filled(r, 10.0, fill);
        p.rect(r, 10.0, Color32::TRANSPARENT, v.widgets.noninteractive.bg_stroke);
        let mut y = r.min.y + 6.0;
        for (k, (icon, on, tip)) in items.iter().enumerate() {
            let Some(icon) = icon else {
                p.line_segment([pos2(r.min.x + 9.0, y + 4.0), pos2(r.max.x - 9.0, y + 4.0)], v.widgets.noninteractive.bg_stroke);
                y += 9.0;
                continue;
            };
            let b = Rect::from_min_size(pos2(r.min.x + 6.0, y), vec2(size, size));
            let resp = ui.interact(b, egui::Id::new(("float_bar", k)), Sense::click()).on_hover_text(tip.as_str());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tip.as_str()));
            if *on {
                p.rect_filled(b.shrink(1.0), 7.0, v.selection.bg_fill);
            } else if resp.hovered() {
                p.rect_filled(b.shrink(1.0), 7.0, v.widgets.hovered.weak_bg_fill);
            }
            let ink = if *on { v.selection.stroke.color } else { v.text_color() };
            paint_icon(&p, b.shrink(9.0), *icon, ink);
            if resp.clicked() {
                *act = match icon {
                    Icon::ZoomIn => Some(Action::SetZoom((z + if z >= 0.6 { 0.1 } else { 0.05 }).min(1.8))),
                    Icon::ZoomOut => Some(Action::SetZoom((z - if z > 0.65 { 0.1 } else { 0.05 }).max(0.25))),
                    Icon::Fit => Some(Action::Fit),
                    Icon::Home => Some(Action::GoHome),
                    Icon::Print => Some(Action::PrintWindow),
                    Icon::Options => {
                        ui.memory_mut(|m| m.toggle_popup(opts_id));
                        None
                    }
                    Icon::Tree => {
                        ui.memory_mut(|m| m.toggle_popup(trees_id));
                        None
                    }
                    Icon::Centre => {
                        let id = egui::Id::new("recentre");
                        ui.ctx().data_mut(|d| {
                            let n = d.get_temp::<u32>(id).unwrap_or(0);
                            d.insert_temp(id, n.wrapping_add(1));
                        });
                        None
                    }
                    _ => None,
                };
            }
            if *icon == Icon::Tree {
                let mut a = None;
                egui::popup::popup_above_or_below_widget(ui, trees_id, &resp, egui::AboveOrBelow::Below, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                    ui.set_min_width(240.0);
                    self.tree_view_list(ui, &mut a);
                });
                if a.is_some() {
                    *act = a;
                }
            }
            if *icon == Icon::Options {
                let mut a = None;
                egui::popup::popup_above_or_below_widget(ui, opts_id, &resp, egui::AboveOrBelow::Below, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                    ui.set_min_width(260.0);
                    self.chart_options(ui, &mut a);
                });
                if a.is_some() {
                    *act = a;
                }
            }
            y += size;
        }
    }

    /// A person's sets of parents (birth, adoptive, step...), the one the charts show picked;
    /// choosing another shows that one instead.
    pub(crate) fn which_parents(&self, ui: &mut egui::Ui, id: u32, act: &mut Option<Action>) {
        let shown = self.db.famc(id);
        for f in self.db.parent_families(id) {
            let Some(fm) = self.db.fams.get(&f) else { continue };
            let bio = rel_is_bio(&fm.rel_to(id, true)) && rel_is_bio(&fm.rel_to(id, false));
            let names: Vec<String> = [fm.h, fm.w].into_iter().flatten().filter(|x| self.db.people.contains_key(x)).map(|x| self.db.label(x)).collect();
            let who = if names.is_empty() { crate::i18n::tr("(no names)").to_string() } else { names.join(" & ") };
            let label = format!("{}: {}", if bio { crate::i18n::tr("Birth parents") } else { crate::i18n::tr("Other parents") }, who);
            if ui.selectable_label(shown == Some(f), label).clicked() {
                *act = Some(Action::ShowParentsFor(id, f));
                ui.close_menu();
                ui.memory_mut(|m| m.close_popup());
            }
        }
    }

    /// The small marks on a pedigree card, sitting on its top edge: two rings when the person
    /// married more than once, a fork when they have other parents (adoptive, step...). Pointing
    /// at one says what it means; clicking the fork chooses which parents the chart shows.
    pub(crate) fn card_marks(&self, ui: &mut egui::Ui, painter: &egui::Painter, rect: Rect, id: u32, ix: &crate::model::Idx, act: &mut Option<Action>) {
        if !self.settings.ped_marks {
            return;
        }
        let n_par = self.db.parent_families_ix(ix, id).len();
        let n_sp = self.db.fams_of_ix(ix, id).len();
        if n_par < 2 && n_sp < 2 {
            return;
        }
        let v = ui.visuals().clone();
        let (fill, ink) = (v.widgets.inactive.bg_fill, v.text_color());
        let edge = v.widgets.noninteractive.bg_stroke;
        let mut x = rect.min.x + 12.0;
        for (k, on) in [(0u8, n_sp >= 2), (1, n_par >= 2)] {
            if !on {
                continue;
            }
            let pill = Rect::from_min_size(pos2(x, rect.min.y - 8.0), vec2(28.0, 16.0));
            x += 32.0;
            let r = ui.interact(pill, egui::Id::new(("card_mark", id, k)), Sense::click());
            if k == 0 {
                speak(&r, &crate::i18n::trf("Married more than once ({} marriages)", &["Married more than once (", " marriages)"], &[n_sp.to_string()]));
            } else {
                speak(&r, crate::i18n::tr("Has other parents (adoptive, step...). Click to choose which the chart shows"));
            }
            painter.rect(pill, 8.0, if r.hovered() { v.widgets.hovered.weak_bg_fill } else { fill }, edge);
            let c = pill.center();
            let st = Stroke::new(1.5_f32, ink);
            if k == 0 {
                painter.circle_stroke(c - vec2(3.2, 0.0), 4.4, st);
                painter.circle_stroke(c + vec2(3.2, 0.0), 4.4, st);
                r.on_hover_text(crate::i18n::trf("Married more than once ({} marriages)", &["Married more than once (", " marriages)"], &[n_sp.to_string()]));
            } else {
                painter.add(egui::Shape::line(vec![c + vec2(-8.0, 0.0), c + vec2(-1.5, 0.0), c + vec2(6.5, -4.5)], st));
                painter.line_segment([c + vec2(-1.5, 0.0), c + vec2(6.5, 4.5)], st);
                let pid = egui::Id::new(("card_mark_pop", id));
                let r = r.on_hover_text(crate::i18n::tr("Has other parents (adoptive, step...). Click to choose which the chart shows"));
                if r.clicked() {
                    ui.memory_mut(|m| m.toggle_popup(pid));
                }
                egui::popup_below_widget(ui, pid, &r, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                    ui.set_min_width(260.0);
                    self.which_parents(ui, id, act);
                });
            }
        }
    }

    /// The floating toolbar's options: what the pedigree shows under the main person and on its
    /// cards, light or dark, full screen with only the chart, the tree at a glance and Settings.
    fn chart_options(&self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let tr = crate::i18n::tr;
        let s = &self.settings;
        ui.label(RichText::new(tr("Show on the pedigree")).strong());
        for (k, on, label, tip) in [
            (0u8, s.ped_family, tr("Spouses and children"), tr("Under the main person: their marriages and children")),
            (1, s.ped_siblings, tr("Brothers and sisters"), tr("Under the main person: their brothers and sisters")),
            (2, s.ped_marks, tr("Other parents and marriages"), tr("A small mark on a card when the person has adoptive or other parents, or more than one marriage")),
        ] {
            let mut v = on;
            if ui.checkbox(&mut v, label).on_hover_text(tip).changed() {
                *act = Some(Action::ChartShow(k, v));
            }
        }
        ui.separator();
        let mut hold = s.chart_hold;
        if ui.checkbox(&mut hold, tr("Hold the chart still")).on_hover_text(tr("Dragging and pinching no longer move or resize the chart. Scrolling still takes you up, down and across it, as far as its edges.")).changed() {
            *act = Some(Action::ChartShow(3, hold));
        }
        ui.separator();
        ui.horizontal(|ui| {
            if ui.selectable_label(!s.dark, tr("Light")).clicked() {
                *act = Some(Action::Dark(false));
            }
            if ui.selectable_label(s.dark, tr("Dark")).clicked() {
                *act = Some(Action::Dark(true));
            }
        });
        let fs = self.x.chart_only;
        if ui.selectable_label(fs, if fs { tr("Leave full screen (Esc)") } else { tr("Full screen, just the chart") }).on_hover_text(tr("Fills the screen and hides the toolbars, so the chart has all the room")).clicked() {
            *act = Some(Action::ChartOnly(!fs));
            ui.memory_mut(|m| m.close_popup());
        }
        ui.separator();
        if ui.button(tr("Your tree at a glance (Home tab)")).clicked() {
            *act = Some(Action::HomeTab);
            ui.memory_mut(|m| m.close_popup());
        }
        if ui.button(tr("Chart settings...")).clicked() {
            *act = Some(Action::OpenSettings(5));
            ui.memory_mut(|m| m.close_popup());
        }
    }
}

/// The number a person had before the tree was last renumbered, if it was.
pub(crate) fn old_id(p: &Person) -> Option<String> {
    p.extra.iter().filter(|r| r.at.is_empty() && r.text.contains("\n1 TYPE Old ID")).find_map(|r| r.text.lines().next().and_then(|l| l.strip_prefix("0 REFN ")).map(|v| v.trim().to_string()))
}

/// A date or place box with "ditto": Ctrl+D (Cmd+D on a Mac) fills it with the last date or
/// place typed anywhere, as PAF users are used to. Whatever is typed becomes the new "last".
pub(crate) fn ditto(ui: &mut egui::Ui, text: &mut String, style: impl FnOnce(egui::TextEdit) -> egui::TextEdit, last: &mut String) -> egui::Response {
    let mut r = ui.add(style(egui::TextEdit::singleline(text)));
    if r.has_focus() && !last.trim().is_empty() && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::D)) {
        *text = last.clone();
        if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), r.id) {
            let end = egui::text::CCursor::new(text.chars().count());
            st.cursor.set_char_range(Some(egui::text::CCursorRange::one(end)));
            st.store(ui.ctx(), r.id);
        }
        r.mark_changed();
    } else if r.changed() && !text.trim().is_empty() {
        *last = text.trim().to_string();
    }
    if r.has_focus() && text.is_empty() && !last.trim().is_empty() {
        r = r.on_hover_text(crate::i18n::trf("Ctrl+D (Cmd+D on a Mac): same as last, \"{}\"", &["Ctrl+D (Cmd+D on a Mac): same as last, \"", "\""], &[(last.trim()).to_string()]));
    }
    r
}

/// Ditto for notes: Ctrl+D (Cmd+D on a Mac) in a note puts in the last line typed in any note,
/// on a line of its own, where the cursor is. Otherwise remembers the line being typed. True when
/// the note was changed by it.
pub(crate) fn ditto_note(ui: &egui::Ui, out: &egui::text_edit::TextEditOutput, text: &mut String, last: &mut String) -> bool {
    let r = &out.response;
    let at = out.cursor_range.map(|c| c.primary.ccursor.index).unwrap_or_else(|| text.chars().count());
    if r.has_focus() && !last.trim().is_empty() && ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::D)) {
        let (new, end) = put_line(text, at, last.trim());
        *text = new;
        if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), r.id) {
            st.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(end))));
            st.store(ui.ctx(), r.id);
        }
        return true;
    }
    if r.changed() {
        let line = crate::notepad::line_at(text, Some((at, at)));
        if !line.trim().is_empty() {
            *last = line.trim().to_string();
        }
    }
    if r.has_focus() && !last.trim().is_empty() {
        r.clone().on_hover_text(crate::i18n::trf("Ctrl+D (Cmd+D on a Mac): same as last, \"{}\"", &["Ctrl+D (Cmd+D on a Mac): same as last, \"", "\""], &[last.trim().to_string()]));
    }
    false
}

/// `line` put into `text` at character `at`, on a line of its own; and where the cursor goes after it.
pub(crate) fn put_line(text: &str, at: usize, line: &str) -> (String, usize) {
    let chars: Vec<char> = text.chars().collect();
    let at = at.min(chars.len());
    let before: String = chars[..at].iter().collect();
    let after: String = chars[at..].iter().collect();
    let lead = if before.is_empty() || before.ends_with('\n') { "" } else { "\n" };
    let tail = if after.is_empty() || after.starts_with('\n') { "" } else { "\n" };
    let end = at + lead.chars().count() + line.chars().count();
    (format!("{before}{lead}{line}{tail}{after}"), end)
}

#[cfg(test)]
#[test]
fn a_held_chart_scrolls_to_its_edges_and_no_further() {
    // a chart 2000 tall in a window 800 tall
    let go = |at, by| held_scroll(at, by, (8.0, 2008.0), (0.0, 800.0));
    assert_eq!(go(0.0, -100.0), -100.0);
    assert_eq!(go(-1200.0, -100.0), -1216.0, "the bottom edge");
    assert_eq!(go(-50.0, 100.0), 0.0, "back to the top");
    // one that fits stays put
    assert_eq!(held_scroll(0.0, -100.0, (100.0, 500.0), (0.0, 800.0)), 0.0);
    // dragged out of place before it was held: it can only come back
    assert_eq!(held_scroll(300.0, 50.0, (8.0, 2008.0), (0.0, 800.0)), 300.0);
}

#[cfg(test)]
#[test]
fn ditto_puts_the_line_on_a_line_of_its_own() {
    assert_eq!(put_line("", 0, "Census 1880"), ("Census 1880".to_string(), 11));
    assert_eq!(put_line("First", 5, "Census"), ("First\nCensus".to_string(), 12));
    assert_eq!(put_line("First\nSecond", 6, "Census"), ("First\nCensus\nSecond".to_string(), 12));
    assert_eq!(put_line("Éé", 1, "x"), ("É\nx\né".to_string(), 3));
}

impl App {
    /// The end of a chart's row: the zoom, only when neither the floating toolbar nor the tab
    /// toolbar has it, and Print, only when the main toolbar (which has it) is turned off.
    pub(crate) fn row_zoom_and_print(&self, ui: &mut egui::Ui, z: f32, act: &mut Option<Action>) {
        if !self.settings.float_tb && !self.settings.tb_tab {
            ui.separator();
            zoom_controls(ui, z, act);
        }
        if !self.settings.tb_main {
            ui.separator();
            if ui.button(crate::i18n::tr("Print")).clicked() {
                *act = Some(self.print_action());
            }
        }
    }
}

pub(crate) fn zoom_controls(ui: &mut egui::Ui, z: f32, act: &mut Option<Action>) {
    ui.label(crate::i18n::tr("Zoom:"));
    if ui.add_enabled(z > 0.26, egui::Button::new("-")).clicked() {
        *act = Some(Action::SetZoom((z - if z > 0.65 { 0.1 } else { 0.05 }).max(0.25)));
    }
    if ui.button(format!("{}%", (z * 100.0).round() as i32)).clicked() {
        *act = Some(Action::SetZoom(1.0));
    }
    if ui.add_enabled(z < 1.79, egui::Button::new("+")).clicked() {
        *act = Some(Action::SetZoom((z + if z >= 0.6 { 0.1 } else { 0.05 }).min(1.8)));
    }
    if ui.button(crate::i18n::tr("Fit")).on_hover_text(crate::i18n::tr("Fit the whole chart in the window")).clicked() {
        *act = Some(Action::Fit);
    }
}

/// Tell screen readers (VoiceOver, Narrator, Orca) who a box on a chart is: name and years.
pub(crate) fn speak_person(resp: &egui::Response, db: &Db, id: u32) {
    if let Some(p) = db.people.get(&id) {
        let text = format!("{} {}", display_name(p), life(p)).trim().to_string();
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, text.clone()));
    }
}

/// Tell screen readers what a drawn button does, in words (it has no text of its own to read).
pub(crate) fn speak(resp: &egui::Response, label: &str) {
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, resp.enabled(), label));
}

/// A person's card on a chart: a soft shadow under it so it lifts off the backdrop, then the card.
/// A card's colour when the picture behind is let through by `clear` (0 to 1). In the dark looks
/// it also grows darker. Even at the most, names can be read over the worst picture there could be.
pub(crate) fn clear_card(c: Color32, clear: f32, dark: bool) -> Color32 {
    let t = clear.clamp(0.0, 1.0);
    if t == 0.0 {
        return c;
    }
    let k = if dark { 1.0 - 0.85 * t } else { 1.0 };
    let m = |x: u8| (x as f32 * k) as u8;
    Color32::from_rgba_unmultiplied(m(c.r()), m(c.g()), m(c.b()), (255.0 * (1.0 - 0.35 * t)) as u8)
}

/// Pictures made softer for behind the charts: worked out once on a thread, and kept until the
/// slider moves.
fn blurred(ctx: &egui::Context, path: &std::path::Path, amount: f32) -> Option<egui::TextureHandle> {
    #[derive(Default)]
    struct Soft {
        tex: Option<egui::TextureHandle>,
        done: u8,
        busy: bool,
    }
    static KEPT: std::sync::OnceLock<Mutex<HashMap<PathBuf, Soft>>> = std::sync::OnceLock::new();
    let step = (amount.clamp(0.0, 1.0) * 20.0).round() as u8;
    let mut kept = KEPT.get_or_init(Default::default).lock().ok()?;
    if step == 0 {
        // let go of the picture
        if kept.get(path).is_some_and(|s| !s.busy) {
            kept.remove(path);
        }
        return None;
    }
    let s = kept.entry(path.to_path_buf()).or_default();
    if s.done != step && !s.busy {
        s.busy = true;
        let (ctx, path) = (ctx.clone(), path.to_path_buf());
        std::thread::spawn(move || {
            let tex = image::open(&path).ok().map(|i| {
                // softening hides the loss of size, and a smaller picture is far quicker
                let i = i.thumbnail(1280, 1280).to_rgb8();
                let i = image::imageops::fast_blur(&i, 0.6 + 22.0 * (step as f32 / 20.0).powf(1.5));
                let c = egui::ColorImage::from_rgb([i.width() as usize, i.height() as usize], &i);
                ctx.load_texture("soft picture", c, egui::TextureOptions::LINEAR)
            });
            if let Some(Ok(mut k)) = KEPT.get().map(|k| k.lock()) {
                // (a picture that cannot be read is not tried again until the slider moves)
                k.insert(path, Soft { tex, done: step, busy: false });
            }
            ctx.request_repaint();
        });
    }
    s.tex.clone()
}

/// A picture's own tone: the average of its colours. Worked out once on a thread; None until then.
fn tone(ctx: &egui::Context, path: &std::path::Path) -> Option<Color32> {
    static KNOWN: std::sync::OnceLock<Mutex<HashMap<PathBuf, Option<Color32>>>> = std::sync::OnceLock::new();
    let mut known = KNOWN.get_or_init(Default::default).lock().ok()?;
    if let Some(c) = known.get(path) {
        return *c;
    }
    known.insert(path.to_path_buf(), None);
    let (ctx, path) = (ctx.clone(), path.to_path_buf());
    std::thread::spawn(move || {
        let c = image::open(&path).ok().map(|i| average(&i.thumbnail(64, 64).to_rgb8()));
        if let Some(Ok(mut k)) = KNOWN.get().map(|k| k.lock()) {
            k.insert(path, c);
        }
        ctx.request_repaint();
    });
    None
}

pub(crate) fn average(i: &image::RgbImage) -> Color32 {
    let n = (i.width() as u64 * i.height() as u64).max(1);
    let t = i.pixels().fold([0u64; 3], |t, p| std::array::from_fn(|k| t[k] + p.0[k] as u64));
    Color32::from_rgb((t[0] / n) as u8, (t[1] / n) as u8, (t[2] / n) as u8)
}

pub(crate) fn card(painter: &egui::Painter, rect: Rect, rounding: f32, fill: Color32, edge: Stroke, dark: bool) {
    let shadow = egui::epaint::Shadow { offset: vec2(0.0, 2.0), blur: 8.0, spread: 0.0, color: Color32::from_black_alpha(if dark { 110 } else { 48 }) };
    // (a shadow is filled in, so under a see-through card it would hide the picture)
    if fill.a() == 255 {
        painter.add(shadow.as_shape(rect, rounding));
    }
    painter.rect(rect, rounding, fill, edge);
}

impl App {
    pub(crate) fn chart_colors(&self, ui: &egui::Ui) -> (Stroke, Stroke, Color32, Color32, Color32, Color32, Color32) {
        let dark = ui.visuals().dark_mode;
        let bg = self.settings.bg;
        let rgb = |r: u8, g: u8, b: u8| Color32::from_rgb(r, g, b);
        // Cards stand out clearly from the chart's backdrop (see chart_stage): on dark, mid-grey
        // cards on near-black; on light, white cards on a soft warm grey.
        let (line_c, edge_c, box_c, hover_c, ink_c, head_c) = if dark {
            (shift(bg, 95), shift(bg, 52), shift(bg, 40), shift(bg, 56), rgb(236, 238, 240), shift(bg, 130))
        } else {
            (rgb(158, 158, 158), rgb(226, 224, 220), Color32::WHITE, rgb(250, 250, 248), rgb(31, 35, 40), rgb(96, 100, 108))
        };
        let accent = Color32::from_rgb(self.settings.accent[0], self.settings.accent[1], self.settings.accent[2]);
        if !self.settings.glass.is_empty() && !self.settings.high_contrast {
            // glass cards: frosted, with a light edge
            let ink = Color32::from_rgb(self.settings.ink.map_or(if dark { 255 } else { 20 }, |c| c[0]), self.settings.ink.map_or(if dark { 255 } else { 30 }, |c| c[1]), self.settings.ink.map_or(if dark { 255 } else { 40 }, |c| c[2]));
            let up = |lo: u8, hi: u8| frost_between(&self.settings, lo, hi);
            let (card, hover, edge, line) = if dark {
                (glass_rgba(255, 255, 255, up(34, 70)), glass_rgba(255, 255, 255, up(58, 100)), glass_rgba(255, 255, 255, 90), glass_rgba(255, 255, 255, 140))
            } else {
                (glass_rgba(255, 255, 255, 190), glass_rgba(255, 255, 255, 235), glass_rgba(255, 255, 255, 255), glass_rgba(20, 40, 70, 120))
            };
            return (Stroke::new(1.0_f32, line), Stroke::new(1.0_f32, edge), card, hover, ink, ink.gamma_multiply(0.75), accent);
        }
        if self.settings.high_contrast {
            // clear outlines and lines in the text colour
            let ink = if dark { Color32::WHITE } else { Color32::BLACK };
            return (Stroke::new(1.5_f32, ink), Stroke::new(1.5_f32, ink), box_c, hover_c, ink, ink, accent);
        }
        let clear = if self.over_picture() { self.settings.card_clear } else { 0.0 };
        let see = |c| clear_card(c, clear, dark);
        // the smaller print is darkened to match, as its ground is no longer plain
        let head_c = head_c.lerp_to_gamma(ink_c, clear.clamp(0.0, 1.0));
        (Stroke::new(1.0_f32, line_c), Stroke::new(1.0_f32, edge_c), see(box_c), see(hover_c), ink_c, head_c, accent)
    }

    /// The backdrop behind a tree chart, darker (or on light, greyer) than the cards on it.
    pub(crate) fn chart_stage(&self, ui: &egui::Ui) -> Color32 {
        if self.settings.glass.is_empty() && !self.settings.wallpaper.is_empty() && !self.covered() {
            // over a wallpaper the chart has no backdrop of its own, which would leave an edge
            // across the picture under the toolbars
            return Color32::TRANSPARENT;
        }
        self.chart_stage_solid(ui)
    }

    /// The charts have a picture of their own, which covers the wallpaper.
    fn covered(&self) -> bool {
        !self.settings.tree_bg.is_empty() && !self.settings.tree_mix
    }

    fn chart_stage_solid(&self, ui: &egui::Ui) -> Color32 {
        if !self.settings.glass.is_empty() {
            // glass: the backdrop shows through, only a little deeper behind the cards
            let up = |lo: u8, hi: u8| frost_between(&self.settings, lo, hi);
            return if ui.visuals().dark_mode { glass_rgba(10, 11, 14, up(50, 190)) } else { glass_rgba(255, 255, 255, up(30, 200)) };
        }
        if ui.visuals().dark_mode {
            let b = self.settings.bg;
            Color32::from_rgb((b[0] as f32 * 0.35) as u8, (b[1] as f32 * 0.35) as u8, (b[2] as f32 * 0.35) as u8)
        } else if self.settings.light_bg == default_light_bg() {
            Color32::from_rgb(232, 230, 225)
        } else {
            // a light colour scheme: a little deeper than its own background, so white cards stand out
            shift(self.settings.light_bg, -12)
        }
    }

    /// Fill the rest of the window under a chart with its backdrop. Call just before the chart's
    /// scroll area, so the backdrop reaches the window's edges whatever the chart's size.
    pub(crate) fn paint_stage(&self, ui: &mut egui::Ui) {
        // a little of the window's own colour is left between the toolbar and the backdrop
        let a = ui.available_rect_before_wrap();
        let r = Rect::from_min_max(pos2(a.min.x - 8.0, a.min.y + 4.0), pos2(a.max.x + 8.0, a.max.y + 8.0));
        ui.painter().rect_filled(r, 0.0, self.chart_stage(ui));
        self.clear_wallpaper(ui, r);
        self.paint_tree_picture(ui, r);
        ui.add_space(8.0);
    }

    /// The picture chosen in Settings > Charts, faded behind the chart and filling the backdrop
    /// (cut to fit, never stretched).
    /// The picture behind the charts, behind a whole tab (Family, Home), when chosen in Settings.
    /// The picture behind the Family or Home tab: its own, or else the one behind the charts.
    pub(crate) fn tab_picture(&self, home: bool) -> &str {
        let own = if home { &self.settings.bg_home_pic } else { &self.settings.bg_family_pic };
        if own.is_empty() { &self.settings.tree_bg } else { own }
    }

    pub(crate) fn paint_tab_picture(&self, ui: &egui::Ui, home: bool) {
        let a = ui.available_rect_before_wrap();
        let r = Rect::from_min_max(pos2(a.min.x - 8.0, a.min.y), pos2(a.max.x + 8.0, a.max.y + 8.0));
        let pic = self.tab_picture(home).to_string();
        self.paint_picture(ui, r, &pic, self.picture_strength() * 0.85);
        // a veil of the window's own colour over it: the tab's plain text sits straight on the
        // picture (no chart backdrop as on the Trees tab), so it is kept softer to stay readable
        if !pic.is_empty() {
            ui.painter().rect_filled(r, 0.0, ui.visuals().panel_fill.gamma_multiply(0.55));
        }
    }

    /// In the light looks the wallpaper shows in its own colours behind a chart, the more so the
    /// stronger it is set: under the pale veil red goes pink, and the names there are on cards, or
    /// have a ground of their own, so it needs none. (The dark looks keep one even picture.)
    pub(crate) fn clear_wallpaper(&self, ui: &egui::Ui, r: Rect) {
        if !self.settings.dark && self.settings.glass.is_empty() && !self.settings.high_contrast && !self.covered() {
            crate::wallpaper::paint_part(ui, &self.settings, r, 0.15 + 0.85 * self.settings.wallpaper_show.clamp(0.0, 1.0));
        }
    }

    /// Is there a picture right behind the charts?
    fn over_picture(&self) -> bool {
        !self.settings.tree_bg.is_empty() || (!self.settings.wallpaper.is_empty() && self.settings.glass.is_empty())
    }

    /// The same behind the fan chart, which has no backdrop unless there is a picture.
    pub(crate) fn paint_behind_fan(&self, ui: &egui::Ui, r: Rect) {
        if !self.settings.tree_bg.is_empty() {
            ui.painter().rect_filled(r, 0.0, self.chart_stage(ui));
        }
        self.clear_wallpaper(ui, r);
        self.paint_tree_picture(ui, r);
    }

    pub(crate) fn paint_tree_picture(&self, ui: &egui::Ui, r: Rect) {
        let pic = self.settings.tree_bg.clone();
        // at the strongest it is the photo itself, not faded at all: the cards are solid, and
        // what is written beside them has a ground of its own
        // in the light looks a picture that fades into the pale window goes white, so it fades into
        // its own tone instead
        if !pic.is_empty() && !ui.visuals().dark_mode {
            if let Some(c) = tone(ui.ctx(), &crate::storage::backgrounds_dir().join(&pic)) {
                let under = if self.settings.wallpaper.is_empty() { ui.visuals().panel_fill } else { self.chart_stage_solid(ui) };
                let c = crate::settings::mix(c, under, 0.6);
                ui.painter().rect_filled(r, 0.0, if self.settings.tree_mix && !self.settings.wallpaper.is_empty() { c.gamma_multiply(0.5) } else { c });
            }
        }
        self.paint_picture(ui, r, &pic, self.picture_strength());
    }

    /// How solid the picture is drawn: the slider's ends are 0.05 and 0.6, for a picture that can
    /// just be made out and for the photo itself.
    fn picture_strength(&self) -> f32 {
        0.15 + (self.settings.tree_bg_strength.clamp(0.05, 0.6) - 0.05) / 0.55 * 0.85
    }

    /// The lines of a chart, with a light edge (dark in the dark looks) when a picture is behind.
    pub(crate) fn wire(&self, ui: &egui::Ui, painter: &egui::Painter, at: Vec<egui::Pos2>, line: Stroke) {
        if !self.over_picture() {
            painter.add(egui::Shape::line(at, line));
            return;
        }
        let v = ui.visuals();
        painter.add(egui::Shape::line(at.clone(), Stroke::new(line.width + 2.5, v.extreme_bg_color.gamma_multiply(0.75))));
        painter.add(egui::Shape::line(at, Stroke::new(line.width.max(1.2), v.text_color())));
    }

    /// Words straight on the chart's backdrop, on a ground of their own when a picture is behind.
    pub(crate) fn words_on_chart(&self, ui: &egui::Ui, painter: &egui::Painter, at: egui::Pos2, t: String, size: f32, ink: Color32) {
        let pic = self.over_picture();
        let v = ui.visuals();
        let g = painter.layout_no_wrap(t, FontId::proportional(size), if pic { v.strong_text_color() } else { ink });
        if pic {
            painter.rect_filled(Rect::from_min_size(at, g.size()).expand2(vec2(7.0, 3.0)), 6.0, v.extreme_bg_color.gamma_multiply(0.85));
        }
        painter.galley(at, g, ink);
    }

    fn paint_picture(&self, ui: &egui::Ui, r: Rect, pic: &str, strength: f32) {
        if pic.is_empty() {
            return;
        }
        let path = crate::storage::backgrounds_dir().join(pic);
        let uri = crate::storage::img_uri(&path);
        let texture = match blurred(ui.ctx(), &path, self.settings.tree_blur) {
            Some(t) => egui::load::SizedTexture::from_handle(&t),
            None => match ui.ctx().try_load_texture(&uri, egui::TextureOptions::LINEAR, egui::SizeHint::default()) {
                Ok(egui::load::TexturePoll::Ready { texture }) => texture,
                _ => return,
            },
        };
        let (iw, ih) = (texture.size.x.max(1.0), texture.size.y.max(1.0));
        let (ra, ia) = (r.width() / r.height().max(1.0), iw / ih);
        let uv = if ia > ra {
            let w = ra / ia;
            Rect::from_min_max(pos2((1.0 - w) / 2.0, 0.0), pos2((1.0 + w) / 2.0, 1.0))
        } else {
            let h = ia / ra;
            Rect::from_min_max(pos2(0.0, (1.0 - h) / 2.0), pos2(1.0, (1.0 + h) / 2.0))
        };
        // (not from_white_alpha, which adds light to the picture and leaves it looking bleached)
        ui.painter().image(texture.id, r, uv, Color32::WHITE.gamma_multiply(strength.clamp(0.0, 1.0)));
    }

    pub(crate) fn descendants(&self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let Some(sel) = self.sel.filter(|s| self.db.people.contains_key(s)) else { return };
        let z = self.zoom();
        // First ancestor: the descendants of the furthest-back ancestor on the father's (or
        // mother's) line, opened only along the line that leads to this person
        let first = self.settings.ped_mode == 6;
        let line = if first { self.direct_line(sel, self.settings.first_line_mother) } else { vec![sel] };
        let root = *line.last().unwrap_or(&sel);
        let maxd = if first { (line.len() + 1).min(40) } else { self.settings.gens.clamp(3, 8) };
        self.nav_bar(ui, act);
        ui.horizontal_wrapped(|ui| {
            self.ped_mode_switch(ui, act);
            if first {
                let m = self.settings.first_line_mother;
                if ui.selectable_label(!m, crate::i18n::tr("Father's line")).clicked() && m {
                    *act = Some(Action::FirstLine(false));
                }
                if ui.selectable_label(m, crate::i18n::tr("Mother's line")).clicked() && !m {
                    *act = Some(Action::FirstLine(true));
                }
                ui.separator();
                ui.label(crate::i18n::trf("Starting from {}, {} generations back", &["Starting from ", ", ", " generations back"], &[self.db.label(root), (line.len() - 1).to_string()]));
            } else {
                ui.label(crate::i18n::tr("Generations:"));
                if ui.add_enabled(maxd > 3, egui::Button::new("-")).clicked() {
                    *act = Some(Action::SetGens(maxd - 1));
                }
                ui.label(maxd.to_string());
                if ui.add_enabled(maxd < 8, egui::Button::new("+")).clicked() {
                    *act = Some(Action::SetGens(maxd + 1));
                }
            }
            self.row_zoom_and_print(ui, z, act);
        });
        let mut nodes: Vec<(u32, usize, f32, Option<usize>)> = Vec::new();
        let mut leaf = 0.0f32;
        let mut seen: HashSet<u32> = HashSet::from([root]);
        let ix = self.db.index();
        let on_line: HashSet<u32> = line.iter().copied().collect();
        if first {
            desc_layout_only(&self.db, &ix, root, 0, maxd, None, &mut nodes, &mut leaf, &mut seen, &on_line);
        } else {
            desc_layout(&self.db, &ix, sel, 0, maxd, None, &mut nodes, &mut leaf, &mut seen);
        }
        let rows = leaf.max(1.0);
        if self.fit_req {
            crate::views::recentre(ui.ctx());
            let av = ui.available_size();
            let zw = (av.x - FIT_SPARE) / (maxd as f32 * (250.0 + 34.0));
            let zh = (av.y - 20.0) / (rows * 46.0 + 20.0);
            *act = Some(Action::SetZoom(zw.min(zh).clamp(0.25, 1.8)));
        }
        if first && line.len() == 1 {
            ui.label(if self.settings.first_line_mother { crate::i18n::tr("No mother recorded yet, so this person is the first on the line.") } else { crate::i18n::tr("No father recorded yet, so this person is the first on the line.") });
        } else if nodes.len() == 1 {
            ui.label(crate::i18n::tr("No children recorded yet. Open the Person tab and use Add child."));
        }
        let (bw, bh, pitch, gap, top) = (250.0f32 * z, 40.0f32 * z, 46.0f32 * z, 34.0f32 * z, 10.0f32 * z);
        let tw = maxd as f32 * (bw + gap);
        let th = rows * pitch + top + 10.0;
        let (line, edge, box_c, hover_c, ink_c, _head_c, accent) = self.chart_colors(ui);
        let dark = ui.visuals().dark_mode;
        self.paint_stage(ui);
        let view = chart_canvas(ui, ("desc", sel, first, z.to_bits()), vec2(tw + 12.0, th), |ui| {
            let (resp, mut painter) = ui.allocate_painter(vec2(tw + 12.0, th), Sense::hover());
            let o = resp.rect.min + vec2(6.0, 0.0);
            // the chart can be dragged past where it was laid out, so paint anywhere in sight
            painter.set_clip_rect(ui.clip_rect());
            if resp.hovered() {
                let zd = crate::views::chart_pinch(ui);
                if (zd - 1.0).abs() > 0.001 {
                    *act = Some(Action::SetZoom((z * zd).clamp(0.25, 1.8)));
                }
            }
            let vis = ui.clip_rect().expand(40.0);
            for n in &nodes {
                if let Some(pi) = n.3 {
                    let pn = &nodes[pi];
                    let cy0 = o.y + top + (n.2 + 0.5) * pitch;
                    let py0 = o.y + top + (pn.2 + 0.5) * pitch;
                    if cy0.max(py0) < vis.min.y || cy0.min(py0) > vis.max.y {
                        continue;
                    }
                    let px = o.x + pn.1 as f32 * (bw + gap) + bw;
                    let py = o.y + top + (pn.2 + 0.5) * pitch;
                    let cx = o.x + n.1 as f32 * (bw + gap);
                    let cy = o.y + top + (n.2 + 0.5) * pitch;
                    self.wire(ui, &painter, vec![pos2(px, py), pos2(px + gap / 2.0, py), pos2(px + gap / 2.0, cy), pos2(cx, cy)], line);
                }
            }
            for (i, n) in nodes.iter().enumerate() {
                let x = o.x + n.1 as f32 * (bw + gap);
                let cy = o.y + top + (n.2 + 0.5) * pitch;
                let rect = Rect::from_min_size(pos2(x, cy - bh / 2.0), vec2(bw, bh));
                if !rect.intersects(vis) {
                    continue;
                }
                let r2 = ui.interact(rect, egui::Id::new(("desc", i)), Sense::click());
                speak_person(&r2, &self.db, n.0);
                let is_root = n.0 == sel;
                let is_hl = self.hl == Some(n.0) && !is_root;
                // the line down to this person, on the First ancestor tree
                let on_path = first && !is_root && on_line.contains(&n.0);
                let fill = if is_root {
                    accent
                } else if is_hl {
                    accent.gamma_multiply(0.35)
                } else if r2.hovered() {
                    hover_c
                } else {
                    box_c
                };
                let ink = if is_root { on_accent(accent) } else { ink_c };
                card(&painter, rect, 8.0, fill, edge, dark);
                if is_root {
                    painter.rect_stroke(rect.expand(2.5), 10.0_f32, Stroke::new(2.5_f32, ink_c));
                }
                if is_hl || on_path {
                    painter.rect_stroke(rect, 5.0_f32, Stroke::new(if on_path && !is_hl { 2.0_f32 } else { 3.0_f32 }, accent));
                }
                let (l1, l2) = desc_lines(&self.db, n.0);
                let clip = painter.with_clip_rect(rect.shrink(2.0));
                match &l2 {
                    Some(l2) => {
                        crate::charts::fit_text(&clip, pos2(rect.min.x + 6.0, rect.min.y + bh * 0.30), rect.max.x - 4.0, l1, FontId::proportional(13.0 * z), ink);
                        crate::charts::fit_text(&clip, pos2(rect.min.x + 6.0, rect.min.y + bh * 0.74), rect.max.x - 4.0, l2, FontId::proportional(11.5 * z), ink.gamma_multiply(0.72));
                    }
                    None => {
                        crate::charts::fit_text(&clip, pos2(rect.min.x + 6.0, rect.center().y), rect.max.x - 4.0, l1, FontId::proportional(13.0 * z), ink);
                    }
                }
                let r2 = r2.on_hover_ui(|ui| {
                    let (a, b) = desc_lines(&self.db, n.0);
                    ui.label(a);
                    if let Some(b) = b {
                        ui.label(b);
                    }
                });
                let nid = n.0;
                r2.context_menu(|ui| self.person_menu(ui, nid, act));
                if r2.double_clicked() {
                    *act = Some(Action::TreeDouble(nid));
                } else if r2.clicked() {
                    *act = Some(Action::Highlight(nid));
                }
                self.sticky_mark(ui, &painter, rect, nid, act);
            }
        });
        self.float_bar(ui, view, act);
    }
}

impl App {
    /// The actions for one person in a chart: open, view tree, quick edit, add a relative.
    pub(crate) fn person_menu(&self, ui: &mut egui::Ui, id: u32, act: &mut Option<Action>) {
        if ui.button(crate::i18n::tr("Edit...")).clicked() {
            *act = Some(Action::EditPerson(id));
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Open their page")).clicked() {
            *act = Some(Action::Open(id));
            ui.close_menu();
        }
        if self.sel != Some(id) && matches!(self.view, View::Family | View::Pedigree | View::Descendants) && ui.button(crate::i18n::tr("Make them the center")).clicked() {
            *act = Some(Action::Select(id));
            ui.close_menu();
        }
        ui.menu_button(crate::i18n::tr("View their tree"), |ui| {
            for (lbl, w) in [("Ancestors (pedigree)", 0u8), ("Descendants", 1), ("Family", 2)] {
                if ui.button(crate::i18n::trv(lbl)).clicked() {
                    *act = Some(Action::ViewTree(id, w));
                    ui.close_menu();
                }
            }
        });
        if ui.button(crate::i18n::tr("Quick edit...")).clicked() {
            *act = Some(Action::QuickEdit(id));
            ui.close_menu();
        }
        if let Some(p) = self.db.people.get(&id) {
            let links = tools::search_links(p);
            ui.menu_button(crate::i18n::tr("Search websites"), |ui| {
                for (site, url) in links {
                    if ui.button(crate::i18n::trv(site)).clicked() {
                        ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                        *act = Some(Action::Searched(site, id));
                        ui.close_menu();
                    }
                }
            });
        }
        if ui.button(crate::i18n::tr("Copy a summary for an AI chat")).on_hover_text(crate::i18n::tr("Copies what the tree says about this person, with a request for research help, to paste into any AI chat you choose. Gilded Roots sends nothing. Files, contact details and private note lines are left out.")).clicked() {
            ui.ctx().copy_text(crate::familyrecord::ai_summary(&self.plain_db(), id));
            *act = Some(Action::Copied);
            ui.close_menu();
        }
        ui.menu_button(crate::i18n::tr("Groups"), |ui| {
            for (i, g) in self.db.groups.iter().enumerate() {
                let inside = g.ids.contains(&id);
                if ui.button(if inside { format!("Take out of \"{}\"", g.name) } else { format!("Add to \"{}\"", g.name) }).clicked() {
                    *act = Some(Action::GroupToggle(i, id));
                    ui.close_menu();
                }
            }
            if !self.db.groups.is_empty() {
                ui.separator();
            }
            if ui.button(crate::i18n::tr("Groups...")).clicked() {
                *act = Some(Action::GroupsOpen(id));
                ui.close_menu();
            }
        });
        self.family_windows_menu(ui, id, act);
        ui.menu_button(crate::i18n::tr("Add a relative"), |ui| {
            let (f, m) = self.db.parents(id);
            let first_fam = self.db.fams_of(id).first().copied();
            let items: [(&str, Kind, bool); 6] = [
                ("Father...", Kind::Father, f.is_none()),
                ("Mother...", Kind::Mother, m.is_none()),
                ("Another set of parents...", Kind::NewParent(true), f.is_some() || m.is_some()),
                ("Brother or sister...", Kind::Sibling, true),
                ("Spouse or partner...", Kind::Spouse, true),
                ("Child...", Kind::Child(first_fam), true),
            ];
            for (lbl, k, on) in items {
                if ui.add_enabled(on, egui::Button::new(crate::i18n::trv(lbl))).clicked() {
                    *act = Some(Action::AddFor(id, k));
                    ui.close_menu();
                }
            }
        });
        let sets = self.db.parent_families(id);
        if sets.len() > 1 {
            ui.menu_button(crate::i18n::tr("Show which parents"), |ui| self.which_parents(ui, id, act));
        }
        ui.separator();
        if ui.button(crate::i18n::tr("Center chart on this person")).clicked() {
            *act = Some(Action::Select(id));
            ui.close_menu();
        }
        let marked = self.db.bookmarks.contains(&id);
        if ui.button(crate::i18n::tr("Add a sticky note...")).clicked() {
            *act = Some(Action::StickyNew(id));
            ui.close_menu();
        }
        if ui.button(if marked { crate::i18n::tr("Remove bookmark") } else { crate::i18n::tr("Bookmark this person") }).clicked() {
            *act = Some(Action::Bookmark(id));
            ui.close_menu();
        }
    }

    /// Spouse(s) and children of one person, as a drop-down list.
    pub(crate) fn spouse_children_menu(&self, ui: &mut egui::Ui, id: u32, act: &mut Option<Action>) {
        let fams = self.db.fams_of(id);
        for fid in &fams {
            let fm = &self.db.fams[fid];
            let other = if fm.h == Some(id) { fm.w } else { fm.h };
            if let Some(o) = other.filter(|o| self.db.people.contains_key(o)) {
                if ui.button(format!("+ {}", self.db.label(o))).clicked() {
                    *act = Some(Action::Select(o));
                    ui.close_menu();
                }
            }
            for k in &fm.kids {
                if !self.db.people.contains_key(k) {
                    continue;
                }
                // set in under their parents, by a space at the front, so the row can still run
                // the full width
                if ui.button(format!("\u{2003}{}{}", self.db.label(*k), self.db.child_note(*fid, *k))).clicked() {
                    *act = Some(Action::Select(*k));
                    ui.close_menu();
                }
            }
        }
        if fams.is_empty() {
            ui.weak(crate::i18n::tr("No spouse or children recorded"));
        }
        ui.separator();
        if ui.button(crate::i18n::tr("Add spouse...")).clicked() {
            *act = Some(Action::AddFor(id, Kind::Spouse));
            ui.close_menu();
        }
        if ui.button(crate::i18n::tr("Add child...")).clicked() {
            *act = Some(Action::AddFor(id, Kind::Child(fams.first().copied())));
            ui.close_menu();
        }
    }

    pub(crate) fn siblings_menu(&self, ui: &mut egui::Ui, id: u32, act: &mut Option<Action>) {
        let sibs = self.db.siblings(id);
        for k in &sibs {
            if ui.button(self.db.label(*k)).clicked() {
                *act = Some(Action::Select(*k));
                ui.close_menu();
            }
        }
        if sibs.is_empty() {
            ui.weak(crate::i18n::tr("No brothers or sisters recorded"));
        }
        ui.separator();
        if ui.button(crate::i18n::tr("Add brother or sister...")).clicked() {
            *act = Some(Action::AddFor(id, Kind::Sibling));
            ui.close_menu();
        }
    }

    /// Apply the Quick edit window to the tree.
    pub(crate) fn apply_quick(&mut self, q: &QuickEdit) {
        if let Some(p) = self.db.people.get_mut(&q.id) {
            p.given = q.given.trim().to_string();
            p.surname = q.surname.trim().to_string();
            p.name = compose_name(&p.given, &p.surname);
            p.sex = q.sex.clone();
            p.bd = q.bd.trim().to_string();
            p.bp = q.bp.trim().to_string();
            p.dd = q.dd.trim().to_string();
            p.dp = q.dp.trim().to_string();
            p.living = q.living;
        }
    }

    /// Where an arrow key goes from the selected person: right = father (Shift: mother),
    /// left = a child (the one you just came from, if any), up/down = previous/next sibling.
    pub(crate) fn nav_target(&self, key: egui::Key, shift: bool) -> Option<u32> {
        let sel = self.sel?;
        match key {
            egui::Key::ArrowRight => {
                let (f, m) = self.db.parents(sel);
                if shift { m.or(f) } else { f.or(m) }
            }
            egui::Key::ArrowLeft => {
                let kids = self.db.children_of(sel);
                match self.back.last() {
                    Some(b) if kids.contains(b) => Some(*b),
                    _ => kids.first().copied(),
                }
            }
            egui::Key::ArrowUp | egui::Key::ArrowDown => {
                let sibs = self.db.siblings(sel);
                if sibs.is_empty() {
                    return None;
                }
                let mut all = sibs;
                if let Some(f) = self.db.famc(sel) {
                    // keep the family's own order, with the selected person in place
                    let own = &self.db.fams[&f].kids;
                    all.retain(|x| !own.contains(x));
                    let mut ordered: Vec<u32> = own.iter().copied().filter(|x| self.db.people.contains_key(x)).collect();
                    ordered.extend(all);
                    all = ordered;
                } else {
                    all.push(sel);
                }
                let pos = all.iter().position(|x| *x == sel)?;
                if key == egui::Key::ArrowUp {
                    pos.checked_sub(1).map(|p| all[p])
                } else {
                    all.get(pos + 1).copied()
                }
            }
            _ => None,
        }
    }

    /// Back, Forward and Home above a chart or page, only while the main toolbar (which has
    /// them) is hidden. Recent people and bookmarks have their own tab.
    pub(crate) fn nav_bar(&self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        if self.settings.tb_main || self.sel.is_none() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if ui.add_enabled(!self.back.is_empty(), egui::Button::new(crate::i18n::tr("< Back"))).clicked() {
                *act = Some(Action::Back);
            }
            if ui.add_enabled(!self.fwd.is_empty(), egui::Button::new(crate::i18n::tr("Forward >"))).clicked() {
                *act = Some(Action::Forward);
            }
            if ui.button(crate::i18n::tr("Home")).on_hover_text(crate::i18n::tr("Go to the home person")).clicked() {
                *act = Some(Action::GoHome);
            }
        });
    }

    pub(crate) fn goto(&mut self, i: u32) {
        if self.sel != Some(i) {
            if let Some(c) = self.sel {
                self.back.push(c);
            }
            self.fwd.clear();
        }
        self.sel = Some(i);
    }

    pub(crate) fn delete(&mut self) {
        let Some(id) = self.sel else { return };
        self.db.people.remove(&id);
        if self.db.home == Some(id) {
            self.db.home = None;
        }
        for f in self.db.fams.values_mut() {
            if f.h == Some(id) { f.h = None; }
            if f.w == Some(id) { f.w = None; }
            f.kids.retain(|k| *k != id);
            f.more.retain(|(_, x)| *x != id);
            f.pedi.remove(&id);
            f.frel.remove(&id);
            f.mrel.remove(&id);
        }
        replace_pointer(&mut self.db, &format!("I{}", id), None);
        // their sticky notes stay on the board
        self.db.stickies.iter_mut().filter(|s| s.person == Some(id)).for_each(|s| s.person = None);
        self.db.fams.retain(|_, f| f.h.is_some() || f.w.is_some() || !f.kids.is_empty() || !f.more.is_empty());
        self.sel = self.db.home.or_else(|| self.db.people.keys().next().copied());
        self.confirm = false;
    }

    pub(crate) fn pedigree(&self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let Some(sel) = self.sel.filter(|s| self.db.people.contains_key(s)) else { return };
        // the other styles have layouts of their own; Photo cards and Compact are this chart with other boxes
        let style = self.settings.ped_style.min(4);
        match style {
            2 => return self.couple_pedigree(ui, act),
            3 => return self.upright_pedigree(ui, act),
            _ => {}
        }
        let (photo_cards, compact) = (style == 1, style == 4);
        let (bh0, pitch0, gap0, wmin, wmax) = match style {
            // the last generation shown is a slim card, so the chart stays compact (pitch is its spacing)
            1 => (62.0f32, 40.0f32, 30.0f32, 210.0f32, 360.0f32),
            4 => (18.0, 21.0, 16.0, 110.0, 230.0),
            _ => (28.0, 36.0, 28.0, 150.0, 340.0),
        };
        let gens = self.settings.gens.clamp(3, crate::pedstyles::ped_max_gens(style));
        let ix = self.db.index();
        let mut slots: Vec<Vec<Option<u32>>> = vec![vec![Some(sel)]];
        for g in 1..gens {
            let cur = {
                let prev = &slots[g - 1];
                let mut c = Vec::new();
                for s in prev {
                    let (f, m) = match s {
                        Some(i) => self.db.parents_ix(&ix, *i),
                        None => (None, None),
                    };
                    c.push(f);
                    c.push(m);
                }
                c
            };
            slots.push(cur);
        }
        // past a certain point only the people in the tree, or it would be thousands of rows high
        let close = (gens > crate::pedstyles::ped_full_gens(style)).then(|| crate::pedstyles::ped_close(&slots));
        let rows = close.as_ref().map_or(1usize << (gens - 1), |c| c.1.max(3));
        let pitch0 = if close.is_some() && photo_cards { bh0 + 6.0 } else { pitch0 };
        let z = self.zoom();
        let (bh, pitch, gap, top) = (bh0 * z, pitch0 * z, gap0 * z, 30.0f32 * z);
        let font = if compact { 12.0 } else { 14.0 };
        let th = rows as f32 * pitch + top + if photo_cards { 30.0 * z } else { 0.0 };
        let bw = ((ui.available_width() - (gens as f32 - 1.0) * gap - FIT_SPARE) / gens as f32).clamp(wmin, wmax) * z;
        let tw = gens as f32 * bw + (gens as f32 - 1.0) * gap;
        if self.fit_req {
            crate::views::recentre(ui.ctx());
            let av = ui.available_size();
            let bw0 = bw / z;
            let zw = (av.x - FIT_SPARE) / (gens as f32 * bw0 + (gens as f32 - 1.0) * gap0);
            let zh = (av.y - 100.0) / (rows as f32 * pitch0 + 36.0);
            *act = Some(Action::SetZoom(zw.min(zh).clamp(0.25, 1.8)));
        }
        let kids: Vec<(u32, String)> = self
            .db
            .fams_of(sel)
            .iter()
            .flat_map(|f| self.db.fams[f].kids.iter().map(|k| (*k, self.db.label(*k))).collect::<Vec<_>>())
            .collect();
        self.nav_bar(ui, act);
        self.ped_controls(ui, act, gens, z);
        self.paint_stage(ui);
        let key = ("ped", sel, z.to_bits(), close.is_some());
        if let Some(c) = &close {
            open_at(ui, key, th + 6.0, top + c.0[0][0] * pitch);
        }
        let view = chart_canvas(ui, key, vec2(tw + 12.0, th + 6.0), |ui| {
            let (resp, mut painter) = ui.allocate_painter(vec2(tw + 12.0, th + 6.0), Sense::hover());
            let o = resp.rect.min + vec2(6.0, 0.0);
            // the chart can be dragged past where it was laid out, so paint anywhere in sight
            painter.set_clip_rect(ui.clip_rect());
            if resp.hovered() {
                let zd = crate::views::chart_pinch(ui);
                if (zd - 1.0).abs() > 0.001 {
                    *act = Some(Action::SetZoom((z * zd).clamp(0.25, 1.8)));
                }
            }
            let (black, edge, box_c, hover_c, ink_c, head_c, accent) = self.chart_colors(ui);
            let dark = ui.visuals().dark_mode;
            for g in 0..gens {
                self.words_on_chart(ui, &painter, pos2(o.x + g as f32 * (bw + gap), o.y + 4.0), ordinal(g + 1).to_string(), 17.0 * z, head_c);
            }
            for g in 0..gens {
                let n = 1usize << g;
                let step = rows as f32 * pitch / n as f32;
                for i in 0..n {
                    if close.is_some() && slots[g][i].is_none() {
                        continue;
                    }
                    let cy = o.y + top + close.as_ref().map_or((i as f32 + 0.5) * step, |c| c.0[g][i] * pitch);
                    let x = o.x + g as f32 * (bw + gap);
                    // Photo cards: the last generation shown is slim, a small photo and one line
                    let last_small = photo_cards && close.is_none() && g == gens - 1 && gens > 2;
                    let bh = if last_small { 32.0 * z } else { bh };
                    let rect = Rect::from_min_size(pos2(x, cy - bh / 2.0), vec2(bw, bh));
                    if g > 0 {
                        let ccy = o.y + top + close.as_ref().map_or(((i / 2) as f32 + 0.5) * step * 2.0, |c| c.0[g - 1][i / 2] * pitch);
                        // nothing to draw when neither the card nor its line is in sight
                        let seen = ui.clip_rect().expand(8.0);
                        if cy.max(ccy) + bh < seen.min.y || cy.min(ccy) - bh > seen.max.y || x + bw < seen.min.x || x - gap > seen.max.x {
                            continue;
                        }
                        self.wire(ui, &painter, vec![pos2(x, cy), pos2(x - gap / 2.0, cy), pos2(x - gap / 2.0, ccy), pos2(x - gap, ccy)], black);
                    }
                    match slots[g][i] {
                        Some(id) => {
                            let p = &self.db.people[&id];
                            let r2 = ui.interact(rect, egui::Id::new(("ped", g, i)), Sense::click());
                            speak_person(&r2, &self.db, id);
                            if g == 1 && i == 0 {
                                crate::tour::mark("ped_father", rect.intersect(ui.clip_rect()));
                            }
                            let is_sel = g == 0;
                            let is_hl = self.hl == Some(id) && !is_sel;
                            let side = if g == 0 { None } else { Some(i < n / 2) };
                            // a father's or mother's place says which, when the record does not
                            let sex = match p.sex.as_str() {
                                "M" | "F" => p.sex.as_str(),
                                _ if g > 0 => if i % 2 == 0 { "M" } else { "F" },
                                _ => "",
                            };
                            let fill = if is_sel {
                                accent
                            } else if is_hl {
                                accent.gamma_multiply(0.35)
                            } else if r2.hovered() {
                                self.ped_fill(hover_c, sex, side)
                            } else {
                                self.ped_fill(box_c, sex, side)
                            };
                            let ink = if is_sel { on_accent(accent) } else { ink_c };
                            card(&painter, rect, 8.0, fill, edge, dark);
                            // the colour band, when it is turned on
                            if let Some(t) = self.ped_band_colour(sex, side).filter(|_| !is_hl) {
                                let band = Rect::from_min_size(rect.min, vec2(rect.width(), (4.0 * z).clamp(2.0, 5.0)));
                                painter.rect_filled(band, egui::Rounding { nw: 8.0, ne: 8.0, sw: 0.0, se: 0.0 }, t);
                            }
                            if is_sel {
                                painter.rect_stroke(rect.expand(2.5), 10.0_f32, Stroke::new(2.5_f32, ink_c));
                            }
                            if !compact {
                                self.card_marks(ui, &painter, rect, id, &ix, act);
                            }
                            self.sticky_mark(ui, &painter, rect, id, act);
                            let l = life(p);
                            let mut txt = if l.is_empty() || compact { styled_name(p) } else { format!("{}  {}", styled_name(p), l) };
                            if self.settings.box_places && !compact && !photo_cards {
                                let pl = if !p.bp.trim().is_empty() { p.bp.trim() } else { p.dp.trim() };
                                if let Some(first) = pl.split(',').next().filter(|x| !x.trim().is_empty()) {
                                    txt.push_str(&format!("  \u{b7} {}", first.trim()));
                                }
                            }
                            if self.settings.box_ids && !compact {
                                txt.push_str(&format!("  #{}", id));
                            }
                            let ir = Rect::from_min_size(pos2(rect.min.x + 3.0, rect.min.y + 2.0), vec2(bh - 4.0, bh - 4.0));
                            // Classic and Compact are names only; Photo cards has the pictures
                            if photo_cards {
                                match self.portrait_src(p).filter(|_| self.settings.box_photos || photo_cards) {
                                    Some((uri, fr)) => put_photo(ui, ir, &uri, fr, if last_small { 3.0 } else { 6.0 }),
                                    None => {
                                        painter.rect_filled(ir, 3.0_f32, if is_sel { on_accent(accent).gamma_multiply(0.22) } else { hover_c });
                                        let initial = p.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".into());
                                        painter.text(ir.center(), Align2::CENTER_CENTER, initial, FontId::proportional(if last_small { 14.0 } else { 26.0 } * z), if is_sel { ink } else { head_c });
                                    }
                                }
                            }
                            let text_x = if photo_cards { rect.min.x + bh + 4.0 } else if compact { rect.min.x + 6.0 } else { rect.min.x + 10.0 };
                            let (pf0, pm0) = self.db.parents_ix(&ix, id);
                            let has_arrow = (g == gens - 1 && (pf0.is_some() || pm0.is_some())) || (g == 0 && !kids.is_empty());
                            let right_pad = 34.0 + if has_arrow { 24.0 } else { 0.0 };
                            let right_pad = if compact { 30.0 + if has_arrow { 18.0 } else { 0.0 } } else { right_pad };
                            let clip = Rect::from_min_max(rect.min + vec2(2.0, 2.0), pos2((rect.max.x - right_pad).max(text_x + 20.0), rect.max.y - 2.0));
                            if photo_cards && !last_small {
                                // name, years and birthplace on three lines
                                let pc = painter.with_clip_rect(clip);
                                crate::charts::fit_text(&pc, pos2(text_x + 2.0, rect.min.y + 13.0 * z), clip.max.x, styled_name(p), FontId::proportional(15.0 * z), ink);
                                crate::charts::fit_text(&pc, pos2(text_x + 2.0, rect.min.y + 31.0 * z), clip.max.x, l.as_str(), FontId::proportional(12.5 * z), ink.gamma_multiply(0.85));
                                let pl = if !p.bp.trim().is_empty() { p.bp.trim() } else { p.dp.trim() };
                                let mut third = pl.to_string();
                                if self.settings.box_ids {
                                    third = if third.is_empty() { format!("#{id}") } else { format!("{third}  #{id}") };
                                }
                                crate::charts::fit_text(&pc, pos2(text_x + 2.0, rect.min.y + 48.0 * z), clip.max.x, third, FontId::proportional(11.5 * z), if is_sel { ink } else { head_c });
                            } else {
                                crate::charts::fit_text(&painter.with_clip_rect(clip), pos2(text_x, rect.center().y), clip.max.x, txt, FontId::proportional(if last_small { 13.0 } else { font } * z), ink);
                            }
                            let mz = if compact { Rect::from_min_size(pos2(rect.max.x - 26.0, rect.min.y + 1.0), vec2(24.0, bh - 2.0)) } else { Rect::from_min_size(pos2(rect.max.x - 32.0, rect.min.y + 3.0), vec2(30.0, bh - 6.0)) };
                            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(mz), |ui| {
                                ui.menu_button(RichText::new("...").small(), |ui| self.person_menu(ui, id, act));
                            });
                            if g == gens - 1 {
                                let (pf, pm) = (pf0, pm0);
                                if pf.is_some() || pm.is_some() {
                                    let zone = Rect::from_min_size(pos2(rect.max.x - 56.0, rect.min.y), vec2(24.0, bh));
                                    let ra = ui.interact(zone, egui::Id::new(("arrow", i)), Sense::click());
                                    speak(&ra, crate::i18n::tr("Show this person's ancestors"));
                                    let c = if ra.hovered() { accent } else { head_c };
                                    let (cx, cyy) = (zone.center().x, zone.center().y);
                                    painter.add(egui::Shape::convex_polygon(
                                        vec![pos2(cx - 3.0, cyy - 6.0), pos2(cx - 3.0, cyy + 6.0), pos2(cx + 5.0, cyy)],
                                        c,
                                        Stroke::NONE,
                                    ));
                                    if ra.on_hover_text(crate::i18n::tr("Show this person's ancestors")).clicked() {
                                        *act = Some(Action::Select(id));
                                    }
                                }
                            }
                            if g == 0 && !kids.is_empty() {
                                let zone = Rect::from_min_size(pos2(rect.max.x - 56.0, rect.min.y), vec2(24.0, bh));
                                let ra = ui.interact(zone, egui::Id::new("arrow_down"), Sense::click());
                                speak(&ra, if kids.len() == 1 { crate::i18n::tr("Go down to this person's child") } else { crate::i18n::tr("Go down to one of this person's children") });
                                let c = if ra.hovered() { ink } else { on_accent(accent).gamma_multiply(0.75) };
                                let (cx, cyy) = (zone.center().x, zone.center().y);
                                painter.add(egui::Shape::convex_polygon(
                                    vec![pos2(cx + 3.0, cyy - 6.0), pos2(cx + 3.0, cyy + 6.0), pos2(cx - 5.0, cyy)],
                                    c,
                                    Stroke::NONE,
                                ));
                                let pid = egui::Id::new("kids_popup");
                                let ra = ra.on_hover_text(if kids.len() == 1 { crate::i18n::tr("Go down to this person's child") } else { crate::i18n::tr("Go down to one of this person's children") });
                                if ra.clicked() {
                                    if kids.len() == 1 {
                                        *act = Some(Action::Select(kids[0].0));
                                    } else {
                                        ui.memory_mut(|mm| mm.toggle_popup(pid));
                                    }
                                }
                                egui::popup_below_widget(ui, pid, &ra, egui::PopupCloseBehavior::CloseOnClick, |ui| {
                                    ui.set_min_width(220.0);
                                    for (k, l) in &kids {
                                        if ui.button(l.as_str()).clicked() {
                                            *act = Some(Action::Select(*k));
                                        }
                                    }
                                });
                            }
                            if is_hl {
                                painter.rect_stroke(rect, 5.0_f32, Stroke::new(3.0_f32, accent));
                            }
                            let r2 = r2.on_hover_ui(|ui| person_tip(ui, &self.db, id));
                            r2.context_menu(|ui| self.person_menu(ui, id, act));
                            if is_sel {
                                let w = rect.width().min(230.0);
                                let n_sc = self.db.partners(id).len() + kids.len();
                                let n_sib = self.db.siblings(id).len();
                                let label_sc = crate::i18n::trf("Spouse & children ({})", &["Spouse & children (", ")"], &[(n_sc).to_string()]);
                                let label_sib = crate::i18n::trf("Siblings ({})", &["Siblings (", ")"], &[(n_sib).to_string()]);
                                self.family_panel(ui, rect, w, id, label_sc, label_sib, act);
                            }
                            if r2.double_clicked() {
                                *act = Some(Action::TreeDouble(id));
                            } else if r2.clicked() {
                                *act = Some(Action::Highlight(id));
                            }
                        }
                        None => {
                            let child = if g > 0 { slots[g - 1][i / 2] } else { None };
                            if let Some(child) = child {
                                let r2 = ui.interact(rect, egui::Id::new(("ped", g, i)), Sense::click());
                                speak(&r2, if i % 2 == 0 { crate::i18n::tr("+ Add father") } else { crate::i18n::tr("+ Add mother") });
                                let fill = if r2.hovered() { hover_c } else { box_c.gamma_multiply(0.45) };
                                painter.rect(rect, 8.0_f32, fill, edge);
                                if r2.hovered() {
                                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                    let label = if i % 2 == 0 { crate::i18n::tr("+ Add father") } else { crate::i18n::tr("+ Add mother") };
                                    painter.text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(13.0), head_c);
                                }
                                if r2.clicked() {
                                    let k = if i % 2 == 0 { Kind::Father } else { Kind::Mother };
                                    *act = Some(Action::AddFor(child, k));
                                }
                            } else {
                                painter.rect(rect, 8.0_f32, box_c.gamma_multiply(0.45), edge);
                            }
                        }
                    }
                }
            }
        });
        self.float_bar(ui, view, act);
    }

    /// A compact, clickable person card: portrait (or initial), name, years and birthplace.
    pub(crate) fn mini_card(&self, ui: &mut egui::Ui, id: u32, tag: &str, current: bool, act: &mut Option<Action>) {
        let Some(p) = self.db.people.get(&id) else { return };
        let (_, edge, box_c, hover_c, ink_c, head_c, accent) = self.chart_colors(ui);
        let w = ui.available_width();
        let frame = egui::Frame::none().fill(box_c).stroke(edge).rounding(6.0).inner_margin(egui::Margin::symmetric(8.0, 6.0));
        let out = frame.show(ui, |ui| {
            ui.set_width((w - 18.0).max(40.0));
            ui.horizontal(|ui| {
                let (r, _) = ui.allocate_exact_size(vec2(40.0, 40.0), Sense::hover());
                match self.portrait_src(p) {
                    Some((uri, fr)) => put_photo(ui, r, &uri, fr, 5.0),
                    None => {
                        ui.painter().rect_filled(r, 5.0_f32, hover_c);
                        let initial = p.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "?".into());
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, initial, FontId::proportional(18.0), head_c);
                    }
                }
                // the card's own ink, softened, rather than the window's faint text colour,
                // which can all but vanish on the card
                let soft = ink_c.gamma_multiply(0.85);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    if !tag.is_empty() {
                        ui.label(RichText::new(crate::i18n::tr_dyn(tag)).size(12.5).color(soft));
                    }
                    ui.add(egui::Label::new(RichText::new(display_name(p)).size(15.0).strong().color(ink_c)).truncate());
                    let l = life(p);
                    if !l.is_empty() {
                        ui.label(RichText::new(l).color(soft));
                    }
                    if !p.bp.is_empty() {
                        ui.add(egui::Label::new(RichText::new(p.bp.as_str()).size(12.5).color(soft)).truncate());
                    }
                });
            });
        });
        let rect = out.response.rect;
        let r = ui.interact(rect, out.response.id.with("click"), Sense::click());
        if current {
            ui.painter().rect_stroke(rect, 6.0_f32, Stroke::new(2.0_f32, accent));
        } else if r.hovered() {
            ui.painter().rect_stroke(rect, 6.0_f32, Stroke::new(1.5_f32, accent.gamma_multiply(0.8)));
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        r.context_menu(|ui| self.person_menu(ui, id, act));
        if self.view == View::Family {
            self.family_click(ui, &r, id, act);
        } else if r.clicked() && !current {
            *act = Some(Action::Select(id));
        }
    }

    /// A click on someone on the Family tab. One click makes them the centre, but only once it is
    /// sure no second click follows: the cards move when the centre changes, so a double-click
    /// would otherwise land on whoever moved under the pointer.
    pub(crate) fn family_click(&self, ui: &egui::Ui, r: &egui::Response, id: u32, act: &mut Option<Action>) {
        let key = egui::Id::new("fam_click_wait");
        let now = ui.input(|i| i.time);
        if r.double_clicked() {
            ui.ctx().data_mut(|d| d.remove::<(u32, f64)>(key));
            *act = Some(Action::FamDouble(id));
            return;
        }
        if r.clicked() {
            ui.ctx().data_mut(|d| d.insert_temp(key, (id, now)));
        }
        let wait = ui.ctx().options(|o| o.input_options.max_double_click_delay);
        if let Some((who, at)) = ui.ctx().data(|d| d.get_temp::<(u32, f64)>(key)) {
            if who == id {
                if now - at > wait {
                    ui.ctx().data_mut(|d| d.remove::<(u32, f64)>(key));
                    if self.sel != Some(id) {
                        *act = Some(Action::Select(id));
                    }
                } else {
                    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(wait - (now - at) + 0.01));
                }
            }
        }
    }

    /// The couple, the marriage and the children of one family: the left side of the Family tab.
    pub(crate) fn family_main(&self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32, ids: &[u32], fx: usize) {
        let fid = ids[fx];
        let f = &self.db.fams[&fid];
        if ids.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(crate::i18n::trf("Spouses ({})", &["Spouses (", ")"], &[self.db.spouses(id).len().to_string()])).strong());
                for (i, fid2) in ids.iter().enumerate() {
                    let fm = &self.db.fams[fid2];
                    let other = if fm.h == Some(id) { fm.w } else { fm.h };
                    let mut label = other.and_then(|o| self.db.people.get(&o)).map(|p| p.name.clone()).filter(|n| !n.is_empty()).unwrap_or_else(|| format!("Family {}", i + 1));
                    let y = year(&fm.md);
                    if !y.is_empty() {
                        label.push_str(&format!(" ({})", y));
                    }
                    if ui.selectable_label(i == fx, label).clicked() {
                        *act = Some(Action::Fx(i));
                    }
                }
                ui.separator();
                if ui.add_enabled(fx > 0, egui::Button::new("<").small()).on_hover_text(crate::i18n::tr("Move this spouse earlier in the list")).clicked() {
                    *act = Some(Action::MoveFamily(id, fid, true));
                }
                if ui.add_enabled(fx + 1 < ids.len(), egui::Button::new(">").small()).on_hover_text(crate::i18n::tr("Move this spouse later in the list")).clicked() {
                    *act = Some(Action::MoveFamily(id, fid, false));
                }
            });
            ui.add_space(4.0);
        }
        // each spouse's own parents above them, as in a family group sheet
        ui.columns(2, |cols| {
            for (n, (slot, head)) in [(f.h, crate::i18n::tr("His parents")), (f.w, crate::i18n::tr("Her parents"))].into_iter().enumerate() {
                let ui = &mut cols[n];
                let Some(pid) = slot else {
                    ui.label(RichText::new(head).size(13.0).strong());
                    ui.label(crate::i18n::tr("not recorded"));
                    continue;
                };
                ui.horizontal(|ui| {
                    ui.label(RichText::new(head).size(13.0).strong());
                    if ui.small_button(crate::i18n::tr("Details...")).on_hover_text(crate::i18n::tr("Every set of parents, how each is related and how sure the link is")).clicked() {
                        *act = Some(Action::ParentsOf(pid));
                    }
                });
                let (pf, pm) = self.db.parents(pid);
                if pf.is_none() && pm.is_none() {
                    ui.label(RichText::new(crate::i18n::tr("No parents recorded")).color(ui.visuals().strong_text_color()));
                    continue;
                }
                ui.columns(2, |pc| {
                    for (k, par) in [pf, pm].into_iter().enumerate() {
                        if let Some(par) = par.filter(|x| self.db.people.contains_key(x)) {
                            let w = pc[k].available_width();
                            self.rel_card_w(&mut pc[k], act, par, "", w);
                        }
                    }
                });
            }
        });
        ui.add_space(8.0);
        ui.columns(2, |cols| {
            for (n, (slot, tag)) in [(f.h, "Husband"), (f.w, "Wife")].into_iter().enumerate() {
                match slot {
                    Some(pid) => {
                        self.mini_card(&mut cols[n], pid, tag, pid == id, act);
                        let ages = self.db.ages_line(pid, &f.md);
                        if !ages.is_empty() {
                            cols[n].label(RichText::new(ages).size(13.0).color(cols[n].visuals().strong_text_color()));
                        }
                    }
                    None => {
                        cols[n].group(|ui| {
                            ui.set_width(ui.available_width());
                            ui.label(RichText::new(crate::i18n::trv(tag)).small().weak());
                            ui.weak(crate::i18n::tr("not recorded"));
                            let label = if n == 0 { crate::i18n::tr("Add husband...") } else { crate::i18n::tr("Add wife...") };
                            if ui.small_button(label).on_hover_text(crate::i18n::tr("Adds the missing partner to this family, keeping its children")).clicked() {
                                *act = Some(Action::AddFor(id, Kind::PartnerIn(fid, n == 0)));
                            }
                        });
                    }
                }
            }
        });
        ui.add_space(4.0);
        let mut m = Vec::new();
        if !f.kind.is_empty() {
            m.push(f.kind.clone());
        }
        if !f.md.is_empty() {
            m.push(f.md.clone());
        }
        if !f.mp.is_empty() {
            m.push(f.mp.clone());
        }
        if let Some(e) = f.ending().and_then(|i| f.events.get(i)) {
            m.push(format!("{} {}", crate::couplewin::ending_name(&e.kind), show_date(&e.date)).trim().to_string());
        }
        ui.vertical_centered(|ui| {
            if m.is_empty() {
                ui.label(RichText::new(crate::i18n::tr("Marriage details not recorded")).size(14.0).color(ui.visuals().strong_text_color()));
            } else {
                ui.label(RichText::new(m.join("  \u{00b7}  ")).size(15.0).color(ui.visuals().strong_text_color()));
            }
            if ui.button(crate::i18n::tr("Marriage...")).on_hover_text(crate::i18n::tr("See or change everything about this marriage: date, place, how it ended, events, notes and sources")).clicked() {
                *act = Some(Action::Couple(fid));
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new(crate::i18n::trf("Children ({}), in order of birth", &["Children (", "), in order of birth"], &[(f.kids.len()).to_string()])).size(15.0).strong());
        if f.kids.is_empty() {
            ui.label(crate::i18n::tr("No children recorded"));
        } else {
            // one child to a row, oldest first, like a family group sheet: son or daughter, an
            // adoption or the like, where they were born and died, and their own family; as wide
            // as the husband's card above, so no long empty stretch runs to the right
            let full = ui.available_width();
            let w = ((full - ui.spacing().item_spacing.x) / 2.0).max(380.0).min(full);
            for k in f.kids.iter().copied().filter(|k| self.db.people.contains_key(k)) {
                let kp = &self.db.people[&k];
                let mut parts: Vec<String> = vec![match kp.sex.as_str() {
                    "M" => crate::i18n::tr("Son").to_string(),
                    "F" => crate::i18n::tr("Daughter").to_string(),
                    _ => crate::i18n::tr("Child").to_string(),
                }];
                let note = self.db.child_note(fid, k);
                let note = note.trim().trim_matches(|c| c == '(' || c == ')').to_string();
                if !note.is_empty() {
                    parts[0] = format!("{}, {}", parts[0], note);
                }
                let born = [kp.bd.trim(), kp.bp.trim()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
                if !born.is_empty() {
                    parts.push(format!("{} {}", crate::i18n::tr("b."), born));
                }
                let died = [kp.dd.trim(), kp.dp.trim()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
                if !died.is_empty() {
                    parts.push(format!("{} {}", crate::i18n::tr("d."), died));
                }
                let sp = self.db.fams_of(k).len();
                let own = self.db.children_of(k).len();
                if sp > 0 || own > 0 {
                    let mut fam = Vec::new();
                    if sp > 0 {
                        fam.push(crate::i18n::trf("{} spouse(s)", &["", " spouse(s)"], &[sp.to_string()]));
                    }
                    if own > 0 {
                        fam.push(crate::i18n::trf("{} children", &["", " children"], &[own.to_string()]));
                    }
                    parts.push(fam.join(", "));
                }
                let letters = if self.settings.show_lds { self.db.lds_letters(k) } else { String::new() };
                self.rel_card_right(ui, act, k, &parts.join("  \u{00b7}  "), w, &letters);
                ui.add_space(2.0);
            }
            if self.settings.show_lds {
                ui.label(RichText::new(crate::i18n::tr("LDS ordinances: B baptism, C confirmation, I initiatory, E endowment, P sealed to parents, S sealed to spouse")).small().weak());
            }
        }
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.button(crate::i18n::tr("Add child")).clicked() {
                *act = Some(Action::Add(Kind::Child(Some(fid))));
            }
            if ui.button(crate::i18n::tr("Notes and sources...")).on_hover_text(crate::i18n::tr("The notes and sources of a person and their marriages, in one place")).clicked() {
                *act = Some(Action::Papers(id, None));
            }
            if ui.button(crate::i18n::tr("Print family group sheet")).clicked() {
                *act = Some(Action::PrintFamily);
            }
            let ask = egui::Id::new("swap_ask");
            if ui.ctx().data(|d| d.get_temp::<u32>(ask)) == Some(fid) {
                // asked first, so a stray click changes nothing
                ui.label(RichText::new(crate::i18n::tr("Swap the husband and wife of this family?")).strong());
                if ui.button(crate::i18n::tr("Swap them")).clicked() {
                    *act = Some(Action::SwapPartners(fid));
                    ui.ctx().data_mut(|d| d.remove::<u32>(ask));
                }
                if ui.button(crate::i18n::tr("Cancel")).clicked() {
                    ui.ctx().data_mut(|d| d.remove::<u32>(ask));
                }
            } else if ui.button(crate::i18n::tr("Swap husband and wife...")).on_hover_text(crate::i18n::tr("For a family entered the wrong way round: the two trade places (Edit > Undo puts them back)")).clicked() {
                ui.ctx().data_mut(|d| d.insert_temp(ask, fid));
            }
        });
    }

    /// The family the Family tab shows for the selected person (their own, or their parents'
    /// when they have none).
    pub(crate) fn shown_family(&self) -> Option<u32> {
        let id = self.sel.filter(|s| self.db.people.contains_key(s))?;
        let ids = self.db.fams_of(id);
        if ids.is_empty() {
            return self.db.famc(id);
        }
        ids.get(self.fx.min(ids.len() - 1)).copied()
    }

    /// Parents, siblings, partners and other relationships of the selected person: the right side.
    pub(crate) fn family_side(&self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32, fx: usize) {
        ui.label(RichText::new(crate::i18n::tr("Relationships")).strong().size(16.0));
        ui.add_space(4.0);
        let sets = self.db.parent_families(id);
        if sets.is_empty() {
            ui.weak(crate::i18n::tr("No parents recorded"));
            ui.horizontal(|ui| {
                if ui.small_button(crate::i18n::tr("Add father")).clicked() {
                    *act = Some(Action::Add(Kind::Father));
                }
                if ui.small_button(crate::i18n::tr("Add mother")).clicked() {
                    *act = Some(Action::Add(Kind::Mother));
                }
            });
        }
        // one heading for each set of parents (birth, adoptive, step...), the father and mother
        // under it, so someone in two sets is not mistaken for a second father
        // the parents the middle already shows (above the person, or as the family itself when
        // they have none of their own) are not repeated: only other sets, adoptive, step...
        let main_set = self.db.famc(id);
        for f in sets.iter().filter(|f| Some(**f) != main_set) {
            let fm = &self.db.fams[f];
            let bio = rel_is_bio(&fm.rel_to(id, true)) && rel_is_bio(&fm.rel_to(id, false));
            let head = if bio {
                crate::i18n::tr("Birth parents").to_string()
            } else {
                let r = if !rel_is_bio(&fm.rel_to(id, true)) { fm.rel_to(id, true) } else { fm.rel_to(id, false) };
                crate::i18n::trf("Parents ({})", &["Parents (", ")"], &[rel_name(&r).to_lowercase()])
            };
            ui.label(RichText::new(head).size(13.0).strong());
            for (slot, father) in [(fm.h, true), (fm.w, false)] {
                let Some(pid) = slot.filter(|p| self.db.people.contains_key(p)) else { continue };
                self.rel_card(ui, act, pid, if father { crate::i18n::tr("father") } else { crate::i18n::tr("mother") });
            }
            ui.add_space(4.0);
        }
        let sibs = self.db.siblings(id);
        if !sibs.is_empty() {
            egui::CollapsingHeader::new(RichText::new(crate::i18n::trf("Brothers and sisters ({})", &["Brothers and sisters (", ")"], &[(sibs.len()).to_string()])).size(13.0).strong()).id_salt("fam_sibs2").default_open(true).show(ui, |ui| {
                let mine = self.db.parent_families(id);
                for sid in &sibs {
                    let half = !mine.iter().any(|f| self.db.fams[f].kids.contains(sid) && self.db.fams[f].h.is_some() && self.db.fams[f].w.is_some());
                    if !self.db.people.contains_key(sid) {
                        continue;
                    }
                    self.rel_card(ui, act, *sid, if half { crate::lifeevents::word_for(&self.db.people[sid].sex, crate::i18n::tr("half brother"), crate::i18n::tr("half sister"), crate::i18n::tr("half brother or sister")) } else { "" });
                }
            });
        }
        // other marriages: the families not shown in the middle (that one is already there)
        let fams = self.db.fams_of(id);
        if fams.len() > 1 {
            ui.add_space(6.0);
            ui.label(RichText::new(crate::i18n::trf("Other marriages ({})", &["Other marriages (", ")"], &[(fams.len() - 1).to_string()])).size(13.0).strong());
            for (i, fid) in fams.iter().enumerate() {
                if i == fx {
                    continue;
                }
                let fm = &self.db.fams[fid];
                let other = if fm.h == Some(id) { fm.w } else { fm.h };
                let y = year(&fm.md);
                let mut note = if fm.kind.is_empty() { crate::i18n::tr("spouse").to_string() } else { fm.kind.to_lowercase() };
                if !y.is_empty() {
                    note.push_str(&format!(" {}", y));
                }
                let n = fm.kids.iter().filter(|k| self.db.people.contains_key(k)).count();
                if n > 0 {
                    note.push_str(&format!("  \u{00b7}  {}", crate::i18n::trf("{} children", &["", " children"], &[n.to_string()])));
                }
                match other.filter(|o| self.db.people.contains_key(o)) {
                    Some(o) => self.rel_card(ui, act, o, &note),
                    None => {
                        ui.label(crate::i18n::tr("Partner not recorded"));
                    }
                }
                if ui.small_button(crate::i18n::tr("Show this family")).clicked() {
                    *act = Some(Action::Fx(i));
                }
                ui.add_space(4.0);
            }
        } else if fams.is_empty() {
            ui.add_space(6.0);
            ui.label(RichText::new(crate::i18n::tr("No partner recorded")).color(ui.visuals().strong_text_color()));
            if ui.small_button(crate::i18n::tr("Add spouse")).clicked() {
                *act = Some(Action::Add(Kind::Spouse));
            }
        }
        let assoc: Vec<(u32, String)> = self.db.people.get(&id).map(|p| p.assoc.iter().map(|a| (a.other, a.role.clone())).collect()).unwrap_or_default();
        let assoc_of = self.db.kin_extras(id).assoc_of;
        if !assoc.is_empty() || !assoc_of.is_empty() {
            ui.add_space(4.0);
            ui.label(RichText::new(crate::i18n::tr("Other relationships")).strong());
            for (o, role) in &assoc {
                if let Some(p) = self.db.people.get(o) {
                    ui.horizontal_wrapped(|ui| {
                        ui.weak(role.as_str());
                        if ui.link(display_name(p)).clicked() {
                            *act = Some(Action::Select(*o));
                        }
                    });
                }
            }
            for (o, role) in &assoc_of {
                if let Some(p) = self.db.people.get(o) {
                    ui.horizontal_wrapped(|ui| {
                        ui.weak(crate::i18n::trf("is the {} of", &["is the ", " of"], std::slice::from_ref(role)));
                        if ui.link(display_name(p)).clicked() {
                            *act = Some(Action::Select(*o));
                        }
                    });
                }
            }
        }
    }

    pub(crate) fn family_view(&self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        if self.settings.bg_family {
            self.paint_tab_picture(ui, false);
        }
        let Some(id) = self.sel.filter(|s| self.db.people.contains_key(s)) else { return };
        self.nav_bar(ui, act);
        let mut ids = self.db.fams_of(id);
        if ids.is_empty() {
            if let Some(f) = self.db.famc(id) {
                ids.push(f);
            }
        }
        let fx = self.fx.min(ids.len().saturating_sub(1));
        // someone with no family of their own is shown in their parents' family
        let shown = if self.db.fams_of(id).is_empty() { ids.first().copied() } else { None };
        ui.data_mut(|d| d.insert_temp(egui::Id::new("fam_shown_parents"), shown));
        ui.add_space(4.0);
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let avail = ui.available_width();
            let side_w = 300.0f32;
            if avail > 860.0 {
                ui.horizontal_top(|ui| {
                    let main_w = avail - side_w - 24.0;
                    ui.allocate_ui_with_layout(vec2(main_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(main_w);
                        if ids.is_empty() {
                            self.family_empty(ui, act);
                        } else {
                            self.family_main(ui, act, id, &ids, fx);
                        }
                    });
                    ui.add_space(8.0);
                    ui.allocate_ui_with_layout(vec2(side_w, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                        ui.set_width(side_w);
                        self.family_side(ui, act, id, fx);
                    });
                });
            } else {
                if ids.is_empty() {
                    self.family_empty(ui, act);
                } else {
                    self.family_main(ui, act, id, &ids, fx);
                }
                ui.add_space(10.0);
                ui.separator();
                self.family_side(ui, act, id, fx);
            }
        });
    }

    pub(crate) fn family_empty(&self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        ui.label(crate::i18n::tr("No family group yet."));
        ui.horizontal(|ui| {
            if ui.button(crate::i18n::tr("Add spouse")).clicked() {
                *act = Some(Action::Add(Kind::Spouse));
            }
            if ui.button(crate::i18n::tr("Add child")).clicked() {
                *act = Some(Action::Add(Kind::Child(None)));
            }
        });
    }
}

#[cfg(test)]
mod see_through_tests {
    use super::*;

    #[test]
    fn names_on_see_through_cards_can_be_read_over_any_picture() {
        for step in 0..=10 {
            let clear = step as f32 / 10.0;
            for (dark, card, ink) in [(false, Color32::WHITE, Color32::from_rgb(31, 35, 40)), (true, shift(default_bg(), 40), Color32::from_rgb(236, 238, 240)), (true, shift(default_bg(), 56), Color32::from_rgb(236, 238, 240))] {
                let [r, g, b, a] = clear_card(card, clear, dark).to_srgba_unmultiplied();
                for behind in [0.0f32, 128.0, 255.0] {
                    let k = a as f32 / 255.0;
                    let m = |x: u8| (x as f32 * k + behind * (1.0 - k)) as u8;
                    let c = crate::settings::contrast(ink, Color32::from_rgb(m(r), m(g), m(b)));
                    assert!(c >= 4.5, "dark {dark}, clear {clear}, over {behind}: {c}");
                }
            }
        }
    }
}

#[cfg(test)]
mod picture_tests {
    use super::*;

    #[test]
    fn a_pictures_tone_is_its_average() {
        let mut i = image::RgbImage::from_pixel(2, 1, image::Rgb([200, 100, 0]));
        i.put_pixel(1, 0, image::Rgb([100, 100, 50]));
        assert_eq!(average(&i), Color32::from_rgb(150, 100, 25));
    }
}

/// The summary shown when the pointer rests on a person in a chart: name and dates, where they
/// were born and died, their partners, and how many children and sources they have.
pub(crate) fn person_tip(ui: &mut egui::Ui, db: &Db, id: u32) {
    let Some(p) = db.people.get(&id) else { return };
    let (a, b) = desc_lines(db, id);
    ui.label(RichText::new(a).strong());
    for (k, d, pl) in [("b.", &p.bd, &p.bp), ("d.", &p.dd, &p.dp)] {
        let t = [d.trim(), pl.trim()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ");
        if !t.is_empty() {
            ui.label(format!("{} {}", crate::i18n::tr(k), t));
        }
    }
    if let Some(b) = b {
        ui.label(b);
    }
    let kids = db.children_of(id).len();
    let cites = crate::person_edit::cited_sources(p).len() + p.sources.iter().filter(|c| c.sid.is_none()).count();
    ui.label(RichText::new(crate::i18n::trf("{} children, {} sources  #{}", &["", " children, ", " sources  #", ""], &[kids.to_string(), cites.to_string(), id.to_string()])).small().weak());
}
