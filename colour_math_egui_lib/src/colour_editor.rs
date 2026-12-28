// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::new_colour_editor::ColourEditor;
use eframe::egui;

use crate::ShowColourMath;
use crate::rgb_hex_entry::ShowRGBHexEntry;

impl ShowColourMath for ColourEditor {
    type Output = bool;

    fn show(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 4.0;

            if let Some(rgb) = self.rgb_hex_entry.show(ui) {
                self.set_colour(&rgb);
                changed = true;
            }

            if self.manipulator.show(ui) {
                let rgb = self.manipulator.rgb();
                self.set_colour(&rgb);
                changed = true;
            }

            ui.horizontal(|ui| {
                let mut clamped = self.manipulator.hue_modifier.clamped;
                if ui.checkbox(&mut clamped, "Clamped").changed() {
                    self.manipulator.set_clamped(clamped);
                }

                ui.add_space(10.0);

                let response = ui.add_enabled(
                    self.manipulator.colour_display.has_samples(),
                    egui::Button::new("AutoMatch"),
                );
                if response.clicked() {
                    self.manipulator
                        .colour_display
                        .auto_match_sample_rgb_average();
                    let rgb = self.manipulator.colour_display.colour;
                    self.set_colour(&rgb);
                    changed = true;
                }

                ui.add_space(10.0);

                ui.checkbox(
                    &mut self.manipulator.colour_display.auto_match_on_insert,
                    "On Paste?",
                );

                ui.add_space(10.0);

                if ui.button("Take Sample").clicked() {
                    self.manipulator
                        .colour_display
                        .screen_sampler
                        .start_selection();
                }
            });
        });

        changed
    }
}
