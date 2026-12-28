// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{RGB, RGBConstants};
use colour_math_beigui::new_colour_editor::{ColourEditor, ColourEditorBuilder};
use colour_math_egui_lib::ShowColourMath;
use eframe::egui;

pub struct AppShell {
    pub colour_editor: ColourEditor,
}

impl AppShell {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            colour_editor: ColourEditor::builder()
                .initial_colour(&RGB::<u8>::DARK_GREY)
                .build(),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        self.colour_editor.show(ui);
    }
}
