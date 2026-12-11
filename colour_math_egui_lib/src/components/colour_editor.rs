// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::ColourEditor;

use eframe::egui;

use crate::components::colour_manipulator::ShowColourManipulator;
use crate::widgets::attribute_display::ShowAttributesDisplay;
use crate::widgets::rgb_hex_entry::*;

pub trait ShowColourEditor {
    fn show(&mut self, ui: &mut egui::Ui, attribute_display_size: &egui::Vec2);
}

impl ShowColourEditor for ColourEditor {
    fn show(&mut self, ui: &mut egui::Ui, attribute_display_size: &egui::Vec2) {
        ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| {
            ui.add_space(4.0);

            self.cads.set_colour(Some(&self.manipulator.hcv()));
            self.cads.set_target_colour(None::<&colour_math::HCV>);
            self.cads.show(ui, *attribute_display_size);

            ui.add_space(14.0);
            ui.separator();
            ui.add_space(14.0);

            if let Some(new_rgb) = self.rgb_hex_entry.show(ui, Some(self.manipulator.rgb())) {
                self.manipulator.set_colour(&new_rgb);
            }

            ui.add_space(14.0);
            ui.separator();
            ui.add_space(14.0);

            if let Some(hcv) = self.manipulator.show(ui) {
                self.cads.set_colour(Some(&hcv));
            }

            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);

            let content_width = 220.0;
            let side_btn_width = 32.0;

            ui.horizontal(|ui| {
                let footer_align_margin =
                    (ui.available_width() - (content_width + (side_btn_width * 2.0))) / 2.0;
                ui.add_space(footer_align_margin.max(0.0));

                // Manual AutoMatch action click trigger
                if ui.button("AutoMatch").clicked() {
                    // TODO: do automatch
                }

                ui.add_space(16.0);

                let storage_key = egui::Id::unique("on_paste_auto_toggle");
                let mut on_paste_automatic = ui
                    .ctx()
                    .data_mut(|d| *d.get_temp_mut_or_default::<bool>(storage_key));

                if ui
                    .checkbox(&mut on_paste_automatic, "On Paste? (Match Automatically)")
                    .changed()
                {
                    ui.ctx()
                        .data_mut(|d| d.insert_temp(storage_key, on_paste_automatic));
                }
            });
        });
    }
}
