//! The Person list: everyone in one sortable, filterable table, like a spreadsheet.

use super::*;
use egui_extras::{Column, TableBuilder};

/// Every column of the People tab: what it is, its title, its starting width and its kind (a
/// number into COL_KINDS). Settings keep their places in this list, so add new ones at the end.
pub(crate) const ALL_COLS: [(Col, &str, f32, u8); 34] = [
    (Col::Id, "ID", 60.0, 0),
    (Col::Name, "Name", 220.0, 0),
    (Col::Sex, "Sex", 40.0, 0),
    (Col::Born, "Born", 110.0, 1),
    (Col::BornIn, "Birthplace", 200.0, 1),
    (Col::Died, "Died", 110.0, 1),
    (Col::DiedIn, "Place of death", 200.0, 1),
    (Col::Sources, "Sources", 64.0, 5),
    (Col::Photos, "Photos", 60.0, 5),
    (Col::Tasks, "Tasks", 50.0, 5),
    (Col::Surname, "Surname", 130.0, 0),
    (Col::Given, "Given name(s)", 150.0, 0),
    (Col::Living, "Living", 60.0, 0),
    (Col::Chr, "Christened", 110.0, 1),
    (Col::ChrIn, "Christening place", 200.0, 1),
    (Col::Buried, "Buried", 110.0, 1),
    (Col::BuriedIn, "Burial place", 200.0, 1),
    (Col::AgeDied, "Age at death", 112.0, 1),
    (Col::Cause, "Cause of death", 150.0, 1),
    (Col::Job, "Occupation", 150.0, 1),
    (Col::Spouses, "Spouses", 200.0, 2),
    (Col::Married, "Married", 110.0, 2),
    (Col::MarriedIn, "Marriage place", 200.0, 2),
    (Col::Kids, "Children", 70.0, 2),
    (Col::Lds, "Ordinances", 90.0, 3),
    (Col::LdsB, "LDS baptism", 110.0, 3),
    (Col::LdsC, "LDS confirmation", 110.0, 3),
    (Col::LdsE, "LDS endowment", 110.0, 3),
    (Col::LdsP, "Sealed to parents", 110.0, 3),
    (Col::LdsS, "Sealed to spouse", 110.0, 3),
    (Col::Address, "Address", 200.0, 4),
    (Col::Phone, "Phone", 110.0, 4),
    (Col::Email, "Email", 160.0, 4),
    (Col::Web, "Web page", 160.0, 4),
];

/// How many of them, from the first, show until the user chooses.
const USUAL: usize = 10;

pub(crate) const COL_KINDS: [&str; 6] = ["General", "Events", "Marriage", "LDS ordinances", "Contact details", "Research"];

/// The columns to show, in order: the saved choice (numbers into ALL_COLS), or the usual ones.
/// The name is always shown.
pub(crate) fn shown_cols(saved: &[u8]) -> Vec<usize> {
    let mut v: Vec<usize> = saved.iter().map(|i| *i as usize).filter(|i| *i < ALL_COLS.len()).collect();
    v.dedup();
    if v.is_empty() {
        return (0..USUAL).collect();
    }
    if !v.contains(&1) {
        v.insert(0, 1);
    }
    v
}

/// One column as it is shown: what it is, its title and its starting width.
pub(crate) type ShownCol = (Col, String, f32);

/// The columns shown: those chosen from the list (the ordinances only while those are turned on in
/// Settings), then the user's own fact types.
pub(crate) fn columns(s: &Settings) -> Vec<ShownCol> {
    let mut v: Vec<ShownCol> = shown_cols(&s.table_cols).into_iter().map(|i| &ALL_COLS[i]).filter(|c| c.3 != 3 || s.show_lds).map(|c| (c.0, crate::i18n::trv(c.1).to_string(), c.2)).collect();
    v.extend(s.table_own.iter().enumerate().take(200).map(|(i, k)| (Col::Own(i as u8), crate::i18n::tr_dyn(k), 160.0)));
    v
}

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Col {
    #[default]
    Name,
    Id,
    Sex,
    Born,
    BornIn,
    Died,
    DiedIn,
    Sources,
    Photos,
    Tasks,
    Surname,
    Given,
    Living,
    Chr,
    ChrIn,
    Buried,
    BuriedIn,
    AgeDied,
    Cause,
    Job,
    Spouses,
    Married,
    MarriedIn,
    Kids,
    Lds,
    LdsB,
    LdsC,
    LdsE,
    LdsP,
    LdsS,
    Address,
    Phone,
    Email,
    Web,
    /// One of the user's own fact types (a number into `Settings::table_own`).
    Own(u8),
}

