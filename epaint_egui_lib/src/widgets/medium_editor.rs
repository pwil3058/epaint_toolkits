// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::str::FromStr;

use eframe::egui;
use epaint::PropertyIfce;
use epaint::paint_medium::AllPropertiesMedium;
use epaint_beigui::{
    MediumEditor, SAV_FINISH_CHANGED, SAV_FLUORESCENCE_CHANGED, SAV_GRANULATION_CHANGED,
    SAV_LIGHTFASTNESS_CHANGED, SAV_LUMINESCENCE_CHANGED, SAV_METALLICNESS_CHANGED,
    SAV_OPACITY_CHANGED, SAV_PERMANENCE_CHANGED, SAV_STAINING_CHANGED, SAV_TRANSPARENCY_CHANGED,
};

use crate::Show;

const LABEL_WIDTH: f32 = 145.0;

pub fn show_property_row<P: PropertyIfce>(
    ui: &mut egui::Ui,
    prop: &mut P,
    changed_flag: u64,
    combo_width: f32,
    base_id: egui::Id,
) -> u64 {
    let mut flags = 0;

    ui.allocate_ui_with_layout(
        egui::vec2(LABEL_WIDTH, ui.spacing().interact_size.y),
        egui::Layout::right_to_left(egui::Align::Center),
        |ui| {
            ui.set_min_width(LABEL_WIDTH);
            ui.label(P::PROMPT);
        },
    );

    egui::ComboBox::from_id_salt(base_id.with(P::NAME))
        .width(combo_width)
        .selected_text(prop.value())
        .show_ui(ui, |ui| {
            for &variant_str in P::VARIANT_STRS {
                let is_selected = prop.value() == variant_str;
                if ui.selectable_label(is_selected, variant_str).clicked()
                    && !is_selected
                    && let Ok(new_val) = P::from_str(variant_str)
                {
                    *prop = new_val;
                    flags |= changed_flag;
                }
            }
        });

    ui.end_row();
    flags
}

impl Show for MediumEditor<AllPropertiesMedium> {
    type Output = u64;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut flags = 0;
        let combo_width = (f32::from(self.min_width) - LABEL_WIDTH - 12.0).max(120.0);
        let base_id = ui
            .scope_id()
            .with(self as *const MediumEditor<AllPropertiesMedium>);

        egui::Grid::new(base_id.with("medium_properties_grid"))
            .num_columns(2)
            .spacing([12.0, 6.0])
            .show(ui, |ui| {
                let m = &mut self.medium;
                flags |= show_property_row(
                    ui,
                    &mut m.transparency,
                    SAV_TRANSPARENCY_CHANGED,
                    combo_width,
                    base_id,
                );
                flags |= show_property_row(
                    ui,
                    &mut m.lightfastness,
                    SAV_LIGHTFASTNESS_CHANGED,
                    combo_width,
                    base_id,
                );
                flags |= show_property_row(
                    ui,
                    &mut m.permanence,
                    SAV_PERMANENCE_CHANGED,
                    combo_width,
                    base_id,
                );
                flags |= show_property_row(
                    ui,
                    &mut m.staining,
                    SAV_STAINING_CHANGED,
                    combo_width,
                    base_id,
                );
                flags |= show_property_row(
                    ui,
                    &mut m.granulation,
                    SAV_GRANULATION_CHANGED,
                    combo_width,
                    base_id,
                );
                flags |= show_property_row(
                    ui,
                    &mut m.opacity,
                    SAV_OPACITY_CHANGED,
                    combo_width,
                    base_id,
                );
                flags |=
                    show_property_row(ui, &mut m.finish, SAV_FINISH_CHANGED, combo_width, base_id);
                flags |= show_property_row(
                    ui,
                    &mut m.metallicness,
                    SAV_METALLICNESS_CHANGED,
                    combo_width,
                    base_id,
                );
                flags |= show_property_row(
                    ui,
                    &mut m.fluorescence,
                    SAV_FLUORESCENCE_CHANGED,
                    combo_width,
                    base_id,
                );
                flags |= show_property_row(
                    ui,
                    &mut m.luminescence,
                    SAV_LUMINESCENCE_CHANGED,
                    combo_width,
                    base_id,
                );
            });

        flags
    }
}
