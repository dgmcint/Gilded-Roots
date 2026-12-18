//! A person's censuses side by side, one column for each, so what changed from one to the next
//! stands out: an age that grew by six in ten years, a birthplace that moved. Gathered from the
//! census facts, and from the census sources that genealogy websites put in a tree (often on the
//! birth, with "Census Place", "Roll" and "Page" in the citation).

use super::*;
use crate::clues::tells_census;

/// What one census says.
#[derive(Clone, Default, Debug, PartialEq)]
pub(crate) struct Taken {
    pub(crate) year: i32,
    /// The census: the source's title, or "1920 census".
    pub(crate) name: String,
    pub(crate) place: String,
    pub(crate) age: String,
    pub(crate) relation: String,
    pub(crate) marital: String,
    pub(crate) job: String,
    pub(crate) born_in: String,
    /// Roll, page, district and the like.
    pub(crate) refs: Vec<String>,
    /// The others of the family in the same census.
    pub(crate) with: Vec<u32>,
}

/// The parts of "Year: 1920; Census Place: Hellman, Marshall, Kansas; Roll: T625_543; Page: 4A"
/// that this knows, and which column each goes in.
fn parts(text: &str, t: &mut Taken) {
    for piece in text.split(|c| c == ';' || c == '\n' || c == '|') {
        let Some((k, v)) = piece.split_once(':') else { continue };
        let (k, v) = (k.trim().to_lowercase(), v.trim().trim_end_matches(',').trim());
        if v.is_empty() || k.len() > 40 {
            continue;
        }
        let set = |f: &mut String| {
            if f.is_empty() {
                *f = v.to_string();
            }
        };
        match k.as_str() {
            "census place" | "residence place" | "residence" | "address" | "home in 1920" | "home in 1930" | "home in 1940" | "home in 1910" | "home in 1900" => set(&mut t.place),
            "age" | "age at census" | "age in 1940" | "age at last birthday" => set(&mut t.age),
            "relation to head" | "relation to head of house" | "relationship to head" | "relationship to head of household" | "relationship" | "relation" => set(&mut t.relation),
            "marital status" | "condition" | "marital condition" => set(&mut t.marital),
            "occupation" | "profession" | "profession or occupation" => set(&mut t.job),
            "birthplace" | "birth place" | "place of birth" | "where born" | "born in" => set(&mut t.born_in),
            "roll" | "page" | "enumeration district" | "ed" | "sheet" | "line" | "image" | "dwelling" | "family" | "dwelling number" | "family number" | "piece" | "folio" | "registration district" | "sub-district" | "district" | "household number" | "page number" | "film" | "family history library film" | "na film number" => {
                let r = format!("{}: {v}", piece.split_once(':').map_or("", |x| x.0.trim()));
                if !t.refs.contains(&r) {
                    t.refs.push(r);
                }
            }
            _ => {}
        }
    }
}

/// The census years a text speaks of.
fn years_in(text: &str) -> Vec<i32> {
    let l = text.to_lowercase();
    let mut out: Vec<i32> = Vec::new();
    for (i, _) in l.match_indices(|c: char| c == '1') {
        if let Some(y) = l.get(i..i + 4).and_then(|s| s.parse::<i32>().ok()).filter(|y| (1790..=1960).contains(y)) {
            if !out.contains(&y) && tells_census(&l, &y.to_string()) {
                out.push(y);
            }
        }
    }
    out
}

fn is_census_year(y: i32) -> bool {
    crate::clues::CENSUSES.iter().any(|(_, v)| v.contains(&y))
}

