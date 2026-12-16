//! The numbered pedigree form of the wall chart: one person at the left, every generation in its
//! own column, two lines for each person's parents, and labelled facts under each name. What is
//! not known is left as a line to write on, or the whole form is printed empty.

use super::*;

/// The most generations on one sheet, counting the first person: 512 lines in the last column.
pub(crate) const FORM_MOST: usize = 10;

/// How many generations, counting the first person.
pub(crate) fn form_gens(o: &Opts) -> usize {
    if o.up >= FORM_MOST { 9 } else { (o.up + 1).max(3) }
}

/// A form with a place for everyone doubles with each generation, so past ten (or when no lines are
/// wanted for those not known) only the people in the tree are drawn, as close as they will go.
pub(super) fn packed(o: &Opts) -> bool {
    !o.blank && (o.up >= FORM_MOST || !o.write_in)
}

/// One column of the form.
#[derive(Clone, Copy, Default)]
struct Col {
    /// Left end of the lines the names stand on.
    x: f32,
    /// Where the facts under the names start, and how far words may go.
    facts: f32,
    right: f32,
    /// Half the height each person has to themselves.
    half: f32,
    name: f32,
    fact: f32,
    /// Lines of facts under each name.
    lines: usize,
}

pub(super) fn heading(g: usize) -> String {
    match g {
        0 => String::new(),
        1 => tr("Parents").to_string(),
        2 => tr("Grandparents").to_string(),
        3 => tr("Great-grandparents").to_string(),
        // only English writes 2nd, 3rd, 4th great-grandparents this way
        _ if !matches!(crate::i18n::language().as_str(), "" | "en") => trf("Generation {}", &["Generation ", ""], &[(g + 1).to_string()]),
        _ => trf("{} great-grandparents", &["", " great-grandparents"], &[ordinal(g - 2)]),
    }
}

const LEAD: f32 = 1.24;

/// Work the columns out for a space this large.
fn columns(gens: usize, w: f32, h: f32, short: f32) -> Vec<Col> {
    let last = h / (1 << (gens - 1)) as f32;
    // as large as lets the last column hold two lines under each name, within reason
    let base = (last / (LEAD * 2.6)).clamp(short / 190.0, short / 85.0);
    let mut c: Vec<Col> = (0..gens)
        .map(|g| {
            let room = h / (1 << g) as f32;
            // the first few generations have the most room, and the largest words
            let need = base * (1.35 + 8.0 * 0.74 * LEAD);
            let name = (base * (room / (need * 2.0)).sqrt().clamp(1.0, 1.9)).min(room * 0.74);
            let fact = name * 0.74;
            let lines = [8, 6, 4, 2, 1, 0].into_iter().find(|n| name * 1.35 + *n as f32 * fact * LEAD <= room * 0.97).unwrap_or(0);
            Col { half: room / 2.0, name, fact, lines, ..Default::default() }
        })
        .collect();
    // the first column whose lines come too close above or below for the words to run on past it
    let stop: Vec<usize> = (0..gens)
        .map(|g| {
            let below = c[g].lines as f32 * c[g].fact * LEAD;
            let above = c[g].name * 1.4 + c[g].fact * 1.5;
            (g + 1..gens)
                .find(|&j| {
                    let own = c[j].lines as f32 * c[j].fact * LEAD;
                    c[j].half < below + c[j].name * 1.4 + base * 0.3 || c[j].half < above + own + base * 0.3
                })
                .unwrap_or(gens)
        })
        .collect();
    // columns that may overlap only step in a little; the others share the rest of the sheet
    let step = base * 4.2;
    let mut wide: Vec<f32> = (0..gens).map(|g| if g + 1 < gens && stop[g] > g + 1 { 0.0 } else { 1.0 }).collect();
    for g in 0..gens {
        if c[g].lines < 2 {
            // names only, with the years on the same line
            wide[g] *= 1.0;
        }
    }
    // the first few have all the facts but nothing beside them: make sure there is width to hold them
    for g in 0..gens {
        let from = if stop[g] > g + 1 { g + 1 } else { g };
        if (from..stop[g].min(gens)).all(|j| wide[j] == 0.0) {
            wide[stop[g].min(gens) - 1] = 1.0;
        }
    }
    let shares: f32 = wide.iter().sum();
    let free = (w - step * wide.iter().filter(|v| **v == 0.0).count() as f32).max(w * 0.5);
    let mut x = 0.0;
    for g in 0..gens {
        c[g].x = x;
        x += if wide[g] == 0.0 { step } else { free * wide[g] / shares };
    }
    let gap = base * 0.5;
    for g in 0..gens {
        c[g].right = if stop[g] < gens { c[stop[g]].x - gap } else { w };
        // past the line that joins the parents, when there is one through here
        c[g].facts = if stop[g] > g + 1 && g + 1 < gens { c[g + 1].x + gap } else { c[g].x + gap };
    }
    c
}

