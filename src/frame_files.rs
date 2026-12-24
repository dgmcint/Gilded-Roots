//! frame_files: part of the frame loop (see update.rs).

use super::*;

impl App {
    /// Where the tree is kept, wiping, moving the data, About, licences and the import window.
    pub(crate) fn file_windows(&mut self, ctx: &egui::Context) {
        if self.show_loc {
            let mut open = true;
            let mut reset = false;
            crate::look::window_of("show_loc", crate::look::wtitle(crate::i18n::tr("Where my tree is kept"))).open(&mut open).resizable(false).show(ctx, |ui| {
                ui.set_max_width(460.0);
                ui.label(crate::i18n::tr("Your tree, photos, recordings and backups are kept in this folder:"));
                ui.label(RichText::new(data_dir().display().to_string()).strong());
                if let Some(svc) = synced_service(&data_dir()) {
                    ui.label(RichText::new(crate::i18n::trf("This folder looks like it is synced by {}. Avoid opening the same tree on two computers at once.", &["This folder looks like it is synced by ", ". Avoid opening the same tree on two computers at once."], &[(svc).to_string()])).color(Color32::from_rgb(214, 160, 60)));
                }
                if is_portable() {
                    ui.label(crate::i18n::tr("Portable mode is on, so everything stays next to the app."));
                } else {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        if ui.button(crate::i18n::tr("Choose a different folder...")).clicked() {
                            self.move_data = true;
                        }
                        if config_dir().join("location.txt").exists() && ui.button(crate::i18n::tr("Back to the default (Documents)")).clicked() {
                            reset = true;
                        }
                        if ui.button(crate::i18n::tr("Open folder")).clicked() {
                            open_folder(&store_path());
                        }
                    });
                    ui.label(RichText::new(crate::i18n::tr("Your data is copied to the new place first and checked. The old folder is left as it was.")).small().weak());
                }
            });
            self.show_loc = open;
            if reset {
                self.persist();
                let src = data_dir();
                let target = documents_dir().join("Gilded Roots");
                if target.join("tree.json").exists() || src == target {
                    let _ = std::fs::remove_file(config_dir().join("location.txt"));
                    self.status = crate::i18n::trf("Using {} again.", &["Using ", " again."], &[(target.display()).to_string()]);
                } else {
                    match copy_dir(&src, &target) {
                        Ok(_) if std::fs::read(src.join("tree.json")).ok() == std::fs::read(target.join("tree.json")).ok() => {
                            let _ = std::fs::remove_file(config_dir().join("location.txt"));
                            self.status = crate::i18n::trf("Your tree is back in {}. The other folder was left untouched.", &["Your tree is back in ", ". The other folder was left untouched."], &[(target.display()).to_string()]);
                        }
                        _ => self.status = crate::i18n::tr("Could not copy your data, so nothing was changed.").to_string(),
                    }
                }
            }
        }

        if let Some(w) = self.wipe {
            let (title, msg) = match w {
                Wipe::Sample => ("Load sample data?", "This replaces your tree with the sample family."),
                Wipe::Empty => ("Start with an empty tree?", "This removes everyone from your tree."),
                Wipe::Import => ("Import a GEDCOM file?", "Importing replaces your tree with the contents of the file."),
                Wipe::Restore => ("", ""),
            };
            let mut choice: Option<bool> = None;
            crate::look::window(crate::look::wtitle(crate::i18n::trv(title))).collapsible(false).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
                ui.label(crate::i18n::trf("You have {} people in your tree. {}", &["You have ", " people in your tree. ", ""], &[(self.db.people.len()).to_string(), (msg).to_string()]));
                ui.label(crate::i18n::tr("A backup of your current tree is saved first. You can bring it back with Tools > Restore previous tree."));
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(crate::i18n::tr("Cancel")).clicked() {
                        choice = Some(false);
                    }
                    if ui.button(crate::i18n::tr("Replace my tree")).clicked() {
                        choice = Some(true);
                    }
                });
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    choice = Some(false);
                }
            });
            if let Some(c) = choice {
                self.wipe = None;
                if c {
                    self.run_wipe(w);
                }
            }
        }

        if self.move_data {
            self.move_data = false;
            self.change_data_folder();
        }
        if self.show_about {
            let mut open = true;
            crate::look::window_of("show_about", crate::look::wtitle(crate::i18n::tr("About Gilded Roots"))).open(&mut open).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
                ui.set_width(420.0);
                ui.vertical_centered(|ui| {
                    ui.add(egui::Image::new(egui::include_image!("../icons/icon-256.png")).max_width(110.0));
                    ui.add_space(4.0);
                    ui.heading(crate::i18n::tr("Gilded Roots"));
                    ui.label(crate::i18n::trf("Version {}", &["Version ", ""], &[(env!("CARGO_PKG_VERSION")).to_string()]));
                    ui.label(crate::i18n::tr("A free, offline home for your family history."));
                    ui.label(RichText::new(crate::i18n::tr("Created by Doyle McIntosh (DGMCINT)")).italics());
                });
                ui.separator();
                ui.label(RichText::new(crate::i18n::tr("Quick tips")).strong());
                ui.label(crate::i18n::tr("- Click a card on the Trees tab to highlight it. Double-click it to start the tree with them or open their page."));
                ui.label(crate::i18n::tr("- Click a blank box to add a father or mother."));
                ui.label(crate::i18n::tr("- Right-click a box (or use its ... button) for more actions."));
                ui.label(crate::i18n::tr("- Press Ctrl/Cmd+K to jump to anyone or any command. Press F1 for the user guide."));
                ui.label(crate::i18n::tr("- Use the arrow on the last column to see older generations."));
                ui.label(crate::i18n::tr("- Use File > GEDCOM: import and export to make a copy you can keep anywhere or open in other programs."));
                ui.separator();
                ui.label(RichText::new(crate::i18n::tr("Support")).strong());
                ui.label(crate::i18n::tr("Gilded Roots is free. If you enjoy it and would like to help with its development, a small donation, even $5, is very much appreciated. It is entirely optional."));
                ui.hyperlink_to(crate::i18n::tr("Donate with PayPal"), DONATE_URL);
                ui.separator();
                ui.label(RichText::new(crate::i18n::tr("Your data")).strong());
                ui.label(crate::i18n::tr("Everything is stored on this computer only."));
                ui.label(crate::i18n::trf("Folder: {}", &["Folder: ", ""], &[(data_dir().display()).to_string()]));
                if is_portable() {
                    ui.label(crate::i18n::tr("Portable mode: your data is kept in the FamilyTreeData folder next to the app."));
                }
                if mac_translocated() {
                    ui.colored_label(Color32::from_rgb(222, 166, 60), crate::i18n::tr("macOS is running this copy from a hidden temporary folder, so portable mode cannot work. Open Terminal and run once:  xattr -dr com.apple.quarantine  followed by a space, then drag Gilded Roots.app onto the Terminal window and press Return. Then open the app again."));
                }
                if let Some(svc) = synced_service(&data_dir()) {
                    ui.label(RichText::new(crate::i18n::trf("This folder looks like it is synced by {}. That is fine on one computer, but avoid opening the same tree on two computers at once, and keep files downloaded (turn off storage optimising for this folder). \"Change folder...\" moves it somewhere that does not sync.", &["This folder looks like it is synced by ", ". That is fine on one computer, but avoid opening the same tree on two computers at once, and keep files downloaded (turn off storage optimising for this folder). \"Change folder...\" moves it somewhere that does not sync."], &[(svc).to_string()])).color(Color32::from_rgb(214, 160, 60)));
                }
                ui.horizontal(|ui| {
                    if ui.button(crate::i18n::tr("Open data folder")).clicked() {
                        open_folder(&store_path());
                    }
                    if !is_portable() && ui.button(crate::i18n::tr("Change folder...")).clicked() {
                        self.move_data = true;
                    }
                });
                ui.separator();
                ui.label(RichText::new(crate::i18n::tr("License and notices")).strong());
                ui.label(crate::i18n::tr("Gilded Roots is free, open-source software under the MIT license. It comes as is, without any warranty."));
                ui.label(RichText::new(crate::i18n::trv(NOT_AFFILIATED)).small().weak());
                ui.label(RichText::new(crate::i18n::tr("Map data: Natural Earth (public domain). Town names: GeoNames, CC BY 4.0.")).small().weak());
                ui.horizontal(|ui| {
                    if ui.button(crate::i18n::tr("Open-source licenses...")).clicked() {
                        self.x.licenses_open = crate::winframe::ask("licenses_open");
                    }
                    if PROJECT_URL.is_empty() {
                        ui.label(RichText::new(crate::i18n::tr("Questions and bug reports: the Issues tab of the Gilded Roots page on GitHub.")).small());
                    } else {
                        ui.hyperlink_to(crate::i18n::tr("Questions and bug reports"), PROJECT_URL);
                    }
                });
            });
            self.show_about = open;
        }
        if self.x.licenses_open {
            let mut open = true;
            crate::look::window_of("licenses_open", crate::look::wtitle(crate::i18n::tr("Open-source licenses"))).open(&mut open).default_size([640.0, 560.0]).show(ctx, |ui| {
                ui.label(crate::i18n::tr("Gilded Roots is built with these open-source libraries. Thank you to their authors."));
                ui.separator();
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.add(egui::Label::new(RichText::new(crate::i18n::trv(THIRD_PARTY)).monospace().small()).wrap());
                });
            });
            self.x.licenses_open = open;
        }

        if self.imp_open {
            let mut open = true;
            let mut pick = false;
            crate::look::window_of("imp_open", crate::look::wtitle(crate::i18n::tr("Import a family tree"))).open(&mut open).resizable(false).pivot(Align2::CENTER_CENTER).default_pos(ctx.screen_rect().center()).show(ctx, |ui| {
                ui.set_max_width(460.0);
                ui.label(crate::i18n::tr("Ancestry, MyHeritage, FamilySearch and most programs share trees as a GEDCOM (.ged) file. Export one from your account, then choose it here."));
                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    for (i, n) in ["Any GEDCOM file", "Ancestry", "MyHeritage", "FamilySearch"].iter().enumerate() {
                        if ui.selectable_label(self.imp_src == i, crate::i18n::trv(n)).clicked() {
                            self.imp_src = i;
                        }
                    }
                });
                ui.separator();
                match self.imp_src {
                    1 => {
                        ui.label(crate::i18n::tr("1. Sign in to Ancestry and open your tree."));
                        ui.label(crate::i18n::tr("2. Click the tree name menu and choose Tree Settings."));
                        ui.label(crate::i18n::tr("3. Under Manage Your Tree, click Export tree and wait for it to be prepared."));
                        ui.label(crate::i18n::tr("4. Click Download your GEDCOM file."));
                        ui.weak(crate::i18n::tr("You usually need to be the tree owner. Photos and documents are not included in the file."));
                        ui.hyperlink_to(crate::i18n::tr("Open Ancestry"), "https://www.ancestry.com");
                    }
                    2 => {
                        ui.label(crate::i18n::tr("1. Sign in to MyHeritage."));
                        ui.label(crate::i18n::tr("2. Open the Family Tree menu and choose Manage trees."));
                        ui.label(crate::i18n::tr("3. Click Export to GEDCOM, then Begin the export."));
                        ui.label(crate::i18n::tr("4. Download the file (you may get an email with a link)."));
                        ui.weak(crate::i18n::tr("Photos are not included in the file."));
                        ui.hyperlink_to(crate::i18n::tr("Open MyHeritage"), "https://www.myheritage.com");
                    }
                    3 => {
                        ui.label(crate::i18n::tr("1. Sign in to FamilySearch and open the Download your family tree page."));
                        ui.label(crate::i18n::tr("2. Click the export button to download a GEDCOM file."));
                        ui.weak(crate::i18n::tr("It includes up to 8 generations of your ancestors, without photos. FamilySearch's shared tree has no full-tree download. Programs like RootsMagic can export more."));
                        ui.hyperlink_to(crate::i18n::tr("Open the FamilySearch export page"), "https://familysearch.org/innovate/export");
                    }
                    _ => {
                        ui.label(crate::i18n::tr("Any program that can export GEDCOM works, such as RootsMagic, Legacy, Gramps, Family Tree Maker, or PAF itself."));
                    }
                }
                ui.separator();
                ui.label(RichText::new(crate::i18n::tr("Next you see what is in the file and choose where it goes and what to bring in.")).small().weak());
                ui.add_space(6.0);
                if ui.button(crate::i18n::tr("Choose the file...")).clicked() {
                    pick = true;
                }
            });
            if pick {
                open = false;
                self.start_import();
            }
            self.imp_open = open;
        }
    }
}
