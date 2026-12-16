//! More wall charts: the wheel of descendants, the timeline of lives, and the braided border.

use super::*;
use std::f32::consts::PI;

struct Wedge {
    id: u32,
    mates: Vec<u32>,
    depth: usize,
    kids: Vec<usize>,
    branch: usize,
    size: f32,
    from: f32,
}

/// A wheel of descendants: the first couple in the middle, each generation a ring around it.
pub(super) fn wheel(src: &Source, o: &Opts, look: &Look, ch: &mut Chart, has_sub: bool) {
    let db = &src.db;
    let mut v: Vec<Wedge> = vec![Wedge { id: src.root, mates: Vec::new(), depth: 0, kids: Vec::new(), branch: 0, size: 0.0, from: 0.0 }];
    let mut seen: HashSet<u32> = HashSet::from([src.root]);
    // a generation at a time
    let mut at = 0;
    while at < v.len() {
        let (id, depth, branch) = (v[at].id, v[at].depth, v[at].branch);
        for f in db.fams_of(id).iter().filter_map(|f| db.fams.get(f)) {
            if let Some(m) = [f.h, f.w].into_iter().flatten().find(|p| *p != id && db.people.contains_key(p)) {
                v[at].mates.push(m);
            }
            if depth >= o.down {
                continue;
            }
            for k in f.kids.iter().filter(|k| db.people.contains_key(k)) {
                if v.len() >= MOST {
                    ch.cut = true;
                    break;
                }
                if seen.insert(*k) {
                    let n = v.len();
                    let b = if depth == 0 { v[at].kids.len() } else { branch };
                    v.push(Wedge { id: *k, mates: Vec::new(), depth: depth + 1, kids: Vec::new(), branch: b, size: 0.0, from: 0.0 });
                    v[at].kids.push(n);
                }
            }
        }
        at += 1;
    }
    // how wide each needs to be: someone without children far in has a shorter arc, so needs more of the circle
    for i in (0..v.len()).rev() {
        let kids: f32 = v[i].kids.iter().map(|k| v[*k].size).sum();
        v[i].size = kids.max(1.0 / (v[i].depth as f32 + 0.6));
    }
    let total = 2.0 * PI;
    v[0].from = -PI;
    let unit = total / v[0].size;
    for i in 0..v.len() {
        let mine: f32 = v[i].kids.iter().map(|k| v[*k].size).sum();
        let mut a = v[i].from;
        let stretch = if mine > 0.0 { v[i].size / mine } else { 1.0 };
        for k in v[i].kids.clone() {
            v[k].size *= stretch;
            v[k].from = a;
            a += v[k].size * unit;
        }
    }
    let rings = v.iter().map(|n| n.depth).max().unwrap_or(0);
    let (pw, ph) = o.sheet_size().unwrap_or_else(|| {
        let r = o.roll.clamp(8.0, 100.0) * IN;
        (r, (r * 1.08).min(pdfout::MAX_SIDE))
    });
    let f = frame(o, pw.min(ph), has_sub);
    let (aw, ah) = (pw - f.l - f.r, ph - f.top - f.bottom);
    (ch.scene.w, ch.scene.h) = (pw, ph);
    let everyone: HashSet<u32> = v.iter().flat_map(|n| n.mates.iter().copied().chain([n.id])).collect();
    ch.people = everyone.len();
    background(o, look, ch, &f, has_sub);
    let z = o.zoom.clamp(0.2, 4.0);
    let rad = aw.min(ah) / 2.0 * 0.99 * z;
    let c = (f.l + aw / 2.0 + o.dx * pw, f.top + ah / 2.0 + o.dy * ph);
    ch.tree = [c.0 - rad, c.1 - rad, c.0 + rad, c.1 + rad];
    let u = rad / (rings as f32 + 0.95);
    let lw = (rad / 1500.0).max(0.3);
    let name = |id: u32| db.people.get(&id).map(display_name).unwrap_or_default();
    let mut least = f32::MAX;
    for n in &v[1..] {
        let (r0, r1) = (u * (n.depth as f32 - 0.05), u * (n.depth as f32 + 0.95));
        let (a0, a1) = (n.from, n.from + n.size * unit);
        let hue = match o.colours {
            0 => look.hues[n.branch % 8],
            1 => look.hues[n.depth % 8],
            _ => look.gilt,
        };
        let base = look.card.unwrap_or(look.sheet);
        let fill = look.card.map(|_| mix(base, hue, if n.depth % 2 == 0 { 0.16 } else { 0.25 }));
        // a whole ring for an only child is drawn in two halves, so it stays a ring
        let parts = if a1 - a0 > PI * 1.9 { 2 } else { 1 };
        for p in 0..parts {
            let s = (a1 - a0) / parts as f32;
            ch.scene.path(wedge(c, r0, r1, a0 + s * p as f32, a0 + s * (p + 1) as f32), fill, Some((if look.card.is_some() { look.sheet } else { look.soft }, lw)));
        }
        let Some(p) = db.people.get(&n.id) else { continue };
        let mut lines = vec![(name(n.id), look.bold(), 1.0f32, look.ink)];
        if o.dates && !life(p).is_empty() {
            lines.push((life(p), look.plain(), 0.74, look.soft));
        }
        for m in &n.mates {
            lines.push((format!("{} {}", tr("m."), name(*m)), look.slant(), 0.8, look.soft));
        }
        if o.places && !p.bp.trim().is_empty() {
            lines.push((format!("{} {}", tr("b."), p.bp.split(',').map(str::trim).filter(|s| !s.is_empty()).take(2).collect::<Vec<_>>().join(", ")), look.plain(), 0.7, look.soft));
        }
        let size = in_wedge(ch, c, (r0, r1), (a0, a1), lines, u * 0.15);
        least = least.min(size);
    }
    // the couple in the middle
    let r = u * 0.95;
    ch.scene.path(round_rect(c.0 - r, c.1 - r, 2.0 * r, 2.0 * r, r), Some(look.card.map(|f| mix(f, look.gilt, 0.2)).unwrap_or(look.sheet)), Some((look.gilt, lw * 3.0)));
    let mut lines: Vec<(String, Face, f32, Rgb)> = Vec::new();
    let size = r * 0.2;
    for (i, id) in [src.root].into_iter().chain(v[0].mates.iter().copied().take(3)).enumerate() {
        let k = if i == 0 { 1.0 } else { 0.86 };
        if i > 0 {
            lines.push((tr("and").to_string(), look.slant(), 0.6, look.soft));
        }
        lines.extend(wrap(look.bold(), size * k, &name(id), r * 1.5).into_iter().map(|l| (l, look.bold(), k, look.ink)));
        if let Some(p) = db.people.get(&id).filter(|p| o.dates && !life(p).is_empty()) {
            lines.push((life(p), look.plain(), 0.66, look.soft));
        }
    }
    let tall: f32 = lines.iter().map(|l| l.2 * 1.2).sum();
    let wide = lines.iter().map(|l| text_w(l.1, l.2, &l.0)).fold(1.0, f32::max);
    let size = size.min(r * 1.45 / tall).min(r * 1.5 / wide);
    let mut y = c.1 - tall * size / 2.0;
    for (s, face, k, ink) in &lines {
        y += k * size * 1.2;
        ch.scene.centred(c.0, y - k * size * 0.28, k * size, *face, *ink, s);
        ch.smallest = ch.smallest.min(k * size);
    }
    ch.boxes.push((src.root, [c.0 - r, c.1 - r, c.0 + r, c.1 + r]));
    ch.boxes.extend(v[1..].iter().map(|n| {
        let (a, m) = (n.from + n.size * unit / 2.0, u * (n.depth as f32 + 0.45));
        let (x, y) = (c.0 + m * a.sin(), c.1 - m * a.cos());
        (n.id, [x, y, x, y])
    }));
    ch.names = if least < f32::MAX { least } else { size };
}