/// The labelled lines under a name: label, and what is known.
fn facts(o: &Opts, p: Option<&Person>, married: Option<(&str, &str)>, lines: usize, man: bool) -> Vec<(&'static str, String)> {
    let date = |d: &str| if o.dates && !d.trim().is_empty() { show_date(d) } else { String::new() };
    let place = |s: &str| if o.places { s.trim().to_string() } else { String::new() };
    let both = |a: String, b: String| if a.is_empty() || b.is_empty() { a + &b } else { format!("{a}, {b}") };
    let no = Person::default();
    let p = p.unwrap_or(&no);
    let chr = p.bd.trim().is_empty() && p.bp.trim().is_empty() && !(p.chd.trim().is_empty() && p.chp.trim().is_empty());
    let born = if chr { (tr("Chr."), date(&p.chd), place(&p.chp)) } else { (tr("Born"), date(&p.bd), place(&p.bp)) };
    let died = (tr("Died"), date(&p.dd), place(&p.dp));
    let buried = (tr("Buried"), date(&p.bud), place(&p.bup));
    let wed = (man && o.marriages).then(|| {
        let m = married.unwrap_or(("", ""));
        (tr("Married"), date(m.0), place(m.1))
    });
    let mut all = vec![born];
    all.extend(wed);
    all.push(died);
    all.push(buried);
    let at = tr("Place");
    let mut out = Vec::new();
    match lines {
        0 => {}
        // one line is written by the caller: just the years
        1 => {}
        2 | 3 => {
            for (l, d, pl) in [all[0].clone(), all[all.len() - 2].clone()] {
                out.push((l, both(d, pl)));
            }
        }
        _ => {
            // a date and a place each have a line; when there are not enough, burial goes first
            while all.len() * 2 > lines {
                let drop = if all.len() > 3 { all.len() - 1 } else if man && o.marriages && all.len() == 3 { 1 } else { all.len() - 1 };
                all.remove(drop);
            }
            for (l, d, pl) in all {
                out.push((l, d));
                out.push((at, pl));
            }
        }
    }
    out
}

/// Make words fit: smaller first, then cut with dots.
pub(super) fn fit(face: Face, size: f32, s: &str, w: f32, least: f32) -> (String, f32) {
    let full = text_w(face, size, s);
    if full <= w {
        return (s.to_string(), size);
    }
    let k = w / full;
    if k >= least {
        return (s.to_string(), size * k * 0.999);
    }
    let size = size * least;
    let mut v: Vec<char> = s.chars().collect();
    while !v.is_empty() && text_w(face, size, &format!("{}…", v.iter().collect::<String>().trim_end())) > w {
        v.pop();
    }
    (format!("{}…", v.iter().collect::<String>().trim_end()), size)
}

