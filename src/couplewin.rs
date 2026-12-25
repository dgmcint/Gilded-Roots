//! Three windows for a family's details: the couple (their marriage, how it ended, their sealing,
//! other events, notes and sources), a person's parents (every set, which is the main one, how each
//! is related and how sure the link is), and the notes and sources of a person and their marriages
//! in one place.
//!
//! Each works on a copy of the family or person, put back only when something changed. That keeps
//! the look-up tables of a big tree from being made again every frame, and gives History a name for
//! the change.

use super::*;
use crate::i18n::tr;
use crate::website::trf;

/// How a couple came apart, the most final first.
const ENDINGS: [&str; 3] = ["Divorce", "Annulment", "Separation"];
/// How sure a link to parents is. The first three are GEDCOM's own words.
pub(crate) const LINK_SURE: [&str; 4] = ["proven", "likely", "challenged", "disproven"];

fn sure_name(s: &str) -> &'static str {
    match s {
        "proven" => tr("Proven"),
        "likely" => tr("Likely"),
        "challenged" => tr("Challenged"),
        "disproven" => tr("Disproven"),
        _ => tr("Not said"),
    }
}

/// What to say beside parents who are in doubt; nothing for the rest.
pub(crate) fn doubt(s: &str) -> Option<&'static str> {
    match s {
        "challenged" => Some(tr("These parents are in doubt (challenged)")),
        "disproven" => Some(tr("These parents were disproven")),
        _ => None,
    }
}

pub(crate) fn ending_name(s: &str) -> &'static str {
    match s {
        "Divorce" => tr("Divorced"),
        "Annulment" => tr("Annulled"),
        "Separation" => tr("Separated"),
        _ => tr("Not ended, or not known"),
    }
}

/// The value of a line ("0 STAT proven") in the lines kept as they came.
fn line_of<'a>(extra: &'a [Raw], at: &str, tag: &str) -> Option<&'a str> {
    extra.iter().filter(|r| r.at == at).flat_map(|r| r.text.lines()).find_map(|l| l.strip_prefix("0 ")?.strip_prefix(tag)?.strip_prefix(' ')).map(str::trim)
}

/// Put in, change or (with "") take out such a line; everything else kept there stays.
fn set_line(extra: &mut Vec<Raw>, at: &str, tag: &str, v: &str) {
    for r in extra.iter_mut().filter(|r| r.at == at) {
        let (mut out, mut inside) = (String::new(), false);
        for l in r.text.lines() {
            if let Some(rest) = l.strip_prefix("0 ") {
                inside = rest.split(' ').next() == Some(tag);
            }
            if !inside {
                out.push_str(l);
                out.push('\n');
            }
        }
        r.text = out;
    }
    extra.retain(|r| r.at != at || !r.text.is_empty());
    if !v.is_empty() {
        let line = format!("0 {tag} {v}\n");
        // the lines of a link are together; a family's own are one record each
        match extra.iter_mut().find(|r| r.at == at && !at.is_empty()) {
            Some(r) => r.text.push_str(&line),
            None => extra.push(Raw { at: at.into(), text: line }),
        }
    }
}

fn link_at(fid: u32) -> String {
    format!("FAMC@F{fid}")
}

impl Person {
    /// How sure it is that this family's couple are their parents: one of `LINK_SURE`, or "".
    pub(crate) fn link_sure(&self, fid: u32) -> &'static str {
        if self.extra.is_empty() {
            return "";
        }
        let at = link_at(fid);
        let s = line_of(&self.extra, &at, "STAT").or_else(|| line_of(&self.extra, &at, "_STAT")).unwrap_or("");
        LINK_SURE.iter().find(|k| k.eq_ignore_ascii_case(s)).copied().unwrap_or("")
    }

    pub(crate) fn set_link_sure(&mut self, fid: u32, v: &str) {
        let at = link_at(fid);
        set_line(&mut self.extra, &at, "STAT", if v == "likely" { "" } else { v });
        set_line(&mut self.extra, &at, "_STAT", if v == "likely" { v } else { "" });
    }

    /// These parents are left out of private copies.
    pub(crate) fn link_private(&self, fid: u32) -> bool {
        !self.extra.is_empty() && line_of(&self.extra, &link_at(fid), "_PRIV").is_some_and(|v| v.eq_ignore_ascii_case("y"))
    }

    pub(crate) fn set_link_private(&mut self, fid: u32, on: bool) {
        set_line(&mut self.extra, &link_at(fid), "_PRIV", if on { "Y" } else { "" });
    }

    /// Forget what was said about the link to a family, once the link itself is gone.
    pub(crate) fn drop_link_lines(&mut self, fid: u32) {
        let at = link_at(fid);
        self.extra.retain(|r| r.at != at);
    }
}

impl Family {
    /// The details of this marriage are left out of private copies (GEDCOM's RESN).
    pub(crate) fn private(&self) -> bool {
        line_of(&self.extra, "", "RESN").is_some_and(|v| v.split(',').any(|w| matches!(w.trim().to_lowercase().as_str(), "privacy" | "confidential")))
    }

