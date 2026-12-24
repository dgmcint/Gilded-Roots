//! Sticky notes: small coloured notes stuck on a person ("Check the 1880 census") or just on the
//! board. A person's notes show with the notes on their page and as a mark on their cards in the
//! charts; the sticky notes window has them all, in rows or on a corkboard. They are kept with the tree. Reports and GEDCOM files
//! leave them out unless the user asks for them.

use super::*;

/// One sticky note.
#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
#[serde(default)]
pub(crate) struct Sticky {
    pub(crate) id: u32,
    /// Who it is stuck on; nobody for a note of its own on the board.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) person: Option<u32>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) text: String,
    /// A number into COLOURS.
    pub(crate) colour: u8,
    #[serde(skip_serializing_if = "crate::is_false")]
    pub(crate) done: bool,
    /// The day it was written, as "2026-12-24".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub(crate) day: String,
    /// Where it was put on the board, from the board's top left corner.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(crate) board: Option<[f32; 2]>,
}

/// A place where notes are shown. A note is only written on in one of them at a time.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Default, Debug)]
pub(crate) enum Place {
    #[default]
    Home,
    /// The window with every note.
    Board,
    /// The window with one person's notes.
    Window,
    /// The notes on a person's page.
    Page,
}

pub(crate) const COLOURS: [(&str, Color32); 4] = [
    ("Yellow", Color32::from_rgb(255, 238, 140)),
    ("Pink", Color32::from_rgb(255, 193, 209)),
    ("Blue", Color32::from_rgb(178, 220, 250)),
    ("Green", Color32::from_rgb(198, 236, 172)),
];
const INK: Color32 = Color32::from_rgb(38, 36, 48);
/// A note's size, and its size while it is being written on.
const SIZE: egui::Vec2 = vec2(146.0, 122.0);
const OPEN: egui::Vec2 = vec2(300.0, 230.0);

fn paper(n: u8) -> Color32 {
    COLOURS[(n as usize) % COLOURS.len()].1
}

/// The slight tilt of a note, a different one for each but always the same.
fn tilt(id: u32) -> f32 {
    let k = (id.wrapping_mul(2_654_435_761) >> 28) as f32 / 15.0;
    (k * 2.0 - 1.0) * 0.055
}

impl Db {
    /// Adds an empty note and gives its id.
    pub(crate) fn sticky_add(&mut self, person: Option<u32>) -> u32 {
        let id = self.stickies.iter().map(|s| s.id).max().unwrap_or(0) + 1;
        let colour = self.stickies.last().map_or(0, |s| s.colour);
        self.stickies.push(Sticky { id, person, colour, day: today(), ..Default::default() });
        id
    }

    /// Someone's notes, the unfinished ones first.
    pub(crate) fn stickies_of(&self, person: u32) -> Vec<&Sticky> {
        let mut v: Vec<&Sticky> = self.stickies.iter().filter(|s| s.person == Some(person)).collect();
        v.sort_by_key(|s| s.done);
        v
    }

    /// The note becomes a task on the person's research to-do list.
    pub(crate) fn sticky_to_todo(&mut self, id: u32) -> bool {
        let Some(i) = self.stickies.iter().position(|s| s.id == id && !s.text.trim().is_empty()) else { return false };
        let Some(p) = self.stickies[i].person.and_then(|p| self.people.get_mut(&p)) else { return false };
        let s = self.stickies.remove(i);
        let text = crate::richnote::to_plain(&s.text).split_whitespace().collect::<Vec<_>>().join(" ");
        p.todos.push(Todo { text, done: s.done, added: s.day, ..Default::default() });
        true
    }

    /// The note becomes a page of the research notepad, with a link to the person. Gives the page.
    pub(crate) fn sticky_to_notepad(&mut self, id: u32) -> Option<u32> {
        let i = self.stickies.iter().position(|s| s.id == id && !s.text.trim().is_empty())?;
        let s = self.stickies.remove(i);
        let page = self.notepad_new_page();
        let who = s.person.and_then(|p| self.people.get(&p).map(|x| format!("@{} #{p}\n", x.name.trim()))).unwrap_or_default();
        if let Some(pg) = self.notepad.iter_mut().find(|p| p.id == page) {
            pg.text = format!("{who}{}", s.text.trim());
        }
        Some(page)
    }

    /// The tree with each person's unfinished notes written at the end of their own notes, for a
    /// report or a file. `private` marks them as private lines (starting with ~).
    pub(crate) fn with_stickies(mut self, private: bool) -> Db {
        for s in std::mem::take(&mut self.stickies) {
            if s.done || s.text.trim().is_empty() {
                continue;
            }
            let Some(p) = s.person.and_then(|p| self.people.get_mut(&p)) else { continue };
            // on one line, so that a private one is private to its end
            let line = crate::i18n::trf("Sticky note: {}", &["Sticky note: ", ""], &[crate::richnote::to_plain(&s.text).split_whitespace().collect::<Vec<_>>().join(" ")]);
            if !p.notes.is_empty() {
                p.notes.push_str(if p.notes.ends_with('\n') { "" } else { "\n" });
            }
            p.notes.push_str(if private { "~ " } else { "" });
            p.notes.push_str(&line);
        }
        self
    }
}

