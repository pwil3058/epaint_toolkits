// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.
// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::ColourEditor;

use eframe::egui;

use crate::components::colour_manipulator::ShowColourManipulator;
use crate::widgets::attribute_display::ShowAttributesDisplay;
use crate::widgets::rgb_hex_entry::*;

pub trait ShowColourEditor {
    fn show(&mut self, ui: &mut egui::Ui) -> bool;
}

impl ShowColourEditor for ColourEditor {
    fn show(&mut self, ui: &mut egui::Ui) -> bool {
        let start_colour = self.colour;
        let total_width = f32::from(self.width);

        ui.allocate_ui_with_layout(
            egui::vec2(total_width, 0.0),
            egui::Layout::top_down(egui::Align::Center),
            |ui| {
                ui.set_width(total_width);
                ui.add_space(4.0);

                self.cads.show(ui);

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(14.0);

                if let Some(new_rgb) = self.rgb_hex_entry.show(ui, None) {
                    self.set_colour(&new_rgb);
                }

                ui.add_space(14.0);
                ui.separator();
                ui.add_space(14.0);

                if let Some(hcv) = self.manipulator.show(ui) {
                    self.set_colour(&hcv);
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    let content_width = f32::from(self.manipulator.colour_display.width());
                    let side_btn_width = f32::from(self.manipulator.side_panel_width);
                    let footer_align_margin =
                        (ui.available_width() - (content_width + (side_btn_width * 2.0))) / 2.0;
                    ui.add_space(footer_align_margin.max(0.0));

                    let response = ui.add_enabled(
                        self.manipulator.has_samples(),
                        egui::Button::new("AutoMatch"),
                    );
                    if response.clicked() {
                        self.manipulator
                            .colour_display
                            .auto_match_sample_rgb_average();
                    }

                    ui.add_space(16.0);

                    ui.checkbox(
                        &mut self.manipulator.colour_display.auto_match_on_insert,
                        "On Paste?",
                    );

                    ui.add_space(16.0);

                    if ui.button("Take Sample").clicked() {
                        self.manipulator
                            .colour_display
                            .screen_sampler
                            .start_selection();
                    }
                });
            },
        );

        start_colour != self.colour
    }
}
