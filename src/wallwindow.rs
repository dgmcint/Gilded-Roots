//! The wall chart window: choosing the kind, sheet, look and people, the preview, and saving the PDF.

use super::*;

fn smallest_words(names: f32, least: f32) -> (&'static str, bool) {
    if least < 5.0 || names < 6.0 {
        ("Too small to read. A larger sheet, a wider roll, more strips or fewer generations would help.", false)
    } else if names < 8.0 || least < 6.0 {
        ("Small: ink spreads a little on plan paper, so keep names at 8 pt or more if you can.", false)
    } else if names < 10.0 {
        ("Readable up close. To read it standing back, names should be 10 to 12 pt or more.", true)
    } else {
        ("A good size to read on a wall.", true)
    }
}

impl App {
    pub(crate) fn open_wallchart(&mut self, root: u32) {
        let w = &mut self.x.wall;
        if w.root != root {
            *w = State { root, tile_a4: w.tile_a4, ..State::default() };
        }
        w.open = crate::winframe::ask("wall.open");
    }

    pub(crate) fn wallchart_window(&mut self, ctx: &egui::Context) {
        if !self.x.wall.open {
            // a save that is still running finishes even if the window is closed
            if self.x.wall.saving.is_some() {
                self.wall_saved(ctx);
            }
            return;
        }
        let root = self.x.wall.root;
        if !self.db.people.contains_key(&root) {
            self.x.wall.open = false;
            return;
        }
        // the tree as it stands; read again when something in it, or what may be printed, changes
        let sig = self.x.last_hash ^ ((self.settings.hide_living as u64) << 1) ^ self.settings.show_lds as u64;
        if self.x.wall.src.as_ref().map(|s| s.0) != Some(sig) {
            let mut s = Source::new(self.print_db(), root);
            s.lds = self.settings.show_lds;
            self.x.wall.src = Some((sig, Arc::new(s)));
        }
        let mut o = self.x.wall.o.clone().unwrap_or_else(|| Opts { zoom: 1.0, dx: 0.0, dy: 0.0, ..self.settings.wall.clone() });
        let src = self.x.wall.src.as_ref().map(|s| s.1.clone()).expect("just made");
        let mut open = true;
        let mut save: Option<bool> = None;
        let who = self.db.label(root);
        let room = ctx.screen_rect().size() - vec2(60.0, 90.0);
        crate::look::window_of("wall.open", crate::look::wtitle(tr("Wall chart"))).open(&mut open).default_size([room.x.min(1180.0), room.y.min(760.0)]).min_width(700.0).show(ctx, |ui| {
            // the choices on the left, the sheet in all the rest
            let full = ui.available_rect_before_wrap();
            ui.allocate_rect(full, Sense::hover());
            let (left, right) = full.split_left_right_at_x(full.left() + 318.0);
            {
                let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(left));
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.set_width(300.0);
                    ui.label(RichText::new(who).strong());
                    if ui.button(tr("Use the selected person")).on_hover_text(tr("Make the chart about whoever is selected in the tree now")).clicked() {
                        if let Some(s) = self.sel {
                            self.x.wall.root = s;
                            self.x.wall.src = None;
                        }
                    }
                    ui.horizontal_wrapped(|ui| {
                        let fresh = o.fresh();
                        if ui.add_enabled(o != fresh, egui::Button::new(tr("Start over"))).on_hover_text(tr("Puts the paper, size, title, colors and everything else back to the usual settings. The kind of chart stays.")).clicked() {
                            self.x.wall.before = Some(std::mem::replace(&mut o, fresh));
                        } else if o == fresh && self.x.wall.before.is_some() && ui.button(tr("Put my choices back")).clicked() {
                            o = self.x.wall.before.take().unwrap_or(fresh);
                        }
                    });
                    let living = self.db.people.get(&root).is_some_and(crate::importopts::probably_living);
                    if crate::reports::private_tick(ui, &mut self.settings.hide_living, living) {
                        save_settings(&self.settings);
                    }
                    choices(ui, &mut o, &src);
                });
            }
            let ui = &mut ui.new_child(egui::UiBuilder::new().max_rect(right.shrink2(vec2(8.0, 0.0))));
            ui.set_clip_rect(right.intersect(ui.clip_rect()));
            self.wall_preview(ui, &mut o, &mut save);
        });
        self.x.wall.open = open;
        let keep = Opts { title: String::new(), subtitle: String::new(), zoom: 1.0, dx: 0.0, dy: 0.0, ..o.clone() };
        if keep != self.settings.wall {
            self.settings.wall = keep;
        }
        self.wall_draw(ctx, &o, sig, root, &src);
        self.x.wall.o = Some(o.clone());
        self.wall_saved(ctx);
        if let Some(tiles) = save {
            self.wall_save(&o, src, tiles);
        }
    }

    /// Redraw the picture on another thread when the choices have changed.
    fn wall_draw(&mut self, ctx: &egui::Context, o: &Opts, sig: u64, root: u32, src: &Arc<Source>) {
        let w = &mut self.x.wall;
        if w.src.is_none() || w.root != root {
            ctx.request_repaint();
            return;
        }
        let key = (o.clone(), sig ^ ((root as u64) << 32), w.close_up, if w.close_up { 0 } else { w.long_px.clamp(300, 4000) }, w.sheet);
        if let Some((job, k)) = w.job.take() {
            match job.try_recv() {
                Ok(Ok(mut s)) => {
                    let img = std::mem::replace(&mut s.img, egui::ColorImage::new([1, 1], Color32::WHITE));
                    let tex = ctx.load_texture("wallchart", img, egui::TextureOptions::LINEAR);
                    w.sheet = w.sheet.min(s.sheets - 1);
                    w.shown = Some((s, tex));
                    w.drawn = Some(k);
                    w.error.clear();
                    if w.drag == Some((f32::NAN, f32::NAN)) || w.drag.is_some_and(|d| d.0.is_nan()) {
                        w.drag = None;
                    }
                }
                Ok(Err(e)) => {
                    w.error = e;
                    w.drawn = Some(k);
                }
                Err(TryRecvError::Empty) => w.job = Some((job, k)),
                Err(TryRecvError::Disconnected) => {
                    w.error = tr("The chart could not be drawn.").to_string();
                    w.drawn = Some(k);
                }
            }
        }
        if w.job.is_none() && w.drawn.as_ref() != Some(&key) {
            let (tx, rx) = channel();
            let (src, o2, ctx2, close, px, sheet) = (src.clone(), o.clone(), ctx.clone(), w.close_up, key.3 as f32, w.sheet);
            let dots = ctx.pixels_per_point();
            let most = ctx.input(|i| i.max_texture_side) as f32;
            std::thread::spawn(move || {
                let mut ch = layout(&src, &o2);
                let sheets = 1 + ch.more.len();
                let (names, smallest, people) = (ch.names, ch.smallest, ch.everyone);
                if sheet > 0 && sheets > 1 {
                    let (cut, squeezed, off) = (ch.cut, ch.squeezed, ch.off_paper);
                    ch = ch.more.swap_remove((sheet - 1).min(sheets - 2));
                    (ch.cut, ch.squeezed, ch.off_paper) = (cut, squeezed, off);
                }
                let long = ch.scene.w.max(ch.scene.h);
                let scale = if close { {
                    // as sharp as a picture of some 64 million dots allows
                    (most / long).min((64.0e6 / (ch.scene.w * ch.scene.h)).sqrt()).min(1.5 * dots.max(1.25))
                } } else { px.min(most) / long };
                let r = pdf(&src, &ch, if close { 72.0 } else { 40.0 }, Sheets::One).and_then(|b| pdfview::render_page(&Arc::new(b), 0, scale)).map(|(_, img)| Shown { w: ch.scene.w, h: ch.scene.h, tree: ch.tree, first: ch.boxes.first().map(|b| ((b.1[0] + b.1[2]) / 2.0, (b.1[1] + b.1[3]) / 2.0)).unwrap_or((ch.scene.w / 2.0, ch.scene.h / 2.0)), smallest, names, people, sheets, cut: ch.cut, off_paper: ch.off_paper, squeezed: ch.squeezed, undated: ch.undated, img });
                let _ = tx.send(r);
                ctx2.request_repaint();
            });
            w.job = Some((rx, key));
        }
        if w.job.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(120));
        }
    }

    fn wall_preview(&mut self, ui: &mut egui::Ui, o: &mut Opts, save: &mut Option<bool>) {
        let w = &mut self.x.wall;
        let len = |pt: f32| if o.cm { format!("{:.0}", pt / IN * 2.54) } else { format!("{}", (pt / IN * 10.0).round() / 10.0) };
        let unit = if o.cm { tr("cm") } else { tr("in") };
        ui.horizontal_wrapped(|ui| {
            if let Some((s, _)) = &w.shown {
                ui.label(RichText::new(trf("{} × {} {}", &["", " × ", " ", ""], &[len(s.w), len(s.h), unit.to_string()])).strong());
                ui.separator();
                ui.label(if s.people == 1 { tr("1 person").to_string() } else { trf("{} people", &["", " people"], &[s.people.to_string()]) });
                ui.separator();
                ui.label(trf("Names {} pt, smallest words {} pt", &["Names ", " pt, smallest words ", " pt"], &[format!("{:.1}", s.names), format!("{:.1}", s.smallest)]))
                    .on_hover_text(tr("The words in most books are about 11 pt."));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if w.job.is_some() {
                    ui.spinner();
                }
                let close = ui.checkbox(&mut w.close_up, tr("Look closer")).on_hover_text(tr("Show the sheet about as large as it will be printed, and scroll around it. You can also double-click the place to look at, and double-click again to go back."));
                w.to_tree |= close.changed();
            });
        });
        if let Some(n) = w.shown.as_ref().map(|s| s.0.sheets).filter(|n| *n > 1) {
            ui.horizontal(|ui| {
                if ui.add_enabled(w.sheet > 0, egui::Button::new("◀")).clicked() {
                    w.sheet -= 1;
                }
                let mut shown = w.sheet + 1;
                ui.label(tr("Sheet"));
                if ui.add(egui::DragValue::new(&mut shown).range(1..=n)).changed() {
                    w.sheet = shown - 1;
                }
                ui.label(trf("of {}", &["of ", ""], &[n.to_string()]));
                if ui.add_enabled(w.sheet + 1 < n, egui::Button::new("▶")).clicked() {
                    w.sheet += 1;
                }
                ui.label(RichText::new(tr("An arrow and a number at the end of a line say which chart it goes on in.")).weak().small());
            });
        }
        if let Some((s, _)) = &w.shown {
            let warn = ui.visuals().warn_fg_color;
            let (words, fine) = smallest_words(s.names, s.smallest);
            if fine { ui.label(RichText::new(tr_dyn(words)).weak()) } else { ui.label(RichText::new(tr_dyn(words)).color(warn)) };
            if !fine && o.size != ROLL && !matches!(o.kind, FAN | WHEEL) && ui.button(tr("Use a roll, with names at 10 pt")).clicked() {
                (o.size, o.pt, o.zoom) = (ROLL, 10.0, 1.0);
            }
            if s.undated > 0 {
                ui.label(RichText::new(trf("Left out because nothing says when they lived: {}", &["Left out because nothing says when they lived: ", ""], &[s.undated.to_string()])).weak());
            }
            if s.off_paper {
                ui.label(RichText::new(tr("Part of the tree is off the paper or in the margin. Make it smaller, move it, or press Center.")).color(warn));
            }
            if s.squeezed {
                ui.label(RichText::new(tr("The names are smaller than you asked for, so the tree fits across the roll. A wider roll or more strips gives them room.")).color(warn));
            }
            if s.cut {
                ui.label(RichText::new(trf("Only the first {} boxes are drawn. Choose fewer generations.", &["Only the first ", " boxes are drawn. Choose fewer generations."], &[MOST.to_string()])).color(warn));
            }
        }
        if !w.error.is_empty() {
            ui.colored_label(ui.visuals().error_fg_color, &w.error);
        }
        // the buttons at the foot, the picture in what is left
        egui::TopBottomPanel::bottom("wall-foot").frame(egui::Frame::none().inner_margin(egui::Margin { top: 6.0, ..Default::default() })).show_separator_line(false).show_inside(ui, |ui| {
            if !w.said.is_empty() {
                ui.label(&w.said);
            }
            ui.horizontal_wrapped(|ui| {
                let busy = w.saving.is_some();
                if ui.add_enabled(!busy && w.shown.is_some(), egui::Button::new(RichText::new(tr("Save for the print shop...")).strong())).on_hover_text(tr("One PDF, exactly the size of the sheet")).clicked() {
                    *save = Some(false);
                }
                let one = w.shown.as_ref().is_some_and(|s| s.0.sheets == 1);
                if ui.add_enabled(!busy && one, egui::Button::new(tr("Save as small sheets..."))).on_hover_text(tr("The same chart on ordinary paper, to print at home and tape together")).clicked() {
                    *save = Some(true);
                }
                ui.checkbox(&mut w.tile_a4, tr("A4 sheets")).on_hover_text(tr("For the small sheets: A4 instead of Letter"));
                if busy {
                    ui.spinner();
                    ui.label(tr("Saving..."));
                }
            });
        });
        let area = ui.available_rect_before_wrap();
        let Some((s, tex)) = &w.shown else {
            ui.centered_and_justified(|ui| ui.spinner());
            return;
        };
        if w.close_up {
            let size = tex.size_vec2() / ui.ctx().pixels_per_point();
            let mut sa = egui::ScrollArea::both().id_salt("wall-close").drag_to_scroll(true).auto_shrink([false, false]);
            if w.to_tree && w.drawn.as_ref().is_some_and(|d| d.2) {
                w.to_tree = false;
                let (x, y) = w.at.take().unwrap_or((s.first.0 / s.w, s.first.1 / s.h));
                let at = vec2(x * size.x, y * size.y) - area.size() / 2.0;
                sa = sa.scroll_offset(at.max(vec2(0.0, 0.0)));
            }
            sa.show(ui, |ui| {
                if pdfview::doubled(&pdfview::sharp(ui, tex, size)).is_some() {
                    w.close_up = false;
                }
            });
            return;
        }
        let k = ((area.width() - 12.0) / s.w).min((area.height() - 12.0) / s.h).max(0.001);
        // drawn at exactly the pixels it is shown at, from a whole pixel, so that it is crisp
        let ppp = ui.ctx().pixels_per_point();
        w.long_px = (s.w.max(s.h) * k * ppp) as u32;
        let sheet = Rect::from_center_size(area.center(), vec2(s.w * k, s.h * k));
        let sheet = Rect::from_min_size(((sheet.min.to_vec2() * ppp).round() / ppp).to_pos2(), sheet.size());
        let resp = ui.allocate_rect(area, Sense::click_and_drag());
        let p = ui.painter_at(area);
        p.rect_filled(sheet.translate(vec2(3.0, 4.0)), 1.0, Color32::from_black_alpha(70));
        p.image(tex.id(), sheet, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
        if resp.double_clicked() {
            if let Some(p) = resp.interact_pointer_pos().filter(|p| sheet.contains(*p)) {
                w.at = Some(((p.x - sheet.left()) / sheet.width(), (p.y - sheet.top()) / sheet.height()));
                (w.close_up, w.to_tree) = (true, true);
            }
        }
        // take hold of the tree and put it where it looks best
        if resp.dragged() {
            let d = resp.drag_delta();
            let (x, y) = w.drag.filter(|d| !d.0.is_nan()).unwrap_or((0.0, 0.0));
            w.drag = Some((x + d.x / sheet.width(), y + d.y / sheet.height()));
        }
        if let Some((dx, dy)) = w.drag.filter(|d| !d.0.is_nan()) {
            let t = Rect::from_min_max(pos2(s.tree[0], s.tree[1]), pos2(s.tree[2], s.tree[3]));
            let r = Rect::from_min_max(sheet.min + t.min.to_vec2() * k, sheet.min + t.max.to_vec2() * k).translate(vec2(dx * sheet.width(), dy * sheet.height()));
            p.rect(r, 2.0, Color32::from_rgba_unmultiplied(60, 120, 220, 40), Stroke::new(1.5f32, Color32::from_rgb(60, 120, 220)));
            if !resp.dragged() {
                o.dx = (o.dx + dx).clamp(-1.0, 1.0);
                o.dy = (o.dy + dy).clamp(-1.0, 1.0);
                w.drag = None;
            }
        }
        resp.on_hover_cursor(if w.drag.is_some() { egui::CursorIcon::Grabbing } else { egui::CursorIcon::Grab });
    }

    fn wall_save(&mut self, o: &Opts, src: Arc<Source>, tiles: bool) {
        let ch = layout(&src, o);
        let inch = |v: f32| format!("{}", (v / IN * 10.0).round() / 10.0);
        let size = if o.cm { format!("{:.0}x{:.0} cm", ch.scene.w / IN * 2.54, ch.scene.h / IN * 2.54) } else { format!("{}x{} in", inch(ch.scene.w), inch(ch.scene.h)) };
        let safe: String = ch.title.chars().map(|c| if "/\\:*?\"<>|".contains(c) || c.is_control() { ' ' } else { c }).collect();
        let name = if tiles { format!("{} - {}.pdf", safe.trim(), tr("small sheets")) } else { format!("{} - {}.pdf", safe.trim(), size) };
        let Some(path) = rfd::FileDialog::new().set_title(tr("Save the wall chart")).set_file_name(name).add_filter("PDF", &["pdf"]).save_file() else { return };
        let path = if path.extension().is_some() { path } else { path.with_extension("pdf") };
        let a4 = self.x.wall.tile_a4;
        let (tx, rx) = channel();
        let to = path.clone();
        let roll = o.roll.clamp(8.0, 100.0) * IN;
        let strips = o.size == ROLL && o.strips > 1 && !o.trad();
        let count = 1 + ch.more.len();
        // which way the roll runs: the side that is exactly as wide as the strips together
        let flat = (ch.scene.h - o.across()).abs() < 1.0;
        self.x.wall.said = if tiles {
            let (w, h) = small_sheet(a4, ch.scene.w > ch.scene.h);
            let (nx, ny) = pdfout::tiles(ch.scene.w, ch.scene.h, w, h, TILE_MARGIN, TILE_OVER);
            trf("{} sheets: {} across and {} down. Print at actual size (100%), trim along the dashed lines and tape.", &["", " sheets: ", " across and ", " down. Print at actual size (100%), trim along the dashed lines and tape."], &[(nx * ny).to_string(), nx.to_string(), ny.to_string()])
        } else if count > 1 {
            trf("{} pages, each a sheet of exactly {}. Ask the shop to print them at actual size (100%), not \"fit to page\".", &["", " pages, each a sheet of exactly ", ". Ask the shop to print them at actual size (100%), not \"fit to page\"."], &[count.to_string(), size])
        } else if strips {
            trf("{} pages, one for each strip of the roll. Print at actual size (100%), trim along the dashed lines and hang them edge to edge.", &["", " pages, one for each strip of the roll. Print at actual size (100%), trim along the dashed lines and hang them edge to edge."], &[o.strips.to_string()])
        } else {
            trf("This PDF is exactly {}. Ask the shop to print it at actual size (100%), not \"fit to page\".", &["This PDF is exactly ", ". Ask the shop to print it at actual size (100%), not \"fit to page\"."], &[size])
        };
        std::thread::spawn(move || {
            if count > 1 {
                let r = pdf_of_all(&src, ch, 250.0).and_then(|b| std::fs::write(&to, b).map_err(|e| io_msg(&e)));
                let _ = tx.send(r);
                return;
            }
            let how = if tiles {
                let (w, h) = small_sheet(a4, ch.scene.w > ch.scene.h);
                Sheets::Tiles { w, h, margin: TILE_MARGIN, overlap: TILE_OVER }
            } else if strips {
                // a page for each strip, the long way of the roll as it is on the drawing
                let long = (ch.scene.w, ch.scene.h);
                let (w, h) = if flat { (long.0 + 2.0 * STRIP_MARGIN, roll) } else { (roll, long.1 + 2.0 * STRIP_MARGIN) };
                Sheets::Tiles { w, h, margin: STRIP_MARGIN, overlap: STRIP_OVER }
            } else {
                Sheets::One
            };
            let r = pdf(&src, &ch, 250.0, how).and_then(|b| std::fs::write(&to, b).map_err(|e| io_msg(&e)));
            let _ = tx.send(r);
        });
        self.x.wall.saving = Some((rx, path));
    }

    fn wall_saved(&mut self, ctx: &egui::Context) {
        let Some((rx, path)) = &self.x.wall.saving else { return };
        match rx.try_recv() {
            Ok(Ok(())) => {
                self.status = trf("Saved the wall chart: {}", &["Saved the wall chart: ", ""], &[path.display().to_string()]);
                self.x.wall.saving = None;
            }
            Ok(Err(e)) => {
                self.x.wall.error = trf("The wall chart could not be saved: {}", &["The wall chart could not be saved: ", ""], &[e]);
                self.x.wall.said.clear();
                self.x.wall.saving = None;
            }
            Err(TryRecvError::Empty) => ctx.request_repaint_after(std::time::Duration::from_millis(150)),
            Err(TryRecvError::Disconnected) => {
                self.x.wall.error = tr("The wall chart could not be saved.").to_string();
                self.x.wall.said.clear();
                self.x.wall.saving = None;
            }
        }
    }
}
