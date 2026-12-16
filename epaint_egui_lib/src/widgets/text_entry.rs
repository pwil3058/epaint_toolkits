// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use epaint_beigui::TextEntry;

pub trait ShowTextEntry {
    /// Renders a single-line labeled text entry.
    /// Returns `true` if the text was modified this frame.
    fn show(&mut self, ui: &mut egui::Ui) -> bool;

    /// Renders a multi-line labeled text entry (useful for notes).
    /// Returns `true` if the text was modified this frame.
    fn show_multiline(&mut self, ui: &mut egui::Ui) -> bool;
}

impl ShowTextEntry for TextEntry {
    fn show(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        ui.horizontal(|ui| {
            ui.label(self.prompt);

            let edit =
                egui::TextEdit::singleline(&mut self.text).desired_width(f32::from(self.min_width));

            let response = ui.add(edit);
            changed = response.changed();
        });

        changed
    }

    fn show_multiline(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        ui.vertical(|ui| {
            ui.label(self.prompt);

            let edit =
                egui::TextEdit::multiline(&mut self.text).desired_width(f32::from(self.min_width));

            let response = ui.add(edit);
            changed = response.changed();
        });

        changed
    }
}
