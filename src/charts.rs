//! The Charts tab: fan chart, hourglass chart and lifespan timeline.
//! Drawn straight onto the screen with the same colours as the other charts; every chart can be
//! printed (or saved as PDF) through the browser, like the pedigree chart.

use super::*;
use std::f32::consts::PI;

#[derive(Clone, Copy, PartialEq, Default)]
pub enum ChartKind {
    #[default]
    Fan,
    Hourglass,
    Lifespans,
}

/// Fan colours: father's side cool, mother's side warm, deeper further back.
/// A name that fits: whole, then without the middle names, then initials, then cut short.
fn fan_fit(name: &str, room: f32, wide: impl Fn(&str) -> f32) -> String {
    let w: Vec<&str> = name.split_whitespace().collect();
    let mut tries = vec![name.to_string()];
    if let [first, .., last] = w[..] {
        tries.push(format!("{first} {last}"));
        if let Some(c) = first.chars().next() {
            tries.push(format!("{c}. {last}"));
        }
        tries.push(last.to_string());
    }
    if let Some(t) = tries.iter().find(|t| wide(t) <= room) {
        return t.clone();
    }
    let mut v: Vec<char> = tries.pop().unwrap_or_default().chars().collect();
    while !v.is_empty() && wide(&format!("{}…", v.iter().collect::<String>())) > room {
        v.pop();
    }
    if v.len() < 2 { String::new() } else { format!("{}…", v.iter().collect::<String>()) }
}

fn fan_fill(dark: bool, paternal: bool, g: usize) -> Color32 {
    let t = (g as f32 / 8.0).min(1.0);
    let (a, b) = match (paternal, crate::pedstyles::cb_colours()) {
        (true, false) => ([74, 110, 160], [40, 70, 120]),
        (false, false) => ([170, 92, 110], [120, 52, 70]),
        // colour-blind friendly: blue and orange
        (true, true) => ([40, 120, 180], [10, 70, 130]),
        (false, true) => ([215, 140, 30], [160, 90, 10]),
    };
    let mix = |i: usize| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8;
    let c = Color32::from_rgb(mix(0), mix(1), mix(2));
    if dark {
        c
    } else {
        // lighter for paper-like light mode
        Color32::from_rgb(255 - (255 - c.r()) / 2, 255 - (255 - c.g()) / 2, 255 - (255 - c.b()) / 2)
    }
}

/// How well a person is documented, for the research-gap fan chart: 3 sourced and complete, 2 sourced
/// but with dates or places missing, 1 no sources at all. Also what is missing, in words.
pub fn gap_level(p: &Person) -> (u8, Vec<&'static str>) {
    let mut missing = Vec::new();
    if p.bd.trim().is_empty() {
        missing.push("birth date");
    }
    if p.bp.trim().is_empty() {
        missing.push("birth place");
    }
    if !p.living {
        if p.dd.trim().is_empty() {
            missing.push("death date");
        }
        if p.dp.trim().is_empty() {
            missing.push("death place");
        }
    }
    let sourced = !p.sources.is_empty() || p.events.iter().any(|e| !e.cites.is_empty());
    if !sourced {
        missing.push("sources");
    }
    let level = if !sourced { 1 } else if missing.is_empty() { 3 } else { 2 };
    (level, missing)
}

/// One of the things [`gap_level`] finds missing, in the chosen language.
fn gap_word(m: &str) -> String {
    match m {
        "birth date" => crate::i18n::tr("birth date"),
        "birth place" => crate::i18n::tr("birth place"),
        "death date" => crate::i18n::tr("death date"),
        "death place" => crate::i18n::tr("death place"),
        _ => crate::i18n::tr("sources"),
    }
    .to_string()
}

/// The research-gap colors: documented (green), partly (amber), no sources (rose).
fn gap_fill(dark: bool, level: u8) -> Color32 {
    match (level, dark) {
        (3, false) => Color32::from_rgb(196, 226, 186),
        (2, false) => Color32::from_rgb(246, 222, 160),
        (_, false) => Color32::from_rgb(242, 190, 184),
        (3, true) => Color32::from_rgb(58, 104, 62),
        (2, true) => Color32::from_rgb(128, 100, 40),
        (_, true) => Color32::from_rgb(124, 56, 52),
    }
}

/// Ancestors by Ahnentafel number: 1 = the person, 2 = father, 3 = mother, 4 = father's father...
pub fn ahnen(db: &Db, root: u32, gens: usize) -> Vec<Option<u32>> {
    let n = (1usize << gens) - 1;
    let mut v: Vec<Option<u32>> = vec![None; n + 1];
    v[1] = Some(root);
    for k in 1..=n {
        if 2 * k + 1 > n {
            break;
        }
        if let Some(id) = v[k] {
            let (f, m) = db.parents(id);
            v[2 * k] = f;
            v[2 * k + 1] = m;
        }
    }
    v
}

/// The share of a person's X-DNA expected to come from the ancestor in Ahnentafel slot `k`, or 0
/// when none can: a man has his one X from his mother, a woman one from each parent, so a father's
/// father never passes X down.
pub fn x_share(k: usize, root_male: bool) -> f32 {
    if k <= 1 {
        return 1.0;
    }
    let child = k / 2;
    let up = x_share(child, root_male);
    let child_male = if child == 1 { root_male } else { child.is_multiple_of(2) };
    match (child_male, k.is_multiple_of(2)) {
        (true, true) => 0.0,
        (true, false) => up,
        (false, _) => up / 2.0,
    }
}

fn pct_text(f: f32) -> String {
    let p = f * 100.0;
    let t = if p >= 10.0 { format!("{p:.0}") } else if p >= 1.0 { format!("{p:.1}") } else { format!("{p:.2}") };
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    format!("{t}%")
}

/// Whether the person is a man (Some(true)), a woman (Some(false)), or not entered.
fn male(p: &Person) -> Option<bool> {
    match p.sex.trim().to_ascii_uppercase().chars().next() {
        Some('M') => Some(true),
        Some('F') => Some(false),
        _ => None,
    }
}

fn years(p: &Person) -> (Option<i32>, Option<i32>) {
    (parse_date(&p.bd).0, parse_date(&p.dd).0)
}