/// Words in a section of a ring: along the curve where it is wide, outward like spokes where it is
/// not. The last lines are left out where there is no room for them. Returns the size of the first.
fn in_wedge(ch: &mut Chart, c: (f32, f32), (r0, r1): (f32, f32), (a0, a1): (f32, f32), mut lines: Vec<(String, Face, f32, Rgb)>, most: f32) -> f32 {
    let deep = r1 - r0;
    let t = (a0 + a1) / 2.0;
    let arc = (a1 - a0) * r0;
    let along = arc > deep * 0.95;
    let (wide, tall) = if along { (arc.min(r0 * 2.4) * 0.92, deep * 0.9) } else { (deep * 0.92, arc * 0.92) };
    // the largest size at which these lines fit, the first of them broken in two if that helps
    let best = |lines: &[(String, Face, f32, Rgb)]| -> (f32, Vec<(String, Face, f32, Rgb)>) {
        let fits = |l: &[(String, Face, f32, Rgb)]| {
            let h: f32 = l.iter().map(|l| l.2 * 1.2).sum();
            let w = l.iter().map(|l| text_w(l.1, l.2, &l.0)).fold(0.01, f32::max);
            most.min(tall / h).min(wide / w)
        };
        let one = fits(lines);
        let mut split: Vec<(String, Face, f32, Rgb)> = Vec::new();
        for l in lines {
            let half = wrap(l.1, 1.0, &l.0, text_w(l.1, 1.0, &l.0) * 0.62);
            if half.len() == 2 && text_w(l.1, l.2, &l.0) * one > wide * 0.85 {
                split.extend(half.into_iter().map(|s| (s, l.1, l.2, l.3)));
            } else {
                split.push(l.clone());
            }
        }
        let two = fits(&split);
        if two > one * 1.08 { (two, split) } else { (one, lines.to_vec()) }
    };
    let (mut size, mut laid) = best(&lines);
    while lines.len() > 1 && size < most * 0.6 {
        lines.pop();
        let (s, l) = best(&lines);
        if s > size * 1.1 {
            (size, laid) = (s, l);
        }
    }
    let h: f32 = laid.iter().map(|l| l.2 * size * 1.2).sum();
    let rm = (r0 + r1) / 2.0;
    if along {
        // below the middle the words are turned round, so they are never upside down
        let flip = t.cos() < -0.2;
        let mut y = h / 2.0;
        for (s, face, k, ink) in &laid {
            let sz = size * k;
            y -= sz * 1.2;
            let r = if flip { rm - y - sz * 0.95 } else { rm + y + sz * 0.28 };
            curve(&mut ch.scene, c, r, t, *face, sz, *ink, s, flip);
            ch.smallest = ch.smallest.min(sz);
        }
    } else {
        let turn = if t.sin() < 0.0 { t + PI / 2.0 } else { t - PI / 2.0 };
        let (sn, cs) = turn.sin_cos();
        let (mx, my) = (c.0 + rm * t.sin(), c.1 - rm * t.cos());
        let mut y = -h / 2.0;
        for (s, face, k, ink) in &laid {
            let sz = size * k;
            y += sz * 1.2;
            let (dx, dy) = (-text_w(*face, sz, s) / 2.0, y - sz * 0.3);
            ch.scene.items.push(Item::Text { x: mx + dx * cs - dy * sn, y: my + dx * sn + dy * cs, size: sz, face: *face, ink: *ink, turn, s: s.clone() });
            ch.smallest = ch.smallest.min(sz);
        }
    }
    size
}

