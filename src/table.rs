//! The Person list: everyone in one sortable, filterable table, like a spreadsheet.

use super::*;
use egui_extras::{Column, TableBuilder};

/// Every column of the People tab: what it is, its title and its starting width.
pub(crate) const ALL_COLS: [(Col, &str, f32); 10] = [
    (Col::Id, "ID", 60.0),
    (Col::Name, "Name", 220.0),
    (Col::Sex, "Sex", 40.0),
    (Col::Born, "Born", 110.0),
    (Col::BornIn, "Birthplace", 200.0),
    (Col::Died, "Died", 110.0),
    (Col::DiedIn, "Place of death", 200.0),
    (Col::Sources, "Sources", 64.0),
    (Col::Photos, "Photos", 60.0),
    (Col::Tasks, "Tasks", 50.0),
];

/// The columns to show, in order: the saved choice (numbers into ALL_COLS), or all of them.
/// The name is always shown.
pub(crate) fn shown_cols(saved: &[u8]) -> Vec<usize> {
    let mut v: Vec<usize> = saved.iter().map(|i| *i as usize).filter(|i| *i < ALL_COLS.len()).collect();
    v.dedup();
    if v.is_empty() {
        return (0..ALL_COLS.len()).collect();
    }
    if !v.contains(&1) {
        v.insert(0, 1);
    }
    v
}

#[derive(Clone, Copy, PartialEq, Default)]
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
    sort_born: i32,
    sort_died: i32,
    sort_name: (String, String),
}

/// What the Person list's rows depend on, besides the tree itself.
pub(crate) type TableKey = (u64, String, Only, usize, Col, bool);

fn date_key(s: &str) -> i32 {
    let (y, m, d) = parse_date(s);
    match y {
        Some(y) => y * 10000 + m.unwrap_or(0) as i32 * 100 + d.unwrap_or(0) as i32,
        None => i32::MAX,
    }
}

