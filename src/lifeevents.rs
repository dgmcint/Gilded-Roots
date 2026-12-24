//! A person's life as one list of dated events, for the Facts tab (a list like Ancestry's) and
//! the Timeline tab (a line like FamilySearch's): their own facts and events, their marriages,
//! and, when asked for, family events in their lifetime (children born, a spouse, parent or
//! child dying).

use super::*;

/// One event in a person's life.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct LifeEvent {
    /// For putting them in order: the date as a number, or past every date when there is none.
    pub(crate) key: i64,
    pub(crate) year: Option<i32>,
    pub(crate) date: String,
    /// What happened ("Birth", "Marriage to"), already in the language in use; with `who`,
    /// their name follows.
    pub(crate) title: String,
    pub(crate) who: Option<u32>,
    pub(crate) place: String,
    /// The value and note of an event ("Farmer", "Living with parents").
    pub(crate) detail: String,
    /// The person's age then, when both years are known.
    pub(crate) age: Option<i32>,
    /// Something that happened to someone else in the family.
    pub(crate) family: bool,
    pub(crate) sources: usize,
    pub(crate) conf: String,
}

fn date_key(date: &str, n: usize) -> (i64, Option<i32>) {
    let (y, m, d) = parse_date(date);
    match y {
        Some(y) => (y as i64 * 400 + m.unwrap_or(0) as i64 * 32 + d.unwrap_or(0) as i64, Some(y)),
        None => (i64::MAX / 2 + n as i64, None),
    }
}

