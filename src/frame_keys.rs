//! frame_keys: part of the frame loop (see update.rs).

use super::*;

impl App {
    /// Keyboard shortcuts handled in the frame loop: redo, find, new person, zoom, Ctrl/Cmd+1 to 9 and the arrow keys.
    pub(crate) fn frame_keys(&mut self, ctx: &egui::Context, act: &mut Option<Action>) {
        if !ctx.wants_keyboard_input() {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::Z)) {
                self.redo_action();
            } else if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Z)) {
                self.undo_action();
            }
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Y)) {
                self.redo_action();
            }
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND | egui::Modifiers::SHIFT, egui::Key::F)) {
            self.x.sall_open = true;
            self.x.sall_focus = true;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::F)) {
            self.find_open = true;
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::N)) {
            *act = Some(Action::Add(Kind::Person));
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Equals)) {
            *act = Some(Action::SetZoom(self.settings.zoom + 0.1));
        }
        if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Minus)) {
            *act = Some(Action::SetZoom(self.settings.zoom - 0.1));
        }
        for (k, v) in [(egui::Key::Num1, View::Family), (egui::Key::Num2, View::Pedigree), (egui::Key::Num3, View::Descendants), (egui::Key::Num4, View::Person), (egui::Key::Num5, View::Memories), (egui::Key::Num6, View::Charts), (egui::Key::Num7, View::Table), (egui::Key::Num8, View::Map), (egui::Key::Num9, View::Dna)] {
            if ctx.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, k)) {
                if v == View::Pedigree {
                    self.settings.ped_mode = 0;
                }
                self.view = v;
            }
        }

        // Keyboard: arrows move around the tree (not while typing or while a dialog is open).
        if act.is_none()
            && self.dlg.is_none()
            && self.link.is_none()
            && self.review.is_none()
            && self.imerge.is_none()
            && !ctx.wants_keyboard_input()
            && matches!(self.view, View::Pedigree | View::Descendants | View::Family)
        {
            let (key, shift, home) = ctx.input(|i| {
                let plain = !i.modifiers.command && !i.modifiers.alt;
                let k = [egui::Key::ArrowRight, egui::Key::ArrowLeft, egui::Key::ArrowUp, egui::Key::ArrowDown].into_iter().find(|k| plain && i.key_pressed(*k));
                (k, i.modifiers.shift, plain && i.key_pressed(egui::Key::Home))
            });
            if home {
                *act = Some(Action::GoHome);
            } else if let Some(k) = key {
                if let Some(t) = self.nav_target(k, shift) {
                    *act = Some(Action::Select(t));
                }
            }
        }
    }
}