/// "1850–1912", "b. 1850" or "d. 1912".
fn life(p: &Person) -> String {
    let (b, d) = (year(&p.bd), year(&p.dd));
    match (b.is_empty(), d.is_empty()) {
        (true, true) => String::new(),
        (false, true) => format!("{} {b}", tr("b.")),
        (true, false) => format!("{} {d}", tr("d.")),
        _ => format!("{b}–{d}"),
    }
}

struct Life {
    id: u32,
    branch: usize,
    from: f32,
    to: f32,
    /// The beginning or the end is a guess.
    guess: (bool, bool),
    /// Still going.
    now: bool,
    words: (String, String),
    row: usize,
}

/// Everyone on the timeline: the people, and which line of the family each belongs to.
fn who(src: &Source, o: &Opts) -> Vec<(u32, usize)> {
    let db = &src.db;
    let mut out = vec![(src.root, 8)];
    let mut seen: HashSet<u32> = HashSet::from([src.root]);
    if o.lives != 1 {
        let mut gen: Vec<(u32, usize)> = vec![(src.root, 0)];
        for g in 0..o.up {
            let mut next = Vec::new();
            for (id, b) in gen {
                let (f, m) = db.parents(id);
                for (i, p) in [f, m].into_iter().enumerate() {
                    if let Some(p) = p.filter(|p| db.people.contains_key(p)) {
                        let b = match g { 0 => i * 2, 1 => b + i, _ => b };
                        if seen.insert(p) {
                            out.push((p, b));
                            next.push((p, b));
                        }
                    }
                }
            }
            gen = next;
        }
    }
    if o.lives != 0 {
        let mut gen: Vec<(u32, usize)> = vec![(src.root, usize::MAX)];
        for _ in 0..=o.down {
            let mut next = Vec::new();
            for (id, b) in gen {
                let mut n = 0;
                for f in db.fams_of(id).iter().filter_map(|f| db.fams.get(f)) {
                    for p in [f.h, f.w].into_iter().flatten() {
                        if db.people.contains_key(&p) && seen.insert(p) {
                            out.push((p, if b == usize::MAX { 8 } else { b }));
                        }
                    }
                    for k in f.kids.iter().filter(|k| db.people.contains_key(k)) {
                        let kb = if b == usize::MAX { (4 * (o.lives == 2) as usize + n) % 8 } else { b };
                        n += 1;
                        if seen.insert(*k) {
                            next.push((*k, kb));
                        }
                    }
                }
            }
            out.extend(next.iter().copied());
            gen = next;
        }
        // the last turn round added the husbands and wives of the last generation, and their children
    }
    out
}