/// Pick by sex: the man's, the woman's or the other word.
fn word_for(sex: &str, m: &'static str, f: &'static str, other: &'static str) -> &'static str {
    match sex.trim() {
        "M" => m,
        "F" => f,
        _ => other,
    }
}

impl Db {
    /// A person's life in date order (undated ones last, in the order they were entered).
    pub(crate) fn life_events(&self, id: u32, family: bool) -> Vec<LifeEvent> {
        let Some(p) = self.people.get(&id) else { return Vec::new() };
        let by = parse_date(&p.bd).0;
        let dy = parse_date(&p.dd).0;
        let mut out: Vec<LifeEvent> = Vec::new();
        let mut push = |date: &str, place: &str, title: String, who: Option<u32>, detail: String, fam: bool, sources: usize, conf: String| {
            if date.trim().is_empty() && place.trim().is_empty() && detail.trim().is_empty() {
                return;
            }
            let n = out.len();
            let (key, year) = date_key(date, n);
            let age = match (by, year) {
                (Some(b), Some(y)) if y > b => Some(y - b),
                _ => None,
            };
            out.push(LifeEvent { key, year, date: date.trim().to_string(), title, who, place: place.trim().to_string(), detail: detail.trim().to_string(), age, family: fam, sources, conf });
        };
        let fx = |t: &str| p.fx.get(t).map(|e| (e.cites.len(), e.conf.clone())).unwrap_or_default();
        let (s, c) = fx("BIRT");
        push(&p.bd, &p.bp, crate::i18n::tr("Birth").into(), None, String::new(), false, s, c);
        let (s, c) = fx("CHR");
        push(&p.chd, &p.chp, if p.chtag == "BAPM" { crate::i18n::tr("Baptism") } else { crate::i18n::tr("Christening") }.into(), None, String::new(), false, s, c);
        let (s, c) = fx("DEAT");
        let cause = p.cause_of_death().trim();
        let cause = if cause.is_empty() { String::new() } else { crate::i18n::trf("Cause: {}", &["Cause: ", ""], &[cause.to_string()]) };
        push(&p.dd, &p.dp, crate::i18n::tr("Death").into(), None, cause, false, s, c);
        let (s, c) = fx("BURI");
        push(&p.bud, &p.bup, crate::i18n::tr("Burial").into(), None, String::new(), false, s, c);
        for e in &p.events {
            if e.kind == "Number of marriages" && e.val.trim() == "0" {
                push(&e.date, &e.place, crate::i18n::tr("Marriage").into(), None, crate::i18n::tr("Never married").into(), false, e.cites.len(), e.conf.clone());
                continue;
            }
            let kind = if e.kind.trim().is_empty() { crate::i18n::tr("Other").to_string() } else { crate::i18n::tr_dyn(e.kind.trim()) };
            let detail = [e.val.trim(), e.note.trim()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" \u{00b7} ");
            push(&e.date, &e.place, kind, None, detail, false, e.cites.len(), e.conf.clone());
        }
        // within their lifetime (a family event before birth or after death is left out)
        let in_life = |y: Option<i32>| match y {
            Some(y) => by.is_none_or(|b| y >= b) && dy.is_none_or(|d| y <= d),
            None => false,
        };
        for fid in self.fams_of(id) {
            let Some(f) = self.fams.get(&fid) else { continue };
            let sp = if f.h == Some(id) { f.w } else { f.h };
            let sp = sp.filter(|s| self.people.contains_key(s));
            push(&f.md, &f.mp, if sp.is_some() { crate::i18n::tr("Marriage to").into() } else { crate::i18n::tr("Marriage").into() }, sp, String::new(), false, f.cites.len() + f.mx.cites.len(), f.mx.conf.clone());
            if !family {
                continue;
            }
            if let Some(s) = sp {
                let q = &self.people[&s];
                if in_life(parse_date(&q.dd).0) {
                    push(&q.dd, &q.dp, word_for(&p.sex, crate::i18n::tr("Death of wife"), crate::i18n::tr("Death of husband"), crate::i18n::tr("Death of spouse")).to_string(), Some(s), String::new(), true, 0, String::new());
                }
            }
            for k in &f.kids {
                let Some(c) = self.people.get(k) else { continue };
                if in_life(parse_date(&c.bd).0) {
                    push(&c.bd, &c.bp, word_for(&c.sex, crate::i18n::tr("Birth of son"), crate::i18n::tr("Birth of daughter"), crate::i18n::tr("Birth of child")).to_string(), Some(*k), String::new(), true, 0, String::new());
                }
                if in_life(parse_date(&c.dd).0) {
                    push(&c.dd, &c.dp, word_for(&c.sex, crate::i18n::tr("Death of son"), crate::i18n::tr("Death of daughter"), crate::i18n::tr("Death of child")).to_string(), Some(*k), String::new(), true, 0, String::new());
                }
            }
        }
        if family {
            let (f, m) = self.parents(id);
            for par in [f, m].into_iter().flatten() {
                let Some(q) = self.people.get(&par) else { continue };
                if in_life(parse_date(&q.dd).0) {
                    push(&q.dd, &q.dp, word_for(&q.sex, crate::i18n::tr("Death of father"), crate::i18n::tr("Death of mother"), crate::i18n::tr("Death of parent")).to_string(), Some(par), String::new(), true, 0, String::new());
                }
            }
        }
        out.sort_by_key(|e| e.key);
        out
    }
}

impl App {
    /// Life events without the LDS ordinances when those are turned off in Settings.
    fn shown_events(&self, mut evs: Vec<LifeEvent>) -> Vec<LifeEvent> {
        if !self.settings.show_lds {
            let hide: Vec<String> = EVENT_KINDS.iter().filter(|k| k.starts_with("LDS ")).map(|k| crate::i18n::tr_dyn(k).to_string()).collect();
            evs.retain(|e| !hide.contains(&e.title));
        }
        evs
    }

    /// The Facts tab's list of a person's life, like Ancestry's: the year and their age on the
    /// left; what happened, the date and place, and any note in the middle; sources on the right.
    /// Family events are quieter, with the other person's name to click.
    pub(crate) fn life_list(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32) {
        ui.horizontal(|ui| {
            ui.label(RichText::new(crate::i18n::tr("Life events")).size(17.0).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.checkbox(&mut self.settings.facts_family, crate::i18n::tr("Show family events")).on_hover_text(crate::i18n::tr("Children born, and a spouse, parent or child dying, in this person's lifetime")).changed() {
                    save_settings(&self.settings);
                }
            });
        });
        let evs = self.shown_events(self.db.life_events(id, self.settings.facts_family));
        if evs.is_empty() {
            ui.separator();
            ui.label(RichText::new(crate::i18n::tr("No dates or places yet. Press Edit to add them.")).italics().weak());
            return;
        }
        let weak = ui.visuals().weak_text_color();
        let line = ui.visuals().widgets.noninteractive.bg_stroke;
        for e in &evs {
            let top = ui.cursor().min.y;
            let (l, r) = (ui.max_rect().min.x, ui.max_rect().max.x);
            ui.painter().hline(l..=r, top, line);
            ui.add_space(8.0);
            ui.horizontal_top(|ui| {
                // the year and age
                ui.allocate_ui_with_layout(vec2(64.0, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(64.0);
                    ui.label(RichText::new(e.year.map(|y| y.to_string()).unwrap_or_else(|| "\u{2014}".into())).size(18.0).strong());
                    if let Some(a) = e.age {
                        ui.label(RichText::new(crate::i18n::trf("Age {}", &["Age "], &[a.to_string()])).small().color(weak));
                    }
                });
                let mid = (ui.available_width() - 96.0).max(140.0);
                ui.allocate_ui_with_layout(vec2(mid, 0.0), egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_width(mid);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        let t = e.title.as_str();
                        if e.family {
                            ui.label(RichText::new(t).size(15.0).color(weak));
                        } else {
                            ui.label(RichText::new(t).size(15.0).strong());
                        }
                        if let Some(w) = e.who {
                            if ui.link(RichText::new(self.db.label(w)).size(15.0)).clicked() {
                                *act = Some(Action::Select(w));
                            }
                        }
                    });
                    let mut when = Vec::new();
                    if !e.date.is_empty() {
                        when.push(show_date(&e.date));
                    }
                    if !e.place.is_empty() {
                        when.push(e.place.clone());
                    }
                    if !when.is_empty() {
                        ui.add(egui::Label::new(RichText::new(when.join("  \u{00b7}  ")).size(13.5).color(weak)).wrap());
                    }
                    if !e.detail.is_empty() {
                        ui.add(egui::Label::new(RichText::new(&e.detail).size(13.5)).wrap());
                    }
                });
                ui.with_layout(egui::Layout::top_down(egui::Align::Max), |ui| {
                    if e.sources > 0 {
                        ui.label(RichText::new(crate::i18n::trf("{} source(s)", &["", " source(s)"], &[e.sources.to_string()])).small().color(weak));
                    }
                    conf_badge(ui, &e.conf);
                });
            });
            ui.add_space(8.0);
        }
    }

    /// The Timeline tab's "Their life", like FamilySearch's: the events down a line, the person's
    /// own with a solid dot and family events with a hollow one, the year and age beside each,
    /// and historical events (when chosen) in faint text between them.
    pub(crate) fn life_line(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32) {
        let Some(p) = self.db.people.get(&id).cloned() else { return };
        ui.horizontal(|ui| {
            ui.label(RichText::new(crate::i18n::tr("Timeline")).size(17.0).strong());
            if ui.checkbox(&mut self.settings.show_history, crate::i18n::tr("with historical events")).changed() {
                save_settings(&self.settings);
            }
        });
        ui.separator();
        let evs = self.shown_events(self.db.life_events(id, true));
        if evs.is_empty() {
            ui.label(RichText::new(crate::i18n::tr("Add dates to see a timeline.")).italics().weak());
            return;
        }
        // (year, event) or (year, historical text), in order; the history goes before the
        // person's own events of the same year
        enum Row<'a> {
            Ev(&'a LifeEvent),
            Hist(String),
        }
        let mut rows: Vec<(i64, u8, Row)> = evs.iter().map(|e| (e.key, 1u8, Row::Ev(e))).collect();
        if self.settings.show_history {
            for (y, t) in self.history_for(&p) {
                rows.push((y as i64 * 400, 0, Row::Hist(t)));
            }
        }
        rows.sort_by_key(|r| (r.0, r.1));
        let v = ui.visuals().clone();
        let weak = v.weak_text_color();
        let accent = v.hyperlink_color;
        let (yw, gap) = (78.0f32, 40.0f32);
        let x0 = ui.cursor().min.x;
        let lx = x0 + yw + gap / 2.0;
        // the line goes behind the dots: keep its place in the drawing before them
        let line_slot = ui.painter().add(egui::Shape::Noop);
        let mut first_y: Option<f32> = None;
        let mut last_y = 0.0f32;
        let n = rows.len();
        for (i, (_, _, row)) in rows.iter().enumerate() {
            let top = ui.cursor().min.y;
            ui.horizontal_top(|ui| {
                ui.allocate_ui_with_layout(vec2(yw, 0.0), egui::Layout::top_down(egui::Align::Max), |ui| {
                    ui.set_width(yw);
                    if let Row::Ev(e) = row {
                        ui.label(RichText::new(e.year.map(|y| y.to_string()).unwrap_or_else(|| "\u{2014}".into())).size(17.0).strong());
                        if let Some(a) = e.age {
                            ui.label(RichText::new(crate::i18n::trf("Age {}", &["Age "], &[a.to_string()])).small().color(weak));
                        }
                    }
                });
                ui.add_space(gap);
                match row {
                    Row::Hist(t) => {
                        ui.add(egui::Label::new(RichText::new(t.as_str()).italics().size(13.0).color(weak)).wrap());
                    }
                    Row::Ev(e) => {
                        let w = (ui.available_width() - 28.0).min(620.0);
                        egui::Frame::none().fill(v.faint_bg_color).stroke(v.widgets.noninteractive.bg_stroke).rounding(6.0).inner_margin(egui::Margin::symmetric(12.0, 7.0)).show(ui, |ui| ui.vertical(|ui| {
                            ui.set_width(w);
                            ui.horizontal_wrapped(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let t = e.title.as_str();
                                if e.family {
                                    ui.label(RichText::new(t).color(weak));
                                } else {
                                    ui.label(RichText::new(t).strong());
                                }
                                if let Some(w) = e.who {
                                    if ui.link(self.db.label(w)).clicked() {
                                        *act = Some(Action::Select(w));
                                    }
                                }
                            });
                            let mut when = Vec::new();
                            if !e.date.is_empty() {
                                when.push(show_date(&e.date));
                            }
                            if !e.place.is_empty() {
                                when.push(e.place.clone());
                            }
                            if !e.detail.is_empty() {
                                when.push(e.detail.clone());
                            }
                            if !when.is_empty() {
                                ui.add(egui::Label::new(RichText::new(when.join("  \u{00b7}  ")).size(13.0).color(weak)).wrap());
                            }
                        }));
                    }
                }
            });
            // the dot on the line, level with the first line of the card
            let cy = top + 14.0;
            match row {
                Row::Ev(e) if e.family => {
                    ui.painter().circle(pos2(lx, cy), 4.5, v.extreme_bg_color, Stroke::new(2.0_f32, weak));
                }
                Row::Ev(_) => {
                    ui.painter().circle_filled(pos2(lx, cy), 6.0, accent);
                }
                Row::Hist(_) => {}
            }
            // the line runs from the first event to the last row, history included
            if matches!(row, Row::Ev(_)) {
                first_y.get_or_insert(cy);
            }
            last_y = cy;
            if i + 1 < n {
                ui.add_space(8.0);
            }
        }
        if let Some(fy) = first_y {
            let st = Stroke::new(2.0_f32, v.widgets.noninteractive.bg_stroke.color.gamma_multiply(1.6));
            ui.painter().set(line_slot, egui::Shape::line_segment([pos2(lx, fy), pos2(lx, last_y.max(fy))], st));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_life_in_order_with_family_events_in_its_span() {
        let mut db = Db::default();
        let p = |given: &str, sex: &str, bd: &str, dd: &str| Person { given: given.into(), surname: "Lee".into(), sex: sex.into(), bd: bd.into(), dd: dd.into(), ..Default::default() };
        db.people.insert(1, p("Tom", "M", "1900", "1970"));
        db.people.insert(2, p("Ann", "F", "1902", "1960"));
        db.people.insert(3, p("Sam", "M", "1925", ""));
        db.people.insert(4, p("Joe", "M", "1870", "1950"));
        // died before Tom was born: not one of his life's events
        db.people.insert(5, p("May", "F", "1872", "1899"));
        db.people.get_mut(&1).unwrap().events.push(Event { kind: "Occupation".into(), date: "1930".into(), val: "Farmer".into(), ..Default::default() });
        db.fams.insert(10, Family { h: Some(1), w: Some(2), md: "1922".into(), kids: vec![3], ..Default::default() });
        db.fams.insert(11, Family { h: Some(4), w: Some(5), kids: vec![1], ..Default::default() });
        let ev = db.life_events(1, true);
        let years: Vec<i32> = ev.iter().filter_map(|e| e.year).collect();
        assert_eq!(years, vec![1900, 1922, 1925, 1930, 1950, 1960, 1970], "{ev:#?}");
        let marriage = &ev[1];
        assert_eq!((marriage.who, marriage.age, marriage.family), (Some(2), Some(22), false));
        assert_eq!((ev[2].who, ev[2].family), (Some(3), true), "the son's birth is a family event");
        assert_eq!(ev[3].detail, "Farmer");
        assert_eq!(ev[4].who, Some(4), "his father's death");
        assert_eq!(ev[5].who, Some(2), "his wife's death");
        assert!(ev[0].age.is_none(), "no age at birth");
        // without family events: his own and his marriage
        let own: Vec<i32> = db.life_events(1, false).iter().filter_map(|e| e.year).collect();
        assert_eq!(own, vec![1900, 1922, 1930, 1970]);
    }
}
