// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;
use epaint::properties::Property;
use epaint_beigui::{PropertiesDisplay, property_changed_flag};

use crate::Show;

impl Show for PropertiesDisplay {
    type Output = u64;

    /// Returns the bitwise OR of `SAV_*_CHANGED` flags for any properties modified this frame.
    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut flags = 0;
        let combo_width = f32::from(self.min_width);
        let base_id = ui.scope_id().with(self as *const PropertiesDisplay);

        egui::Grid::new(base_id.with("properties_stack"))
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                for property in self.properties.0.iter_mut() {
                    let prop_type = property.property_type();
                    ui.label(prop_type.prompt());

                    egui::ComboBox::from_id_salt(base_id.with(prop_type.name()))
                        .width(combo_width)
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