impl Db {
    /// One person's censuses, oldest first, without who else of the family is in them.
    fn censuses_alone(&self, id: u32) -> Vec<Taken> {
        let Some(p) = self.people.get(&id) else { return Vec::new() };
        let mut out: Vec<Taken> = Vec::new();
        let mut take = |y: i32, name: String, place: &str, text: &str, e: Option<&Event>| {
            let i = match out.iter().position(|t| t.year == y) {
                Some(i) => i,
                None => {
                    out.push(Taken { year: y, ..Default::default() });
                    out.len() - 1
                }
            };
            let t = &mut out[i];
            if t.name.is_empty() || t.name.starts_with(char::is_numeric) && !name.starts_with(char::is_numeric) {
                t.name = name;
            }
            if t.place.is_empty() {
                t.place = place.trim().to_string();
            }
            if let Some(e) = e {
                if t.age.is_empty() {
                    t.age = e.age.trim().to_string();
                }
                if t.job.is_empty() && e.kind == "Census" {
                    t.job = e.val.trim().to_string();
                }
            }
            parts(text, t);
        };
        let title = |c: &Source| c.sid.and_then(|s| self.sources.get(&s)).map(|s| s.title.clone()).filter(|t| !t.is_empty()).unwrap_or_else(|| c.text.clone());
        let words = |c: &Source| format!("{}\n{}\n{}", c.page.replace(';', "\n"), c.data, c.note);
        // the census facts, and residences in a census year
        for e in &p.events {
            let Some(y) = crate::reports::parse_date(&e.date).0 else { continue };
            let cited = e.cites.iter().find(|c| years_in(&format!("{} {}", title(c), c.page)).contains(&y));
            if e.kind == "Census" || e.kind == "Residence" && (cited.is_some() || is_census_year(y) && e.cites.is_empty()) {
                let name = cited.map(title).unwrap_or_else(|| crate::i18n::trf("{} census", &["", " census"], &[y.to_string()]));
                let text = e.cites.iter().map(words).collect::<Vec<_>>().join("\n");
                take(y, name, &e.place, &format!("{}\n{text}", e.note), Some(e));
            }
        }
        // census sources cited anywhere about them
        let cites = p.sources.iter().chain(p.fx.values().flat_map(|f| &f.cites)).chain(p.events.iter().flat_map(|e| &e.cites));
        for c in cites {
            let t = title(c);
            for y in years_in(&format!("{t}\n{}", c.page)) {
                take(y, t.clone(), "", &words(c), None);
            }
        }
        // the work they did that year
        for e in p.events.iter().filter(|e| e.kind == "Occupation") {
            if let Some(t) = crate::reports::parse_date(&e.date).0.and_then(|y| out.iter_mut().find(|t| t.year == y)) {
                if t.job.is_empty() {
                    t.job = e.val.trim().to_string();
                }
            }
        }
        out.sort_by_key(|t| t.year);
        out
    }

    /// A person's censuses, oldest first, each with those of the family found in it too.
    pub(crate) fn censuses(&self, id: u32) -> Vec<Taken> {
        let mut v = self.censuses_alone(id);
        if v.is_empty() {
            return v;
        }
        let ix = self.index();
        let mut kin: Vec<u32> = Vec::new();
        for f in ix.child_of.get(&id).into_iter().chain(ix.partner_in.get(&id)).flatten().filter_map(|f| self.fams.get(f)) {
            kin.extend([f.h, f.w].into_iter().flatten().chain(f.kids.iter().copied()));
        }
        kin.sort_unstable();
        kin.dedup();
        kin.retain(|k| *k != id);
        let near = |a: &str, b: &str| {
            let first = |s: &str| s.split(',').next().unwrap_or("").trim().to_lowercase();
            a.is_empty() || b.is_empty() || first(a) == first(b)
        };
        for k in kin {
            for o in self.censuses_alone(k) {
                if let Some(t) = v.iter_mut().find(|t| t.year == o.year && near(&t.place, &o.place)) {
                    t.with.push(k);
                }
            }
        }
        v
    }
}

/// The year someone was born, as near as the tree says.
fn born(p: &Person) -> Option<i32> {
    crate::reports::parse_date(&p.bd).0.or(crate::reports::parse_date(&p.chd).0)
}

/// An age given that does not fit the birth year (a census was taken during the year, so one
/// year either way is right).
pub(crate) fn age_off(t: &Taken, b: Option<i32>) -> Option<i32> {
    let said: i32 = t.age.split(|c: char| !c.is_ascii_digit()).find(|s| !s.is_empty())?.parse().ok()?;
    let want = t.year - b?;
    ((said - want).abs() > 1).then_some(want)
}