impl App {
    pub(crate) fn table_rows(&self) -> Vec<Row> {
        let q = self.x.table_find.trim().to_lowercase();
        let words: Vec<&str> = q.split_whitespace().collect();
        let mut rows: Vec<Row> = Vec::new();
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
            rows.push(Row {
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
                sort_born: date_key(&p.bd),
                sort_died: date_key(&p.dd),
                sort_name: (p.surname.to_lowercase(), p.name.to_lowercase()),
            });
        }
        let empty_last = |a: &str, b: &str| (a.is_empty(), a.to_lowercase()).cmp(&(b.is_empty(), b.to_lowercase()));
        rows.sort_by(|a, b| {
            let o = match self.x.table_col {
                Col::Name => a.sort_name.cmp(&b.sort_name),
                Col::Id => a.id.cmp(&b.id),
                Col::Sex => a.sex.cmp(b.sex),
                Col::Born => a.sort_born.cmp(&b.sort_born),
                Col::BornIn => empty_last(&a.born_in, &b.born_in),
                Col::Died => a.sort_died.cmp(&b.sort_died),
                Col::DiedIn => empty_last(&a.died_in, &b.died_in),
                Col::Sources => a.sources.cmp(&b.sources),
                Col::Photos => a.photos.cmp(&b.photos),
                Col::Tasks => a.tasks.cmp(&b.tasks),
            };
            if self.x.table_desc { o.reverse() } else { o }
        });
        rows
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
        let key: TableKey = (self.x.data_ver, self.x.table_find.clone(), self.x.table_only, self.x.table_group, self.x.table_col, self.x.table_desc);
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
            ui.menu_button(crate::i18n::tr("Columns..."), |ui| {
                ui.label(RichText::new(crate::i18n::tr("Tick the columns to show; the arrows move them. Drag a column's edge to resize it.")).small().weak());
                let mut order = shown_cols(&self.settings.table_cols);
                let mut hidden: Vec<usize> = (0..ALL_COLS.len()).filter(|i| !order.contains(i)).collect();
                let mut changed = false;
                let list: Vec<usize> = order.iter().chain(hidden.iter()).copied().collect();
                // a grid, so the tick boxes and the arrows line up
                egui::Grid::new("table_cols").num_columns(3).spacing([6.0, 2.0]).show(ui, |ui| {
                    for i in list {
                        let mut on = order.contains(&i);
                        if ui.add_enabled(i != 1, egui::Checkbox::new(&mut on, crate::i18n::trv(ALL_COLS[i].1))).changed() {
                            if on {
                                order.push(i);
                                hidden.retain(|h| *h != i);
                            } else {
                                order.retain(|o| *o != i);
                            }
                            changed = true;
                        }
                        match order.iter().position(|o| *o == i) {
                            Some(at) => {
                                if ui.add_enabled(at > 0, egui::Button::new("\u{2191}").small()).on_hover_text(crate::i18n::tr("Move left")).clicked() {
                                    order.swap(at, at - 1);
                                    changed = true;
                                }
                                if ui.add_enabled(at + 1 < order.len(), egui::Button::new("\u{2193}").small()).on_hover_text(crate::i18n::tr("Move right")).clicked() {
                                    order.swap(at, at + 1);
                                    changed = true;
                                }
                            }
                            None => {
                                ui.label("");
                                ui.label("");
                            }
                        }
                        ui.end_row();
                    }
                });
                if ui.button(crate::i18n::tr("Show all, in the usual order")).clicked() {
                    order.clear();
                    changed = true;
                }
                if changed {
                    self.settings.table_cols = order.iter().map(|i| *i as u8).collect();
                    save_settings(&self.settings);
                }
            });
            if ui.button(crate::i18n::tr("Save as spreadsheet (CSV)...")).on_hover_text(crate::i18n::tr("Opens in Excel, Numbers or Google Sheets")).clicked() {
                export = true;
            }
        });
        if !self.x.table_edit {
            ui.label(RichText::new(crate::i18n::tr("Click a column title to sort. Click a row to select, double-click to open the person.")).small().weak());
        }
        ui.separator();
        let mut sort_click: Option<Col> = None;
        let shown = shown_cols(&self.settings.table_cols);
        let cols: Vec<(Col, &str, f32)> = shown.iter().map(|i| (ALL_COLS[*i].0, crate::i18n::trv(ALL_COLS[*i].1), ALL_COLS[*i].2)).collect();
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
                    let arrow = if self.x.table_col == *c { if self.x.table_desc { " v" } else { " ^" } } else { "" };
                    if ui.add(egui::Button::new(RichText::new(format!("{}{}", l, arrow)).strong()).frame(false)).clicked() {
                        sort_click = Some(*c);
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
                                if editing {
                                    if let Some(p) = db.people.get_mut(&r.id) {
                                        let field = match c {
                                            Col::Name => &mut p.name,
                                            Col::Born => &mut p.bd,
                                            Col::BornIn => &mut p.bp,
                                            Col::Died => &mut p.dd,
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
                                ui.label(text.unwrap_or(""));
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
        if let Some(c) = sort_click {
            if self.x.table_col == c {
                self.x.table_desc = !self.x.table_desc;
            } else {
                self.x.table_col = c;
                self.x.table_desc = false;
            }
        }
        if export {
            let mut csv = String::from("ID,Name,Sex,Born,Birthplace,Died,Place of death,Sources,Photos,Open tasks\n");
            // a cell starting with = + - @ would run as a formula in a spreadsheet: make it plain text
            let q = |s: &str| {
                let s = if s.starts_with(['=', '+', '-', '@', '\t', '\r']) { format!("'{}", s) } else { s.to_string() };
                format!("\"{}\"", s.replace('"', "\"\""))
            };
            for r in rows.iter() {
                csv.push_str(&format!("{},{},{},{},{},{},{},{},{},{}\n", r.id, q(&r.name), r.sex, q(&r.born), q(&r.born_in), q(&r.died), q(&r.died_in), r.sources, r.photos, r.tasks));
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
    }
}
