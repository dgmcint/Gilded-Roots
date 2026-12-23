//! frame_dialogs: part of the frame loop (see update.rs).

use super::*;

impl App {
    /// The yes/no question boxes (delete, unlink, replace...) and what happens on the answer.
    pub(crate) fn question_dialog(&mut self, ctx: &egui::Context) {
        let mut done: Option<bool> = None;
        if let Some(d) = self.dlg.as_mut() {
            let title = match d.kind {
                Kind::Father => "Add father",
                Kind::Mother => "Add mother",
                Kind::Spouse => "Add spouse",
                Kind::Child(_) => "Add child",
                Kind::Person => "Add person",
                Kind::ParentIn(_, true) => "Add father to this family",
                Kind::ParentIn(_, false) => "Add mother to this family",
                Kind::NewParent(true) => "Add another father (new set of parents)",
                Kind::NewParent(false) => "Add another mother (new set of parents)",
                Kind::Sibling => "Add brother or sister",
                Kind::PartnerIn(_, true) => "Add husband to this family",
                Kind::PartnerIn(_, false) => "Add wife to this family",
            };
            let lock = matches!(d.kind, Kind::Father | Kind::Mother | Kind::Spouse);
            crate::look::window(crate::look::wtitle(crate::i18n::trv(title)))
                .collapsible(false)
                .resizable(false)
                .pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center())
                .show(ctx, |ui| {
                    ui.set_min_width(440.0);
                    let mut name_resp = None;
                    egui::Grid::new("add_grid").num_columns(2).spacing([10.0, 6.0]).show(ui, |ui| {
                        ui.label(crate::i18n::tr("Full name"));
                        let te = ui.add(egui::TextEdit::singleline(&mut d.name).desired_width(300.0));
                        if d.fresh > 0 {
                            te.request_focus();
                            d.fresh -= 1;
                            ctx.request_repaint();
                        }
                        name_resp = Some(te);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Sex"));
                        ui.add_enabled_ui(!lock, |ui| {
                            let st = match d.sex.as_str() {
                                "F" => "Female",
                                "M" => "Male",
                                _ => "Unknown",
                            };
                            egui::ComboBox::from_id_salt("dsex").selected_text(crate::i18n::trv(st)).show_ui(ui, |ui| {
                                ui.selectable_value(&mut d.sex, "M".to_string(), crate::i18n::tr("Male"));
                                ui.selectable_value(&mut d.sex, "F".to_string(), crate::i18n::tr("Female"));
                                ui.selectable_value(&mut d.sex, String::new(), crate::i18n::tr("Unknown"));
                            });
                        });
                        ui.end_row();
                        ui.label(crate::i18n::tr("Born"));
                        ditto(ui, &mut d.bd, |t| t.hint_text(crate::i18n::tr("e.g. 12 Mar 1921, about 1850")).desired_width(300.0), &mut self.x.ditto_date);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Birthplace"));
                        ditto(ui, &mut d.bp, |t| t.desired_width(300.0), &mut self.x.ditto_place);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Died"));
                        ditto(ui, &mut d.dd, |t| t.desired_width(300.0), &mut self.x.ditto_date);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Place of death"));
                        ditto(ui, &mut d.dp, |t| t.desired_width(300.0), &mut self.x.ditto_place);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Buried"));
                        ditto(ui, &mut d.bud, |t| t.desired_width(300.0), &mut self.x.ditto_date);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Burial place"));
                        ditto(ui, &mut d.bup, |t| t.desired_width(300.0), &mut self.x.ditto_place);
                        ui.end_row();
                        ui.label(crate::i18n::tr("Living"));
                        ui.checkbox(&mut d.living, crate::i18n::tr("Living (kept private when printing or exporting)"));
                        ui.end_row();
                        ui.label(crate::i18n::tr("Notes"));
                        ui.add(egui::TextEdit::multiline(&mut d.notes).desired_rows(3).desired_width(300.0));
                        ui.end_row();
                    });
                    ui.label(RichText::new(crate::i18n::tr("Only the name is required. Everything else can be added later.")).small().weak());
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        let r = ui.button(crate::i18n::tr("Add"));
                        crate::tour::mark("dlg_add", r.rect);
                        if r.clicked() && !d.name.trim().is_empty() {
                            done = Some(true);
                        }
                        if ui.button(crate::i18n::tr("Cancel")).clicked() {
                            done = Some(false);
                        }
                    });
                    let enter = name_resp.map(|t| t.lost_focus()).unwrap_or(false) && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    if enter && !d.name.trim().is_empty() {
                        done = Some(true);
                    }
                    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                        done = Some(false);
                    }
                });
        }
        if let Some(ok) = done {
            let d = self.dlg.take().unwrap();
            if ok {
                self.create(d);
                self.dirty = true;
            }
        }
    }
}
