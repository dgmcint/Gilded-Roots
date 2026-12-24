//! The bowtie chart: a couple in the middle, his ancestors spreading out to the left and hers to
//! the right, so both sides of a family are on one chart. For someone with no partner, their
//! father's side is on the left and their mother's on the right.

use super::*;

/// How many generations each side of the bowtie shows (the couple counted as the first).
pub(crate) fn bowtie_gens(gens: usize) -> usize {
    gens.clamp(3, 5)
}

impl App {
    /// Who goes in the middle of the bowtie: (left person, right person, the person below them
    /// when the two are their parents).
    pub(crate) fn bowtie_roots(&self, sel: u32) -> (Option<u32>, Option<u32>, Option<u32>) {
        let fid = self.db.fams_of(sel).get(self.fx).copied().or_else(|| self.db.fams_of(sel).first().copied());
        if let Some(f) = fid.and_then(|f| self.db.fams.get(&f)) {
            if f.h.is_some() || f.w.is_some() {
                return (f.h, f.w, None);
            }
        }
        let (fa, mo) = self.db.parents(sel);
        (fa, mo, Some(sel))
    }

    /// The ancestors of `root` by Ahnentafel number (1 = root, 2 and 3 their parents, 4-7 the
    /// grandparents...), up to `gens` generations.
    fn ahnentafel(&self, root: Option<u32>, gens: usize) -> HashMap<usize, u32> {
        let ix = self.db.index();
        let mut m = HashMap::new();
        if let Some(r) = root.filter(|r| self.db.people.contains_key(r)) {
            m.insert(1usize, r);
        }
        for n in 1..(1usize << (gens - 1)) {
            if let Some(&id) = m.get(&n) {
                let (f, mo) = self.db.parents_ix(&ix, id);
                if let Some(f) = f.filter(|x| self.db.people.contains_key(x)) {
                    m.insert(2 * n, f);
                }
                if let Some(mo) = mo.filter(|x| self.db.people.contains_key(x)) {
                    m.insert(2 * n + 1, mo);
                }
            }
        }
        m
    }

    pub(crate) fn bowtie_chart(&self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let Some(sel) = self.sel.filter(|s| self.db.people.contains_key(s)) else { return };
        let z = self.zoom();
        let g = bowtie_gens(self.settings.gens);
        let (left, right, below) = self.bowtie_roots(sel);
        let (la, ra) = (self.ahnentafel(left, g), self.ahnentafel(right, g));
        self.nav_bar(ui, act);
        ui.horizontal_wrapped(|ui| {
            self.ped_mode_switch(ui, act);
            ui.label(crate::i18n::tr("Generations:"));
            if ui.small_button("-").clicked() && g > 3 {
                *act = Some(Action::SetGens(g - 1));
            }
            ui.label(g.to_string());
            if ui.small_button("+").clicked() && g < 5 {
                *act = Some(Action::SetGens(g + 1));
            }
            self.row_zoom_and_print(ui, z, act);
        });
        if left.is_none() && right.is_none() {
            ui.label(crate::i18n::tr("No partner or parents recorded yet, so there is no bowtie to draw. Add them on the Person tab."));
            return;
        }
        // sizes: each side has g columns, the slots of the furthest generation set the height
        let (bw, bh, gap, pitch, top) = (210.0f32 * z, 46.0f32 * z, 34.0f32 * z, 54.0f32 * z, 34.0f32 * z);
        // each side as deep as its ancestors go (at least one column), so no empty room is kept
        let depth = |m: &HashMap<usize, u32>| m.keys().map(|n| (usize::BITS - n.leading_zeros()) as usize).max().unwrap_or(1).max(1);
        let (ld, rd) = (depth(&la), depth(&ra));
        let slots = 1usize << (ld.max(rd) - 1);
        let below_h = if below.is_some() { bh + 40.0 * z } else { 0.0 };
        let tw = (ld + rd) as f32 * (bw + gap) + gap;
        let th = top + slots as f32 * pitch + below_h + 16.0;
        if self.fit_req {
            crate::views::recentre(ui.ctx());
            let av = ui.available_size();
            let w1 = (ld + rd) as f32 * (210.0 + 34.0) + 34.0;
            let h1 = 34.0 + slots as f32 * 54.0 + if below.is_some() { 86.0 } else { 0.0 } + 16.0;
            let zw = (av.x - crate::views::FIT_SPARE) / w1;
            let zh = (av.y - 20.0) / h1;
            *act = Some(Action::SetZoom(zw.min(zh).clamp(0.25, 1.8)));
        }
        let (line_s, edge, box_c, hover_c, ink_c, head_c, accent) = self.chart_colors(ui);
        let dark = ui.visuals().dark_mode;
        self.paint_stage(ui);
        let view = chart_canvas(ui, ("bowtie", sel, g, z.to_bits()), vec2(tw, th), |ui| {
            let (resp, painter) = ui.allocate_painter(vec2(tw, th), Sense::hover());
            let o = resp.rect.min;
            let mut painter = painter;
            painter.set_clip_rect(ui.clip_rect());
            if resp.hovered() {
                let zd = crate::views::chart_pinch(ui);
                if (zd - 1.0).abs() > 0.001 {
                    *act = Some(Action::SetZoom((z * zd).clamp(0.25, 1.8)));
                }
            }
            let cx = o.x + gap / 2.0 + ld as f32 * (bw + gap);
            // the card of Ahnentafel number n on one side: its generation is its column
            let rect_of = |n: usize, right: bool| -> Rect {
                let k = (usize::BITS - 1 - n.leading_zeros()) as usize; // 0 for the root
                let i = n - (1 << k);
                let per = slots >> k;
                let y = o.y + top + (i * per) as f32 * pitch + per as f32 * pitch / 2.0 - bh / 2.0;
                let x = if right { cx + gap / 2.0 + k as f32 * (bw + gap) } else { cx - gap / 2.0 - bw - k as f32 * (bw + gap) };
                Rect::from_min_size(pos2(x, y), vec2(bw, bh))
            };
            // column headings: who each generation is to the couple
            for k in 0..ld.max(rd) {
                let word = match k {
                    0 => String::new(),
                    1 => crate::i18n::tr("Parents").to_string(),
                    2 => crate::i18n::tr("Grandparents").to_string(),
                    3 => crate::i18n::tr("Great-grandparents").to_string(),
                    _ => crate::i18n::tr("2nd great-grandparents").to_string(),
                };
                for right in [false, true] {
                    if k >= if right { rd } else { ld } {
                        continue;
                    }
                    let r = rect_of(1 << k, right);
                    painter.text(pos2(r.center().x, o.y + 12.0 * z), Align2::CENTER_CENTER, &word, FontId::proportional(13.0 * z), head_c);
                }
            }
            for (side, right) in [(&la, false), (&ra, true)] {
                for (&n, &id) in side.iter() {
                    let r = rect_of(n, right);
                    // the line to the child this one is a parent of
                    if n > 1 {
                        let c = rect_of(n / 2, right);
                        let (from_x, to_x) = if right { (c.max.x, r.min.x) } else { (c.min.x, r.max.x) };
                        let mid = (from_x + to_x) / 2.0;
                        painter.line_segment([pos2(from_x, c.center().y), pos2(mid, c.center().y)], line_s);
                        painter.line_segment([pos2(mid, c.center().y), pos2(mid, r.center().y)], line_s);
                        painter.line_segment([pos2(mid, r.center().y), pos2(to_x, r.center().y)], line_s);
                    }
                    let is_root = below.is_none() && Some(id) == self.sel;
                    self.bowtie_card(ui, &painter, r, id, is_root, (edge, box_c, hover_c, ink_c, accent, dark), z, act);
                }
            }
            // the couple joined in the middle, and the child below when the two are parents
            let (l1, r1) = (rect_of(1, false), rect_of(1, true));
            if la.contains_key(&1) && ra.contains_key(&1) {
                painter.line_segment([pos2(l1.max.x, l1.center().y), pos2(r1.min.x, r1.center().y)], line_s);
                painter.text(pos2(cx, l1.center().y - 10.0 * z), Align2::CENTER_CENTER, "+", FontId::proportional(14.0 * z), head_c);
            }
            if let Some(b) = below {
                let br = Rect::from_min_size(pos2(cx - bw / 2.0, l1.max.y.max(r1.max.y) + 40.0 * z), vec2(bw, bh));
                painter.line_segment([pos2(cx, l1.center().y), pos2(cx, br.min.y)], line_s);
                self.bowtie_card(ui, &painter, br, b, true, (edge, box_c, hover_c, ink_c, accent, dark), z, act);
            }
        });
        self.float_bar(ui, view, act);
    }

