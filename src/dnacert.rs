//! Reports > DNA certificate: a framed certificate of a DNA test, to print and hang on the wall.
//! For a Y-DNA or mtDNA test it names the haplogroup, tells the story of that branch with a map of
//! the route it is thought to have taken out of Africa, lists the markers or mutations, and shows
//! the tested line in the tree. For an autosomal test it shows the ethnicity estimate on a map.
//! The idea comes from the old certificates of the DNA testing pioneers; the words, maps and
//! designs are Gilded Roots' own. Drawn straight into a PDF (see `pdfout.rs`).

use super::*;
use crate::dna::DnaTest;
use crate::haplos::{self, Haplo};

/// The poster size for Letter and for A4 paper.
pub(crate) const POSTER: [&str; 2] = ["Poster (18 \u{d7} 24 in)", "Poster (A2)"];

pub(crate) const STYLES: [&str; 5] = ["Parchment and gold", "Victorian", "Georgian", "Insular knotwork", "Plain"];

#[derive(Clone, PartialEq, Serialize, Deserialize, Debug)]
#[serde(default)]
pub(crate) struct CertOpts {
    pub(crate) style: u8,
    /// On its side (landscape).
    pub(crate) wide: bool,
    pub(crate) map: bool,
    pub(crate) markers: bool,
    pub(crate) line: bool,
    pub(crate) seal: bool,
    /// A second page with the branch tree and the path down to the person's branch.
    pub(crate) tree: bool,
    pub(crate) by: String,
    /// Printed as a poster: 18 x 24 inches with Letter paper chosen, A2 with A4.
    pub(crate) poster: bool,
}

impl Default for CertOpts {
    fn default() -> Self {
        CertOpts { style: 0, wide: true, map: true, markers: true, line: true, seal: true, tree: true, by: String::new(), poster: false }
    }
}

/// The colours of one style.
pub(crate) struct Look {
    pub(crate) paper: Rgb,
    pub(crate) ink: Rgb,
    pub(crate) accent: Rgb,
    pub(crate) gold: Rgb,
    pub(crate) soft: Rgb,
    sea: Rgb,
    land: Rgb,
    coast: Rgb,
    route: Rgb,
}

pub(crate) fn look(style: u8) -> Look {
    match style {
        1 => Look { paper: [250, 241, 222], ink: [52, 30, 30], accent: [118, 30, 44], gold: [170, 132, 66], soft: [140, 110, 100], sea: [238, 226, 204], land: [216, 198, 166], coast: [128, 96, 80], route: [118, 30, 44] },
        2 => Look { paper: [248, 242, 228], ink: [28, 24, 22], accent: [28, 24, 22], gold: [120, 100, 70], soft: [120, 112, 100], sea: [240, 234, 220], land: [218, 208, 186], coast: [90, 80, 66], route: [150, 40, 32] },
        3 => Look { paper: [246, 238, 216], ink: [40, 36, 28], accent: [44, 92, 62], gold: [176, 140, 64], soft: [120, 120, 96], sea: [232, 228, 206], land: [206, 200, 160], coast: [80, 96, 70], route: [150, 46, 36] },
        4 => Look { paper: [255, 255, 255], ink: [34, 38, 44], accent: [52, 88, 130], gold: [52, 88, 130], soft: [120, 126, 134], sea: [232, 240, 247], land: [222, 226, 218], coast: [140, 150, 160], route: [200, 80, 40] },
        _ => Look { paper: [247, 238, 214], ink: [58, 42, 24], accent: [150, 112, 44], gold: [182, 142, 62], soft: [146, 122, 88], sea: [234, 224, 198], land: [215, 197, 158], coast: [140, 114, 74], route: [150, 40, 30] },
    }
}

pub(crate) fn rect(x: f32, y: f32, w: f32, h: f32) -> Vec<Seg> {
    round_rect(x, y, w, h, 0.0)
}

pub(crate) fn circle(cx: f32, cy: f32, r: f32) -> Vec<Seg> {
    pdfout::oval(cx - r, cy - r, 2.0 * r, 2.0 * r)
}

pub(crate) fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    [0, 1, 2].map(|i| (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t).round() as u8)
}

/// The frame around the sheet, in the style chosen.
pub(crate) fn border(sc: &mut Scene, w: f32, h: f32, lk: &Look, style: u8) {
    let m = 22.0;
    match style {
        1 => {
            // Victorian: a fine rule, a heavy coloured one, and rosettes in the corners
            sc.path(rect(m, m, w - 2.0 * m, h - 2.0 * m), None, Some((lk.gold, 0.8)));
            sc.path(rect(m + 5.0, m + 5.0, w - 2.0 * m - 10.0, h - 2.0 * m - 10.0), None, Some((lk.accent, 3.0)));
            sc.path(rect(m + 11.0, m + 11.0, w - 2.0 * m - 22.0, h - 2.0 * m - 22.0), None, Some((lk.gold, 0.6)));
            for (x, y) in [(m + 5.0, m + 5.0), (w - m - 5.0, m + 5.0), (m + 5.0, h - m - 5.0), (w - m - 5.0, h - m - 5.0)] {
                sc.path(circle(x, y, 11.0), Some(lk.paper), Some((lk.accent, 1.6)));
                for k in 0..8 {
                    let a = k as f32 * std::f32::consts::PI / 4.0;
                    sc.path(circle(x + a.cos() * 6.0, y + a.sin() * 6.0, 2.4), Some(lk.gold), None);
                }
                sc.path(circle(x, y, 2.6), Some(lk.accent), None);
            }
        }
        2 => {
            // Georgian: a double rule with a key pattern between
            let (o, band) = (m, 11.0);
            sc.path(rect(o, o, w - 2.0 * o, h - 2.0 * o), None, Some((lk.ink, 1.2)));
            sc.path(rect(o + band + 4.0, o + band + 4.0, w - 2.0 * (o + band + 4.0), h - 2.0 * (o + band + 4.0)), None, Some((lk.ink, 0.6)));
            let unit = 11.0;
            let key = |sc: &mut Scene, x: f32, y: f32, along_x: bool, len: f32| {
                let n = (len / unit).floor() as usize;
                let start = (len - n as f32 * unit) / 2.0;
                let mut d = Vec::new();
                for i in 0..n {
                    let s = start + i as f32 * unit;
                    // one turn of the key, in a square of `unit`
                    let pts = [(0.0, 9.0), (0.0, 1.0), (8.0, 1.0), (8.0, 6.0), (3.0, 6.0), (3.0, 4.0), (6.0, 4.0)];
                    for (j, (a, b)) in pts.iter().enumerate() {
                        let (px, py) = if along_x { (x + s + a, y + b) } else { (x + b, y + s + a) };
                        d.push(if j == 0 { Seg::M(px, py) } else { Seg::L(px, py) });
                    }
                }
                sc.path(d, None, Some((lk.ink, 0.7)));
            };
            let inner = o + 3.0;
            key(sc, inner + band, inner, true, w - 2.0 * (inner + band));
            key(sc, inner + band, h - inner - band, true, w - 2.0 * (inner + band));
            key(sc, inner, inner + band, false, h - 2.0 * (inner + band));
            key(sc, w - inner - band, inner + band, false, h - 2.0 * (inner + band));
            for (x, y) in [(inner, inner), (w - inner - band, inner), (inner, h - inner - band), (w - inner - band, h - inner - band)] {
                sc.path(rect(x + 1.0, y + 1.0, band - 2.0, band - 2.0), None, Some((lk.ink, 0.7)));
                sc.path(circle(x + band / 2.0, y + band / 2.0, 1.6), Some(lk.ink), None);
            }
        }
        3 => {
            // Insular: two strands woven round the sheet between gold rules
            let (o, band) = (m, 14.0);
            sc.path(rect(o, o, w - 2.0 * o, h - 2.0 * o), None, Some((lk.gold, 1.4)));
            sc.path(rect(o + band, o + band, w - 2.0 * (o + band), h - 2.0 * (o + band)), None, Some((lk.gold, 1.4)));
            let mid = o + band / 2.0;
            let amp = band * 0.32;
            let strand = |sc: &mut Scene, phase: f32, ink: Rgb| {
                // the strand follows the band all the way round
                let (x0, y0, x1, y1) = (mid, mid, w - mid, h - mid);
                let per = (x1 - x0) * 2.0 + (y1 - y0) * 2.0;
                let wave = 16.0;
                let n = (per / 2.0) as usize;
                let mut d = Vec::new();
                for i in 0..=n {
                    let s = i as f32 / n as f32 * per;
                    let (px, py, nx, ny) = if s < x1 - x0 {
                        (x0 + s, y0, 0.0, 1.0)
                    } else if s < (x1 - x0) + (y1 - y0) {
                        (x1, y0 + s - (x1 - x0), -1.0, 0.0)
                    } else if s < 2.0 * (x1 - x0) + (y1 - y0) {
                        (x1 - (s - (x1 - x0) - (y1 - y0)), y1, 0.0, -1.0)
                    } else {
                        (x0, y1 - (s - 2.0 * (x1 - x0) - (y1 - y0)), 1.0, 0.0)
                    };
                    let off = amp * (s / wave * std::f32::consts::TAU + phase).sin();
                    let p = (px + nx * off, py + ny * off);
                    d.push(if i == 0 { Seg::M(p.0, p.1) } else { Seg::L(p.0, p.1) });
                }
                sc.path(d.clone(), None, Some((lk.paper, 3.6)));
                sc.path(d, None, Some((ink, 1.6)));
            };
            strand(sc, 0.0, lk.accent);
            strand(sc, std::f32::consts::PI, lk.gold);
            for (x, y) in [(o, o), (w - o - band, o), (o, h - o - band), (w - o - band, h - o - band)] {
                sc.path(rect(x, y, band, band), Some(lk.paper), Some((lk.gold, 1.4)));
                sc.path(circle(x + band / 2.0, y + band / 2.0, band * 0.3), None, Some((lk.accent, 1.4)));
            }
        }
        4 => {
            sc.path(rect(m, m, w - 2.0 * m, h - 2.0 * m), None, Some((lk.accent, 1.0)));
        }
        _ => {
            // parchment and gold: a heavy gold rule, a fine one, a row of beads, and lozenges at the corners
            sc.path(rect(m, m, w - 2.0 * m, h - 2.0 * m), None, Some((lk.gold, 3.2)));
            sc.path(rect(m + 7.0, m + 7.0, w - 2.0 * m - 14.0, h - 2.0 * m - 14.0), None, Some((lk.gold, 0.8)));
            let bead = |sc: &mut Scene, x0: f32, y0: f32, x1: f32, y1: f32| {
                let len = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
                let n = (len / 9.0) as usize;
                for i in 1..n {
                    let t = i as f32 / n as f32;
                    sc.path(circle(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, 0.9), Some(lk.gold), None);
                }
            };
            let b = m + 3.6;
            bead(sc, b, b, w - b, b);
            bead(sc, b, h - b, w - b, h - b);
            bead(sc, b, b, b, h - b);
            bead(sc, w - b, b, w - b, h - b);
            for (x, y) in [(m, m), (w - m, m), (m, h - m), (w - m, h - m)] {
                let r = 9.0;
                sc.path(vec![Seg::M(x, y - r), Seg::L(x + r, y), Seg::L(x, y + r), Seg::L(x - r, y), Seg::Z], Some(lk.paper), Some((lk.gold, 1.4)));
                sc.path(circle(x, y, 2.4), Some(lk.gold), None);
            }
        }
    }
}