    pub(crate) fn set_private(&mut self, on: bool) {
        // "locked" may stand beside it
        let mut words: Vec<String> = line_of(&self.extra, "", "RESN").unwrap_or("").split(',').map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty() && w != "privacy" && w != "confidential").collect();
        if on {
            words.push("privacy".into());
        }
        set_line(&mut self.extra, "", "RESN", &words.join(", "));
    }

    /// Known to have had no children: GEDCOM's "number of children", 0.
    pub(crate) fn childless(&self) -> bool {
        self.kids.is_empty() && self.events.iter().any(|e| e.kind == "Number of children" && e.val.trim() == "0")
    }

    pub(crate) fn set_childless(&mut self, on: bool) {
        self.events.retain(|e| e.kind != "Number of children" || (!on && e.val.trim() != "0"));
        if on {
            self.events.push(Event { kind: "Number of children".into(), val: "0".into(), ..Default::default() });
        }
    }

    /// Where the event that ended the marriage is, the most final when there are several.
    pub(crate) fn ending(&self) -> Option<usize> {
        ENDINGS.iter().find_map(|k| self.events.iter().position(|e| e.kind == *k))
    }

    /// Say how the marriage ended ("" for not). A divorce after a separation is an event of its own.
    pub(crate) fn set_ending(&mut self, to: &str) {
        let now = self.ending().map(|i| self.events[i].kind.clone()).unwrap_or_default();
        if now == to {
            return;
        }
        if to.is_empty() {
            self.events.retain(|e| !ENDINGS.contains(&e.kind.as_str()));
        } else if now.is_empty() || now == "Separation" {
            self.events.push(Event { kind: to.into(), ..Default::default() });
        } else if to == "Separation" && self.events.iter().any(|e| e.kind == to) {
            self.events.retain(|e| e.kind != "Divorce" && e.kind != "Annulment");
        } else {
            self.events.iter_mut().filter(|e| e.kind == now).for_each(|e| e.kind = to.into());
        }
    }
}

/// The notes and sources window: whose, and which part is shown (0 their own, then each marriage).
pub(crate) struct Papers {
    who: u32,
    fam: Option<u32>,
}

/// Room at the right for the scroll bar, so it does not cover the boxes.
fn clear_of_bar(ui: &mut egui::Ui) {
    ui.set_max_width(ui.available_width() - 12.0);
}

/// The frame around a part of a window, with its heading.
fn part(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::group(ui.style()).rounding(6.0).inner_margin(egui::Margin::symmetric(12.0, 8.0)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(title).size(15.0).strong());
        ui.add_space(4.0);
        add(ui);
    });
    ui.add_space(6.0);
}

fn note_box(ui: &mut egui::Ui, id: egui::Id, text: &mut String, rows: usize, last: &mut String) {
    crate::notes::note_tag_menu(ui, text);
    let out = crate::richnote::edit(ui, id, text, rows, "");
    crate::views::ditto_note(ui, &out, text, last);
}

