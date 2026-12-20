// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::path::PathBuf;

use eframe::egui;

use colour_math::{ScalarAttributeType, fixed_denominator_rational_numbers::UFDRNum};
use colour_math_beigui::ColourAttributeType;
use epaint::paint_medium::AllPropertiesMedium;
use epaint_beigui::icons::XPMS;
use epaint_beigui::{FactoryAction, PaintFactory};
use epaint_egui_lib::{IconSet, ShowEpaint, xpm_to_icon_data};

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default().with_inner_size(egui::vec2(1280.0, 720.0));
    if let Some((_, xpm)) = XPMS.iter().find(|(name, _)| *name == "paint_standard") {
        viewport = viewport.with_icon(xpm_to_icon_data(xpm));
    }

    let options = eframe::NativeOptions {
        persist_window: true,
        viewport,
        ..Default::default()
    };

    let editor_attr_types = [
        ColourAttributeType::Hue,
        ColourAttributeType::Value,
        ColourAttributeType::Chroma,
        ColourAttributeType::Warmth,
    ];
    let wheel_attr_types = [
        ScalarAttributeType::Value,
        ScalarAttributeType::Chroma,
        ScalarAttributeType::Warmth,
    ];

    eframe::run_native(
        "Epaint Factory Demo",
        options,
        Box::new(move |cc| {
            Ok(Box::new(GuiRunner::new(
                cc,
                &editor_attr_types,
                &wheel_attr_types,
            )))
        }),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileDialogMode {
    Load,
    SaveAs,
}

pub struct GuiRunner {
    pub factory: PaintFactory<AllPropertiesMedium>,
    file_dialog: Option<FileDialogMode>,
    file_path_input: String,
}

impl GuiRunner {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        editor_attr_types: &[ColourAttributeType],
        wheel_attr_types: &[ScalarAttributeType],
    ) -> Self {
        IconSet::install(&cc.egui_ctx);

        let mut factory =
            PaintFactory::new(UFDRNum::from(680u32), editor_attr_types, wheel_attr_types);

        factory.series_name_entry.text = String::from("Sample Range");
        factory.proprietor_entry.text = String::from("Acme Colours");
        factory.sync_range_id_from_entries();
        factory.commit_editor_paint();
        factory.paint_editor.reset();
        factory.paint_table.selected_key = None;
        factory.saved_digest = factory.paint_table.paint_range.digest().unwrap_or_default();
        factory.status_message = String::from("Ready");

        Self {
            factory,
            file_dialog: None,
            file_path_input: String::new(),
        }
    }

    fn show_file_dialog(&mut self, ctx: &egui::Context) {
        let Some(mode) = self.file_dialog else {
            return;
        };

        let title = match mode {
            FileDialogMode::Load => "Load Paint Collection",
            FileDialogMode::SaveAs => "Save Paint Collection As",
        };

        let mut open = true;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label("File path (.json):");
                ui.add(egui::TextEdit::singleline(&mut self.file_path_input).desired_width(420.0));
                if ui.button("Browse...").clicked() {
                    let cur = if self.file_path_input.trim().is_empty() {
                        self.factory.current_path.clone()
                    } else {
                        Some(PathBuf::from(self.file_path_input.trim()))
                    };

                    let picked = match mode {
                        FileDialogMode::Load => epaint_beigui::pick_paint_file(cur.as_deref()),
                        FileDialogMode::SaveAs => {
                            let default_name = cur
                                .as_ref()
                                .and_then(|p| p.file_name())
                                .and_then(|n| n.to_str())
                                .map(String::from);
                            epaint_beigui::save_paint_file(cur.as_deref(), default_name.as_deref())
                        }
                    };

                    if let Some(path) = picked {
                        self.file_path_input = path.display().to_string();
                    }
                }
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() {
                        self.file_dialog = None;
                    }
                    let action_label = match mode {
                        FileDialogMode::Load => "Load",
                        FileDialogMode::SaveAs => "Save",
                    };
                    if ui
                        .add_enabled(
                            !self.file_path_input.trim().is_empty(),
                            egui::Button::new(action_label),
                        )
                        .clicked()
                    {
                        let path = PathBuf::from(self.file_path_input.trim());
                        let result = match mode {
                            FileDialogMode::Load => self.factory.load_from_file(&path),
                            FileDialogMode::SaveAs => self.factory.write_to_file(&path),
                        };
                        if let Err(err) = result {
                            self.factory.status_message = format!("{action_label} failed: {err}");
                        }
                        self.file_dialog = None;
                    }
                });
            });

        if !open {
            self.file_dialog = None;
        }
    }
}

impl eframe::App for GuiRunner {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        match self.factory.show(ui) {
            FactoryAction::LoadRequested => {
                self.file_path_input = self
                    .factory
                    .current_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                self.file_dialog = Some(FileDialogMode::Load);
            }
            FactoryAction::SaveAsRequested => {
                self.file_path_input = self
                    .factory
                    .current_path
                    .as_ref()
                    .map(|p| p.display().to_string())
                    .unwrap_or_else(|| {
                        let slug = self
                            .factory
                            .range_id()
                            .name
                            .trim()
                            .to_lowercase()
                            .replace(' ', "_");
                        if slug.is_empty() {
                            String::from("paint_range.json")
                        } else {
                            format!("{slug}.json")
                        }
                    });
                self.file_dialog = Some(FileDialogMode::SaveAs);
            }
            FactoryAction::None => {}
        }

        self.show_file_dialog(ui.ctx());
    }
}
