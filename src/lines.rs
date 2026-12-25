//! The father's line and the mother's line (a person and their father, his father and so on,
//! or their mother, her mother...), and the list of trees offered by the floating toolbar and
//! View > Tree.

use super::*;

/// The trees, in the order the floating toolbar and View > Tree list them.
pub(crate) const TREE_VIEWS: [&str; 10] = ["Pedigree across (landscape)", "Pedigree upright (portrait)", "Fan chart", "Hourglass", "Descendants", "First ancestor", "Father's line", "Mother's line", "Bowtie (his and her ancestors)", "Friends and neighbors (the FAN club)"];

/// What the Trees tab shows for tree `k` of `TREE_VIEWS`: (ped_mode, ped_style). The across
/// pedigree keeps the style in use unless it was the upright one.
pub(crate) fn tree_view_mode(k: u8, style: u8) -> (u8, u8) {
    match k {
        0 => (0, if style == 3 { 1 } else { style }),
        1 => (0, 3),
        2 => (1, style),
        3 => (2, style),
        4 => (3, style),
        5 => (6, style),
        6 => (4, style),
        7 => (5, style),
        8 => (7, style),
        _ => (8, style),
    }
}

impl App {
    /// Which tree's size is meant: the one showing (the Descendants view is a tree too).
    fn zoom_key(&self) -> u8 {
        if self.view == View::Descendants { 4 } else { tree_view_now(self.settings.ped_mode, self.settings.ped_style) as u8 }
    }

    /// The size of the tree that is showing. Each tree keeps its own.
    pub(crate) fn zoom(&self) -> f32 {
        self.settings.zooms.get(&self.zoom_key()).copied().unwrap_or(self.settings.zoom)
    }

    pub(crate) fn set_zoom(&mut self, z: f32) {
        self.settings.zooms.insert(self.zoom_key(), z.clamp(0.25, 1.8));
    }
}

/// Which of `TREE_VIEWS` is showing.
pub(crate) fn tree_view_now(mode: u8, style: u8) -> usize {
    match mode {
        0 if style == 3 => 1,
        0 => 0,
        1 => 2,
        2 => 3,
        3 => 4,
        6 => 5,
        4 => 6,
        7 => 8,
        8 => 9,
        _ => 7,
    }
}

impl App {
    /// The list of trees, the one showing picked (the floating toolbar and View > Tree).
    pub(crate) fn tree_view_list(&self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let now = if self.view == View::Pedigree { Some(tree_view_now(self.settings.ped_mode, self.settings.ped_style)) } else { None };
        for (k, l) in TREE_VIEWS.iter().enumerate() {
            if ui.selectable_label(now == Some(k), crate::i18n::trv(l)).clicked() {
                *act = Some(Action::TreeView(k as u8));
                ui.close_menu();
                ui.memory_mut(|m| m.close_popup());
            }
        }
    }

    /// A person and the ancestors straight up one line: their father, his father and so on
    /// (`mother` false), or their mother, her mother... The person first, the furthest back last.
    pub(crate) fn direct_line(&self, id: u32, mother: bool) -> Vec<u32> {
        let ix = self.db.index();
        let mut line = vec![id];
        let mut seen: HashSet<u32> = HashSet::from([id]);
        let mut cur = id;
        while line.len() < 60 {
            let (f, m) = self.db.parents_ix(&ix, cur);
            match if mother { m } else { f } {
                Some(p) if self.db.people.contains_key(&p) && seen.insert(p) => {
                    line.push(p);
                    cur = p;
                }
                _ => break,
            }
        }
        line
    }

