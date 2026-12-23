//! The fan-shaped wall chart: ancestors in rings round the root person, names bent along the rings.

use super::*;

/// Shorter ways to write a name: without what is in brackets, with initials for the middle names,
/// and without them.
fn shorter(name: &str) -> Vec<String> {
    let plain = name.split_once('(').and_then(|(a, b)| Some(format!("{} {}", a.trim(), b.split_once(')')?.1.trim()))).unwrap_or_else(|| name.to_string());
    let w: Vec<&str> = plain.split_whitespace().collect();
    let mut v = vec![w.join(" ")];
    if let [first, mid @ .., last] = &w[..] {
        if !mid.is_empty() {
            v.push(format!("{first} {} {last}", mid.iter().filter_map(|m| m.chars().next()).map(|c| format!("{c}.")).collect::<Vec<_>>().join(" ")));
            v.push(format!("{first} {last}"));
        }
    }
    v.retain(|x| x != name);
    v
}

pub(super) fn fan(src: &Source, o: &Opts, look: &Look, ch: &mut Chart, has_sub: bool) {
    use std::f32::consts::PI;
    let (pw, ph) = o.sheet_size().unwrap_or_else(|| {
        // on a roll a fan is as wide as the roll allows
        let r = o.across();
        (if o.fan <= 180 { r * 1.8 } else { r }, r)
    });
    let f = frame(o, pw.min(ph), has_sub);
    let (aw, ah) = (pw - f.l - f.r, ph - f.top - f.bottom);
    // who is in each place
    let mut gens = o.up.clamp(1, FAN_MOST);
    let anc = charts::ahnen(&src.db, src.root, gens + 1);
    let at = |g: usize, i: usize| anc.get((1usize << g) + i).copied().flatten();
    while gens > 1 && (0..1 << gens).all(|i| at(gens, i).is_none()) {
        gens -= 1;
    }
    let total = (o.fan as f32).clamp(180.0, 360.0).to_radians();
    let drop = if o.fan <= 180 { 0.0 } else if o.fan >= 360 { 1.0 } else { -(total / 2.0).cos() };
    // rings: those with words along the curve are shallow, those with words outward are deep
    let ring = |g: usize| if g == 0 { 0.95 } else if g <= 3 { 0.8 } else if g <= 6 { 1.3 } else { 1.15 };
    let units: f32 = (0..=gens).map(ring).sum();
    let below = drop.max(ring(0) / units);
    let rad = (aw / 2.0).min(ah / (1.0 + below));
    let z = o.zoom.clamp(0.2, 4.0);
    let mid = (f.l + aw / 2.0 + o.dx * pw, f.top + ah / 2.0 + o.dy * ph);
    let c = (mid.0, mid.1 + rad * z * (1.0 - below) / 2.0);
    let rad = rad * z;
    let u = rad / units;
    ch.scene.w = pw;
    ch.scene.h = ph;
    let mut seen: HashSet<u32> = HashSet::new();
    seen.extend(anc.iter().take(1 << (gens + 1)).flatten());
    ch.people = seen.len();
    background(o, look, ch, &f, has_sub);
    ch.tree = [c.0 - rad, c.1 - rad, c.0 + rad, c.1 + rad * below];
    let lw = (rad / 1400.0).max(0.35);
    let life = |p: &Person| -> String {
        let (b, d) = (year(&p.bd), year(&p.dd));
        match (b.is_empty(), d.is_empty()) {
            (true, true) => String::new(),
            (false, true) => format!("{} {}", tr("b."), b),
            (true, false) => format!("{} {}", tr("d."), d),
            _ => format!("{b}–{d}"),
        }
    };
    let hue_of = |g: usize, i: usize| -> Rgb {
        match o.colours {
            0 if g == 0 => look.gilt,
            0 if g == 1 => look.hues[i * 2],
            0 => look.hues[i >> (g - 2)],
            1 => look.hues[g % 8],
            _ => look.gilt,
        }
    };
    let wr = Writer { src, o, look, w: 0.0, detail: 0 };
    let mut r0 = ring(0) * u;
    for g in 1..=gens {
        let r1 = r0 + ring(g) * u;
        let slots = 1usize << g;
        let a = total / slots as f32;
        let along = g <= 3;
        let pad = u * 0.06;
        type Lines = Vec<(String, Face, f32, Rgb)>;
        // up to five lines following the curve, no larger than `most`
        let curved = |id: u32, p: &Person, most: f32| -> (Lines, f32) {
            let name = display_name(p);
            let room = a * r0.max(u) * 0.95 - 2.0 * pad;
            let mut size = most;
            loop {
                let mut lines: Lines = wrap(look.bold(), size, &name, room).into_iter().map(|l| (l, look.bold(), size, look.ink)).collect();
                let fs = size * 0.72;
                for f in wr.facts(id, None) {
                    lines.extend(wrap(look.plain(), fs, &f, room).into_iter().map(|l| (l, look.plain(), fs, look.soft)));
                }
                let tall: f32 = lines.iter().map(|l| l.2 * 1.2).sum();
                let wide = lines.iter().map(|l| text_w(l.1, l.2, &l.0)).fold(0.0, f32::max);
                if (tall <= (r1 - r0) - 1.6 * pad && wide <= room) || size < u * 0.05 {
                    return (lines, size);
                }
                size *= 0.95;
            }
        };
        // outward, like the spokes of a wheel: the sizes of the lines are parts of the name's
        let deep = r1 - r0 - 2.0 * pad;
        let thick = a * r0 * 0.94;
        let spoke = |p: &Person, name: &str, most: f32| -> (Lines, f32) {
            let l2 = if o.dates { life(p) } else { String::new() };
            let l3 = if o.places { p.bp.split(',').map(str::trim).filter(|s| !s.is_empty()).take(2).collect::<Vec<_>>().join(", ") } else { String::new() };
            let mut lines: Lines = vec![(name.to_string(), look.bold(), 1.0f32, look.ink)];
            for x in [l2, l3] {
                if !x.is_empty() {
                    lines.push((x, look.plain(), 0.76, look.soft));
                }
            }
            // far out there is only room for the name, then for name and years
            while lines.len() > 1 && thick / (lines.iter().map(|l| l.2).sum::<f32>() * 1.18) < u * 0.085 {
                lines.pop();
            }
            let wide = text_w(look.bold(), 1.0, name);
            let mut size = (thick / (lines.iter().map(|l| l.2).sum::<f32>() * 1.18)).min(most);
            if size * wide > deep {
                // two lines for a long name if they come out larger
                let one = deep / wide;
                let mut two = (thick / ((lines.iter().map(|l| l.2).sum::<f32>() + 1.0) * 1.18)).min(most);
                size = one;
                while two > one {
                    let half = wrap(look.bold(), two, name, deep);
                    if half.len() == 2 && half.iter().all(|l| text_w(look.bold(), two, l) <= deep) {
                        size = two;
                        lines.splice(0..1, half.into_iter().map(|l| (l, look.bold(), 1.0, look.ink)));
                        break;
                    }
                    two *= 0.96;
                }
            }
            for l in lines.iter_mut().filter(|l| l.1 == look.plain()) {
                let w = text_w(l.1, size * l.2, &l.0);
                if w > deep {
                    l.2 *= deep / w;
                }
            }
            (lines, size)
        };
        // everyone in a ring is written at about the same size: what suits nearly all of them
        let mut all: Vec<f32> = (0..slots)
            .filter_map(|i| at(g, i).and_then(|id| Some((id, src.db.people.get(&id)?))))
            .map(|(id, p)| if along { curved(id, p, u * 0.185).1 } else { spoke(p, &display_name(p), u * 0.17).1 })
            .collect();
        all.sort_by(f32::total_cmp);
        let usual = all.get(all.len() / 4).copied().unwrap_or(u * 0.1);
        let most = (usual * 1.12).min(u * if along { 0.185 } else { 0.17 });
        for i in 0..slots {
            let (a0, a1) = (-total / 2.0 + a * i as f32, -total / 2.0 + a * (i + 1) as f32);
            let who = at(g, i).and_then(|id| Some((id, src.db.people.get(&id)?)));
            // places nobody is known for stay faint, and are not drawn at all far out
            if who.is_none() && (g > 5 || at(g - 1, i / 2).is_none()) {
                continue;
            }
            let hue = hue_of(g, i);
            let base = look.card.unwrap_or(look.sheet);
            let fill = look.card.map(|_| if who.is_some() { mix(base, hue, if g % 2 == 0 { 0.17 } else { 0.25 }) } else { mix(look.sheet, hue, 0.04) });
            ch.scene.path(wedge(c, r0, r1, a0, a1), fill, Some((if look.card.is_some() { look.sheet } else { mix(hue, look.sheet, 0.2) }, lw * 1.6)));
            let Some((id, p)) = who else { continue };
            let name = display_name(p);
            let t = (a0 + a1) / 2.0;
            if along {
                let rm = (r0 + r1) / 2.0;
                let (lines, size) = curved(id, p, most);
                let tall: f32 = lines.iter().map(|l| l.2 * 1.2).sum();
                // below the middle the words are turned round, so they are never upside down
                let flip = t.abs() > PI * 0.56;
                let mut y = tall / 2.0;
                for (s, face, sz, ink) in &lines {
                    y -= sz * 1.2;
                    let r = if flip { rm - y - sz * 0.95 } else { rm + y + sz * 0.25 };
                    curve(&mut ch.scene, c, r, t, *face, *sz, *ink, s, flip);
                    ch.smallest = ch.smallest.min(*sz);
                }
                ch.names = if g == gens { size } else { ch.names };
            } else {
                let (mut lines, mut size) = spoke(p, &name, most);
                // a long name is shortened rather than written far smaller than its neighbors
                for n in shorter(&name) {
                    if size >= usual * 0.8 {
                        break;
                    }
                    let t = spoke(p, &n, most);
                    if t.1 > size {
                        (lines, size) = t;
                    }
                }
                let tall: f32 = lines.iter().map(|l| l.2 * size * 1.18).sum();
                let left = t < 0.0;
                // the line runs outward (right half) or inward (left half)
                let turn = if left { t + PI / 2.0 } else { t - PI / 2.0 };
                let mut y = -tall / 2.0;
                for (s, face, k, ink) in &lines {
                    let sz = size * k;
                    y += sz * 1.18;
                    let w = text_w(*face, sz, s);
                    let rm = (r0 + r1) / 2.0;
                    let (mx, my) = (c.0 + rm * t.sin(), c.1 - rm * t.cos());
                    let (dx, dy) = (-w / 2.0, y - sz * 0.3);
                    let (sn, cs) = turn.sin_cos();
                    ch.scene.items.push(Item::Text { x: mx + dx * cs - dy * sn, y: my + dx * sn + dy * cs, size: sz, face: *face, ink: *ink, turn, s: s.clone() });
                    ch.smallest = ch.smallest.min(sz);
                }
                if g == gens {
                    ch.names = if ch.names == 0.0 { size } else { ch.names.min(size) };
                }
            }
        }
        r0 = r1;
    }
    // the person in the middle
    let r = ring(0) * u;
    ch.scene.path(round_rect(c.0 - r, c.1 - r, 2.0 * r, 2.0 * r, r), Some(look.card.map(|f| mix(f, look.gilt, 0.2)).unwrap_or(look.sheet)), Some((look.gilt, lw * 3.0)));
    if let Some(p) = src.db.people.get(&src.root) {
        let mut y = c.1;
        let mut size = r * 0.24;
        if o.photos && src.portrait(src.root).is_some() {
            let (w, h) = (r * 0.8, r);
            let k = ch.pics.len();
            ch.pics.push((src.root, w, h));
            ch.scene.items.push(Item::Pic { x: c.0 - w / 2.0, y: c.1 - r * 0.86, w, h, pic: k, round: r * 0.06 });
            y += r * 0.42;
            size = r * 0.17;
        }
        let name = display_name(p);
        let longest = name.split_whitespace().map(|w| text_w(look.bold(), size, w)).fold(0.0, f32::max);
        size *= (r * 1.6 / longest.max(1.0)).min(1.0);
        let v = wrap(look.bold(), size, &name, r * 1.65);
        let l = if o.dates { life(p) } else { String::new() };
        let tall = v.len() as f32 * size * 1.15 + if l.is_empty() { 0.0 } else { size };
        y -= tall / 2.0;
        for s in &v {
            y += size * 1.15;
            ch.scene.centred(c.0, y - size * 0.25, size, look.bold(), look.ink, s);
        }
        if !l.is_empty() {
            ch.scene.centred(c.0, y + size * 0.7, size * 0.8, look.plain(), look.soft, &l);
        }
    }
    if ch.names == 0.0 {
        ch.names = r * 0.2;
        ch.smallest = ch.smallest.min(r * 0.16);
    }
}
