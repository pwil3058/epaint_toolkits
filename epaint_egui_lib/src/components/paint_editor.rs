// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_egui_lib::components::colour_editor::ShowColourEditor;
use eframe::egui;
use epaint_beigui::{
    MaskedCondns, PaintEditor, SAV_ID_CHANGED, SAV_ID_READY, SAV_NAME_CHANGED, SAV_NAME_READY,
    SAV_NOTES_CHANGED, SAV_NOTES_READY, SAV_RGB_CHANGED, TakenPaint,
};

use crate::widgets::properties::ShowProperties;
use crate::widgets::text_entry::ShowTextEntry;

pub trait ShowPaintEditor {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        attribute_display_size: &egui::Vec2,
    ) -> Option<TakenPaint>;
}

impl ShowPaintEditor for PaintEditor {
    fn show(
        &mut self,
        ui: &mut egui::Ui,
        attribute_display_size: &egui::Vec2,
    ) -> Option<TakenPaint> {
        let mut taken_paint = None;

        ui.horizontal(|ui| {
            // Left side: ColourEditor
            let prev_rgb = self.colour_editor.colour;
            self.colour_editor.show(ui, attribute_display_size);
            if self.colour_editor.colour != prev_rgb {
                self.current_state.merge(MaskedCondns {
                    condns: SAV_RGB_CHANGED,
                    mask: SAV_RGB_CHANGED,
                });
            }

            ui.separator();

            // Right side: Text entries + Dynamic Properties stack + Action buttons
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

                if self.notes_entry.show_multiline(ui) {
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

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                let prop_flags = self.properties.show(ui, "paint_editor");
                if prop_flags != 0 {
                    self.current_state.merge(MaskedCondns {
                        condns: prop_flags,
                        mask: prop_flags,
                    });
                }

                ui.add_space(12.0);
                ui.separator();
                ui.add_space(6.0);

                ui.horizontal(|ui| {
                    let commit_label = if self.is_editing() {
                        "Save Changes"
                    } else {
                        "Create Paint"
                    };

                    let can_commit = self.is_ready() && (!self.is_editing() || self.has_changes());

                    if ui
                        .add_enabled(can_commit, egui::Button::new(commit_label))
                        .clicked()
                    {
                        if let Ok(tp) = self.take_paint() {
                            taken_paint = Some(tp);
                        }
                    }

                    if ui
                        .add_enabled(
                            self.is_editing() || self.has_changes(),
                            egui::Button::new("New / Reset"),
                        )
                        .clicked()
                    {
                        self.reset();
                    }
                });
            });
        });

        taken_paint
    }
}