    /// One card of the bowtie: name and years, and the birth place underneath.
    #[allow(clippy::too_many_arguments)]
    fn bowtie_card(&self, ui: &mut egui::Ui, painter: &egui::Painter, rect: Rect, id: u32, is_root: bool, c: (Stroke, Color32, Color32, Color32, Color32, bool), z: f32, act: &mut Option<Action>) {
        let (edge, box_c, hover_c, ink_c, accent, dark) = c;
        let Some(p) = self.db.people.get(&id) else { return };
        let r = ui.interact(rect, egui::Id::new(("bowtie_card", id, rect.min.x as i32)), Sense::click());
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
        if is_hl {
            painter.rect_stroke(rect, 5.0_f32, Stroke::new(3.0_f32, accent));
        }
        let l = life(p);
        let clip = painter.with_clip_rect(rect.shrink(3.0));
        crate::charts::fit_text(&clip, pos2(rect.min.x + 9.0, rect.min.y + rect.height() * 0.32), rect.max.x - 4.0, styled_name(p), FontId::proportional(13.5 * z), ink);
        let second = [l, p.bp.trim().to_string()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join("  ");
        crate::charts::fit_text(&clip, pos2(rect.min.x + 9.0, rect.min.y + rect.height() * 0.72), rect.max.x - 4.0, second, FontId::proportional(11.5 * z), ink.gamma_multiply(0.75));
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
mod tests {
    use super::*;

    #[test]
    fn the_couple_or_the_parents_go_in_the_middle() {
        let db = crate::sample::sample_family();
        let robert = *db.people.iter().find(|(_, p)| p.name.starts_with("Robert")).map(|(k, _)| k).unwrap();
        let emily = *db.people.iter().find(|(_, p)| p.name.starts_with("Emily")).map(|(k, _)| k).unwrap();
        let app = App::for_test(db);
        // Robert and his wife, his side on the left
        let (l, r, b) = app.bowtie_roots(robert);
        assert_eq!(l, Some(robert));
        assert!(r.is_some() && b.is_none());
        // Emily has no partner: her father's side and her mother's, with her below
        let (l, r, b) = app.bowtie_roots(emily);
        assert_eq!(l, Some(robert));
        assert!(r.is_some());
        assert_eq!(b, Some(emily));
        // Robert's side reaches his grandparents
        let side = app.ahnentafel(Some(robert), 3);
        assert!(side.contains_key(&2) && side.contains_key(&4));
    }
}