pub(super) fn form(src: &Source, o: &Opts, look: &Look, ch: &mut Chart, has_sub: bool) {
    let mut gens = form_gens(o);
    let anc = charts::ahnen(&src.db, src.root, gens + 1);
    let who = |n: usize| if o.blank { None } else { anc.get(n).copied().flatten().and_then(|id| Some((id, src.db.people.get(&id)?))) };
    if !o.write_in && !o.blank {
        while gens > 2 && (1 << (gens - 1)..1 << gens).all(|n| who(n).is_none()) {
            gens -= 1;
        }
    }
    let rows = (1usize << (gens - 1)) as f32;
    let (pw, ph) = o.sheet_size().unwrap_or_else(|| {
        // a roll stands upright: as long as the last column needs at the size asked for
        let r = o.across();
        let f = frame(o, r, has_sub);
        let len = rows * o.pt.clamp(4.0, 72.0) / 0.74 + f.top + f.bottom + r / 30.0;
        ch.squeezed = len > pdfout::MAX_SIDE;
        (r, ((len / 36.0).ceil() * 36.0).clamp(r * 0.75, pdfout::MAX_SIDE))
    });
    let short = pw.min(ph);
    let f = frame(o, short, has_sub);
    let (aw, ah) = (pw - f.l - f.r, ph - f.top - f.bottom);
    ch.scene.w = pw;
    ch.scene.h = ph;
    ch.people = (1..1usize << gens).filter_map(who).map(|p| p.0).collect::<HashSet<_>>().len();
    background(o, look, ch, &f, has_sub);

    let z = o.zoom.clamp(0.2, 4.0);
    let head = short / 70.0;
    let (w, h) = (aw * 0.985, ah - head * 3.2);
    let (ox, oy) = (f.l + aw / 2.0 + o.dx * pw - w * z / 2.0, f.top + ah / 2.0 + o.dy * ph - ah * z / 2.0 + head * 2.0 * z);
    let at = |x: f32, y: f32| (ox + x * z, oy + y * z);
    let cols = columns(gens, w, h, short);
    ch.names = cols[gens - 1].name * z;
    ch.tree = [ox, oy - head * 2.0 * z, ox + w * z, oy + h * z];

    let hue = |g: usize, i: usize| match o.colours {
        0 if g == 0 => look.gilt,
        0 if g == 1 => look.hues[i * 2],
        0 => look.hues[i >> (g - 2)],
        1 => look.hues[g % 8],
        _ => look.gilt,
    };
    let rule = (cols[0].name * 0.07 * z).max(0.3);
    let thin = (cols[0].name * 0.035 * z).max(0.2);
    let words = |ch: &mut Chart, x: f32, y: f32, size: f32, face: Face, ink: Rgb, s: String| {
        let (x, y) = at(x, y);
        ch.smallest = ch.smallest.min(size * z);
        ch.scene.text(x, y, size * z, face, ink, s);
    };
    for g in 0..gens {
        let c = cols[g];
        let crowded = g + 1 >= gens || c.facts < cols[g + 1].x;
        let bar = c.fact * LEAD;
        for i in 0..1usize << g {
            let n = (1 << g) + i;
            let p = who(n);
            // without spaces to write in, an unknown person is simply not there
            if p.is_none() && !o.write_in && !o.blank {
                continue;
            }
            let y = c.half * (2 * i + 1) as f32;
            let ink = if o.colours == 2 { look.soft } else { mix(hue(g, i), look.ink, 0.15) };
            // the number and the name, standing on their line
            let num = n.to_string();
            let nsize = c.name * 0.72;
            words(ch, c.x + c.name * 0.3, y - c.name * 0.26, nsize, look.bold(), ink, num.clone());
            let nx = c.x + c.name * 0.65 + text_w(look.bold(), nsize, &num);
            let mut end = nx;
            if let Some((id, p)) = p {
                let name = display_name(p);
                // with no room underneath, the years follow the name
                let (b, d) = (year(&p.bd), year(&p.dd));
                let years = if o.dates && c.lines < 2 && !(b.is_empty() && d.is_empty()) { match (b.is_empty(), d.is_empty()) {
                        (false, true) => format!("{} {b}", tr("b.")),
                        (true, false) => format!("{} {d}", tr("d.")),
                        _ => format!("{b}–{d}"),
                    }
                } else {
                    String::new()
                };
                let ys = c.name * 0.74;
                let yw = if years.is_empty() { 0.0 } else { text_w(look.plain(), ys, &years) + c.name * 0.5 };
                let (name, size) = fit(look.bold(), c.name, &name, c.right - nx - yw, 0.6);
                end = nx + text_w(look.bold(), size, &name);
                words(ch, nx, y - c.name * 0.26, size, look.bold(), look.ink, name);
                if !years.is_empty() {
                    words(ch, end + c.name * 0.5, y - c.name * 0.26, ys, look.plain(), look.soft, years);
                    end += yw;
                }
                let (a, b) = (at(c.x, y - c.name * 1.2), at(end, y));
                ch.boxes.push((id, [a.0, a.1, b.0, b.1]));
                // an arrow where the line goes on past the edge of the chart
                if g + 1 == gens && !o.blank && [2 * n, 2 * n + 1].iter().any(|k| anc.get(*k).copied().flatten().is_some()) {
                    let (ax, ay) = at(w, y - c.name * 0.5);
                    let r = c.name * 0.22 * z;
                    ch.scene.path(vec![Seg::M(ax, ay - r), Seg::L(ax + r * 1.5, ay), Seg::L(ax, ay + r), Seg::Z], Some(ink), None);
                }
            }
            // the line runs to the parents' column
            let to = if crowded { if g + 1 < gens { cols[g + 1].x } else { w } } else { c.right.min(c.facts + (w / gens as f32) * 1.3).max(end) };
            ch.scene.line(at(c.x, y), at(to, y), ink, rule);
            // what is known, or a space to write it
            let man = i % 2 == 0;
            let wed = p.and_then(|(id, _)| src.db.fams_of(id).iter().filter_map(|f| src.db.fams.get(f)).find(|f| f.h == Some(id) && (g == 0 || f.kids.iter().any(|k| who(n / 2).is_some_and(|c| c.0 == *k)))).map(|f| (f.md.clone(), f.mp.clone())));
            let list = facts(o, p.map(|p| p.1), wed.as_ref().map(|m| (m.0.as_str(), m.1.as_str())), c.lines, man);
            let lw = list.iter().map(|l| text_w(look.plain(), c.fact * 0.82, l.0)).fold(0.0, f32::max);
            let mut yy = y + c.name * 0.12;
            for (label, value) in list {
                if value.is_empty() && !o.write_in && !o.blank {
                    continue;
                }
                yy += bar;
                words(ch, c.facts, yy - c.fact * 0.2, c.fact * 0.82, look.plain(), mix(look.soft, look.sheet, 0.25), label.to_string());
                let vx = c.facts + lw + c.fact * 0.5;
                if value.is_empty() {
                    let r = c.right.min(vx + (w / gens as f32) * 1.3);
                    ch.scene.line(at(vx, yy), at(r, yy), mix(look.soft, look.sheet, 0.6), thin);
                } else {
                    let (s, size) = fit(look.plain(), c.fact, &value, c.right - vx, 0.7);
                    words(ch, vx, yy - c.fact * 0.2, size, look.plain(), look.ink, s);
                }
            }
            // the bracket from the father's line to the mother's, open where the child's name stands
            if g + 1 < gens {
                let (k, q) = (cols[g + 1], 2 * i);
                let shown = |j: usize| o.write_in || o.blank || who((1 << (g + 1)) + j).is_some();
                let (fy, my) = (y - k.half, y + k.half);
                let up = if crowded { 0.0 } else { c.name * 1.35 + if i == 0 && g > 0 { c.fact * 1.5 } else { 0.0 } };
                let col = |j: usize| if o.colours == 2 { look.soft } else { mix(hue(g + 1, j), look.ink, 0.15) };
                if shown(q) {
                    ch.scene.line(at(k.x, fy), at(k.x, y - up), col(q), rule);
                }
                if shown(q + 1) {
                    ch.scene.line(at(k.x, y), at(k.x, my), col(q + 1), rule);
                }
            }
        }
        // the name of the generation: over its column, or over its first person when columns overlap
        if g > 0 {
            let t = heading(g);
            if crowded {
                let (s, size) = fit(look.slant(), head * 0.8, &t, c.right.min(if g + 1 < gens { cols[g + 1].x } else { w }) - c.x - head * 0.2, 0.4);
                words(ch, c.x, -head * 0.9, size, look.slant(), look.soft, s);
            } else {
                let (s, size) = fit(look.slant(), c.fact, &t, c.right - c.x, 0.5);
                words(ch, c.x, c.half - c.name * 1.4, size, look.slant(), look.soft, s);
            }
        }
    }
    if o.blank {
        ch.smallest = cols.iter().filter(|c| c.lines > 1).map(|c| c.fact * 0.82 * z).fold(cols[gens - 1].name * z, f32::min);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full(gens: usize) -> Source {
        // GR_LANG=de cargo test form: the same checks in another language
        if let Ok(l) = std::env::var("GR_LANG") {
            crate::i18n::set_language(&l);
        }
        let mut db = Db::default();
        for i in 1..1u32 << gens {
            let place = "Moy and Dalarossie, Inverness-shire, Scotland".to_string();
            db.people.insert(i, Person { name: "Alexander Farquharson MacGillivray".into(), sex: if i % 2 == 0 { "M" } else { "F" }.into(), bd: "28 Sep 1850".into(), bp: place.clone(), dd: "28 Sep 1920".into(), dp: place.clone(), bud: "30 Sep 1920".into(), bup: place, ..Default::default() });
            if i < 1 << (gens - 1) {
                db.fams.insert(i, Family { h: Some(2 * i), w: Some(2 * i + 1), kids: vec![i], md: "12 Jun 1848".into(), mp: "Croy, Inverness-shire, Scotland".into(), ..Default::default() });
            }
        }
        Source::new(db, 1)
    }

    /// Words as rectangles, with the letters' own height.
    fn rects(ch: &Chart) -> Vec<([f32; 4], &str)> {
        ch.scene.items.iter().filter_map(|i| match i {
            Item::Text { x, y, size, face, s, .. } => Some(([*x, y - size * 0.66, x + text_w(*face, *size, s), y + size * 0.16], s.as_str())),
            _ => None,
        }).collect()
    }

    #[test]
    fn no_words_touch_on_any_size_of_form() {
        for (known, blank) in [(11, false), (1, false), (11, true)] {
            let src = full(known);
            for up in 3..FORM_MOST {
                for (size, tall) in [(0, true), (3, true), (3, false), (5, true), (ROLL, false)] {
                    for look in [0, 2] {
                        let o = Opts { kind: FORM, up, size, tall, look, blank, ..Opts::default() };
                        let ch = layout(&src, &o);
                        assert!(!ch.off_paper, "{up} {size} {tall} {:?}", ch.tree);
                        let mut r = rects(&ch);
                        r.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
                        for (i, (a, s)) in r.iter().enumerate() {
                            assert!(a[0] > 0.0 && a[2] < ch.scene.w, "{s} off the side");
                            for (b, t) in r[i + 1..].iter().take_while(|b| b.0[1] < a[3]) {
                                assert!(!(a[0] < b[2] - 0.05 && b[0] < a[2] - 0.05 && a[1] < b[3] - 0.05 && b[1] < a[3] - 0.05), "\"{s}\" and \"{t}\" touch: {} generations, size {size}, tall {tall}, look {look}, blank {blank} {a:?} {b:?}", up + 1);
                            }
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn thirty_generations_in_pedigree_form() {
        // a father's line thirty generations long, each mother with four generations of her own
        let mut db = Db::default();
        let mut next = 1u32;
        let mut new = |db: &mut Db| {
            next += 1;
            db.people.insert(next, Person { name: format!("Alexander Mackintosh {next}"), bd: "12 May 1500".into(), bp: "Moy, Inverness-shire, Scotland".into(), dd: "1560".into(), ..Default::default() });
            next
        };
        db.people.insert(1, Person { name: "Me".into(), ..Default::default() });
        let mut at = 1;
        for _ in 0..30 {
            let (f, m) = (new(&mut db), new(&mut db));
            db.fams.insert(f, Family { h: Some(f), w: Some(m), kids: vec![at], ..Default::default() });
            let mut row = vec![m];
            for _ in 0..3 {
                for k in std::mem::take(&mut row) {
                    let (a, b) = (new(&mut db), new(&mut db));
                    db.fams.insert(a, Family { h: Some(a), w: Some(b), kids: vec![k], ..Default::default() });
                    row.extend([a, b]);
                }
            }
            at = f;
        }
        let all = db.people.len();
        let src = Source::new(db, 1);
        for (size, turn) in [(5, false), (11, true), (ROLL, false)] {
            let o = Opts { kind: FORM, size, turn, pt: 9.0, ..Opts::default() };
            let ch = layout(&src, &o);
            assert!(!ch.off_paper && ch.boxes.len() == all, "{size}");
            let r = rects(&ch);
            assert!(r.iter().any(|r| r.1 == (1u64 << 30).to_string()), "the thirtieth father is numbered");
            for (i, (a, s)) in r.iter().enumerate() {
                for (b, t) in &r[i + 1..] {
                    assert!(!(a[0] < b[2] - 0.05 && b[0] < a[2] - 0.05 && a[1] < b[3] - 0.05 && b[1] < a[3] - 0.05), "\"{s}\" and \"{t}\" touch on {size}");
                }
            }
        }
    }

    #[test]
    fn everyone_is_numbered_and_an_empty_form_names_nobody() {
        let src = full(9);
        let ch = layout(&src, &Opts { kind: FORM, up: 8, size: 5, tall: true, ..Opts::default() });
        assert_eq!(ch.boxes.len(), 511);
        let text: HashSet<&str> = rects(&ch).into_iter().map(|r| r.1).collect();
        assert!((1..512).all(|n| text.contains(n.to_string().as_str())));
        let ch = layout(&src, &Opts { kind: FORM, up: 8, size: 5, tall: true, blank: true, ..Opts::default() });
        assert!(ch.boxes.is_empty() && !rects(&ch).iter().any(|r| r.1.contains("MacGillivray") || r.1.contains("Scotland")));
    }
}
