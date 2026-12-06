//! The Recent tab: the people looked at lately, and the bookmarked people, in one place.

use super::*;

impl App {
    /// The people looked at lately, newest first (the one selected now first of all).
    pub(crate) fn recent_people(&self, max: usize) -> Vec<u32> {
        let mut out: Vec<u32> = Vec::new();
        for k in self.sel.iter().chain(self.back.iter().rev()) {
            if self.db.people.contains_key(k) && !out.contains(k) {
                out.push(*k);
            }
            if out.len() >= max {
                break;
            }
        }
        out
    }

    /// The Recent tab: on the left the people looked at lately, on the right the bookmarks.
    pub(crate) fn recent_view(&mut self, ui: &mut egui::Ui, act: &mut Option<Action>) {
        let tr = crate::i18n::tr;
        let recent = self.recent_people(40);
        let marks: Vec<u32> = self.db.bookmarks.iter().copied().filter(|k| self.db.people.contains_key(k)).collect();
        ui.add_space(6.0);
        ui.columns(2, |c| {
            c[0].label(RichText::new(tr("People you looked at")).size(17.0).strong());
            c[0].label(RichText::new(tr("Newest first. Click a name to go to them; double-click to open their page.")).small().weak());
            c[0].add_space(6.0);
            egui::ScrollArea::vertical().id_salt("recent_list").auto_shrink([false, false]).show(&mut c[0], |ui| {
                for k in &recent {
                    self.mini_card(ui, *k, "", Some(*k) == self.sel, act);
                    ui.add_space(3.0);
                }
            });
            c[1].label(RichText::new(tr("Bookmarks")).size(17.0).strong());
            c[1].label(RichText::new(tr("People you want to come back to. Right-click anyone in a chart to bookmark them.")).small().weak());
            c[1].add_space(6.0);
            if let Some(sel) = self.sel {
                let marked = self.db.bookmarks.contains(&sel);
                let who = self.db.label(sel);
                let l = if marked { crate::i18n::trf("Remove the bookmark for {}", &["Remove the bookmark for ", ""], &[who]) } else { crate::i18n::trf("Bookmark {}", &["Bookmark ", ""], &[who]) };
                if c[1].button(l).clicked() {
                    *act = Some(Action::Bookmark(sel));
                }
                c[1].add_space(6.0);
            }
            if marks.is_empty() {
                c[1].label(RichText::new(tr("No bookmarks yet.")).weak());
            }
            egui::ScrollArea::vertical().id_salt("bookmark_list").auto_shrink([false, false]).show(&mut c[1], |ui| {
                for k in &marks {
                    self.mini_card(ui, *k, "", Some(*k) == self.sel, act);
                    ui.add_space(3.0);
                }
            });
        });
    }
}
