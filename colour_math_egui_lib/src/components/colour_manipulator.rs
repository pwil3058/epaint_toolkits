// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::{
    BLACK_LEFT_TRIANGLE, BLACK_RIGHT_TRIANGLE, ColourAttributeDisplayIfce, ColourManipulator,
    DeltaSize,
};
use eframe::egui;

use crate::ShowColourMath;
use crate::drawer::Drawer;
use crate::widgets::coloured_block::ShowColouredBlock;

impl ShowColourMath for ColourManipulator {
    type Output = bool;

    fn show(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        let delta = ui.ctx().input(|i| {
            if i.modifiers.ctrl {
                DeltaSize::Small
            } else if i.modifiers.shift {
                DeltaSize::Large
            } else {
                DeltaSize::Normal
            }
        });
        self.set_delta_size(delta);

        let btn_w = f32::from(self.button_width);
        let bar_w = f32::from(self.bar_width());
        let bar_h = f32::from(self.bar_height);
        let spacing = f32::from(self.spacing);
        let btn_size = egui::vec2(btn_w, bar_h);
        let bar_size = egui::vec2(bar_w, bar_h);

        ui.spacing_mut().item_spacing = egui::vec2(spacing, 3.0);

        // 1. Hue Row: [ <- ] [ Hue Bar ] [ -> ]
        ui.horizontal(|ui| {
            if ui
                .add_sized(btn_size, egui::Button::new(BLACK_LEFT_TRIANGLE))
                .on_hover_text("Rotate hue anti-clockwise")
                .clicked()
            {
                changed |= self.rotate_anti_clockwise();
            }
            let (rect, _resp) = ui.allocate_exact_size(bar_size, egui::Sense::hover());
            let drawer = Drawer::new(ui.painter().with_clip_rect(rect), None);
            self.hue_cad.draw_all(&drawer);
            if ui
                .add_sized(btn_size, egui::Button::new(BLACK_RIGHT_TRIANGLE))
                .on_hover_text("Rotate hue clockwise")
                .clicked()
            {
                changed |= self.rotate_clockwise();
            }
        });

        // 2. Value Row: [ <- ] [ Value Bar ] [ -> ]
        ui.horizontal(|ui| {
            if ui
                .add_sized(btn_size, egui::Button::new(BLACK_LEFT_TRIANGLE))
                .on_hover_text("Decrease value (darker)")
                .clicked()
            {
                changed |= self.decr_value();
            }
            let (rect, _resp) = ui.allocate_exact_size(bar_size, egui::Sense::hover());
            let drawer = Drawer::new(ui.painter().with_clip_rect(rect), None);
            self.value_cad.draw_all(&drawer);
            if ui
                .add_sized(btn_size, egui::Button::new(BLACK_RIGHT_TRIANGLE))
                .on_hover_text("Increase value (lighter)")
                .clicked()
            {
                changed |= self.incr_value();
            }
        });

        // 3. Chroma Row: [ <- ] [ Chroma Bar ] [ -> ]
        ui.horizontal(|ui| {
            if ui
                .add_sized(btn_size, egui::Button::new(BLACK_LEFT_TRIANGLE))
                .on_hover_text("Decrease chroma (less saturated)")
                .clicked()
            {
                changed |= self.decr_chroma();
            }
            let (rect, _resp) = ui.allocate_exact_size(bar_size, egui::Sense::hover());
            let drawer = Drawer::new(ui.painter().with_clip_rect(rect), None);
            self.chroma_cad.draw_all(&drawer);
            if ui
                .add_sized(btn_size, egui::Button::new(BLACK_RIGHT_TRIANGLE))
                .on_hover_text("Increase chroma (more saturated)")
                .clicked()
            {
                changed |= self.incr_chroma();
            }
        });

        // 4. Coloured Block Display
        self.colour_display.show(ui);
        if self.colour_display.has_samples() {
            ui.horizontal(|ui| {
                if ui.button("Auto Match Samples").clicked() {
                    self.colour_display.auto_match_sample_rgb_average();
                    let rgb = self.colour_display.colour;
                    self.set_colour(&rgb);
                    changed = true;
                }
            });
        }

        changed
    }
}
