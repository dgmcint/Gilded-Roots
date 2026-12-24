//! Formatting in notes: **bold**, *italic*, headings, bulleted and numbered lists and checklists.
//!
//! Notes stay plain text with a few light marks, so they read well anywhere (GEDCOM, other
//! programs, a text editor):
//!
//! - `**bold**` and `*italic*` inside a line
//! - `# ` at the start of a line for a heading
//! - `- ` for a bulleted line, `1. ` for a numbered one
//! - `[ ] ` for something to do, `[x] ` once it is done
//!
//! While typing, the marks show faintly and the words take their formatting at once; elsewhere
//! (the Person page, printouts, the family website) notes show fully formatted, without marks.

use crate::*;
use eframe::egui::text::{CCursor, CCursorRange, LayoutJob, TextFormat};

/// What kind of line a line of a note is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum LineKind {
    Plain,
    Heading,
    Bullet,
    Number(u32),
    Todo(bool),
}

/// The kind of a line, and how many characters its mark takes ("# ", "- ", "12. ", "[x] ").
pub(crate) fn line_kind(line: &str) -> (LineKind, usize) {
    if let Some(r) = line.strip_prefix("# ") {
        let _ = r;
        return (LineKind::Heading, 2);
    }
    if line.starts_with("- ") || line.starts_with("* ") && !line.starts_with("**") {
        return (LineKind::Bullet, 2);
    }
    if line.starts_with("[ ] ") {
        return (LineKind::Todo(false), 4);
    }
    if line.starts_with("[x] ") || line.starts_with("[X] ") {
        return (LineKind::Todo(true), 4);
    }
    let digits: String = line.chars().take_while(|c| c.is_ascii_digit()).collect();
    if !digits.is_empty() && digits.len() <= 3 && line[digits.len()..].starts_with(". ") {
        return (LineKind::Number(digits.parse().unwrap_or(1)), digits.len() + 2);
    }
    (LineKind::Plain, 0)
}

/// One run of a line: its text, whether it is a mark (`**`, `*`), and its style.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Run {
    pub(crate) text: String,
    pub(crate) mark: bool,
    pub(crate) bold: bool,
    pub(crate) italic: bool,
}

/// Split the words of a line into runs: `**bold**`, `*italic*`, and the marks around them. A
/// mark with no partner on the line is ordinary text.
pub(crate) fn runs(s: &str) -> Vec<Run> {
    let c: Vec<char> = s.chars().collect();
    let mut out: Vec<Run> = Vec::new();
    let push = |out: &mut Vec<Run>, t: String, mark: bool, bold: bool, italic: bool| {
        if t.is_empty() {
            return;
        }
        if let Some(l) = out.last_mut() {
            if l.mark == mark && l.bold == bold && l.italic == italic && !mark {
                l.text.push_str(&t);
                return;
            }
        }
        out.push(Run { text: t, mark, bold, italic });
    };
    let find = |from: usize, pat: &[char]| -> Option<usize> {
        let mut i = from;
        while i + pat.len() <= c.len() {
            if c[i..i + pat.len()] == *pat && (pat.len() == 2 || !(i + 1 < c.len() && c[i + 1] == '*') && !(i > 0 && c[i - 1] == '*')) {
                return Some(i);
            }
            i += 1;
        }
        None
    };
    let mut i = 0;
    let mut plain = String::new();
    while i < c.len() {
        if c[i] == '*' && i + 1 < c.len() && c[i + 1] == '*' {
            // **bold**, which may hold *italic*
            if let Some(end) = find(i + 2, &['*', '*']).filter(|e| *e > i + 2) {
                push(&mut out, std::mem::take(&mut plain), false, false, false);
                push(&mut out, "**".into(), true, false, false);
                for r in runs(&c[i + 2..end].iter().collect::<String>()) {
                    push(&mut out, r.text, r.mark, true, r.italic);
                }
                push(&mut out, "**".into(), true, false, false);
                i = end + 2;
                continue;
            }
        } else if c[i] == '*' && i + 1 < c.len() && c[i + 1] != ' ' {
            if let Some(end) = find(i + 1, &['*']).filter(|e| *e > i + 1 && c[*e - 1] != ' ') {
                push(&mut out, std::mem::take(&mut plain), false, false, false);
                push(&mut out, "*".into(), true, false, false);
                push(&mut out, c[i + 1..end].iter().collect(), false, false, true);
                push(&mut out, "*".into(), true, false, false);
                i = end + 1;
                continue;
            }
        }
        plain.push(c[i]);
        i += 1;
    }
    push(&mut out, plain, false, false, false);
    out
}