/// The birthplaces that differ from what most of them say.
fn odd_births(v: &[Taken]) -> Vec<bool> {
    let key = |s: &str| s.split(',').next().unwrap_or("").trim().to_lowercase();
    let mut count: HashMap<String, usize> = HashMap::new();
    v.iter().filter(|t| !t.born_in.is_empty()).for_each(|t| *count.entry(key(&t.born_in)).or_default() += 1);
    // (only when most of them agree: with one each, nobody can tell which is wrong)
    let top = count.values().copied().max().unwrap_or(0);
    let most = count.iter().filter(|x| *x.1 == top).map(|x| x.0.clone()).collect::<Vec<_>>();
    let most = (most.len() == 1 && top > 1).then(|| most[0].clone());
    v.iter().map(|t| most.is_some() && !t.born_in.is_empty() && Some(key(&t.born_in)) != most).collect()
}

impl App {
    /// "Censuses side by side" on a person's Research tab.
    pub(crate) fn census_panel(&mut self, ui: &mut egui::Ui, id: u32) {
        let tr = crate::i18n::tr;
        if self.x.cens.as_ref().map(|c| (c.0, c.1)) != Some((self.x.data_ver, id)) {
            self.x.cens = Some((self.x.data_ver, id, std::sync::Arc::new(self.db.censuses(id))));
        }
        let v = self.x.cens.as_ref().map(|c| c.2.clone()).unwrap_or_default();
        // the ones still to find, from What to look for next
        let off = self.db.people.get(&id).map(|p| p.clue_off.clone()).unwrap_or_default();
        let missing: Vec<crate::clues::Clue> = self.x.clues.as_ref().filter(|c| c.1 == id).map(|c| c.2.iter().filter(|c| c.kind == crate::clues::Kind::Census && !off.contains(&c.key)).cloned().collect()).unwrap_or_default();
        if v.is_empty() && missing.is_empty() {
            return;
        }
        let b = self.db.people.get(&id).and_then(born);
        let head = crate::i18n::trf("Censuses side by side ({})", &["Censuses side by side (", ")"], &[v.len().to_string()]);
        let mut print = false;
        let mut go = None;
        egui::CollapsingHeader::new(RichText::new(head).size(17.0).strong()).id_salt("census_panel").default_open(v.len() > 1).show_unindented(ui, |ui| {
            ui.separator();
            if v.is_empty() {
                ui.label(RichText::new(tr("No census found for them yet. When one is cited or entered as a fact, it shows here beside the others.")).weak());
            }
            // the columns: what was found, and the years still to find, in order
            let mut cols: Vec<(i32, Option<&Taken>, Option<&crate::clues::Clue>)> = v.iter().map(|t| (t.year, Some(t), None)).collect();
            cols.extend(missing.iter().filter_map(|c| Some((c.key.rsplit(' ').next()?.parse().ok()?, None, Some(c)))));
            cols.sort_by_key(|c| c.0);
            let odd = odd_births(&v);
            let warn = egui::Color32::from_rgb(225, 120, 40);
            let rows: [(&str, fn(&Taken) -> String); 7] = [
                ("Where", |t| t.place.clone()),
                ("Age", |t| t.age.clone()),
                ("Relation to head", |t| t.relation.clone()),
                ("Marital status", |t| t.marital.clone()),
                ("Occupation", |t| t.job.clone()),
                ("Birthplace", |t| t.born_in.clone()),
                ("Reference", |t| t.refs.join(", ")),
            ];
            egui::ScrollArea::horizontal().id_salt("census_cols").show(ui, |ui| {
                egui::Grid::new("census_grid").striped(true).spacing([14.0, 6.0]).min_col_width(70.0).show(ui, |ui| {
                    ui.label("");
                    for (y, t, c) in &cols {
                        ui.vertical(|ui| {
                            ui.label(RichText::new(y.to_string()).strong().size(15.0));
                            match (t, c) {
                                (Some(t), _) => {
                                    ui.add(egui::Label::new(RichText::new(t.name.as_str()).small().weak()).truncate()).on_hover_text(t.name.as_str());
                                }
                                (None, Some(c)) => {
                                    ui.label(RichText::new(tr("Not found yet")).small().color(warn));
                                    if let Some((site, url)) = &c.link {
                                        if ui.small_button(tr("Search")).on_hover_text(crate::i18n::trf("Look for it on {}, in your web browser", &["Look for it on ", ", in your web browser"], &[crate::i18n::trv(site).to_string()])).clicked() {
                                            ui.ctx().open_url(egui::OpenUrl::new_tab(url));
                                        }
                                    }
                                }
                                _ => {}
                            }
                        });
                    }
                    ui.end_row();
                    for (label, get) in rows {
                        if !v.iter().any(|t| !get(t).is_empty()) {
                            continue;
                        }
                        ui.label(RichText::new(crate::i18n::trv(label)).weak());
                        for (_, t, _) in &cols {
                            let Some(t) = t else {
                                ui.label("");
                                continue;
                            };
                            let s = get(t);
                            let i = v.iter().position(|x| x.year == t.year).unwrap_or(0);
                            let w = 200.0;
                            if label == "Age" {
                                match age_off(t, b) {
                                    Some(want) => ui.label(RichText::new(s).color(warn)).on_hover_text(crate::i18n::trf("Born in {}, so about {} then", &["Born in ", ", so about ", " then"], &[b.unwrap_or(0).to_string(), want.to_string()])),
                                    None => ui.label(s),
                                };
                            } else if label == "Birthplace" && odd.get(i) == Some(&true) {
                                ui.label(RichText::new(s).color(warn)).on_hover_text(tr("Not what the other censuses say"));
                            } else {
                                ui.scope(|ui| {
                                    ui.set_max_width(w);
                                    ui.add(egui::Label::new(s).wrap());
                                });
                            }
                        }
                        ui.end_row();
                    }
                    if v.iter().any(|t| !t.with.is_empty()) {
                        ui.label(RichText::new(tr("Family also there")).weak());
                        for (_, t, _) in &cols {
                            ui.vertical(|ui| {
                                for k in t.map(|t| t.with.as_slice()).unwrap_or(&[]) {
                                    if ui.link(RichText::new(self.db.label(*k)).small()).clicked() {
                                        go = Some(*k);
                                    }
                                }
                            });
                        }
                        ui.end_row();
                    }
                });
            });
            ui.horizontal(|ui| {
                print = ui.small_button(tr("Print...")).clicked();
                ui.label(RichText::new(tr("Orange: an age that does not fit the birth year, or a birthplace unlike the others.")).small().weak());
            });
        });
        if let Some(k) = go {
            self.apply_action(Action::Open(k));
        }
        if print {
            let html = self.census_html(id, &v);
            self.open_print(html);
        }
    }