/// Lives as bars on a calendar, with what was happening in the world above them.
pub(super) fn timeline(src: &Source, o: &Opts, look: &Look, ch: &mut Chart, has_sub: bool) {
    let db = &src.db;
    let this = current_year() as f32;
    let yr = |s: &str| parse_date(s).0.map(|y| y as f32);
    let mut v: Vec<Life> = Vec::new();
    for (id, branch) in who(src, o) {
        let Some(p) = db.people.get(&id) else { continue };
        let b = yr(&p.bd).or(yr(&p.chd));
        let d = yr(&p.dd).or(yr(&p.bud));
        let wed = || db.fams_of(id).iter().filter_map(|f| db.fams.get(f)).filter_map(|f| yr(&f.md)).fold(None, |a: Option<f32>, y| Some(a.map_or(y, |a| a.min(y))));
        let kid = || db.children_of(id).iter().filter_map(|k| db.people.get(k)).filter_map(|k| yr(&k.bd)).fold(None, |a: Option<f32>, y| Some(a.map_or(y, |a| a.min(y))));
        let (from, gb) = match b {
            Some(b) => (b, false),
            None => match wed().map(|y| y - 24.0).or(kid().map(|y| y - 27.0)).or(d.map(|y| y - 60.0)) {
                Some(y) => (y, true),
                None => {
                    ch.undated += 1;
                    continue;
                }
            },
        };
        let now = d.is_none() && p.living && this - from < 110.0;
        let (to, gd) = match d {
            Some(d) => (d.max(from + 1.0), false),
            None if now => (this, false),
            None => ((from + 60.0).min(this), true),
        };
        let words = if o.dates { if now || gd { if gb { String::new() } else { format!("{} {}", tr("b."), from) } } else if gb { format!("{} {}", tr("d."), to) } else { format!("{from}–{to}") } } else { String::new() };
        let place = if o.places { p.bp.split(',').map(str::trim).filter(|s| !s.is_empty()).take(2).collect::<Vec<_>>().join(", ") } else { String::new() };
        let facts = [words, place].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
        v.push(Life { id, branch, from, to, guess: (gb, gd), now, words: (display_name(p), facts), row: 0 });
    }
    v.sort_by(|a, b| a.from.total_cmp(&b.from).then(a.id.cmp(&b.id)));
    let lo = (v.iter().map(|l| l.from).fold(this - 20.0, f32::min) / 10.0).floor() * 10.0;
    let hi = (v.iter().map(|l| l.to).fold(lo + 40.0, f32::max) / 10.0).ceil() * 10.0;

    let roll = o.sheet_size().is_none();
    let (pw, ph) = o.sheet_size().unwrap_or_else(|| {
        let r = o.roll.clamp(8.0, 100.0) * IN;
        // about an inch to four years, and never less than twice as long as it is high
        (((hi - lo) / 4.0 * IN * (o.pt / 12.0).clamp(0.5, 2.0)).clamp(r * 2.0, pdfout::MAX_SIDE), r)
    });
    let short = pw.min(ph);
    let f = frame(o, short, has_sub);
    let (aw, ah) = (pw - f.l - f.r, ph - f.top - f.bottom);
    (ch.scene.w, ch.scene.h) = (pw, ph);
    ch.people = v.len();
    background(o, look, ch, &f, has_sub);

    let axis = short / 75.0;
    // what was happening, for the places these people lived
    let mut news: Vec<(i32, i32, String)> = Vec::new();
    if o.events {
        let mut regions: HashSet<&str> = HashSet::from(["World"]);
        for l in &v {
            regions.extend(journal::regions_of(&db.people[&l.id]));
        }
        news = journal::HISTORY.iter().filter(|h| regions.contains(h.3) && h.1 as f32 >= lo && (h.0 as f32) < hi).map(|h| (h.0, h.1, tr_dyn(h.2).to_string())).collect();
        news.extend(db.history.iter().filter(|h| h.1 as f32 >= lo && (h.0 as f32) < hi).map(|h| (h.0, h.1, h.2.clone())));
        news.sort();
    }
    let ns = axis * 0.72;
    let inset = axis * 1.3;
    let x_of = |y: f32| inset + (y - lo) / (hi - lo) * (aw - 2.0 * inset);
    let mut lanes: Vec<f32> = Vec::new();
    let mut placed: Vec<(f32, f32, usize, String)> = Vec::new();
    for (a, b, t) in news {
        let label = if t.starts_with(&a.to_string()) { t } else if a == b { format!("{a} {t}") } else { format!("{a}–{b} {t}") };
        let w = text_w(look.plain(), ns, &label) + ns * 1.2;
        let x = x_of((a as f32).max(lo));
        // near the right-hand side the words go to the left of their mark
        let at = if x + w > aw { aw - w } else { x };
        let lane = lanes.iter().position(|e| *e <= at).unwrap_or(lanes.len());
        if lane >= 7 {
            continue;
        }
        if lane == lanes.len() {
            lanes.push(0.0);
        }
        lanes[lane] = at + w;
        placed.push((x, at, lane, label));
    }
    let band = if lanes.is_empty() { 0.0 } else { lanes.len() as f32 * ns * 1.4 + ns * 0.6 };
    let top = band + axis * 1.9;
    let room = ah - top - axis * 1.9;

    // the bars: as many to a row as fit end to end; the words decide how much room each needs,
    // and the number of rows decides how large the words can be
    let mut size = if roll { o.pt.clamp(4.0, 72.0) } else { short / 60.0 };
    let wide = |l: &Life, s: f32| text_w(look.bold(), s, &l.words.0) + if l.words.1.is_empty() { 0.0 } else { text_w(look.plain(), s * 0.78, &l.words.1) + s * 0.5 } + s * 0.9;
    let mut rows = 1;
    let mut step = 1.0;
    for turn in 0..60 {
        let mut ends: Vec<f32> = Vec::new();
        for l in v.iter_mut() {
            let (x0, x1) = (x_of(l.from), x_of(l.to));
            let w = wide(l, size);
            // words that run past the bar go on to its right, or before it at the edge of the sheet
            let (a, b) = if w <= x1 - x0 || x0 + w <= aw { (x0, x1.max(x0 + w)) } else { (x1 - w, x1) };
            let r = ends.iter().position(|e| *e + size * 0.8 <= a).unwrap_or(ends.len());
            if r == ends.len() {
                ends.push(0.0);
            }
            ends[r] = b;
            l.row = r;
        }
        rows = ends.len().max(1);
        step = room / rows as f32;
        if step >= size * 1.5 || size < 0.6 || turn == 59 {
            break;
        }
        if roll {
            ch.squeezed = true;
        }
        size = (size * 0.93).min(size * (step / (size * 1.5)).max(0.75));
    }
    let step = step.min(size * 2.6);
    let z = o.zoom.clamp(0.2, 4.0);
    let full = top + step * rows as f32 + axis * 1.9;
    let (ox, oy) = (f.l + aw / 2.0 + o.dx * pw - aw * z / 2.0, f.top + ah / 2.0 + o.dy * ph - full * z / 2.0);
    let at = |x: f32, y: f32| (ox + x * z, oy + y * z);
    ch.tree = [ox, oy, ox + aw * z, oy + full * z];
    ch.names = size * z;
    let floor = top + step * rows as f32;
    // the calendar
    let faint = mix(look.sheet, look.soft, 0.16);
    let every = [10.0f32, 20.0, 50.0, 100.0].into_iter().find(|e| x_of(lo + e) > text_w(look.plain(), axis, "18888")).unwrap_or(100.0);
    let mut y = lo;
    while y <= hi + 0.1 {
        let x = x_of(y);
        let century = y % 100.0 == 0.0;
        ch.scene.line(at(x, top), at(x, floor), if century { mix(look.sheet, look.soft, 0.45) } else { faint }, (if century { 0.09 } else { 0.06 }) * axis * z);
        if (y - lo) % every == 0.0 || century {
            let s = format!("{y}");
            let w = text_w(look.bold(), axis, &s);
            let tx = (x - w / 2.0).clamp(0.0, aw - w);
            for yy in [top - axis * 0.55, floor + axis * 1.25] {
                let (px, py) = at(tx, yy);
                ch.scene.text(px, py, axis * z, if century { look.bold() } else { look.plain() }, look.ink, s.clone());
            }
        }
        y += 10.0;
    }
    ch.scene.line(at(0.0, top), at(aw, top), look.gilt, axis * 0.1 * z);
    ch.scene.line(at(0.0, floor), at(aw, floor), look.gilt, axis * 0.1 * z);
    // every line first, so none runs through the words
    for (x, _, lane, _) in &placed {
        let yy = ns * 1.3 + *lane as f32 * ns * 1.4;
        ch.scene.items.push(Item::Path { d: vec![Seg::M(at(*x, yy + ns * 0.25).0, at(*x, yy + ns * 0.25).1), Seg::L(at(*x, floor).0, at(*x, floor).1)], fill: None, line: Some((mix(look.sheet, look.gilt, 0.5), ns * 0.05 * z)), dash: true });
    }
    for (_, tx, lane, label) in &placed {
        let yy = ns * 1.3 + *lane as f32 * ns * 1.4;
        let (px, py) = at(*tx + ns * 0.3, yy);
        // clear a space behind the words, so no line from above runs through them
        let w = text_w(look.plain(), ns, label);
        let (bx, by) = at(*tx + ns * 0.1, yy - ns * 0.85);
        ch.scene.path(round_rect(bx, by, (w + ns * 0.4) * z, ns * 1.15 * z, 0.0), Some(if o.sheet { look.sheet } else { [255, 255, 255] }), None);
        ch.scene.text(px, py, ns * z, look.plain(), look.soft, label.clone());
        ch.smallest = ch.smallest.min(ns * z);
    }
    for l in &v {
        let hue = match o.colours {
            _ if l.branch == 8 => look.gilt,
            2 => look.gilt,
            _ => look.hues[l.branch % 8],
        };
        let (x0, x1) = (x_of(l.from), x_of(l.to));
        let yy = top + step * (l.row as f32 + 0.5);
        let h = size * 1.28;
        let base = look.card.unwrap_or(look.sheet);
        let fill = if l.id == src.root { mix(base, look.gilt, 0.45) } else { mix(base, hue, 0.3) };
        let ((ax, ay), (bx, _)) = (at(x0, yy - h / 2.0), at(x1, 0.0));
        ch.scene.items.push(Item::Path { d: round_rect(ax, ay, bx - ax, h * z, h * 0.22 * z), fill: Some(if l.guess.0 || l.guess.1 { mix(fill, look.sheet, 0.45) } else { fill }), line: Some((mix(hue, look.sheet, 0.15), size * 0.05 * z)), dash: l.guess.0 || l.guess.1 });
        if l.now {
            // an arrow: the story goes on
            let r = h * 0.3 * z;
            let (tx, ty) = at(x1, yy);
            ch.scene.path(vec![Seg::M(tx, ty - r), Seg::L(tx + r, ty), Seg::L(tx, ty + r), Seg::Z], Some(mix(hue, look.sheet, 0.15)), None);
        }
        let w = wide(l, size);
        let tx = if w <= x1 - x0 || x0 + w <= aw { x0 } else { x1 - w } + size * 0.45;
        let (px, py) = at(tx, yy + size * 0.3);
        ch.scene.text(px, py, size * z, look.bold(), look.ink, l.words.0.clone());
        ch.smallest = ch.smallest.min(size * z);
        if !l.words.1.is_empty() {
            let (px, py) = at(tx + text_w(look.bold(), size, &l.words.0) + size * 0.5, yy + size * 0.3);
            ch.scene.text(px, py, size * 0.78 * z, look.plain(), mix(look.ink, look.soft, 0.5), l.words.1.clone());
            ch.smallest = ch.smallest.min(size * 0.78 * z);
        }
        let (a, b) = (at(tx, yy - h / 2.0), at(tx + w - size * 0.9, yy + h / 2.0));
        let spot = (l.id, [a.0, a.1, b.0, b.1]);
        if l.id == src.root { ch.boxes.insert(0, spot) } else { ch.boxes.push(spot) }
    }
}