/// The look of a note while it is being typed: every character kept, marks faint.
pub(crate) fn edit_job(ui: &egui::Ui, text: &str, wrap: f32) -> LayoutJob {
    let body = egui::TextStyle::Body.resolve(ui.style());
    let ink = ui.visuals().text_color();
    let strong = ui.visuals().strong_text_color();
    let faint = crate::settings::mix(ink, ui.visuals().extreme_bg_color, 0.45);
    let bold = crate::look::bold_for(ui.ctx(), &body.family);
    let mut job = LayoutJob { text: String::new(), ..Default::default() };
    job.wrap.max_width = wrap;
    let lines: Vec<&str> = text.split('\n').collect();
    for (n, line) in lines.iter().enumerate() {
        let (kind, mark) = line_kind(line);
        let size = if kind == LineKind::Heading { body.size * 1.3 } else { body.size };
        let done = kind == LineKind::Todo(true);
        let fmt = |b: bool, it: bool, c: Color32| TextFormat {
            font_id: egui::FontId::new(size, if b || kind == LineKind::Heading { bold.clone() } else { body.family.clone() }),
            color: if done { faint } else { c },
            italics: it,
            strikethrough: if done { egui::Stroke::new(1.0_f32, faint) } else { egui::Stroke::NONE },
            ..Default::default()
        };
        let head: String = line.chars().take(mark).collect();
        if !head.is_empty() {
            let c = if matches!(kind, LineKind::Number(_)) { ink } else { faint };
            job.append(&head, 0.0, TextFormat { font_id: egui::FontId::new(size, body.family.clone()), color: c, ..Default::default() });
        }
        let rest: String = line.chars().skip(mark).collect();
        for r in runs(&rest) {
            let f = if r.mark { fmt(false, false, faint) } else { fmt(r.bold, r.italic, if r.bold || kind == LineKind::Heading { strong } else { ink }) };
            job.append(&r.text, 0.0, f);
        }
        if n + 1 < lines.len() {
            job.append("\n", 0.0, TextFormat { font_id: egui::FontId::new(body.size, body.family.clone()), color: ink, ..Default::default() });
        }
    }
    job
}

/// A note shown fully formatted, without its marks. Clicking a box ticks it: the line number to
/// tick (or untick) is returned.
pub(crate) fn show(ui: &mut egui::Ui, text: &str) -> Option<usize> {
    let mut tick = None;
    let body = egui::TextStyle::Body.resolve(ui.style());
    let ink = ui.visuals().text_color();
    let strong = ui.visuals().strong_text_color();
    let soft = crate::settings::soft_text(ui);
    let bold = crate::look::bold_family(ui.ctx());
    let spacing = ui.spacing().item_spacing.y;
    ui.spacing_mut().item_spacing.y = 3.0;
    for (n, line) in text.split('\n').enumerate() {
        let (kind, mark) = line_kind(line);
        let rest: String = line.chars().skip(mark).collect();
        let size = if kind == LineKind::Heading { body.size * 1.3 } else { body.size };
        let done = kind == LineKind::Todo(true);
        let mut job = LayoutJob::default();
        job.wrap.max_width = ui.available_width() - 28.0;
        for r in runs(&rest).into_iter().filter(|r| !r.mark) {
            let b = r.bold || kind == LineKind::Heading;
            job.append(
                &r.text,
                0.0,
                TextFormat {
                    font_id: egui::FontId::new(size, if b { bold.clone() } else { body.family.clone() }),
                    color: if done { soft } else if b { strong } else { ink },
                    italics: r.italic,
                    strikethrough: if done { egui::Stroke::new(1.0_f32, soft) } else { egui::Stroke::NONE },
                    ..Default::default()
                },
            );
        }
        if line.trim().is_empty() {
            ui.add_space(body.size * 0.6);
            continue;
        }
        if kind == LineKind::Heading {
            ui.add_space(4.0);
        }
        ui.horizontal_top(|ui| {
            match kind {
                LineKind::Bullet => {
                    ui.label(RichText::new("\u{2022}").color(soft));
                }
                LineKind::Number(k) => {
                    ui.label(RichText::new(format!("{k}.")).color(soft));
                }
                LineKind::Todo(d) => {
                    let mut v = d;
                    if ui.checkbox(&mut v, "").on_hover_text(if d { crate::i18n::tr("Mark as not done") } else { crate::i18n::tr("Mark as done") }).changed() {
                        tick = Some(n);
                    }
                }
                _ => {}
            }
            ui.add(egui::Label::new(job).wrap());
        });
    }
    ui.spacing_mut().item_spacing.y = spacing;
    tick
}

