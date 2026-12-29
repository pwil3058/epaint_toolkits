// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_egui_lib::ShowColourMath;
use eframe::egui;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{MixtureMaker, MixtureMakerAction};

use crate::ShowEpaint;
use crate::mix_components::MixComponentsAction;

impl<M: PaintMedium> ShowEpaint for MixtureMaker<M> {
    type Output = MixtureMakerAction<M>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut action = MixtureMakerAction::None;
        self.sync_button_states();

        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                ui.label("Mix ID:");
                ui.monospace(&self.current_mix_id);
            });

            self.name_entry.show(ui);
            self.notes_entry.show(ui);

            ui.add_space(4.0);
            self.attributes_display.show(ui);
            ui.add_space(4.0);
            self.mixed_colour_display.show(ui);
            ui.add_space(4.0);

            if let Some(op) = self.action_buttons.show(ui) {
                action = self.apply_op(op);
            }

            ui.separator();

            ui.horizontal(|ui| {
                ui.label("Palette Paints:");
                if let Some(op) = self.zero_parts_button.show(ui) {
                    action = self.apply_op(op);
                }
            });

            match self.mix_components.show(ui) {
                MixComponentsAction::Changed => {
                    self.update_colour();
                    self.sync_button_states();
                }
                MixComponentsAction::Removed(rp) => {
                    self.update_colour();
                    self.sync_button_states();
                    action = MixtureMakerAction::PaintRemoved(rp);
                }
                MixComponentsAction::None => {}
            }
        });

        action
    }
}