impl App {
    pub(crate) fn charts_view(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        self.nav_bar(ui, act);
        // the fan chart and the hourglass are views of the Trees tab
        self.x.chart = if self.settings.ped_mode == 2 { ChartKind::Hourglass } else { ChartKind::Fan };
        ui.horizontal_wrapped(|ui| {
            self.ped_mode_switch(ui, act);
            if self.x.chart != ChartKind::Lifespans {
                ui.label(crate::i18n::tr("Generations:"));
                let g = self.x.fan_gens.clamp(3, 8);
                if ui.add_enabled(g > 3, egui::Button::new("-")).clicked() {
                    self.x.fan_gens = g - 1;
                }
                ui.label(g.to_string());
                if ui.add_enabled(g < 8, egui::Button::new("+")).clicked() {
                    self.x.fan_gens = g + 1;
                }
            }
            if self.x.chart == ChartKind::Fan {
                ui.separator();
                for (deg, l) in [(180.0, "Half"), (240.0, "240\u{b0}"), (360.0, "Full circle")] {
                    if ui.selectable_label((self.x.fan_deg - deg).abs() < 1.0, crate::i18n::trv(l)).clicked() {
                        self.x.fan_deg = deg;
                    }
                }
                ui.separator();
                if ui.selectable_label(self.x.fan_x, crate::i18n::tr("X-DNA")).on_hover_text(crate::i18n::tr("Color only the ancestors who can have passed X-DNA down to this person")).clicked() {
                    self.x.fan_x = !self.x.fan_x;
                    self.x.fan_gaps = false;
                }
                if ui.selectable_label(self.x.fan_gaps, crate::i18n::tr("Research gaps")).on_hover_text(crate::i18n::tr("Color each ancestor by how well they are documented, so the brick walls stand out")).clicked() {
                    self.x.fan_gaps = !self.x.fan_gaps;
                    self.x.fan_x = false;
                }
            }
            // the zoom and Print here only when no toolbar has them, as on the other charts
            let z = self.zoom();
            self.row_zoom_and_print(ui, z, act);
        });
        if self.x.fan_gens == 0 {
            self.x.fan_gens = 5;
        }
        if self.x.fan_deg == 0.0 {
            self.x.fan_deg = 240.0;
        }
        if self.x.chart == ChartKind::Fan && self.x.fan_x {
            if let Some(p) = self.sel.and_then(|id| self.db.people.get(&id)) {
                let note = match male(p) {
                    Some(true) => crate::i18n::trf("X-DNA: {} is a man, so his one X came from his mother. The colored ancestors are the only ones who can have passed X-DNA down to him; point at one to see the share expected from them.", &["X-DNA: ", " is a man, so his one X came from his mother. The colored ancestors are the only ones who can have passed X-DNA down to him; point at one to see the share expected from them."], &[styled_name(p)]),
                    Some(false) => crate::i18n::trf("X-DNA: {} is a woman, so she has one X from her father (his mother's) and one from her mother. The colored ancestors are the only ones who can have passed X-DNA down to her; point at one to see the share expected from them.", &["X-DNA: ", " is a woman, so she has one X from her father (his mother's) and one from her mother. The colored ancestors are the only ones who can have passed X-DNA down to her; point at one to see the share expected from them."], &[styled_name(p)]),
                    None => crate::i18n::trf("To see the X-DNA chart, enter whether {} is male or female on the Person page.", &["To see the X-DNA chart, enter whether ", " is male or female on the Person page."], &[styled_name(p)]),
                };
                ui.label(RichText::new(note).small().weak());
            }
        }
        if self.x.chart == ChartKind::Fan && self.x.fan_gaps {
            if let Some(root) = self.sel.filter(|r| self.db.people.contains_key(r)) {
                let gens = self.x.fan_gens.clamp(3, 8);
                let anc = ahnen(&self.db, root, gens);
                let mut count = [0usize; 4];
                let mut ends = 0;
                for k in 2..anc.len() {
                    if let Some(id) = anc[k] {
                        count[gap_level(&self.db.people[&id]).0 as usize] += 1;
                        let (f, m) = (anc.get(2 * k).copied().flatten(), anc.get(2 * k + 1).copied().flatten());
                        if f.is_none() && m.is_none() && 2 * k < anc.len() {
                            ends += 1;
                        }
                    }
                }
                let dark = ui.visuals().dark_mode;
                ui.horizontal_wrapped(|ui| {
                    for (lvl, words) in [(3u8, crate::i18n::tr("Sourced and complete")), (2, crate::i18n::tr("Dates or places missing")), (1, crate::i18n::tr("No sources"))] {
                        let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                        ui.painter().rect_filled(r, 3.0, gap_fill(dark, lvl));
                        ui.label(RichText::new(format!("{words} ({})", count[lvl as usize])).small());
                        ui.add_space(8.0);
                    }
                    let (r, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
                    ui.painter().line_segment([r.left_center(), r.right_center()], Stroke::new(3.0_f32, Color32::from_rgb(190, 40, 40)));
                    ui.label(RichText::new(crate::i18n::trf("End of the line: no parents entered ({})", &["End of the line: no parents entered (", ")"], &[ends.to_string()])).small());
                });
            }
        }
        ui.separator();
        match self.x.chart {
            ChartKind::Fan => self.fan_chart(ui, act),
            ChartKind::Hourglass => self.hourglass(ui, act),
            ChartKind::Lifespans => self.lifespans(ui, act),
        }
    }

    /// Angles (radians, screen coordinates: 0 = right, growing clockwise) of slot `i` of ring `g`.
    fn fan_span(&self, g: usize, i: usize) -> (f32, f32) {
        let total = self.x.fan_deg.to_radians();
        let start = -PI / 2.0 - total / 2.0; // centred on straight up
        let n = (1usize << g) as f32;
        (start + total * i as f32 / n, start + total * (i as f32 + 1.0) / n)
    }

    fn fan_chart(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let Some(root) = self.sel else { return };
        let gens = self.x.fan_gens.clamp(3, 8);
        let anc = ahnen(&self.db, root, gens);
        // on the canvas: it can be dragged about like the other charts
        // zoomed in, the fan is larger than the window and is dragged about
        let a = ui.available_rect_before_wrap();
        self.paint_behind_fan(ui, Rect::from_min_max(pos2(a.min.x - 8.0, a.min.y), a.max + vec2(8.0, 8.0)));
        let avail = (ui.available_size() - vec2(84.0, 8.0)) * self.zoom().max(1.0);
        let view = chart_canvas(ui, ("fan", root, gens), avail, |ui| {
        let (resp, mut painter) = ui.allocate_painter(avail, Sense::click());
        painter.set_clip_rect(ui.clip_rect());
        let rect = resp.rect;
        let full = self.x.fan_deg >= 359.0;
        let half = self.x.fan_deg <= 181.0;
        // the fan's size: fit the width and the height it needs
        let r_w = rect.width() / 2.0 - 10.0;
        let r_h = if full { rect.height() / 2.0 - 10.0 } else if half { rect.height() - 30.0 } else { (rect.height() - 20.0) / 1.55 };
        let r_max = r_w.min(r_h).max(120.0);
        let centre = if full { rect.center() } else if half { pos2(rect.center().x, rect.max.y - 20.0) } else { pos2(rect.center().x, rect.min.y + 10.0 + r_max) };
        let r0 = r_max * 0.16; // centre circle
        // with many generations the outer rings, where names run outward, are deeper than the inner
        // ones, where they run along: the names are what need the room
        let share: Vec<f32> = (1..gens).map(|g| if gens <= 5 { 1.0 } else { match g { 1 => 0.6, 2 | 3 => 0.7, 4 => 1.0, 5 => 1.25, _ => 1.5 } }).collect();
        let all: f32 = share.iter().sum();
        let mut radii = vec![r0];
        for s in &share {
            radii.push(radii[radii.len() - 1] + (r_max - r0) * s / all);
        }
        let dark = ui.visuals().dark_mode;
        let (_, edge, _, _, ink_c, head_c, accent) = self.chart_colors(ui);
        let ink = if dark { Color32::from_rgb(240, 240, 240) } else { Color32::from_rgb(25, 28, 32) };
        let pointer = resp.hover_pos();
        let mut hovered: Option<(usize, usize)> = None; // (g, i)
        if let Some(p) = pointer {
            let d = p - centre;
            let r = d.length();
            if r <= r0 {
                hovered = Some((0, 0));
            } else if let Some(g) = (1..gens).find(|g| r < radii[*g]) {
                let mut a = d.y.atan2(d.x);
                let (s0, _) = self.fan_span(g, 0);
                while a < s0 {
                    a += 2.0 * PI;
                }
                let frac = (a - s0) / self.x.fan_deg.to_radians();
                if (0.0..1.0).contains(&frac) {
                    hovered = Some((g, (frac * (1usize << g) as f32) as usize));
                }
            }
        }
        // centre
        let root_p = &self.db.people[&root];
        let x_mode = if self.x.fan_x { male(root_p) } else { None };
        painter.circle(centre, r0, if hovered == Some((0, 0)) { accent.gamma_multiply(0.85) } else { accent }, Stroke::new(1.5_f32, ink_c));
        let rl = life(root_p);
        painter.text(centre - vec2(0.0, 7.0), Align2::CENTER_CENTER, short_name(&styled_name(root_p), 18), FontId::proportional((r0 / 5.0).clamp(10.0, 15.0)), on_accent(accent));
        painter.text(centre + vec2(0.0, 9.0), Align2::CENTER_CENTER, rl, FontId::proportional((r0 / 7.0).clamp(9.0, 12.0)), on_accent(accent));
        for g in 1..gens {
            let n = 1usize << g;
            let (ri, ro) = (radii[g - 1], radii[g]);
            let ring = ro - ri;
            for i in 0..n {
                let k = n + i;
                let who = anc.get(k).copied().flatten();
                let (a0, a1) = self.fan_span(g, i);
                // in the X-DNA view: men blue and women rose where X-DNA can come from, grey elsewhere
                let x_none = x_mode.is_some_and(|m| x_share(k, m) == 0.0);
                let paternal = if x_mode.is_some() { k.is_multiple_of(2) } else { i < n / 2 };
                let is_h = hovered == Some((g, i));
                let grey = if dark { Color32::from_gray(58) } else { Color32::from_gray(234) };
                let gap = if self.x.fan_gaps { who.map(|id| gap_level(&self.db.people[&id]).0) } else { None };
                let fill = match who {
                    Some(_) if gap.is_some() => {
                        let c = gap_fill(dark, gap.unwrap_or(1));
                        if is_h { c.gamma_multiply(1.15) } else { c }
                    }
                    Some(_) if x_none => if is_h { grey.gamma_multiply(1.2) } else { grey },
                    Some(_) if is_h => fan_fill(dark, paternal, g).gamma_multiply(1.25),
                    Some(_) => fan_fill(dark, paternal, g),
                    None => {
                        if is_h {
                            head_c.gamma_multiply(0.35)
                        } else {
                            Color32::TRANSPARENT
                        }
                    }
                };
                // filled in thin convex slices
                let steps = ((a1 - a0).abs() / 0.05).ceil().max(2.0) as usize;
                let mut outline: Vec<egui::Pos2> = Vec::new();
                for s in 0..steps {
                    let t0 = a0 + (a1 - a0) * s as f32 / steps as f32;
                    let t1 = a0 + (a1 - a0) * (s + 1) as f32 / steps as f32;
                    let p = |r: f32, t: f32| centre + vec2(t.cos(), t.sin()) * r;
                    if fill != Color32::TRANSPARENT {
                        // one mesh per slice pair, without edge smoothing, so no seams show between slices
                        let mut mesh = egui::Mesh::default();
                        for (r, t) in [(ri, t0), (ro, t0), (ro, t1), (ri, t1)] {
                            mesh.colored_vertex(p(r, t), fill);
                        }
                        mesh.add_triangle(0, 1, 2);
                        mesh.add_triangle(0, 2, 3);
                        painter.add(egui::Shape::mesh(mesh));
                    }
                    outline.push(p(ro, t0));
                    if s + 1 == steps {
                        outline.push(p(ro, t1));
                    }
                }
                let mut inner: Vec<egui::Pos2> = (0..=steps).rev().map(|s| {
                    let t = a0 + (a1 - a0) * s as f32 / steps as f32;
                    centre + vec2(t.cos(), t.sin()) * ri
                }).collect();
                outline.append(&mut inner);
                outline.push(outline[0]);
                painter.add(egui::Shape::line(outline, edge));
                // end of the line: a red edge where the parents would go
                if gap.is_some() && 2 * k + 1 < anc.len() && anc.get(2 * k).copied().flatten().is_none() && anc.get(2 * k + 1).copied().flatten().is_none() {
                    let steps = ((a1 - a0).abs() / 0.05).ceil().max(2.0) as usize;
                    let rim: Vec<egui::Pos2> = (0..=steps).map(|s| {
                        let t = a0 + (a1 - a0) * s as f32 / steps as f32;
                        centre + vec2(t.cos(), t.sin()) * (ro - 2.0)
                    }).collect();
                    painter.add(egui::Shape::line(rim, Stroke::new(3.0_f32, Color32::from_rgb(190, 40, 40))));
                }
                // label
                let Some(id) = who else { continue };
                let p = &self.db.people[&id];
                let ink = if x_none { ink.gamma_multiply(0.72) } else { ink };
                let mid_a = (a0 + a1) / 2.0;
                let mid_r = (ri + ro) / 2.0;
                let arc_len = (a1 - a0).abs() * mid_r;
                let arc = (a1 - a0).abs();
                let across = arc_len > ring * 1.3;
                // the years go under the name when two lines fit, and after it when only one does.
                // a section is narrowest at its inner end, so that is what the words must fit
                let tall = if across { ring * 0.8 } else { arc * (ri + ring * 0.12) * 0.92 };
                let big = (ring / 6.5).clamp(9.0, 14.0);
                let two = tall / 2.15 >= 7.5;
                let size = if two { big.min(tall / 2.15) } else { big.min(tall / 1.15) };
                if size < 4.0 {
                    continue; // too small to read: pointing at it says who it is
                }
                let along = across;
                let room = if across { arc_len * 0.94 } else { ring * 0.92 };
                let measure = |t: &str, k: f32| painter.layout_no_wrap(t.to_string(), FontId::proportional(size * k * 2.0), ink).size().x / 2.0;
                let (name, years) = (styled_name(p), life(p));
                let lines: Vec<String> = if two {
                    vec![fan_fit(&name, room, |t| measure(t, 1.0)), if measure(&years, 0.85) <= room { years } else { String::new() }]
                } else {
                    let both = format!("{name}  {years}");
                    vec![if !years.is_empty() && measure(&both, 1.0) <= room { both } else { fan_fit(&name, room, |t| measure(t, 1.0)) }]
                };
                let lines: Vec<String> = lines.into_iter().filter(|l| !l.is_empty()).collect();
                let angle = if along {
                    let t = mid_a + PI / 2.0;
                    // keep text upright
                    if mid_a.sin() > 0.2 { t + PI } else { t }
                } else if mid_a.cos() < 0.0 {
                    mid_a + PI
                } else {
                    mid_a
                };
                let c = centre + vec2(mid_a.cos(), mid_a.sin()) * mid_r;
                let gap = size * 1.15;
                for (li, t) in lines.iter().enumerate() {
                    if t.is_empty() {
                        continue;
                    }
                    let fs = if li == 0 { size } else { size * 0.85 };
                    // laid out at twice the size and shrunk: turned letters placed on whole pixels wobble
                    let galley = painter.layout_no_wrap(t.clone(), FontId::proportional(fs * 2.0), ink);
                    let off_y = (li as f32 - (lines.len() as f32 - 1.0) / 2.0) * gap;
                    // centre the galley on c, shifted perpendicular to the text direction
                    let dir = vec2(angle.cos(), angle.sin());
                    let nrm = vec2(-angle.sin(), angle.cos());
                    let half = galley.size() / 4.0;
                    let pos = c - dir * half.x - nrm * half.y + nrm * off_y;
                    let mut words: egui::Shape = egui::epaint::TextShape::new(egui::Pos2::ZERO, galley, ink).with_angle(angle).into();
                    words.transform(egui::emath::TSTransform::new(pos.to_vec2(), 0.5));
                    painter.add(words);
                }
            }
        }
        let who_at = |h: Option<(usize, usize)>| -> Option<(usize, Option<u32>)> {
            let (g, i) = h?;
            let k = (1usize << g) + i;
            Some((k, anc.get(k).copied().flatten()))
        };
        if let Some((k, w)) = who_at(hovered) {
            match w {
                Some(id) => {
                    let mut t = crate::i18n::trf("{}\nDouble-click to open, right-click for more", &["", "\nDouble-click to open, right-click for more"], &[(self.db.label(id)).to_string()]);
                    if self.x.fan_gaps {
                        let (lvl, missing) = gap_level(&self.db.people[&id]);
                        t.push('\n');
                        t.push_str(&if lvl == 3 {
                            crate::i18n::tr("Sourced and complete").to_string()
                        } else {
                            crate::i18n::trf("Missing: {}", &["Missing: ", ""], &[missing.iter().map(|m| gap_word(m)).collect::<Vec<_>>().join(", ")])
                        });
                    }
                    if let (Some(m), true) = (x_mode, k > 1) {
                        let f = x_share(k, m);
                        t.push('\n');
                        t.push_str(&if f > 0.0 {
                            crate::i18n::trf("X-DNA: about {} expected from here", &["X-DNA: about ", " expected from here"], &[pct_text(f)])
                        } else {
                            crate::i18n::tr("X-DNA: none can come from here").to_string()
                        });
                    }
                    resp.clone().on_hover_text_at_pointer(t);
                }
                None if k > 1 => {
                    let child = anc.get(k / 2).copied().flatten();
                    if child.is_some() {
                        resp.clone().on_hover_text_at_pointer(if k % 2 == 0 { crate::i18n::tr("Click to add a father") } else { crate::i18n::tr("Click to add a mother") });
                    }
                }
                _ => {}
            }
        }
        if resp.secondary_clicked() {
            self.x.fan_menu = who_at(hovered).and_then(|x| x.1);
        }
        if let Some(id) = self.x.fan_menu {
            let mut keep = false;
            resp.context_menu(|ui| {
                keep = true;
                self.person_menu(ui, id, act);
            });
            if !keep {
                self.x.fan_menu = None;
            }
        }
        if resp.double_clicked() {
            if let Some((_, Some(id))) = who_at(hovered) {
                *act = Some(Action::TreeDouble(id));
            }
        } else if resp.clicked() {
            match who_at(hovered) {
                Some((_, Some(id))) => *act = Some(Action::Highlight(id)),
                Some((k, None)) if k > 1 => {
                    if let Some(child) = anc.get(k / 2).copied().flatten() {
                        *act = Some(Action::AddFor(child, if k % 2 == 0 { Kind::Father } else { Kind::Mother }));
                    }
                }
                _ => {}
            }
        }
        if let Some(h) = self.hl {
            if let Some(k) = anc.iter().position(|x| *x == Some(h)) {
                if k > 1 {
                    let g = (usize::BITS - 1 - k.leading_zeros()) as usize;
                    let i = k - (1 << g);
                    let (a0, a1) = self.fan_span(g, i);
                    let (ri, ro) = (radii[g - 1], radii[g]);
                    let pts: Vec<egui::Pos2> = (0..=12).map(|s| a0 + (a1 - a0) * s as f32 / 12.0).map(|t| centre + vec2(t.cos(), t.sin()) * ro).chain((0..=12).rev().map(|s| a0 + (a1 - a0) * s as f32 / 12.0).map(|t| centre + vec2(t.cos(), t.sin()) * ri)).collect();
                    let mut closed = pts.clone();
                    closed.push(pts[0]);
                    painter.add(egui::Shape::line(closed, Stroke::new(3.0_f32, accent)));
                }
            }
        }
        let found = anc.iter().skip(2).filter(|x| x.is_some()).count();
        let slots = anc.len() - 2;
        self.words_on_chart(ui, &painter, rect.min + vec2(6.0, 4.0), format!("{} of {} ancestors found in {} generations", found, slots, gens), 13.0, head_c);
        // for screen readers: what the chart is, and who is under the pointer
        let mut said = crate::i18n::trf("Fan chart of {}: {} of {} ancestors found", &["Fan chart of ", ": ", " of ", " ancestors found"], &[self.db.label(root), found.to_string(), slots.to_string()]);
        if let Some((_, Some(id))) = who_at(hovered) {
            said = format!("{said}. {}", self.db.label(id));
        }
        crate::views::speak(&resp, &said);
        });
        self.float_bar(ui, view, act);
    }

    /// Ancestors above, the person in the middle, children and grandchildren below.
    fn hourglass(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let Some(root) = self.sel else { return };
        // as many generations above as the Generations setting says (it used to stop at 5 in all)
        let up = self.x.fan_gens.clamp(3, 8) - 1;
        let anc = ahnen(&self.db, root, up + 1);
        let (line, edge, box_c, hover_c, ink_c, head_c, accent) = self.chart_colors(ui);
        let z = self.zoom();
        let (bw, bh, vgap) = (150.0 * z, 40.0 * z, 34.0 * z);
        // rows below: children, then grandchildren
        let kids: Vec<u32> = self.db.children_of(root);
        let gkids: Vec<(u32, Vec<u32>)> = kids.iter().map(|k| (*k, self.db.children_of(*k))).collect();
        // ancestors laid out like a tree drawn by hand: each one takes only the width its own
        // known ancestors need, so unknown lines take no room and 8 generations stay compact
        let maxk = 1usize << (up + 1);
        let slot = bw + 10.0;
        let mut sub_w = vec![0.0f32; maxk.max(2)];
        for k in (1..maxk).rev() {
            if anc.get(k).copied().flatten().is_none() {
                continue;
            }
            let kids_w = if 2 * k + 1 < maxk { sub_w[2 * k] + sub_w[2 * k + 1] } else { 0.0 };
            sub_w[k] = kids_w.max(slot);
        }
        let anc_w = sub_w[1].max(slot);
        let n_g = gkids.iter().map(|x| x.1.len().max(1)).sum::<usize>().max(kids.len()).max(1);
        let width = anc_w.max(n_g as f32 * slot) + 40.0;
        let height = (up as f32 + 3.0) * (bh + vgap) + 40.0;
        self.paint_stage(ui);
        let view = chart_canvas(ui, ("hour", root, z.to_bits()), vec2(width, height), |ui| {
            let (resp, mut painter) = ui.allocate_painter(vec2(width, height), Sense::hover());
            painter.set_clip_rect(ui.clip_rect());
            let o = resp.rect.min + vec2(20.0, 20.0);
            let cx = resp.rect.center().x;
            let mut boxes: Vec<(Rect, u32, bool)> = Vec::new();
            let row_y = |r: usize| o.y + r as f32 * (bh + vgap);
            // ancestors: row 0 is the oldest generation shown; each sits centred over its own
            // parents' room
            let mut pos_of: HashMap<usize, Rect> = HashMap::new();
            let mut left = vec![0.0f32; maxk.max(2)];
            left[1] = cx - anc_w / 2.0;
            for k in 1..maxk {
                let Some(id) = anc.get(k).copied().flatten() else { continue };
                let g = (usize::BITS - 1 - k.leading_zeros()) as usize;
                let w = sub_w[k].max(slot);
                let r = Rect::from_min_size(pos2(left[k] + w / 2.0 - bw / 2.0, row_y(up - g)), vec2(bw, bh));
                pos_of.insert(k, r);
                boxes.push((r, id, k == 1));
                if 2 * k + 1 < maxk {
                    let kids_w = sub_w[2 * k] + sub_w[2 * k + 1];
                    let start = left[k] + (w - kids_w) / 2.0;
                    left[2 * k] = start;
                    left[2 * k + 1] = start + sub_w[2 * k];
                }
            }
            // lines between generations
            for (k, r) in &pos_of {
                if *k == 1 || anc.get(*k).copied().flatten().is_none() {
                    continue;
                }
                if let Some(c) = pos_of.get(&(k / 2)) {
                    let a = pos2(r.center().x, r.max.y);
                    let b = pos2(c.center().x, c.min.y);
                    let my = (a.y + b.y) / 2.0;
                    painter.line_segment([a, pos2(a.x, my)], line);
                    painter.line_segment([pos2(a.x, my), pos2(b.x, my)], line);
                    painter.line_segment([pos2(b.x, my), b], line);
                }
            }
            // descendants
            let root_r = pos_of[&1];
            let kid_row = up + 1;
            let gk_row = up + 2;
            let total_w = n_g as f32 * (bw + 10.0);
            let mut x = cx - total_w / 2.0;
            for (k, gks) in &gkids {
                let w = gks.len().max(1) as f32 * (bw + 10.0);
                let kr = Rect::from_min_size(pos2(x + w / 2.0 - bw / 2.0, row_y(kid_row)), vec2(bw, bh));
                boxes.push((kr, *k, false));
                let a = pos2(root_r.center().x, root_r.max.y);
                let b = pos2(kr.center().x, kr.min.y);
                let my = (a.y + b.y) / 2.0;
                painter.line_segment([a, pos2(a.x, my)], line);
                painter.line_segment([pos2(a.x, my), pos2(b.x, my)], line);
                painter.line_segment([pos2(b.x, my), b], line);
                for (j, g2) in gks.iter().enumerate() {
                    let gr = Rect::from_min_size(pos2(x + j as f32 * (bw + 10.0) + 5.0, row_y(gk_row)), vec2(bw, bh));
                    boxes.push((gr, *g2, false));
                    let a = pos2(kr.center().x, kr.max.y);
                    let b = pos2(gr.center().x, gr.min.y);
                    let my = (a.y + b.y) / 2.0;
                    painter.line_segment([a, pos2(a.x, my)], line);
                    painter.line_segment([pos2(a.x, my), pos2(b.x, my)], line);
                    painter.line_segment([pos2(b.x, my), b], line);
                }
                x += w;
            }
            for (i, (r, id, is_root)) in boxes.iter().enumerate() {
                let rr = ui.interact(*r, egui::Id::new(("hg", i, *id)), Sense::click());
                crate::views::speak_person(&rr, &self.db, *id);
                let fill = if *is_root { accent } else if rr.hovered() { hover_c } else { box_c };
                crate::views::card(&painter, *r, 8.0, fill, edge, ui.visuals().dark_mode);
                if self.hl == Some(*id) && !*is_root {
                    painter.rect_stroke(*r, 5.0_f32, Stroke::new(3.0_f32, accent));
                }
                let p = &self.db.people[id];
                let ink = if *is_root { on_accent(accent) } else { ink_c };
                let clip = r.shrink(3.0);
                crate::charts::fit_text(&painter.with_clip_rect(clip), pos2(r.min.x + 6.0, r.min.y + bh * 0.32), clip.max.x, styled_name(p), FontId::proportional(13.0 * z), ink);
                crate::charts::fit_text(&painter.with_clip_rect(clip), pos2(r.min.x + 6.0, r.min.y + bh * 0.72), clip.max.x, life(p), FontId::proportional(11.0 * z), if *is_root { ink } else { head_c });
                rr.context_menu(|ui| self.person_menu(ui, *id, act));
                if rr.double_clicked() {
                    *act = Some(Action::TreeDouble(*id));
                } else if rr.clicked() {
                    *act = Some(if *is_root { Action::Highlight(*id) } else { Action::Select(*id) });
                }
                self.sticky_mark(ui, &painter, *r, *id, act);
            }
            if kids.is_empty() {
                painter.text(pos2(cx, row_y(kid_row) + bh / 2.0), Align2::CENTER_CENTER, "No children recorded", FontId::proportional(13.0), head_c);
            }
        });
        self.float_bar(ui, view, act);
    }

    /// The person's close family as bars along a line of years.
    pub(crate) fn lifespans(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let Some(root) = self.sel else { return };
        let mut rows: Vec<(u32, &'static str)> = Vec::new();
        let (f, m) = self.db.parents(root);
        for (who, rel) in [(f, "Father"), (m, "Mother")] {
            if let Some(w) = who {
                let (gf, gm) = self.db.parents(w);
                if let Some(x) = gf {
                    rows.push((x, "Grandfather"));
                }
                if let Some(x) = gm {
                    rows.push((x, "Grandmother"));
                }
                rows.push((w, rel));
            }
        }
        rows.push((root, "This person"));
        for s in self.db.siblings(root) {
            rows.push((s, "Brother or sister"));
        }
        for s in self.db.partners(root) {
            rows.push((s, "Spouse or partner"));
        }
        for c in self.db.children_of(root) {
            rows.push((c, "Child"));
        }
        let mut seen = HashSet::new();
        rows.retain(|r| seen.insert(r.0));
        let this_year = today()[..4].parse::<i32>().unwrap_or(2026);
        let spans: Vec<(u32, &str, Option<i32>, Option<i32>, bool)> = rows
            .iter()
            .map(|(id, rel)| {
                let p = &self.db.people[id];
                let (b, d) = years(p);
                (*id, *rel, b, d, p.living)
            })
            .collect();
        let known: Vec<i32> = spans.iter().flat_map(|s| [s.2, s.3]).flatten().collect();
        if known.is_empty() {
            ui.label(RichText::new(crate::i18n::tr("Add birth or death dates to see lifespans.")).italics().weak());
            return;
        }
        let y0 = (known.iter().min().unwrap() - 5) / 10 * 10;
        let y1 = ((known.iter().max().unwrap().max(&this_year).min(&(this_year)) + 9) / 10 * 10).max(y0 + 20);
        let (line, edge, _box_c, hover_c, ink_c, head_c, accent) = self.chart_colors(ui);
        let dark = ui.visuals().dark_mode;
        let row_h = 30.0;
        let label_w = 250.0;
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let w = ui.available_width().max(600.0);
            let h = 40.0 + spans.len() as f32 * row_h + 20.0;
            let (resp, painter) = ui.allocate_painter(vec2(w, h), Sense::hover());
            let r = resp.rect;
            let x_of = |y: f32| r.min.x + label_w + (y - y0 as f32) / (y1 - y0) as f32 * (r.width() - label_w - 20.0);
            // year grid
            let step = if y1 - y0 > 200 { 50 } else if y1 - y0 > 80 { 20 } else { 10 };
            let mut y = y0;
            while y <= y1 {
                let x = x_of(y as f32);
                painter.line_segment([pos2(x, r.min.y + 24.0), pos2(x, r.max.y - 10.0)], Stroke::new(1.0_f32, line.color.gamma_multiply(0.5)));
                painter.text(pos2(x, r.min.y + 4.0), Align2::CENTER_TOP, y.to_string(), FontId::proportional(12.0), head_c);
                y += step;
            }
            for (i, (id, rel, b, d, living)) in spans.iter().enumerate() {
                let top = r.min.y + 30.0 + i as f32 * row_h;
                let lr = Rect::from_min_size(pos2(r.min.x, top), vec2(label_w - 10.0, row_h - 6.0));
                let rr = ui.interact(Rect::from_min_size(pos2(r.min.x, top), vec2(r.width(), row_h - 4.0)), egui::Id::new(("ls", *id)), Sense::click());
                crate::views::speak_person(&rr, &self.db, *id);
                if rr.hovered() {
                    painter.rect_filled(rr.rect, 3.0_f32, hover_c);
                }
                let p = &self.db.people[id];
                crate::charts::fit_text(&painter.with_clip_rect(lr), pos2(lr.min.x + 4.0, lr.center().y - 6.0), lr.max.x, styled_name(p), FontId::proportional(14.0), ink_c);
                crate::charts::fit_text(&painter.with_clip_rect(lr), pos2(lr.min.x + 4.0, lr.center().y + 8.0), lr.max.x, *rel, FontId::proportional(11.0), head_c);
                let col = if *id == root { accent } else if p.sex == "F" { fan_fill(dark, false, 2) } else { fan_fill(dark, true, 2) };
                let bar_y = top + (row_h - 6.0) / 2.0;
                match (b, d) {
                    (Some(b), Some(d)) => {
                        painter.rect(Rect::from_min_max(pos2(x_of(*b as f32), bar_y - 6.0), pos2(x_of(*d as f32).max(x_of(*b as f32) + 3.0), bar_y + 6.0)), 4.0, col, edge);
                        painter.text(pos2(x_of(*d as f32) + 6.0, bar_y), Align2::LEFT_CENTER, format!("{} years", d - b), FontId::proportional(11.0), head_c);
                    }
                    (Some(b), None) => {
                        let end = if *living { this_year } else { (*b + 70).min(this_year) };
                        let br = Rect::from_min_max(pos2(x_of(*b as f32), bar_y - 6.0), pos2(x_of(end as f32), bar_y + 6.0));
                        painter.rect(br, 4.0_f32, if *living { col } else { col.gamma_multiply(0.45) }, edge);
                        if !*living {
                            painter.text(pos2(br.max.x + 6.0, bar_y), Align2::LEFT_CENTER, "death not recorded", FontId::proportional(11.0), head_c);
                        }
                    }
                    (None, Some(d)) => {
                        let br = Rect::from_min_max(pos2(x_of((*d - 60) as f32), bar_y - 6.0), pos2(x_of(*d as f32), bar_y + 6.0));
                        painter.rect(br, 4.0_f32, col.gamma_multiply(0.45), edge);
                        painter.text(pos2(br.min.x - 6.0, bar_y), Align2::RIGHT_CENTER, "birth not recorded", FontId::proportional(11.0), head_c);
                    }
                    (None, None) => {
                        painter.text(pos2(x_of(y0 as f32) + 4.0, bar_y), Align2::LEFT_CENTER, "no dates", FontId::proportional(11.0), head_c);
                    }
                }
                rr.context_menu(|ui| self.person_menu(ui, *id, act));
                if rr.double_clicked() {
                    *act = Some(Action::TreeDouble(*id));
                } else if rr.clicked() {
                    *act = Some(Action::Select(*id));
                }
            }
            // a line for today
            let tx = x_of(this_year as f32);
            painter.line_segment([pos2(tx, r.min.y + 24.0), pos2(tx, r.max.y - 10.0)], Stroke::new(1.5_f32, accent.gamma_multiply(0.7)));
        });
    }

