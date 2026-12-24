//! The Home tab, shown when the program opens (View > Open on the Home tab turns that off): the home person,
//! recent people, the research to-do list, "On this day" in the family, what to look for next, the changes
//! made today, and when the last backup was made with a Back up now button.

use super::*;

/// Someone's day and month from a date as typed ("13 NOV 1843", "Nov 13, 1843"), when it has both.
fn day_month(s: &str) -> Option<(u32, u32, Option<i32>)> {
    let up = s.to_uppercase();
    if ["BEF", "AFT", "ABT", "BET", "EST", "CAL", "FROM"].iter().any(|q| up.trim_start().starts_with(q)) {
        return None;
    }
    let (y, m, d) = crate::reports::parse_date(s);
    Some((d?, m?, y))
}

/// Today's day and month, and the year.
fn today_dmy() -> (u32, u32, i32) {
    let t = today();
    let p: Vec<i32> = t.split('-').filter_map(|x| x.parse().ok()).collect();
    if p.len() == 3 {
        (p[2] as u32, p[1] as u32, p[0])
    } else {
        (1, 1, 2000)
    }
}

/// One "On this day" line: who, what happened, the year and how long ago.
pub(crate) struct Anniversary {
    pub(crate) who: u32,
    pub(crate) what: &'static str,
    pub(crate) year: Option<i32>,
}

/// Births, marriages and deaths in the family on a day of the year.
pub(crate) fn on_this_day(db: &Db, day: u32, month: u32) -> Vec<Anniversary> {
    let mut out = Vec::new();
    for (id, p) in &db.people {
        for (date, what) in [(&p.bd, "born"), (&p.dd, "died")] {
            if let Some((d, m, y)) = day_month(date) {
                if d == day && m == month {
                    out.push(Anniversary { who: *id, what, year: y });
                }
            }
        }
    }
    for f in db.fams.values() {
        if let Some((d, m, y)) = day_month(&f.md) {
            if d == day && m == month {
                if let Some(h) = f.h.or(f.w) {
                    out.push(Anniversary { who: h, what: "married", year: y });
                }
            }
        }
    }
    out.sort_by_key(|a| a.year.unwrap_or(9999));
    out
}

/// Things worth looking for: direct ancestors of the home person with no parents entered (the ends of
/// the line), and people with facts but no sources. Each list is short.
pub(crate) fn suggestions(db: &Db, home: Option<u32>) -> (Vec<u32>, Vec<u32>) {
    let mut ends = Vec::new();
    if let Some(h) = home.filter(|h| db.people.contains_key(h)) {
        let ix = db.index();
        let mut todo = vec![(h, 0usize)];
        let mut seen = HashSet::new();
        while let Some((p, g)) = todo.pop() {
            if !seen.insert(p) || g > 12 {
                continue;
            }
            let (f, m) = db.parents_ix(&ix, p);
            if f.is_none() && m.is_none() {
                if p != h {
                    ends.push(p);
                }
            } else {
                todo.extend(f.map(|x| (x, g + 1)));
                todo.extend(m.map(|x| (x, g + 1)));
            }
        }
        ends.sort_by_key(|p| db.people.get(p).map(|x| crate::reports::parse_date(&x.bd).0.unwrap_or(9999)).unwrap_or(9999));
    }
    let mut unsourced: Vec<u32> = db.people.iter().filter(|(_, p)| p.sources.is_empty() && (!p.bd.is_empty() || !p.dd.is_empty())).map(|(k, _)| *k).collect();
    unsourced.sort_by_key(|k| db.people.get(k).map(|p| p.name.to_lowercase()).unwrap_or_default());
    (ends, unsourced)
}

impl App {
    /// How long ago the newest backup was made (looked up at most once a minute).
    fn last_backup_age(&mut self, now: f64) -> Option<u64> {
        if self.x.home_backup.0 == 0.0 || now - self.x.home_backup.0 > 60.0 {
            let bdir = data_dir().join("backups");
            let newest = list_backups(&bdir).into_iter().filter_map(|n| std::fs::metadata(bdir.join(n)).and_then(|m| m.modified()).ok()).max();
            self.x.home_backup = (now.max(0.001), newest);
        }
        self.x.home_backup.1.and_then(|t| t.elapsed().ok()).map(|d| d.as_secs())
    }