/// Where each note goes on a board this wide: where it was put, or the first free place.
pub(crate) fn layout(notes: &[Sticky], width: f32) -> Vec<egui::Pos2> {
    let max_x = (width - SIZE.x - 6.0).max(6.0);
    let mut out: Vec<Option<egui::Pos2>> = notes.iter().map(|n| n.board.map(|[x, y]| pos2(x.clamp(6.0, max_x), y.max(8.0)))).collect();
    let step = SIZE + vec2(14.0, 18.0);
    let cols = (((width - 8.0) / step.x).floor() as usize).max(1);
    for i in 0..out.len() {
        if out[i].is_some() {
            continue;
        }
        let spot = (0..)
            .map(|k: usize| pos2(8.0 + (k % cols) as f32 * step.x, 14.0 + (k / cols) as f32 * step.y))
            .find(|p| {
                let r = Rect::from_min_size(*p, SIZE).shrink(16.0);
                !out.iter().flatten().any(|o| r.intersects(Rect::from_min_size(*o, SIZE).shrink(16.0)))
            });
        out[i] = spot;
    }
    out.into_iter().map(|p| p.unwrap_or(pos2(8.0, 14.0))).collect()
}

/// Turn points about a centre.
fn turned(p: egui::Pos2, about: egui::Pos2, a: f32) -> egui::Pos2 {
    about + egui::emath::Rot2::from_angle(a) * (p - about)
}

/// The paper of a note: a soft shadow, the sheet with its corner folded up.
fn paint_paper(painter: &egui::Painter, r: Rect, colour: u8, a: f32, faded: bool) {
    let c = r.center();
    let f = 17.0;
    let sheet = if faded { crate::settings::mix(paper(colour), Color32::from_gray(150), 0.65) } else { paper(colour) };
    let pts = |off: egui::Vec2| -> Vec<egui::Pos2> {
        [r.left_top(), r.right_top(), r.right_bottom() - vec2(0.0, f), r.right_bottom() - vec2(f, 0.0), r.left_bottom()].into_iter().map(|p| turned(p, c, a) + off).collect()
    };
    for (d, k) in [(5.0, 22), (3.0, 40)] {
        painter.add(egui::Shape::convex_polygon(pts(vec2(1.0, d)), Color32::from_black_alpha(k), Stroke::NONE));
    }
    painter.add(egui::Shape::convex_polygon(pts(egui::Vec2::ZERO), sheet, Stroke::NONE));
    // the strip that sticks, a shade darker
    let top = Rect::from_min_max(r.min, pos2(r.max.x, r.min.y + 15.0));
    let band: Vec<egui::Pos2> = [top.left_top(), top.right_top(), top.right_bottom(), top.left_bottom()].into_iter().map(|p| turned(p, c, a)).collect();
    painter.add(egui::Shape::convex_polygon(band, crate::settings::mix(sheet, Color32::BLACK, 0.95), Stroke::NONE));
    let fold: Vec<egui::Pos2> = [r.right_bottom() - vec2(0.0, f), r.right_bottom() - vec2(f, f), r.right_bottom() - vec2(f, 0.0)].into_iter().map(|p| turned(p, c, a)).collect();
    painter.add(egui::Shape::convex_polygon(fold, crate::settings::mix(sheet, Color32::BLACK, 0.83), Stroke::NONE));
}

/// A little note for a chart card, sitting on its top edge (left of the pedigree's "..." button).
pub(crate) fn mark(painter: &egui::Painter, r: Rect, colour: u8) {
    painter.rect_filled(r.translate(vec2(0.6, 1.4)), 1.0, Color32::from_black_alpha(90));
    painter.rect_filled(r, 1.0, paper(colour));
    for k in 1..4 {
        let y = r.min.y + r.height() * (0.12 + 0.2 * k as f32);
        painter.line_segment([pos2(r.min.x + 2.5, y), pos2(r.max.x - 2.5, y)], Stroke::new(1.0_f32, INK.gamma_multiply(0.55)));
    }
}

/// How large the picture of cork is on the screen before it repeats.
const CORK: usize = 640;