/// A round seal with a scalloped edge.
pub(crate) fn seal(sc: &mut Scene, cx: f32, cy: f32, r: f32, lk: &Look, top: &str, mid: &str) {
    let n = 40;
    let mut d = Vec::new();
    for i in 0..=n * 2 {
        let a = i as f32 / (n * 2) as f32 * std::f32::consts::TAU;
        let rr = if i % 2 == 0 { r } else { r * 0.93 };
        let p = (cx + a.cos() * rr, cy + a.sin() * rr);
        d.push(if i == 0 { Seg::M(p.0, p.1) } else { Seg::L(p.0, p.1) });
    }
    d.push(Seg::Z);
    sc.path(d, Some(lk.gold), None);
    sc.path(circle(cx, cy, r * 0.8), None, Some((lk.paper, 0.9)));
    sc.path(circle(cx, cy, r * 0.72), None, Some((lk.paper, 0.5)));
    let fit = |s: &str, size: f32, face: Face| {
        let mut z = size;
        while z > 5.0 && text_w(face, z, s) > r * 1.3 {
            z -= 0.5;
        }
        z
    };
    let z1 = fit(top, r * 0.2, Face::SansBold);
    sc.centred(cx, cy - r * 0.12, z1, Face::SansBold, lk.paper, top);
    let z2 = fit(mid, r * 0.36, Face::SerifBold);
    sc.centred(cx, cy + r * 0.32, z2, Face::SerifBold, lk.paper, mid);
}

/// The longitudes of a route made continuous, so one crossing the date line does not jump.
fn unwrap(route: &[(f32, f32)]) -> Vec<(f32, f32)> {
    let mut out: Vec<(f32, f32)> = Vec::new();
    for &(lon, lat) in route {
        let lon = match out.last() {
            Some(&(p, _)) => lon + 360.0 * ((p - lon) / 360.0).round(),
            None => lon,
        };
        out.push((lon, lat));
    }
    out
}

/// What the map shows: its middle and how many points to a degree.
struct View {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    lon0: f32,
    lat0: f32,
    k: f32,
    c: f32,
}

impl View {
    fn fit(x: f32, y: f32, w: f32, h: f32, pts: &[(f32, f32)]) -> View {
        let (mut a, mut b, mut lo, mut hi) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for &(lon, lat) in pts {
            (a, b, lo, hi) = (a.min(lon), b.max(lon), lo.min(lat), hi.max(lat));
        }
        if pts.is_empty() {
            (a, b, lo, hi) = (-20.0, 60.0, -10.0, 60.0);
        }
        let (mut a, mut b, mut lo, mut hi) = (a - 22.0, b + 22.0, lo - 14.0, hi + 12.0);
        if b - a < 80.0 {
            let m = (a + b) / 2.0;
            (a, b) = (m - 40.0, m + 40.0);
        }
        if hi - lo < 46.0 {
            let m = (lo + hi) / 2.0;
            (lo, hi) = (m - 23.0, m + 23.0);
        }
        let c = ((lo + hi) / 2.0).to_radians().cos().max(0.55);
        let k = (w / ((b - a) * c)).min(h / (hi - lo));
        let mut lat0 = (lo + hi) / 2.0;
        let half_lat = h / k / 2.0;
        lat0 = if half_lat >= 72.0 { 10.0 } else { lat0.clamp(-62.0 + half_lat, 82.0 - half_lat) };
        View { x, y, w, h, lon0: (a + b) / 2.0, lat0, k, c }
    }
    fn at(&self, lon: f32, lat: f32) -> (f32, f32) {
        (self.x + self.w / 2.0 + (lon - self.lon0) * self.k * self.c, self.y + self.h / 2.0 - (lat - self.lat0) * self.k)
    }
    fn lon_span(&self) -> (f32, f32) {
        let half = self.w / 2.0 / (self.k * self.c);
        (self.lon0 - half, self.lon0 + half)
    }
    fn lat_span(&self) -> (f32, f32) {
        let half = self.h / 2.0 / self.k;
        (self.lat0 - half, self.lat0 + half)
    }
}

/// A smooth line through the points.
fn smooth(p: &[(f32, f32)]) -> Vec<Seg> {
    let mut d = vec![Seg::M(p[0].0, p[0].1)];
    for i in 0..p.len() - 1 {
        let a = p[i.saturating_sub(1)];
        let (b, c) = (p[i], p[i + 1]);
        let e = p[(i + 2).min(p.len() - 1)];
        let t = 0.18;
        d.push(Seg::C(b.0 + (c.0 - a.0) * t, b.1 + (c.1 - a.1) * t, c.0 - (e.0 - b.0) * t, c.1 - (e.1 - b.1) * t, c.0, c.1));
    }
    d
}

/// The world map, with the route of a branch or the spots of an ethnicity estimate.
fn map(sc: &mut Scene, x: f32, y: f32, w: f32, h: f32, lk: &Look, route: &[(f32, f32)], spots: &[(f32, f32, f32, String)]) {
    let route = unwrap(route);
    let mut pts = route.clone();
    pts.extend(spots.iter().map(|s| (s.0, s.1)));
    let v = View::fit(x, y, w, h, &pts);
    sc.path(rect(x, y, w, h), Some(lk.sea), None);
    sc.items.push(Item::Clip { d: Some(rect(x, y, w, h)) });
    let (la, lb) = v.lon_span();
    let (ya, yb) = v.lat_span();
    // faint lines of longitude and latitude, as on an old map
    let grid = mix(lk.sea, lk.coast, 0.25);
    let mut g = (la / 20.0).floor() * 20.0;
    while g <= lb {
        let (p, q) = (v.at(g, ya), v.at(g, yb));
        sc.line(p, q, grid, 0.35);
        g += 20.0;
    }
    let mut g = (ya / 20.0).floor() * 20.0;
    while g <= yb {
        let (p, q) = (v.at(la, g), v.at(lb, g));
        sc.line(p, q, grid, 0.35);
        g += 20.0;
    }
    for ring in crate::mapview::land_rings() {
        let (mut a, mut b, mut lo, mut hi) = (f32::MAX, f32::MIN, f32::MAX, f32::MIN);
        for p in ring {
            (a, b, lo, hi) = (a.min(p[0]), b.max(p[0]), lo.min(p[1]), hi.max(p[1]));
        }
        for off in [-360.0, 0.0, 360.0] {
            if b + off < la || a + off > lb || hi < ya || lo > yb {
                continue;
            }
            let mut d = Vec::with_capacity(ring.len() / 2);
            let mut last = (f32::MAX, f32::MAX);
            for p in ring {
                let q = v.at(p[0] + off, p[1]);
                if (q.0 - last.0).abs() + (q.1 - last.1).abs() < 0.7 {
                    continue;
                }
                d.push(if d.is_empty() { Seg::M(q.0, q.1) } else { Seg::L(q.0, q.1) });
                last = q;
            }
            if d.len() > 2 {
                d.push(Seg::Z);
                sc.path(d, Some(lk.land), Some((lk.coast, 0.4)));
            }
        }
    }
    if route.len() > 1 {
        let p: Vec<(f32, f32)> = route.iter().map(|&(lon, lat)| v.at(lon, lat)).collect();
        sc.path(smooth(&p), None, Some((lk.paper, 4.2)));
        sc.path(smooth(&p), None, Some((lk.route, 2.0)));
        // an arrow at the end
        let (e, f) = (p[p.len() - 1], p[p.len() - 2]);
        let (dx, dy) = (e.0 - f.0, e.1 - f.1);
        let l = (dx * dx + dy * dy).sqrt().max(0.01);
        let (ux, uy) = (dx / l, dy / l);
        let s = 7.0;
        let tip = (e.0 + ux * 2.0, e.1 + uy * 2.0);
        sc.path(vec![Seg::M(tip.0, tip.1), Seg::L(tip.0 - ux * s - uy * s * 0.55, tip.1 - uy * s + ux * s * 0.55), Seg::L(tip.0 - ux * s + uy * s * 0.55, tip.1 - uy * s - ux * s * 0.55), Seg::Z], Some(lk.route), None);
        for q in &p[1..p.len() - 1] {
            sc.path(circle(q.0, q.1, 1.5), Some(lk.paper), Some((lk.route, 0.8)));
        }
        let s0 = p[0];
        sc.path(circle(s0.0, s0.1, 3.4), Some(lk.route), Some((lk.paper, 1.0)));
        sc.text(s0.0 + 6.0, s0.1 + 3.0, 7.5, Face::SerifItalic, lk.ink, tr("East Africa"));
        sc.path(circle(e.0, e.1, 9.0), None, Some((lk.route, 1.2)));
        sc.path(circle(e.0, e.1, 13.0), None, Some((lk.route, 0.5)));
    } else if let Some(&(lon, lat)) = route.first() {
        let q = v.at(lon, lat);
        sc.path(circle(q.0, q.1, 4.0), Some(lk.route), Some((lk.paper, 1.0)));
        sc.path(circle(q.0, q.1, 10.0), None, Some((lk.route, 1.0)));
    }
    let biggest = spots.iter().map(|s| s.2).fold(1.0_f32, f32::max);
    let most = 2.0 + (w.min(h) * 0.045).min(15.0);
    let circles: Vec<((f32, f32), f32)> = spots.iter().map(|(lon, lat, pct, _)| (v.at(*lon, *lat), 2.5 + most * (pct / biggest).sqrt())).collect();
    for (i, (q, r)) in circles.iter().enumerate() {
        let c = PALETTE[i % PALETTE.len()];
        sc.path(circle(q.0, q.1, *r), Some(mix(c, lk.paper, 0.3)), Some((mix(c, lk.ink, 0.35), 0.8)));
    }
    // labels where they cover no other label, on a little patch of paper so the map does not show through
    let mut taken: Vec<[f32; 4]> = Vec::new();
    let clash = |a: &[f32; 4], b: &[f32; 4]| a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3];
    for (i, ((q, r), (_, _, pct, name))) in circles.iter().zip(spots).enumerate().take(10) {
        let label = format!("{name} {}", pct_words(*pct));
        let (lw, z) = (text_w(Face::SerifBold, 7.0, &label), 7.0);
        let tries = [(q.0 + r + 3.0, q.1 + 2.5), (q.0 - r - 3.0 - lw, q.1 + 2.5), (q.0 - lw / 2.0, q.1 + r + 9.0), (q.0 - lw / 2.0, q.1 - r - 4.0), (q.0 + r + 3.0, q.1 + 11.0), (q.0 + r + 3.0, q.1 - 6.0)];
        let fits = |(tx, ty): (f32, f32)| [tx - 2.0, ty - z, tx + lw + 2.0, ty + 2.5];
        let inside = |b: &[f32; 4]| b[0] > x + 4.0 && b[2] < x + w - 4.0 && b[1] > y + 4.0 && b[3] < y + h - 4.0;
        let at = tries.iter().copied().find(|t| {
            let b = fits(*t);
            inside(&b) && !taken.iter().any(|o| clash(&b, o))
        });
        let Some(at) = at else { continue };
        let b = fits(at);
        sc.path(round_rect(b[0], b[1], b[2] - b[0], b[3] - b[1], 1.5), Some(lk.paper), Some((mix(PALETTE[i % PALETTE.len()], lk.paper, 0.2), 0.5)));
        sc.text(at.0, at.1, z, Face::SerifBold, lk.ink, label);
        taken.push(b);
    }
    sc.items.push(Item::Clip { d: None });
    sc.path(rect(x, y, w, h), None, Some((lk.ink, 0.9)));
    sc.path(rect(x + 3.0, y + 3.0, w - 6.0, h - 6.0), None, Some((lk.gold, 0.5)));
}

