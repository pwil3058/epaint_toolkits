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
        let is_ready = self.ready();

        ui.horizontal(|ui| {
            ui.label(self.prompt);

            let mut edit = egui::TextEdit::singleline(&mut self.text);
            if !is_ready {
                edit = edit.background_color(egui::Color32::from_rgb(60, 25, 25));
            }

            let response = ui.add(edit);
            changed = response.changed();

            if !self.ready() {
                response.on_hover_text("Required");
            }
        });

        changed
    }

    fn show_multiline(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        let is_ready = self.ready();

        ui.vertical(|ui| {
            ui.label(self.prompt);

            let mut edit = egui::TextEdit::multiline(&mut self.text);
            if !is_ready {
                edit = edit.background_color(egui::Color32::from_rgb(60, 25, 25));
            }

            let response = ui.add(edit);
            changed = response.changed();

            if !self.ready() {
                response.on_hover_text("Required");
            }
        });

        changed
    }
}
