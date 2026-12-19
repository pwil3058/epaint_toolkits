// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::path::PathBuf;

use colour_math::{
    HCV, HueConstants, IntoRGB, ScalarAttributeType, fixed_denominator_rational_numbers::UFDRNum,
};
use colour_math_beigui::ColourAttributeType;
use colour_math_iced_lib::{ColourEditorMessage, ManipulatorMessage};
use epaint::new_paint::Paint;
use epaint::paint_medium::AllPropertiesMedium;
use epaint::properties::{
    Finish, Fluorescence, Granulation, Lightfastness, Luminescence, Metallicness, Opacity,
    Permanence, Staining, Transparency,
};
use epaint_beigui::icons::XPMS;
use epaint_beigui::{FactoryAction, PaintFactory};
use epaint_iced_lib::{
    PaintEditorMessage, PaintFactoryMessage, PaintFactoryUiState, update_paint_factory,
    view_paint_factory, xpm_to_window_icon,
};
use iced::keyboard;
use iced::widget::{button, column, container, row, stack, text, text_input};
use iced::{Alignment, Color, Element, Length, Padding, Size, Subscription, Theme, window};

pub fn main() -> iced::Result {
    let icon = XPMS
        .iter()
        .find(|(name, _)| *name == "paint_standard")
        .and_then(|(_, xpm)| xpm_to_window_icon(xpm));

    iced::application(GuiRunner::boot, GuiRunner::update, GuiRunner::view)
        .title("Epaint Factory (Iced)")
        .theme(Theme::Dark)
        .subscription(GuiRunner::subscription)
        .window(window::Settings {
            size: Size::new(1240.0, 680.0),
            icon,
            ..window::Settings::default()
        })
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileDialogMode {
    Load,
    SaveAs,
}

#[derive(Debug, Clone)]
enum AppMessage {
    Factory(PaintFactoryMessage<AllPropertiesMedium>),
    FilePathChanged(String),
    FileDialogCancel,
    FileDialogConfirm,
}

struct GuiRunner {
    factory: PaintFactory<AllPropertiesMedium>,
    ui_state: PaintFactoryUiState,
    file_dialog: Option<FileDialogMode>,
    file_path_input: String,
}

impl GuiRunner {
    fn boot() -> Self {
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

        let mut factory =
            PaintFactory::new(UFDRNum::from(680u32), &editor_attr_types, &wheel_attr_types);

        factory.series_name_entry.text = String::from("Sample Range");
        factory.proprietor_entry.text = String::from("Acme Colours");
        factory.sync_range_id_from_entries();

        let sample_paints = [
            Paint::new(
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
            ),
            Paint::new(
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
            ),
            Paint::new(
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
            ),
            Paint::new(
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
            ),
        ];

        for paint in sample_paints {
            factory.paint_editor.edit_paint(&paint);
            factory.commit_editor_paint();
        }
        factory.paint_editor.reset();
        factory.paint_table.selected_key = None;
        factory.hue_wheel.selected_key = None;
        factory.saved_digest = factory.paint_table.paint_range.digest().unwrap_or_default();
        factory.status_message = String::from("Ready");

        Self {
            factory,
            ui_state: PaintFactoryUiState::default(),
            file_dialog: None,
            file_path_input: String::new(),
        }
    }

    fn subscription(&self) -> Subscription<AppMessage> {
        keyboard::listen().filter_map(|event| match event {
            keyboard::Event::ModifiersChanged(mods) => Some(AppMessage::Factory(
                PaintFactoryMessage::Editor(PaintEditorMessage::Colour(
                    ColourEditorMessage::Manipulator(ManipulatorMessage::ModifiersChanged(mods)),
                )),
            )),
            _ => None,
        })
    }

    fn update(&mut self, message: AppMessage) {
        match message {
            AppMessage::Factory(f_msg) => {
                match update_paint_factory(&mut self.factory, &mut self.ui_state, &f_msg) {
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
            }
            AppMessage::FilePathChanged(s) => {
                self.file_path_input = s;
            }
            AppMessage::FileDialogCancel => {
                self.file_dialog = None;
            }
            AppMessage::FileDialogConfirm => {
                if let Some(mode) = self.file_dialog.take() {
                    let path = PathBuf::from(self.file_path_input.trim());
                    let action_label = match mode {
                        FileDialogMode::Load => "Load",
                        FileDialogMode::SaveAs => "Save",
                    };
                    let result = match mode {
                        FileDialogMode::Load => self.factory.load_from_file(&path),
                        FileDialogMode::SaveAs => self.factory.write_to_file(&path),
                    };
                    if let Err(err) = result {
                        self.factory.status_message = format!("{action_label} failed: {err}");
                    }
                }
            }
        }
    }

    fn view(&self) -> Element<'_, AppMessage> {
        let base = view_paint_factory(&self.factory, &self.ui_state).map(AppMessage::Factory);

        if let Some(mode) = self.file_dialog {
            let (title, action_label) = match mode {
                FileDialogMode::Load => ("Load Paint Collection", "Load"),
                FileDialogMode::SaveAs => ("Save Paint Collection As", "Save"),
            };

            let mut confirm_btn = button(text(action_label).size(12))
                .padding(Padding::new(3.0).left(10.0).right(10.0));
            if !self.file_path_input.trim().is_empty() {
                confirm_btn = confirm_btn.on_press(AppMessage::FileDialogConfirm);
            }

            let dialog = container(
                column![
                    text(title).size(14),
                    text("File path (.json):").size(12),
                    text_input("paint_range.json", &self.file_path_input)
                        .width(Length::Fixed(420.0))
                        .size(12)
                        .padding(Padding::new(4.0).left(6.0).right(6.0))
                        .on_input(AppMessage::FilePathChanged),
                    row![
                        button(text("Cancel").size(12))
                            .padding(Padding::new(3.0).left(10.0).right(10.0))
                            .on_press(AppMessage::FileDialogCancel),
                        confirm_btn,
                    ]
                    .spacing(8),
                ]
                .spacing(8),
            )
            .padding(14)
            .style(|theme: &iced::Theme| {
                let palette = theme.extended_palette();
                container::Style {
                    background: Some(palette.background.strong.color.into()),
                    border: iced::Border {
                        color: palette.primary.strong.color,
                        width: 1.5,
                        radius: 6.0.into(),
                    },
                    ..container::Style::default()
                }
            });

            let backdrop = container(dialog)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .style(|_| container::Style {
                    background: Some(Color::from_rgba8(0, 0, 0, 0.45).into()),
                    ..container::Style::default()
                });

            stack![base, backdrop].into()
        } else {
            base
        }
    }
}