const PALETTE: [Rgb; 8] = [[86, 120, 170], [190, 100, 60], [80, 140, 90], [170, 70, 80], [130, 100, 170], [180, 150, 60], [70, 150, 150], [160, 110, 80]];

fn pct_words(p: f32) -> String {
    if p < 1.0 && p > 0.0 { "<1%".into() } else { format!("{}%", p.round() as i64) }
}

/// Lines of words, wrapped to a width; gives where the next line would go.
fn para(sc: &mut Scene, x: f32, y: f32, w: f32, size: f32, face: Face, ink: Rgb, s: &str, max_y: f32) -> f32 {
    let mut y = y;
    for l in wrap(face, size, s, w) {
        if y > max_y {
            break;
        }
        sc.text(x, y, size, face, ink, l);
        y += size * 1.38;
    }
    y
}

fn heading(sc: &mut Scene, x: f32, y: f32, w: f32, lk: &Look, s: &str) -> f32 {
    sc.text(x, y, 10.5, Face::SerifBold, lk.accent, s);
    sc.line((x, y + 4.0), (x + w, y + 4.0), lk.gold, 0.6);
    y + 17.0
}

fn title_case_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub(crate) fn today_words() -> String {
    const M: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    let t = today();
    match t.split('-').collect::<Vec<_>>()[..] {
        [y, m, d] => show_date(&format!("{} {} {y}", d.trim_start_matches('0'), M[m.parse::<usize>().unwrap_or(1).clamp(1, 12) - 1])),
        _ => t.clone(),
    }
}

/// Everything the certificate needs to know, gathered on the program's side.
#[derive(Clone)]
pub(crate) struct Cert {
    pub(crate) test: DnaTest,
    /// The name of the person tested (always shown: it is their certificate).
    pub(crate) who: String,
    /// The tested line in the tree, tester first, as "Name (years)".
    pub(crate) line: Vec<String>,
    /// The branch to tell about, if known.
    pub(crate) branch: Option<&'static Haplo>,
}

