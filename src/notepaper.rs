//! The research notepad's paper: a yellow legal pad, a school notebook or plain cream. A look
//! only: the page and what is typed on it are the same whichever is chosen.

use super::*;

/// The papers, as kept in Settings::note_paper.
pub(crate) const PAPERS: [&str; 4] = ["Legal pad", "School notebook", "Cream paper", "No paper"];

/// How a paper is drawn.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Paper {
    pub(crate) sheet: Color32,
    pub(crate) ink: Color32,
    /// The ruled lines; none on plain paper.
    pub(crate) rule: Option<Color32>,
    /// The red line down the left; none on plain paper.
    pub(crate) margin: Option<Color32>,
    /// Room kept at the left and at the top.
    pub(crate) left: f32,
    pub(crate) top: f32,
    /// Holes punched down the left side.
    pub(crate) holes: bool,
    /// The pad's binding, with the stubs of the sheets torn off below it.
    pub(crate) torn: bool,
}

pub(crate) fn paper(n: u8) -> Option<Paper> {
    let ink = Color32::from_rgb(28, 34, 58);
    Some(match n {
        0 => Paper { sheet: Color32::from_rgb(255, 246, 168), ink, rule: Some(Color32::from_rgb(150, 186, 205)), margin: Some(Color32::from_rgb(214, 92, 92)), left: 46.0, top: 26.0, holes: false, torn: true },
        1 => Paper { sheet: Color32::from_rgb(252, 252, 250), ink, rule: Some(Color32::from_rgb(172, 200, 232)), margin: Some(Color32::from_rgb(232, 120, 130)), left: 58.0, top: 14.0, holes: true, torn: false },
        2 => Paper { sheet: Color32::from_rgb(250, 243, 226), ink: Color32::from_rgb(52, 40, 28), rule: None, margin: None, left: 18.0, top: 14.0, holes: false, torn: false },
        _ => return None,
    })
}

/// How far the torn edge hangs down at a step across the page: uneven, but the same every time.
fn tear(i: usize) -> f32 {
    let n = (i as u32).wrapping_mul(2_654_435_761) >> 24;
    3.0 + (n % 6) as f32
}

/// Where the lines are ruled: under each row written, then on down the page at the usual spacing.
pub(crate) fn rules(rows: &[f32], step: f32, bottom: f32) -> Vec<f32> {
    let mut v: Vec<f32> = rows.iter().copied().filter(|y| *y < bottom - 2.0).collect();
    let step = step.max(8.0);
    let mut y = v.last().copied().unwrap_or(bottom) + step;
    while y < bottom - 2.0 {
        v.push(y);
        y += step;
    }
    v
}

/// The sheet and its lines, to go behind the writing. `rows` is the bottom of each row of text.
pub(crate) fn shapes(p: &Paper, r: Rect, rows: &[f32], step: f32) -> Vec<egui::Shape> {
    let mut v = vec![egui::Shape::rect_filled(r, 3.0, p.sheet)];
    if let Some(c) = p.rule {
        for y in rules(rows, step, r.max.y) {
            v.push(egui::Shape::line_segment([pos2(r.min.x, y), pos2(r.max.x, y)], Stroke::new(1.0_f32, c)));
        }
    }
    if let Some(c) = p.margin {
        let x = r.min.x + p.left - 9.0;
        let top = r.min.y + if p.torn { p.top - 14.0 } else { 0.0 };
        for x in if p.torn { vec![x, x + 3.0] } else { vec![x] } {
            v.push(egui::Shape::line_segment([pos2(x, top), pos2(x, r.max.y)], Stroke::new(1.0_f32, c)));
        }
    }
    if p.holes {
        let hole = crate::settings::mix(p.sheet, Color32::BLACK, 0.72);
        let mut y = r.min.y + 34.0;
        while y < r.max.y - 12.0 {
            v.push(egui::Shape::circle_filled(pos2(r.min.x + 20.0, y), 7.0, hole));
            y += 110.0;
        }
    }
    if p.torn {
        // the binding across the top, and under it the uneven stubs of the sheets torn off
        let stub = crate::settings::mix(p.sheet, Color32::from_rgb(120, 96, 30), 0.78);
        let band = 7.0;
        let w = 5.0;
        let n = (r.width() / w).ceil() as usize;
        for i in 0..n {
            let (x0, x1) = (r.min.x + i as f32 * w, (r.min.x + (i + 1) as f32 * w).min(r.max.x));
            let y = r.min.y + band;
            v.push(egui::Shape::convex_polygon(vec![pos2(x0, y), pos2(x1, y), pos2(x1, y + tear(i + 1)), pos2(x0, y + tear(i))], stub, Stroke::NONE));
        }
        v.push(egui::Shape::rect_filled(Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + band)), 2.0, Color32::from_rgb(122, 46, 38)));
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_are_ruled_under_the_writing_and_on_down_the_page() {
        assert_eq!(rules(&[20.0, 50.0], 20.0, 120.0), [20.0, 50.0, 70.0, 90.0, 110.0]);
        assert_eq!(rules(&[], 20.0, 100.0), Vec::<f32>::new());
    }

    #[test]
    fn writing_can_be_read_on_every_paper() {
        let light = |c: Color32| 0.299 * c.r() as f32 + 0.587 * c.g() as f32 + 0.114 * c.b() as f32;
        for n in 0..3 {
            let p = paper(n).unwrap();
            assert!(light(p.sheet) - light(p.ink) > 150.0, "{}", PAPERS[n as usize]);
        }
        assert!(paper(3).is_none());
    }
}