    /// The title of a Home card (with its count, where it has one).
    pub(crate) fn home_card_title(&self, key: &str) -> String {
        let tr = crate::i18n::tr;
        match key {
            "home" => tr("Home person").to_string(),
            "recent" => tr("Recent people").to_string(),
            "bookmarks" => tr("Bookmarks").to_string(),
            "today" => tr("On this day").to_string(),
            "todo" => {
                let n: usize = self.db.people.values().map(|p| p.todos.iter().filter(|t| !t.done).count()).sum();
                crate::i18n::trf("Research to-do list ({})", &["Research to-do list (", ")"], &[n.to_string()])
            }
            "stickies" => {
                let n = self.db.stickies.iter().filter(|s| !s.done).count();
                crate::i18n::trf("Sticky notes ({})", &["Sticky notes (", ")"], &[n.to_string()])
            }
            "next" => tr("What to look for next").to_string(),
            "glance" => tr("Your tree at a glance").to_string(),
            "check" => tr("Things to check").to_string(),
            "changes" => tr("Changes since the program opened").to_string(),
            _ => tr("Backup").to_string(),
        }
    }

    pub(crate) fn home_view(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        if self.settings.bg_home {
            self.paint_tab_picture(ui, true);
        }
        let tr = crate::i18n::tr;
        let now = ui.input(|i| i.time);
        let (_, edge, box_c, _, _, head, _) = self.chart_colors(ui);
        // plain text must read clearly on the cards, which are lighter than the page behind them
        let text = ui.visuals().text_color();
        if crate::settings::contrast(text, box_c) < 5.0 {
            let strong = ui.visuals().strong_text_color();
            ui.visuals_mut().widgets.noninteractive.fg_stroke.color = crate::settings::mix(strong, text, 0.6);
            ui.visuals_mut().widgets.noninteractive.weak_bg_fill = box_c;
        }
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            ui.add_space(6.0);
            let name = if !self.db.title.trim().is_empty() { self.db.title.trim().to_string() } else if self.settings.current_tree.is_empty() { tr("My family tree").to_string() } else { self.settings.current_tree.clone() };
            ui.horizontal(|ui| {
                ui.heading(RichText::new(name).size(24.0));
                ui.add_space(12.0);
                ui.label(
                    RichText::new(crate::i18n::trf(
                        "{} people, {} families, {} sources",
                        &["", " people, ", " families, ", " sources"],
                        &[self.db.people.len().to_string(), self.db.fams.len().to_string(), self.db.sources.len().to_string()],
                    ))
                    .color(head),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    self.home_customize(ui);
                });
            });
            ui.add_space(8.0);
            let wide = ui.available_width() > 900.0;
            let cols = if wide { 2 } else { 1 };
            // where each card was drawn, for dragging: (index in home_cards, column shown in, rect)
            let mut rects: Vec<(usize, usize, egui::Rect)> = Vec::new();
            let mut col_rects: Vec<egui::Rect> = vec![egui::Rect::NOTHING; cols];
            let drag_id = egui::Id::new("home_card_drag");
            let dragging: Option<usize> = ui.ctx().data(|d| d.get_temp(drag_id));
            let mut drag_now: Option<usize> = None;
            let mut drag_end = false;
            let mut fold_flip: Option<usize> = None;
            ui.columns(cols, |c| {
                for col in 0..cols {
                    let ui = &mut c[col];
                    let top = ui.cursor().min;
                    let order: Vec<usize> = (0..self.settings.home_cards.len()).filter(|i| {
                        let hc = &self.settings.home_cards[*i];
                        hc.on && (cols == 1 || hc.col as usize == col)
                    }).collect();
                    // one column: the left column's cards first, then the right's
                    let order: Vec<usize> = if cols == 1 { let mut o = order; o.sort_by_key(|i| self.settings.home_cards[*i].col); o } else { order };
                    for i in order {
                        let key = self.settings.home_cards[i].key.clone();
                        if key == "recent" && self.recent_people(2).into_iter().all(|k| Some(k) == self.db.home) {
                            continue; // nobody looked at yet
                        }
                        let folded = self.settings.home_cards[i].fold;
                        let title = self.home_card_title(&key);
                        let lifted = dragging == Some(i);
                        let r = egui::Frame::none()
                            .fill(if lifted { box_c.gamma_multiply(0.6) } else { box_c })
                            .stroke(edge)
                            .rounding(8.0)
                            .inner_margin(egui::Margin::same(12.0))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    let grip = ui.add(egui::Label::new(RichText::new("\u{2630}").size(13.0).color(crate::settings::soft_text(ui))).selectable(false).sense(Sense::drag()))
                                        .on_hover_cursor(egui::CursorIcon::Grab)
                                        .on_hover_text(tr("Drag to move this card"));
                                    if grip.dragged() {
                                        drag_now = Some(i);
                                    }
                                    if grip.drag_stopped() {
                                        drag_end = true;
                                    }
                                    let t = ui.add(egui::Label::new(RichText::new(title).strong().size(16.0)).selectable(false).sense(Sense::click()))
                                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                                        .on_hover_text(if folded { tr("Click to open this card") } else { tr("Click to fold this card") });
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let (r, chev) = ui.allocate_exact_size(egui::vec2(18.0, 18.0), Sense::click());
                                        crate::views::speak(&chev, if folded { tr("Open") } else { tr("Fold") });
                                        let chev = chev.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_text(if folded { tr("Open") } else { tr("Fold") });
                                        let c = if chev.hovered() { ui.visuals().strong_text_color() } else { crate::settings::soft_text(ui) };
                                        let (m, d) = (r.center(), if folded { 3.5 } else { -3.5 });
                                        ui.painter().line_segment([m + egui::vec2(-5.0, -d), m + egui::vec2(0.0, d)], Stroke::new(1.8_f32, c));
                                        ui.painter().line_segment([m + egui::vec2(0.0, d), m + egui::vec2(5.0, -d)], Stroke::new(1.8_f32, c));
                                        if chev.clicked() || t.clicked() {
                                            fold_flip = Some(i);
                                        }
                                    });
                                });
                                if !folded {
                                    ui.add_space(4.0);
                                    self.home_card_body(&key, ui, act, now, head);
                                }
                            });
                        rects.push((i, col, r.response.rect));
                        ui.add_space(10.0);
                    }
                    col_rects[col] = egui::Rect::from_min_max(top, egui::pos2(top.x + ui.available_width(), ui.cursor().min.y.max(top.y + 40.0)));
                }
            });
            if let Some(i) = fold_flip {
                self.settings.home_cards[i].fold = !self.settings.home_cards[i].fold;
                save_settings(&self.settings);
            }
            // dragging a card: show where it will land, and move it there when let go
            if let Some(i) = drag_now.or(dragging) {
                ui.ctx().data_mut(|d| d.insert_temp(drag_id, i));
                if let Some(p) = ui.ctx().pointer_latest_pos() {
                    let col = (0..cols).min_by(|a, b| {
                        let da = (col_rects[*a].center().x - p.x).abs();
                        let db = (col_rects[*b].center().x - p.x).abs();
                        da.total_cmp(&db)
                    }).unwrap_or(0);
                    // the card it goes before (None = the end of the column)
                    let before = rects.iter().filter(|(_, c, _)| *c == col).find(|(_, _, r)| p.y < r.center().y).map(|(k, _, r)| (*k, r.top()));
                    let y = before.map(|b| b.1 - 5.0).unwrap_or_else(|| rects.iter().filter(|(_, c, _)| *c == col).map(|(_, _, r)| r.bottom() + 5.0).fold(col_rects[col].top(), f32::max));
                    let x = col_rects[col].x_range();
                    ui.painter().hline(x, y, Stroke::new(3.0_f32, ui.visuals().selection.stroke.color));
                    if drag_end || !ui.input(|inp| inp.pointer.any_down()) {
                        ui.ctx().data_mut(|d| d.remove::<usize>(drag_id));
                        let mut v = self.settings.home_cards.clone();
                        if before.map(|b| b.0) != Some(i) {
                            let mut card = v.remove(i);
                            if cols == 2 {
                                card.col = col as u8;
                            }
                            match before.and_then(|(k, _)| v.iter().position(|c| c.key == self.settings.home_cards[k].key)) {
                                Some(at) => v.insert(at, card),
                                None => v.push(card),
                            }
                        }
                        if v != self.settings.home_cards {
                            self.settings.home_cards = v;
                            save_settings(&self.settings);
                        }
                    }
                }
            }
            ui.add_space(4.0);
            if ui.checkbox(&mut self.settings.start_home, tr("Open on this Home tab when the program starts")).changed() {
                save_settings(&self.settings);
            }
        });
    }

    /// The "Customize Home" button: which cards show, and putting them back as they came.
    fn home_customize(&mut self, ui: &mut egui::Ui) {
        let tr = crate::i18n::tr;
        let b = ui.button(tr("Customize Home"));
        let pop = egui::Id::new("home_customize");
        if b.clicked() {
            ui.memory_mut(|m| m.toggle_popup(pop));
        }
        egui::popup_below_widget(ui, pop, &b, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
            ui.set_min_width(240.0);
            ui.label(RichText::new(tr("Cards to show")).strong());
            let mut changed = false;
            for i in 0..self.settings.home_cards.len() {
                let key = self.settings.home_cards[i].key.clone();
                let title = self.home_card_title(&key);
                changed |= ui.checkbox(&mut self.settings.home_cards[i].on, title).changed();
            }
            ui.separator();
            ui.label(RichText::new(tr("Drag a card by \u{2630} to move it; click its title to fold it.")).size(12.0).color(crate::settings::soft_text(ui)));
            ui.horizontal(|ui| {
                if ui.button(tr("Open all")).clicked() {
                    self.settings.home_cards.iter_mut().for_each(|c| c.fold = false);
                    changed = true;
                }
                if ui.button(tr("Put back as it came")).clicked() {
                    self.settings.home_cards = default_home_cards();
                    changed = true;
                }
            });
            if changed {
                save_settings(&self.settings);
            }
        });
    }

    /// What one Home card holds.
    fn home_card_body(&mut self, key: &str, ui: &mut egui::Ui, act: &mut Option<Action>, now: f64, head: Color32) {
        let tr = crate::i18n::tr;
        let soft = crate::settings::soft_text(ui);
        let home = self.db.home.filter(|h| self.db.people.contains_key(h));
        match key {
            "home" => match home {
                Some(h) => {
                    self.mini_card(ui, h, "", false, act);
                    ui.horizontal_wrapped(|ui| {
                        for (v, l) in [(View::Pedigree, "Trees"), (View::Family, "Family"), (View::Descendants, "Descendants"), (View::Person, "Person")] {
                            if ui.button(crate::i18n::trv(l)).clicked() {
                                *act = Some(Action::Select(h));
                                self.view = v;
                                if v == View::Pedigree {
                                    self.settings.ped_mode = 0;
                                }
                            }
                        }
                    });
                }
                None => {
                    ui.label(RichText::new(tr("No home person yet. Choose one with Search > Home person...")).color(soft));
                }
            },
            "recent" => {
                // recent people, newest first (6, or up to 30 with Show more)
                let more = ui.ctx().data(|d| d.get_temp::<bool>(egui::Id::new("home_recent_more"))).unwrap_or(false);
                let all: Vec<u32> = self.recent_people(31).into_iter().filter(|k| Some(*k) != home).collect();
                for k in all.iter().take(if more { 30 } else { 6 }) {
                    self.mini_card(ui, *k, "", false, act);
                    ui.add_space(3.0);
                }
                if all.len() > 6 && ui.link(if more { tr("Show fewer") } else { tr("Show more") }).clicked() {
                    ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("home_recent_more"), !more));
                }
            }
            "bookmarks" => {
                let marks: Vec<u32> = self.db.bookmarks.iter().copied().filter(|k| self.db.people.contains_key(k)).collect();
                let sel = self.sel.filter(|s| self.db.people.contains_key(s));
                if marks.is_empty() {
                    ui.label(RichText::new(tr("People you want to come back to. Right-click anyone in a chart to bookmark them.")).color(soft));
                }
                for k in &marks {
                    self.mini_card(ui, *k, "", false, act);
                    ui.add_space(3.0);
                }
                if let Some(s) = sel {
                    let who = self.db.label(s);
                    let l = if self.db.bookmarks.contains(&s) { crate::i18n::trf("Remove the bookmark for {}", &["Remove the bookmark for ", ""], &[who]) } else { crate::i18n::trf("Bookmark {}", &["Bookmark ", ""], &[who]) };
                    if ui.small_button(l).clicked() {
                        *act = Some(Action::Bookmark(s));
                    }
                }
            }
            "today" => {
                let (d, m, y) = today_dmy();
                let days = on_this_day(&self.db, d, m);
                if days.is_empty() {
                    ui.label(RichText::new(tr("Nobody in the family was born, married or died on this day.")).color(soft));
                }
                for a in days.iter().take(10) {
                    let Some(p) = self.db.people.get(&a.who) else { continue };
                    ui.horizontal_wrapped(|ui| {
                        if ui.link(styled_name(p)).clicked() {
                            *act = Some(Action::Select(a.who));
                        }
                        let what = match a.what {
                            "born" => tr("was born"),
                            "married" => tr("was married"),
                            _ => tr("died"),
                        };
                        match a.year {
                            Some(yr) if yr <= y => {
                                ui.label(crate::i18n::trf("{} in {}, {} years ago", &["", " in ", ", ", " years ago"], &[what.to_string(), yr.to_string(), (y - yr).to_string()]));
                            }
                            _ => {
                                ui.label(what);
                            }
                        }
                    });
                }
            }
            "todo" => {
                let mut open: Vec<(u32, String, String)> = Vec::new();
                for (id, p) in &self.db.people {
                    for t in p.todos.iter().filter(|t| !t.done) {
                        open.push((*id, t.text.clone(), t.added.clone()));
                    }
                }
                open.sort_by(|a, b| b.2.cmp(&a.2));
                if open.is_empty() {
                    ui.label(RichText::new(tr("Nothing on the to-do list. Add one from a person's page, or send a line from the notepad (F10).")).color(soft));
                }
                for (id, text, _) in open.iter().take(8) {
                    ui.horizontal_wrapped(|ui| {
                        if ui.link(self.db.label(*id)).clicked() {
                            *act = Some(Action::Select(*id));
                        }
                        ui.label(RichText::new(text).color(soft));
                    });
                }
                if ui.button(tr("Open the to-do list (F8)")).clicked() {
                    self.x.todo_open = crate::winframe::ask("todo_open");
                }
            }
            "stickies" => {
                self.sticky_board(ui, 190.0, crate::sticky::Place::Home, act);
                ui.add_space(4.0);
                if ui.button(tr("Open in a window")).clicked() {
                    self.x.sticky_board_open = crate::winframe::ask("sticky_board_open");
                }
            }
            "next" => {
                let (ends, unsourced) = suggestions(&self.db, self.db.home);
                if !ends.is_empty() {
                    ui.label(crate::i18n::trf("Ends of the line: {} ancestors have no parents entered yet", &["Ends of the line: ", " ancestors have no parents entered yet"], &[ends.len().to_string()]));
                    ui.horizontal_wrapped(|ui| {
                        for k in ends.iter().take(6) {
                            if ui.link(self.db.label(*k)).clicked() {
                                *act = Some(Action::Select(*k));
                            }
                        }
                    });
                    ui.add_space(4.0);
                }
                if !unsourced.is_empty() {
                    ui.label(crate::i18n::trf("{} people have dates but no sources", &["", " people have dates but no sources"], &[unsourced.len().to_string()]));
                    ui.horizontal_wrapped(|ui| {
                        for k in unsourced.iter().take(6) {
                            if ui.link(self.db.label(*k)).clicked() {
                                *act = Some(Action::Select(*k));
                            }
                        }
                    });
                }
                if self.x.census_gaps.as_ref().map(|g| (g.0, g.1)) != Some((self.x.data_ver, self.db.home)) {
                    self.x.census_gaps = Some((self.x.data_ver, self.db.home, self.db.census_gaps(self.db.home)));
                }
                let gaps = self.x.census_gaps.as_ref().map(|g| g.2.as_slice()).unwrap_or_default();
                if !gaps.is_empty() {
                    let mut go = None;
                    ui.add_space(4.0);
                    ui.label(crate::i18n::trf("{} ancestors have censuses still to find", &["", " ancestors have censuses still to find"], &[gaps.len().to_string()]));
                    for (k, years) in gaps.iter().take(5) {
                        ui.horizontal(|ui| {
                            if ui.link(self.db.label(*k)).on_hover_text(tr("See what to look for on their page")).clicked() {
                                go = Some(*k);
                            }
                            ui.add(egui::Label::new(RichText::new(years.join(", ")).small().color(soft)).truncate());
                        });
                    }
                    if let Some(k) = go {
                        self.settings.person_tab = "research".to_string();
                        *act = Some(Action::Open(k));
                    }
                }
                let none = self.x.census_gaps.as_ref().is_none_or(|g| g.2.is_empty());
                if ends.is_empty() && unsourced.is_empty() && none {
                    ui.label(RichText::new(tr("Nothing stands out. Try the data checker (F7) for a closer look.")).color(soft));
                }
            }
            "glance" | "check" => {
                // the tree at a glance, and how many things the data checker would point out
                let gkey = (self.db.people.len(), self.last_json.len());
                if self.x.glance.as_ref().map(|g| g.0) != Some(gkey) {
                    self.x.glance = Some((gkey, glance(&self.db, self.db.home)));
                }
                let g = self.x.glance.as_ref().map(|g| g.1.clone()).unwrap_or_default();
                if key == "glance" {
                    egui::Grid::new("glance").num_columns(2).spacing([24.0, 4.0]).show(ui, |ui| {
                        for (l, n) in [(tr("People"), g.people), (tr("Families"), g.families), (tr("Places"), g.places), (tr("Sources"), g.sources), (tr("Photos and documents"), g.memories)] {
                            ui.label(l);
                            ui.label(RichText::new(n.to_string()).strong());
                            ui.end_row();
                        }
                        if g.generations > 1 {
                            ui.label(tr("Generations"));
                            ui.label(RichText::new(crate::i18n::trf("{} (from the home person back)", &["", " (from the home person back)"], &[g.generations.to_string()])).strong());
                            ui.end_row();
                        }
                    });
                } else {
                    if g.to_check == 0 {
                        ui.label(RichText::new(tr("The data checker finds nothing to look at.")).color(soft));
                    } else {
                        ui.label(crate::i18n::trf("The data checker finds {} things to look at, such as dates that cannot be right.", &["The data checker finds ", " things to look at, such as dates that cannot be right."], &[g.to_check.to_string()]));
                    }
                    if g.no_sources > 0 {
                        ui.label(crate::i18n::trf("{} people have no source yet.", &["", " people have no source yet."], &[g.no_sources.to_string()]));
                    }
                    if g.to_check > 0 && ui.button(tr("Open the data checker")).clicked() {
                        self.check_open = crate::winframe::ask("check_open");
                    }
                }
            }
            "changes" => {
                let labels: Vec<(String, std::time::Instant)> = self.undo.iter().rev().take(6).map(|s| (s.label.clone(), s.at)).collect();
                if labels.is_empty() {
                    ui.label(RichText::new(tr("No changes yet.")).color(soft));
                }
                for (l, at) in &labels {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(when_ago(*at)).small().color(head));
                        ui.label(if l.is_empty() { tr("A change") } else { l.as_str() });
                    });
                }
            }
            _ => {
                let age = self.last_backup_age(now);
                let text = match age {
                    None => tr("No backup made yet.").to_string(),
                    Some(s) if s < 60 => tr("Last backup just now.").to_string(),
                    Some(s) if s < 3600 => crate::i18n::trf("Last backup {} minutes ago.", &["Last backup ", " minutes ago."], &[(s / 60).to_string()]),
                    Some(s) if s < 86400 * 2 => crate::i18n::trf("Last backup {} hours ago.", &["Last backup ", " hours ago."], &[(s / 3600).to_string()]),
                    Some(s) => crate::i18n::trf("Last backup {} days ago.", &["Last backup ", " days ago."], &[(s / 86400).to_string()]),
                };
                ui.label(text);
                if ui.button(tr("Back up now")).clicked() {
                    self.backup_now(true);
                    self.x.home_backup.0 = 0.0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anniversaries_and_suggestions() {
        let mut db = crate::sample::sample_family();
        let id = *db.people.keys().next().unwrap();
        db.people.get_mut(&id).unwrap().bd = "13 NOV 1843".into();
        let hits = on_this_day(&db, 13, 11);
        assert!(hits.iter().any(|a| a.who == id && a.what == "born" && a.year == Some(1843)));
        db.people.get_mut(&id).unwrap().bd = "ABT 13 NOV 1843".into();
        assert!(!on_this_day(&db, 13, 11).iter().any(|a| a.who == id));
        let (ends, _) = suggestions(&db, db.home.or(Some(id)));
        assert!(ends.iter().all(|e| db.people.contains_key(e)));
        let mut app = App::for_test(db);
        app.view = View::Home;
        let ctx = egui::Context::default();
        for w in [700.0, 1400.0] {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(w, 900.0))), ..Default::default() };
            let _ = ctx.run(input, |ctx| {
                let mut act = None;
                egui::CentralPanel::default().show(ctx, |ui| app.home_view(ui, &mut act));
            });
        }
    }
}

