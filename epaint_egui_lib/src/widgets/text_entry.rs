// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use epaint_beigui::TextEntry;

use crate::ShowEpaint;

const LABEL_WIDTH: f32 = 145.0;

impl ShowEpaint for TextEntry {
    type Output = bool;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut changed = false;
        let entry_width = (f32::from(self.min_width) - LABEL_WIDTH - 12.0).max(160.0);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;

            ui.allocate_ui_with_layout(
                egui::vec2(LABEL_WIDTH, ui.spacing().interact_size.y),
                egui::Layout::right_to_left(egui::Align::Center),
                |ui| {
                    ui.set_min_width(LABEL_WIDTH);
                    ui.label(self.prompt);
                },
            );

            let edit = egui::TextEdit::singleline(&mut self.text).desired_width(entry_width);
            changed = ui.add(edit).changed();
        });

        changed
    }
}
