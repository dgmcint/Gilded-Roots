//! Editing a person's relationships: parents, spouses and children, other relationships.

use super::*;

impl App {
    /// The Relationships section while editing: parents, each partnership and its children,
    /// brothers and sisters, and other relationships (godparent, witness...).
    pub(crate) fn edit_relationships(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>, id: u32) {
        let (fa, mo) = self.db.parents(id);
        let fl = fa.map(|i| (i, self.db.label(i)));
        let ml = mo.map(|i| (i, self.db.label(i)));
        let fams: Vec<(u32, Option<(u32, String)>, Vec<(u32, String)>)> = self
            .db
            .fams_of(id)
            .into_iter()
            .map(|fid| {
                let f = &self.db.fams[&fid];
                let sp = if f.h == Some(id) { f.w } else { f.h };
                (fid, sp.map(|s| (s, self.db.label(s))), f.kids.iter().map(|k| (*k, format!("{}{}", self.db.label(*k), self.db.child_note(fid, *k)))).collect())
            })
            .collect();
            ui.heading(crate::i18n::tr("Parents"));
            let pfams: Vec<(u32, Option<(u32, String)>, Option<(u32, String)>, String, String)> = self
                .db
                .parent_families(id)
                .into_iter()
                .map(|fid| {
                    let f = &self.db.fams[&fid];
                    (fid, f.h.map(|i| (i, self.db.label(i))), f.w.map(|i| (i, self.db.label(i))), f.rel_to(id, true), f.rel_to(id, false))
                })
                .collect();
            let shown_fam = self.db.famc(id);
            if pfams.is_empty() {
                for (role, link, kind) in [("Father", &fl, Kind::Father), ("Mother", &ml, Kind::Mother)] {
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::trv(role));
                        match link {
                            Some((i, l)) => {
                                if ui.link(l.as_str()).clicked() {
                                    *act = Some(Action::Select(*i));
                                }
                            }
                            None => {
                                if ui.button(crate::i18n::trf("Add {}", &["Add ", ""], &[(role.to_lowercase()).to_string()])).clicked() {
                                    *act = Some(Action::Add(kind));
                                }
                                if ui.button(crate::i18n::tr("Link existing person")).clicked() {
                                    self.link = Some(LinkReq { child: id, fid: None, father: kind == Kind::Father, q: String::new() });
                                }
                            }
                        }
                    });
                }
            }
            let many = pfams.len() > 1;
            for (n, (fid, h, w, frel, mrel)) in pfams.iter().enumerate() {
                ui.group(|ui| {
                    let bio = rel_is_bio(frel) && rel_is_bio(mrel);
                    let mut title = if many { format!("Set of parents {}", n + 1) } else { "Parents".to_string() };
                    title.push_str(if bio { " - biological" } else { " - not both biological" });
                    if many && shown_fam == Some(*fid) {
                        title.push_str(" (shown on the chart)");
                    }
                    ui.label(RichText::new(title).strong());
                    for (role, slot, cur, father) in [("Father", h, frel, true), ("Mother", w, mrel, false)] {
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::trv(role));
                            match slot {
                                Some((i, l)) => {
                                    if ui.link(l.as_str()).clicked() {
                                        *act = Some(Action::Select(*i));
                                    }
                                    if let Some(newv) = rel_combo(ui, ("prel", *fid, father), cur) {
                                        if let Some(f) = self.db.fams.get_mut(fid) {
                                            let m = if father { &mut f.frel } else { &mut f.mrel };
                                            if newv.is_empty() { m.remove(&id); } else { m.insert(id, newv); }
                                        }
                                    }
                                }
                                None => {
                                    if ui.button(crate::i18n::trf("Add {}", &["Add ", ""], &[(role.to_lowercase()).to_string()])).clicked() {
                                        *act = Some(Action::Add(Kind::ParentIn(*fid, father)));
                                    }
                                    if ui.button(crate::i18n::tr("Link existing person")).clicked() {
                                        self.link = Some(LinkReq { child: id, fid: Some(*fid), father, q: String::new() });
                                    }
                                }
                            }
                        });
                    }
                    ui.horizontal(|ui| {
                        if many && shown_fam != Some(*fid) && ui.button(crate::i18n::tr("Show these parents on the chart")).clicked() {
                            if let Some(p) = self.db.people.get_mut(&id) {
                                p.pref_parents = Some(*fid);
                            }
                        }
                        if many && ui.button(crate::i18n::tr("Remove from this family")).on_hover_text(crate::i18n::tr("The people stay; only this person's link to this set of parents is removed.")).clicked() {
                            self.db.remove_from_family(id, *fid);
                        }
                    });
                });
            }
            if !pfams.is_empty() {
                ui.horizontal_wrapped(|ui| {
                    ui.label(crate::i18n::tr("Another set of parents (adoptive, step, foster, guardian...):"));
                    if ui.button(crate::i18n::tr("Add father")).clicked() {
                        *act = Some(Action::Add(Kind::NewParent(true)));
                    }
                    if ui.button(crate::i18n::tr("Add mother")).clicked() {
                        *act = Some(Action::Add(Kind::NewParent(false)));
                    }
                    if ui.button(crate::i18n::tr("Link existing person")).clicked() {
                        self.link = Some(LinkReq { child: id, fid: None, father: true, q: String::new() });
                    }
                });
                ui.label(RichText::new(crate::i18n::tr("Choose how each parent is related (biological, adopted, step, foster, guardian) in the drop-downs above. Biological and legal parents are kept as separate sets.")).small().weak());
            }
            ui.add_space(10.0);
            ui.heading(crate::i18n::tr("Family groups"));
            for (fid, sp, kids) in &fams {
                ui.group(|ui| {
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::tr("Spouse"));
                        match sp {
                            Some((s, l)) => {
                                if ui.link(l.as_str()).clicked() {
                                    *act = Some(Action::Select(*s));
                                }
                            }
                            None => {
                                ui.weak(crate::i18n::tr("not recorded"));
                            }
                        }
                    });
                    if let Some(f) = self.db.fams.get_mut(fid) {
                        egui::Grid::new(("mg", *fid)).num_columns(2).show(ui, |ui| {
                            ui.label(crate::i18n::tr("Married"));
                            ditto(ui, &mut f.md, |t| t, &mut self.x.ditto_date);
                            ui.end_row();
                            ui.label(crate::i18n::tr("Place"));
                            ditto(ui, &mut f.mp, |t| t, &mut self.x.ditto_place);
                            ui.end_row();
                            ui.label(crate::i18n::tr("Partnership"));
                            let shown = if f.kind.is_empty() { "Not stated" } else { f.kind.as_str() };
                            egui::ComboBox::from_id_salt(("pkind", *fid)).selected_text(shown).show_ui(ui, |ui| {
                                if ui.selectable_label(f.kind.is_empty(), crate::i18n::tr("Not stated")).clicked() {
                                    f.kind.clear();
                                }
                                for k in PARTNER_KINDS {
                                    if ui.selectable_label(f.kind == *k, crate::i18n::trv(*k)).clicked() {
                                        f.kind = k.to_string();
                                    }
                                }
                            });
                            ui.end_row();
                        });
                    }
                    ui.label(crate::i18n::tr("Children"));
                    for (k, l) in kids {
                        ui.horizontal(|ui| {
                            if ui.link(l.as_str()).clicked() {
                                *act = Some(Action::Select(*k));
                            }
                            if let Some(f) = self.db.fams.get_mut(fid) {
                                let cur = f.pedi.get(k).cloned().unwrap_or_default();
                                let shown = if cur.is_empty() { "birth child".to_string() } else { format!("{} child", cur) };
                                egui::ComboBox::from_id_salt(("pedi", *fid, *k)).selected_text(shown).width(110.0).show_ui(ui, |ui| {
                                    for (v, lbl) in [("", "birth child"), ("adopted", "adopted child"), ("foster", "foster child"), ("sealing", "sealed child")] {
                                        if ui.selectable_label(cur == v, crate::i18n::trv(lbl)).clicked() {
                                            if v.is_empty() {
                                                f.pedi.remove(k);
                                            } else {
                                                f.pedi.insert(*k, v.to_string());
                                            }
                                        }
                                    }
                                });
                                for (father, who) in [(true, if f.h.is_some() { "father" } else { "" }), (false, if f.w.is_some() { "mother" } else { "" })] {
                                    if who.is_empty() {
                                        continue;
                                    }
                                    let cur = f.rel_to(*k, father);
                                    ui.label(RichText::new(crate::i18n::trv(who)).small().weak());
                                    if let Some(nv) = rel_combo(ui, ("crel", *fid, *k, father), &cur) {
                                        let m = if father { &mut f.frel } else { &mut f.mrel };
                                        if nv.is_empty() { m.remove(k); } else { m.insert(*k, nv); }
                                    }
                                }
                            }
                        });
                    }
                    if ui.button(crate::i18n::tr("Add child")).clicked() {
                        *act = Some(Action::Add(Kind::Child(Some(*fid))));
                    }
                    if let Some(f) = self.db.fams.get_mut(fid) {
                        egui::CollapsingHeader::new(crate::i18n::tr("Marriage details, family events and notes")).id_salt(("fmore", *fid)).show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(crate::i18n::tr("Kind of marriage"));
                                ui.add(egui::TextEdit::singleline(&mut f.mx.typ).hint_text(crate::i18n::tr("civil, religious...")).desired_width(160.0));
                            });
                            ui.label(crate::i18n::tr("Note about the marriage"));
                            ui.add(egui::TextEdit::multiline(&mut f.mx.note).desired_rows(2).desired_width(f32::INFINITY));
                            ui.label(crate::i18n::tr("Sources for the marriage"));
                            cites_section(ui, ("msrc", *fid), &mut f.mx.cites, &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
                            ui.label(crate::i18n::tr("Sources for this family as a whole"));
                            cites_section(ui, ("fsrc", *fid), &mut f.cites, &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
                            let mut remove: Option<usize> = None;
                            for (i, e) in f.events.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    egui::ComboBox::from_id_salt(("fev", *fid, i)).selected_text(if e.kind.is_empty() { crate::i18n::tr("Other") } else { e.kind.as_str() }).width(140.0).show_ui(ui, |ui| {
                                        for k in FAM_KINDS.iter() {
                                            ui.selectable_value(&mut e.kind, k.to_string(), crate::i18n::trv(*k));
                                        }
                                    });
                                    ditto(ui, &mut e.date, |t| t.hint_text("date").desired_width(100.0), &mut self.x.ditto_date);
                                    ditto(ui, &mut e.place, |t| t.hint_text("place").desired_width(130.0), &mut self.x.ditto_place);
                                    ui.add(egui::TextEdit::singleline(&mut e.note).hint_text("note").desired_width(130.0));
                                    if ui.button(crate::i18n::tr("Remove")).clicked() {
                                        remove = Some(i);
                                    }
                                });
                                cites_section(ui, ("fevsrc", *fid, i), &mut e.cites, &mut self.db.sources, &mut self.db.next, &mut self.src_pick);
                            }
                            if let Some(i) = remove {
                                f.events.remove(i);
                            }
                            if ui.button(crate::i18n::tr("Add family event")).clicked() {
                                f.events.push(Event { kind: "Divorce".to_string(), ..Default::default() });
                            }
                            ui.label(crate::i18n::tr("Notes about this family"));
                            ui.add(egui::TextEdit::multiline(&mut f.notes).desired_rows(3).desired_width(f32::INFINITY));
                            for nid in f.note_refs.clone() {
                                if let Some(n) = self.db.notes.get_mut(&nid) {
                                    ui.label(RichText::new(crate::i18n::tr("Shared note")).small().weak());
                                    ui.add(egui::TextEdit::multiline(&mut n.text).desired_rows(2).desired_width(f32::INFINITY));
                                }
                            }
                        });
                    }
                });
            }
            ui.horizontal(|ui| {
                if ui.button(crate::i18n::tr("Add spouse")).clicked() {
                    *act = Some(Action::Add(Kind::Spouse));
                }
                if fams.is_empty() && ui.button(crate::i18n::tr("Add child")).clicked() {
                    *act = Some(Action::Add(Kind::Child(None)));
                }
            });
            ui.add_space(10.0);
            ui.heading(crate::i18n::tr("Step and half family"));
            {
                let kin = self.db.kin_extras(id);
                let lines: [(&str, &Vec<u32>); 4] = [("Step-parents", &kin.step_parents), ("Half-siblings", &kin.half_siblings), ("Step-siblings", &kin.step_siblings), ("Step-children", &kin.step_children)];
                let mut any = false;
                for (lbl, ids) in lines {
                    if ids.is_empty() {
                        continue;
                    }
                    any = true;
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(crate::i18n::trv(lbl)).strong());
                        for i in ids {
                            if let Some(p) = self.db.people.get(i) {
                                if ui.link(display_name(p)).clicked() {
                                    *act = Some(Action::Select(*i));
                                }
                            }
                        }
                    });
                }
                if !any {
                    ui.weak(crate::i18n::tr("None found. These are worked out from the families above, so nothing needs to be entered."));
                }
            }
            ui.add_space(10.0);
            ui.heading(crate::i18n::tr("Other relationships"));
            ui.label(RichText::new(crate::i18n::tr("Guardians, godparents, foster carers and anyone else connected to this person who is not a parent or spouse.")).small().weak());
            {
                let kin_of = self.db.kin_extras(id).assoc_of;
                for (o, role) in &kin_of {
                    if let Some(p) = self.db.people.get(o) {
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::tr("Is the"));
                            ui.label(RichText::new(role.as_str()).strong());
                            ui.label("of");
                            if ui.link(display_name(p)).clicked() {
                                *act = Some(Action::Select(*o));
                            }
                        });
                    }
                }
                let names: BTreeMap<u32, String> = self.db.people.iter().map(|(k, p)| (*k, display_name(p))).collect();
                let mut remove: Option<usize> = None;
                if let Some(p) = self.db.people.get_mut(&id) {
                    for (i, a) in p.assoc.iter_mut().enumerate() {
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::tr("Has"));
                            if ui.link(names.get(&a.other).cloned().unwrap_or_else(|| "(missing)".into())).clicked() {
                                *act = Some(Action::Select(a.other));
                            }
                            ui.label("as");
                            egui::ComboBox::from_id_salt(("arole", i)).selected_text(a.role.clone()).width(120.0).show_ui(ui, |ui| {
                                for r in ASSOC_ROLES {
                                    ui.selectable_value(&mut a.role, r.to_string(), crate::i18n::trv(*r));
                                }
                            });
                            ui.add(egui::TextEdit::singleline(&mut a.role).desired_width(100.0));
                            ui.add(egui::TextEdit::singleline(&mut a.note).hint_text("note").desired_width(160.0));
                            if ui.button(crate::i18n::tr("Remove")).clicked() {
                                remove = Some(i);
                            }
                        });
                    }
                    if let Some(i) = remove {
                        p.assoc.remove(i);
                    }
                }
                ui.horizontal(|ui| {
                    ui.label(crate::i18n::tr("Add:"));
                    egui::ComboBox::from_id_salt("newarole").selected_text(self.assoc_role.clone()).width(120.0).show_ui(ui, |ui| {
                        for r in ASSOC_ROLES {
                            ui.selectable_value(&mut self.assoc_role, r.to_string(), crate::i18n::trv(*r));
                        }
                    });
                    ui.add(egui::TextEdit::singleline(&mut self.assoc_q).hint_text(crate::i18n::tr("search for the person")).desired_width(180.0));
                });
                if !self.assoc_q.trim().is_empty() {
                    let cands: Vec<(u32, String)> = self.db.sorted(&self.assoc_q).into_iter().filter(|i| *i != id).take(6).map(|i| (i, self.db.label(i))).collect();
                    for (i, lbl) in cands {
                        if ui.link(format!("+ {}", lbl)).clicked() {
                            let role = self.assoc_role.clone();
                            if let Some(p) = self.db.people.get_mut(&id) {
                                p.assoc.push(Assoc { other: i, role, note: String::new() });
                            }
                            self.assoc_q.clear();
                        }
                    }
                }
            }
    }
}