    /// The father's line (`ped_mode` 4) or the mother's line (5): one row for each generation,
    /// the furthest back at the top and this person at the bottom. Each ancestor is beside the
    /// partner they had the next one down with, and the row says who they are to this person.
    pub(crate) fn line_chart(&self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let Some(sel) = self.sel.filter(|s| self.db.people.contains_key(s)) else { return };
        let mother = self.settings.ped_mode == 5;
        let z = self.zoom();
        let line = self.direct_line(sel, mother);
        self.nav_bar(ui, act);
        ui.horizontal_wrapped(|ui| {
            self.ped_mode_switch(ui, act);
            ui.label(crate::i18n::trf("{} generations", &["", " generations"], &[line.len().to_string()]));
            self.row_zoom_and_print(ui, z, act);
        });
        if line.len() == 1 {
            ui.label(if mother { crate::i18n::tr("No mother recorded yet. Open the Person tab and use Add mother.") } else { crate::i18n::tr("No father recorded yet. Open the Person tab and use Add father.") });
        }
        let (lw, bw, bh, pitch, gap, top) = (230.0f32 * z, 270.0f32 * z, 46.0f32 * z, 82.0f32 * z, 40.0f32 * z, 16.0f32 * z);
        let rows = line.len();
        let tw = lw + bw * 2.0 + gap + 12.0;
        let th = rows as f32 * pitch + top + 10.0;
        if self.fit_req {
            crate::views::recentre(ui.ctx());
            let av = ui.available_size();
            let zw = (av.x - crate::views::FIT_SPARE) / (230.0 + 270.0 * 2.0 + 40.0 + 12.0);
            let zh = (av.y - 20.0) / (rows as f32 * 82.0 + 26.0);
            *act = Some(Action::SetZoom(zw.min(zh).clamp(0.25, 1.8)));
        }
        let ix = self.db.index();
        let (line_s, edge, box_c, hover_c, ink_c, head_c, accent) = self.chart_colors(ui);
        let dark = ui.visuals().dark_mode;
        self.paint_stage(ui);
        let view = chart_canvas(ui, ("line", sel, mother, z.to_bits()), vec2(tw, th), |ui| {
            let (resp, mut painter) = ui.allocate_painter(vec2(tw, th), Sense::hover());
            let o = resp.rect.min + vec2(6.0, 0.0);
            painter.set_clip_rect(ui.clip_rect());
            if resp.hovered() {
                let zd = crate::views::chart_pinch(ui);
                if (zd - 1.0).abs() > 0.001 {
                    *act = Some(Action::SetZoom((z * zd).clamp(0.25, 1.8)));
                }
            }
            for (g, &id) in line.iter().enumerate() {
                // the furthest back at the top
                let row = rows - 1 - g;
                let y = o.y + top + row as f32 * pitch;
                let main = Rect::from_min_size(pos2(o.x + lw, y), vec2(bw, bh));
                // who they are to this person: 2, 4, 8... up the father's line; 3, 7, 15... up the mother's
                let k = if g == 0 { 1 } else if mother { (1usize << (g + 1)) - 1 } else { 1usize << g };
                let word = if g == 0 { crate::i18n::tr("This person").to_string() } else { crate::charts::ancestor_word(k) };
                painter.text(pos2(o.x + lw - 14.0, main.center().y), Align2::RIGHT_CENTER, word, FontId::proportional(13.0 * z), head_c);
                // the line down to the next one
                if g > 0 {
                    let below = Rect::from_min_size(pos2(o.x + lw, y + pitch), vec2(bw, bh));
                    painter.line_segment([pos2(main.center().x, main.max.y), pos2(below.center().x, below.min.y)], line_s);
                }
                // the partner they had the next one down with
                let partner = if g == 0 {
                    None
                } else {
                    let (f, m) = self.db.parents_ix(&ix, line[g - 1]);
                    if mother { f } else { m }
                };
                if let Some(pid) = partner.filter(|p| self.db.people.contains_key(p)) {
                    let pr = Rect::from_min_size(pos2(main.max.x + gap, y), vec2(bw, bh));
                    painter.line_segment([pos2(main.max.x, main.center().y), pos2(pr.min.x, pr.center().y)], line_s);
                    painter.text(pos2(main.max.x + gap / 2.0, main.center().y - 9.0 * z), Align2::CENTER_CENTER, "+", FontId::proportional(13.0 * z), head_c);
                    self.line_card(ui, &painter, pr, pid, false, (edge, box_c, hover_c, ink_c, accent, dark), z, act);
                }
                self.line_card(ui, &painter, main, id, g == 0, (edge, box_c, hover_c, ink_c, accent, dark), z, act);
            }
        });
        self.float_bar(ui, view, act);
    }