    /// A printable page (SVG in the browser) of the chart on screen.
    pub(crate) fn chart_page(&self) -> Option<(String, String)> {
        let root = self.sel?;
        let rp = &self.db.people[&root];
        match self.x.chart {
            ChartKind::Fan => {
                let gens = self.x.fan_gens.clamp(3, 8);
                let anc = ahnen(&self.db, root, gens);
                let r_max = 480.0;
                let r0 = r_max * 0.16;
                let ring = (r_max - r0) / (gens - 1) as f32;
                let full = self.x.fan_deg >= 359.0;
                let (w, h) = (2.0 * r_max + 40.0, if full { 2.0 * r_max + 40.0 } else { r_max * 1.6 + 40.0 });
                let h = if self.x.fan_gaps { h + 24.0 } else { h };
                let (cx, cy) = (w / 2.0, if full { h / 2.0 } else { 20.0 + r_max });
                let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" font-family=\"Georgia,serif\">");
                s.push_str(&format!("<circle cx=\"{cx}\" cy=\"{cy}\" r=\"{r0}\" fill=\"#eef\" stroke=\"#555\"/>"));
                s.push_str(&format!("<text x=\"{cx}\" y=\"{}\" font-size=\"14\" text-anchor=\"middle\">{}</text>", cy - 4.0, esc(&short_name(&rp.name, 22))));
                s.push_str(&format!("<text x=\"{cx}\" y=\"{}\" font-size=\"11\" text-anchor=\"middle\">{}</text>", cy + 12.0, esc(&life(rp))));
                for g in 1..gens {
                    let n = 1usize << g;
                    let (ri, ro) = (r0 + ring * (g - 1) as f32, r0 + ring * g as f32);
                    for i in 0..n {
                        let (a0, a1) = self.fan_span(g, i);
                        let pt = |r: f32, t: f32| (cx + r * t.cos(), cy + r * t.sin());
                        let (x1, y1) = pt(ro, a0);
                        let (x2, y2) = pt(ro, a1);
                        let (x3, y3) = pt(ri, a1);
                        let (x4, y4) = pt(ri, a0);
                        let large = if (a1 - a0) > PI { 1 } else { 0 };
                        let who = anc.get(n + i).copied().flatten();
                        let x_mode = if self.x.fan_x { male(rp) } else { None };
                        let gap = if self.x.fan_gaps { who.map(|id| gap_level(&self.db.people[&id]).0) } else { None };
                        let fill = match (who, x_mode) {
                            (None, _) => "#fff",
                            (Some(_), _) if gap == Some(3) => "#c4e2ba",
                            (Some(_), _) if gap == Some(2) => "#f6dea0",
                            (Some(_), _) if gap.is_some() => "#f2beb8",
                            (Some(_), Some(m)) if x_share(n + i, m) == 0.0 => "#f0f0f0",
                            (Some(_), Some(_)) => if (n + i).is_multiple_of(2) { "#cfdff4" } else { "#f5d2de" },
                            (Some(_), None) => if i < n / 2 { "#dde6f3" } else { "#f3dde3" },
                        };
                        s.push_str(&format!("<path d=\"M{x1:.1},{y1:.1} A{ro:.1},{ro:.1} 0 {large} 1 {x2:.1},{y2:.1} L{x3:.1},{y3:.1} A{ri:.1},{ri:.1} 0 {large} 0 {x4:.1},{y4:.1} Z\" fill=\"{fill}\" stroke=\"#666\" stroke-width=\"0.8\"/>"));
                        if gap.is_some() && 2 * (n + i) + 1 < anc.len() && anc[2 * (n + i)].is_none() && anc[2 * (n + i) + 1].is_none() {
                            s.push_str(&format!("<path d=\"M{x1:.1},{y1:.1} A{ro:.1},{ro:.1} 0 {large} 1 {x2:.1},{y2:.1}\" fill=\"none\" stroke=\"#be2828\" stroke-width=\"3\"/>"));
                        }
                        let Some(id) = who else { continue };
                        let p = &self.db.people[&id];
                        let mid = (a0 + a1) / 2.0;
                        let mr = (ri + ro) / 2.0;
                        let (tx, ty) = pt(mr, mid);
                        let arc = (a1 - a0) * mr;
                        let fs = (ring / 7.0).clamp(7.0, 13.0);
                        let rot = if arc > ring * 1.3 {
                            let t = (mid + PI / 2.0).to_degrees();
                            if mid.sin() > 0.2 { t + 180.0 } else { t }
                        } else if mid.cos() < 0.0 {
                            (mid + PI).to_degrees()
                        } else {
                            mid.to_degrees()
                        };
                        let max_chars = if arc > ring * 1.3 { (arc / (fs * 0.55)) as usize } else { (ring / (fs * 0.55)) as usize };
                        s.push_str(&format!(
                            "<g transform=\"translate({tx:.1},{ty:.1}) rotate({rot:.1})\"><text y=\"-2\" font-size=\"{fs:.1}\" text-anchor=\"middle\">{}</text><text y=\"{:.1}\" font-size=\"{:.1}\" text-anchor=\"middle\" fill=\"#444\">{}</text></g>",
                            esc(&short_name(&p.name, max_chars.max(6))),
                            fs,
                            fs * 0.85,
                            esc(&life(p))
                        ));
                    }
                }
                if self.x.fan_gaps {
                    // the key, along the bottom
                    let y = h - 14.0;
                    let mut x = 20.0;
                    for (c, words) in [("#c4e2ba", "Sourced and complete"), ("#f6dea0", "Dates or places missing"), ("#f2beb8", "No sources")] {
                        s.push_str(&format!("<rect x=\"{x}\" y=\"{}\" width=\"12\" height=\"12\" fill=\"{c}\" stroke=\"#666\" stroke-width=\"0.6\"/><text x=\"{}\" y=\"{y}\" font-size=\"11\">{}</text>", y - 10.0, x + 17.0, esc(&crate::i18n::tr_dyn(words))));
                        x += 30.0 + words.len() as f32 * 6.0;
                    }
                    s.push_str(&format!("<line x1=\"{x}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"#be2828\" stroke-width=\"3\"/><text x=\"{}\" y=\"{y}\" font-size=\"11\">{}</text>", y - 4.0, x + 14.0, y - 4.0, x + 19.0, esc(crate::i18n::tr("End of the line"))));
                }
                s.push_str("</svg>");
                if self.x.fan_gaps {
                    return Some((format!("Research gaps fan chart of {}", styled_name(rp)), s));
                }
                if self.x.fan_x && male(rp).is_some() {
                    return Some((format!("X-DNA fan chart of {}", styled_name(rp)), s));
                }
                Some((format!("Fan chart of {}", styled_name(rp)), s))
            }
            ChartKind::Hourglass | ChartKind::Lifespans => {
                // a simple, clean list layout that prints well on any paper size
                let mut b = String::new();
                let row = |b: &mut String, rel: &str, id: u32| {
                    let p = &self.db.people[&id];
                    b.push_str(&format!("<tr><td class=\"l\">{}</td><td>{}</td><td>{}</td><td>{}</td></tr>", esc(rel), esc(&p.name), dp(&p.bd, &p.bp), dp(&p.dd, &p.dp)));
                };
                b.push_str("<table><tr><th>Relationship</th><th>Name</th><th>Born</th><th>Died</th></tr>");
                // ancestors as far back as the chart on screen, the oldest first
                let gens = self.x.fan_gens.clamp(3, 8);
                let anc = ahnen(&self.db, root, gens);
                for k in (2..anc.len()).rev() {
                    if let Some(id) = anc[k] {
                        row(&mut b, &ancestor_word(k), id);
                    }
                }
                row(&mut b, "This person", root);
                for s in self.db.partners(root) {
                    row(&mut b, "Spouse or partner", s);
                }
                for s in self.db.siblings(root) {
                    row(&mut b, "Brother or sister", s);
                }
                for c in self.db.children_of(root) {
                    row(&mut b, "Child", c);
                    for g in self.db.children_of(c) {
                        row(&mut b, "Grandchild", g);
                    }
                }
                b.push_str("</table>");
                Some((format!("Family of {}", styled_name(rp)), b))
            }
        }
    }
}

/// What ancestor number `k` (2 the father, 3 the mother, 4 the father's father...) is to the
/// person, in words: "Mother", "Father's mother", "Great-grandfather (mother's side)",
/// "3rd great-grandmother (father's side)".
pub(crate) fn ancestor_word(k: usize) -> String {
    let gen = (usize::BITS - 1 - k.leading_zeros()) as usize;
    let male = k.is_multiple_of(2);
    let who = if male { "father" } else { "mother" };
    // which side: the first step from the person (the second-highest bit of k)
    let fathers_side = gen >= 2 && (k >> (gen - 1)) & 1 == 0;
    let side = if fathers_side { "father's side" } else { "mother's side" };
    match gen {
        0 => "This person".to_string(),
        1 => if male { "Father".to_string() } else { "Mother".to_string() },
        2 => format!("{} {}", if fathers_side { "Father's" } else { "Mother's" }, who),
        3 => format!("Great-grand{who} ({side})"),
        g => {
            let n = g - 2;
            let ord = match n {
                2 => "2nd".to_string(),
                3 => "3rd".to_string(),
                n => format!("{n}th"),
            };
            format!("{ord} great-grand{who} ({side})")
        }
    }
}

/// One line of words from `at` to no further than `right`, ending in "..." when there are more.
pub(crate) fn fit_text(painter: &egui::Painter, at: egui::Pos2, right: f32, text: impl Into<String>, font: FontId, color: Color32) {
    let text = text.into();
    let room = (right - at.x).max(0.0);
    // a little smaller first, when that is enough to say it all
    let mut font = font;
    let full = painter.layout_no_wrap(text.clone(), font.clone(), color).size().x;
    if full > room {
        font.size *= (room / full * 0.99).max(0.84);
    }
    let mut job = egui::text::LayoutJob::simple_singleline(text, font, color);
    job.wrap = egui::text::TextWrapping { max_width: room, max_rows: 1, break_anywhere: true, ..Default::default() };
    let g = painter.layout_job(job);
    painter.galley(pos2(at.x, at.y - g.size().y / 2.0), g, color);
}

/// A name cut to fit `max` characters, keeping the surname.
pub fn short_name(n: &str, max: usize) -> String {
    let n = n.trim();
    if n.chars().count() <= max {
        return n.to_string();
    }
    let parts: Vec<&str> = n.split_whitespace().collect();
    if parts.len() >= 2 {
        // initials for the given names
        // ("McIntosh Jr" stays together)
        let last = parts[parts.len() - 1].trim_end_matches('.').to_lowercase();
        let keep = if parts.len() > 2 && matches!(last.as_str(), "jr" | "sr" | "ii" | "iii" | "iv" | "v") { 2 } else { 1 };
        let sur = parts[parts.len() - keep..].join(" ");
        let ini: String = parts[..parts.len() - keep].iter().filter_map(|p| p.chars().next()).map(|c| format!("{}.", c)).collect::<Vec<_>>().join(" ");
        let s = format!("{} {}", ini, sur);
        if s.chars().count() <= max {
            return s;
        }
    }
    let mut s: String = n.chars().take(max.saturating_sub(1)).collect();
    s.push('\u{2026}');
    s
}

#[cfg(test)]
mod ancestor_words {
    use super::ancestor_word;