/// A note formatted, without its marks, as one piece of text to be drawn at any angle; no more
/// than `rows` lines of it.
pub(crate) fn short_job(ctx: &egui::Context, text: &str, font: &egui::FontId, ink: Color32, struck: bool, width: f32, rows: usize) -> LayoutJob {
    let bold = crate::look::bold_for(ctx, &font.family);
    let mut job = LayoutJob::default();
    job.wrap.max_width = width;
    job.wrap.max_rows = rows;
    for (n, line) in text.trim().split('\n').enumerate() {
        let (kind, mark) = line_kind(line);
        let head = kind == LineKind::Heading;
        let off = struck || kind == LineKind::Todo(true);
        let fmt = |b: bool, italics: bool| TextFormat {
            font_id: egui::FontId::new(if head { font.size * 1.15 } else { font.size }, if b || head { bold.clone() } else { font.family.clone() }),
            color: ink,
            italics,
            strikethrough: if off { egui::Stroke::new(1.0_f32, ink) } else { egui::Stroke::NONE },
            ..Default::default()
        };
        let lead = match kind {
            LineKind::Bullet => "\u{2022} ".to_string(),
            LineKind::Number(k) => format!("{k}. "),
            LineKind::Todo(d) => (if d { "\u{2611} " } else { "\u{2610} " }).to_string(),
            _ => String::new(),
        };
        let plain = TextFormat { strikethrough: egui::Stroke::NONE, ..fmt(false, false) };
        job.append(&format!("{}{lead}", if n > 0 { "\n" } else { "" }), 0.0, plain);
        for r in runs(&line.chars().skip(mark).collect::<String>()).into_iter().filter(|r| !r.mark) {
            job.append(&r.text, 0.0, fmt(r.bold, r.italic));
        }
    }
    job
}

