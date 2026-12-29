// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;

pub(crate) use colour_math::RGB;
use colour_math_beigui::{
    CLUMS_INCR_LABEL, CLUMSY_DECR_LABEL, ColourAttributeDisplayIfce,
    colour_manipulator::{
        AttributeModifier, AttributeModifierIfce, ColourManipulator, DeltaSize, Dimensions,
    },
};

use crate::drawer::Drawer;
use crate::{ColourMathInto, ShowColourMath};

impl<A: ColourAttributeDisplayIfce> ShowColourMath for AttributeModifier<A>
where
    Self: AttributeModifierIfce<A>,
{
    type Output = Option<RGB<u8>>;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output {
        let mut new_rgb = None;
        let btn_size: egui::Vec2 = self.button_size().cm_into();

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = f32::from(self.button_spacing());
            if ui
                .add_sized(btn_size, egui::Button::new(CLUMSY_DECR_LABEL))
                .clicked()
            {
                new_rgb = self.decr();
            }
            let (_, painter) = ui.allocate_painter(self.bar_size().cm_into(), egui::Sense::empty());
            let drawer = Drawer::new(painter, None);

            self.cad().draw_all(&drawer);
            if ui
                .add_sized(btn_size, egui::Button::new(CLUMS_INCR_LABEL))
                .clicked()
            {
                new_rgb = self.incr();
            }
        });

        new_rgb
    }
}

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

        ui.spacing_mut().item_spacing.y = 3.0;

        let h_rgb = self.hue_modifier.show(ui);
        let v_rgb = self.value_modifier.show(ui);
        let c_rgb = self.chroma_modifier.show(ui);

        if let Some(rgb) = h_rgb.or(v_rgb).or(c_rgb) {
            self.set_colour(&rgb);
            changed = true;
        }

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
