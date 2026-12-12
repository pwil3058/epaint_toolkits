// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{RGB, RGBConstants};
use colour_math_beigui::{ColourAttributeType, ColourEditor};
use colour_math_egui_lib::components::colour_editor::ShowColourEditor;
use eframe::egui;

pub struct AppShell {
    pub colour_editor: ColourEditor,
}

impl AppShell {
    pub fn new(_cc: &eframe::CreationContext<'_>, sliders: &[ColourAttributeType]) -> Self {
        Self {
            colour_editor: ColourEditor::builder()
                .attribute_types(sliders)
                .initial_colour(&RGB::<u8>::DARK_GREY)
                .build(),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.colour_editor
            .show(ui, &egui::Vec2 { x: 400.0, y: 34.0 });
    }
}
