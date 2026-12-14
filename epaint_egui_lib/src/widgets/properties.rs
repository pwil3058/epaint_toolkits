// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use epaint::properties::{Properties, Property};
use epaint_beigui::property_changed_flag;

use eframe::egui;

pub trait ShowProperty {
    /// Returns the `SAV_*_CHANGED` flag if changed, or `0` if unchanged.
    fn show(&mut self, ui: &mut egui::Ui, id_salt: impl std::hash::Hash + std::fmt::Debug) -> u64;
}

impl ShowProperty for Property {
    fn show(&mut self, ui: &mut egui::Ui, id_salt: impl std::hash::Hash + std::fmt::Debug) -> u64 {
        let mut flags = 0;
        let prop_type = self.property_type();

        ui.horizontal(|ui| {
            ui.label(prop_type.prompt());

            egui::ComboBox::from_id_salt((prop_type.name(), id_salt))
                .selected_text(self.value())
                .show_ui(ui, |ui| {
                    for variant_str in prop_type.variant_strings() {
                        let is_selected = self.value() == variant_str;
                        if ui.selectable_label(is_selected, variant_str).clicked() && !is_selected {
                            *self = Property::from((prop_type, variant_str));
                            flags |= property_changed_flag(prop_type);
                        }
                    }
                });
        });

        flags
    }
}

pub trait ShowProperties {
    /// Returns the bitwise OR of `SAV_*_CHANGED` flags for any properties modified this frame.
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        id_salt: impl std::hash::Hash + Copy + std::fmt::Debug,
    ) -> u64;
}

impl ShowProperties for Properties {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        id_salt: impl std::hash::Hash + Copy + std::fmt::Debug,
    ) -> u64 {
        let mut flags = 0;

        egui::Grid::new(egui::Id::unique(("properties_stack", id_salt)))
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                for property in self.0.iter_mut() {
                    let prop_type = property.property_type();
                    ui.label(prop_type.prompt());

                    egui::ComboBox::from_id_salt((prop_type.name(), id_salt))
                        .selected_text(property.value())
                        .show_ui(ui, |ui| {
                            for variant_str in prop_type.variant_strings() {
                                let is_selected = property.value() == variant_str;
                                if ui.selectable_label(is_selected, variant_str).clicked()
                                    && !is_selected
                                {
                                    *property = Property::from((prop_type, variant_str));
                                    flags |= property_changed_flag(prop_type);
                                }
                            }
                        });

                    ui.end_row();
                }
            });

        flags
    }
}
