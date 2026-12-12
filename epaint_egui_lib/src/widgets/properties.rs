// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;

use epaint::properties::{Properties, Property};

pub trait ShowProperty {
    /// Renders a single labeled `ComboBox` row for `self`.
    /// Returns `true` if the user selected a different variant.
    fn show(&mut self, ui: &mut egui::Ui, id_salt: impl std::hash::Hash + std::fmt::Debug) -> bool;
}

impl ShowProperty for Property {
    fn show(&mut self, ui: &mut egui::Ui, id_salt: impl std::hash::Hash + std::fmt::Debug) -> bool {
        let mut changed = false;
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
                            changed = true;
                        }
                    }
                });
        });

        changed
    }
}

pub trait ShowProperties {
    /// Renders the dynamic stack of property `ComboBox`es in an aligned `egui::Grid`.
    /// Returns `true` if any property changed.
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        id_salt: impl std::hash::Hash + std::fmt::Debug + Copy,
    ) -> bool;
}

impl ShowProperties for Properties {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        id_salt: impl std::hash::Hash + std::fmt::Debug + Copy,
    ) -> bool {
        let mut any_changed = false;

        // Using `egui::Grid` aligns all prompts in column 1 and all ComboBoxes in column 2
        egui::Grid::new(("properties_stack", id_salt))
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
                                    any_changed = true;
                                }
                            }
                        });

                    ui.end_row();
                }
            });

        any_changed
    }
}
