// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::path::PathBuf;

use colour_math::{ScalarAttributeType, fixed_denominator_rational_numbers::UFDRNum};
use colour_math_beigui::ColourAttributeType;
use colour_math_iced_lib::{ColourEditorMessage, ManipulatorMessage};
use epaint::paint_medium::AllPropertiesMedium;
use epaint_beigui::icons::XPMS;
use epaint_beigui::{FactoryAction, PaintFactory};
use epaint_iced_lib::{
    PaintEditorMessage, PaintFactoryMessage, PaintFactoryUiState, update_paint_factory,
    view_paint_factory, xpm_to_window_icon,
};
use iced::keyboard;
use iced::widget::{button, column, container, row, stack, text, text_input};
use iced::{Alignment, Color, Element, Length, Padding, Size, Subscription, Task, Theme, window};

pub fn main() -> iced::Result {
    let recollections_path =
        path_utilities::expand_home_dir_or_mine("~/.config/epaint/recollections.json");
    if let Err(err) = recollections::init(&recollections_path) {
        eprintln!(
            "Warning: could not initialise recollections at {}: {err}",
            recollections_path.display()
        );
    }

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
    Factory(PaintFactoryMessage),
    FilePathChanged(String),
    BrowseClicked,
    FileBrowsed(Option<PathBuf>),
    FileDialogCancel,
    FileDialogConfirm,
    FocusNext,
    FocusPrevious,
}

struct GuiRunner {
    factory: PaintFactory<AllPropertiesMedium>,
    ui_state: PaintFactoryUiState,
    file_dialog: Option<FileDialogMode>,
    file_path_input: String,
}

impl GuiRunner {
    fn boot() -> Self {
        let table_attr_types = [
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

        let mut factory = PaintFactory::builder()
            .table_width(UFDRNum::from(680u32))
            .table_attr_types(&table_attr_types)
            .wheel_attr_types(&wheel_attr_types)
            .build();

        factory.series_name_entry.text = String::from("Sample Range");
        factory.proprietor_entry.text = String::from("Acme Colours");
        factory.sync_range_id_from_entries();
        factory.commit_editor_paint();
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
            keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(keyboard::key::Named::Tab),
                modifiers,
                ..
            } => {
                if modifiers.shift() {
                    Some(AppMessage::FocusPrevious)
                } else {
                    Some(AppMessage::FocusNext)
                }
            }
            _ => None,
        })
    }

    fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match message {
            AppMessage::Factory(f_msg) => {
                match update_paint_factory(&mut self.factory, &mut self.ui_state, &f_msg) {
                    FactoryAction::LoadRequested => {
                        self.file_path_input =
                            epaint_beigui::initial_load_path(self.factory.current_path.as_deref())
                                .map(|p| p.display().to_string())
                                .unwrap_or_default();
                        self.file_dialog = Some(FileDialogMode::Load);
                    }
                    FactoryAction::SaveAsRequested => {
                        let slug = self
                            .factory
                            .range_id()
                            .name
                            .trim()
                            .to_lowercase()
                            .replace(' ', "_");
                        let default_name = if slug.is_empty() {
                            String::from("paint_range.json")
                        } else {
                            format!("{slug}.json")
                        };
                        self.file_path_input = epaint_beigui::initial_save_path(
                            self.factory.current_path.as_deref(),
                            &default_name,
                        )
                        .display()
                        .to_string();
                        self.file_dialog = Some(FileDialogMode::SaveAs);
                    }
                    FactoryAction::None => {}
                }
                Task::none()
            }
            AppMessage::FilePathChanged(s) => {
                self.file_path_input = s;
                Task::none()
            }
            AppMessage::BrowseClicked => {
                let current_path = if self.file_path_input.trim().is_empty() {
                    self.factory.current_path.clone()
                } else {
                    Some(PathBuf::from(self.file_path_input.trim()))
                };

                match self.file_dialog {
                    Some(FileDialogMode::Load) => Task::perform(
                        epaint_beigui::pick_paint_file_async(current_path),
                        AppMessage::FileBrowsed,
                    ),
                    Some(FileDialogMode::SaveAs) => {
                        let default_name = current_path
                            .as_ref()
                            .and_then(|p| p.file_name())
                            .and_then(|n| n.to_str())
                            .map(String::from);
                        Task::perform(
                            epaint_beigui::save_paint_file_async(current_path, default_name),
                            AppMessage::FileBrowsed,
                        )
                    }
                    None => Task::none(),
                }
            }
            AppMessage::FileBrowsed(Some(path)) => {
                self.file_path_input = path.display().to_string();
                Task::none()
            }
            AppMessage::FileBrowsed(None) => Task::none(),
            AppMessage::FileDialogCancel => {
                self.file_dialog = None;
                Task::none()
            }
            AppMessage::FileDialogConfirm => {
                if let Some(mode) = self.file_dialog.take() {
                    let raw_input = self.file_path_input.trim();
                    let path = path_utilities::absolute_path_buf(raw_input)
                        .unwrap_or_else(|_| PathBuf::from(raw_input));
                    let result = match mode {
                        FileDialogMode::Load => self.factory.load_from_file(&path),
                        FileDialogMode::SaveAs => self.factory.write_to_file(&path),
                    };
                    match result {
                        Ok(()) => epaint_beigui::remember_paint_path(&path),
                        Err(err) => {
                            self.factory.status_message = format!("File operation failed: {err}");
                        }
                    }
                }
                Task::none()
            }
            AppMessage::FocusNext => iced::widget::operation::focus_next(),
            AppMessage::FocusPrevious => iced::widget::operation::focus_previous(),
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
                    row![
                        text_input("paint_range.json", &self.file_path_input)
                            .width(Length::Fixed(340.0))
                            .size(12)
                            .padding(Padding::new(4.0).left(6.0).right(6.0))
                            .on_input(AppMessage::FilePathChanged),
                        button(text("Browse...").size(12))
                            .padding(Padding::new(3.0).left(10.0).right(10.0))
                            .on_press(AppMessage::BrowseClicked),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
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