    /// One card of the line charts: name and years, and birth and death places underneath.
    #[allow(clippy::too_many_arguments)]
    fn line_card(&self, ui: &mut egui::Ui, painter: &egui::Painter, rect: Rect, id: u32, is_root: bool, c: (Stroke, Color32, Color32, Color32, Color32, bool), z: f32, act: &mut Option<Action>) {
        let (edge, box_c, hover_c, ink_c, accent, dark) = c;
        let Some(p) = self.db.people.get(&id) else { return };
        let r = ui.interact(rect, egui::Id::new(("line_card", id)), Sense::click());
        speak_person(&r, &self.db, id);
        let is_hl = self.hl == Some(id) && !is_root;
        let fill = if is_root {
            accent
        } else if is_hl {
            accent.gamma_multiply(0.35)
        } else if r.hovered() {
            hover_c
        } else {
            box_c
        };
        let ink = if is_root { on_accent(accent) } else { ink_c };
        card(painter, rect, 8.0, fill, edge, dark);
        if is_root {
            painter.rect_stroke(rect.expand(2.5), 10.0_f32, Stroke::new(2.5_f32, ink_c));
        }
        if is_hl {
            painter.rect_stroke(rect, 5.0_f32, Stroke::new(3.0_f32, accent));
        }
        let l = life(p);
        let first = if l.is_empty() { styled_name(p) } else { format!("{}  {}", styled_name(p), l) };
        let places: Vec<&str> = [p.bp.trim(), p.dp.trim()].into_iter().filter(|x| !x.is_empty()).collect();
        let clip = painter.with_clip_rect(rect.shrink(3.0));
        if places.is_empty() {
            crate::charts::fit_text(&clip, pos2(rect.min.x + 10.0, rect.center().y), rect.max.x - 4.0, first, FontId::proportional(14.0 * z), ink);
        } else {
            let second = if places.len() == 2 && places[0] != places[1] { format!("{} \u{2013} {}", places[0], places[1]) } else { places[0].to_string() };
            crate::charts::fit_text(&clip, pos2(rect.min.x + 10.0, rect.min.y + rect.height() * 0.32), rect.max.x - 4.0, first, FontId::proportional(14.0 * z), ink);
            crate::charts::fit_text(&clip, pos2(rect.min.x + 10.0, rect.min.y + rect.height() * 0.73), rect.max.x - 4.0, second, FontId::proportional(11.5 * z), ink.gamma_multiply(0.72));
        }
        r.context_menu(|ui| self.person_menu(ui, id, act));
        self.sticky_mark(ui, painter, rect, id, act);
        if r.double_clicked() {
            *act = Some(Action::TreeDouble(id));
        } else if r.clicked() {
            *act = Some(Action::Highlight(id));
        }
    }
}

#[cfg(test)]
#[test]
fn each_tree_keeps_its_own_size() {
    let mut app = App::for_test(crate::sample::sample_family());
    app.view = View::Pedigree;
    app.settings.ped_mode = 3;
    app.set_zoom(0.5);
    assert_eq!(app.zoom(), 0.5);
    app.settings.ped_mode = 0;
    assert_eq!(app.zoom(), 1.0, "zooming the descendants leaves the pedigree alone");
    app.set_zoom(1.5);
    app.settings.ped_style = 3;
    assert_eq!(app.zoom(), 1.0, "the upright tree is one of its own");
    app.settings.ped_mode = 3;
    assert_eq!(app.zoom(), 0.5);
    app.view = View::Descendants;
    assert_eq!(app.zoom(), 0.5);
}
