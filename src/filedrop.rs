//! Files dropped on the window, from the Finder, the desktop or an email program. On the Research
//! tab they become research files at once; anywhere else a small window asks where they belong.

use super::*;

/// A family tree file, which is opened from the File menu rather than kept as a document.
fn is_tree(p: &Path) -> bool {
    matches!(ext_of(&p.to_string_lossy()).as_str(), "ged" | "gdz" | "paf" | "aq" | "ftm" | "ftmb")
}

impl App {
    pub(crate) fn file_drop(&mut self, ctx: &egui::Context) {
        let tr = crate::i18n::tr;
        let (over, mut new) = ctx.input(|i| (!i.raw.hovered_files.is_empty(), i.raw.dropped_files.iter().filter_map(|f| f.path.clone()).collect::<Vec<_>>()));
        if over {
            // say that letting go here will do something
            let r = ctx.screen_rect();
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("drop-here")));
            p.rect_filled(r, 0.0, Color32::from_black_alpha(140));
            p.rect_stroke(r.shrink(14.0), 10.0, Stroke::new(3.0f32, ctx.style().visuals.hyperlink_color));
            p.text(r.center(), Align2::CENTER_CENTER, tr("Drop files here to add them"), FontId::proportional(26.0), Color32::WHITE);
        }
        if !new.is_empty() {
            let n = new.len();
            new.retain(|p| !is_tree(p));
            // (said for a tree file among others too, so it is not left out in silence)
            let tree = new.len() < n;
            if tree {
                self.status = tr("That is a family tree file. To bring it in, use the File menu.").to_string();
            }
            if new.is_empty() {
            } else if self.view == View::Research && self.x.research_tab == 0 && !tree {
                self.research_add_paths(new);
            } else {
                // (more may be dropped while the question is still open)
                self.x.dropped.extend(new);
            }
        }
        if self.x.dropped.is_empty() {
            return;
        }
        let who = self.sel.filter(|s| self.db.people.contains_key(s));
        let mut open = true;
        let mut to: Option<bool> = None;
        crate::look::window(crate::look::wtitle(tr("Add files"))).id(egui::Id::new("dropped-files")).open(&mut open).collapsible(false).resizable(false).anchor(Align2::CENTER_CENTER, [0.0, 0.0]).show(ctx, |ui| {
            for p in self.x.dropped.iter().take(6) {
                ui.label(RichText::new(p.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()).strong());
            }
            if self.x.dropped.len() > 6 {
                ui.label(crate::i18n::trf("and {} more", &["and ", " more"], &[(self.x.dropped.len() - 6).to_string()]));
            }
            ui.add_space(6.0);
            ui.label(tr("Where do they belong? Either way, Gilded Roots keeps its own copy and the originals are not touched."));
            ui.add_space(6.0);
            if let Some(s) = who {
                if ui.button(crate::i18n::trf("Photos and documents of {}", &["Photos and documents of ", ""], &[self.db.label(s)])).clicked() {
                    to = Some(true);
                }
            }
            if ui.button(tr("Research files")).on_hover_text(tr("For emails, notes, clippings and anything you are still working on. Link them to people on the Research tab.")).clicked() {
                to = Some(false);
            }
        });
        match to {
            Some(true) => {
                let v = std::mem::take(&mut self.x.dropped);
                self.attach_paths(who.unwrap_or(0), v);
            }
            Some(false) => {
                let v = std::mem::take(&mut self.x.dropped);
                self.research_add_paths(v);
            }
            None if !open => self.x.dropped.clear(),
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_files_are_told_from_documents() {
        assert!(is_tree(Path::new("/a/Family.GED")) && is_tree(Path::new("old.paf")));
        assert!(!is_tree(Path::new("letter.pdf")) && !is_tree(Path::new("folder")));
    }
}
