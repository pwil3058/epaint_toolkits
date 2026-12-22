// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;

use epaint::{PaintMedium, Property};
use epaint_beigui::{MediumEditor, property_changed_flag};

use crate::ShowEpaint;

impl<M: PaintMedium> ShowEpaint for MediumEditor<M> {
    type Output = u64;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut flags = 0;
        let base_id = ui.scope_id().with(self as *const MediumEditor<M>);
        let spacing_x = 8.0;

        let font_id = egui::TextStyle::Body.resolve(ui.style());
        let text_color = ui.visuals().text_color();
        let max_label_w = M::PROPERTY_TYPES
            .iter()
            .map(|pt| {
                ui.painter()
                    .layout_no_wrap(pt.prompt().to_string(), font_id.clone(), text_color)
                    .size()
                    .x
            })
            .fold(0.0_f32, f32::max);

        let combo_w = (f32::from(self.min_width) - max_label_w - spacing_x).max(80.0);

        egui::Grid::new(base_id.with("properties_stack"))
            .num_columns(2)
            .spacing([spacing_x, 4.0])
            .show(ui, |ui| {
                for property in self.medium.properties_mut() {
                    let prop_type = property.property_type();

                    ui.allocate_ui_with_layout(
                        egui::vec2(max_label_w, ui.spacing().interact_size.y),
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            ui.label(prop_type.prompt());
                        },
                    );

                    egui::ComboBox::from_id_salt(base_id.with(prop_type.name()))
                        .width(combo_w)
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