/// Tick or untick the to-do line `n`.
pub(crate) fn toggle_todo(text: &mut String, n: usize) {
    let mut lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
    if let Some(l) = lines.get_mut(n) {
        match line_kind(l).0 {
            LineKind::Todo(false) => l.replace_range(0..3, "[x]"),
            LineKind::Todo(true) => l.replace_range(0..3, "[ ]"),
            _ => {}
        }
    }
    *text = lines.join("\n");
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// A note as HTML, for printouts and the family website (one line, no newlines, so it also sits
/// well inside a block that keeps line breaks).
pub(crate) fn to_html(text: &str) -> String {
    let mut out = String::new();
    let mut open: Option<&str> = None;
    let close = |out: &mut String, open: &mut Option<&str>| {
        if let Some(t) = open.take() {
            out.push_str(&format!("</{t}>"));
        }
    };
    let mut prev_plain = false;
    for line in text.trim_end().split('\n') {
        let (kind, mark) = line_kind(line);
        let rest: String = line.chars().skip(mark).collect();
        let mut inner = String::new();
        for r in runs(&rest).into_iter().filter(|r| !r.mark) {
            let mut t = esc(&r.text);
            if r.italic {
                t = format!("<i>{t}</i>");
            }
            if r.bold {
                t = format!("<b>{t}</b>");
            }
            inner.push_str(&t);
        }
        let want = match kind {
            LineKind::Bullet | LineKind::Todo(_) => Some("ul"),
            LineKind::Number(_) => Some("ol"),
            _ => None,
        };
        if open != want {
            close(&mut out, &mut open);
            if let Some(t) = want {
                out.push_str(&format!("<{t} style=\"margin:.2em 0;padding-left:1.4em\">"));
                open = Some(t);
            }
        }
        match kind {
            LineKind::Heading => out.push_str(&format!("<strong style=\"display:block;font-size:1.15em;margin:.4em 0 .1em\">{inner}</strong>")),
            LineKind::Bullet | LineKind::Number(_) => out.push_str(&format!("<li>{inner}</li>")),
            LineKind::Todo(d) => out.push_str(&format!("<li style=\"list-style:none;margin-left:-1.2em\">{} {}</li>", if d { "\u{2611}" } else { "\u{2610}" }, if d { format!("<s>{inner}</s>") } else { inner })),
            LineKind::Plain => {
                if prev_plain {
                    out.push_str("<br>");
                }
                out.push_str(&inner);
            }
        }
        prev_plain = kind == LineKind::Plain;
    }
    close(&mut out, &mut open);
    out
}

/// A note as plain text without its marks (for places that cannot show formatting).
pub(crate) fn to_plain(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            let (kind, mark) = line_kind(line);
            let rest: String = runs(&line.chars().skip(mark).collect::<String>()).into_iter().filter(|r| !r.mark).map(|r| r.text).collect();
            match kind {
                LineKind::Bullet => format!("\u{2022} {rest}"),
                LineKind::Number(k) => format!("{k}. {rest}"),
                LineKind::Todo(d) => format!("{} {rest}", if d { "\u{2611}" } else { "\u{2610}" }),
                _ => rest,
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

// ---------------------------------------------------------------------------------------------
// Changing the text from the toolbar

fn byte_at(s: &str, ch: usize) -> usize {
    s.char_indices().nth(ch).map_or(s.len(), |(b, _)| b)
}

/// Put `m` around the selected characters [a, b), or take it away when it is already there.
/// Returns the new selection.
pub(crate) fn wrap(text: &mut String, a: usize, b: usize, m: &str) -> (usize, usize) {
    let n = m.chars().count();
    let chars: Vec<char> = text.chars().collect();
    let before: String = chars[a.saturating_sub(n)..a].iter().collect();
    let after: String = chars[b..(b + n).min(chars.len())].iter().collect();
    // already marked: take the marks away (but not half of a bold mark for italic)
    let lone = |at: usize| n == 2 || !(chars.get(at) == Some(&'*') && (at + 1 < chars.len() && chars[at + 1] == '*' || at > 0 && chars[at - 1] == '*'));
    if a >= n && before == m && after == m && lone(a - 1) {
        let (bb, ab) = (byte_at(text, b), byte_at(text, a - n));
        text.replace_range(bb..byte_at(text, b + n), "");
        text.replace_range(ab..byte_at(text, a), "");
        return (a - n, b - n);
    }
    let (ab, bb) = (byte_at(text, a), byte_at(text, b));
    text.insert_str(bb, m);
    text.insert_str(ab, m);
    (a + n, b + n)
}

/// The lines (first, last) that the selection [a, b) touches.
fn lines_of(text: &str, a: usize, b: usize) -> (usize, usize) {
    let upto = |p: usize| text.chars().take(p).filter(|c| *c == '\n').count();
    let last = if b > a && text.chars().nth(b - 1) == Some('\n') { upto(b - 1) } else { upto(b) };
    (upto(a), last.max(upto(a)))
}

/// Give the selected lines a mark ("# ", "- ", "1. ", "[ ] "), or take it away when they all
/// have it. Numbered lines are numbered 1, 2, 3... Returns the new selection.
pub(crate) fn set_lines(text: &mut String, a: usize, b: usize, want: LineKind) -> (usize, usize) {
    let (l0, l1) = lines_of(text, a, b);
    let mut lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
    let same = |k: LineKind| match (k, want) {
        (LineKind::Number(_), LineKind::Number(_)) => true,
        (LineKind::Todo(_), LineKind::Todo(_)) => true,
        (x, y) => x == y,
    };
    let all = (l0..=l1).all(|i| lines.get(i).is_some_and(|l| same(line_kind(l).0)));
    let mut shift_a: isize = 0;
    let mut shift_b: isize = 0;
    let mut k = 1;
    for i in l0..=l1.min(lines.len().saturating_sub(1)) {
        let (kind, mark) = line_kind(&lines[i]);
        let rest: String = lines[i].chars().skip(mark).collect();
        let new_mark = if all {
            String::new()
        } else {
            match want {
                LineKind::Heading => "# ".into(),
                LineKind::Bullet => "- ".into(),
                LineKind::Number(_) => {
                    let m = format!("{k}. ");
                    k += 1;
                    m
                }
                LineKind::Todo(_) => if kind == LineKind::Todo(true) { "[x] ".into() } else { "[ ] ".into() },
                LineKind::Plain => String::new(),
            }
        };
        let d = new_mark.chars().count() as isize - mark as isize;
        if i == l0 {
            shift_a = d;
        }
        shift_b += d;
        lines[i] = format!("{new_mark}{rest}");
    }
    *text = lines.join("\n");
    let a2 = (a as isize + shift_a).max(0) as usize;
    let b2 = (b as isize + shift_b).max(a2 as isize) as usize;
    (a2, b2)
}

/// Take every mark out of the selected lines.
pub(crate) fn clear(text: &mut String, a: usize, b: usize) -> (usize, usize) {
    let (l0, l1) = lines_of(text, a, b);
    let mut lines: Vec<String> = text.split('\n').map(|s| s.to_string()).collect();
    for i in l0..=l1.min(lines.len().saturating_sub(1)) {
        let (_, mark) = line_kind(&lines[i]);
        let rest: String = lines[i].chars().skip(mark).collect();
        lines[i] = runs(&rest).into_iter().filter(|r| !r.mark).map(|r| r.text).collect();
    }
    *text = lines.join("\n");
    let start: usize = lines.iter().take(l0).map(|l| l.chars().count() + 1).sum();
    let end: usize = start + lines[l0..=l1.min(lines.len().saturating_sub(1))].iter().map(|l| l.chars().count() + 1).sum::<usize>().saturating_sub(1);
    (start, end)
}

/// After Enter on a list line, start the next line with the same mark (numbered one more); Enter
/// on a list line left empty ends the list instead. `at` is the cursor, just after the new line.
pub(crate) fn continue_list(text: &mut String, at: usize) -> Option<usize> {
    let chars: Vec<char> = text.chars().collect();
    if at == 0 || chars.get(at - 1) != Some(&'\n') {
        return None;
    }
    let start = chars[..at - 1].iter().rposition(|c| *c == '\n').map_or(0, |p| p + 1);
    let prev: String = chars[start..at - 1].iter().collect();
    let (kind, mark) = line_kind(&prev);
    let next = match kind {
        LineKind::Bullet => prev.chars().take(2).collect::<String>(),
        LineKind::Number(k) => format!("{}. ", k + 1),
        LineKind::Todo(_) => "[ ] ".into(),
        _ => return None,
    };
    if prev.chars().count() == mark {
        // an empty list line: Enter ends the list
        let (s, e) = (byte_at(text, start), byte_at(text, at));
        text.replace_range(s..e, "");
        return Some(start);
    }
    text.insert_str(byte_at(text, at), &next);
    Some(at + next.chars().count())
}

/// A box for typing a note with formatting: a small toolbar above it (bold, italic, heading,
/// lists, checklist, date, clear), Ctrl/Cmd+B and Ctrl/Cmd+I, and lists that carry on with Enter.
pub(crate) fn edit(ui: &mut egui::Ui, id: egui::Id, text: &mut String, rows: usize, hint: &str) -> egui::text_edit::TextEditOutput {
    edit_on(ui, id, text, rows, hint, None)
}

/// The same box, drawn on a sheet of paper.
pub(crate) fn edit_on(ui: &mut egui::Ui, id: egui::Id, text: &mut String, rows: usize, hint: &str, paper: Option<crate::notepaper::Paper>) -> egui::text_edit::TextEditOutput {
    edit_sized(ui, id, text, rows, hint, paper, None)
}

/// The same box, the writing scrolling under the toolbar when a height is given.
pub(crate) fn edit_sized(ui: &mut egui::Ui, id: egui::Id, text: &mut String, rows: usize, hint: &str, paper: Option<crate::notepaper::Paper>, height: Option<f32>) -> egui::text_edit::TextEditOutput {
    let tr = crate::i18n::tr;
    let mut sel: Option<(usize, usize)> = egui::TextEdit::load_state(ui.ctx(), id).and_then(|s| s.cursor.char_range()).map(|r| {
        let (p, s) = (r.primary.index, r.secondary.index);
        (p.min(s), p.max(s))
    });
    let len = text.chars().count();
    let (a, b) = sel.map(|(a, b)| (a.min(len), b.min(len))).unwrap_or((len, len));
    let mut new_sel: Option<(usize, usize)> = None;
    let top = ui.cursor().min.y;
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing.x = 3.0;
        let bold = crate::look::bold_family(ui.ctx());
        let tool = |ui: &mut egui::Ui, label: RichText, tip: &str| ui.add(egui::Button::new(label).small().min_size(egui::vec2(24.0, 20.0))).on_hover_text(tip).clicked();
        if tool(ui, RichText::new("B").family(bold.clone()), &format!("{} ({})", tr("Bold"), crate::look::keys("Cmd+B"))) {
            new_sel = Some(wrap(text, a, b, "**"));
        }
        if tool(ui, RichText::new("I").italics(), &format!("{} ({})", tr("Italic"), crate::look::keys("Cmd+I"))) {
            new_sel = Some(wrap(text, a, b, "*"));
        }
        if tool(ui, RichText::new("H").family(bold), tr("Heading")) {
            new_sel = Some(set_lines(text, a, b, LineKind::Heading));
        }
        ui.separator();
        if tool(ui, RichText::new("\u{2022}\u{2014}"), tr("Bulleted list")) {
            new_sel = Some(set_lines(text, a, b, LineKind::Bullet));
        }
        if tool(ui, RichText::new("1."), tr("Numbered list")) {
            new_sel = Some(set_lines(text, a, b, LineKind::Number(1)));
        }
        if tool(ui, RichText::new("\u{2610}"), tr("Checklist: things to do, ticked off when done")) {
            new_sel = Some(set_lines(text, a, b, LineKind::Todo(false)));
        }
        if height.is_some() {
            return;
        }
        ui.separator();
        if tool(ui, RichText::new(tr("Date")), tr("Insert today's date")) {
            let d = crate::notepad::nice_day(&today());
            text.insert_str(byte_at(text, b), &d);
            let e = b + d.chars().count();
            new_sel = Some((e, e));
        }
        if tool(ui, RichText::new(tr("Clear")), tr("Take the formatting off the selected lines")) {
            new_sel = Some(clear(text, a, b));
        }
    });
    // Ctrl/Cmd+B and Ctrl/Cmd+I while typing
    let focused = ui.memory(|m| m.has_focus(id));
    if focused && new_sel.is_none() {
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::B)) {
            new_sel = Some(wrap(text, a, b, "**"));
        } else if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::I)) {
            new_sel = Some(wrap(text, a, b, "*"));
        }
    }
    let mut layouter = |ui: &egui::Ui, s: &str, w: f32| {
        let mut job = edit_job(ui, s, w);
        if paper.is_some() {
            // room between the lines, as when writing on ruled paper
            for sec in &mut job.sections {
                sec.format.line_height = Some((sec.format.font_id.size * 1.55).round());
            }
        }
        ui.fonts(|f| f.layout_job(job))
    };
    let mut out = match paper {
        None => match height {
            None => egui::TextEdit::multiline(text).id(id).hint_text(hint).desired_width(f32::INFINITY).desired_rows(rows).layouter(&mut layouter).show(ui),
            Some(h) => {
                let h = (h - (ui.cursor().min.y - top)).max(40.0);
                egui::ScrollArea::vertical()
                    .id_salt(("rich_scroll", id))
                    .max_height(h)
                    .min_scrolled_height(h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| egui::TextEdit::multiline(text).id(id).hint_text(hint).frame(false).margin(vec2(2.0, 2.0)).desired_width(f32::INFINITY).desired_rows(rows).layouter(&mut layouter).show(ui))
                    .inner
            }
        },
        Some(p) => ui
            .scope(|ui| {
                // dark ink on light paper, whatever the program's own colours are
                let look = &mut ui.visuals_mut();
                look.dark_mode = false;
                look.override_text_color = Some(p.ink);
                look.extreme_bg_color = p.sheet;
                look.text_cursor.stroke.color = p.ink;
                look.selection.bg_fill = Color32::from_rgb(168, 205, 245);
                look.selection.stroke.color = p.ink;
                look.widgets.active.fg_stroke.color = p.ink;
                look.widgets.noninteractive.fg_stroke.color = p.ink;
                let behind = ui.painter().add(egui::Shape::Noop);
                let margin = egui::Margin { left: p.left, right: 12.0, top: p.top, bottom: 10.0 };
                // the hint is drawn here, in the paper's own faint ink
                let out = egui::TextEdit::multiline(text).id(id).frame(false).margin(margin).desired_width(f32::INFINITY).desired_rows(rows).layouter(&mut layouter).show(ui);
                let step = (egui::TextStyle::Body.resolve(ui.style()).size * 1.55).round();
                let lines: Vec<f32> = out.galley.rows.iter().map(|r| out.galley_pos.y + r.rect.max.y).collect();
                // the margins are not part of the box the text is in
                let r = out.response.rect;
                let sheet = Rect::from_min_max(r.min - vec2(p.left, p.top), r.max + vec2(12.0, 10.0));
                ui.painter().set(behind, egui::Shape::Vec(crate::notepaper::shapes(&p, sheet, &lines, step)));
                if text.is_empty() {
                    let faint = crate::settings::mix(p.ink, p.sheet, 0.42);
                    let g = ui.painter().layout(hint.to_string(), egui::TextStyle::Body.resolve(ui.style()), faint, r.width().max(40.0));
                    ui.painter().galley(out.galley_pos, g, faint);
                }
                out
            })
            .inner,
    };
    // Enter on a list line carries the list on
    if out.response.changed() {
        if let Some(c) = out.cursor_range {
            let at = c.primary.ccursor.index;
            let typed_enter = ui.input(|i| i.events.iter().any(|e| matches!(e, egui::Event::Key { key: egui::Key::Enter, pressed: true, .. })));
            if typed_enter && c.primary.ccursor.index == c.secondary.ccursor.index {
                if let Some(p) = continue_list(text, at) {
                    new_sel = Some((p, p));
                }
            }
        }
    }
    if let Some((s, e)) = new_sel {
        let mut st = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        st.cursor.set_char_range(Some(CCursorRange::two(CCursor::new(s), CCursor::new(e))));
        st.store(ui.ctx(), id);
        ui.memory_mut(|m| m.request_focus(id));
        out.response.mark_changed();
        sel = Some((s, e));
    }
    let _ = sel;
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks_are_read() {
        assert_eq!(line_kind("# Ellis family").0, LineKind::Heading);
        assert_eq!(line_kind("- Boise library").0, LineKind::Bullet);
        assert_eq!(line_kind("12. Write to Idaho"), (LineKind::Number(12), 4));
        assert_eq!(line_kind("[x] Order the certificate").0, LineKind::Todo(true));
        assert_eq!(line_kind("**Bold start**").0, LineKind::Plain);
        assert_eq!(line_kind("1910 census").0, LineKind::Plain);
        let r = runs("Bible says **19 Mar 1902**; census *about 1903*, 2 * 3");
        let bold: Vec<&str> = r.iter().filter(|r| r.bold && !r.mark).map(|r| r.text.as_str()).collect();
        let ital: Vec<&str> = r.iter().filter(|r| r.italic && !r.mark).map(|r| r.text.as_str()).collect();
        assert_eq!(bold, ["19 Mar 1902"]);
        assert_eq!(ital, ["about 1903"]);
        // every character is kept, marks included, so typing never loses anything
        assert_eq!(r.iter().map(|r| r.text.as_str()).collect::<String>(), "Bible says **19 Mar 1902**; census *about 1903*, 2 * 3");
        assert_eq!(to_plain("# Ellis\n- one\n[x] **done**"), "Ellis\n\u{2022} one\n\u{2611} done");
    }

    #[test]
    fn the_toolbar_changes_the_text() {
        let mut t = String::from("born 1902");
        let s = wrap(&mut t, 5, 9, "**");
        assert_eq!((t.as_str(), s), ("born **1902**", (7, 11)));
        let s = wrap(&mut t, 7, 11, "**");
        assert_eq!((t.as_str(), s), ("born 1902", (5, 9)));
        let mut t = String::from("one\ntwo\nthree");
        set_lines(&mut t, 0, 7, LineKind::Number(1));
        assert_eq!(t, "1. one\n2. two\nthree");
        set_lines(&mut t, 0, 9, LineKind::Bullet);
        assert_eq!(t, "- one\n- two\nthree");
        set_lines(&mut t, 0, 9, LineKind::Bullet);
        assert_eq!(t, "one\ntwo\nthree");
        let mut t = String::from("- **one**\n# two");
        clear(&mut t, 0, 15);
        assert_eq!(t, "one\ntwo");
        let mut t = String::from("[ ] call\n[x] write");
        toggle_todo(&mut t, 0);
        toggle_todo(&mut t, 1);
        assert_eq!(t, "[x] call\n[ ] write");
        // Enter carries a list on, and ends it on an empty line
        let mut t = String::from("2. two\n");
        assert_eq!(continue_list(&mut t, 7), Some(10));
        assert_eq!(t, "2. two\n3. ");
        let mut t = String::from("- a\n- \n");
        assert_eq!(continue_list(&mut t, 7), Some(4));
        assert_eq!(t, "- a\n");
    }

    #[test]
    fn notes_as_html() {
        let h = to_html("# Ellis\nBible says **1902**\n- one\n- two <b>\n1. first\n[x] done");
        assert!(h.contains("<strong"));
        assert!(h.contains("<b>1902</b>"));
        assert!(h.contains("<ul") && h.contains("<li>two &lt;b&gt;</li></ul>"));
        assert!(h.contains("<ol") && h.contains("<li>first</li></ol>"));
        assert!(h.contains("<s>done</s>"));
        assert!(!h.contains('\n'));
        assert_eq!(to_html("a\nb"), "a<br>b");
    }

    #[test]
    fn typing_a_bullet_line_keeps_it() {
        let ctx = egui::Context::default();
        let id = egui::Id::new("t");
        let mut text = String::new();
        let frame = |evs: Vec<egui::Event>, text: &mut String| {
            let input = egui::RawInput { events: evs, screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(800.0, 600.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.memory_mut(|m| m.request_focus(id));
                    edit(ui, id, text, 5, "");
                });
            });
        };
        frame(vec![], &mut text);
        frame(vec![], &mut text);
        for c in "- Boise library".chars() {
            frame(vec![egui::Event::Text(c.to_string())], &mut text);
        }
        assert_eq!(text, "- Boise library");
        frame(vec![egui::Event::Key { key: egui::Key::Enter, physical_key: None, pressed: true, repeat: false, modifiers: Default::default() }], &mut text);
        assert_eq!(text, "- Boise library\n- ");
    }
}