    fn census_html(&self, id: u32, v: &[Taken]) -> String {
        use crate::reports::esc;
        let tr = crate::i18n::tr;
        let b = self.db.people.get(&id).and_then(born);
        let odd = odd_births(v);
        let mut h = format!("<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>{0}</title><style>body{{font-family:sans-serif;margin:24px}}table{{border-collapse:collapse;width:100%}}th,td{{border:1px solid #999;padding:5px 7px;vertical-align:top;font-size:12px}}th{{background:#eee}}.w{{color:#b45309;font-weight:bold}}</style></head><body>{1}<h2>{0}</h2><table><tr><th></th>", esc(&crate::i18n::trf("Censuses of {}", &["Censuses of ", ""], &[self.db.label(id)])), crate::census::LANDSCAPE_TIP);
        for t in v {
            h.push_str(&format!("<th>{}<br><span style=\"font-weight:normal\">{}</span></th>", t.year, esc(&t.name)));
        }
        h.push_str("</tr>");
        let row = |h: &mut String, label: &'static str, f: &dyn Fn(usize, &Taken) -> String| {
            let cells: Vec<String> = v.iter().enumerate().map(|(i, t)| f(i, t)).collect();
            if cells.iter().any(|c| !c.is_empty()) {
                h.push_str(&format!("<tr><th>{}</th>{}</tr>", esc(crate::i18n::trv(label)), cells.iter().map(|c| format!("<td>{c}</td>")).collect::<String>()));
            }
        };
        row(&mut h, "Where", &|_, t| esc(&t.place));
        row(&mut h, "Age", &|_, t| if age_off(t, b).is_some() { format!("<span class=\"w\">{}</span>", esc(&t.age)) } else { esc(&t.age) });
        row(&mut h, "Relation to head", &|_, t| esc(&t.relation));
        row(&mut h, "Marital status", &|_, t| esc(&t.marital));
        row(&mut h, "Occupation", &|_, t| esc(&t.job));
        row(&mut h, "Birthplace", &|i, t| if odd[i] { format!("<span class=\"w\">{}</span>", esc(&t.born_in)) } else { esc(&t.born_in) });
        row(&mut h, "Family also there", &|_, t| t.with.iter().map(|k| esc(&self.db.label(*k))).collect::<Vec<_>>().join("<br>"));
        row(&mut h, "Reference", &|_, t| esc(&t.refs.join(", ")));
        h.push_str(&format!("</table><p style=\"font-size:11px;color:#666\">{}</p></body></html>", esc(tr("Orange: an age that does not fit the birth year, or a birthplace unlike the others."))));
        h
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn censuses_from_facts_and_from_website_citations_line_up() {
        let mut db = Db::default();
        db.sources.insert(7, SourceRec { title: "1920 United States Federal Census".into(), ..Default::default() });
        db.sources.insert(8, SourceRec { title: "1930 United States Federal Census".into(), ..Default::default() });
        db.sources.insert(9, SourceRec { title: "Kansas, Find A Grave Index".into(), ..Default::default() });
        let mut maud = Person { name: "Maud Stacy".into(), bd: "1879".into(), ..Default::default() };
        // as Ancestry puts them: on the birth, with the census in the page
        maud.fx.entry("BIRT".into()).or_default().cites = vec![
            Source { sid: Some(7), page: "Year: 1920; Census Place: Hellman, Marshall, Kansas; Roll: T625_543; Page: 4A; Enumeration District: 74".into(), ..Default::default() },
            Source { sid: Some(8), page: "Year: 1930; Census Place: Marysville, Marshall, Kansas; Page: 3B".into(), data: "Age: 58\nRelation to Head: Wife\nBirthplace: Iowa".into(), ..Default::default() },
            Source { sid: Some(9), page: "Grave 123; died 1910".into(), ..Default::default() },
        ];
        maud.events.push(Event { kind: "Census".into(), date: "1900".into(), place: "Mount Ayr, Ringgold, Iowa".into(), age: "21".into(), val: "Teacher".into(), note: "Birthplace: Illinois".into(), ..Default::default() });
        maud.events.push(Event { kind: "Residence".into(), date: "1955".into(), place: "Topeka".into(), ..Default::default() });
        db.people.insert(1, maud);
        let mut walt = Person { name: "Walter Mayhew".into(), ..Default::default() };
        walt.sources.push(Source { text: "1920 census".into(), page: "Census Place: Hellman, Marshall, Kansas".into(), ..Default::default() });
        db.people.insert(2, walt);
        db.fams.insert(1, Family { h: Some(2), w: Some(1), ..Default::default() });
        let v = db.censuses(1);
        assert_eq!(v.iter().map(|t| t.year).collect::<Vec<_>>(), [1900, 1920, 1930]);
        assert_eq!((v[0].name.as_str(), v[0].job.as_str(), v[0].born_in.as_str()), ("1900 census", "Teacher", "Illinois"));
        assert_eq!((v[1].place.as_str(), v[1].refs.len(), v[1].with.clone()), ("Hellman, Marshall, Kansas", 3, vec![2]));
        assert_eq!((v[2].age.as_str(), v[2].relation.as_str(), v[2].name.as_str()), ("58", "Wife", "1930 United States Federal Census"));
        // 58 in 1930 when born in 1879 does not fit; 21 in 1900 does
        assert_eq!((age_off(&v[2], Some(1879)), age_off(&v[0], Some(1879))), (Some(51), None));
        assert_eq!(odd_births(&v), [false, false, false]);
        let mut w = v.clone();
        w[1].born_in = "Iowa".into();
        assert_eq!(odd_births(&w), [true, false, false]);
        assert!(db.censuses(2)[0].with == vec![1]);
        assert!(db.censuses(9).is_empty());
    }
}
