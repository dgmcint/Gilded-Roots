//! What each action does: the clicks, menu choices and keys of the frame loop end up here.

use super::*;

impl App {
    /// Carry out one action (from a button, a menu, a key or a chart).
    pub(crate) fn apply_action(&mut self, a: Action) {
        match a {
            Action::Select(i) => {
                self.goto(i);
                self.hl = None;
                self.fx = 0;
                self.confirm = false;
            }
            Action::Fx(i) => self.fx = i,
            Action::GroupToggle(g, id) => {
                if let Some(gr) = self.db.groups.get_mut(g) {
                    if !gr.ids.remove(&id) {
                        gr.ids.insert(id);
                    }
                    self.x.next_label = Some("Changed a group".into());
                    self.dirty = true;
                }
            }
            Action::Stickies(id) => self.x.sticky_for = crate::winframe::some("sticky_for", id),
            Action::StickyNew(id) => {
                self.x.sticky_for = crate::winframe::some("sticky_for", id);
                self.sticky_new(Some(id), crate::sticky::Place::Window);
            }
            Action::GroupsOpen(id) => {
                self.x.group_who = Some(id);
                self.x.groups_open = crate::winframe::ask("groups_open");
            }
            Action::MoveFamily(who, f, up) => {
                if self.db.move_family(who, f, up) {
                    self.fx = self.db.fams_of(who).iter().position(|x| *x == f).unwrap_or(0);
                    self.x.next_label = Some("Changed the order of spouses".into());
                    self.dirty = true;
                }
            }
            Action::OpenTree(name) => {
                if name != self.settings.current_tree {
                    self.switch_tree(&name);
                }
            }
            Action::SwapPartners(f) => {
                if self.db.swap_partners(f) {
                    self.x.next_label = Some("Swapped husband and wife".into());
                    self.dirty = true;
                }
            }
            Action::Couple(f) => self.x.couple = crate::winframe::some("couple", f),
            Action::ParentsOf(i) => self.x.parents_of = crate::winframe::some("parents_of", i),
            Action::Papers(i, f) => self.open_papers(i, f),
            Action::Highlight(i) => self.hl = Some(i),
            Action::AttachFiles => {
                if let Some(a) = self.album_shown() {
                    self.album_pick(a);
                } else if let Some(id) = self.sel {
                    self.attach_files(id);
                }
            }
            Action::StartRec => {
                if let Some(id) = self.sel {
                    if self.rec.is_none() {
                        self.start_recording(id);
                    }
                }
            }
            Action::StopRec => self.stop_recording(),
            Action::PrintPedigree => {
                if let Some(r) = self.sel {
                    let h = self.pedigree_html(r);
                    self.open_print(h);
                }
            }
            Action::Searched(site, i) => {
                let who = self.db.label(i);
                self.auto_log(&format!("Searched {} for {}", site, who), site, Some(i), "");
            }
            Action::ChartShow(k, on) => {
                match k {
                    0 => self.settings.ped_family = on,
                    1 => self.settings.ped_siblings = on,
                    3 => self.settings.chart_hold = on,
                    _ => self.settings.ped_marks = on,
                }
                save_settings(&self.settings);
            }
            Action::Dark(on) => {
                self.settings.auto_dark = false;
                self.settings.set_dark(on);
                save_settings(&self.settings);
            }
            Action::ChartOnly(on) => {
                self.x.chart_only = on;
                self.x.chart_only_seen = false;
                self.x.fs_cmd = Some(on);
            }
            Action::OpenSettings(page) => {
                self.x.settings_page = page;
                self.x.settings_open = crate::winframe::ask("settings_open");
            }
            Action::FamDouble(i) => match self.settings.fam_dbl {
                1 => self.apply_action(Action::Open(i)),
                2 => self.apply_action(Action::Select(i)),
                _ => self.apply_action(Action::EditPerson(i)),
            },
            Action::EditPerson(i) => {
                if self.db.people.contains_key(&i) {
                    self.apply_action(Action::Select(i));
                    self.apply_action(Action::EditStart);
                }
            }
            Action::TreeDouble(i) => match self.settings.tree_dbl {
                1 => self.apply_action(Action::Select(i)),
                2 => self.apply_action(Action::Open(i)),
                _ => self.x.dbl_pick = Some((i, self.x.last_pointer)),
            },
            Action::FirstLine(m) => {
                self.settings.first_line_mother = m;
                save_settings(&self.settings);
            }
            Action::TreeView(k) => {
                self.view = View::Pedigree;
                let (mode, style) = crate::lines::tree_view_mode(k, self.settings.ped_style);
                self.settings.ped_mode = mode;
                self.settings.ped_style = style;
                save_settings(&self.settings);
            }
            Action::HomeTab => {
                self.view = View::Home;
            }
            Action::Bookmark(i) => {
                if let Some(k) = self.db.bookmarks.iter().position(|x| *x == i) {
                    self.db.bookmarks.remove(k);
                    self.status = crate::i18n::trf("Bookmark removed for {}.", &["Bookmark removed for ", "."], &[(self.db.label(i)).to_string()]);
                } else {
                    self.db.bookmarks.push(i);
                    self.status = crate::i18n::trf("Bookmarked {}. Find them under Bookmarks above the chart.", &["Bookmarked ", ". Find them under Bookmarks above the chart."], &[(self.db.label(i)).to_string()]);
                }
                self.dirty = true;
            }
            Action::PrintWindow => {
                self.x.print_pick = self.print_pick_here();
                self.x.print_open = crate::winframe::ask("print_open");
            }
            Action::PrintChart => {
                if let Some((title, body)) = self.chart_page() {
                    self.open_print(crate::reports::chart_page_html(&title, &body));
                }
            }
            Action::PrintFanclub => {
                if let Some(r) = self.sel {
                    let h = self.fanclub_html(r);
                    self.open_print(h);
                }
            }
            Action::PrintFamily => {
                if let Some(r) = self.sel {
                    let h = self.family_html(r);
                    self.open_print(h);
                }
            }
            Action::SetZoom(z) => {
                self.set_zoom(z);
                self.fit_req = false;
                save_settings(&self.settings);
            }
            Action::Fit => self.fit_req = true,
            Action::EditStart => {
                if let Some(id) = self.sel {
                    self.view = View::Person;
                    self.editing = Some(EditSession { id, snapshot: serde_json::to_string(&self.db).unwrap_or_default() });
                }
            }
            Action::EditSave => {
                self.editing = None;
                self.status = crate::i18n::tr("Changes saved.").to_string();
                self.dirty = true;
            }
            Action::EditCancel => {
                if let Some(e) = self.editing.take() {
                    self.load_snapshot(e.snapshot);
                    self.status = crate::i18n::tr("Changes canceled. The person is back as they were.").to_string();
                    self.dirty = true;
                }
            }
            Action::ShowParentsFor(who, f) => {
                if let Some(p) = self.db.people.get_mut(&who) {
                    p.pref_parents = Some(f);
                }
                self.dirty = true;
            }
            Action::GoHome => {
                if let Some(h) = self.db.home.filter(|h| self.db.people.contains_key(h)) {
                    self.goto(h);
                    self.hl = None;
                    self.fx = 0;
                } else {
                    self.status = crate::i18n::tr("No home person set yet. Choose one with Search > Home person...").to_string();
                }
            }
            Action::PrintDescendants => {
                if let Some(r) = self.sel {
                    let h = self.descendant_html(r);
                    self.open_print(h);
                }
            }
            Action::ReportAncestors => {
                if let Some(r) = self.sel {
                    let h = self.ancestors_html(r);
                    self.open_print(h);
                }
            }
            Action::ReportDescendants => {
                if let Some(r) = self.sel {
                    let h = self.descendants_list_html(r);
                    self.open_print(h);
                }
            }
            Action::ReportScrapbook(per) => {
                if let Some(r) = self.sel {
                    let h = self.scrapbook_html(r, per);
                    self.open_print(h);
                }
            }
            Action::ReportCalendar => {
                let y = today().get(..4).and_then(|y| y.parse::<i32>().ok()).unwrap_or(2027);
                // late in the year, next year's calendar is the useful one
                let m = today().get(5..7).and_then(|m| m.parse::<u32>().ok()).unwrap_or(1);
                let h = self.calendar_html(if m >= 11 { y + 1 } else { y });
                self.open_print(h);
            }
            Action::ReportBirthdays => {
                let h = self.birthdays_html();
                self.open_print(h);
            }
            Action::ReportSources => {
                let h = self.sources_html();
                self.open_print(h);
            }
            Action::PhotoBook => {
                if let Some(r) = self.sel {
                    self.open_photo_book(r);
                }
            }
            Action::DnaCertificate => {
                if self.db.dna.is_empty() {
                    self.status = crate::i18n::tr("Add a DNA test on the DNA tab first.").to_string();
                } else {
                    self.open_dna_certificate(self.x.dna.sel.min(self.db.dna.len() - 1));
                }
            }
            Action::ClanPoster => self.open_clan_poster(),
            Action::Copied => self.status = crate::i18n::tr("Copied. Paste it into the AI chat of your choice.").to_string(),
            Action::RecordForm(kind) => {
                if let Some(r) = self.sel {
                    self.open_record_form(r, kind);
                }
            }
            Action::WallChart => {
                if let Some(r) = self.sel {
                    self.open_wallchart(r);
                }
            }
            Action::ReportAncestorBook => {
                if let Some(r) = self.sel {
                    let h = self.ancestor_book_html(r);
                    self.open_print(h);
                }
            }
            Action::ReportDescendantBook => {
                if let Some(r) = self.sel {
                    let h = self.descendant_book_html(r);
                    self.open_print(h);
                }
            }
            Action::ReportRegister(ngsq) => {
                if let Some(r) = self.sel {
                    let h = self.register_book_html(r, ngsq);
                    self.open_print(h);
                }
            }
            Action::ReportIndividual => {
                if let Some(r) = self.sel {
                    let h = self.individual_summary_html(r);
                    self.open_print(h);
                }
            }
            Action::ReportBook => {
                if let Some(r) = self.sel {
                    let h = self.book_html(r);
                    self.open_print(h);
                }
            }
            Action::Back => {
                while let Some(p) = self.back.pop() {
                    if self.db.people.contains_key(&p) {
                        if let Some(c) = self.sel {
                            self.fwd.push(c);
                        }
                        self.sel = Some(p);
                        self.hl = None;
                        break;
                    }
                }
            }
            Action::Forward => {
                while let Some(p) = self.fwd.pop() {
                    if self.db.people.contains_key(&p) {
                        if let Some(c) = self.sel {
                            self.back.push(c);
                        }
                        self.sel = Some(p);
                        self.hl = None;
                        break;
                    }
                }
            }
            Action::SetGens(n) => {
                self.settings.gens = n.clamp(3, 15);
                save_settings(&self.settings);
            }
            Action::PedStyle(s, c) => {
                self.settings.ped_style = s.min(4);
                self.settings.ped_colours = c.min(2);
                save_settings(&self.settings);
            }
            Action::PedMode(m) => {
                self.settings.ped_mode = m.min(8);
                save_settings(&self.settings);
            }
            Action::PedBand(on) => {
                self.settings.ped_band = on;
                save_settings(&self.settings);
            }
            Action::AddFor(target, k) => {
                let t_f = self.db.people.get(&target).map(|p| p.sex == "F").unwrap_or(false);
                let sex = match k {
                    Kind::Father | Kind::ParentIn(_, true) | Kind::NewParent(true) | Kind::PartnerIn(_, true) => "M",
                    Kind::Mother | Kind::ParentIn(_, false) | Kind::NewParent(false) | Kind::PartnerIn(_, false) => "F",
                    Kind::Spouse => {
                        if t_f { "M" } else { "F" }
                    }
                    _ => "M",
                };
                self.dlg = Some(Dlg::new(k, sex, Some(target)));
            }
            Action::ViewTree(i, which) => {
                self.goto(i);
                self.hl = None;
                self.fx = 0;
                self.view = match which {
                    0 => View::Pedigree,
                    1 => View::Descendants,
                    _ => View::Family,
                };
                if which == 0 && self.settings.ped_mode == 3 {
                    self.settings.ped_mode = 0;
                }
            }
            Action::QuickEdit(i) => {
                if let Some(p) = self.db.people.get(&i) {
                    self.quick = Some(QuickEdit { id: i, given: p.given.clone(), surname: p.surname.clone(), sex: p.sex.clone(), bd: p.bd.clone(), bp: p.bp.clone(), dd: p.dd.clone(), dp: p.dp.clone(), living: p.living });
                }
            }
            Action::Open(i) => {
                self.hl = None;
                self.goto(i);
                self.view = View::Person;
                self.fx = 0;
                self.confirm = false;
            }
            Action::Add(k) => {
                let me_f = self.sel.and_then(|i| self.db.people.get(&i)).map(|p| p.sex == "F").unwrap_or(false);
                let sex = match k {
                    Kind::Father | Kind::ParentIn(_, true) | Kind::NewParent(true) | Kind::PartnerIn(_, true) => "M",
                    Kind::Mother | Kind::ParentIn(_, false) | Kind::NewParent(false) | Kind::PartnerIn(_, false) => "F",
                    Kind::Spouse => {
                        if me_f { "M" } else { "F" }
                    }
                    _ => "M",
                };
                self.dlg = Some(Dlg::new(k, sex, None));
            }
            Action::Delete => {
                self.delete();
                self.dirty = true;
            }
        }
    }
}
