//! The DNA tab on screen: tests, the ethnicity table, bars and map, match lists and importing.

use super::*;

impl App {
    pub(crate) fn dna_label(&self, t: &DnaTest) -> String {
        let who = t.person.filter(|p| self.db.people.contains_key(p)).map(|p| display_name(&self.db.people[&p])).unwrap_or_else(|| "Not linked to a person".to_string());
        let kind = KINDS.get(t.kind as usize).copied().unwrap_or("Autosomal");
        if t.company.is_empty() {
            format!("{} \u{2014} {}", who, kind)
        } else {
            format!("{} \u{2014} {} {}", who, t.company, kind)
        }
    }

    pub(crate) fn dna_view(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        // which test
        ui.horizontal_wrapped(|ui| {
            ui.heading("DNA");
            if self.db.dna.is_empty() {
                ui.label(RichText::new(crate::i18n::tr("No DNA tests yet.")).weak());
            } else {
                if self.x.dna.sel >= self.db.dna.len() {
                    self.x.dna.sel = 0;
                }
                let cur = self.dna_label(&self.db.dna[self.x.dna.sel]);
                let labels: Vec<String> = self.db.dna.iter().map(|t| self.dna_label(t)).collect();
                egui::ComboBox::from_id_salt("dna_test").selected_text(cur).width(300.0).show_ui(ui, |ui| {
                    for (i, l) in labels.iter().enumerate() {
                        if ui.selectable_label(self.x.dna.sel == i, l.as_str()).clicked() {
                            self.x.dna.sel = i;
                        }
                    }
                });
                if ui.button(crate::i18n::tr("Test details...")).clicked() {
                    self.x.dna.details = crate::winframe::ask("dna.details");
                }
                if ui.button(crate::i18n::tr("Certificate...")).on_hover_text(crate::i18n::tr("A framed certificate of this result, to print and hang")).clicked() {
                    *act = Some(Action::DnaCertificate);
                }
            }
            let mut add: Option<u8> = None;
            ui.menu_button(crate::i18n::tr("+ Add a DNA test"), |ui| {
                if ui.button(crate::i18n::tr("Autosomal (ethnicity and cousin matches)")).on_hover_text(crate::i18n::tr("AncestryDNA, 23andMe, MyHeritage, Family Finder, Living DNA")).clicked() {
                    add = Some(0);
                    ui.close_menu();
                }
                if ui.button(crate::i18n::tr("Y-DNA (father's father's line)")).on_hover_text(crate::i18n::tr("Taken by men: Y-37, Y-111, Big Y...")).clicked() {
                    add = Some(1);
                    ui.close_menu();
                }
                if ui.button(crate::i18n::tr("mtDNA (mother's mother's line)")).on_hover_text(crate::i18n::tr("Taken by anyone: HVR1, HVR2, full sequence")).clicked() {
                    add = Some(2);
                    ui.close_menu();
                }
            });
            if let Some(k) = add {
                let company = if k == 0 { "AncestryDNA" } else { "FamilyTreeDNA" };
                self.db.dna.push(DnaTest { person: self.sel, company: company.to_string(), kind: k, ..Default::default() });
                self.x.dna.sel = self.db.dna.len() - 1;
                self.x.dna.tab = 0;
                self.x.dna.details = crate::winframe::ask("dna.details");
                self.x.next_label = Some(format!("Added a {} test", KINDS[k as usize]));
                self.dirty = true;
            }
        });
        if self.db.dna.is_empty() {
            ui.add_space(20.0);
            ui.label(crate::i18n::tr("Keep DNA test results here. Autosomal tests give an ethnicity estimate (shown as a table, a chart and a map) and a list of cousin matches. Y-DNA follows the father's father's line and mtDNA the mother's mother's line: each has a haplogroup, its own matches, and a map of that line through your tree."));
            ui.add_space(6.0);
            ui.label(crate::i18n::tr("Click \"+ Add a DNA test\" to start. Match lists can be imported from the CSV file that 23andMe, MyHeritage, FamilyTreeDNA and GEDmatch let you download, and an ethnicity estimate can be pasted straight from the testing company's web page."));
            ui.add_space(12.0);
            self.dna_estimator(ui);
            return;
        }
        if self.db.dna[self.x.dna.sel].kind != 0 {
            self.line_view(ui, act);
            self.dna_windows(ui.ctx(), act);
            return;
        }
        ui.horizontal(|ui| {
            for (k, l) in [(0u8, "Ethnicity"), (1, "Matches"), (2, "How related?")] {
                if ui.selectable_label(self.x.dna.tab == k, crate::i18n::trv(l)).clicked() {
                    self.x.dna.tab = k;
                }
            }
        });
        ui.separator();
        match self.x.dna.tab {
            0 => self.dna_ethnicity(ui),
            1 => self.dna_matches(ui, act),
            _ => {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.dna_estimator(ui));
            }
        }
        self.dna_windows(ui.ctx(), act);
    }

    fn dna_ethnicity(&mut self, ui: &mut egui::Ui) {
        let si = self.x.dna.sel;
        let mut changed = false;
        let mut regions = self.db.dna[si].regions.clone();
        regions.sort_by(|a, b| b.pct.partial_cmp(&a.pct).unwrap_or(std::cmp::Ordering::Equal));
        let total: f32 = regions.iter().map(|r| r.share()).sum();
        let avail = ui.available_size();
        let left_w = (avail.x * 0.42).clamp(320.0, 520.0);
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(left_w);
                let editing = self.x.line.editing == Some(si);
                ui.horizontal_wrapped(|ui| {
                    if editing {
                        if ui.button(crate::i18n::tr("Done")).on_hover_text(crate::i18n::tr("Lock the results again")).clicked() {
                            self.x.line.editing = None;
                        }
                        if ui.button(crate::i18n::tr("+ Add a region")).clicked() {
                            self.db.dna[si].regions.push(Region::default());
                            changed = true;
                        }
                    } else if ui.button(crate::i18n::tr("Edit")).on_hover_text(crate::i18n::tr("Change the regions and percentages")).clicked() {
                        self.x.line.editing = Some(si);
                    }
                    if ui.button(crate::i18n::tr("Paste from the testing site...")).on_hover_text(crate::i18n::tr("Copy the list of regions and percentages from the company's web page and paste it in")).clicked() {
                        self.x.dna.paste = Some(String::new());
                    }
                    if ui.button(crate::i18n::tr("Import file...")).on_hover_text(crate::i18n::tr("An ethnicity file downloaded from the testing company, such as FamilyTreeDNA's myOrigins CSV")).clicked() {
                        if let Some(path) = rfd::FileDialog::new().add_filter(crate::i18n::tr("Ethnicity estimate"), &["csv", "txt", "tsv", "xlsx", "xls"]).set_directory(start_dir()).pick_file() {
                            remember_dir(&path);
                            let text = read_table_text(&path).unwrap_or_default();
                            if is_raw_dna(&text) {
                                self.status = crate::i18n::tr("That is a raw DNA data file (your own DNA readings), not an ethnicity estimate.").to_string();
                            } else {
                                // shown in the paste window first, to be checked before it replaces anything
                                self.x.dna.paste = Some(text);
                            }
                        }
                    }
                });
                if !editing {
                    ui.label(RichText::new(crate::i18n::tr("Locked. Press Edit to change anything.")).small().weak());
                }
                ui.add_space(4.0);
                // one scroll for the list and the chart, so a long estimate (Ancestry gives dozens
                // of regions) never runs off the page
                egui::ScrollArea::vertical().id_salt("dna_left").auto_shrink([false, false]).show(ui, |ui| {
                    let grouped = self.db.dna[si].regions.iter().any(|r| !r.group.trim().is_empty());
                    if editing {
                        let mut remove: Option<usize> = None;
                        egui::Grid::new("dna_regions").num_columns(5).striped(true).spacing([8.0, 4.0]).show(ui, |ui| {
                            ui.label(RichText::new("").small());
                            ui.label(RichText::new(crate::i18n::tr("Region")).strong());
                            ui.label(RichText::new("%").strong());
                            ui.label(RichText::new(crate::i18n::tr("Heading")).strong()).on_hover_text(crate::i18n::tr("The heading the company lists it under, such as \"England\" or \"Celtic & Gaelic\""));
                            ui.label("");
                            ui.end_row();
                            let n = self.db.dna[si].regions.len();
                            let name_w = (left_w - 290.0).max(130.0);
                            for i in 0..n {
                                let rank = regions.iter().position(|r| *r == self.db.dna[si].regions[i]).unwrap_or(i);
                                let (r, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
                                ui.painter().rect_filled(r, 2.0_f32, pal(rank));
                                let reg = &mut self.db.dna[si].regions[i];
                                if ui.add_sized([name_w, 20.0], egui::TextEdit::singleline(&mut reg.name).hint_text(crate::i18n::tr("e.g. Scotland"))).changed() {
                                    changed = true;
                                }
                                ui.horizontal(|ui| {
                                    if ui.selectable_label(reg.under, "<").on_hover_text(crate::i18n::tr("Less than: the company shows this share with a < in front")).clicked() {
                                        reg.under = !reg.under;
                                        changed = true;
                                    }
                                    if ui.add(egui::DragValue::new(&mut reg.pct).range(0.0..=100.0).speed(0.5).suffix("%")).changed() {
                                        changed = true;
                                    }
                                });
                                if ui.add_sized([110.0, 20.0], egui::TextEdit::singleline(&mut reg.group)).changed() {
                                    changed = true;
                                }
                                if ui.small_button("x").on_hover_text(crate::i18n::tr("Remove this region")).clicked() {
                                    remove = Some(i);
                                }
                                ui.end_row();
                            }
                        });
                        if let Some(i) = remove {
                            self.db.dna[si].regions.remove(i);
                            changed = true;
                        }
                    } else {
                        // as the companies show it: under each heading, a coloured mark, the name, the share
                        let mut last_group: Option<&str> = None;
                        let order: Vec<&Region> = if grouped { self.db.dna[si].regions.iter().collect() } else { regions.iter().collect() };
                        for r in order {
                            let rank = regions.iter().position(|x| x == r).unwrap_or(0);
                            if grouped && last_group != Some(r.group.trim()) {
                                ui.add_space(if last_group.is_some() { 8.0 } else { 0.0 });
                                ui.label(RichText::new(if r.group.trim().is_empty() { crate::i18n::tr("Other") } else { r.group.trim() }).weak());
                                last_group = Some(r.group.trim());
                            }
                            // one row: mark, name, a bar for the share, the share
                            let maxp = regions.iter().map(|x| x.pct).fold(1.0f32, f32::max);
                            let (rect, resp) = ui.allocate_exact_size(vec2(left_w - 16.0, 24.0), Sense::hover());
                            let p = ui.painter();
                            p.circle_filled(pos2(rect.min.x + 8.0, rect.center().y), 5.0, pal(rank));
                            let name = if r.name.trim().is_empty() { "(no name)" } else { r.name.trim() };
                            let pg = p.layout_no_wrap(r.pct_text(), FontId::proportional(14.0), ui.visuals().text_color());
                            let name_w = (rect.width() * 0.5).min(250.0);
                            crate::charts::fit_text(p, pos2(rect.min.x + 22.0, rect.center().y), rect.min.x + 22.0 + name_w - 8.0, name, FontId::proportional(14.0), ui.visuals().text_color());
                            let bar_room = (rect.width() - 22.0 - name_w - 50.0).max(20.0);
                            let bar = Rect::from_min_size(pos2(rect.min.x + 22.0 + name_w, rect.center().y - 6.0), vec2((bar_room * r.pct / maxp).max(3.0), 12.0));
                            p.rect_filled(bar, 3.0_f32, pal(rank));
                            p.galley(pos2(rect.max.x - pg.size().x, rect.center().y - pg.size().y / 2.0), pg, ui.visuals().text_color());
                            resp.on_hover_text(format!("{}: {}", name, r.pct_text()));
                        }
                    }
                    ui.add_space(4.0);
                    let tot_txt = format!("Total {:.0}%", total);
                    if regions.is_empty() {
                        ui.label(RichText::new(crate::i18n::tr("No regions yet.")).weak());
                    } else if (total - 100.0).abs() > 2.0 {
                        ui.colored_label(Color32::from_rgb(220, 120, 40), crate::i18n::trf("{} (the regions usually add up to about 100%)", &["", " (the regions usually add up to about 100%)"], std::slice::from_ref(&(tot_txt))));
                    } else {
                        ui.label(RichText::new(tot_txt).weak());
                    }
                });
            });
            ui.separator();
            // map
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(crate::i18n::tr("Where the regions are")).strong());
                    ui.separator();
                    ui.label(crate::i18n::tr("Map style"));
                    if mapview::style_picker(ui, &mut self.settings.map_style) {
                        save_settings(&self.settings);
                    }
                });
                let size = vec2(ui.available_width().max(200.0), (avail.y - 40.0).clamp(220.0, 900.0));
                let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
                let placed: Vec<(usize, &Region, [f32; 2])> = regions.iter().enumerate().filter(|(_, r)| r.pct > 0.0).filter_map(|(i, r)| region_place(&r.name).map(|ll| (i, r, ll))).collect();
                // fit the map to the regions, with room around them
                let (mut lo, mut hi) = ([180.0f32, 90.0f32], [-180.0f32, -90.0f32]);
                for (_, _, ll) in &placed {
                    lo = [lo[0].min(ll[0]), lo[1].min(ll[1])];
                    hi = [hi[0].max(ll[0]), hi[1].max(ll[1])];
                }
                if placed.is_empty() {
                    lo = [-170.0, -50.0];
                    hi = [170.0, 70.0];
                }
                let pad_lon = ((hi[0] - lo[0]) * 0.25).max(18.0);
                let pad_lat = ((hi[1] - lo[1]) * 0.25).max(10.0);
                let (lo, hi) = ([lo[0] - pad_lon, (lo[1] - pad_lat).max(-70.0)], [hi[0] + pad_lon, (hi[1] + pad_lat).min(80.0)]);
                let (m0, m1) = (mapview::merc_lat(lo[1]), mapview::merc_lat(hi[1]));
                let k = (rect.width() / (hi[0] - lo[0])).min(rect.height() / (m1 - m0).max(1.0));
                let c = [(lo[0] + hi[0]) / 2.0, (m0 + m1) / 2.0];
                let painter = ui.painter_at(rect);
                mapview::paint_world(&painter, rect, c, k, ui.visuals().dark_mode);
                let mut hover: Option<String> = None;
                let mut labels: Vec<(egui::Pos2, f32, String)> = Vec::new();
                for (i, r, ll) in &placed {
                    let p = mapview::world_point(rect, c, k, ll[0], ll[1]);
                    let rad = 7.0 + r.pct.sqrt() * 4.2;
                    let col = pal(*i);
                    // a soft halo, a solid centre with a fine light edge, and the percentage
                    painter.circle_filled(p, rad * 1.7, col.gamma_multiply(0.16));
                    painter.circle_filled(p, rad * 1.3, col.gamma_multiply(0.22));
                    painter.circle(p, rad, col.gamma_multiply(0.92), Stroke::new(1.2_f32, Color32::from_white_alpha(200)));
                    painter.text(p, Align2::CENTER_CENTER, r.pct_text(), FontId::proportional(if rad > 18.0 { 12.0 } else { 10.0 }), Color32::WHITE);
                    if r.pct >= 5.0 {
                        labels.push((p, rad, r.name.trim().to_string()));
                    }
                    if resp.hover_pos().is_some_and(|m| m.distance(p) <= rad) {
                        hover = Some(format!("{}: {}", r.name, r.pct_text()));
                    }
                }
                // names go on top of all the circles, moved down when they would overlap
                let mut taken: Vec<Rect> = Vec::new();
                for (p, rad, name) in labels {
                    let label = painter.layout_no_wrap(name, FontId::proportional(11.0), Color32::WHITE);
                    let size = label.size() + vec2(8.0, 2.0);
                    let mut box_ = Rect::from_min_size(pos2(p.x - size.x / 2.0, p.y + rad + 3.0), size);
                    for _ in 0..12 {
                        match taken.iter().find(|t| t.expand(1.0).intersects(box_)) {
                            Some(t) => box_ = box_.translate(vec2(0.0, t.max.y + 2.0 - box_.min.y)),
                            None => break,
                        }
                    }
                    taken.push(box_);
                    painter.rect_filled(box_, 3.0_f32, Color32::from_black_alpha(140));
                    painter.galley(box_.min + vec2(4.0, 1.0), label, Color32::WHITE);
                }
                if let Some(h) = hover {
                    resp.on_hover_text(h);
                }
                let missing: Vec<&str> = regions.iter().filter(|r| r.pct > 0.0 && !r.name.trim().is_empty() && region_place(&r.name).is_none()).map(|r| r.name.as_str()).collect();
                if !missing.is_empty() {
                    ui.label(RichText::new(crate::i18n::trf("Not on the map (name not recognized): {}", &["Not on the map (name not recognized): ", ""], &[(missing.join(", ")).to_string()])).small().weak());
                }
                ui.label(RichText::new(crate::i18n::tr("Circles are placed in the middle of each region; their size follows the percentage.")).small().weak());
            });
        });
        if changed {
            self.x.next_label = Some("Changed a DNA ethnicity estimate".to_string());
            self.dirty = true;
        }
    }

    fn dna_matches(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let si = self.x.dna.sel;
        ui.horizontal_wrapped(|ui| {
            if ui.button(crate::i18n::tr("+ Add a match")).clicked() {
                self.x.dna.edit = Some((usize::MAX, DnaMatch::default()));
                self.x.dna.link_q.clear();
            }
            if ui.button(crate::i18n::tr("Import a match list...")).on_hover_text(crate::i18n::tr("A CSV, text or Excel file: the match list downloaded from 23andMe, MyHeritage, FamilyTreeDNA or GEDmatch, or your own spreadsheet")).clicked() {
                if let Some(path) = rfd::FileDialog::new().add_filter(crate::i18n::tr("Match list (CSV, text or Excel)"), &["csv", "txt", "tsv", "xlsx", "xls"]).set_directory(start_dir()).pick_file() {
                    remember_dir(&path);
                    match read_table_text(&path) {
                        Ok(text) => {
                            let rows = parse_csv(&text);
                            if is_raw_dna(&text) {
                                self.status = crate::i18n::tr("That is a raw DNA data file (your own DNA readings), not a match list. Download the match list instead: see \"Where do I get the file?\".").to_string();
                            } else if rows.len() < 2 {
                                self.status = crate::i18n::tr("That file has no rows to import.").to_string();
                            } else {
                                let map = guess_map(&rows[0]);
                                self.x.dna.import = Some(Import { file: path.file_name().map(|f| f.to_string_lossy().to_string()).unwrap_or_default(), rows, map });
                            }
                        }
                        Err(e) => self.status = e,
                    }
                }
            }
            ui.separator();
            ui.add(egui::TextEdit::singleline(&mut self.x.dna.find).hint_text(crate::i18n::tr("Filter by name or notes")).desired_width(180.0));
            egui::ComboBox::from_id_salt("dna_side").selected_text(if self.x.dna.side.is_empty() { "Any side".to_string() } else { self.x.dna.side.clone() }).width(100.0).show_ui(ui, |ui| {
                for s in ["", "Paternal", "Maternal", "Both", "Unknown"] {
                    if ui.selectable_label(self.x.dna.side == s, if s.is_empty() { crate::i18n::tr("Any side") } else { s }).clicked() {
                        self.x.dna.side = s.to_string();
                    }
                }
            });
            ui.label(crate::i18n::tr("At least"));
            ui.add(egui::DragValue::new(&mut self.x.dna.min_cm).range(0.0..=4000.0).speed(5.0).suffix(" cM"));
        });
        where_from_help(ui);
        let t = &self.db.dna[si];
        let q = self.x.dna.find.to_lowercase();
        let mut idx: Vec<usize> = (0..t.matches.len())
            .filter(|&i| {
                let m = &t.matches[i];
                (q.is_empty() || m.name.to_lowercase().contains(&q) || m.notes.to_lowercase().contains(&q))
                    && (self.x.dna.side.is_empty() || (self.x.dna.side == "Unknown" && m.side.is_empty()) || m.side == self.x.dna.side)
                    && m.cm.unwrap_or(0.0) >= self.x.dna.min_cm
            })
            .collect();
        let key = |m: &DnaMatch, s: u8| -> (i64, String) {
            match s {
                0 => ((m.cm.unwrap_or(-1.0) * 10.0) as i64, String::new()),
                1 => (0, m.name.to_lowercase()),
                2 => (m.segments.map(|x| x as i64).unwrap_or(-1), String::new()),
                3 => ((m.longest.unwrap_or(-1.0) * 10.0) as i64, String::new()),
                _ => (0, m.side.clone()),
            }
        };
        let s = self.x.dna.sort;
        idx.sort_by(|a, b| {
            let o = key(&t.matches[*a], s).cmp(&key(&t.matches[*b], s));
            let o = if s == 0 || s == 2 || s == 3 { o.reverse() } else { o };
            if self.x.dna.asc { o.reverse() } else { o }
        });
        ui.label(RichText::new(crate::i18n::trf("{} of {} match(es)", &["", " of ", " match(es)"], &[(idx.len()).to_string(), (t.matches.len()).to_string()])).weak());
        // closeness summary
        let mut counts = vec![0usize; GROUPS.len()];
        for m in &t.matches {
            if let Some(g) = m.cm.and_then(|c| likely_groups(c).first().copied()) {
                counts[g] += 1;
            }
        }
        let mut open_edit: Option<usize> = None;
        let mut go: Option<u32> = None;
        let mut sort_click: Option<u8> = None;
        egui::SidePanel::right("dna_side_panel").resizable(true).default_width(320.0).show_inside(ui, |ui| {
            ui.label(RichText::new(crate::i18n::tr("Matches by closeness")).strong());
            ui.label(RichText::new(crate::i18n::tr("Grouped by shared cM")).small().weak());
            ui.add_space(4.0);
            let maxc = counts.iter().copied().max().unwrap_or(0).max(1);
            let w = ui.available_width();
            for (i, g) in GROUPS.iter().enumerate() {
                let (rect, resp) = ui.allocate_exact_size(vec2(w, 20.0), Sense::hover());
                let p = ui.painter();
                p.text(pos2(rect.min.x, rect.center().y), Align2::LEFT_CENTER, g.2, FontId::proportional(11.5), ui.visuals().text_color());
                let bx = rect.min.x + w * 0.62;
                let bw = (w * 0.28) * counts[i] as f32 / maxc as f32;
                if counts[i] > 0 {
                    p.rect_filled(Rect::from_min_size(pos2(bx, rect.min.y + 4.0), vec2(bw.max(2.0), 12.0)), 2.0_f32, pal(i));
                }
                p.text(pos2(bx + bw + 5.0, rect.center().y), Align2::LEFT_CENTER, counts[i].to_string(), FontId::proportional(11.5), ui.visuals().weak_text_color());
                resp.on_hover_text(crate::i18n::trf("{}\nAbout {:.0} cM on average", &["", "\nAbout ", " cM on average"], &[(g.1).to_string(), format!("{:.0}", g.0)]));
            }
        });
        egui::ScrollArea::both().auto_shrink([false, false]).show(ui, |ui| {
            egui::Grid::new("dna_match_grid").striped(true).num_columns(9).spacing([12.0, 5.0]).show(ui, |ui| {
                for (k, l) in [(1u8, "Name"), (0, "Shared cM"), (2, "Segments"), (3, "Longest"), (9, "Company's prediction"), (9, "Likely (from cM)"), (4, "Side"), (9, "In my tree"), (9, "")] {
                    if k == 9 {
                        ui.label(RichText::new(crate::i18n::trv(l)).strong());
                    } else {
                        let arrow = if self.x.dna.sort == k { if self.x.dna.asc { " ^" } else { " v" } } else { "" };
                        if ui.add(egui::Label::new(RichText::new(format!("{}{}", l, arrow)).strong()).sense(Sense::click())).on_hover_text(crate::i18n::tr("Click to sort")).clicked() {
                            sort_click = Some(k);
                        }
                    }
                }
                ui.end_row();
                for &i in &idx {
                    let m = &t.matches[i];
                    ui.label(m.name.as_str());
                    ui.label(match (m.cm, m.pct) {
                        (Some(c), _) => format!("{:.0}", c),
                        (None, Some(p)) => format!("{:.2}%", p),
                        _ => String::new(),
                    });
                    ui.label(m.segments.map(|s| s.to_string()).unwrap_or_default());
                    ui.label(m.longest.map(|s| format!("{:.0}", s)).unwrap_or_default());
                    ui.label(m.predicted.as_str());
                    ui.label(RichText::new(crate::i18n::trv(likely(m.cm))).weak());
                    ui.label(m.side.as_str());
                    match m.link.filter(|p| self.db.people.contains_key(p)) {
                        Some(p) => {
                            if ui.link(display_name(&self.db.people[&p])).clicked() {
                                go = Some(p);
                            }
                        }
                        None => {
                            ui.label("");
                        }
                    }
                    if ui.small_button(crate::i18n::tr("Edit")).clicked() {
                        open_edit = Some(i);
                    }
                    ui.end_row();
                }
            });
            if t.matches.is_empty() {
                ui.add_space(10.0);
                ui.label(RichText::new(crate::i18n::tr("No matches yet. Add them one at a time, or import the list your testing company lets you download. AncestryDNA does not offer a match download, so type in the matches you are working on.")).weak());
            }
        });
        if let Some(k) = sort_click {
            if self.x.dna.sort == k {
                self.x.dna.asc = !self.x.dna.asc;
            } else {
                self.x.dna.sort = k;
                self.x.dna.asc = false;
            }
        }
        if let Some(i) = open_edit {
            self.x.dna.edit = Some((i, self.db.dna[si].matches[i].clone()));
            self.x.dna.link_q.clear();
        }
        if let Some(p) = go {
            *act = Some(Action::Open(p));
        }
    }

    fn dna_estimator(&mut self, ui: &mut egui::Ui) {
        ui.label(RichText::new(crate::i18n::tr("How might we be related?")).size(16.0).strong());
        ui.label(crate::i18n::tr("Type the shared cM for a match to see which relationships usually share about that much DNA."));
        ui.horizontal(|ui| {
            ui.label(crate::i18n::tr("Shared cM"));
            ui.add(egui::TextEdit::singleline(&mut self.x.dna.est).hint_text(crate::i18n::tr("e.g. 850")).desired_width(90.0));
            if let Some(c) = first_number(&self.x.dna.est) {
                if ui.button(crate::i18n::tr("Open DNA Painter's Shared cM tool")).on_hover_text(crate::i18n::tr("Detailed probabilities from real results (opens a web page)")).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(format!("https://dnapainter.com/tools/sharedcmv4/{}", c.round() as i64)));
                }
            }
        });
        if let Some(c) = first_number(&self.x.dna.est) {
            ui.add_space(4.0);
            let best = likely_groups(c);
            if best.is_empty() {
                ui.label(crate::i18n::tr("Type an amount above 0."));
            }
            for (n, g) in best.iter().enumerate() {
                let (avg, long, _) = GROUPS[*g];
                ui.label(RichText::new(crate::i18n::trf("{}{} (about {:.0} cM on average)", &["", "", " (about ", " cM on average)"], &[(if n == 0 { "Most likely: " } else { "Also possible: " }).to_string(), (long).to_string(), format!("{:.0}", avg)])).strong());
            }
            if c > 3800.0 {
                ui.label(crate::i18n::tr("More than a parent shares: possibly an identical twin, or a second copy of your own test."));
            }
        }
        ui.add_space(10.0);
        ui.label(RichText::new(crate::i18n::tr("Average DNA shared by relationship")).strong());
        egui::Grid::new("dna_groups").striped(true).spacing([16.0, 4.0]).show(ui, |ui| {
            ui.label(RichText::new(crate::i18n::tr("About")).strong());
            ui.label(RichText::new(crate::i18n::tr("Relationships")).strong());
            ui.end_row();
            for (avg, long, _) in GROUPS {
                ui.label(crate::i18n::trf("{:.0} cM", &["", " cM"], &[format!("{:.0}", avg)]));
                ui.label(crate::i18n::trv(long));
                ui.end_row();
            }
        });
        ui.add_space(6.0);
        ui.label(RichText::new(crate::i18n::tr("These are averages worked out from how DNA is inherited. Real amounts vary widely around them: a 1st cousin can share anywhere from about half to double the average, and distant cousins often show more than the average or nothing at all. Use them as a guide alongside your tree, dates and places.")).small().weak());
    }

    fn dna_windows(&mut self, ctx: &egui::Context, _act: &mut Option<Action>) {
        let si = self.x.dna.sel;
        // test details
        if self.x.dna.details {
            let mut open = true;
            let mut delete = false;
            crate::look::window_of("dna.details", crate::look::wtitle(crate::i18n::tr("DNA test details"))).open(&mut open).resizable(false).show(ctx, |ui| {
                let who = self.db.dna[si].person.filter(|p| self.db.people.contains_key(p)).map(|p| self.db.label(p)).unwrap_or_else(|| "Not chosen".to_string());
                egui::Grid::new("dna_details").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    ui.label(crate::i18n::tr("Who took the test"));
                    ui.label(RichText::new(who).strong());
                    ui.end_row();
                    ui.label("");
                    ui.add(egui::TextEdit::singleline(&mut self.x.dna.person_q).hint_text(crate::i18n::tr("Type a name to choose someone")).desired_width(260.0));
                    ui.end_row();
                    let q = self.x.dna.person_q.trim().to_string();
                    if !q.is_empty() {
                        for id in self.db.sorted(&q).into_iter().take(6) {
                            ui.label("");
                            if ui.button(self.db.label(id)).clicked() {
                                self.db.dna[si].person = Some(id);
                                self.x.dna.person_q.clear();
                                self.dirty = true;
                            }
                            ui.end_row();
                        }
                    }
                    ui.label(crate::i18n::tr("Type of test"));
                    let t = &mut self.db.dna[si];
                    egui::ComboBox::from_id_salt("dna_kind").selected_text(KINDS.get(t.kind as usize).copied().unwrap_or("Autosomal")).show_ui(ui, |ui| {
                        for (k, n) in KINDS.iter().enumerate() {
                            if ui.selectable_label(t.kind as usize == k, crate::i18n::trv(n)).clicked() {
                                t.kind = k as u8;
                            }
                        }
                    });
                    ui.end_row();
                    if t.kind == 1 && t.person.and_then(|p| self.db.people.get(&p)).is_some_and(|p| p.sex == "F") {
                        ui.label("");
                        ui.colored_label(Color32::from_rgb(220, 120, 40), crate::i18n::tr("Only men carry Y-DNA. A woman's father's line is traced by testing her father, brother or a paternal uncle or cousin."));
                        ui.end_row();
                    }
                    ui.label(crate::i18n::tr("Testing company"));
                    let t = &mut self.db.dna[si];
                    egui::ComboBox::from_id_salt("dna_co").selected_text(if t.company.is_empty() { "Choose".to_string() } else { t.company.clone() }).show_ui(ui, |ui| {
                        for c in COMPANIES {
                            if ui.selectable_label(t.company == *c, crate::i18n::trv(c)).clicked() {
                                t.company = c.to_string();
                            }
                        }
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("Kit number or user name"));
                    ui.add(egui::TextEdit::singleline(&mut t.kit).desired_width(260.0));
                    ui.end_row();
                    ui.label(crate::i18n::tr("Results date"));
                    ui.add(egui::TextEdit::singleline(&mut t.date).hint_text(crate::i18n::tr("e.g. Mar 2024")).desired_width(260.0));
                    ui.end_row();
                    ui.label(crate::i18n::tr("Notes"));
                    ui.add(egui::TextEdit::multiline(&mut t.notes).desired_rows(3).desired_width(260.0));
                    ui.end_row();
                });
                ui.separator();
                if self.x.dna.confirm_delete {
                    ui.colored_label(Color32::from_rgb(220, 120, 40), crate::i18n::tr("Delete this test with its ethnicity estimate and all its matches?"));
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::tr("Yes, delete it")).clicked() {
                            delete = true;
                        }
                        if ui.button(crate::i18n::tr("Keep it")).clicked() {
                            self.x.dna.confirm_delete = false;
                        }
                    });
                } else if ui.button(crate::i18n::tr("Delete this test...")).clicked() {
                    self.x.dna.confirm_delete = true;
                }
            });
            if delete {
                self.db.dna.remove(si);
                self.x.dna.sel = 0;
                self.x.dna.details = false;
                self.x.dna.confirm_delete = false;
                self.x.next_label = Some("Deleted a DNA test".to_string());
                self.dirty = true;
                return;
            }
            if !open {
                self.x.dna.details = false;
                self.x.dna.confirm_delete = false;
                self.dirty = true;
            }
        }
        // paste ethnicity
        if let Some(mut text) = self.x.dna.paste.take() {
            let mut open = true;
            let mut keep = true;
            crate::look::window(crate::look::wtitle(crate::i18n::tr("Paste an ethnicity estimate"))).open(&mut open).collapsible(false).default_width(460.0).show(ctx, |ui| {
                ui.label(crate::i18n::tr("On the testing company's site, select the list of regions with their percentages, copy it, and paste it here. You can also type one region per line, such as \"Scotland 32%\"."));
                egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                    ui.add(egui::TextEdit::multiline(&mut text).desired_rows(10).desired_width(f32::INFINITY));
                });
                let found = parse_regions(&text);
                ui.label(crate::i18n::trf("Found {} region(s){}", &["Found ", " region(s)", ""], &[(found.len()).to_string(), (if found.is_empty() { String::new() } else { format!(", adding up to {:.0}%", found.iter().map(|r| r.share()).sum::<f32>()) }).to_string()]));
                for r in found.iter().take(12) {
                    ui.label(RichText::new(format!("{}  {}{}", r.name, r.pct_text(), if r.group.is_empty() { String::new() } else { format!("   ({})", r.group) })).small());
                }
                ui.horizontal(|ui| {
                    if ui.add_enabled(!found.is_empty(), egui::Button::new(crate::i18n::tr("Replace the estimate with these"))).clicked() {
                        self.db.dna[si].regions = found.clone();
                        self.x.next_label = Some("Pasted a DNA ethnicity estimate".to_string());
                        self.dirty = true;
                        keep = false;
                    }
                    if ui.add_enabled(!found.is_empty(), egui::Button::new(crate::i18n::tr("Add to the estimate"))).clicked() {
                        self.db.dna[si].regions.extend(found.clone());
                        self.x.next_label = Some("Added to a DNA ethnicity estimate".to_string());
                        self.dirty = true;
                        keep = false;
                    }
                });
            });
            if open && keep {
                self.x.dna.paste = Some(text);
            }
        }
        // add or edit a match
        if let Some((i, mut m)) = self.x.dna.edit.take() {
            let mut open = true;
            let mut done = false;
            let mut delete = false;
            crate::look::window(crate::look::wtitle(if i == usize::MAX { crate::i18n::tr("Add a DNA match") } else { crate::i18n::tr("DNA match") })).open(&mut open).collapsible(false).resizable(false).show(ctx, |ui| {
                let num = |ui: &mut egui::Ui, v: &mut Option<f32>, hint: &str| {
                    let mut s = v.map(|x| if x.fract() == 0.0 { format!("{:.0}", x) } else { format!("{}", x) }).unwrap_or_default();
                    if ui.add(egui::TextEdit::singleline(&mut s).hint_text(hint).desired_width(90.0)).changed() {
                        *v = first_number(&s);
                    }
                };
                egui::Grid::new("dna_edit").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                    ui.label(crate::i18n::tr("Name"));
                    ui.add(egui::TextEdit::singleline(&mut m.name).desired_width(260.0));
                    ui.end_row();
                    ui.label(crate::i18n::tr("Shared cM"));
                    ui.horizontal(|ui| {
                        num(ui, &mut m.cm, crate::i18n::tr("e.g. 212"));
                        if let Some(c) = m.cm {
                            ui.label(RichText::new(crate::i18n::trv(likely(Some(c)))).weak());
                        }
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("Percent shared"));
                    num(ui, &mut m.pct, crate::i18n::tr("if no cM"));
                    ui.end_row();
                    ui.label(crate::i18n::tr("Segments"));
                    let mut seg = m.segments.map(|x| x as f32);
                    num(ui, &mut seg, crate::i18n::tr("e.g. 9"));
                    m.segments = seg.map(|x| x as u32);
                    ui.end_row();
                    ui.label(crate::i18n::tr("Longest segment (cM)"));
                    num(ui, &mut m.longest, crate::i18n::tr("e.g. 45"));
                    ui.end_row();
                    ui.label(crate::i18n::tr("Company's prediction"));
                    ui.add(egui::TextEdit::singleline(&mut m.predicted).hint_text(crate::i18n::tr("e.g. 2nd-3rd cousin")).desired_width(260.0));
                    ui.end_row();
                    ui.label(crate::i18n::tr("Side"));
                    egui::ComboBox::from_id_salt("dna_m_side").selected_text(if m.side.is_empty() { "Not known".to_string() } else { m.side.clone() }).show_ui(ui, |ui| {
                        for s in SIDES {
                            if ui.selectable_label(m.side == *s, if s.is_empty() { crate::i18n::tr("Not known") } else { s }).clicked() {
                                m.side = s.to_string();
                            }
                        }
                    });
                    ui.end_row();
                    ui.label(crate::i18n::tr("In my tree"));
                    let cur = m.link.filter(|p| self.db.people.contains_key(p)).map(|p| self.db.label(p)).unwrap_or_else(|| "Not linked".to_string());
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(cur).strong());
                        if m.link.is_some() && ui.small_button(crate::i18n::tr("Unlink")).clicked() {
                            m.link = None;
                        }
                    });
                    ui.end_row();
                    ui.label("");
                    ui.add(egui::TextEdit::singleline(&mut self.x.dna.link_q).hint_text(crate::i18n::tr("Type a name to link this match")).desired_width(260.0));
                    ui.end_row();
                    let q = self.x.dna.link_q.trim().to_string();
                    if !q.is_empty() {
                        for id in self.db.sorted(&q).into_iter().take(6) {
                            ui.label("");
                            if ui.button(self.db.label(id)).clicked() {
                                m.link = Some(id);
                                self.x.dna.link_q.clear();
                            }
                            ui.end_row();
                        }
                    }
                    ui.label(crate::i18n::tr("Notes"));
                    ui.add(egui::TextEdit::multiline(&mut m.notes).hint_text(crate::i18n::tr("Shared surnames, where their tree goes, messages...")).desired_rows(3).desired_width(260.0));
                    ui.end_row();
                });
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.add_enabled(!m.name.trim().is_empty(), egui::Button::new(crate::i18n::tr("Save"))).clicked() {
                        done = true;
                    }
                    if i != usize::MAX && ui.button(crate::i18n::tr("Delete this match")).clicked() {
                        delete = true;
                    }
                });
            });
            if done {
                let list = &mut self.db.dna[si].matches;
                if i == usize::MAX {
                    list.push(m);
                    self.x.next_label = Some("Added a DNA match".to_string());
                } else if i < list.len() {
                    list[i] = m;
                    self.x.next_label = Some("Changed a DNA match".to_string());
                }
                self.dirty = true;
            } else if delete {
                if i < self.db.dna[si].matches.len() {
                    self.db.dna[si].matches.remove(i);
                }
                self.x.next_label = Some("Deleted a DNA match".to_string());
                self.dirty = true;
            } else if open {
                self.x.dna.edit = Some((i, m));
            }
        }
        // import a match list
        if let Some(mut imp) = self.x.dna.import.take() {
            let mut open = true;
            let mut add: Option<Vec<DnaMatch>> = None;
            crate::look::window(crate::look::wtitle(crate::i18n::tr("Import DNA matches"))).open(&mut open).collapsible(false).default_width(620.0).show(ctx, |ui| {
                ui.label(crate::i18n::trf("{}: {} row(s)", &["", ": ", " row(s)"], &[(imp.file).to_string(), (imp.rows.len().saturating_sub(1)).to_string()]));
                ui.label(RichText::new(crate::i18n::tr("Check which column holds each detail. Most are found automatically; change any that are wrong.")).small());
                let headers = imp.rows[0].clone();
                egui::Grid::new("dna_imp").num_columns(2).spacing([10.0, 4.0]).show(ui, |ui| {
                    for (fi, f) in FIELDS.iter().enumerate() {
                        ui.label(crate::i18n::trv(f));
                        let slot = imp.map.get_mut(fi);
                        let shown = slot.and_then(|c| headers.get(c)).cloned().unwrap_or_else(|| "(not in this file)".to_string());
                        egui::ComboBox::from_id_salt(("dna_imp_col", fi)).selected_text(shown).width(260.0).show_ui(ui, |ui| {
                            if ui.selectable_label(slot.is_none(), crate::i18n::tr("(not in this file)")).clicked() {
                                *slot = None;
                            }
                            for (ci, h) in headers.iter().enumerate() {
                                if ui.selectable_label(*slot == Some(ci), h.as_str()).clicked() {
                                    *slot = Some(ci);
                                }
                            }
                        });
                        ui.end_row();
                    }
                });
                let found = rows_to_matches(&imp.rows, &imp.map);
                let existing: HashSet<(String, i64)> = self.db.dna[si].matches.iter().map(|m| (m.name.to_lowercase(), (m.cm.unwrap_or(-1.0) * 10.0) as i64)).collect();
                let new: Vec<DnaMatch> = found.iter().filter(|m| !existing.contains(&(m.name.to_lowercase(), (m.cm.unwrap_or(-1.0) * 10.0) as i64))).cloned().collect();
                ui.separator();
                ui.label(RichText::new(crate::i18n::tr("First rows, as they will be added")).strong());
                egui::Grid::new("dna_imp_prev").striped(true).spacing([12.0, 3.0]).show(ui, |ui| {
                    for h in ["Name", "cM", "%", "Segments", "Longest", "Prediction", "Side"] {
                        ui.label(RichText::new(crate::i18n::trv(h)).small().strong());
                    }
                    ui.end_row();
                    for m in found.iter().take(6) {
                        ui.label(RichText::new(m.name.as_str()).small());
                        ui.label(RichText::new(m.cm.map(|c| format!("{:.0}", c)).unwrap_or_default()).small());
                        ui.label(RichText::new(m.pct.map(|c| format!("{:.2}", c)).unwrap_or_default()).small());
                        ui.label(RichText::new(m.segments.map(|c| c.to_string()).unwrap_or_default()).small());
                        ui.label(RichText::new(m.longest.map(|c| format!("{:.0}", c)).unwrap_or_default()).small());
                        ui.label(RichText::new(m.predicted.as_str()).small());
                        ui.label(RichText::new(m.side.as_str()).small());
                        ui.end_row();
                    }
                });
                if found.iter().all(|m| m.cm.is_none()) && found.iter().any(|m| m.pct.is_some()) {
                    ui.label(RichText::new(crate::i18n::tr("This file gives percent shared rather than cM (as 23andMe does). The percent is kept; type the cM in later if you know it.")).small().weak());
                }
                ui.separator();
                let skip = found.len() - new.len();
                ui.label(crate::i18n::trf("{} new match(es){}", &["", " new match(es)", ""], &[(new.len()).to_string(), (if skip > 0 { format!("; {} already in the list will be skipped", skip) } else { String::new() }).to_string()]));
                if ui.add_enabled(!new.is_empty(), egui::Button::new(crate::i18n::trf("Add {} match(es)", &["Add ", " match(es)"], &[(new.len()).to_string()]))).clicked() {
                    add = Some(new);
                }
            });
            if let Some(list) = add {
                let n = list.len();
                self.db.dna[si].matches.extend(list);
                self.x.next_label = Some(format!("Imported {} DNA match(es)", n));
                self.status = crate::i18n::trf("Added {} DNA match(es) from {}.", &["Added ", " DNA match(es) from ", "."], &[(n).to_string(), (imp.file).to_string()]);
                self.dirty = true;
            } else if open {
                self.x.dna.import = Some(imp);
            }
        }
    }
}