/// The certificate, drawn.
pub(crate) fn cert_scene(c: &Cert, o: &CertOpts, a4: bool) -> Scene {
    let (w, h) = small_sheet(a4, o.wide);
    let lk = look(o.style);
    let mut sc = Scene { w, h, items: Vec::new() };
    sc.path(rect(0.0, 0.0, w, h), Some(lk.paper), None);
    border(&mut sc, w, h, &lk, o.style);
    let t = &c.test;
    let kind = t.kind;
    let y_dna = kind == 1;
    let inner = 62.0;
    let cx = w / 2.0;
    let (title, carry) = match kind {
        1 => (tr("Father's Line"), tr("Y-DNA haplogroup, as reported by the testing company")),
        2 => (tr("Mother's Line"), tr("Mitochondrial DNA haplogroup, as reported by the testing company")),
        _ => (tr("Ancestral Origins"), tr("DNA ethnicity estimate, as reported by the testing company")),
    };
    let mut y = inner + 16.0;
    let mut tz = if o.wide { 26.0 } else { 24.0 };
    while tz > 14.0 && text_w(Face::SerifBold, tz, title) > w - 2.0 * inner {
        tz -= 1.0;
    }
    sc.centred(cx, y, tz, Face::SerifBold, lk.accent, title);
    y += 10.0;
    // a little flourish under the title
    sc.line((cx - 70.0, y), (cx - 8.0, y), lk.gold, 0.8);
    sc.line((cx + 8.0, y), (cx + 70.0, y), lk.gold, 0.8);
    sc.path(vec![Seg::M(cx, y - 4.0), Seg::L(cx + 4.0, y), Seg::L(cx, y + 4.0), Seg::L(cx - 4.0, y), Seg::Z], Some(lk.gold), None);
    y += 20.0;
    sc.centred(cx, y, 11.0, Face::SerifItalic, lk.ink, tr("The DNA results of"));
    y += 30.0;
    let who = if c.who.trim().is_empty() { "________________________".to_string() } else { c.who.clone() };
    let mut nz = 30.0;
    while nz > 14.0 && text_w(Face::SerifBold, nz, &who) > w - 2.0 * inner {
        nz -= 1.0;
    }
    sc.centred(cx, y, nz, Face::SerifBold, lk.ink, &who);
    y += 20.0;
    let hap = t.line.haplogroup.trim();
    if kind == 0 {
        sc.centred(cx, y, 11.0, Face::SerifItalic, lk.ink, carry);
        y += 14.0;
    } else {
        sc.centred(cx, y, 11.0, Face::SerifItalic, lk.ink, carry);
        y += 26.0;
        let shown = if hap.is_empty() { "______".to_string() } else { hap.to_string() };
        sc.centred(cx, y, 22.0, Face::SerifBold, lk.accent, &shown);
        y += 17.0;
        if let Some(b) = c.branch {
            let line = if b.key.eq_ignore_ascii_case(hap) {
                title_case_first(&tr_dyn(b.title))
            } else {
                trf("A branch of {}, {}", &["A branch of ", ", ", ""], &[b.key.to_string(), tr_dyn(b.title)])
            };
            sc.centred(cx, y, 12.0, Face::SerifItalic, lk.ink, &line);
        }
        y += 8.0;
    }
    y += 12.0;
    let foot = h - inner - 6.0;
    let body_bottom = foot - 26.0;
    let left = inner;
    let right = w - inner;
    // the regions or the branch's route
    let mut spots: Vec<(f32, f32, f32, String)> = Vec::new();
    if kind == 0 {
        let mut rs: Vec<&crate::dna::Region> = t.regions.iter().filter(|r| r.pct > 0.0).collect();
        rs.sort_by(|a, b| b.pct.partial_cmp(&a.pct).unwrap_or(std::cmp::Ordering::Equal));
        for r in rs {
            if let Some([lon, lat]) = crate::dna::region_place(&r.name) {
                spots.push((lon, lat, r.pct, r.name.clone()));
            }
        }
    }
    let route: Vec<(f32, f32)> = c.branch.map(|b| b.route.to_vec()).unwrap_or_default();
    let seal_r = if o.wide { 40.0 } else { 38.0 };
    let (seal_top, seal_mid) = match kind {
        1 => ("Y-DNA".to_string(), c.branch.map(|b| b.key.to_string()).unwrap_or_else(|| hap.split('-').next().unwrap_or("").to_string())),
        2 => ("mtDNA".to_string(), c.branch.map(|b| b.key.to_string()).unwrap_or_else(|| hap.chars().take(3).collect())),
        _ => ("DNA".to_string(), tr("Origins").to_string()),
    };
    let (text_x, text_w_, text_top, map_rect);
    if o.wide {
        let gap = 22.0;
        let mw = if o.map { (right - left) * 0.55 } else { 0.0 };
        map_rect = (left, y, mw, body_bottom - y);
        text_x = if o.map { left + mw + gap } else { left + 20.0 };
        text_w_ = right - text_x - if o.map { 0.0 } else { 20.0 };
        text_top = y + 8.0;
    } else {
        let mh = if o.map { (body_bottom - y) * 0.5 } else { 0.0 };
        map_rect = (left, y, right - left, mh);
        text_x = left;
        text_w_ = right - left;
        text_top = y + mh + if o.map { 22.0 } else { 8.0 };
    }
    if o.map && map_rect.2 > 40.0 && map_rect.3 > 40.0 {
        map(&mut sc, map_rect.0, map_rect.1, map_rect.2, map_rect.3, &lk, &route, &spots);
    }
    // the words beside or under the map
    let seal_room = if o.seal { seal_r * 2.0 + 6.0 } else { 0.0 };
    // in landscape the seal sits on the corner of the map, so the words have the whole column
    let max_y = body_bottom - if o.wide && !o.map { seal_room * 0.8 } else { 0.0 };
    let two_cols = !o.wide;
    let col_w = if two_cols { (text_w_ - 24.0) / 2.0 } else { text_w_ };
    let mut ty = text_top;
    let mut col2 = (text_x + col_w + 24.0, text_top);
    if kind == 0 {
        // the regions with bars
        ty = heading(&mut sc, text_x, ty, col_w, &lk, tr("Ethnicity estimate"));
        let mut rs: Vec<&crate::dna::Region> = t.regions.iter().filter(|r| r.pct > 0.0 || r.under).collect();
        rs.sort_by(|a, b| b.pct.partial_cmp(&a.pct).unwrap_or(std::cmp::Ordering::Equal));
        let biggest = rs.first().map(|r| r.pct).unwrap_or(1.0).max(1.0);
        let row = 14.5;
        let room = ((max_y - ty) / row).floor().max(0.0) as usize * if two_cols { 2 } else { 1 };
        let n = rs.len().min(room);
        for (i, r) in rs.iter().take(n).enumerate() {
            let (x, yy) = if two_cols && i >= n.div_ceil(2) { (col2.0, col2.1 + 17.0 + (i - n.div_ceil(2)) as f32 * row) } else { (text_x, ty + i as f32 * row) };
            let label_w = col_w * 0.52;
            let (name, size) = region_label(&r.name, label_w - 4.0);
            sc.text(x, yy, size, Face::Serif, lk.ink, name);
            let bx = x + label_w;
            let bw = col_w - label_w - 34.0;
            sc.path(rect(bx, yy - 7.0, bw, 7.0), Some(mix(lk.paper, lk.soft, 0.18)), None);
            let c = PALETTE[i % PALETTE.len()];
            sc.path(rect(bx, yy - 7.0, (bw * r.pct / biggest).max(1.0), 7.0), Some(mix(c, lk.paper, 0.2)), None);
            let p = r.pct_text();
            sc.text(bx + bw + 5.0, yy, 9.0, Face::SerifBold, lk.ink, p);
        }
        if rs.is_empty() {
            sc.text(text_x, ty, 9.5, Face::SerifItalic, lk.soft, tr("No regions yet."));
        }
        // the whole estimate as a ring, if there is room under the list
        let list_end = if two_cols { ty + n.div_ceil(2) as f32 * row } else { ty + n as f32 * row };
        let ring_r = ((max_y - list_end - 30.0) / 2.0).min(col_w / 2.0 - 10.0).min(78.0);
        let total: f32 = rs.iter().map(|r| r.pct).sum();
        if !two_cols && ring_r > 34.0 && total > 0.0 {
            let (rx, ry) = (text_x + col_w / 2.0, list_end + 18.0 + ring_r);
            let mut a0 = -std::f32::consts::FRAC_PI_2;
            for (i, r) in rs.iter().enumerate() {
                let a1 = a0 + r.pct / total.max(100.0) * std::f32::consts::TAU;
                let steps = (((a1 - a0) / 0.05).ceil() as usize).max(2);
                let mut d = Vec::new();
                for k in 0..=steps {
                    let a = a0 + (a1 - a0) * k as f32 / steps as f32;
                    let p = (rx + a.cos() * ring_r, ry + a.sin() * ring_r);
                    d.push(if k == 0 { Seg::M(p.0, p.1) } else { Seg::L(p.0, p.1) });
                }
                for k in (0..=steps).rev() {
                    let a = a0 + (a1 - a0) * k as f32 / steps as f32;
                    d.push(Seg::L(rx + a.cos() * ring_r * 0.58, ry + a.sin() * ring_r * 0.58));
                }
                d.push(Seg::Z);
                sc.path(d, Some(mix(PALETTE[i % PALETTE.len()], lk.paper, 0.2)), Some((lk.paper, 1.0)));
                a0 = a1;
            }
            sc.path(circle(rx, ry, ring_r + 3.0), None, Some((lk.gold, 0.6)));
            if let Some(top) = rs.first() {
                let mut z = 10.0;
                while z > 6.0 && text_w(Face::SerifBold, z, &top.name) > ring_r * 1.05 {
                    z -= 0.5;
                }
                sc.centred(rx, ry - 2.0, z, Face::SerifBold, lk.ink, &top.name);
                sc.centred(rx, ry + 13.0, 13.0, Face::SerifBold, lk.accent, &top.pct_text());
            }
        }
        if two_cols {
            col2.1 = text_top;
            heading(&mut sc, col2.0, col2.1, col_w, &lk, "");
        }
    } else {
        ty = heading(&mut sc, text_x, ty, col_w, &lk, tr("The story of this line"));
        let about = match c.branch {
            Some(b) => tr_dyn(b.about),
            None if hap.is_empty() => tr("Type the haplogroup on the DNA tab, and its story and route will appear here.").to_string(),
            None => tr("This haplogroup is not in Gilded Roots' list of the main branches yet. Choose the branch it belongs to in the certificate window to tell its story.").to_string(),
        };
        ty = para(&mut sc, text_x, ty, col_w, 9.6, Face::Serif, lk.ink, &about, max_y);
        ty += 8.0;
        // markers or mutations
        if o.markers {
            let (cx2, cy2) = if two_cols { (col2.0, col2.1) } else { (text_x, ty) };
            let mut yy = cy2;
            if y_dna && !t.line.markers.is_empty() {
                yy = heading(&mut sc, cx2, yy, col_w, &lk, &trf("Y-STR markers ({})", &["Y-STR markers (", ")"], &[t.line.markers.len().to_string()]));
                let widest = t.line.markers.iter().map(|(m, v)| text_w(Face::SansBold, 8.5, v).max(text_w(Face::Sans, 5.6, m))).fold(0.0_f32, f32::max);
                let cell = ((widest + 7.0).max(40.0), 19.0);
                let cols = ((col_w / cell.0).floor() as usize).max(1);
                let room_rows = (((if two_cols { max_y - 60.0 } else { max_y }) - yy) / cell.1).floor().max(0.0) as usize;
                let rows = room_rows.min(t.line.markers.len().div_ceil(cols)).min(if two_cols { 6 } else { 5 });
                let shown = (rows * cols).min(t.line.markers.len());
                for (i, (m, v)) in t.line.markers.iter().take(shown).enumerate() {
                    let (gx, gy) = (cx2 + (i % cols) as f32 * cell.0, yy + (i / cols) as f32 * cell.1);
                    sc.text(gx, gy - 4.0, 5.6, Face::Sans, lk.soft, m.clone());
                    sc.text(gx, gy + 5.0, 8.5, Face::SansBold, lk.ink, v.clone());
                }
                yy += rows as f32 * cell.1 + 4.0;
                if shown < t.line.markers.len() {
                    sc.text(cx2, yy, 7.5, Face::SerifItalic, lk.soft, trf("...and {} more", &["...and ", " more"], &[(t.line.markers.len() - shown).to_string()]));
                    yy += 11.0;
                }
            } else if !y_dna && !t.line.mutations.trim().is_empty() {
                yy = heading(&mut sc, cx2, yy, col_w, &lk, tr("Differences from the reference sequence"));
                let lines = wrap(Face::Sans, 8.2, t.line.mutations.trim(), col_w);
                for l in lines.iter().take(6) {
                    sc.text(cx2, yy, 8.2, Face::Sans, lk.ink, l.clone());
                    yy += 11.5;
                }
            }
            if two_cols {
                col2.1 = yy + 6.0;
            } else {
                ty = yy + 6.0;
            }
        }
    }
    // the line in the tree
    if o.line && kind != 0 && !c.line.is_empty() {
        let (lx, ly) = if two_cols { col2 } else { (text_x, ty) };
        let mut yy = heading(&mut sc, lx, ly, col_w, &lk, if y_dna { tr("The father's line in your tree") } else { tr("The mother's line in your tree") });
        let room = ((max_y - yy) / 11.5).floor().max(0.0) as usize;
        let n = c.line.len().min(room.max(1));
        // the tester, then up to the earliest known, skipping the middle if there is not room
        let picks: Vec<usize> = if n >= c.line.len() {
            (0..c.line.len()).collect()
        } else {
            let mut v: Vec<usize> = (0..n.saturating_sub(2)).collect();
            v.push(usize::MAX);
            v.push(c.line.len() - 1);
            v
        };
        for i in picks {
            if i == usize::MAX {
                sc.text(lx + 8.0, yy, 8.5, Face::Serif, lk.soft, "⋮");
            } else {
                let mark = if i == c.line.len() - 1 && c.line.len() > 1 { tr("earliest known") } else { "" };
                let label = format!("{}{}", "   ".repeat(0), c.line[i]);
                let face = if i == c.line.len() - 1 { Face::SerifBold } else { Face::Serif };
                let mut s = label;
                while s.len() > 6 && text_w(face, 8.8, &s) > col_w - 70.0 {
                    s.pop();
                }
                sc.text(lx, yy, 8.8, face, lk.ink, format!("{}. {}", i + 1, s));
                if !mark.is_empty() {
                    sc.text(lx + col_w - text_w(Face::SerifItalic, 7.5, mark), yy, 7.5, Face::SerifItalic, lk.soft, mark);
                }
            }
            yy += 11.5;
        }
    }
    // the seal
    if o.seal {
        let (sx, sy) = if o.wide && o.map {
            (map_rect.0 + map_rect.2 - seal_r * 0.55, map_rect.1 + map_rect.3 - seal_r * 0.45)
        } else if o.wide {
            (right - seal_r - 4.0, foot - seal_r - 18.0)
        } else {
            // under the story, in the left column
            (text_x + col_w / 2.0, foot - seal_r - 22.0)
        };
        seal(&mut sc, sx, sy, seal_r, &lk, &seal_top, &seal_mid);
    }
    // the footer
    sc.line((left, foot - 12.0), (right, foot - 12.0), lk.gold, 0.6);
    let mut tested: Vec<String> = Vec::new();
    if !t.company.trim().is_empty() {
        tested.push(trf("Tested by {}", &["Tested by ", ""], &[t.company.trim().to_string()]));
    }
    if !t.line.level.trim().is_empty() && kind != 0 {
        tested.push(tr_dyn(t.line.level.trim()));
    }
    if !t.date.trim().is_empty() {
        tested.push(t.date.trim().to_string());
    }
    if !t.kit.trim().is_empty() {
        tested.push(trf("Kit {}", &["Kit ", ""], &[t.kit.trim().to_string()]));
    }
    sc.text(left, foot, 8.0, Face::Serif, lk.ink, tested.join("  ·  "));
    let by = if o.by.trim().is_empty() {
        trf("Prepared {} with Gilded Roots", &["Prepared ", " with Gilded Roots"], &[today_words()])
    } else {
        trf("Prepared by {}, {}, with Gilded Roots", &["Prepared by ", ", ", ", with Gilded Roots"], &[o.by.trim().to_string(), today_words()])
    };
    sc.text(right - text_w(Face::Serif, 8.0, &by), foot, 8.0, Face::Serif, lk.ink, by);
    let note = if kind == 0 {
        tr("An ethnicity estimate compares this DNA with reference groups chosen by the testing company. Estimates differ between companies and change as their reference groups grow.")
    } else {
        tr("The route shows where this branch is thought to have arisen and spread, from published studies. It is a broad outline, not the journey of your own ancestors, and dates are estimates.")
    };
    let nz = 6.6;
    let lines = wrap(Face::SerifItalic, nz, note, right - left);
    for (i, l) in lines.iter().take(2).enumerate() {
        sc.centred(cx, foot + 11.0 + i as f32 * 8.5, nz, Face::SerifItalic, lk.soft, l);
    }
    sc
}