/// The Home tab's summary of the tree: how big it is, how far back it goes, and how many
/// things the data checker would point out.
#[derive(Clone, Default)]
pub(crate) struct Glance {
    pub(crate) people: usize,
    pub(crate) families: usize,
    pub(crate) places: usize,
    pub(crate) sources: usize,
    pub(crate) memories: usize,
    /// Generations from the home person back to the furthest ancestor (1 = just them).
    pub(crate) generations: usize,
    pub(crate) no_sources: usize,
    pub(crate) to_check: usize,
}

pub(crate) fn glance(db: &Db, home: Option<u32>) -> Glance {
    let mut places: std::collections::HashSet<&str> = std::collections::HashSet::new();
    let mut memories = 0;
    let mut no_sources = 0;
    for p in db.people.values() {
        for pl in [p.bp.as_str(), p.dp.as_str()].into_iter().chain(p.events.iter().map(|e| e.place.as_str())) {
            if !pl.trim().is_empty() {
                places.insert(pl.trim());
            }
        }
        memories += p.media.len();
        // the same test as Family statistics: a source on the person or on any of their events
        if p.sources.is_empty() && p.events.iter().all(|e| e.cites.is_empty()) {
            no_sources += 1;
        }
    }
    for f in db.fams.values() {
        if !f.mp.trim().is_empty() {
            places.insert(f.mp.trim());
        }
        memories += f.media.len();
    }
    // generations back from the home person: the longest line of parents (each person counted
    // once, so a loop in the data cannot run forever)
    let mut generations = 0;
    if let Some(h) = home.filter(|h| db.people.contains_key(h)) {
        let mut level = vec![h];
        let mut seen = std::collections::HashSet::new();
        while !level.is_empty() && generations < 200 {
            generations += 1;
            let mut next = Vec::new();
            for id in level {
                if !seen.insert(id) {
                    continue;
                }
                let (f, m) = db.parents(id);
                next.extend(f);
                next.extend(m);
            }
            level = next;
        }
    }
    Glance { people: db.people.len(), families: db.fams.len(), places: places.len(), sources: db.sources.len(), memories, generations, no_sources, to_check: db.check().len() }
}

impl App {
    /// The people looked at lately, newest first (the one selected now first of all).
    pub(crate) fn recent_people(&self, max: usize) -> Vec<u32> {
        let mut out: Vec<u32> = Vec::new();
        for k in self.sel.iter().chain(self.back.iter().rev()) {
            if self.db.people.contains_key(k) && !out.contains(k) {
                out.push(*k);
            }
            if out.len() >= max {
                break;
            }
        }
        out
    }
}