/// A border of three strands plaited over and under, in the manner of old illuminated pages.
/// `m`: from the edge of the paper. `b`: how wide the plait is.
pub(super) fn braid(sc: &mut Scene, look: &Look, sheet: Rgb, m: f32, b: f32) {
    let (w, h) = (sc.w, sc.h);
    let hues = [look.gilt, mix(look.hues[0], look.gilt, 0.2), mix(look.hues[2], look.gilt, 0.15)];
    let thin = b * 0.05;
    for d in [0.0, b] {
        sc.path(round_rect(m + d, m + d, w - 2.0 * (m + d), h - 2.0 * (m + d), 0.0), None, Some((look.gilt, thin * 1.4)));
    }
    let strand = b * 0.15;
    let (x0, y0, x1, y1) = (m + b / 2.0, m + b / 2.0, w - m - b / 2.0, h - m - b / 2.0);
    // a block at each corner, and a plait along each side between them
    let sides = [((x0, y0), (x1, y0)), ((x1, y0), (x1, y1)), ((x1, y1), (x0, y1)), ((x0, y1), (x0, y0))];
    for (a, e) in sides {
        let len = (e.0 - a.0).hypot(e.1 - a.1);
        let (dx, dy) = ((e.0 - a.0) / len, (e.1 - a.1) / len);
        let (s0, run) = (b * 0.62, len - b * 1.24);
        let turns = (run / (b * 1.9)).round().max(1.0);
        let wave = run / turns;
        let at = |s: f32, k: f32| {
            let t = 2.0 * PI * (s / wave + k / 3.0);
            let y = t.sin() * b * 0.29;
            let d = s0 + s;
            (a.0 + dx * d - dy * y, a.1 + dy * d + dx * y)
        };
        // a strand is on top while sin(2t) is positive: draw the parts below, then those above
        let mut parts: Vec<(bool, usize, f32, f32)> = Vec::new();
        for k in 0..3 {
            let first = (4.0 * (k as f32) / 3.0).ceil() as i32;
            let mut s = 0.0;
            let mut q = first;
            while s < run - 0.01 {
                // the next quarter turn, where this strand changes from over to under
                let e = ((q as f32 / 4.0 - k as f32 / 3.0) * wave).min(run);
                if e > s + 0.001 {
                    parts.push((((q - 1).rem_euclid(2)) == 0, k, s, e));
                    s = e;
                }
                q += 1;
            }
        }
        let curve = |p: f32, q: f32, k: usize| {
            let n = 6;
            let mut d = vec![];
            for i in 0..=n {
                let (x, y) = at(p + (q - p) * i as f32 / n as f32, k as f32);
                d.push(if i == 0 { Seg::M(x, y) } else { Seg::L(x, y) });
            }
            d
        };
        for (_, k, p, q) in parts.iter().filter(|p| !p.0) {
            sc.path(curve(*p, *q, *k), None, Some((hues[*k], strand)));
        }
        for (_, k, p, q) in parts.iter().filter(|p| p.0) {
            let in_ = (q - p) * 0.3;
            if q - p > wave * 0.12 {
                sc.path(curve(p + in_, q - in_, *k), None, Some((sheet, strand * 1.75)));
            }
            sc.path(curve(*p, *q, *k), None, Some((hues[*k], strand)));
        }
    }
    for (x, y) in [(x0, y0), (x1, y0), (x1, y1), (x0, y1)] {
        let r = b / 2.0;
        sc.path(round_rect(x - r, y - r, b, b, 0.0), Some(mix(sheet, look.gilt, 0.18)), Some((look.gilt, thin * 1.4)));
        // four petals and a stone
        for (px, py) in [(0.0, -1.0), (1.0, 0.0), (0.0, 1.0), (-1.0, 0.0)] {
            let (tx, ty) = (x + px * r * 0.8, y + py * r * 0.8);
            let (sx, sy) = (-py * r * 0.42, px * r * 0.42);
            let (mx, my) = (x + px * r * 0.42, y + py * r * 0.42);
            sc.path(vec![Seg::M(x, y), Seg::C(mx + sx, my + sy, mx + sx, my + sy, tx, ty), Seg::C(mx - sx, my - sy, mx - sx, my - sy, x, y), Seg::Z], Some(hues[1]), Some((look.gilt, thin)));
        }
        diamond(sc, x, y, r * 0.24, look.gilt);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn big() -> Source {
        let db = gedcom::parse_ged(&bigtree::big_gedcom(2000));
        let root = *db.people.keys().max_by_key(|i| db.children_of(**i).iter().map(|k| 1 + db.children_of(*k).len()).sum::<usize>()).unwrap();
        Source::new(db, root)
    }

    #[test]
    fn the_wheel_has_every_descendant_and_fills_the_circle() {
        let src = big();
        let ch = layout(&src, &Opts { kind: WHEEL, size: 9, ..Opts::default() });
        let mut want: HashSet<u32> = HashSet::new();
        let mut todo = vec![src.root];
        while let Some(p) = todo.pop() {
            if want.insert(p) {
                todo.extend(src.db.children_of(p));
            }
        }
        assert_eq!(want, ch.boxes.iter().map(|b| b.0).collect());
        assert!(!ch.off_paper);
    }

    #[test]
    fn lives_on_the_timeline_never_overlap() {
        let src = big();
        for lives in 0..3 {
            for size in [3, 13, ROLL] {
                let ch = layout(&src, &Opts { kind: TIMELINE, lives, size, ..Opts::default() });
                assert!(!ch.off_paper && !ch.boxes.is_empty(), "{lives} {size} {:?}", ch.tree);
                for (i, (a, r)) in ch.boxes.iter().enumerate() {
                    for (b, q) in &ch.boxes[i + 1..] {
                        assert!(!(r[0] < q[2] - 0.1 && q[0] < r[2] - 0.1 && r[1] < q[3] - 0.1 && q[1] < r[3] - 0.1), "{a} and {b} overlap: {lives} {size}");
                    }
                }
            }
        }
    }

    #[test]
    fn someone_with_no_dates_is_counted_not_guessed() {
        let mut db = Db::default();
        db.people.insert(1, Person { name: "Ann".into(), bd: "1850".into(), dd: "1900".into(), ..Default::default() });
        db.people.insert(2, Person { name: "Bob".into(), ..Default::default() });
        db.fams.insert(1, Family { h: Some(2), w: None, kids: vec![1], ..Default::default() });
        let ch = layout(&Source::new(db.clone(), 1), &Opts { kind: TIMELINE, ..Opts::default() });
        // a father is placed by his daughter's birth
        assert_eq!((ch.people, ch.undated), (2, 0));
        db.people.get_mut(&1).unwrap().bd.clear();
        db.people.get_mut(&1).unwrap().dd.clear();
        let ch = layout(&Source::new(db, 1), &Opts { kind: TIMELINE, ..Opts::default() });
        assert_eq!((ch.people, ch.undated), (0, 2));
    }
}
