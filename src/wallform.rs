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
    o.one_sheet && !o.blank && (o.up >= FORM_MOST || !o.write_in)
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
    /// Lines of facts under each name, and the height of the boxes for ordinances, in lines.
    lines: usize,
    extra: f32,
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
/// With `split`, the fathers and the mothers of the last generation have a column each, as on
/// printed charts, so their names can be nearly twice the size.
fn columns(gens: usize, w: f32, h: f32, short: f32, split: bool, lds: bool) -> Vec<Col> {
    let boxes = |n: usize| if lds && n >= 2 { 1.5 } else { 0.0 };
    let last = h / (1 << (gens - 1)) as f32 * if split { 1.6 } else { 1.0 };
    // as large as lets the last column hold two lines under each name, within reason
    let base = (last / (LEAD * 2.6)).clamp(short / 190.0, short / 85.0);
    let mut c: Vec<Col> = (0..gens)
        .map(|g| {
            let room = h / (1 << g) as f32;
            // the first few generations have the most room, and the largest words
            let need = base * (1.35 + 8.0 * 0.74 * LEAD);
            let name = (base * (room / (need * 2.0)).sqrt().clamp(1.0, 1.9)).min(room * if split && g + 1 == gens { 1.2 } else { 0.74 });
            let fact = name * 0.74;
            let lines = [8, 6, 4, 2, 1, 0].into_iter().find(|n| *n == 0 || !(split && g + 1 == gens) && name * 1.35 + (*n as f32 + boxes(*n)) * fact * LEAD <= room * 0.97).unwrap_or(0);
            Col { half: room / 2.0, name, fact, lines, extra: boxes(lines), ..Default::default() }
        })
        .collect();
    // the first column whose lines come too close above or below for the words to run on past it
    let stop: Vec<usize> = (0..gens)
        .map(|g| {
            let below = (c[g].lines as f32 + c[g].extra) * c[g].fact * LEAD;
            let above = c[g].name * 1.4 + c[g].fact * 1.5;
            (g + 1..gens)
                .find(|&j| {
                    let own = (c[j].lines as f32 + c[j].extra) * c[j].fact * LEAD;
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
    if split {
        wide[gens - 1] = 2.0;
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
    ch.tree = [ox, oy - head * 2.0 * z, ox + w * z, oy + h * z];
    let part = Part { gens, base: 0, split: false, hue: None, child: None, arrows: true, next: &HashMap::new() };
    draw(src, o, look, ch, &part, &anc, Spot { ox, oy, z, w, h, head, short });
}

/// One chart of the form, which may be one of several.
struct Part<'a> {
    gens: usize,
    /// How far back the first person is from the first person of all.
    base: usize,
    split: bool,
    /// The colour of the branch, when the whole chart is in one.
    hue: Option<usize>,
    /// The first person's child, who is on another chart: for the right marriage.
    child: Option<u32>,
    /// An arrow where the line goes on but is not followed.
    arrows: bool,
    /// The chart where each person's own line goes on.
    next: &'a HashMap<u32, usize>,
}

/// Where a chart goes on the sheet: its corner, how much it is enlarged, its size, how tall the
/// headings are, and the shorter side of the sheet.
struct Spot {
    ox: f32,
    oy: f32,
    z: f32,
    w: f32,
    h: f32,
    head: f32,
    short: f32,
}

fn draw(src: &Source, o: &Opts, look: &Look, ch: &mut Chart, part: &Part, anc: &[Option<u32>], spot: Spot) {
    let Spot { ox, oy, z, w, h, head, short } = spot;
    let gens = part.gens;
    let lds = o.lds && src.lds;
    let who = |n: usize| if o.blank { None } else { anc.get(n).copied().flatten().and_then(|id| Some((id, src.db.people.get(&id)?))) };
    let at = |x: f32, y: f32| (ox + x * z, oy + y * z);
    let cols = columns(gens, w, h, short, part.split, lds);
    let small = cols[gens - 1].name * z;
    ch.names = if ch.names > 0.0 { ch.names.min(small) } else { small };
    // the mothers of the last generation, when they have a column of their own
    let half = (cols[gens - 1].x + w) / 2.0;

    let hue = |g: usize, i: usize| match o.colours {
        0 if part.hue.is_some() => look.hues[part.hue.unwrap_or(0) % 8],
        0 if g == 0 => look.gilt,
        0 if g == 1 => look.hues[i * 2],
        0 => look.hues[i >> (g - 2)],
        1 => look.hues[(g + part.base) % 8],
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
            let mut c = c;
            let parted = part.split && g + 1 == gens;
            if parted {
                if i % 2 == 0 { c.right = half - c.name * 0.5 } else { c.x = half }
            }
            let n = (1 << g) + i;
            let p = who(n);
            // without spaces to write in, an unknown person is simply not there
            if p.is_none() && !o.write_in && !o.blank {
                continue;
            }
            let y = c.half * (2 * i + 1) as f32;
            let ink = if o.colours == 2 { look.soft } else { mix(hue(g, i), look.ink, 0.15) };
            // where this line goes on
            let goes = p.filter(|_| g + 1 == gens).and_then(|(id, _)| part.next.get(&id)).map(|k| format!("→ {k}"));
            if let Some(t) = &goes {
                let size = c.name * 0.8;
                let tw = text_w(Face::SansBold, size, t);
                words(ch, c.right - tw, y - c.name * 0.26, size, Face::SansBold, ink, t.clone());
                c.right -= tw + c.name * 0.4;
            }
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
                // and after them the letters of the ordinances that are done
                let years = if lds && c.lines < 2 {
                    let d = record::done(&src.db, id);
                    let l: Vec<&str> = record::ORDS.iter().zip(d).filter(|x| x.1).map(|x| x.0 .0).collect();
                    format!("{years}  {}", l.join(" ")).trim().to_string()
                } else {
                    years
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
                if part.arrows && g + 1 == gens && !o.blank && [2 * n, 2 * n + 1].iter().any(|k| anc.get(*k).copied().flatten().is_some()) {
                    let (ax, ay) = at(w, y - c.name * 0.5);
                    let r = c.name * 0.22 * z;
                    ch.scene.path(vec![Seg::M(ax, ay - r), Seg::L(ax + r * 1.5, ay), Seg::L(ax, ay + r), Seg::Z], Some(ink), None);
                }
            }
            // the line runs to the parents' column
            let to = if crowded { if g + 1 < gens { cols[g + 1].x } else if parted && i % 2 == 0 { half - c.name * 0.5 } else { w } } else { c.right.min(c.facts + (w / gens as f32) * 1.3).max(end) };
            ch.scene.line(at(c.x, y), at(to, y), ink, rule);
            if parted && i % 2 == 1 {
                // from the bracket, between the names of two fathers, to the mothers' column
                ch.scene.line(at(cols[g].x, y), at(half, y), mix(ink, look.sheet, 0.45), thin);
            }
            // what is known, or a space to write it
            let man = i % 2 == 0;
            let wed = p.and_then(|(id, _)| src.db.fams_of(id).iter().filter_map(|f| src.db.fams.get(f)).find(|f| f.h == Some(id) && (if g == 0 { part.child.map_or(true, |c| f.kids.contains(&c)) } else { f.kids.iter().any(|k| who(n / 2).is_some_and(|c| c.0 == *k)) })).map(|f| (f.md.clone(), f.mp.clone())));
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
            if c.extra > 0.0 && (p.is_some() || o.write_in || o.blank) {
                let size = (c.fact * 1.05).min((c.right - c.facts) / record::boxes_w(1.0));
                let d = p.map_or([false; 6], |(id, _)| record::done(&src.db, id));
                ch.smallest = ch.smallest.min(size * 0.78 * z);
                record::boxes(&mut ch.scene, at(c.facts, yy + bar * 0.32), size * z, d, look.ink, mix(look.soft, look.sheet, 0.25), look.sheet);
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
            let t = heading(g + part.base);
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

/// One person's ancestors, as many generations as a sheet holds, and where the chart came from.
struct Block {
    root: u32,
    base: usize,
    gens: usize,
    child: Option<u32>,
    /// The chart it goes on from, and the number there.
    from: (usize, usize),
    hue: Option<usize>,
}

/// The fewest generations a chart that goes on has places for.
const LEAST: usize = 5;
/// More charts than this and something is wrong with the tree.
const CHARTS: usize = 3000;

fn blocks(src: &Source, o: &Opts, per: usize, cut: &mut bool) -> (Vec<Block>, HashMap<u32, usize>) {
    let all = if o.up >= ALL { usize::MAX } else { (o.up + 1).max(3) };
    let mut v = vec![Block { root: src.root, base: 0, gens: per.min(all), child: None, from: (0, 0), hue: None }];
    let mut next: HashMap<u32, usize> = HashMap::new();
    if o.blank {
        return (v, next);
    }
    let mut at = 0;
    while at < v.len() {
        let (root, base, gens) = (v[at].root, v[at].base, v[at].gens);
        let anc = charts::ahnen(&src.db, root, gens);
        let who = |n: usize| anc.get(n).copied().flatten().filter(|i| src.db.people.contains_key(i));
        let deep = (1..=gens).rev().find(|g| (1usize << (g - 1)..1 << g).any(|n| who(n).is_some())).unwrap_or(1);
        for n in 1usize << (gens - 1)..1 << gens {
            let Some(id) = who(n) else { continue };
            let (f, m) = src.db.parents(id);
            if (f.is_none() && m.is_none()) || base + gens >= all || next.contains_key(&id) {
                continue;
            }
            if v.len() >= CHARTS {
                *cut = true;
                break;
            }
            next.insert(id, v.len());
            let hue = v[at].hue.or(if gens > 2 { Some((n - (1 << (gens - 1))) >> (gens - 3)) } else { None });
            v.push(Block { root: id, base: base + gens - 1, gens: per.min(all - (base + gens - 1)), child: who(n / 2), from: (at, n), hue });
        }
        // a short line does not need a whole sheet
        if at > 0 || !o.write_in {
            v[at].gens = gens.min(deep.max(LEAST));
        }
        at += 1;
    }
    (v, next)
}

/// The traditional pedigree chart: a place for everyone, each couple evenly about their child, and
/// lines that go further back than a sheet holds going on in charts of their own, on more sheets.
pub(super) fn book(src: &Source, o: &Opts, look: &Look, ch: &mut Chart, has_sub: bool) {
    let per = (o.per as usize).clamp(LEAST, FORM_MOST);
    let (mut v, mut next) = blocks(src, o, per, &mut ch.cut);
    // the sheets: the longest lines first. Each shorter by a generation needs half the height, so
    // they always fill a sheet exactly
    // (but the shortest lines get the height of one generation more, as their headings take some)
    let units = |b: &Block| 1usize << b.gens.clamp((LEAST + 1).min(per), per) - LEAST;
    let full = 1usize << (per - LEAST);
    let mut order: Vec<usize> = (1..v.len()).collect();
    order.sort_by_key(|i| (usize::MAX - units(&v[*i]), v[*i].base, *i));
    order.insert(0, 0);
    let mut number = vec![0; v.len()];
    for (k, i) in order.iter().enumerate() {
        number[*i] = k + 1;
    }
    let mut sheets: Vec<Vec<(usize, usize)>> = vec![vec![(0, 0)]];
    let mut used = full;
    for i in &order[1..] {
        let u = units(&v[*i]);
        if used + u > full {
            sheets.push(Vec::new());
            used = 0;
        }
        sheets.last_mut().expect("just made").push((*i, used));
        used += u;
    }
    for b in &mut v {
        b.from.0 = number[b.from.0];
    }
    for k in next.values_mut() {
        *k = number[*k];
    }
    let (pw, ph) = o.sheet_size().unwrap_or_else(|| {
        // a roll stands upright: as long as the last column needs at the size asked for
        let r = o.roll.clamp(8.0, 100.0) * IN;
        let f = frame(o, r, true);
        let len = (1usize << (per - 1)) as f32 * o.pt.clamp(4.0, 72.0) / 1.2 + f.top + f.bottom + r / 20.0;
        ch.squeezed = len > pdfout::MAX_SIDE;
        (r, ((len / 36.0).ceil() * 36.0).clamp(r * 0.75, pdfout::MAX_SIDE))
    });
    let short = pw.min(ph);
    let z = o.zoom.clamp(0.2, 4.0);
    let mut everyone: HashSet<u32> = HashSet::new();
    let count = sheets.len();
    let mut done: Vec<Chart> = Vec::new();
    for (s, list) in sheets.iter().enumerate() {
        let mut c = Chart { scene: Scene { w: pw, h: ph, ..Default::default() }, title: ch.title.clone(), smallest: f32::MAX, squeezed: ch.squeezed, ..Default::default() };
        let mut o2 = o.clone();
        let mut sub = has_sub;
        if count > 1 && (s > 0 || !has_sub) {
            o2.subtitle = trf("Sheet {} of {}", &["Sheet ", " of ", ""], &[(s + 1).to_string(), count.to_string()]);
            sub = true;
        }
        let f = frame(&o2, short, sub);
        let charts: Vec<(Vec<Option<u32>>, &Block, usize, usize)> = list.iter().map(|(i, from)| (charts::ahnen(&src.db, v[*i].root, v[*i].gens), &v[*i], number[*i], *from)).collect();
        let mut here: HashSet<u32> = HashSet::new();
        if !o.blank {
            for (anc, b, ..) in &charts {
                here.extend((1..1usize << b.gens).filter_map(|n| anc.get(n).copied().flatten()).filter(|i| src.db.people.contains_key(i)));
            }
        }
        c.people = here.len();
        everyone.extend(here);
        background(&o2, look, &mut c, &f, sub);
        let (aw, ah) = (pw - f.l - f.r, ph - f.top - f.bottom);
        let (ox, oy) = (f.l + aw / 2.0 + o.dx * pw - aw * 0.985 * z / 2.0, f.top + ah / 2.0 + o.dy * ph - ah * z / 2.0);
        c.tree = [ox, oy, ox + aw * 0.985 * z, oy + ah * z];
        for (anc, b, no, from) in charts {
            let tall = ah * if s == 0 { 1.0 } else { units(b) as f32 / full as f32 };
            let top = if s == 0 { 0.0 } else { ah * from as f32 / full as f32 };
            let head = (short / 70.0).min(tall / 15.0);
            let label = if count == 1 {
                String::new()
            } else if b.from.1 == 0 {
                trf("Chart {}", &["Chart ", ""], &[no.to_string()])
            } else {
                trf("Chart {}. No. 1 here is no. {} on chart {}.", &["Chart ", ". No. 1 here is no. ", " on chart ", "."], &[no.to_string(), b.from.1.to_string(), b.from.0.to_string()])
            };
            let above = head * if label.is_empty() { 2.0 } else { 3.1 };
            if !label.is_empty() {
                let size = head * 0.85;
                c.smallest = c.smallest.min(size * z);
                c.scene.text(ox, oy + (top + head) * z, size * z, look.bold(), look.ink, label);
            }
            // a little air under each, and a chart of few generations is not stretched right across
            let h = tall - above - if s == 0 { head * 0.4 } else { head * 1.3 };
            let w = aw * 0.985 * ((b.gens + 2) as f32 / per as f32).min(1.0);
            // the facts of the lowest person hang below the last line: leave them room
            let hang = |h: f32| columns(b.gens, w, h, short, b.gens > 3, o.lds && src.lds).iter().map(|c| c.name * 0.2 + (c.lines as f32 + c.extra + 0.3) * c.fact * LEAD - c.half).fold(0.0, f32::max);
            let h = h - hang(h);
            let part = Part { gens: b.gens, base: b.base, split: b.gens > 3, hue: b.hue, child: b.child, arrows: false, next: &next };
            draw(src, o, look, &mut c, &part, &anc, Spot { ox, oy: oy + (top + above) * z, z, w, h, head, short });
            if s > 0 && from > 0 {
                let y = oy + top * z;
                c.scene.line((ox, y), (ox + aw * 0.985 * z, y), mix(look.gilt, look.sheet, 0.3), short / 2200.0);
            }
        }
        done.push(c);
    }
    let mut rest = done.split_off(1);
    let first = done.pop().expect("there is always a first sheet");
    let (cut, squeezed) = (ch.cut, ch.squeezed);
    *ch = first;
    (ch.cut, ch.squeezed) = (cut, squeezed);
    ch.everyone = everyone.len();
    for c in &mut rest {
        ch.names = ch.names.min(c.names);
        ch.smallest = ch.smallest.min(c.smallest);
    }
    ch.more = rest;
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
                        let o = Opts { kind: FORM, one_sheet: true, up, size, tall, look, blank, ..Opts::default() };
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

    fn nothing_touches(c: &Chart, what: &str) {
        let mut r = rects(c);
        r.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
        for (i, (a, s)) in r.iter().enumerate() {
            assert!(a[0] > 0.0 && a[2] < c.scene.w && a[1] > 0.0 && a[3] < c.scene.h, "{s} off the sheet {what}");
            for (b, t) in r[i + 1..].iter().take_while(|b| b.0[1] < a[3]) {
                assert!(!(a[0] < b[2] - 0.05 && b[0] < a[2] - 0.05 && a[1] < b[3] - 0.05 && b[1] < a[3] - 0.05), "\"{s}\" and \"{t}\" touch {what} {a:?} {b:?}");
            }
        }
    }

    #[test]
    fn the_traditional_chart_goes_on_from_sheet_to_sheet() {
        let src = temple(full(11));
        for per in 5..=10u8 {
            for (size, tall) in [(0, true), (3, true), (3, false), (5, true), (ROLL, false)] {
                for blank in [false, true] {
                    // the fullest tree there can be makes hundreds of small sheets: enough is enough
                    let up = if per < 7 { per as usize + 1 } else { ALL };
                    let o = Opts { kind: FORM, per, size, tall, blank, up, lds: tall, ..Opts::default() };
                    let ch = layout(&src, &o);
                    let what = format!("{per} on a sheet, size {size}, tall {tall}, blank {blank}");
                    assert!(!ch.off_paper && !ch.cut);
                    nothing_touches(&ch, &what);
                    for c in ch.more.iter().step_by(1 + ch.more.len() / 3) {
                        nothing_touches(c, &what);
                    }
                    assert_eq!(ch.more.is_empty(), blank);
                    if !blank {
                        assert_eq!(ch.everyone, (1 << up.saturating_add(1).min(11)) - 1, "{what}");
                    }
                }
            }
        }
    }

    /// A father's line thirty generations long, each mother with four generations of her own.
    pub(crate) fn long() -> Source {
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
        Source::new(db, 1)
    }

    #[test]
    fn thirty_generations_the_traditional_way() {
        let src = long();
        for per in [6, 9] {
            let o = Opts { kind: FORM, per, size: 3, tall: true, ..Opts::default() };
            let ch = layout(&src, &o);
            assert_eq!(ch.everyone, src.db.people.len());
            let sheets: Vec<&Chart> = std::iter::once(&ch).chain(&ch.more).collect();
            assert!(sheets.len() < if per == 6 { 60 } else { 12 }, "{} sheets", sheets.len());
            // every arrow leads to a chart, and every chart but the first has an arrow to it
            let (mut to, mut is) = (BTreeSet::new(), BTreeSet::new());
            for c in &sheets {
                nothing_touches(c, "in the long tree");
                for (_, t) in rects(c) {
                    if let Some(n) = t.strip_prefix("→ ") {
                        to.insert(n.parse::<usize>().unwrap());
                    } else if let Some(n) = t.strip_prefix("Chart ") {
                        is.insert(n.split('.').next().unwrap().parse::<usize>().unwrap());
                    }
                }
            }
            is.remove(&1);
            assert!(to == is && to.len() >= 3, "{to:?} {is:?}");
            let b = pdf_of_all(&src, layout(&src, &o), 72.0).unwrap();
            assert_eq!(hayro::hayro_syntax::Pdf::new(Arc::new(b)).unwrap().pages().len(), sheets.len());
        }
    }

    /// With ordinances done for some.
    fn temple(mut s: Source) -> Source {
        s.lds = true;
        for p in s.db.people.values_mut() {
            p.events.push(Event { kind: "LDS baptism".into(), date: "1 Jan 1900".into(), ..Default::default() });
            p.events.push(Event { kind: "LDS child sealing".into(), stat: "BIC".into(), ..Default::default() });
            p.events.push(Event { kind: "LDS endowment".into(), stat: "SUBMITTED".into(), ..Default::default() });
        }
        s
    }

    #[test]
    #[ignore]
    fn draw_traditional() {
        let dir = PathBuf::from(std::env::var("WALL_OUT").expect("WALL_OUT"));
        for (n, src, o) in [
            ("long", long(), Opts::default()),
            ("full", full(10), Opts { look: 1, up: 8, ..Opts::default() }),
            ("temple", temple(full(9)), Opts { look: 1, ..Opts::default() }),
            ("wide", full(8), Opts { tall: false, look: 4, per: 7, ..Opts::default() }),
            ("blank", full(1), Opts { blank: true, look: 1, ..Opts::default() }),
        ] {
            let o = Opts { kind: FORM, size: 3, tall: n != "wide", ..o };
            std::fs::write(dir.join(format!("{n}.pdf")), pdf_of_all(&src, layout(&src, &o), 72.0).unwrap()).unwrap();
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
            let o = Opts { kind: FORM, one_sheet: true, size, turn, pt: 9.0, ..Opts::default() };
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
        let ch = layout(&src, &Opts { kind: FORM, one_sheet: true, up: 8, size: 5, tall: true, ..Opts::default() });
        assert_eq!(ch.boxes.len(), 511);
        let text: HashSet<&str> = rects(&ch).into_iter().map(|r| r.1).collect();
        assert!((1..512).all(|n| text.contains(n.to_string().as_str())));
        let ch = layout(&src, &Opts { kind: FORM, up: 8, size: 5, tall: true, blank: true, ..Opts::default() });
        assert!(ch.boxes.is_empty() && !rects(&ch).iter().any(|r| r.1.contains("MacGillivray") || r.1.contains("Scotland")));
    }
}