/// The finished PDF.
/// The poster sheet, in points: 18 x 24 inches, or A2.
pub(crate) fn poster_sheet(a4: bool, wide: bool) -> (f32, f32) {
    let (a, b) = if a4 { (1190.55, 1683.78) } else { (1296.0, 1728.0) };
    if wide { (b, a) } else { (a, b) }
}

pub(crate) fn cert_pdf(c: &Cert, o: &CertOpts, a4: bool) -> Result<Vec<u8>, String> {
    let mut sc = cert_scene(c, o, a4);
    let (pw, ph) = poster_sheet(a4, o.wide);
    if o.poster {
        sc.enlarge(pw, ph);
    }
    if !has_tree_page(c, o) {
        return pdfout::write(&sc, &[], tr("DNA certificate"), Sheets::One);
    }
    let first = sc.items.len();
    let mut two = tree_scene(c, o, a4);
    if o.poster {
        two.enlarge(pw, ph);
    }
    sc.items.append(&mut two.items);
    let all = sc.items.len();
    pdfout::write(&sc, &[], tr("DNA certificate"), Sheets::Each(vec![first, all]))
}

/// Whether the certificate has the branch tree as a second page.
pub(crate) fn has_tree_page(c: &Cert, o: &CertOpts) -> bool {
    o.tree && c.test.kind != 0
}

/// Where each kind of branch is most at home today, for the colours of the tree.
const REGION_HUE: [Rgb; 8] = [[176, 140, 52], [76, 112, 168], [190, 100, 60], [170, 70, 80], [76, 140, 88], [62, 146, 146], [128, 96, 168], [150, 100, 70]];

fn star(sc: &mut Scene, cx: f32, cy: f32, r: f32, fill: Rgb, edge: Rgb) {
    let mut d = Vec::new();
    for i in 0..10 {
        let a = -std::f32::consts::FRAC_PI_2 + i as f32 * std::f32::consts::PI / 5.0;
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        let p = (cx + a.cos() * rr, cy + a.sin() * rr);
        d.push(if i == 0 { Seg::M(p.0, p.1) } else { Seg::L(p.0, p.1) });
    }
    d.push(Seg::Z);
    sc.path(d, Some(fill), Some((edge, 0.7)));
}

/// A region's name for the list beside its bar: whole if it fits, a little smaller if that is
/// enough (down to 7.5 pt), otherwise shortened with "…", never just cut off.
fn region_label(name: &str, w: f32) -> (String, f32) {
    let mut size = 9.0_f32;
    while size > 7.5 && text_w(Face::Serif, size, name) > w {
        size -= 0.25;
    }
    (fit_text(Face::Serif, size, name, w), size)
}

pub(crate) fn fit_text(face: Face, size: f32, s: &str, w: f32) -> String {
    if text_w(face, size, s) <= w {
        return s.to_string();
    }
    let mut t: String = s.to_string();
    while !t.is_empty() && text_w(face, size, &(t.clone() + "…")) > w {
        t.pop();
    }
    let t = t.trim_end().to_string();
    if t.is_empty() { String::new() } else { t + "…" }
}

/// The second page: the main branches of the tree from the first father or mother, the way down
/// to the person's branch drawn in the accent colour, and every step of that way listed beside it.
pub(crate) fn tree_scene(c: &Cert, o: &CertOpts, a4: bool) -> Scene {
    let (w, h) = small_sheet(a4, o.wide);
    let lk = look(o.style);
    let mut sc = Scene { w, h, items: Vec::new() };
    sc.path(rect(0.0, 0.0, w, h), Some(lk.paper), None);
    border(&mut sc, w, h, &lk, o.style);
    let y_dna = c.test.kind == 1;
    let inner = 62.0;
    let (left, right, cx) = (inner, w - inner, w / 2.0);
    let foot = h - inner - 6.0;
    let mut y = inner + 16.0;
    let title = tr("The Branch Tree");
    sc.centred(cx, y, 22.0, Face::SerifBold, lk.accent, title);
    y += 9.0;
    sc.line((cx - 70.0, y), (cx - 8.0, y), lk.gold, 0.8);
    sc.line((cx + 8.0, y), (cx + 70.0, y), lk.gold, 0.8);
    sc.path(vec![Seg::M(cx, y - 4.0), Seg::L(cx + 4.0, y), Seg::L(cx, y + 4.0), Seg::L(cx - 4.0, y), Seg::Z], Some(lk.gold), None);
    y += 18.0;
    let root = if y_dna { tr("Y-chromosome Adam") } else { tr("Mitochondrial Eve") };
    let who = if c.who.trim().is_empty() { tr("the person tested").to_string() } else { c.who.trim().to_string() };
    let sub = if y_dna {
        trf("From Y-chromosome Adam, the forefather of every father's line living today, down to the branch of {}", &["From Y-chromosome Adam, the forefather of every father's line living today, down to the branch of ", ""], &[who])
    } else {
        trf("From Mitochondrial Eve, the foremother of every mother's line living today, down to the branch of {}", &["From Mitochondrial Eve, the foremother of every mother's line living today, down to the branch of ", ""], &[who])
    };
    for l in wrap(Face::SerifItalic, 10.5, &sub, right - left).iter().take(2) {
        sc.centred(cx, y, 10.5, Face::SerifItalic, lk.ink, l);
        y += 13.0;
    }
    y += 8.0;
    let bottom = foot - 26.0;
    let hap = c.test.line.haplogroup.trim();
    let ladder = haplos::ladder(c.branch, hap, &c.test.line.path, y_dna);
    // the main branch the way passes through last: the tree highlights the route down to it
    let deepest = ladder.iter().rev().find_map(|s| s.main.or_else(|| if s.between { None } else { haplos::exact(&s.name, y_dna) })).or(c.branch);
    let on_route: Vec<&str> = deepest.map(|d| haplos::route_down(d.key, y_dna)).unwrap_or_default();
    let (tree_r, lad_r) = if o.wide {
        let tw = (right - left) * 0.6;
        ((left, y, tw, bottom - y), (left + tw + 24.0, y, right - left - tw - 24.0, bottom - y))
    } else {
        let th = (bottom - y) * 0.58;
        ((left, y, right - left, th), (left, y + th + 16.0, right - left, bottom - y - th - 16.0))
    };
    draw_tree(&mut sc, &lk, tree_r, y_dna, root, &on_route, deepest.map(|d| d.key));
    draw_ladder(&mut sc, &lk, lad_r, root, &ladder);
    // the footer
    sc.line((left, foot - 12.0), (right, foot - 12.0), lk.gold, 0.6);
    let note = tr("Drawn from widely published research (the ISOGG Y-DNA tree and PhyloTree for mtDNA), simplified to the main branches; the branches further down are as entered from the testing company. Colors show where each branch is most common today, not where your own ancestors lived.");
    for (i, l) in wrap(Face::SerifItalic, 6.6, note, right - left).iter().take(3).enumerate() {
        sc.centred(cx, foot + 2.0 + i as f32 * 8.5, 6.6, Face::SerifItalic, lk.soft, l);
    }
    sc
}

