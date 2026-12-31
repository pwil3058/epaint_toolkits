// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::path::PathBuf;

use colour_math::{ScalarAttributeType, fixed_denominator_rational_numbers::UFDRNum};
use colour_math_beigui::{ColourAttributeType, Image, ScreenSampler};
use colour_math_iced_lib::{
    ColourEditorMessage, ManipulatorMessage, ScreenSamplerMessage, view_screen_sampler_overlay,
};
use epaint::paint_medium::AllPropertiesMedium;
use epaint_beigui::icons::XPMS;
use epaint_beigui::{FactoryAction, PaintFactory, Palette, RangeManagerAction};
use epaint_iced_lib::{
    MixtureMakerMessage, PaintEditorMessage, PaintFactoryMessage, PaintFactoryUiState,
    PaletteMessage, PaletteUiState, RangeManagerMessage, update_paint_factory, update_palette,
    view_paint_factory, view_palette, view_range_manager, xpm_to_window_icon,
};
use iced::keyboard;
use iced::widget::{button, column, container, row, rule, stack, text, text_input};
use iced::{
    Alignment, Color, Element, Length, Padding, Size, Subscription, Task, Theme, theme, window,
};

pub fn main() -> iced::Result {
    let recollections_path =
        path_utilities::expand_home_dir_or_mine("~/.config/epaint/recollections.json");
    if let Err(err) = recollections::init(&recollections_path) {
        eprintln!(
            "Warning: could not initialise recollections at {}: {err}",
            recollections_path.display()
        );
    }

    iced::daemon(GuiRunner::boot, GuiRunner::update, GuiRunner::view)
        .title(GuiRunner::title)
        .theme(GuiRunner::theme)
        .style(GuiRunner::style)
        .subscription(GuiRunner::subscription)
        .run()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum AppTab {
    #[default]
    Factory,
    Palette,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FileDialogMode {
    Load,
    SaveAs,
    LoadRange,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SamplerTarget {
    Factory,
    Palette,
}

#[derive(Debug, Clone)]
enum AppMessage {
    MainWindowOpened(window::Id),
    ManagerWindowOpened(window::Id),
    SamplerWindowOpened(window::Id),
    WindowClosed(window::Id),
    ScaleFactorFetched(f32),
    SampleCaptured(Result<Option<Image>, String>),
    Sampler(ScreenSamplerMessage),
    SelectTab(AppTab),
    Factory(PaintFactoryMessage),
    Palette(PaletteMessage),
    ManagerWindow(RangeManagerMessage),
    FilePathChanged(String),
    BrowseClicked,
    FileBrowsed(Option<PathBuf>),
    FileDialogCancel,
    FileDialogConfirm,
    FocusNext,
    FocusPrevious,
}

struct GuiRunner {
    main_window: Option<window::Id>,
    manager_window: Option<window::Id>,
    sampler_window: Option<window::Id>,
    sampler_target: SamplerTarget,
    scale_factor: f64,
    active_tab: AppTab,
    factory: PaintFactory<AllPropertiesMedium>,
    ui_state: PaintFactoryUiState,
    palette: Palette<AllPropertiesMedium>,
    palette_ui: PaletteUiState,
    file_dialog: Option<FileDialogMode>,
    file_path_input: String,
}

impl GuiRunner {
    fn boot() -> (Self, Task<AppMessage>) {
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

        let palette = Palette::builder()
            .table_width(UFDRNum::from(520u32))
            .table_attr_types(&table_attr_types)
            .wheel_attr_types(&wheel_attr_types)
            .build();

        let icon = XPMS
            .iter()
            .find(|(name, _)| *name == "paint_standard")
            .and_then(|(_, xpm)| xpm_to_window_icon(xpm));

        let (main_id, open_main) = window::open(window::Settings {
            size: Size::new(1240.0, 680.0),
            icon,
            ..window::Settings::default()
        });

        let app = Self {
            main_window: Some(main_id),
            manager_window: None,
            sampler_window: None,
            sampler_target: SamplerTarget::Factory,
            scale_factor: 1.0,
            active_tab: AppTab::default(),
            factory,
            ui_state: PaintFactoryUiState::default(),
            palette,
            palette_ui: PaletteUiState::default(),
            file_dialog: None,
            file_path_input: String::new(),
        };

        let get_scale = window::scale_factor(main_id).map(AppMessage::ScaleFactorFetched);
        (
            app,
            Task::batch([open_main.map(AppMessage::MainWindowOpened), get_scale]),
        )
    }

    fn title(&self, window: window::Id) -> String {
        if Some(window) == self.sampler_window {
            String::from("Select Screen Sample")
        } else if Some(window) == self.manager_window {
            String::from("Paint Range Manager")
        } else {
            String::from("Epaint Workbench (Iced)")
        }
    }

    fn theme(&self, _window: window::Id) -> Theme {
        Theme::Dark
    }

    fn style(&self, theme: &Theme) -> theme::Style {
        if self.sampler_window.is_some() {
            theme::Style {
                background_color: Color::TRANSPARENT,
                text_color: Color::WHITE,
            }
        } else {
            let palette = theme.palette();
            theme::Style {
                background_color: palette.background,
                text_color: palette.text,
            }
        }
    }

    fn subscription(&self) -> Subscription<AppMessage> {
        let keys = keyboard::listen().filter_map(|event| match event {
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
        });

        let closes = window::close_events().map(AppMessage::WindowClosed);
        Subscription::batch([keys, closes])
    }
    fn active_sampler_mut(&mut self) -> &mut ScreenSampler {
        match self.sampler_target {
            SamplerTarget::Factory => {
                &mut self
                    .factory
                    .paint_editor
                    .colour_editor
                    .manipulator
                    .colour_display
                    .screen_sampler
            }
            SamplerTarget::Palette => {
                &mut self
                    .palette
                    .mixture_maker
                    .mixed_colour_display
                    .screen_sampler
            }
        }
    }

    fn open_sampler_window(&mut self, target: SamplerTarget) -> Task<AppMessage> {
        self.sampler_target = target;
        if self.sampler_window.is_none() {
            let (id, open_task) = window::open(window::Settings {
                decorations: false,
                transparent: true,
                fullscreen: true,
                level: window::Level::AlwaysOnTop,
                ..window::Settings::default()
            });
            self.sampler_window = Some(id);
            open_task.map(AppMessage::SamplerWindowOpened)
        } else {
            Task::none()
        }
    }

    fn update(&mut self, message: AppMessage) -> Task<AppMessage> {
        match message {
            AppMessage::MainWindowOpened(id) => {
                self.main_window = Some(id);
                window::scale_factor(id).map(AppMessage::ScaleFactorFetched)
            }
            AppMessage::ManagerWindowOpened(id) => {
                self.manager_window = Some(id);
                Task::none()
            }
            AppMessage::SamplerWindowOpened(id) => {
                self.sampler_window = Some(id);
                Task::none()
            }
            AppMessage::ScaleFactorFetched(sf) => {
                self.scale_factor = f64::from(sf);
                Task::none()
            }
            AppMessage::WindowClosed(id) => {
                if Some(id) == self.main_window {
                    return iced::exit();
                }
                if Some(id) == self.manager_window {
                    self.manager_window = None;
                    self.palette.manager_open = false;
                    return Task::none();
                }
                if Some(id) == self.sampler_window {
                    self.sampler_window = None;
                    let sampler = self.active_sampler_mut();
                    if let Some((p0, p1, sf)) = sampler.pending_capture.take() {
                        return Task::perform(
                            async move { ScreenSampler::capture_between_points(p0, p1, sf) },
                            AppMessage::SampleCaptured,
                        );
                    }
                }
                Task::none()
            }
            AppMessage::SampleCaptured(result) => {
                match result {
                    Ok(Some(img)) => {
                        self.active_sampler_mut().clipboard = Some(img);
                    }
                    Ok(None) => {}
                    Err(err) => {
                        self.factory.status_message = format!("Capture error: {err}");
                    }
                }
                Task::none()
            }
            AppMessage::Sampler(s_msg) => {
                let sf = self.scale_factor;
                let sampler = self.active_sampler_mut();
                match s_msg {
                    ScreenSamplerMessage::DragUpdated(pt) => {
                        sampler.update_drag(pt);
                        Task::none()
                    }
                    ScreenSamplerMessage::Cancelled => {
                        sampler.cancel();
                        if let Some(id) = self.sampler_window {
                            window::close(id)
                        } else {
                            Task::none()
                        }
                    }
                    ScreenSamplerMessage::Finished => {
                        sampler.finish_selection(sf);
                        if let Some(id) = self.sampler_window {
                            window::close(id)
                        } else {
                            Task::none()
                        }
                    }
                }
            }
            AppMessage::SelectTab(tab) => {
                self.active_tab = tab;
                Task::none()
            }
            AppMessage::Factory(f_msg) => {
                let is_take_sample = matches!(
                    f_msg,
                    PaintFactoryMessage::Editor(PaintEditorMessage::Colour(
                        ColourEditorMessage::TakeSample
                    ))
                );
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
                            .range_name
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
                if is_take_sample {
                    return self.open_sampler_window(SamplerTarget::Factory);
                }
                Task::none()
            }
            AppMessage::Palette(p_msg) => {
                let is_take_sample = matches!(
                    p_msg,
                    PaletteMessage::Maker(MixtureMakerMessage::Op(
                        epaint_beigui::MixtureMakerOp::TakeSample
                    ))
                );
                let act = update_palette(&mut self.palette, &mut self.palette_ui, &p_msg);
                if self.palette.manager_open && self.manager_window.is_none() {
                    let (id, open_mgr) = window::open(window::Settings {
                        size: Size::new(980.0, 540.0),
                        ..window::Settings::default()
                    });
                    self.manager_window = Some(id);
                    return open_mgr.map(AppMessage::ManagerWindowOpened);
                } else if !self.palette.manager_open
                    && let Some(id) = self.manager_window.take()
                {
                    return window::close(id);
                }
                if is_take_sample {
                    return self.open_sampler_window(SamplerTarget::Palette);
                }
                if let RangeManagerAction::LoadRangeRequested = act {
                    self.file_path_input = epaint_beigui::initial_load_path(
                        self.palette.range_manager.last_loaded_file().as_deref(),
                    )
                    .map(|p| p.display().to_string())
                    .unwrap_or_default();
                    self.file_dialog = Some(FileDialogMode::LoadRange);
                }
                Task::none()
            }
            AppMessage::ManagerWindow(m_msg) => {
                self.update(AppMessage::Palette(PaletteMessage::Manager(m_msg)))
            }
            AppMessage::FilePathChanged(s) => {
                self.file_path_input = s;
                Task::none()
            }
            AppMessage::BrowseClicked => {
                let current_path = if self.file_path_input.trim().is_empty() {
                    match self.file_dialog {
                        Some(FileDialogMode::LoadRange) => {
                            self.palette.range_manager.last_loaded_file()
                        }
                        _ => self.factory.current_path.clone(),
                    }
                } else {
                    Some(PathBuf::from(self.file_path_input.trim()))
                };

                match self.file_dialog {
                    Some(FileDialogMode::Load | FileDialogMode::LoadRange) => Task::perform(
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
                    match mode {
                        FileDialogMode::Load => match self.factory.load_from_file(&path) {
                            Ok(()) => epaint_beigui::remember_paint_path(&path),
                            Err(err) => {
                                self.factory.status_message = format!("Load failed: {err}");
                            }
                        },
                        FileDialogMode::SaveAs => match self.factory.write_to_file(&path) {
                            Ok(()) => epaint_beigui::remember_paint_path(&path),
                            Err(err) => {
                                self.factory.status_message = format!("Save failed: {err}");
                            }
                        },
                        FileDialogMode::LoadRange => {
                            if let Err(err) = self.palette.range_manager.add_range_from_file(&path)
                            {
                                self.palette.range_manager.status_message =
                                    format!("Load failed: {err}");
                            }
                        }
                    }
                }
                Task::none()
            }
            AppMessage::FocusNext => iced::widget::operation::focus_next(),
            AppMessage::FocusPrevious => iced::widget::operation::focus_previous(),
        }
    }
    fn view(&self, window: window::Id) -> Element<'_, AppMessage> {
        if Some(window) == self.sampler_window {
            let sampler = match self.sampler_target {
                SamplerTarget::Factory => {
                    &self
                        .factory
                        .paint_editor
                        .colour_editor
                        .manipulator
                        .colour_display
                        .screen_sampler
                }
                SamplerTarget::Palette => {
                    &self
                        .palette
                        .mixture_maker
                        .mixed_colour_display
                        .screen_sampler
                }
            };
            return view_screen_sampler_overlay(sampler).map(AppMessage::Sampler);
        }
        if Some(window) == self.manager_window {
            return container(
                view_range_manager(&self.palette.range_manager, &self.palette_ui.manager_ui)
                    .map(AppMessage::ManagerWindow),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(8)
            .into();
        }
        let app_tab_btn = |label: &'static str, tab: AppTab| {
            let active = self.active_tab == tab;
            button(text(label).size(12))
                .padding(Padding::new(4.0).left(12.0).right(12.0))
                .style(move |theme: &iced::Theme, status| {
                    if active {
                        button::primary(theme, status)
                    } else {
                        button::secondary(theme, status)
                    }
                })
                .on_press(AppMessage::SelectTab(tab))
        };
        let top_tabs = container(
            row![
                app_tab_btn("Paint Factory", AppTab::Factory),
                app_tab_btn("Palette", AppTab::Palette),
            ]
            .spacing(6),
        )
        .padding(Padding::new(4.0).left(6.0).right(6.0));
        let page_content: Element<'_, AppMessage> = match self.active_tab {
            AppTab::Factory => {
                view_paint_factory(&self.factory, &self.ui_state).map(AppMessage::Factory)
            }
            AppTab::Palette => {
                view_palette(&self.palette, &self.palette_ui).map(AppMessage::Palette)
            }
        };
        let base = column![top_tabs, rule::horizontal(1), page_content]
            .width(Length::Fill)
            .height(Length::Fill);
        if let Some(mode) = self.file_dialog {
            let (title, action_label) = match mode {
                FileDialogMode::Load => ("Load Paint Collection", "Load"),
                FileDialogMode::SaveAs => ("Save Paint Collection As", "Save"),
                FileDialogMode::LoadRange => ("Load Paint Range", "Load"),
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
            base.into()
        }
    }
}
