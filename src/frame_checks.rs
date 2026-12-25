//! frame_checks: part of the frame loop (see update.rs).

use super::*;

impl App {
    /// Check data, merge, find duplicates, reports, verify and the link-person windows.
    pub(crate) fn check_windows(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        if self.check_open {
            let mut open = true;
            let issues = self.db.check();
            let mut go_to: Option<u32> = None;
            let mut look = false;
            let mut fix = false;
            crate::look::window_of("check_open", crate::look::wtitle(crate::i18n::tr("Data checker"))).open(&mut open).default_size([560.0, 420.0]).show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button(crate::i18n::tr("Look for broken links")).on_hover_text(crate::i18n::tr("Links to people, families, sources, repositories or shared notes that are no longer in the tree, often left by an old file")).clicked() {
                        look = true;
                    }
                    if let Some(b) = &self.x.broken {
                        if b.is_empty() {
                            ui.label(crate::i18n::tr("No broken links."));
                        } else if ui.button(crate::i18n::tr("Repair them")).on_hover_text(crate::i18n::tr("Takes the broken links out. Undo (Ctrl+Z) puts them back.")).clicked() {
                            fix = true;
                        }
                    }
                });
                if let Some(b) = &self.x.broken {
                    for line in b {
                        ui.label(format!("  - {line}"));
                    }
                }
                ui.separator();
                ui.label(crate::i18n::trf("{} thing(s) worth a look. Click a name to open that person.", &["", " thing(s) worth a look. Click a name to open that person."], &[(issues.len()).to_string()]));
                let quiet: Vec<u32> = self.db.people.iter().filter(|(_, p)| p.no_warn).map(|(i, _)| *i).collect();
                if !quiet.is_empty() {
                    egui::CollapsingHeader::new(RichText::new(crate::i18n::trf("People you asked not to be warned about ({})", &["People you asked not to be warned about (", ")"], &[quiet.len().to_string()])).small()).id_salt("no_warn").show(ui, |ui| {
                        for id in quiet {
                            ui.horizontal(|ui| {
                                if ui.link(self.db.label(id)).clicked() {
                                    go_to = Some(id);
                                }
                                if ui.small_button(crate::i18n::tr("Warn me again")).clicked() {
                                    if let Some(p) = self.db.people.get_mut(&id) {
                                        p.no_warn = false;
                                    }
                                    self.dirty = true;
                                }
                            });
                        }
                    });
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (id, msg) in &issues {
                        ui.horizontal(|ui| {
                            if ui.link(self.db.label(*id)).clicked() {
                                go_to = Some(*id);
                            }
                            ui.label(msg.as_str());
                        });
                    }
                });
            });
            if look {
                self.x.broken = Some(crate::repair::repair_links(&mut self.db.clone()));
            }
            if fix {
                let said = crate::repair::repair_links(&mut self.db);
                self.x.next_label = Some("Repair broken links".into());
                self.dirty = true;
                self.status = crate::i18n::trf("Repaired: {}.", &["Repaired: ", "."], &[said.join("; ")]);
                self.x.broken = Some(Vec::new());
            }
            if !open {
                self.x.broken = None;
            }
            self.check_open = open;
            if let Some(id) = go_to {
                *act = Some(Action::Open(id));
            }
        }

        if self.merge_open {
            let mut open = true;
            let mut do_merge: Option<(u32, u32)> = None;
            match self.sel.filter(|i| self.db.people.contains_key(i)) {
                None => open = false,
                Some(me) => {
                    let mut others: Vec<u32> = self.db.people.keys().copied().filter(|i| *i != me).collect();
                    others.sort_by_key(|i| self.db.people[i].name.to_lowercase());
                    crate::look::window_of("merge_open", crate::look::wtitle(crate::i18n::tr("Merge with another person"))).open(&mut open).default_size([460.0, 220.0]).show(ctx, |ui| {
                        ui.label(crate::i18n::trf("Keep: {}", &["Keep: ", ""], &[(self.db.label(me)).to_string()]));
                        ui.label(crate::i18n::tr("Choose the other record of this person. You will see both side by side and confirm before anything is merged."));
                        let shown = self.merge_other.filter(|i| self.db.people.contains_key(i)).map(|i| self.db.label(i)).unwrap_or_else(|| "Choose...".to_string());
                        egui::ComboBox::from_id_salt("mergeother").selected_text(shown).width(380.0).show_ui(ui, |ui| {
                            for id in &others {
                                if ui.selectable_label(self.merge_other == Some(*id), format!("{}  #{}", self.db.label(*id), id)).clicked() {
                                    self.merge_other = Some(*id);
                                }
                            }
                        });
                        ui.horizontal(|ui| {
                            ui.label(crate::i18n::tr("or type the person's ID (#):"));
                            ui.add(egui::TextEdit::singleline(&mut self.merge_id).desired_width(70.0));
                        });
                        if let Ok(n) = self.merge_id.trim().trim_start_matches('#').parse::<u32>() {
                            if n != me && self.db.people.contains_key(&n) {
                                self.merge_other = Some(n);
                            }
                        }
                        if let Some(o) = self.merge_other {
                            if ui.button(crate::i18n::tr("Compare and merge...")).clicked() {
                                do_merge = Some((me, o));
                            }
                        }
                    });
                }
            }
            if let Some((a, b)) = do_merge {
                self.start_review(a, b);
                open = false;
            }
            self.merge_open = open;
        }

        if self.dup_open {
            let mut open = true;
            let mut merge: Option<(u32, u32)> = None;
            let mut ignore: Option<(u32, u32)> = None;
            let mut rescan = false;
            crate::look::window_of("dup_open", crate::look::wtitle(crate::i18n::tr("Possible duplicates"))).open(&mut open).default_size([580.0, 440.0]).show(ctx, |ui| {
                ui.label(crate::i18n::trf("{} possible duplicate pair(s).", &["", " possible duplicate pair(s)."], &[(self.dups.len()).to_string()]));
                if ui.button(crate::i18n::tr("Scan again")).clicked() {
                    rescan = true;
                }
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for (a, b, why) in &self.dups {
                        if !self.db.people.contains_key(a) || !self.db.people.contains_key(b) {
                            continue;
                        }
                        ui.group(|ui| {
                            ui.label(RichText::new(why.as_str()).small().weak());
                            ui.horizontal(|ui| {
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(format!("{}  #{}", self.db.label(*a), a)).strong());
                                    ui.label(self.db.people[a].bp.as_str());
                                });
                                ui.vertical(|ui| {
                                    ui.label(RichText::new(format!("{}  #{}", self.db.label(*b), b)).strong());
                                    ui.label(self.db.people[b].bp.as_str());
                                });
                            });
                            ui.horizontal(|ui| {
                                if ui.button(crate::i18n::tr("Compare and merge...")).clicked() {
                                    merge = Some((*a, *b));
                                }
                                if ui.button(crate::i18n::tr("Not the same")).clicked() {
                                    ignore = Some((*a, *b));
                                }
                            });
                        });
                    }
                });
            });
            self.dup_open = open;
            if let Some((a, b)) = merge {
                self.start_review(a, b);
            }
            if let Some(pair) = ignore {
                self.dup_ignore.insert(pair);
                self.dups.retain(|x| (x.0, x.1) != pair);
            }
            if rescan {
                self.dups = self.db.duplicate_pairs().into_iter().filter(|x| !self.dup_ignore.contains(&(x.0, x.1))).collect();
            }
        }

        if self.report_open {
            let mut open = true;
            let mut save_text: Option<String> = None;
            let mut look = false;
            if let Some(r) = &self.report {
                crate::look::window_of("report_open", crate::look::wtitle(crate::i18n::tr("Import report"))).open(&mut open).default_size([620.0, 520.0]).show(ctx, |ui| {
                    ui.label(RichText::new(r.file.to_string()).strong());
                    let mut from = String::new();
                    if r.rebuilt {
                        from.push_str(&format!("From {}. ", r.program));
                    } else if !r.program.is_empty() {
                        from.push_str(&format!("Written by {}. ", r.program));
                    }
                    if !r.gedcom_version.is_empty() {
                        from.push_str(&format!("GEDCOM {}. ", r.gedcom_version));
                    }
                    from.push_str(&format!("Character set: {}.", r.charset));
                    ui.label(from);
                    ui.add_space(6.0);
                    ui.label(crate::i18n::trf("{} people, {} families, {} sources ({} citations), {} shared notes, {} other names, {} events and facts, {} photos/documents.", &["", " people, ", " families, ", " sources (", " citations), ", " shared notes, ", " other names, ", " events and facts, ", " photos/documents."], &[(r.people).to_string(), (r.families).to_string(), (r.sources).to_string(), (r.citations).to_string(), (r.notes).to_string(), (r.alt_names).to_string(), (r.events).to_string(), (r.media).to_string()]));
                    if r.media > 0 {
                        ui.label(crate::i18n::trf("Photos and documents: {} found and copied in, {} not found next to the file (their names are kept).", &["Photos and documents: ", " found and copied in, ", " not found next to the file (their names are kept)."], &[(r.media_found).to_string(), (r.media_missing).to_string()]));
                        if r.rebuilt && r.media_missing > 0 && ui.button(crate::i18n::tr("Find missing photos and files...")).clicked() {
                            look = true;
                        }
                    }
                    ui.add_space(6.0);
                    if r.rebuilt {
                        // (what a record cannot hold is told in the notes below)
                    } else if r.lost.is_empty() {
                        ui.colored_label(Color32::from_rgb(90, 190, 110), crate::i18n::tr("Nothing was lost: every line of the file will appear again when you export."));
                    } else {
                        ui.colored_label(Color32::from_rgb(225, 70, 70), crate::i18n::trf("{} piece(s) of the file would NOT appear in an export:", &["", " piece(s) of the file would NOT appear in an export:"], &[(r.lost.len()).to_string()]));
                        egui::ScrollArea::vertical().id_salt("lostlist").max_height(150.0).show(ui, |ui| {
                            for l in &r.lost {
                                ui.label(RichText::new(l).monospace());
                            }
                        });
                    }
                    if !r.kept.is_empty() {
                        ui.add_space(6.0);
                        egui::CollapsingHeader::new(crate::i18n::trf("{} item(s) kept exactly as read (this app has no field for them, but they are saved and written back)", &["", " item(s) kept exactly as read (this app has no field for them, but they are saved and written back)"], &[(r.kept_total()).to_string()])).show(ui, |ui| {
                            egui::ScrollArea::vertical().id_salt("keptlist").max_height(150.0).show(ui, |ui| {
                                for (k, n) in &r.kept {
                                    ui.label(RichText::new(format!("{:>5}  {}", n, k)).monospace());
                                }
                            });
                        });
                    }
                    if !r.warnings.is_empty() {
                        ui.add_space(6.0);
                        egui::CollapsingHeader::new(crate::i18n::trf("{} note(s) about the file", &["", " note(s) about the file"], &[(r.warnings.len()).to_string()])).default_open(true).show(ui, |ui| {
                            egui::ScrollArea::vertical().id_salt("warnlist").max_height(120.0).show(ui, |ui| {
                                for w in r.warnings.iter().take(200) {
                                    ui.label(w);
                                }
                            });
                        });
                    }
                    ui.add_space(8.0);
                    if ui.button(crate::i18n::tr("Save this report as a text file...")).clicked() {
                        let mut t = format!("Import report for {}\n{}\nCharacter set: {}\n\n", r.file, r.program, r.charset);
                        t.push_str(&format!("{} people, {} families, {} sources, {} citations, {} shared notes, {} other names, {} events, {} media\n\n", r.people, r.families, r.sources, r.citations, r.notes, r.alt_names, r.events, r.media));
                        t.push_str(&format!("Would not appear in an export ({}):\n", r.lost.len()));
                        for l in &r.lost {
                            t.push_str(&format!("  {}\n", l));
                        }
                        t.push_str("\nKept exactly as read:\n");
                        for (k, n) in &r.kept {
                            t.push_str(&format!("  {:>5}  {}\n", n, k));
                        }
                        t.push_str("\nNotes:\n");
                        for w in &r.warnings {
                            t.push_str(&format!("  {}\n", w));
                        }
                        save_text = Some(t);
                    }
                });
            }
            self.report_open = open;
            if look {
                self.find_missing_pick();
            }
            if let Some(t) = save_text {
                if let Some(p) = rfd::FileDialog::new().set_file_name("import-report.txt").save_file() {
                    self.status = match atomic_write(&p, t.as_bytes()) {
                        Ok(_) => format!("Saved {}", p.display()),
                        Err(e) => format!("Could not save: {}", e),
                    };
                }
            }
        }

        if self.verify_open {
            let mut open = true;
            let mut again = false;
            crate::look::window_of("verify_open", crate::look::wtitle(crate::i18n::tr("Backup check"))).open(&mut open).default_size([540.0, 380.0]).show(ctx, |ui| {
                ui.label(crate::i18n::tr("Each backup is read back and compared with its checksum."));
                if self.verify_results.is_empty() {
                    ui.label(crate::i18n::tr("No dated backups yet."));
                }
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    for (name, r) in &self.verify_results {
                        match r {
                            Ok(n) => {
                                ui.label(crate::i18n::trf("OK        {}   ({} people)", &["OK        ", "   (", " people)"], &[(name).to_string(), (n).to_string()]));
                            }
                            Err(e) => {
                                ui.colored_label(Color32::from_rgb(225, 70, 70), format!("DAMAGED   {}   {}", name, e));
                            }
                        }
                    }
                });
                ui.separator();
                ui.label(self.media_gap.as_str());
                if ui.button(crate::i18n::tr("Check again")).clicked() {
                    again = true;
                }
            });
            self.verify_open = open;
            if again {
                self.run_verify();
            }
        }

        if self.link.is_some() {
            let mut close = false;
            let mut chosen: Option<(u32, Option<u32>, bool, u32)> = None;
            let mut cands: Vec<(u32, String)> = Vec::new();
            if let Some(l) = self.link.as_ref() {
                cands = self.db.sorted(&l.q).into_iter().filter(|i| *i != l.child).take(12).map(|i| (i, self.db.label(i))).collect();
            }
            if let Some(l) = self.link.as_mut() {
                crate::look::window(crate::look::wtitle(crate::i18n::tr("Link an existing person as a parent"))).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(crate::i18n::tr("Search"));
                        ui.text_edit_singleline(&mut l.q);
                    });
                    if l.fid.is_none() {
                        ui.horizontal(|ui| {
                            ui.radio_value(&mut l.father, true, crate::i18n::tr("as father / first parent"));
                            ui.radio_value(&mut l.father, false, crate::i18n::tr("as mother / second parent"));
                        });
                    }
                    ui.separator();
                    for (i, lbl) in &cands {
                        if ui.link(lbl.as_str()).clicked() {
                            chosen = Some((l.child, l.fid, l.father, *i));
                        }
                    }
                    if cands.is_empty() {
                        ui.weak(crate::i18n::tr("No matching people."));
                    }
                    ui.separator();
                    if ui.button(crate::i18n::tr("Cancel")).clicked() {
                        close = true;
                    }
                });
            }
            if let Some((c, f, fa, p)) = chosen {
                self.db.add_parent(c, f, fa, p);
                self.dirty = true;
                close = true;
            }
            if close {
                self.link = None;
            }
        }
    }
}