fn same<T: Serialize>(a: &T, b: &T) -> bool {
    match (serde_json::to_string(a), serde_json::to_string(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

impl App {
    /// "Husband" and "Wife", or "Partner" for a couple of the same sex.
    fn partner_words(&self, f: &Family) -> [&'static str; 2] {
        let sex = |x: Option<u32>| x.and_then(|x| self.db.people.get(&x)).map_or("", |p| p.sex.as_str());
        let (h, w) = (sex(f.h), sex(f.w));
        if !h.is_empty() && h == w { [tr("Partner"); 2] } else { [tr("Husband"), tr("Wife")] }
    }

    /// The couple's names, "John Lee and Ann Ray".
    pub(crate) fn couple_name(&self, f: &Family) -> String {
        let v: Vec<String> = [f.h, f.w].into_iter().flatten().filter_map(|x| self.db.people.get(&x)).map(display_name).collect();
        match v.len() {
            0 => tr("(no names)").to_string(),
            1 => v[0].clone(),
            _ => trf("{} and {}", &[&v[0], &v[1]]),
        }
    }

    /// A marriage as a choice in a menu: the spouse's name and the year.
    pub(crate) fn marriage_label(&self, who: u32, fid: u32) -> String {
        let Some(f) = self.db.fams.get(&fid) else { return String::new() };
        let other = if f.h == Some(who) { f.w } else { f.h };
        let n = other.and_then(|o| self.db.people.get(&o)).map(display_name).unwrap_or_else(|| tr("Unknown partner").to_string());
        let y = year(&f.md);
        if y.is_empty() { n } else { format!("{n} ({y})") }
    }

    /// Marriage, Parents, and Notes and sources in someone's right-click menu.
    pub(crate) fn family_windows_menu(&self, ui: &mut egui::Ui, id: u32, act: &mut Option<Action>) {
        let fams = self.db.fams_of(id);
        if let [one] = fams[..] {
            if ui.button(tr("Marriage...")).clicked() {
                *act = Some(Action::Couple(one));
                ui.close_menu();
            }
        } else if !fams.is_empty() {
            ui.menu_button(tr("Marriages"), |ui| {
                for f in fams {
                    if ui.button(self.marriage_label(id, f)).clicked() {
                        *act = Some(Action::Couple(f));
                        ui.close_menu();
                    }
                }
            });
        }
        if ui.button(tr("Parents...")).clicked() {
            *act = Some(Action::ParentsOf(id));
            ui.close_menu();
        }
        if ui.button(tr("Notes and sources...")).clicked() {
            *act = Some(Action::Papers(id, None));
            ui.close_menu();
        }
    }

    /// Put a changed family back in the tree, with a name for History.
    fn keep_family(&mut self, fid: u32, f: Family) {
        if self.db.fams.get(&fid).is_some_and(|old| !same(old, &f)) {
            self.x.next_label = Some(format!("Changed the marriage of {}", self.couple_name(&f)));
            self.db.fams.insert(fid, f);
            self.dirty = true;
        }
    }

    fn keep_person(&mut self, id: u32, p: Person, what: &str) {
        if self.db.people.get(&id).is_some_and(|old| !same(old, &p)) {
            self.x.next_label = Some(format!("Changed the {what} of {}", display_name(&p)));
            self.db.people.insert(id, p);
            self.dirty = true;
        }
    }

    pub(crate) fn family_windows(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        self.couple_window(ctx, act);
        self.parents_window(ctx, act);
        self.papers_window(ctx, act);
    }

    // ---- the couple ----

    fn couple_window(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        let Some(fid) = self.x.couple else { return };
        let Some(mut f) = self.db.fams.get(&fid).cloned() else {
            self.x.couple = None;
            return;
        };
        let mut open = true;
        crate::look::window_of("couple", crate::look::wtitle(tr("Marriage"))).id(egui::Id::new("couple_win")).open(&mut open).default_size([720.0, 660.0]).min_width(560.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().id_salt(("couple", fid)).auto_shrink([false, false]).show(ui, |ui| {
                clear_of_bar(ui);
                self.couple_body(ui, fid, &mut f, act)
            });
        });
        self.keep_family(fid, f);
        if !open {
            self.x.couple = None;
        }
    }

    fn couple_body(&mut self, ui: &mut egui::Ui, fid: u32, f: &mut Family, act: &mut Option<Action>) {
        let words = self.partner_words(f);
        ui.columns(2, |cols| {
            for (n, slot) in [f.h, f.w].into_iter().enumerate() {
                let ui = &mut cols[n];
                ui.label(RichText::new(words[n]).small().weak());
                match slot.filter(|p| self.db.people.contains_key(p)) {
                    Some(p) => {
                        let w = ui.available_width();
                        self.rel_card_w(ui, act, p, &self.db.ages_line(p, &f.md), w);
                        ui.horizontal(|ui| {
                            if ui.small_button(tr("Parents...")).clicked() {
                                *act = Some(Action::ParentsOf(p));
                            }
                            if ui.small_button(tr("Notes and sources...")).clicked() {
                                *act = Some(Action::Papers(p, None));
                            }
                        });
                    }
                    None => {
                        ui.weak(tr("not recorded"));
                        if let Some(o) = f.h.or(f.w) {
                            if ui.small_button(if n == 0 { tr("Add husband...") } else { tr("Add wife...") }).clicked() {
                                *act = Some(Action::AddFor(o, Kind::PartnerIn(fid, n == 0)));
                            }
                        }
                    }
                }
            }
        });
        ui.add_space(8.0);

        part(ui, tr("Marriage"), |ui| {
            egui::Grid::new(("couple_grid", fid)).num_columns(2).spacing([12.0, 6.0]).show(ui, |ui| {
                ui.label(tr("Partnership"));
                egui::ComboBox::from_id_salt(("couple_kind", fid)).width(180.0).selected_text(if f.kind.is_empty() { tr("Not stated").to_string() } else { crate::i18n::tr_dyn(&f.kind) }).show_ui(ui, |ui| {
                    ui.selectable_value(&mut f.kind, String::new(), tr("Not stated"));
                    for k in PARTNER_KINDS {
                        ui.selectable_value(&mut f.kind, k.to_string(), crate::i18n::trv(k));
                    }
                });
                ui.end_row();
                ui.label(tr("Date"));
                ui.horizontal(|ui| {
                    ditto(ui, &mut f.md, |t| t.hint_text(tr("e.g. 12 Mar 1921, about 1850")).desired_width(220.0), &mut self.x.ditto_date);
                    conf_combo(ui, ("couple_conf", fid), &mut f.mx.conf);
                });
                ui.end_row();
                ui.label(tr("Place"));
                ditto(ui, &mut f.mp, |t| t.desired_width(420.0), &mut self.x.ditto_place);
                ui.end_row();
                ui.label(tr("Kind of marriage"));
                ui.add(egui::TextEdit::singleline(&mut f.mx.typ).hint_text(tr("civil, religious...")).desired_width(220.0));
                ui.end_row();

                ui.label(tr("How it ended"));
                ui.vertical(|ui| {
                    let now = f.ending().map(|i| f.events[i].kind.clone()).unwrap_or_default();
                    let mut to = now.clone();
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt(("couple_end", fid)).width(180.0).selected_text(ending_name(&now)).show_ui(ui, |ui| {
                            for k in ["", "Separation", "Divorce", "Annulment"] {
                                ui.selectable_value(&mut to, k.to_string(), ending_name(k));
                            }
                        });
                        if let Some(e) = f.ending().and_then(|i| f.events.get_mut(i)) {
                            ditto(ui, &mut e.date, |t| t.hint_text(tr("Date")).desired_width(100.0), &mut self.x.ditto_date);
                            ditto(ui, &mut e.place, |t| t.hint_text(tr("Place")).desired_width(150.0), &mut self.x.ditto_place);
                        }
                    });
                    f.set_ending(&to);
                    if to != "Divorce" && to != "Annulment" {
                        if let Some(s) = self.ended_by_death(f) {
                            ui.label(RichText::new(s).small().weak());
                        }
                    }
                });
                ui.end_row();

                ui.label("");
                ui.vertical(|ui| {
                    if f.kids.is_empty() {
                        let mut none = f.childless();
                        if ui.checkbox(&mut none, tr("They had no children")).on_hover_text(tr("For a couple known to have had none, so it is not mistaken for something still to be found")).changed() {
                            f.set_childless(none);
                        }
                    }
                    let mut private = f.private();
                    if ui.checkbox(&mut private, tr("Keep the details of this marriage private")).on_hover_text(tr("Private printouts, websites and copies show the couple and their children, but not the date, place, events, notes or sources.")).changed() {
                        f.set_private(private);
                    }
                });
                ui.end_row();
            });
        });

        if self.settings.show_lds || f.events.iter().any(|e| e.kind == "LDS spouse sealing") {
            part(ui, tr("Sealed to spouse"), |ui| {
                let at = f.events.iter().position(|e| e.kind == "LDS spouse sealing");
                match at {
                    Some(i) => {
                        if self.sealing_row(ui, ("couple_seal", fid), &mut f.events[i]) {
                            f.events.remove(i);
                        }
                    }
                    None => {
                        if ui.button(tr("Add the sealing")).clicked() {
                            f.events.push(Event { kind: "LDS spouse sealing".into(), ..Default::default() });
                        }
                    }
                }
            });
        }

        // what has a place of its own above is not listed again
        let end = f.ending();
        let others: Vec<usize> = (0..f.events.len()).filter(|i| Some(*i) != end && f.events[*i].kind != "LDS spouse sealing" && !(f.events[*i].kind == "Number of children" && f.events[*i].val.trim() == "0")).collect();
        part(ui, &trf("Other events ({})", &[&others.len().to_string()]), |ui| {
            let custom = self.db.custom_kinds(true);
            let mut remove = None;
            for i in others {
                let e = &mut f.events[i];
                ui.horizontal(|ui| {
                    if let Some(c) = kind_picker(ui, ("couple_ev", fid, i), &mut e.kind, FAM_KINDS, &custom) {
                        ui.ctx().data_mut(|d| d.insert_temp(egui::Id::new("kind_change"), match c { KindChange::New(n) => (true, n), KindChange::Forget(n) => (false, n) }));
                    }
                    ditto(ui, &mut e.date, |t| t.hint_text(tr("Date")).desired_width(100.0), &mut self.x.ditto_date);
                    ditto(ui, &mut e.place, |t| t.hint_text(tr("Place")).desired_width(190.0), &mut self.x.ditto_place);
                    if ui.small_button(tr("Remove")).clicked() {
                        remove = Some(i);
                    }
                });
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    ui.add(egui::TextEdit::singleline(&mut e.val).hint_text(tr("Details")).desired_width(130.0));
                    ui.add(egui::TextEdit::singleline(&mut e.note).hint_text(tr("Note")).desired_width(300.0));
                });
                ui.horizontal(|ui| {
                    ui.add_space(20.0);
                    ui.vertical(|ui| cites_section(ui, ("couple_evsrc", fid, i), &mut e.cites, &mut self.db.sources, &mut self.db.next, &mut self.src_pick));
                });
                ui.add_space(4.0);
            }
            if let Some(i) = remove {
                f.events.remove(i);
            }
            if ui.button(tr("Add an event")).on_hover_text(tr("An engagement, marriage banns, a license, a home together...")).clicked() {
                f.events.push(Event { kind: "Engagement".into(), ..Default::default() });
            }
        });

        let n = [&f.mx.note, &f.notes].iter().filter(|t| !t.trim().is_empty()).count() + f.note_refs.len() + f.mx.cites.len() + f.cites.len();
        part(ui, &trf("Notes and sources ({})", &[&n.to_string()]), |ui| self.marriage_papers(ui, fid, f));

        part(ui, tr("Research to-do"), |ui| {
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.x.couple_todo).hint_text(tr("Something to look for, e.g. their marriage certificate")).desired_width(330.0));
                for (n, slot) in [f.h, f.w].into_iter().enumerate() {
                    let Some(p) = slot.and_then(|p| self.db.people.get(&p)) else { continue };
                    let first = p.given.split_whitespace().next().unwrap_or(words[n]).to_string();
                    if ui.add_enabled(!self.x.couple_todo.trim().is_empty(), egui::Button::new(trf("Add for {}", &[&first]))).clicked() {
                        let text = std::mem::take(&mut self.x.couple_todo).trim().to_string();
                        if let Some(p) = slot.and_then(|p| self.db.people.get_mut(&p)) {
                            p.todos.push(Todo { text, added: today(), ..Default::default() });
                            self.x.next_label = Some(format!("Added a research task for {}", display_name(p)));
                            self.dirty = true;
                            self.status = trf("Added to the research to-do list of {}.", &[&first]);
                        }
                    }
                }
            });
        });
    }

    /// "It ended when John died, 3 May 1920.", for a couple who were not divorced.
    fn ended_by_death(&self, f: &Family) -> Option<String> {
        let key = |d: &str| parse_date(d);
        let (id, d) = [f.h?, f.w?]
            .into_iter()
            .filter_map(|i| self.db.people.get(&i).map(|p| (i, p.dd.trim())))
            .filter(|(_, d)| key(d).0.is_some())
            .min_by_key(|(_, d)| { let (y, m, dd) = key(d); (y, m.unwrap_or(13), dd.unwrap_or(32)) })?;
        Some(trf("It ended when {} died, {}.", &[&display_name(&self.db.people[&id]), &show_date(d)]))
    }

    /// Date, temple and status of a sealing. True when it is to be removed.
    fn sealing_row(&mut self, ui: &mut egui::Ui, key: impl std::hash::Hash + Copy, e: &mut Event) -> bool {
        ui.horizontal_wrapped(|ui| {
            ditto(ui, &mut e.date, |t| t.hint_text(tr("Date")).desired_width(110.0), &mut self.x.ditto_date);
            crate::temples::temple_picker(ui, (key, "t"), &mut e.temp, &mut self.x.temple_search);
            crate::temples::status_picker(ui, (key, "s"), &mut e.stat);
            ui.small_button(tr("Remove")).clicked()
        })
        .inner
    }

    // ---- notes and sources ----

    /// The notes and sources of a marriage: in the Marriage window and in Notes and sources.
    fn marriage_papers(&mut self, ui: &mut egui::Ui, fid: u32, f: &mut Family) {
        ui.label(RichText::new(tr("Note about the marriage")).strong());
        note_box(ui, egui::Id::new(("couple_mnote", fid)), &mut f.mx.note, 2, &mut self.x.ditto_note);
        ui.add_space(4.0);
        ui.label(RichText::new(tr("Notes about this family")).strong());
        note_box(ui, egui::Id::new(("couple_fnote", fid)), &mut f.notes, 3, &mut self.x.ditto_note);
        self.linked_notes(ui, &f.note_refs);
        ui.add_space(6.0);
        ui.label(RichText::new(tr("Sources for the marriage")).strong());
        cite_list(ui, ("couple_msrc", fid), &mut f.mx.cites, None, "", &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
        ui.add_space(6.0);
        ui.label(RichText::new(tr("Sources for this family as a whole")).strong());
        cite_list(ui, ("couple_fsrc", fid), &mut f.cites, None, "", &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
    }

    /// Notes kept once and used by several records.
    fn linked_notes(&mut self, ui: &mut egui::Ui, refs: &[u32]) {
        for nid in refs {
            let uses = self.db.people.values().filter(|q| q.note_refs.contains(nid)).count() + self.db.fams.values().filter(|f| f.note_refs.contains(nid)).count();
            let Some(mut text) = self.db.notes.get(nid).map(|n| n.text.clone()) else { continue };
            let was = text.clone();
            ui.add_space(4.0);
            ui.label(RichText::new(if uses > 1 { trf("Shared note, also used in {} other places. A change here changes it in all of them.", &[&(uses - 1).to_string()]) } else { tr("Linked note").to_string() }).small().weak());
            note_box(ui, egui::Id::new(("papers_note", *nid)), &mut text, 3, &mut self.x.ditto_note);
            if text != was {
                if let Some(n) = self.db.notes.get_mut(nid) {
                    n.text = text;
                    self.dirty = true;
                }
            }
        }
    }

    fn papers_window(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        let Some(w) = &self.x.papers else { return };
        let (who, mut fam) = (w.who, w.fam);
        let Some(mut p) = self.db.people.get(&who).cloned() else {
            self.x.papers = None;
            return;
        };
        let fams = self.db.fams_of(who);
        fam = fam.filter(|f| fams.contains(f));
        let mut open = true;
        crate::look::window_of("papers", crate::look::wtitle(tr("Notes and sources"))).id(egui::Id::new("papers_win")).open(&mut open).default_size([760.0, 620.0]).min_width(560.0).show(ctx, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.selectable_value(&mut fam, None, RichText::new(display_name(&p)).strong());
                for f in &fams {
                    ui.selectable_value(&mut fam, Some(*f), trf("Marriage: {}", &[&self.marriage_label(who, *f)]));
                }
            });
            ui.separator();
            egui::ScrollArea::vertical().id_salt(("papers", who, fam)).auto_shrink([false, false]).show(ui, |ui| {
                clear_of_bar(ui);
                match fam {
                None => {
                    part(ui, tr("Notes"), |ui| {
                        note_box(ui, egui::Id::new(("papers_own", who)), &mut p.notes, 6, &mut self.x.ditto_note);
                        ui.label(RichText::new(tr("Lines starting with ~ are private: kept here, left off printouts.")).small().weak());
                        self.linked_notes(ui, &p.note_refs);
                    });
                    part(ui, &trf("Sources ({})", &[&p.sources.len().to_string()]), |ui| {
                        cite_list(ui, ("papers_src", who), &mut p.sources, Some(&FACTS), "General", &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
                    });
                    ui.horizontal(|ui| {
                        if ui.button(tr("Open their page")).clicked() {
                            *act = Some(Action::Open(who));
                        }
                    });
                }
                Some(fid) => {
                    let Some(mut f) = self.db.fams.get(&fid).cloned() else { return };
                    self.marriage_papers(ui, fid, &mut f);
                    self.keep_family(fid, f);
                    ui.add_space(6.0);
                    if ui.button(tr("Marriage...")).on_hover_text(tr("The date, place and everything else about this marriage")).clicked() {
                        *act = Some(Action::Couple(fid));
                    }
                }
                }
            });
        });
        self.keep_person(who, p, "notes and sources");
        self.x.papers = open.then_some(Papers { who, fam });
    }

    pub(crate) fn open_papers(&mut self, who: u32, fam: Option<u32>) {
        self.x.papers = crate::winframe::some("papers", Papers { who, fam });
    }

    // ---- parents ----

    fn parents_window(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        let Some(id) = self.x.parents_of else { return };
        let Some(name) = self.db.people.get(&id).map(display_name) else {
            self.x.parents_of = None;
            return;
        };
        let mut open = true;
        crate::look::window_of("parents_of", crate::look::wtitle(tr("Parents"))).id(egui::Id::new("parents_win")).open(&mut open).default_size([720.0, 620.0]).min_width(560.0).show(ctx, |ui| {
            egui::ScrollArea::vertical().id_salt(("parents", id)).auto_shrink([false, false]).show(ui, |ui| {
                clear_of_bar(ui);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(trf("The parents of {}", &[&name])).size(16.0).strong());
                    if ui.small_button(tr("Open their page")).clicked() {
                        *act = Some(Action::Open(id));
                    }
                });
                ui.add_space(4.0);
                self.parents_body(ui, id, act);
            });
        });
        if !open {
            self.x.parents_of = None;
        }
    }

    fn parents_body(&mut self, ui: &mut egui::Ui, id: u32, act: &mut Option<Action>) {
        let sets = self.db.parent_families(id);
        let many = sets.len() > 1;
        for (n, fid) in sets.iter().copied().enumerate() {
            let (Some(mut f), Some(mut p)) = (self.db.fams.get(&fid).cloned(), self.db.people.get(&id).cloned()) else { continue };
            let bio = rel_is_bio(&f.rel_to(id, true)) && rel_is_bio(&f.rel_to(id, false));
            let mut title = if bio { tr("Birth parents") } else { tr("Other parents") }.to_string();
            if many && n == 0 {
                title.push_str("  \u{00b7}  ");
                title.push_str(tr("the main set, shown on the charts"));
            }
            let mut gone = false;
            part(ui, &title, |ui| {
                egui::Grid::new(("parents_grid", fid)).num_columns(3).spacing([12.0, 6.0]).show(ui, |ui| {
                    for (slot, father) in [(f.h, true), (f.w, false)] {
                        ui.label(if father { tr("Father") } else { tr("Mother") });
                        match slot.filter(|x| self.db.people.contains_key(x)) {
                            Some(x) => {
                                if ui.link(self.db.label(x)).on_hover_text(tr("Go to this person")).clicked() {
                                    *act = Some(Action::Open(x));
                                }
                                if let Some(v) = rel_combo(ui, ("parents_rel", fid, father), &f.rel_to(id, father)) {
                                    let had = f.pedi.contains_key(&id);
                                    let m = if father { &mut f.frel } else { &mut f.mrel };
                                    // where the file says "adopted" for both, birth has to be said outright
                                    if v.is_empty() && !had { m.remove(&id); } else { m.insert(id, if v.is_empty() { "Natural".into() } else { v }); }
                                }
                            }
                            None => {
                                ui.horizontal(|ui| {
                                    if ui.button(if father { tr("Add father") } else { tr("Add mother") }).clicked() {
                                        *act = Some(Action::AddFor(id, Kind::ParentIn(fid, father)));
                                    }
                                    if ui.button(tr("Link existing person")).clicked() {
                                        self.link = Some(LinkReq { child: id, fid: Some(fid), father, q: String::new() });
                                    }
                                });
                                ui.label("");
                            }
                        }
                        ui.end_row();
                    }
                    ui.label(tr("How sure"));
                    let now = p.link_sure(fid);
                    let mut to = now;
                    egui::ComboBox::from_id_salt(("parents_sure", fid)).width(150.0).selected_text(sure_name(now)).show_ui(ui, |ui| {
                        ui.selectable_value(&mut to, "", sure_name(""));
                        for k in LINK_SURE {
                            ui.selectable_value(&mut to, k, sure_name(k));
                        }
                    }).response.on_hover_text(tr("How sure you are that these are the parents. A disproven set is kept for the record but goes after the others."));
                    if to != now {
                        p.set_link_sure(fid, to);
                    }
                    ui.label("");
                    ui.end_row();
                });
                let seal = self.lds_rows(id).into_iter().find(|r| r.fam == Some(fid) && r.kind == "LDS child sealing");
                if let Some(r) = seal.filter(|r| self.settings.show_lds || r.at.is_some()) {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(tr("Sealed to parents"));
                        match r.at {
                            Some(i) => {
                                if self.sealing_row(ui, ("parents_seal", fid), &mut p.events[i]) {
                                    p.events.remove(i);
                                }
                            }
                            None => {
                                if ui.small_button(tr("Add the sealing")).clicked() {
                                    p.events.push(Event { kind: r.kind.into(), extra: vec![Raw { at: String::new(), text: format!("0 FAMC @F{fid}@\n") }], ..Default::default() });
                                }
                            }
                        }
                    });
                }
                let mut private = p.link_private(fid);
                if ui.checkbox(&mut private, tr("Leave this link out of private copies")).on_hover_text(tr("Private printouts, websites and copies then don't show that they are parent and child. Everyone is still in them.")).changed() {
                    p.set_link_private(fid, private);
                }
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if many && n > 0 && ui.button(tr("Make this the main set")).on_hover_text(tr("The charts show these parents")).clicked() {
                        p.pref_parents = Some(fid);
                    }
                    if ui.button(tr("Their marriage...")).clicked() {
                        *act = Some(Action::Couple(fid));
                    }
                    if ui.button(tr("Unlink")).on_hover_text(tr("The people stay; only this person's link to this set of parents is removed. Undo puts it back.")).clicked() {
                        gone = true;
                    }
                });
            });
            if self.db.fams.get(&fid).is_some_and(|old| !same(old, &f)) {
                self.x.next_label = Some(format!("Changed the parents of {}", display_name(&p)));
                self.db.fams.insert(fid, f);
                self.dirty = true;
            }
            self.keep_person(id, p, "parents");
            if gone {
                self.x.next_label = Some(format!("Unlinked {} from a set of parents", self.db.label(id)));
                self.db.remove_from_family(id, fid);
                self.dirty = true;
            }
        }
        if sets.is_empty() {
            ui.label(tr("No parents recorded"));
        }
        ui.horizontal_wrapped(|ui| {
            if many || !sets.is_empty() {
                ui.label(tr("Another set of parents (adoptive, step, foster, guardian...):"));
            }
            for (father, label) in [(true, tr("Add father")), (false, tr("Add mother"))] {
                if ui.button(label).clicked() {
                    let first = if father { Kind::Father } else { Kind::Mother };
                    *act = Some(Action::AddFor(id, if sets.is_empty() { first } else { Kind::NewParent(father) }));
                }
            }
            if ui.button(tr("Link existing person")).clicked() {
                self.link = Some(LinkReq { child: id, fid: None, father: true, q: String::new() });
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tree() -> Db {
        let mut db = Db::default();
        for (i, n, s, d) in [(1, "Tom Lee", "M", "3 May 1920"), (2, "Ann Ray", "F", "1910"), (3, "Kit Lee", "M", ""), (4, "Sam Poe", "M", "")] {
            db.people.insert(i, Person { name: n.into(), given: n[..3].into(), surname: n[4..].into(), sex: s.into(), bd: "1850".into(), dd: d.into(), ..Default::default() });
        }
        db.people.get_mut(&3).unwrap().dd = "1930".into();
        db.people.get_mut(&4).unwrap().dd = "1931".into();
        db.fams.insert(5, Family { h: Some(1), w: Some(2), md: "1875".into(), mp: "Leeds".into(), kids: vec![3], ..Default::default() });
        db.fams.insert(6, Family { h: Some(4), kids: vec![3], ..Default::default() });
        db.next = 6;
        db
    }

    #[test]
    fn how_sure_a_link_is_goes_out_and_comes_back() {
        for v in LINK_SURE {
            let mut db = tree();
            let p = db.people.get_mut(&3).unwrap();
            p.extra.push(Raw { at: "FAMC@F5".into(), text: "0 NOTE about the link\n1 CONT more\n".into() });
            p.set_link_sure(5, "challenged");
            p.set_link_sure(5, v);
            p.set_link_private(5, true);
            assert_eq!((p.link_sure(5), p.link_sure(6), p.link_private(5)), (v, "", true));
            let ged = crate::gedcom::to_ged(&db);
            assert_eq!(ged.matches("STAT ").count(), 1, "{ged}");
            assert!(ged.contains("about the link"));
            for text in [ged.clone(), crate::ged7::to_v7(&ged)] {
                let (back, _) = crate::gedcom::parse_ged_report(&text);
                let (id, k) = back.people.iter().find(|(_, p)| p.name == "Kit Lee").unwrap();
                let f = back.fams.iter().find(|(_, f)| f.kids.contains(id) && f.w.is_some()).unwrap().0;
                assert_eq!((k.link_sure(*f), k.link_private(*f)), (v, true), "{text}");
            }
            let p = db.people.get_mut(&3).unwrap();
            p.set_link_sure(5, "");
            p.set_link_private(5, false);
            assert_eq!(p.extra.len(), 1);
            assert_eq!(p.extra[0].text, "0 NOTE about the link\n1 CONT more\n");
        }
    }

    #[test]
    fn a_disproven_set_goes_last_unless_it_was_chosen() {
        let mut db = tree();
        assert_eq!(db.famc(3), Some(5));
        db.people.get_mut(&3).unwrap().set_link_sure(5, "disproven");
        assert_eq!(db.parent_families(3), [6, 5]);
        db.people.get_mut(&3).unwrap().pref_parents = Some(5);
        assert_eq!(db.famc(3), Some(5));
        db.remove_from_family(3, 5);
        assert!(db.people[&3].extra.is_empty());
        assert_eq!(db.parent_families(3), [6]);
    }

    #[test]
    fn an_ending_is_an_event_and_keeps_what_was_known() {
        let mut f = Family::default();
        f.set_ending("Separation");
        f.events[0].date = "1880".into();
        f.set_ending("Divorce");
        assert_eq!(f.events.len(), 2, "the separation keeps its own date");
        f.events[1].date = "1882".into();
        f.set_ending("Annulment");
        assert_eq!((f.events[1].kind.as_str(), f.events[1].date.as_str()), ("Annulment", "1882"));
        f.set_ending("Separation");
        assert_eq!((f.events.len(), f.events[0].date.as_str()), (1, "1880"));
        f.set_ending("");
        assert!(f.events.is_empty());
        f.set_childless(true);
        assert!(f.childless() && f.events.len() == 1);
        f.set_childless(false);
        assert!(f.events.is_empty());
    }

    #[test]
    fn private_links_and_marriages_stay_out_of_private_copies() {
        let mut db = tree();
        db.fams.get_mut(&5).unwrap().events.push(Event { kind: "Divorce".into(), ..Default::default() });
        db.fams.get_mut(&5).unwrap().extra.push(Raw { at: String::new(), text: "0 RESN locked\n".into() });
        let open = db.sanitized();
        assert_eq!((open.fams[&5].mp.as_str(), open.fams[&5].kids.len(), open.famc(3)), ("Leeds", 1, Some(5)));
        db.fams.get_mut(&5).unwrap().set_private(true);
        let d = db.sanitized();
        assert_eq!((d.fams[&5].md.as_str(), d.fams[&5].mp.as_str(), d.fams[&5].events.len(), d.fams[&5].kids.clone()), ("", "", 0, vec![3]));
        db.people.get_mut(&3).unwrap().set_link_private(5, true);
        let d = db.sanitized();
        assert!(d.fams[&5].kids.is_empty());
        assert_eq!(d.famc(3), Some(6));
        assert!(!crate::gedcom::to_ged(&d).contains("_PRIV"));
        assert_eq!(d.people.len(), 4);
        db.fams.get_mut(&5).unwrap().set_private(false);
        assert_eq!(db.fams[&5].extra[0].text, "0 RESN locked\n");
    }

    #[test]
    fn the_windows_draw_and_change_nothing_by_themselves() {
        let mut db = tree();
        db.people.get_mut(&3).unwrap().set_link_sure(6, "likely");
        db.fams.get_mut(&5).unwrap().events.push(Event { kind: "Engagement".into(), date: "1874".into(), ..Default::default() });
        db.fams.get_mut(&5).unwrap().set_ending("Divorce");
        let before = serde_json::to_string(&db).unwrap();
        let mut app = App::for_test(db);
        app.settings.show_lds = true;
        let ctx = egui::Context::default();
        for a in [Action::Couple(5), Action::Couple(6), Action::ParentsOf(3), Action::ParentsOf(1), Action::Papers(1, Some(5)), Action::Papers(3, None)] {
            app.apply_action(a);
            for _ in 0..3 {
                let _ = ctx.run(Default::default(), |ctx| {
                    let mut act = None;
                    app.family_windows(ctx, &mut act);
                    assert!(act.is_none());
                });
            }
        }
        assert!(app.x.couple == Some(6) && app.x.parents_of == Some(1) && app.x.papers.is_some());
        assert_eq!(serde_json::to_string(&app.db).unwrap(), before);
        // someone removed while the windows are open
        app.db.people.clear();
        app.db.fams.clear();
        let _ = ctx.run(Default::default(), |ctx| app.family_windows(ctx, &mut None));
        assert!(app.x.couple.is_none() && app.x.parents_of.is_none() && app.x.papers.is_none());
    }

    #[test]
    fn a_marriage_ends_at_the_first_death() {
        let app = App::for_test(tree());
        assert_eq!(app.ended_by_death(&app.db.fams[&5]).unwrap(), "It ended when Ann Ray died, 1910.");
        assert!(app.ended_by_death(&app.db.fams[&6]).is_none());
    }
}
