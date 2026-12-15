// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;

use colour_math_egui_lib::components::colour_editor::ShowColourEditor;

use epaint_beigui::{
    MaskedCondns, PaintEditor, SAV_ID_CHANGED, SAV_ID_READY, SAV_NAME_CHANGED, SAV_NAME_READY,
    SAV_NOTES_CHANGED, SAV_NOTES_READY, SAV_RGB_CHANGED,
};

use crate::Show;
use crate::widgets::text_entry::ShowTextEntry;

pub trait ShowPaintEditor {
    fn show(&mut self, ui: &mut egui::Ui);
}

impl ShowPaintEditor for PaintEditor {
    fn show(&mut self, ui: &mut egui::Ui) {
        ui.vertical(|ui| {
            #[cfg(feature = "paints_have_ids")]
            if self.id_entry.show(ui) {
                let condns = SAV_ID_CHANGED
                    | if self.id_entry.is_ready() {
                        SAV_ID_READY
                    } else {
                        0
                    };
                self.current_state.merge(MaskedCondns {
                    condns,
                    mask: SAV_ID_READY | SAV_ID_CHANGED,
                });
            }

            if self.name_entry.show(ui) {
                let condns = SAV_NAME_CHANGED
                    | if self.name_entry.is_ready() {
                        SAV_NAME_READY
                    } else {
                        0
                    };
                self.current_state.merge(MaskedCondns {
                    condns,
                    mask: SAV_NAME_READY | SAV_NAME_CHANGED,
                });
            }

            if self.notes_entry.show(ui) {
                let condns = SAV_NOTES_CHANGED
                    | if self.notes_entry.is_ready() {
                        SAV_NOTES_READY
                    } else {
                        0
                    };
                self.current_state.merge(MaskedCondns {
                    condns,
                    mask: SAV_NOTES_READY | SAV_NOTES_CHANGED,
                });
            }

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            let prop_flags = self.properties_editor.show(ui);
            if prop_flags != 0 {
                self.current_state.merge(MaskedCondns {
                    condns: prop_flags,
                    mask: prop_flags,
                });
            }

            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);

            let prev_rgb = self.colour_editor.colour;
            self.colour_editor.show(ui);
            if self.colour_editor.colour != prev_rgb {
                self.current_state.merge(MaskedCondns {
                    condns: SAV_RGB_CHANGED,
                    mask: SAV_RGB_CHANGED,
                });
            }
        });
    }
}