    #[test]
    fn ancestors_are_named_by_place() {
        assert_eq!(ancestor_word(2), "Father");
        assert_eq!(ancestor_word(3), "Mother");
        assert_eq!(ancestor_word(5), "Father's mother");
        assert_eq!(ancestor_word(6), "Mother's father");
        assert_eq!(ancestor_word(8), "Great-grandfather (father's side)");
        assert_eq!(ancestor_word(15), "Great-grandmother (mother's side)");
        assert_eq!(ancestor_word(16), "2nd great-grandfather (father's side)");
        assert_eq!(ancestor_word(63), "3rd great-grandmother (mother's side)");
        assert_eq!(ancestor_word(128), "5th great-grandfather (father's side)");
    }
}

#[cfg(test)]
mod x_tests {
    use super::x_share;
    use crate::*;

    #[test]
    fn research_gaps() {
        let mut p = Person { name: "A".into(), ..Default::default() };
        assert_eq!(super::gap_level(&p).0, 1);
        p.sources.push(Source { page: "p. 3".into(), ..Default::default() });
        assert_eq!(super::gap_level(&p), (2, vec!["birth date", "birth place", "death date", "death place"]));
        (p.bd, p.bp, p.dd, p.dp) = ("1850".into(), "Leeds".into(), "1920".into(), "Boise".into());
        assert_eq!(super::gap_level(&p).0, 3);
    }

    #[test]
    fn x_dna_shares() {
        // a man: all from his mother, nothing from his father
        assert_eq!(x_share(2, true), 0.0);
        assert_eq!(x_share(3, true), 1.0);
        // his mother's father passes his whole X to her: half of hers
        assert_eq!(x_share(6, true), 0.5);
        assert_eq!(x_share(7, true), 0.5);
        // his mother's father's father: none
        assert_eq!(x_share(12, true), 0.0);
        assert_eq!(x_share(13, true), 0.5);
        // a woman: half from each parent; her father's father none
        assert_eq!(x_share(2, false), 0.5);
        assert_eq!(x_share(4, false), 0.0);
        assert_eq!(x_share(5, false), 0.5);
        // the shares in each generation add up to the whole X
        for m in [true, false] {
            for g in 1..8usize {
                let sum: f32 = ((1 << g)..(2 << g)).map(|k| x_share(k, m)).sum();
                assert!((sum - 1.0).abs() < 1e-5, "{m} {g} {sum}");
            }
        }
    }
}
