// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;

use colour_math_beigui::ColourAttributeType;
use epaint::{PaintRange, PropertyType, PropertyTypes};
use epaint_beigui::{PaintEditor, TakenPaint};
use epaint_egui_lib::components::paint_editor::ShowPaintEditor;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        persist_window: true,
        viewport: egui::ViewportBuilder::default().with_inner_size(egui::vec2(820.0, 680.0)),
        ..Default::default()
    };

    let attribute_types = [
        ColourAttributeType::Hue,
        ColourAttributeType::Value,
        ColourAttributeType::Chroma,
        ColourAttributeType::Warmth,
    ];

    let property_types = PropertyTypes(vec![
        PropertyType::Transparency,
        PropertyType::Lightfastness,
        PropertyType::Permanence,
        PropertyType::Staining,
        PropertyType::Granulation,
        PropertyType::Luminescence,
    ]);

    eframe::run_native(
        "Epaint egui demo",
        options,
        Box::new(move |cc| {
            Ok(Box::new(GuiRunner::new(
                cc,
                &attribute_types,
                property_types,
            )))
        }),
    )
}

pub struct GuiRunner {
    pub paint_editor: PaintEditor,
    pub paint_range: PaintRange,
    pub status_message: String,
}

impl GuiRunner {
    pub fn new(
        _cc: &eframe::CreationContext<'_>,
        attribute_types: &[ColourAttributeType],
        property_types: PropertyTypes,
    ) -> Self {
        Self {
            paint_editor: PaintEditor::builder(attribute_types, property_types).build(),
            paint_range: PaintRange::default(),
            status_message: String::from("Ready"),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_top(|ui| {
            // Left: PaintEditor stack + test factory buttons
            ui.vertical(|ui| {
                self.paint_editor
                    .show(ui, &egui::Vec2 { x: 400.0, y: 34.0 });

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(4.0);

                ui.horizontal(|ui| {
                    let is_editing = self.paint_editor.is_editing();
                    let can_commit = self.paint_editor.is_ready()
                        && (!is_editing || self.paint_editor.has_changes());

                    let commit_label = if is_editing {
                        "Accept Changes"
                    } else {
                        "Add Paint"
                    };

                    if ui
                        .add_enabled(can_commit, egui::Button::new(commit_label))
                        .clicked()
                    {
                        match self.paint_editor.take_paint() {
                            Ok(TakenPaint::New(paint)) => {
                                let key = paint.key().to_string();
                                self.paint_range.add(paint);
                                self.status_message = format!("Added paint '{key}'");
                            }
                            Ok(TakenPaint::Edited { edited, original }) => {
                                if edited.key() != original.key() {
                                    let _ = self.paint_range.remove(original.key());
                                }
                                let key = edited.key().to_string();
                                self.paint_range.add(edited);
                                self.status_message = format!("Updated paint '{key}'");
                            }
                            Err(err) => {
                                self.status_message = err.to_string();
                            }
                        }
                    }

                    if ui
                        .add_enabled(
                            is_editing || self.paint_editor.has_changes(),
                            egui::Button::new("New / Reset"),
                        )
                        .clicked()
                    {
                        self.paint_editor.reset();
                        self.status_message = "Editor reset".to_string();
                    }
                });

                ui.add_space(4.0);
                ui.label(format!(
                    "State: 0x{:05X} | {}",
                    self.paint_editor.current_state.0, self.status_message
                ));
            });

            ui.separator();

            // Right: Simple PaintRange list to test clicking a paint to edit it
            ui.vertical(|ui| {
                ui.heading("Paint Range (Click to Edit)");
                ui.separator();

                let mut selected_for_edit = None;
                egui::ScrollArea::vertical().show(ui, |ui| {
                    for paint in self.paint_range.paints() {
                        let is_current = self
                            .paint_editor
                            .edited_paint
                            .as_ref()
                            .is_some_and(|ep| ep.key() == paint.key());

                        if ui.selectable_label(is_current, paint.key()).clicked() {
                            selected_for_edit = Some(paint.clone());
                        }
                    }
                });

                if let Some(paint) = selected_for_edit {
                    self.paint_editor.edit_paint(&paint);
                    self.status_message = format!("Editing '{}'", paint.key());
                }
            });
        });
    }
}

impl eframe::App for GuiRunner {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show_inside(ui, |ui| {
            self.show(ui);
        });
    }
}