/// The cork the notes are pinned to: a picture of its granules, repeated.
fn cork(ctx: &egui::Context) -> egui::TextureHandle {
    let key = egui::Id::new("cork");
    if let Some(t) = ctx.data(|d| d.get_temp::<egui::TextureHandle>(key)) {
        return t;
    }
    // drawn finely enough for a sharp (Retina) screen, and large enough not to look repeated
    const N: usize = CORK * 2;
    let mut seed = 0x9E37_79B9_u32;
    let mut rnd = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed
    };
    let base = [196f32, 152.0, 104.0];
    let mut px = vec![base; N * N];
    // granules from large to small, each an uneven rounded shape with soft edges, carried over
    // the edges so the picture repeats
    for (count, least, most, strength) in [(600, 9.0, 17.0, 13.0), (2100, 4.5, 9.0, 20.0), (6000, 2.0, 4.5, 26.0), (12000, 0.8, 2.0, 34.0)] {
        for _ in 0..count {
            let mut f = || (rnd() % 10_000) as f32 / 10_000.0;
            let (x, y) = (f() * N as f32, f() * N as f32);
            let r = least + f() * (most - least);
            let (squash, turn) = (0.55 + f() * 0.45, f() * std::f32::consts::TAU);
            let (w1, w2) = (f() * std::f32::consts::TAU, f() * std::f32::consts::TAU);
            // more dark crumbs than light ones; a few small ones are bark (large ones would show where
            // the picture repeats)
            let k = f();
            let tone = if k < 0.05 && most < 5.0 { [-70.0, -66.0, -55.0] } else { [(f() * 2.0 - 1.15) * strength; 3] };
            let (sin, cos) = turn.sin_cos();
            let reach = (r * 1.35).ceil() as i32 + 1;
            for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let (u, v) = (dx as f32 * cos + dy as f32 * sin, (dy as f32 * cos - dx as f32 * sin) / squash);
                    let d = (u * u + v * v).sqrt();
                    let a = v.atan2(u);
                    let edge = r * (1.0 + 0.16 * (3.0 * a + w1).sin() + 0.1 * (5.0 * a + w2).sin());
                    let cover = (edge - d + 0.5).clamp(0.0, 1.0);
                    if cover > 0.0 {
                        // lit from the top left
                        let light = 1.0 + 0.05 * (-(dx + dy) as f32 / r).clamp(-1.0, 1.0);
                        let p = &mut px[(y as i32 + dy).rem_euclid(N as i32) as usize * N + (x as i32 + dx).rem_euclid(N as i32) as usize];
                        for c in 0..3 {
                            p[c] += ((base[c] + tone[c]) * light - p[c]) * cover * 0.8;
                        }
                    }
                }
            }
        }
    }
    let img = egui::ColorImage { size: [N, N], pixels: px.iter().map(|c| Color32::from_rgb(c[0].clamp(0.0, 255.0) as u8, c[1].clamp(0.0, 255.0) as u8, c[2].clamp(0.0, 255.0) as u8)).collect() };
    let opt = egui::TextureOptions { wrap_mode: egui::TextureWrapMode::Repeat, ..egui::TextureOptions::LINEAR };
    let t = ctx.load_texture("cork", img, opt);
    ctx.data_mut(|d| d.insert_temp(key, t.clone()));
    t
}

/// What was done with a note.
#[derive(Clone, Copy, PartialEq)]
enum Did {
    Open,
    Close,
    Tick,
    Peel,
    Colour(u8),
    Todo,
    Notepad,
    Person(u32),
}