/// What a cell sorts by. Empty cells come last whichever way the column is sorted.
#[derive(Clone, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Key {
    Num(i64),
    Text(String, String),
    Empty,
}

fn compare(a: &Key, b: &Key, down: bool) -> std::cmp::Ordering {
    match (a, b) {
        (Key::Empty, _) | (_, Key::Empty) => a.cmp(b),
        _ if down => b.cmp(a),
        _ => a.cmp(b),
    }
}

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Only {
    #[default]
    All,
    NoBirth,
    NoSources,
    OpenTasks,
    Living,
    Bookmarked,
    Doubtful,
    /// The people in a saved group (which one is `table_group`)
    Group,
}

pub struct Row {
    pub id: u32,
    pub name: String,
    pub sex: &'static str,
    pub born: String,
    pub born_in: String,
    pub died: String,
    pub died_in: String,
    pub sources: usize,
    pub photos: usize,
    pub tasks: usize,
    /// The cells of the columns chosen beyond the usual ones, in the order of `extra_cols`.
    pub more: Vec<String>,
}

/// What the Person list's rows depend on, besides the tree itself.
pub(crate) type TableKey = (u64, String, Only, usize, Vec<(Col, bool)>, Vec<Col>);

fn date_key(s: &str) -> Key {
    let (y, m, d) = parse_date(s);
    match y {
        Some(y) => Key::Num(y as i64 * 10000 + m.unwrap_or(0) as i64 * 100 + d.unwrap_or(0) as i64),
        None => Key::Empty,
    }
}

fn text_key(s: &str) -> Key {
    let s = s.trim();
    if s.is_empty() { Key::Empty } else { Key::Text(s.to_lowercase(), String::new()) }
}

fn is_usual(c: Col) -> bool {
    ALL_COLS[..USUAL].iter().any(|x| x.0 == c)
}

/// What one of the columns beyond the usual ones says, and what it sorts by.
fn more_cell(db: &Db, own: &[String], id: u32, p: &Person, c: Col) -> (String, Key) {
    let text = |s: &str| (s.trim().to_string(), text_key(s));
    let date = |s: &str| (show_date(s), date_key(s));
    let lds = |k: &str| {
        let e = if k == "LDS spouse sealing" {
            db.fams_of(id).iter().filter_map(|f| db.fams.get(f)).flat_map(|f| f.events.iter()).find(|e| e.kind == k && crate::lists::ordinance_done(e)).cloned()
        } else {
            p.events.iter().find(|e| e.kind == k && crate::lists::ordinance_done(e)).cloned()
        };
        match e {
            Some(e) if !e.date.trim().is_empty() => (show_date(&e.date), date_key(&e.date)),
            // done, with no date: the temple or status
            Some(e) => {
                let t = [&e.temp, &e.stat, &e.place].into_iter().find(|s| !s.trim().is_empty()).cloned().unwrap_or_default();
                (t, Key::Num(0))
            }
            None => (String::new(), Key::Empty),
        }
    };
    let married = || db.fams_of(id).into_iter().filter_map(|f| db.fams.get(&f)).find(|f| !f.md.trim().is_empty() || !f.mp.trim().is_empty());
    match c {
        Col::Surname => text(&p.surname),
        Col::Given => text(&p.given),
        Col::Living => if p.living { text(crate::i18n::tr("Living")) } else { text("") },
        Col::Chr => date(&p.chd),
        Col::ChrIn => text(&p.chp),
        Col::Buried => date(&p.bud),
        Col::BuriedIn => text(&p.bup),
        Col::AgeDied => match crate::personmore::age_on(&p.bd, &p.dd) {
            Some(a) => (crate::personmore::age_words(a), Key::Num(a.0 as i64)),
            None => text(""),
        },
        Col::Cause => text(p.cause_of_death()),
        Col::Job => text(p.event_value("Occupation")),
        Col::Spouses => {
            let v = db.spouses(id);
            if v.is_empty() && p.never_married() {
                return text(crate::i18n::tr("Never married"));
            }
            text(&v.iter().map(|s| styled_name(&db.people[s])).collect::<Vec<_>>().join("; "))
        }
        Col::Married => date(married().map_or("", |f| f.md.as_str())),
        Col::MarriedIn => text(married().map_or("", |f| f.mp.as_str())),
        Col::Kids => match db.children_of(id).len() {
            0 => text(""),
            n => (n.to_string(), Key::Num(n as i64)),
        },
        Col::Lds => {
            let l = db.lds_letters(id);
            let n = l.chars().filter(|c| c.is_ascii_alphabetic()).count();
            if n == 0 { text("") } else { (l, Key::Num(n as i64)) }
        }
        Col::LdsB => lds("LDS baptism"),
        Col::LdsC => lds("LDS confirmation"),
        Col::LdsE => lds("LDS endowment"),
        Col::LdsP => lds("LDS child sealing"),
        Col::LdsS => lds("LDS spouse sealing"),
        Col::Address => text(&p.contact.addr.split_whitespace().collect::<Vec<_>>().join(" ")),
        Col::Phone => text(&p.contact.phone),
        Col::Email => text(&p.contact.email),
        Col::Web => text(&p.contact.url),
        Col::Own(i) => {
            let Some(k) = own.get(i as usize) else { return text("") };
            let v: Vec<String> = p.events.iter().filter(|e| e.kind == *k).map(|e| [e.val.trim().to_string(), show_date(&e.date), e.place.trim().to_string()].into_iter().filter(|x| !x.is_empty()).collect::<Vec<_>>().join(", ")).map(|x| if x.is_empty() { "\u{2713}".to_string() } else { x }).collect();
            text(&v.join("; "))
        }
        _ => text(""),
    }
}