/// The tree of main branches, the first father or mother on the left and the youngest branches
/// on the right, with the way down to the person's branch drawn strong.
fn draw_tree(sc: &mut Scene, lk: &Look, r: (f32, f32, f32, f32), y_dna: bool, root: &str, on_route: &[&str], mine: Option<&str>) {
    let (x0, y0, w, h) = r;
    let tree = haplos::tree(y_dna);
    let kids = |p: &str| -> Vec<&'static str> { tree.iter().filter(|(_, q)| *q == p).map(|(k, _)| *k).collect() };
    // leaves in order, and each branch's depth
    fn walk(k: &'static str, d: usize, kids: &dyn Fn(&str) -> Vec<&'static str>, order: &mut Vec<(&'static str, usize, bool)>) {
        let ch = kids(k);
        order.push((k, d, ch.is_empty()));
        for c in ch {
            walk(c, d + 1, kids, order);
        }
    }
    let mut order = Vec::new();
    for c in kids("") {
        walk(c, 1, &kids, &mut order);
    }
    let leaves = order.iter().filter(|o| o.2).count().max(1);
    let max_d = order.iter().map(|o| o.1).max().unwrap_or(1);
    let legend_h = 26.0;
    let row = ((h - legend_h - 16.0) / leaves as f32).min(16.0);
    let leaf_label = |k: &str| -> f32 {
        let title = haplos::get(k, y_dna).map(|hh| tr_dyn(hh.title)).unwrap_or_default();
        text_w(Face::SansBold, 7.2, k) + 4.0 + text_w(Face::SerifItalic, 6.4, &title)
    };
    let label_w = order.iter().filter(|o| o.2).map(|o| leaf_label(o.0)).fold(0.0_f32, f32::max).min(w * 0.42);
    let root_w = text_w(Face::SerifItalic, 7.0, root).min(90.0) + 8.0;
    let x0 = x0 + root_w;
    let w = w - root_w;
    let dx = ((w - label_w - 18.0) / max_d as f32).min(46.0);
    let mut pos: std::collections::HashMap<&str, (f32, f32)> = std::collections::HashMap::new();
    let mut li = 0;
    let top = y0 + 12.0;
    // leaves first, then each branch in the middle of its children (deepest first)
    for o in &order {
        if o.2 {
            pos.insert(o.0, (x0 + 6.0 + o.1 as f32 * dx, top + li as f32 * row + row / 2.0));
            li += 1;
        }
    }
    let mut by_depth: Vec<&(&str, usize, bool)> = order.iter().filter(|o| !o.2).collect();
    by_depth.sort_by_key(|o| std::cmp::Reverse(o.1));
    for o in by_depth {
        let ys: Vec<f32> = kids(o.0).iter().filter_map(|k| pos.get(k).map(|p| p.1)).collect();
        let yy = (ys.iter().cloned().fold(f32::MAX, f32::min) + ys.iter().cloned().fold(f32::MIN, f32::max)) / 2.0;
        pos.insert(o.0, (x0 + 6.0 + o.1 as f32 * dx, yy));
    }
    let root_ys: Vec<f32> = kids("").iter().filter_map(|k| pos.get(k).map(|p| p.1)).collect();
    let root_p = (x0 + 6.0, (root_ys.iter().cloned().fold(f32::MAX, f32::min) + root_ys.iter().cloned().fold(f32::MIN, f32::max)) / 2.0);
    let soft_line = mix(lk.soft, lk.paper, 0.35);
    // the lines: the way down drawn last, on top
    for strong in [false, true] {
        for (k, p) in tree {
            let on = on_route.contains(k);
            if on != strong {
                continue;
            }
            let (Some(&a), Some(&b)) = (if p.is_empty() { Some(&root_p) } else { pos.get(p) }, pos.get(k)) else { continue };
            let d = vec![Seg::M(a.0, a.1), Seg::L(a.0, b.1), Seg::L(b.0, b.1)];
            if on {
                sc.path(d, None, Some((lk.accent, 2.2)));
            } else {
                sc.path(d, None, Some((soft_line, 0.7)));
            }
        }
    }
    // the first father or mother
    sc.path(circle(root_p.0, root_p.1, 3.4), Some(lk.accent), Some((lk.paper, 0.8)));
    let rl = fit_text(Face::SerifItalic, 7.0, root, root_w - 8.0);
    sc.text(root_p.0 - 6.0 - text_w(Face::SerifItalic, 7.0, &rl), root_p.1 + 2.4, 7.0, Face::SerifItalic, lk.ink, rl);
    // the forks' names first, so no dot is hidden under one
    for (k, _, leaf) in &order {
        if *leaf {
            continue;
        }
        let p = pos[k];
        let on = on_route.contains(k);
        let (face, size, ink) = match (haplos::get(k, y_dna).is_some(), on) {
            (_, true) => (Face::SansBold, 6.4, lk.accent),
            (true, false) => (Face::SansBold, 6.0, lk.ink),
            (false, false) => (Face::Sans, 5.2, lk.soft),
        };
        // above the line coming in from the left, ending just before the fork
        let tw = text_w(face, size, k);
        let (lx, ly) = (p.0 - 4.0 - tw, p.1 - 2.4);
        sc.path(rect(lx - 1.0, ly - size * 0.78, tw + 2.0, size * 0.78 + 1.0), Some(lk.paper), None);
        sc.text(lx, ly, size, face, ink, k.to_string());
    }
    let mut used = [false; 8];
    for (k, _, leaf) in &order {
        let p = pos[k];
        let on = on_route.contains(k);
        let main = haplos::get(k, y_dna);
        match main {
            Some(hh) => {
                let reg = haplos::region(hh);
                used[reg] = true;
                let c = REGION_HUE[reg];
                sc.path(circle(p.0, p.1, if on { 3.4 } else { 2.6 }), Some(mix(c, lk.paper, 0.1)), Some((if on { lk.accent } else { lk.paper }, if on { 1.2 } else { 0.6 })));
            }
            None => sc.path(circle(p.0, p.1, 1.5), Some(if on { lk.accent } else { soft_line }), None),
        }
        if Some(*k) == mine {
            star(sc, p.0, p.1, 7.5, lk.gold, lk.accent);
        }
        if *leaf {
            let ink = if on { lk.accent } else { lk.ink };
            let kx = p.0 + 6.0 + if Some(*k) == mine { 4.0 } else { 0.0 };
            sc.text(kx, p.1 + 2.5, 7.2, Face::SansBold, ink, k.to_string());
            if let Some(hh) = main {
                let tx = kx + text_w(Face::SansBold, 7.2, k) + 4.0;
                let t = fit_text(Face::SerifItalic, 6.4, &tr_dyn(hh.title), x0 + w - tx);
                sc.text(tx, p.1 + 2.5, 6.4, Face::SerifItalic, lk.soft, t);
            }
        }
    }
    // which colour is which
    let mut lx = x0;
    let mut ly = y0 + h - legend_h + 12.0;
    for (i, name) in haplos::REGIONS.iter().enumerate() {
        if !used[i] {
            continue;
        }
        let t = tr_dyn(name);
        let tw = 9.0 + text_w(Face::Serif, 6.6, &t) + 12.0;
        if lx + tw > x0 + w {
            lx = x0;
            ly += 10.0;
        }
        sc.path(circle(lx + 3.0, ly - 2.3, 2.8), Some(REGION_HUE[i]), None);
        sc.text(lx + 9.0, ly, 6.6, Face::Serif, lk.ink, t);
        lx += tw;
    }
}

/// Every step from the first father or mother down to the person's branch, one under the other,
/// in more than one column if it is long.
fn draw_ladder(sc: &mut Scene, lk: &Look, r: (f32, f32, f32, f32), root: &str, ladder: &[haplos::Step]) {
    let (x0, y0, w, h) = r;
    let mut yy = heading(sc, x0, y0 + 10.0, w, lk, tr("The way down to your branch"));
    if ladder.is_empty() {
        for l in wrap(Face::SerifItalic, 9.0, tr("Type the haplogroup on the DNA tab, and its place on the tree will appear here."), w) {
            sc.text(x0, yy, 9.0, Face::SerifItalic, lk.soft, l);
            yy += 12.0;
        }
        return;
    }
    // the rows: the first father or mother, each step, and a row of dots where steps are not known
    #[derive(Clone, Copy, PartialEq)]
    enum Row {
        Root,
        Step(usize),
        Gap,
    }
    let mut rows = vec![Row::Root];
    for (i, st) in ladder.iter().enumerate() {
        rows.push(Row::Step(i));
        if st.gap && i + 1 < ladder.len() {
            rows.push(Row::Gap);
        }
    }
    let n = rows.len();
    let row = 12.0;
    let room = (((y0 + h - yy) / row).floor() as usize).max(1);
    let cols = n.div_ceil(room).clamp(1, 4);
    let per = n.div_ceil(cols);
    let col_w = w / cols as f32;
    let last = ladder.len() - 1;
    for i in 0..n.min(per * cols) {
        let (c, r) = (i / per, i % per);
        let x = x0 + c as f32 * col_w;
        let y = yy + r as f32 * row;
        let dot = (x + 4.0, y - 3.0);
        // the line joining the steps
        if r + 1 < per && i + 1 < n {
            if rows[i] == Row::Gap || rows[i + 1] == Row::Gap {
                for k in 1..4 {
                    sc.path(circle(dot.0, dot.1 + row * k as f32 / 4.0, 0.7), Some(lk.soft), None);
                }
            } else {
                sc.line((dot.0, dot.1 + 2.5), (dot.0, dot.1 + row - 2.5), lk.accent, 1.2);
            }
        }
        let si = match rows[i] {
            Row::Root => {
                sc.path(circle(dot.0, dot.1, 2.6), Some(lk.accent), None);
                sc.text(x + 11.0, y, 8.0, Face::SerifItalic, lk.ink, fit_text(Face::SerifItalic, 8.0, root, col_w - 14.0));
                continue;
            }
            Row::Gap => {
                sc.path(circle(dot.0, dot.1, 0.7), Some(lk.soft), None);
                let t = fit_text(Face::SerifItalic, 6.6, tr("branches not entered"), col_w - 14.0);
                sc.text(x + 11.0, y, 6.6, Face::SerifItalic, lk.soft, t);
                continue;
            }
            Row::Step(si) => si,
        };
        let s = &ladder[si];
        let mine = si == last;
        if mine {
            star(sc, dot.0, dot.1, 5.5, lk.gold, lk.accent);
        } else if s.between {
            sc.path(circle(dot.0, dot.1, 1.4), Some(lk.soft), None);
        } else {
            let fill = s.main.map(|m| REGION_HUE[haplos::region(m)]).unwrap_or(lk.paper);
            sc.path(circle(dot.0, dot.1, 2.4), Some(fill), Some((lk.accent, 0.8)));
        }
        let (face, size, ink) = if mine {
            (Face::SansBold, 8.4, lk.accent)
        } else if s.between {
            (Face::Sans, 6.8, lk.soft)
        } else {
            (Face::SansBold, 7.6, lk.ink)
        };
        let name = fit_text(face, size, &s.name, col_w - 16.0);
        sc.text(x + 11.0, y, size, face, ink, name.clone());
        let mut after = String::new();
        if let Some(m) = s.main {
            after = if m.key.eq_ignore_ascii_case(&s.name) { tr_dyn(m.title) } else if cols <= 2 { format!("{}, {}", m.key, tr_dyn(m.title)) } else { m.key.to_string() };
        } else if mine && cols <= 2 {
            after = tr("your branch").to_string();
        }
        if !after.is_empty() {
            let ax = x + 11.0 + text_w(face, size, &name) + 4.0;
            let t = fit_text(Face::SerifItalic, 6.4, &after, x + col_w - 4.0 - ax);
            if !t.is_empty() {
                sc.text(ax, y, 6.4, Face::SerifItalic, lk.soft, t);
            }
        }
    }
    // a note under the steps when the branches between are not known
    if ladder.iter().any(|s| s.gap) {
        let ny = yy + per.min(n) as f32 * row + 6.0;
        if ny < y0 + h {
            for (k, l) in wrap(Face::SerifItalic, 6.6, tr("The dotted line stands for branches between that are not entered. Paste the path from the testing company's haplotree page on the DNA tab to show them."), w).iter().take(2).enumerate() {
                sc.text(x0, ny + k as f32 * 8.0, 6.6, Face::SerifItalic, lk.soft, l.clone());
            }
        }
    }
}

type Pic = Result<egui::ColorImage, String>;
type Key = (CertOpts, usize, Option<&'static str>, bool, u64, u32, usize);

#[derive(Default)]
pub(crate) struct CertState {
    pub(crate) open: bool,
    pub(crate) test: usize,
    /// The branch chosen by hand; None to work it out from the haplogroup.
    branch: Option<&'static str>,
    job: Option<(Receiver<Pic>, Key)>,
    drawn: Option<Key>,
    tex: Option<egui::TextureHandle>,
    scale: u32,
    /// The page shown: 0 the certificate, 1 the branch tree.
    page: usize,
    error: String,
}

impl App {
    pub(crate) fn open_dna_certificate(&mut self, test: usize) {
        self.x.cert = CertState { open: crate::winframe::ask("cert.open"), test, ..Default::default() };
    }

    fn cert_data(&self, test: usize, branch: Option<&'static str>) -> Option<Cert> {
        let t = self.db.dna.get(test)?.clone();
        let who = t.person.and_then(|p| self.db.people.get(&p)).map(crate::genealogy::display_name).unwrap_or_default();
        let line = match (t.person, t.kind) {
            (Some(p), 1 | 2) if self.db.people.contains_key(&p) => {
                let db = self.print_db();
                crate::dnaline::direct_line(&db, p, t.kind == 1).into_iter().filter(|i| db.people.contains_key(i)).map(|i| db.label(i)).collect()
            }
            _ => Vec::new(),
        };
        let all = if t.kind == 1 { haplos::Y } else { haplos::MT };
        let found = match branch {
            Some(k) => all.iter().find(|h| h.key == k),
            None if t.kind == 0 => None,
            None => haplos::branch_for(&t.line.haplogroup, &t.line.path, t.kind == 1),
        };
        Some(Cert { test: t, who, line, branch: found })
    }

    pub(crate) fn dna_certificate_window(&mut self, ctx: &egui::Context) {
        if !self.x.cert.open {
            return;
        }
        if self.db.dna.is_empty() {
            self.x.cert.open = false;
            return;
        }
        if self.x.cert.test >= self.db.dna.len() {
            self.x.cert.test = 0;
        }
        let mut o = self.settings.dnacert.clone();
        let a4 = self.settings.paper_a4;
        let mut open = true;
        let mut out: Option<bool> = None;
        let labels: Vec<String> = self
            .db
            .dna
            .iter()
            .map(|t| {
                let who = t.person.and_then(|p| self.db.people.get(&p)).map(crate::genealogy::display_name).unwrap_or_default();
                let mut v = vec![tr_dyn(crate::dna::KINDS[(t.kind as usize).min(2)])];
                if !t.company.is_empty() {
                    v.push(t.company.clone());
                }
                if !who.is_empty() {
                    v.push(who);
                }
                v.join(" · ")
            })
            .collect();
        let kind = self.db.dna[self.x.cert.test].kind;
        let hap = self.db.dna[self.x.cert.test].line.haplogroup.clone();
        let hpath = self.db.dna[self.x.cert.test].line.path.clone();
        let room = ctx.screen_rect().size() - vec2(60.0, 90.0);
        crate::look::window_of("cert.open", crate::look::wtitle(tr("DNA certificate"))).open(&mut open).default_size([room.x.min(980.0), room.y.min(760.0)]).min_width(620.0).show(ctx, |ui| {
            let full = ui.available_rect_before_wrap();
            ui.allocate_rect(full, Sense::hover());
            let (lr, rr) = full.split_left_right_at_x(full.left() + 270.0);
            {
                let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(lr.shrink2(vec2(4.0, 0.0))));
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.label(RichText::new(tr("Which test")).strong());
                    let s = &mut self.x.cert;
                    egui::ComboBox::from_id_salt("cert-test").width(250.0).selected_text(labels[s.test].as_str()).show_ui(ui, |ui| {
                        for (i, l) in labels.iter().enumerate() {
                            if ui.selectable_label(s.test == i, l.as_str()).clicked() && s.test != i {
                                s.test = i;
                                s.branch = None;
                            }
                        }
                    });
                    if kind != 0 {
                        ui.add_space(6.0);
                        ui.label(RichText::new(tr("Branch")).strong());
                        let all = if kind == 1 { haplos::Y } else { haplos::MT };
                        let auto = haplos::branch_for(&hap, &hpath, kind == 1).map(|h| h.key);
                        let shown = match (s.branch, auto) {
                            (Some(k), _) => k.to_string(),
                            (None, Some(k)) => trf("{} (from {})", &["", " (from ", ")"], &[k.to_string(), hap.clone()]),
                            (None, None) => tr("Not found: choose one").to_string(),
                        };
                        egui::ComboBox::from_id_salt("cert-branch").width(250.0).selected_text(shown).show_ui(ui, |ui| {
                            if ui.selectable_label(s.branch.is_none(), tr("Work it out from the haplogroup")).clicked() {
                                s.branch = None;
                            }
                            for hh in all {
                                if ui.selectable_label(s.branch == Some(hh.key), format!("{}: {}", hh.key, tr_dyn(hh.title))).clicked() {
                                    s.branch = Some(hh.key);
                                }
                            }
                        });
                        ui.label(RichText::new(tr("Very detailed haplogroups (such as R-FGC11134) are told as the main branch they belong to. Choose it here if it is not found.")).small().weak());
                    }
                    ui.add_space(8.0);
                    ui.label(RichText::new(tr("Style")).strong());
                    let styles: Vec<(u8, &'static str)> = STYLES.iter().enumerate().map(|(i, s)| (i as u8, *s)).collect();
                    pick(ui, &mut o.style, &styles);
                    ui.add_space(6.0);
                    pick(ui, &mut o.wide, &[(true, "Landscape"), (false, "Portrait")]);
                    ui.horizontal(|ui| {
                        ui.label(tr("Paper:"));
                        pick(ui, &mut self.settings.paper_a4, &[(false, "Letter"), (true, "A4")]);
                    });
                    ui.horizontal(|ui| {
                        ui.label(tr("Size:"));
                        let big = POSTER[self.settings.paper_a4 as usize];
                        pick(ui, &mut o.poster, &[(false, "Standard"), (true, big)]);
                    });
                    ui.add_space(6.0);
                    ui.checkbox(&mut o.map, if kind == 0 { tr("Map of the regions") } else { tr("Map of the route") });
                    if kind != 0 {
                        ui.checkbox(&mut o.markers, if kind == 1 { tr("Y-STR markers") } else { tr("Mutations") });
                        ui.checkbox(&mut o.line, tr("The line in your tree"));
                        ui.checkbox(&mut o.tree, tr("Second page: the branch tree")).on_hover_text(tr("The main branches from the first father or mother, with every step down to this branch"));
                    }
                    ui.checkbox(&mut o.seal, tr("Seal"));
                    ui.add_space(6.0);
                    ui.label(tr("Prepared by"));
                    ui.add(egui::TextEdit::singleline(&mut o.by).hint_text(tr("Your name, if you like")).desired_width(240.0));
                    ui.add_space(10.0);
                    if ui.button(RichText::new(tr("Save as PDF...")).strong()).clicked() {
                        out = Some(false);
                    }
                    if ui.button(tr("Open to print")).on_hover_text(tr("Opens the PDF in your PDF app, where you can print it")).clicked() {
                        out = Some(true);
                    }
                    ui.label(RichText::new(if o.poster { tr("A poster is for a print shop or a large-format printer. 18 \u{d7} 24 in and A2 fit a standard poster frame.") } else { tr("Print at actual size (100%) on good paper or card. Letter and A4 fit a standard frame.") }).small().weak());
                    if !self.x.cert.error.is_empty() {
                        ui.colored_label(ui.visuals().error_fg_color, &self.x.cert.error);
                    }
                });
            }
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(rr.shrink2(vec2(6.0, 0.0))));
            ui.horizontal(|ui| {
                if o.tree && kind != 0 {
                    let s = &mut self.x.cert;
                    ui.selectable_value(&mut s.page, 0, tr("Certificate"));
                    ui.selectable_value(&mut s.page, 1, tr("Branch tree"));
                }
                if self.x.cert.job.is_some() {
                    ui.spinner();
                }
            });
            egui::ScrollArea::both().id_salt("cert-page").auto_shrink([false, false]).show(ui, |ui| {
                let (w, h) = small_sheet(a4, o.wide);
                let k = (ui.available_width() / w).min((ui.available_height() - 4.0).max(200.0) / h).clamp(0.3, 1.6);
                self.x.cert.scale = (k * ui.ctx().pixels_per_point() * 1000.0) as u32;
                if let Some(t) = &self.x.cert.tex {
                    pdfview::sharp(ui, t, vec2(w, h) * k);
                }
            });
        });
        self.x.cert.open = open;
        if o != self.settings.dnacert {
            self.settings.dnacert = o.clone();
        }
        let (test, branch) = (self.x.cert.test, self.x.cert.branch);
        let page = if o.tree && kind != 0 { self.x.cert.page.min(1) } else { 0 };
        let key: Key = (o.clone(), test, branch, a4, self.x.last_hash ^ self.settings.hide_living as u64, self.x.cert.scale.max(300), page);
        let s = &mut self.x.cert;
        if let Some((job, k)) = s.job.take() {
            match job.try_recv() {
                Ok(Ok(img)) => {
                    s.tex = Some(ctx.load_texture("dna-certificate", img, egui::TextureOptions::LINEAR));
                    s.drawn = Some(k);
                    s.error.clear();
                }
                Ok(Err(e)) => (s.error, s.drawn) = (e, Some(k)),
                Err(TryRecvError::Empty) => s.job = Some((job, k)),
                Err(TryRecvError::Disconnected) => (s.error, s.drawn) = (tr("The certificate could not be drawn.").to_string(), Some(k)),
            }
        }
        if s.job.is_none() && s.drawn.as_ref() != Some(&key) {
            if let Some(c) = self.cert_data(test, branch) {
                let (tx, rx) = channel();
                let (ctx2, o2, scale) = (ctx.clone(), o.clone(), key.5 as f32 / 1000.0);
                std::thread::spawn(move || {
                    let r = cert_pdf(&c, &o2, a4).and_then(|b| pdfview::render_page(&Arc::new(b), page, scale).map(|(_, i)| i));
                    let _ = tx.send(r);
                    ctx2.request_repaint();
                });
                self.x.cert.job = Some((rx, key));
            }
        }
        if self.x.cert.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
        if let Some(print) = out {
            self.save_dna_certificate(&o, a4, print);
        }
    }

    fn save_dna_certificate(&mut self, o: &CertOpts, a4: bool, print: bool) {
        let Some(c) = self.cert_data(self.x.cert.test, self.x.cert.branch) else { return };
        let who = if c.who.is_empty() { String::new() } else { format!(" - {}", c.who) };
        let safe: String = format!("{}{who}.pdf", tr("DNA certificate")).chars().map(|ch| if "/\\:*?\"<>|".contains(ch) || ch.is_control() { ' ' } else { ch }).collect();
        let path = if print {
            let dir = data_dir().join("print");
            let _ = std::fs::create_dir_all(&dir);
            dir.join("gilded-roots-dna-certificate.pdf")
        } else {
            match rfd::FileDialog::new().set_title(tr("Save the certificate")).set_file_name(safe).add_filter("PDF", &["pdf"]).save_file() {
                Some(p) if p.extension().is_some() => p,
                Some(p) => p.with_extension("pdf"),
                None => return,
            }
        };
        match cert_pdf(&c, o, a4).and_then(|b| std::fs::write(&path, b).map_err(|e| io_msg(&e))) {
            Ok(()) => {
                self.status = trf("Saved: {}", &["Saved: ", ""], &[path.display().to_string()]);
                if print {
                    open_path(&path);
                }
            }
            Err(e) => self.x.cert.error = e,
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::dna::{LineTest, Region};

    pub(crate) fn sample(kind: u8) -> Cert {
        let mut t = DnaTest { company: "FamilyTreeDNA".into(), date: "March 2024".into(), kit: "B12345".into(), kind, ..Default::default() };
        match kind {
            1 => {
                t.line = LineTest { haplogroup: "R-L21".into(), level: "Y-111".into(), markers: crate::dnaline::parse_markers("DYS393 13 DYS390 24 DYS19 14 DYS391 11 DYS385 11-14 DYS426 12 DYS388 12 DYS439 12 DYS389I 13 DYS392 13 DYS389II 29 DYS458 17 DYS459 9-10 DYS455 11 DYS454 11 DYS447 25 DYS437 15 DYS448 19 DYS449 29 DYS464 15-15-17-17 DYS460 11 Y-GATA-H4 11 YCAIIa 19 YCAIIb 23 DYS456 16 DYS607 15 DYS576 18 DYS570 17 CDYa 36 CDYb 38 DYS442 12 DYS438 12"), ..Default::default() };
            }
            2 => {
                t.line = LineTest { haplogroup: "H1a1".into(), level: "Full sequence (mtFull)".into(), mutations: "73G 263G 315.1C 477C 750G 1438G 3010A 4769G 8860G 15326G 16162G 16519C".into(), ..Default::default() };
            }
            _ => {
                t.regions = [("Scotland", 34.0), ("England & Northwestern Europe", 28.0), ("Ireland", 16.0), ("Norway", 9.0), ("Germanic Europe", 7.0), ("Sweden & Denmark", 4.0), ("Wales", 2.0)].iter().map(|(n, p)| Region { name: n.to_string(), pct: *p, ..Default::default() }).collect();
            }
        }
        let branch = haplos::find(&t.line.haplogroup, kind == 1).filter(|_| kind != 0);
        Cert { test: t, who: "Doyle Gene McIntosh".into(), line: vec!["Doyle Gene McIntosh (Living)".into(), "Robert McIntosh (1931–2004)".into(), "Walter James McIntosh (1902–1977)".into(), "James McIntosh (1871–1940)".into(), "Alexander McIntosh (1840–1912)".into(), "Donald McIntosh (about 1805–1868)".into()], branch }
    }

    #[test]
    fn the_window_draws() {
        let mut app = App::for_test(Db::default());
        app.db.dna = (0..3u8).map(|k| sample(k).test).collect();
        let ctx = egui::Context::default();
        for test in 0..3 {
            app.open_dna_certificate(test);
            for _ in 0..3 {
                let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1200.0, 800.0))), ..Default::default() };
                let _ = ctx.run(input, |ctx| app.dna_certificate_window(ctx));
            }
        }
        assert!(app.x.cert.open);
    }

    #[test]
    fn a_poster_is_the_same_certificate_made_larger() {
        let c = sample(1);
        for (a4, wide) in [(false, false), (false, true), (true, false), (true, true)] {
            let o = CertOpts { wide, ..Default::default() };
            let small = cert_scene(&c, &o, a4);
            let mut big = cert_scene(&c, &o, a4);
            let (pw, ph) = poster_sheet(a4, wide);
            big.enlarge(pw, ph);
            assert_eq!((big.w, big.h), (pw, ph));
            // the background is spread over the sheet, and all the words stay on it
            assert_eq!(big.items.len(), small.items.len() + 1);
            for it in &big.items {
                if let Item::Text { x, y, size, face, s, .. } = it {
                    let r = x + text_w(*face, *size, s);
                    assert!(*x >= 20.0 && r <= pw - 20.0 && *y > 20.0 && *y < ph - 20.0, "{s:?}");
                }
            }
            let pdf = cert_pdf(&c, &CertOpts { poster: true, ..o }, a4).unwrap();
            let doc = hayro::hayro_syntax::Pdf::new(Arc::new(pdf)).unwrap();
            let (w, h) = doc.pages()[0].render_dimensions();
            assert!((w - pw).abs() < 1.0 && (h - ph).abs() < 1.0, "{w} x {h}");
        }
    }

    #[test]
    fn every_style_and_shape_draws_inside_the_sheet() {
        for kind in 0..3u8 {
            let c = sample(kind);
            for style in 0..STYLES.len() as u8 {
                for wide in [true, false] {
                    for a4 in [false, true] {
                        let o = CertOpts { style, wide, ..Default::default() };
                        let sc = cert_scene(&c, &o, a4);
                        for it in &sc.items {
                            if let Item::Text { x, y, size, face, s, .. } = it {
                                let r = x + text_w(*face, *size, s);
                                assert!(*x >= 20.0 && r <= sc.w - 20.0 && *y > 20.0 && *y < sc.h - 20.0, "kind {kind} style {style} wide {wide}: {s:?} at {x},{y}..{r}");
                            }
                        }
                        assert!(cert_pdf(&c, &o, a4).is_ok());
                        if kind != 0 {
                            let mut c2 = c.clone();
                            if kind == 1 {
                                c2.test.line.haplogroup = "R-BY63399".into();
                                c2.test.line.path = "R-L23 > R-L51 > R-P310 > R-L151 > R-P312 > R-Z290 > R-L21 > R-S552 > R-DF13 > R-L513 > R-S5668 > R-A7 > R-FGC64750 > R-Z17623 > R-S5979 > R-S5982 > R-BY207 > R-Z17816 > R-Z17813 > R-FGC32127 > R-BY63399".into();
                                c2.branch = haplos::branch_for(&c2.test.line.haplogroup, &c2.test.line.path, true);
                            }
                            for c3 in [&c, &c2] {
                                let sc = tree_scene(c3, &o, a4);
                                for it in &sc.items {
                                    if let Item::Text { x, y, size, face, s, .. } = it {
                                        let r = x + text_w(*face, *size, s);
                                        assert!(*x >= 20.0 && r <= sc.w - 20.0 && *y > 20.0 && *y < sc.h - 20.0, "tree: kind {kind} style {style} wide {wide}: {s:?} at {x},{y}..{r}");
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod look_at {
    use super::tests::sample;
    use super::*;

    /// Writes every style to /tmp/certs, to look at: cargo test write_certificates -- --ignored
    #[test]
    #[ignore]
    fn write_certificates() {
        let _ = std::fs::create_dir_all("/tmp/certs");
        for kind in 0..3u8 {
            for style in 0..STYLES.len() as u8 {
                for wide in [true, false] {
                    let o = CertOpts { style, wide, ..Default::default() };
                    let b = cert_pdf(&sample(kind), &o, false).unwrap();
                    std::fs::write(format!("/tmp/certs/k{kind}-s{style}-{}.pdf", if wide { "w" } else { "p" }), b).unwrap();
                }
            }
        }
        for kind in 1..3u8 {
            for wide in [true, false] {
                let mut c = sample(kind);
                if kind == 1 {
                    c.test.line.haplogroup = "R-BY63399".into();
                    c.test.line.path = "R-L23 > R-L51 > R-P310 > R-L151 > R-P312 > R-Z290 > R-L21 > R-S552 > R-DF13 > R-L513 > R-S5668 > R-A7 > R-FGC64750 > R-Z17623 > R-S5979 > R-S5982 > R-BY207 > R-Z17816 > R-Z17813 > R-FGC32127 > R-BY63399".into();
                    c.branch = haplos::branch_for(&c.test.line.haplogroup, &c.test.line.path, true);
                }
                let o = CertOpts { wide, ..Default::default() };
                std::fs::write(format!("/tmp/certs/tree-k{kind}-{}.pdf", if wide { "w" } else { "p" }), cert_pdf(&c, &o, false).unwrap()).unwrap();
            }
        }
        let mut c = sample(1);
        c.test.line.haplogroup = "Q-M3".into();
        c.branch = haplos::find("Q-M3", true);
        std::fs::write("/tmp/certs/q.pdf", cert_pdf(&c, &CertOpts::default(), false).unwrap()).unwrap();
    }

    /// On Doyle's Mac, 22 Dec: "Northern Wales & North West England" came out as "...Englan".
    #[test]
    fn long_region_names_are_never_cut_short() {
        for name in ["Northern Wales & North West England", "Scottish Lowlands & Central Belt", "Southeastern England", "Germanic Europe and the Baltic States, with Scandinavia"] {
            for w in [60.0_f32, 90.0, 120.0, 150.0, 400.0] {
                let (t, size) = region_label(name, w);
                assert!((7.5..=9.0).contains(&size));
                assert!(text_w(Face::Serif, size, &t) <= w + 0.01, "{name} at {w}: {t}");
                assert!(t == name || t.ends_with('…'), "{name} at {w} became {t:?}");
            }
        }
        // the name from the certificate fits whole in the landscape column, just a little smaller
        assert_eq!(region_label("Northern Wales & North West England", 150.0).0, "Northern Wales & North West England");
    }
}