impl App {
    /// One note at `r`: drawn on the corkboard or flat, or larger while it is written on. Gives how
    /// far it was dragged, and whether it was just let go.
    fn sticky_note(&mut self, ui: &mut egui::Ui, r: Rect, id: u32, inside: Rect, place: Place, did: &mut Option<(u32, Did)>) -> (egui::Vec2, bool) {
        let tr = crate::i18n::tr;
        let Some(ix) = self.db.stickies.iter().position(|s| s.id == id) else { return (egui::Vec2::ZERO, false) };
        let s = self.db.stickies[ix].clone();
        let hand = crate::look::hand_family(ui.ctx());
        let who = s.person.filter(|p| self.db.people.contains_key(p));
        // on a corkboard they are pinned up, a little askew, and can be moved about
        let every = matches!(place, Place::Home | Place::Board);
        let pinned = every && self.settings.cork;
        if self.x.sticky_edit == Some(id) && self.x.sticky_at == place {
            // straight, larger, and kept inside what it is on
            let size = OPEN.min(inside.size());
            let min = pos2(r.min.x.min(inside.max.x - size.x).max(inside.min.x), r.min.y.min(inside.max.y - size.y).max(inside.min.y));
            let r = Rect::from_min_size(min, size);
            // the note takes the clicks that land on it, not what is under it
            let own = ui.interact(r, egui::Id::new(("sticky_open", id, place)), Sense::click_and_drag());
            paint_paper(ui.painter(), r, s.colour, 0.0, false);
            let mut sub = ui.new_child(egui::UiBuilder::new().max_rect(Rect::from_min_max(r.min + vec2(10.0, 17.0), r.max - vec2(10.0, 8.0))).layout(egui::Layout::top_down(egui::Align::Min)));
            let ui = &mut sub;
            ui.set_clip_rect(r.intersect(ui.clip_rect()));
            let v = ui.visuals_mut();
            *v = egui::Visuals::light();
            v.override_text_color = Some(INK);
            v.text_cursor.stroke.color = INK;
            v.widgets.inactive.weak_bg_fill = Color32::from_black_alpha(18);
            v.widgets.hovered.weak_bg_fill = Color32::from_black_alpha(34);
            v.widgets.active.weak_bg_fill = Color32::from_black_alpha(48);
            v.selection.bg_fill = Color32::from_rgb(160, 200, 245);
            v.extreme_bg_color = paper(s.colour);
            // the writing in the note's own hand, with the same formatting as other notes
            let changed = ui
                .scope(|ui| {
                    ui.style_mut().text_styles.insert(egui::TextStyle::Body, FontId::new(21.0, hand));
                    let e = crate::richnote::edit_sized(ui, egui::Id::new(("sticky_text", id)), &mut self.db.stickies[ix].text, 4, tr("Write a note..."), None, Some(r.height() - 59.0));
                    if self.x.sticky_focus {
                        e.response.request_focus();
                        self.x.sticky_focus = false;
                    }
                    e.response.changed()
                })
                .inner;
            if changed {
                self.dirty = true;
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                for (n, (name, c)) in COLOURS.iter().enumerate() {
                    let (d, resp) = ui.allocate_exact_size(vec2(17.0, 17.0), Sense::click());
                    let on = s.colour as usize == n;
                    ui.painter().circle(d.center(), 7.5, *c, Stroke::new(if on { 2.0_f32 } else { 1.0 }, INK.gamma_multiply(if on { 0.9 } else { 0.4 })));
                    crate::views::speak(&resp, crate::i18n::trv(name));
                    if resp.on_hover_text(crate::i18n::trv(name)).clicked() {
                        *did = Some((id, Did::Colour(n as u8)));
                    }
                }
                ui.menu_button(tr("More..."), |ui| self.sticky_menu(ui, &s, who, did));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add_space(12.0);
                    if ui.button(tr("Done")).on_hover_text(tr("Finish writing (Esc)")).clicked() {
                        *did = Some((id, Did::Close));
                    }
                });
            });
            // Esc, or a click anywhere else, puts it back
            let away = ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| !r.contains(p))) && !ui.memory(|m| m.any_popup_open());
            let layer = ui.input(|i| i.pointer.interact_pos()).and_then(|p| ui.ctx().layer_id_at(p));
            let on_menu = layer.is_some_and(|l| l.order == egui::Order::Foreground);
            if did.is_none() && ((away && !on_menu && !own.clicked()) || ui.input(|i| i.key_pressed(egui::Key::Escape))) {
                *did = Some((id, Did::Close));
            }
            return (egui::Vec2::ZERO, false);
        }
        let resp = ui.interact(r, egui::Id::new(("sticky", id, place)), Sense::click_and_drag()); // so that dragging a note never drags the window
        crate::views::speak(&resp, &crate::i18n::trf("Sticky note: {}", &["Sticky note: ", ""], std::slice::from_ref(&s.text)));
        let lifted = pinned && resp.dragged();
        let a = if lifted || !pinned { 0.0 } else { tilt(id) };
        let r2 = if lifted { r.translate(vec2(-2.0, -4.0)) } else { r };
        let c = r2.center();
        paint_paper(ui.painter(), r2, s.colour, a, s.done);
        // the writing, as much as fits
        let ink = if s.done { INK.gamma_multiply(0.6) } else { INK };
        let foot = who.is_some() && every;
        let job = crate::richnote::short_job(ui.ctx(), &s.text, &FontId::new(20.0, hand), ink, s.done, r2.width() - 20.0, if foot { 3 } else { 4 });
        let g = ui.fonts(|f| f.layout_job(job));
        let at = turned(r2.min + vec2(10.0, 17.0), c, a);
        ui.painter().add(egui::epaint::TextShape::new(at, g, ink).with_angle(a));
        // the box to tick it off, at the top right
        let tick = Rect::from_center_size(turned(pos2(r2.max.x - 13.0, r2.min.y + 13.0), c, a), vec2(13.0, 13.0));
        let hot = resp.hovered() || s.done;
        if hot {
            ui.painter().rect(tick, 2.0, Color32::from_white_alpha(130), Stroke::new(1.0_f32, INK.gamma_multiply(0.6)));
        }
        if s.done {
            let m = tick.center();
            ui.painter().add(egui::Shape::line(vec![m + vec2(-4.0, 0.0), m + vec2(-1.0, 3.5), m + vec2(4.5, -4.0)], Stroke::new(2.0_f32, INK)));
        }
        let t = ui.interact(tick.expand(4.0), egui::Id::new(("sticky_tick", id, place)), Sense::click());
        crate::views::speak(&t, if s.done { tr("Mark as not done") } else { tr("Mark as done") });
        if t.on_hover_text(if s.done { tr("Mark as not done") } else { tr("Mark as done") }).clicked() {
            *did = Some((id, Did::Tick));
        }
        if pinned {
            // the pin
            let p = turned(pos2(c.x, r2.min.y + 5.0), c, a);
            ui.painter().circle_filled(p + vec2(1.5, 2.5), 5.0, Color32::from_black_alpha(70));
            ui.painter().circle_filled(p, 5.0, Color32::from_rgb(196, 48, 44));
            ui.painter().circle_filled(p - vec2(1.5, 1.5), 1.7, Color32::from_white_alpha(170));
        }
        if every {
            // whose it is, to open their page
            if let Some(p) = who {
                let name = styled_name(&self.db.people[&p]);
                let mut job = egui::text::LayoutJob::simple_singleline(name, FontId::proportional(11.5), INK.gamma_multiply(0.85));
                job.wrap = egui::text::TextWrapping::truncate_at_width(r2.width() - 36.0);
                let g = ui.fonts(|f| f.layout_job(job));
                let min = pos2(r2.min.x + 10.0, r2.max.y - 21.0);
                let area = Rect::from_min_size(turned(min, c, a), g.size()).expand(3.0);
                let l = ui.interact(area, egui::Id::new(("sticky_who", id, place)), Sense::click());
                crate::views::speak(&l, tr("Open their page"));
                let k = INK.gamma_multiply(if l.hovered() { 1.0 } else { 0.8 });
                let mut shape = egui::epaint::TextShape::new(turned(min, c, a), g, k).with_angle(a);
                shape.underline = Stroke::new(if l.hovered() { 1.0_f32 } else { 0.0 }, k);
                ui.painter().add(shape);
                if l.on_hover_text(tr("Open their page")).on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
                    *did = Some((id, Did::Person(p)));
                }
            }
        }
        let moved = if lifted { resp.drag_delta() } else { egui::Vec2::ZERO };
        let let_go = resp.drag_stopped();
        if resp.clicked() {
            *did = Some((id, Did::Open));
        }
        resp.context_menu(|ui| {
            if ui.button(tr("Write on it")).clicked() {
                *did = Some((id, Did::Open));
                ui.close_menu();
            }
            self.sticky_menu(ui, &s, who, did);
        });
        if !lifted {
            resp.on_hover_cursor(if pinned { egui::CursorIcon::Grab } else { egui::CursorIcon::PointingHand }).on_hover_ui(|ui| {
                // the whole of a long note
                ui.set_max_width(320.0);
                ui.label(crate::richnote::to_plain(s.text.trim()));
                ui.label(RichText::new(if pinned { tr("Click to write on it, drag to move it, right-click for more.") } else { tr("Click to write on it, right-click for more.") }).small().weak());
            });
        }
        (moved, let_go)
    }

    /// What can be done with a note, from its menu.
    fn sticky_menu(&self, ui: &mut egui::Ui, s: &Sticky, who: Option<u32>, did: &mut Option<(u32, Did)>) {
        let tr = crate::i18n::tr;
        let some = !s.text.trim().is_empty();
        let mut item = |ui: &mut egui::Ui, on: bool, label: &str, d: Did| {
            if ui.add_enabled(on, egui::Button::new(label)).clicked() {
                *did = Some((s.id, d));
                ui.close_menu();
            }
        };
        item(ui, true, if s.done { tr("Mark as not done") } else { tr("Mark as done") }, Did::Tick);
        if let Some(p) = who {
            item(ui, true, tr("Open their page"), Did::Person(p));
        }
        ui.separator();
        item(ui, some && who.is_some(), tr("Turn into a research to-do"), Did::Todo);
        item(ui, some, tr("Turn into a notepad page"), Did::Notepad);
        ui.separator();
        item(ui, true, tr("Peel off (remove)"), Did::Peel);
    }

    fn sticky_do(&mut self, id: u32, d: Did, place: Place, act: &mut Option<Action>) {
        let tr = crate::i18n::tr;
        // writing on another note, or doing anything else, finishes the one being written on
        if self.x.sticky_edit.is_some_and(|e| e != id) || matches!(d, Did::Close) {
            self.sticky_finish();
        }
        self.x.sticky_repaint = true;
        match d {
            Did::Close => {}
            Did::Open => {
                self.x.sticky_edit = Some(id);
                self.x.sticky_at = place;
                self.x.sticky_focus = true;
            }
            Did::Tick => {
                if let Some(s) = self.db.stickies.iter_mut().find(|s| s.id == id) {
                    s.done = !s.done;
                    self.dirty = true;
                }
            }
            Did::Colour(c) => {
                if let Some(s) = self.db.stickies.iter_mut().find(|s| s.id == id) {
                    s.colour = c;
                    self.dirty = true;
                }
            }
            Did::Peel => {
                self.x.sticky_edit = None;
                self.db.stickies.retain(|s| s.id != id);
                self.dirty = true;
                self.status = tr("Sticky note removed. Undo brings it back.").to_string();
            }
            Did::Todo => {
                self.x.sticky_edit = None;
                if self.db.sticky_to_todo(id) {
                    self.dirty = true;
                    self.status = tr("The note is on their research to-do list now.").to_string();
                }
            }
            Did::Notepad => {
                self.x.sticky_edit = None;
                if let Some(p) = self.db.sticky_to_notepad(id) {
                    self.x.notepad_page = p;
                    self.x.notepad_open = crate::winframe::ask("notepad_open");
                    self.dirty = true;
                }
            }
            Did::Person(p) => *act = Some(Action::Open(p)),
        }
    }

    /// Finish writing. A note left empty is not kept.
    pub(crate) fn sticky_finish(&mut self) {
        if let Some(id) = self.x.sticky_edit.take() {
            let n = self.db.stickies.len();
            self.db.stickies.retain(|s| s.id != id || !s.text.trim().is_empty());
            if self.db.stickies.len() != n {
                self.dirty = true;
            }
        }
    }

    /// A new note, ready to write on.
    pub(crate) fn sticky_new(&mut self, person: Option<u32>, place: Place) {
        self.sticky_finish();
        self.x.sticky_at = place;
        self.x.sticky_edit = Some(self.db.sticky_add(person));
        self.x.sticky_repaint = true;
        self.x.sticky_focus = true;
        self.dirty = true;
    }

    /// Every note, to tick off: in rows, or on a corkboard to move them about.
    pub(crate) fn sticky_board(&mut self, ui: &mut egui::Ui, least: f32, place: Place, act: &mut Option<Action>) {
        let tr = crate::i18n::tr;
        let done = self.db.stickies.iter().filter(|s| s.done).count();
        ui.horizontal_wrapped(|ui| {
            if ui.button(tr("+ Sticky note")).on_hover_text(tr("A note of its own. To stick one on a person, use their page or right-click them.")).clicked() {
                self.sticky_new(None, place);
            }
            if done > 0 && ui.button(crate::i18n::trf("Take down the finished ones ({})", &["Take down the finished ones (", ")"], &[done.to_string()])).clicked() {
                self.sticky_finish();
                self.db.stickies.retain(|s| !s.done);
                self.dirty = true;
            }
            if self.settings.cork && self.db.stickies.iter().any(|s| s.board.is_some()) && ui.button(tr("Tidy up")).on_hover_text(tr("Puts the notes in rows")).clicked() {
                self.db.stickies.iter_mut().for_each(|s| s.board = None);
                self.dirty = true;
            }
            ui.menu_button(tr("Options"), |ui| {
                let c = ui.checkbox(&mut self.settings.cork, tr("Corkboard")).on_hover_text(tr("Pins the notes to a corkboard, where you can move them about"));
                let a = ui.checkbox(&mut self.settings.sticky_print, tr("Print them with a person's notes in reports"));
                let b = ui.checkbox(&mut self.settings.sticky_ged, tr("Put them in GEDCOM files, as private notes"));
                if a.changed() || b.changed() || c.changed() {
                    save_settings(&self.settings);
                }
                ui.label(RichText::new(tr("Finished notes, and notes not stuck on a person, are left out.")).small().weak());
            });
        });
        if !self.settings.cork {
            if self.db.stickies.is_empty() {
                ui.add_space(6.0);
                ui.label(RichText::new(tr("Nothing here yet. Notes you stick on people show here too.")).color(crate::settings::soft_text(ui)));
            } else {
                let mut v: Vec<&Sticky> = self.db.stickies.iter().collect();
                v.sort_by_key(|s| s.done);
                let ids: Vec<u32> = v.iter().map(|s| s.id).collect();
                self.sticky_rows(ui, &ids, place, act);
            }
            return;
        }
        let w = ui.available_width();
        let spots = layout(&self.db.stickies, w);
        let ids: Vec<u32> = self.db.stickies.iter().map(|s| s.id).collect();
        let mut h = spots.iter().map(|p| p.y + SIZE.y + 22.0).fold(least, f32::max);
        if let Some(i) = self.x.sticky_edit.filter(|_| self.x.sticky_at == place).and_then(|e| ids.iter().position(|x| *x == e)) {
            h = h.max(spots[i].y + OPEN.y + 14.0);
        }
        let (board, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let dark = ui.visuals().dark_mode;
        let tex = cork(ui.ctx());
        let uv = Rect::from_min_size(pos2(0.0, 0.0), board.size() / CORK as f32);
        ui.painter().add(egui::epaint::RectShape { rect: board, rounding: 4.0.into(), fill: if dark { Color32::from_gray(150) } else { Color32::WHITE }, stroke: Stroke::NONE, blur_width: 0.0, fill_texture_id: tex.id(), uv });
        ui.painter().rect_stroke(board.shrink(2.0), 4.0, Stroke::new(4.0_f32, if dark { Color32::from_rgb(78, 52, 32) } else { Color32::from_rgb(126, 86, 54) }));
        if ids.is_empty() {
            let c = if dark { Color32::from_rgb(28, 18, 10) } else { Color32::from_rgb(52, 32, 16) };
            let g = ui.painter().layout(tr("Nothing here yet. Notes you stick on people show here too.").to_string(), FontId::proportional(14.0), c, (w - 40.0).max(60.0));
            ui.painter().galley(board.center() - g.size() / 2.0, g, c);
            return;
        }
        let mut did: Option<(u32, Did)> = None;
        let mut last: Option<u32> = None;
        // the one being written on is drawn last, over the others
        let edit = self.x.sticky_edit;
        let order = (0..ids.len()).filter(|i| Some(ids[*i]) != edit).chain((0..ids.len()).filter(|i| Some(ids[*i]) == edit));
        for i in order {
            let r = Rect::from_min_size(board.min + spots[i].to_vec2(), SIZE);
            let (by, let_go) = self.sticky_note(ui, r, ids[i], board.shrink(6.0), place, &mut did);
            if by != egui::Vec2::ZERO {
                let p = spots[i] + by;
                self.db.stickies[i].board = Some([p.x.clamp(6.0, (w - SIZE.x - 6.0).max(6.0)), p.y.max(8.0)]);
            }
            if let_go {
                last = Some(ids[i]);
            }
        }
        if let Some(id) = last {
            // the one moved last is on top
            if let Some(i) = self.db.stickies.iter().position(|s| s.id == id) {
                let s = self.db.stickies.remove(i);
                self.db.stickies.push(s);
            }
            self.dirty = true;
        }
        if let Some((id, d)) = did {
            self.sticky_do(id, d, place, act);
        }
    }

    /// Notes side by side in rows, the one being written on over the others.
    fn sticky_rows(&mut self, ui: &mut egui::Ui, ids: &[u32], place: Place, act: &mut Option<Action>) {
        let step = SIZE + vec2(14.0, 16.0);
        let w = ui.available_width();
        let cols = (((w + 6.0) / step.x).floor() as usize).max(1);
        let edit = self.x.sticky_edit.filter(|_| self.x.sticky_at == place);
        let spot = |i: usize| vec2(4.0 + (i % cols) as f32 * step.x, 6.0 + (i / cols) as f32 * step.y);
        let mut h = ids.len().div_ceil(cols) as f32 * step.y + 6.0;
        if let Some(i) = edit.and_then(|e| ids.iter().position(|x| *x == e)) {
            h = h.max(spot(i).y + OPEN.y + 12.0);
        }
        let (area, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        let mut did = None;
        let order = (0..ids.len()).filter(|i| Some(ids[*i]) != edit).chain((0..ids.len()).filter(|i| Some(ids[*i]) == edit));
        for i in order {
            self.sticky_note(ui, Rect::from_min_size(area.min + spot(i), SIZE), ids[i], area.shrink(4.0), place, &mut did);
        }
        if let Some((id, d)) = did {
            self.sticky_do(id, d, place, act);
        }
    }

    /// A person's sticky notes among the notes on their page.
    pub(crate) fn stickies_in_notes(&mut self, ui: &mut egui::Ui, person: u32, act: &mut Option<Action>) {
        let tr = crate::i18n::tr;
        ui.add_space(8.0);
        let ids: Vec<u32> = self.db.stickies_of(person).iter().map(|s| s.id).collect();
        if !ids.is_empty() {
            self.sticky_rows(ui, &ids, Place::Page, act);
        }
        if ui.button(tr("+ Sticky note")).on_hover_text(tr("Sticks a note on this person. It shows here and on their cards in the charts.")).clicked() {
            self.sticky_new(Some(person), Place::Page);
        }
    }

    /// The mark on a chart card of someone with sticky notes: point at it to read them, click it
    /// to open them.
    pub(crate) fn sticky_mark(&self, ui: &mut egui::Ui, painter: &egui::Painter, card: Rect, id: u32, act: &mut Option<Action>) {
        if self.db.stickies.is_empty() {
            return;
        }
        let mine: Vec<&Sticky> = self.db.stickies_of(id).into_iter().filter(|s| !s.done).collect();
        let Some(first) = mine.first() else { return };
        let r = Rect::from_center_size(pos2(card.max.x - 44.0, card.min.y + 1.0), vec2(16.0, 16.0));
        let resp = ui.interact(r.expand(3.0), egui::Id::new(("sticky_mark", id, card.min.x as i32, card.min.y as i32)), Sense::click());
        mark(painter, r, first.colour);
        crate::views::speak(&resp, crate::i18n::tr("Sticky notes"));
        let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_ui(|ui| {
            ui.set_max_width(320.0);
            for s in &mine {
                ui.label(format!("\u{2022} {}", crate::richnote::to_plain(s.text.trim())));
            }
        });
        if resp.clicked() {
            *act = Some(Action::Stickies(id));
        }
    }

    /// One person's notes, from a chart or a right-click; or the whole board, larger.
    pub(crate) fn sticky_window(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        let tr = crate::i18n::tr;
        if std::mem::take(&mut self.x.sticky_repaint) {
            ctx.request_repaint();
        }
        if self.x.sticky_board_open {
            let mut open = true;
            crate::look::window_of("sticky_board_open", crate::look::wtitle(tr("Sticky notes"))).id(egui::Id::new("sticky_board")).open(&mut open).default_size([840.0, 560.0]).show(ctx, |ui| {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    let least = ui.available_height() - 40.0;
                    self.sticky_board(ui, least.max(260.0), Place::Board, act);
                });
            });
            if !open {
                self.sticky_finish();
                self.x.sticky_board_open = false;
            }
        }
        let Some(who) = self.x.sticky_for else { return };
        if !self.db.people.contains_key(&who) {
            self.x.sticky_for = None;
            return;
        }
        let mut open = true;
        let title = crate::i18n::trf("Sticky notes: {}", &["Sticky notes: ", ""], &[self.db.label(who)]);
        crate::look::window_of("sticky_for", crate::look::wtitle(&title)).id(egui::Id::new("sticky_person")).open(&mut open).default_size([500.0, 330.0]).show(ctx, |ui| {
            if ui.button(tr("+ Sticky note")).clicked() {
                self.sticky_new(Some(who), Place::Window);
            }
            let ids: Vec<u32> = self.db.stickies_of(who).iter().map(|s| s.id).collect();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.sticky_rows(ui, &ids, Place::Window, act));
        });
        if !open {
            self.sticky_finish();
            self.x.sticky_for = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Db {
        let mut db = Db::default();
        db.people.insert(7, Person { name: "Ann Lee".into(), given: "Ann".into(), surname: "Lee".into(), ..Default::default() });
        db.people.insert(8, Person { name: "Bob Lee".into(), given: "Bob".into(), surname: "Lee".into(), notes: "A farmer.".into(), ..Default::default() });
        for (p, t) in [(Some(7), "Check the\n1880 census"), (Some(8), "Ask Ruth"), (None, "Buy folders")] {
            let id = db.sticky_add(p);
            db.stickies.iter_mut().find(|s| s.id == id).unwrap().text = t.into();
        }
        db
    }

    #[test]
    fn notes_become_tasks_and_pages() {
        let mut db = tree();
        assert!(db.sticky_to_todo(1));
        assert_eq!(db.people[&7].todos[0].text, "Check the 1880 census");
        assert!(!db.sticky_to_todo(3), "it is not on a person");
        let pg = db.sticky_to_notepad(2).unwrap();
        assert_eq!(db.notepad.iter().find(|p| p.id == pg).unwrap().text, "@Bob Lee #8\nAsk Ruth");
        assert_eq!(crate::notepad::person_links("@Bob Lee #8\nAsk Ruth"), [8]);
        assert_eq!(db.stickies.len(), 1);
    }

    #[test]
    fn left_out_of_files_unless_asked_for_and_private_then() {
        let db = tree();
        assert!(!to_ged(&db).contains("Ask Ruth"));
        let with = to_ged(&db.clone().with_stickies(true));
        assert!(with.contains("~ Sticky note: Ask Ruth") && with.contains("~ Sticky note: Check the 1880 census"), "{with}");
        assert!(!with.contains("Buy folders"));
        // private lines are left off printouts, so for those they are ordinary ones
        let shown = db.clone().with_stickies(false);
        assert_eq!(shown.people[&8].notes, "A farmer.\nSticky note: Ask Ruth");
        let mut d = db;
        d.stickies[1].done = true;
        assert_eq!(d.with_stickies(false).people[&8].notes, "A farmer.");
    }

    #[test]
    fn they_follow_their_person_and_come_back_from_a_record() {
        let mut db = tree();
        db.stickies[0].board = Some([12.5, 40.0]);
        let txt = crate::familyrecord::family_record(&db);
        let (back, _) = crate::recordread::to_db(&txt).unwrap();
        assert_eq!(back.stickies, db.stickies, "{txt}");
        crate::gedcom::renumber(&mut db, &[8, 7]);
        let ann = *db.people.iter().find(|p| p.1.given == "Ann").unwrap().0;
        assert_eq!(db.stickies[0].person, Some(ann));
        let mut app = App::for_test(db);
        app.sel = Some(ann);
        app.delete();
        assert_eq!((app.db.stickies.len(), app.db.stickies[0].person), (3, None), "a deleted person's note stays on the board");
    }

    #[test]
    fn notes_not_placed_go_where_there_is_room() {
        let mut v = tree().stickies;
        let p = layout(&v, 500.0);
        assert!(p[0].x < p[1].x && p[1].x < p[2].x && p[0].y == p[2].y);
        // one put in the second place: the others go round it
        v[2].board = Some([p[1].x, p[1].y]);
        let q = layout(&v, 500.0);
        assert_eq!((q[0], q[1], q[2]), (p[0], p[2], p[1]));
        // a narrower board keeps them on it
        v[2].board = Some([900.0, 20.0]);
        assert!(layout(&v, 300.0).iter().all(|p| p.x + SIZE.x <= 300.0));
    }

    #[test]
    fn searching_finds_them() {
        let f = crate::searchall::search_everything(&tree(), "ruth");
        assert!(f.iter().any(|x| x.part == "Sticky note" && x.text.contains("Ask Ruth")));
    }

    #[test]
    fn they_draw_on_the_page_the_board_and_in_the_windows() {
        let mut app = App::for_test(tree());
        app.sel = Some(7);
        app.x.sticky_board_open = true;
        app.x.sticky_for = Some(8);
        let ctx = egui::Context::default();
        app.settings.person_tab = "notes".into();
        for (edit, at, cork) in [(None, Place::Home, false), (Some(1), Place::Page, true), (Some(2), Place::Window, false), (Some(3), Place::Board, true), (Some(3), Place::Board, false)] {
            app.x.sticky_edit = edit;
            app.x.sticky_at = at;
            app.settings.cork = cork;
            for v in [View::Person, View::Home, View::Pedigree] {
                app.view = v;
                let _ = ctx.run(egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0))), ..Default::default() }, |ctx| {
                    let mut act = None;
                    egui::CentralPanel::default().show(ctx, |ui| match v {
                        View::Person => app.person_view(ui, &mut act),
                        View::Home => app.home_view(ui, &mut act),
                        _ => app.pedigree(ui, &mut act),
                    });
                    app.sticky_window(ctx, &mut act);
                });
            }
        }
        // an empty note is not kept
        app.sticky_new(Some(7), Place::Page);
        app.sticky_finish();
        assert_eq!(app.db.stickies.len(), 3);
    }
}
