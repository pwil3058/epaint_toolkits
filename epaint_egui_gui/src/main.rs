// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use eframe::egui;

use colour_math::{HCV, HueConstants, IntoRGB, fixed_denominator_rational_numbers::UFDRNum};
use colour_math_beigui::ColourAttributeType;
use epaint::new_paint::Paint;
use epaint::paint_medium::{AllPropertiesMedium, PaintMedium};
use epaint::paint_range::PaintRange;
use epaint::properties::{
    Finish, Fluorescence, Granulation, Lightfastness, Luminescence, Metallicness, Opacity,
    Permanence, Staining, Transparency,
};
use epaint_beigui::{PaintEditor, PaintRangeTable, PaintTableAction, TakenPaint};
use epaint_egui_lib::Show;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        persist_window: true,
        viewport: egui::ViewportBuilder::default().with_inner_size(egui::vec2(1240.0, 680.0)),
        ..Default::default()
    };

    let attribute_types = [
        ColourAttributeType::Hue,
        ColourAttributeType::Value,
        ColourAttributeType::Chroma,
        ColourAttributeType::Warmth,
    ];

    eframe::run_native(
        "Epaint egui demo",
        options,
        Box::new(move |cc| Ok(Box::new(GuiRunner::new(cc, &attribute_types)))),
    )
}

pub struct GuiRunner {
    pub paint_table: PaintRangeTable<AllPropertiesMedium>,
    pub paint_editor: PaintEditor<AllPropertiesMedium>,
    pub status_message: String,
}

impl GuiRunner {
    pub fn new(_cc: &eframe::CreationContext<'_>, attribute_types: &[ColourAttributeType]) -> Self {
        let mut paint_range = PaintRange::<AllPropertiesMedium>::default();
        paint_range.set_proprietor("Acme Colours");
        paint_range.set_range_name("Sample Range");

        paint_range.add(Paint::new(
            "AC-001",
            "Cadmium Red",
            HCV::RED.into_rgb(),
            "Warm opaque red",
            AllPropertiesMedium {
                transparency: Transparency::Opaque,
                lightfastness: Lightfastness::Excellent,
                permanence: Permanence::ExtremelyPermanent,
                staining: Staining::ModerateStaining,
                granulation: Granulation::NonGranulating,
                opacity: Opacity::Opaque,
                finish: Finish::SemiGloss,
                metallicness: Metallicness::NonMetallic,
                fluorescence: Fluorescence::NonFluorescent,
                luminescence: Luminescence::NonLuminescent,
            },
        ));

        paint_range.add(Paint::new(
            "AC-002",
            "Hansa Yellow",
            HCV::YELLOW.into_rgb(),
            "Bright transparent yellow",
            AllPropertiesMedium {
                transparency: Transparency::Transparent,
                lightfastness: Lightfastness::VeryGood,
                permanence: Permanence::Permanent,
                staining: Staining::LowStaining,
                granulation: Granulation::NonGranulating,
                opacity: Opacity::Transparent,
                finish: Finish::Gloss,
                metallicness: Metallicness::NonMetallic,
                fluorescence: Fluorescence::NonFluorescent,
                luminescence: Luminescence::NonLuminescent,
            },
        ));

        paint_range.add(Paint::new(
            "AC-003",
            "French Ultramarine",
            HCV::BLUE.into_rgb(),
            "Classic granulating blue",
            AllPropertiesMedium {
                transparency: Transparency::Transparent,
                lightfastness: Lightfastness::Excellent,
                permanence: Permanence::ExtremelyPermanent,
                staining: Staining::LowStaining,
                granulation: Granulation::Granulating,
                opacity: Opacity::SemiTransparent,
                finish: Finish::SemiFlat,
                metallicness: Metallicness::NonMetallic,
                fluorescence: Fluorescence::NonFluorescent,
                luminescence: Luminescence::NonLuminescent,
            },
        ));

        paint_range.add(Paint::new(
            "AC-004",
            "Quinacridone Magenta",
            HCV::MAGENTA.into_rgb(),
            "High staining glazing magenta",
            AllPropertiesMedium {
                transparency: Transparency::Clear,
                lightfastness: Lightfastness::VeryGood,
                permanence: Permanence::Permanent,
                staining: Staining::HighStaining,
                granulation: Granulation::NonGranulating,
                opacity: Opacity::Clear,
                finish: Finish::Gloss,
                metallicness: Metallicness::NonMetallic,
                fluorescence: Fluorescence::SemiFluorescent,
                luminescence: Luminescence::SemiLuminescent,
            },
        ));

        Self {
            paint_table: PaintRangeTable::new(UFDRNum::from(680u32), paint_range, attribute_types),
            paint_editor: PaintEditor::builder(attribute_types).build(),
            status_message: String::from("Ready — double-click a paint row to edit"),
        }
    }

    pub fn show_editor_panel(&mut self, ui: &mut egui::Ui) {
        self.paint_editor.show(ui);

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);

        ui.horizontal(|ui| {
            let is_editing = self.paint_editor.is_editing();
            let can_commit =
                self.paint_editor.is_ready() && (!is_editing || self.paint_editor.has_changes());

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
                        self.paint_table.paint_range.add(paint);
                        self.paint_table.selected_key = Some(key.clone());
                        self.status_message = format!("Added paint '{key}'");
                    }
                    Ok(TakenPaint::Edited { edited, original }) => {
                        if edited.key() != original.key() {
                            let _ = self.paint_table.paint_range.remove(original.key());
                        }
                        let key = edited.key().to_string();
                        self.paint_table.paint_range.add(edited);
                        self.paint_table.selected_key = Some(key.clone());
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
                self.paint_table.selected_key = None;
                self.status_message = "Editor reset".to_string();
            }
        });

        ui.add_space(4.0);
        ui.label(format!(
            "State: 0x{:05X} | {}",
            self.paint_editor.current_state.0, self.status_message
        ));
    }

    pub fn show_table_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading(format!(
            "{} ({})",
            self.paint_table.paint_range.range_id().name,
            AllPropertiesMedium::NAME
        ));
        ui.separator();

        match self.paint_table.show(ui) {
            PaintTableAction::Selected(key) => {
                self.status_message = format!("Selected '{key}' (double-click to edit)");
            }
            PaintTableAction::EditRequested(key) => {
                if let Some(paint) = self.paint_table.paint_range.get_paint(&key).cloned() {
                    self.paint_editor.edit_paint(&paint);
                    self.status_message = format!("Editing '{key}'");
                }
            }
            PaintTableAction::None => {}
        }
    }
}

impl eframe::App for GuiRunner {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::Panel::right("paint_editor_panel")
            .resizable(false)
            .show(ui, |ui| {
                self.show_editor_panel(ui);
            });

        egui::CentralPanel::default().show(ui, |ui| {
            self.show_table_panel(ui);
        });
    }
}
