// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use crate::{ColourMathInto, drawer::Drawer};
use colour_math_beigui::{ColourAttributeDisplay, ColourAttributesDisplay, DrawAll};
use eframe::egui;

pub trait ShowAttributeDisplay: DrawAll {
    fn show(&self, ui: &mut egui::Ui, size: egui::Vec2) -> egui::Response {
        let (response, painter) = ui.allocate_painter(size, egui::Sense::empty());
        let drawer = Drawer::new(painter, None);

        self.draw_all(&drawer);

        response
    }
}

impl ShowAttributeDisplay for ColourAttributeDisplay {}

pub trait ShowAttributesDisplay {
    fn show(&mut self, ui: &mut egui::Ui);
}

impl ShowAttributesDisplay for ColourAttributesDisplay {
    fn show(&mut self, ui: &mut egui::Ui) {
        let row_size: egui::Vec2 = self.individual_display_size.cm_into();
        ui.vertical(|ui| {
            let total_items = self.len();

            for (count, cad) in self.colour_attribute_displays.iter().enumerate() {
                cad.show(ui, row_size);
                if count < total_items - 1 {
                    ui.add_space(4.0);
                }
            }
        });
    }
}