impl App {
    pub(crate) fn table_rows(&self) -> Vec<Row> {
        let q = self.x.table_find.trim().to_lowercase();
        let words: Vec<&str> = q.split_whitespace().collect();
        // the columns to sort by, the first one first, and those beyond the usual ten
        let by = self.table_sort();
        let extra = self.table_extra();
        let mut rows: Vec<(Vec<Key>, Row)> = Vec::new();
        for (id, p) in &self.db.people {
            let cites = p.sources.len() + p.events.iter().map(|e| e.cites.len()).sum::<usize>() + p.fx.values().map(|e| e.cites.len()).sum::<usize>();
            let open_tasks = p.todos.iter().filter(|t| !t.done).count();
            let keep = match self.x.table_only {
                Only::All => true,
                Only::NoBirth => p.bd.trim().is_empty(),
                Only::NoSources => cites == 0,
                Only::OpenTasks => open_tasks > 0,
                Only::Living => p.living,
                Only::Bookmarked => self.db.bookmarks.contains(id),
                Only::Group => self.db.groups.get(self.x.table_group).is_some_and(|g| g.ids.contains(id)),
                Only::Doubtful => {
                    let weak = |c: &str| c == "uncertain" || c == "disputed" || c == "hypothesis";
                    p.fx.values().any(|e| weak(&e.conf)) || p.events.iter().any(|e| weak(&e.conf))
                }
            };
            if !keep {
                continue;
            }
            if !words.is_empty() {
                let hay = format!("{} {} {} {} {} {} #{}", p.name, p.maiden, p.bd, p.bp, p.dd, p.dp, id).to_lowercase();
                if !words.iter().all(|w| hay.contains(w)) {
                    continue;
                }
            }
            let row = Row {
                id: *id,
                name: styled_name(p),
                sex: match p.sex.as_str() {
                    "M" => "M",
                    "F" => "F",
                    _ => "?",
                },
                born: show_date(&p.bd),
                born_in: p.bp.trim().to_string(),
                died: show_date(&p.dd),
                died_in: p.dp.trim().to_string(),
                sources: cites,
                photos: p.media.len(),
                tasks: open_tasks,
                more: extra.iter().map(|c| more_cell(&self.db, &self.settings.table_own, *id, p, *c).0).collect(),
            };
            let keys = by
                .iter()
                .map(|(c, _)| match c {
                    Col::Name => if p.name.trim().is_empty() { Key::Empty } else { Key::Text(p.surname.to_lowercase(), p.name.to_lowercase()) },
                    Col::Id => Key::Num(*id as i64),
                    Col::Sex => text_key(row.sex),
                    Col::Born => date_key(&p.bd),
                    Col::BornIn => text_key(&p.bp),
                    Col::Died => date_key(&p.dd),
                    Col::DiedIn => text_key(&p.dp),
                    Col::Sources => Key::Num(cites as i64),
                    Col::Photos => Key::Num(p.media.len() as i64),
                    Col::Tasks => Key::Num(open_tasks as i64),
                    c => more_cell(&self.db, &self.settings.table_own, *id, p, *c).1,
                })
                .collect();
            rows.push((keys, row));
        }
        rows.sort_by(|a, b| by.iter().enumerate().map(|(i, (_, down))| compare(&a.0[i], &b.0[i], *down)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
        rows.into_iter().map(|r| r.1).collect()
    }

    /// What the table is sorted by: the column chosen, then any others after it.
    pub(crate) fn table_sort(&self) -> Vec<(Col, bool)> {
        let mut v = vec![(self.x.table_col, self.x.table_desc)];
        for t in &self.x.table_then {
            if !v.iter().any(|x| x.0 == t.0) {
                v.push(*t);
            }
        }
        v
    }

    /// The columns shown beyond the usual ones, in order.
    fn table_extra(&self) -> Vec<Col> {
        columns(&self.settings).into_iter().map(|c| c.0).filter(|c| !is_usual(*c)).collect()
    }

    /// A click on a column's title: sort by it, or the other way round when it is the one already.
    /// With Shift, sort by it after the others.
    pub(crate) fn table_sort_click(&mut self, c: Col, shift: bool) {
        if self.x.table_col == c {
            self.x.table_desc = !self.x.table_desc;
        } else if shift {
            match self.x.table_then.iter_mut().find(|t| t.0 == c) {
                Some(t) => t.1 = !t.1,
                None => self.x.table_then.push((c, false)),
            }
        } else {
            self.x.table_col = c;
            self.x.table_desc = false;
            self.x.table_then.clear();
        }
    }

    /// "Sort...": up to three columns, one after the other, and which way each goes.
    fn sort_menu(&mut self, ui: &mut egui::Ui, cols: &[ShownCol]) {
        let tr = crate::i18n::tr;
        let mut by = self.table_sort();
        let before = by.clone();
        egui::Grid::new("table_sort").num_columns(3).min_col_width(90.0).spacing([8.0, 4.0]).show(ui, |ui| {
            for n in 0..3 {
                if n > by.len() {
                    break;
                }
                ui.label(if n == 0 { tr("Sort by") } else { tr("then by") });
                let title = by.get(n).and_then(|b| cols.iter().find(|c| c.0 == b.0)).map_or_else(|| if n < by.len() { "\u{2026}".to_string() } else { tr("(nothing)").to_string() }, |c| c.1.clone());
                ui.menu_button(title, |ui| {
                    egui::ScrollArea::vertical().max_height(360.0).show(ui, |ui| {
                        if n > 0 && ui.button(tr("(nothing)")).clicked() {
                            by.truncate(n);
                            ui.close_menu();
                        }
                        for c in cols {
                            // one already sorted by, earlier on, would change nothing here
                            if by.iter().take(n).any(|b| b.0 == c.0) {
                                continue;
                            }
                            if ui.selectable_label(by.get(n).is_some_and(|b| b.0 == c.0), c.1.as_str()).clicked() {
                                by.truncate(n);
                                by.push((c.0, false));
                                ui.close_menu();
                            }
                        }
                    });
                });
                if let Some(b) = by.get_mut(n) {
                    let l = if b.1 { tr("Last to first") } else { tr("First to last") };
                    if ui.button(l).on_hover_text(tr("Turn the order round")).clicked() {
                        b.1 = !b.1;
                    }
                } else {
                    ui.label("");
                }
                ui.end_row();
            }
        });
        ui.label(RichText::new(tr("Or hold Shift and click column titles, one after the other.")).small().weak());
        if by != before {
            (self.x.table_col, self.x.table_desc) = by[0];
            self.x.table_then = by[1..].to_vec();
        }
    }

    /// "Columns...": the ones shown, to put in order, then the rest by kind to tick.
    fn columns_menu(&mut self, ui: &mut egui::Ui) {
        let tr = crate::i18n::tr;
        ui.set_min_width(300.0);
        ui.label(RichText::new(tr("Tick the columns to show; the arrows move them. Drag a column's edge to resize it.")).small().weak());
        let mut order = shown_cols(&self.settings.table_cols);
        let mut own = self.settings.table_own.clone();
        let mut changed = false;
        let lds = self.settings.show_lds;
        egui::ScrollArea::vertical().max_height((ui.ctx().screen_rect().height() - 220.0).max(200.0)).show(ui, |ui| {
            egui::CollapsingHeader::new(RichText::new(tr("Shown, in this order")).strong()).id_salt("cols_shown").default_open(true).show(ui, |ui| {
                // a grid, so the tick boxes and the arrows line up
                egui::Grid::new("table_cols").num_columns(3).spacing([6.0, 2.0]).show(ui, |ui| {
                    for i in order.clone().into_iter().filter(|i| lds || ALL_COLS[*i].3 != 3) {
                        let mut on = true;
                        if ui.add_enabled(i != 1, egui::Checkbox::new(&mut on, crate::i18n::trv(ALL_COLS[i].1))).changed() {
                            order.retain(|o| *o != i);
                            changed = true;
                        }
                        let at = order.iter().position(|o| *o == i).unwrap_or(0);
                        if ui.add_enabled(at > 0, egui::Button::new("\u{2191}").small()).on_hover_text(tr("Move left")).clicked() {
                            order.swap(at, at - 1);
                            changed = true;
                        }
                        if ui.add_enabled(at + 1 < order.len(), egui::Button::new("\u{2193}").small()).on_hover_text(tr("Move right")).clicked() {
                            order.swap(at, at + 1);
                            changed = true;
                        }
                        ui.end_row();
                    }
                });
            });
            for (k, title) in COL_KINDS.iter().enumerate() {
                if k == 3 && !lds {
                    continue;
                }
                egui::CollapsingHeader::new(crate::i18n::trv(title)).id_salt(("cols_kind", k)).default_open(false).show(ui, |ui| {
                    for (i, c) in ALL_COLS.iter().enumerate().filter(|(_, c)| c.3 as usize == k) {
                        let mut on = order.contains(&i);
                        if ui.add_enabled(i != 1, egui::Checkbox::new(&mut on, crate::i18n::trv(c.1))).changed() {
                            if on {
                                order.push(i);
                            } else {
                                order.retain(|o| *o != i);
                            }
                            changed = true;
                        }
                    }
                });
            }
            // the user's own fact types, and any chosen that this tree does not have
            let mut kinds: Vec<String> = self.x.table_kinds.clone();
            kinds.extend(own.iter().filter(|o| !self.x.table_kinds.contains(o)).cloned());
            if !kinds.is_empty() {
                egui::CollapsingHeader::new(tr("Your own facts")).id_salt("cols_own").default_open(false).show(ui, |ui| {
                    for k in kinds {
                        let mut on = own.contains(&k);
                        if ui.checkbox(&mut on, k.as_str()).changed() {
                            if on {
                                own.push(k);
                            } else {
                                own.retain(|o| *o != k);
                            }
                            changed = true;
                        }
                    }
                });
            }
        });
        if ui.button(tr("Back to the usual columns")).clicked() {
            order.clear();
            own.clear();
            changed = true;
        }
        if changed {
            if own != self.settings.table_own {
                // their numbers have changed
                self.x.table_then.retain(|t| !matches!(t.0, Col::Own(_)));
                if matches!(self.x.table_col, Col::Own(_)) {
                    self.x.table_col = Col::Name;
                    self.x.table_desc = false;
                }
            }
            self.settings.table_own = own;
            self.settings.table_cols = order.iter().map(|i| *i as u8).collect();
            self.x.table_cache = None;
            save_settings(&self.settings);
        }
    }

    /// Everyone matching `filter`, in name order, kept until the tree changes.
    pub(crate) fn sorted_kept(&mut self, filter: &str) -> std::sync::Arc<Vec<u32>> {
        if let Some((v, ids)) = self.x.sorted_cache.get(filter) {
            if *v == self.x.data_ver {
                return ids.clone();
            }
        }
        if self.x.sorted_cache.len() > 8 {
            self.x.sorted_cache.clear();
        }
        let ids = std::sync::Arc::new(self.db.sorted(filter));
        self.x.sorted_cache.insert(filter.to_string(), (self.x.data_ver, ids.clone()));
        ids
    }

    /// The table's rows, kept until the tree or the filter changes.
    pub(crate) fn table_rows_kept(&mut self) -> std::sync::Arc<Vec<Row>> {
        let key: TableKey = (self.x.data_ver, self.x.table_find.clone(), self.x.table_only, self.x.table_group, self.table_sort(), self.table_extra());
        if let Some((k, rows)) = &self.x.table_cache {
            if *k == key {
                return rows.clone();
            }
        }
        let rows = std::sync::Arc::new(self.table_rows());
        self.x.table_cache = Some((key, rows.clone()));
        rows
    }

    pub(crate) fn table_view(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let rows = self.table_rows_kept();
        let mut export = std::mem::take(&mut self.x.csv_req);
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(crate::i18n::trf("{} of {} people", &["", " of ", " people"], &[(rows.len()).to_string(), (self.db.people.len()).to_string()])).strong());
            ui.add(egui::TextEdit::singleline(&mut self.x.table_find).hint_text(crate::i18n::tr("Filter: name, year, place or #ID")).desired_width(240.0));
            ui.label(crate::i18n::tr("Show"));
            let group_label = self.db.groups.get(self.x.table_group).map(|g| format!("Group: {}", g.name)).unwrap_or_else(|| "Group".into());
            egui::ComboBox::from_id_salt("table_only")
                .selected_text(if self.x.table_only == Only::Group { group_label } else { match self.x.table_only {
                    Only::All => "Everyone",
                    Only::NoBirth => "No birth date",
                    Only::NoSources => "No sources",
                    Only::OpenTasks => "Open research tasks",
                    Only::Living => "Living",
                    Only::Bookmarked => "Bookmarked",
                    Only::Doubtful => "Uncertain or disputed facts",
                    Only::Group => "",
                }.to_string() })
                .show_ui(ui, |ui| {
                    for (v, l) in [(Only::All, "Everyone"), (Only::NoBirth, "No birth date"), (Only::NoSources, "No sources"), (Only::OpenTasks, "Open research tasks"), (Only::Living, "Living"), (Only::Bookmarked, "Bookmarked"), (Only::Doubtful, "Uncertain or disputed facts")] {
                        ui.selectable_value(&mut self.x.table_only, v, crate::i18n::trv(l));
                    }
                    for (i, g) in self.db.groups.iter().enumerate() {
                        if ui.selectable_label(self.x.table_only == Only::Group && self.x.table_group == i, crate::i18n::trf("Group: {}", &["Group: ", ""], std::slice::from_ref(&(g.name)))).clicked() {
                            self.x.table_only = Only::Group;
                            self.x.table_group = i;
                        }
                    }
                });
            ui.toggle_value(&mut self.x.table_edit, crate::i18n::tr("Edit cells")).on_hover_text(crate::i18n::tr("Type straight into names, dates and places. Undo (Ctrl+Z) puts a change back. The list sorts again when you stop typing."));
            let cols = columns(&self.settings);
            ui.menu_button(crate::i18n::tr("Sort..."), |ui| self.sort_menu(ui, &cols)).response.on_hover_text(crate::i18n::tr("Sort by one column, then another, such as surname, then birth"));
            let r = ui.menu_button(crate::i18n::tr("Columns..."), |ui| self.columns_menu(ui));
            if r.response.clicked() {
                // the tree's own fact types, looked up as the menu opens
                self.x.table_kinds = self.db.custom_kinds(false).into_iter().map(|k| k.0).collect();
            }
            if ui.button(crate::i18n::tr("Save as spreadsheet (CSV)...")).on_hover_text(crate::i18n::tr("Opens in Excel, Numbers or Google Sheets")).clicked() {
                export = true;
            }
        });
        if !self.x.table_edit {
            ui.label(RichText::new(crate::i18n::tr("Click a column title to sort; hold Shift and click another to sort by that next. Click a row to select, double-click to open the person.")).small().weak());
        }
        ui.separator();
        let mut sort_click: Option<(Col, bool)> = None;
        let cols = columns(&self.settings);
        let extra = self.table_extra();
        let by = self.table_sort();
        let sel = self.sel;
        let editing = self.x.table_edit;
        let mut edited = false;
        let db = &mut self.db;
        let mut tb = TableBuilder::new(ui).striped(true).resizable(true).sense(Sense::click()).cell_layout(egui::Layout::left_to_right(egui::Align::Center));
        for (_, _, w) in &cols {
            tb = tb.column(Column::initial(*w).at_least(30.0).clip(true));
        }
        tb.header(24.0, |mut h| {
            for (c, l, _) in &cols {
                h.col(|ui| {
                    let arrow = match by.iter().position(|b| b.0 == *c) {
                        Some(n) => format!(" {}{}", if by[n].1 { "v" } else { "^" }, if by.len() > 1 { (n + 1).to_string() } else { String::new() }),
                        None => String::new(),
                    };
                    if ui.add(egui::Button::new(RichText::new(format!("{}{}", l, arrow)).strong()).frame(false)).clicked() {
                        sort_click = Some((*c, ui.input(|i| i.modifiers.shift)));
                    }
                });
            }
        })
        .body(|body| {
            body.rows(22.0, rows.len(), |mut row| {
                let r = &rows[row.index()];
                row.set_selected(sel == Some(r.id));
                for (c, _, _) in &cols {
                    row.col(|ui| {
                        let text = match c {
                            Col::Id => None,
                            Col::Name => Some(r.name.as_str()),
                            Col::Born => Some(r.born.as_str()),
                            Col::BornIn => Some(r.born_in.as_str()),
                            Col::Died => Some(r.died.as_str()),
                            Col::DiedIn => Some(r.died_in.as_str()),
                            _ => None,
                        };
                        let n = match c {
                            Col::Id => {
                                ui.label(RichText::new(format!("#{}", r.id)).color(crate::settings::soft_text(ui)));
                                return;
                            }
                            Col::Sex => {
                                ui.label(crate::i18n::trv(r.sex));
                                return;
                            }
                            Col::Sources => r.sources,
                            Col::Photos => r.photos,
                            Col::Tasks => r.tasks,
                            _ => {
                                let can_edit = matches!(c, Col::Name | Col::Born | Col::BornIn | Col::Died | Col::DiedIn | Col::Chr | Col::ChrIn | Col::Buried | Col::BuriedIn);
                                if editing && can_edit {
                                    if let Some(p) = db.people.get_mut(&r.id) {
                                        let field = match c {
                                            Col::Name => &mut p.name,
                                            Col::Born => &mut p.bd,
                                            Col::BornIn => &mut p.bp,
                                            Col::Died => &mut p.dd,
                                            Col::Chr => &mut p.chd,
                                            Col::ChrIn => &mut p.chp,
                                            Col::Buried => &mut p.bud,
                                            Col::BuriedIn => &mut p.bup,
                                            _ => &mut p.dp,
                                        };
                                        if ui.add(egui::TextEdit::singleline(field).desired_width(f32::INFINITY)).changed() {
                                            if *c == Col::Name {
                                                let (g, sn) = split_name(&p.name);
                                                p.given = g;
                                                p.surname = sn;
                                            }
                                            edited = true;
                                        }
                                        return;
                                    }
                                }
                                let more = || extra.iter().position(|e| e == c).and_then(|i| r.more.get(i)).map_or("", |s| s.as_str());
                                let t = text.unwrap_or_else(more);
                                if *c == Col::Lds {
                                    ui.label(RichText::new(t).monospace());
                                } else {
                                    ui.label(t);
                                }
                                return;
                            }
                        };
                        ui.label(if n == 0 { RichText::new("-").color(crate::settings::soft_text(ui)) } else { RichText::new(n.to_string()) });
                    });
                }
                let resp = row.response();
                if resp.double_clicked() {
                    *act = Some(Action::Open(r.id));
                } else if resp.clicked() {
                    *act = Some(Action::Select(r.id));
                }
            });
        });
        if edited {
            self.dirty = true;
        }
        if let Some((c, shift)) = sort_click {
            self.table_sort_click(c, shift);
        }
        if export {
            let mut csv = String::from("ID,Name,Sex,Born,Birthplace,Died,Place of death,Sources,Photos,Open tasks");
            // a cell starting with = + - @ would run as a formula in a spreadsheet: make it plain text
            let q = |s: &str| {
                let s = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{}", s) } else { s.to_string() };
                format!("\"{}\"", s.replace('"', "\"\""))
            };
            // then the columns chosen beyond the usual ones
            for (_, t, _) in cols.iter().filter(|c| !is_usual(c.0)) {
                csv.push(',');
                csv.push_str(&q(t));
            }
            csv.push('\n');
            for r in rows.iter() {
                csv.push_str(&format!("{},{},{},{},{},{},{},{},{},{}", r.id, q(&r.name), r.sex, q(&r.born), q(&r.born_in), q(&r.died), q(&r.died_in), r.sources, r.photos, r.tasks));
                for m in &r.more {
                    csv.push(',');
                    csv.push_str(&q(m));
                }
                csv.push('\n');
            }
            if let Some(p) = rfd::FileDialog::new().set_file_name("people.csv").add_filter(crate::i18n::tr("Spreadsheet (CSV)"), &["csv"]).save_file() {
                self.status = match atomic_write(&p, csv.as_bytes()) {
                    Ok(_) => format!("Saved {} rows to {}", rows.len(), p.display()),
                    Err(e) => format!("Could not save: {}", e),
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chosen_columns_keep_their_order_and_the_name() {
        assert_eq!(shown_cols(&[]).len(), 10);
        assert_eq!(shown_cols(&[3, 1, 0]), vec![3, 1, 0]);
        assert_eq!(shown_cols(&[5, 99]), vec![1, 5]);
        assert_eq!(shown_cols(&[33]), vec![1, 33]);
        for (i, c) in ALL_COLS.iter().enumerate() {
            assert!((c.3 as usize) < COL_KINDS.len());
            assert!(!ALL_COLS[..i].iter().any(|d| d.0 == c.0 || d.1 == c.1), "{} is there twice", c.1);
        }
    }

    #[test]
    fn sorts_by_several_columns_and_leaves_empty_ones_last() {
        let mut app = App::for_test(Db::default());
        let mut add = |id: u32, given: &str, sn: &str, bd: &str, own: &str| {
            let mut p = Person { name: format!("{given} {sn}"), given: given.into(), surname: sn.into(), bd: bd.into(), ..Default::default() };
            if !own.is_empty() {
                p.events.push(Event { kind: "Boat".into(), val: own.into(), ..Default::default() });
            }
            app.db.people.insert(id, p);
        };
        add(1, "Zed", "Lee", "1900", "");
        add(2, "Amy", "Lee", "1850", "Mayflower");
        add(3, "Bob", "Lee", "", "Ark");
        add(4, "Cat", "Ash", "1950", "");
        let ids = |a: &App| a.table_rows().iter().map(|r| r.id).collect::<Vec<_>>();
        app.table_sort_click(Col::Surname, false);
        app.table_sort_click(Col::Born, true);
        assert_eq!(ids(&app), [4, 2, 1, 3]);
        // the second one the other way round: still no date last
        app.table_sort_click(Col::Born, true);
        assert_eq!(ids(&app), [4, 1, 2, 3]);
        app.table_sort_click(Col::Surname, true);
        assert_eq!(ids(&app), [1, 2, 3, 4]);
        // a plain click starts again
        app.table_sort_click(Col::Born, false);
        assert_eq!((ids(&app), app.x.table_then.len()), (vec![2, 1, 4, 3], 0));
        // the user's own fact types are columns too
        app.settings.table_own = vec!["Boat".into()];
        app.table_sort_click(Col::Own(0), false);
        let rows = app.table_rows();
        assert_eq!(rows.iter().map(|r| r.more[0].as_str()).collect::<Vec<_>>(), ["Ark", "Mayflower", "", ""]);
    }
}
