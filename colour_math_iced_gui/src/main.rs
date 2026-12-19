// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{HCV, HueConstants, RGB, RGBConstants, ScalarAttributeType};
use colour_math_beigui::{
    ColourAttributeType, ColourEditor, ColouredShape, HueWheel, Image, ScreenSampler, Shape,
};
use colour_math_iced_lib::{
    ColourEditorMessage, ColourEditorUiState, HueWheelMessage, HueWheelUiState, HueWheelView,
    ManipulatorMessage, RGBHexMessage, ScreenSamplerMessage, update_colour_editor,
    update_hue_wheel, view_colour_editor, view_screen_sampler_overlay,
};
use iced::keyboard;
use iced::widget::{column, container, row, rule, text};
use iced::{Color, Element, Length, Size, Subscription, Task, Theme, theme, window};

pub fn main() -> iced::Result {
    iced::daemon(GuiRunner::boot, GuiRunner::update, GuiRunner::view)
        .title(GuiRunner::title)
        .theme(GuiRunner::theme)
        .style(GuiRunner::style)
        .subscription(GuiRunner::subscription)
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    MainWindowOpened(window::Id),
    SamplerWindowOpened(window::Id),
    WindowClosed(window::Id),
    ScaleFactorFetched(f32),
    SampleCaptured(Result<Option<Image>, String>),
    Editor(ColourEditorMessage),
    Wheel(HueWheelMessage),
    Sampler(ScreenSamplerMessage),
}

struct GuiRunner {
    main_window: Option<window::Id>,
    sampler_window: Option<window::Id>,
    scale_factor: f64,
    colour_editor: ColourEditor,
    editor_ui: ColourEditorUiState,
    standalone_wheel: HueWheel,
    wheel_ui: HueWheelUiState,
    wheel_attributes: Vec<ScalarAttributeType>,
    status: String,
}

impl GuiRunner {
    fn boot() -> (Self, Task<Message>) {
        let attribute_types = [
            ColourAttributeType::Hue,
            ColourAttributeType::Value,
            ColourAttributeType::Chroma,
            ColourAttributeType::Warmth,
        ];

        let colour_editor = ColourEditor::builder()
            .attribute_types(&attribute_types)
            .initial_colour(&RGB::<u8>::DARK_GREY)
            .build();

        let mut editor_ui = ColourEditorUiState::default();
        editor_ui.hex.sync_from_entry(&colour_editor.rgb_hex_entry);

        let mut wheel = HueWheel::new();
        for (colour, name, tooltip, shape) in [
            (&HCV::RED, "hcv_red", "Primary: Red", Shape::Circle),
            (&HCV::GREEN, "hcv_green", "Primary: Green", Shape::Circle),
            (&HCV::BLUE, "hcv_blue", "Primary: Blue", Shape::Circle),
            (&HCV::CYAN, "hcv_cyan", "Secondary: Cyan", Shape::Square),
            (
                &HCV::MAGENTA,
                "hcv_magenta",
                "Secondary: Magenta",
                Shape::Square,
            ),
            (
                &HCV::YELLOW,
                "hcv_yellow",
                "Secondary: Yellow",
                Shape::Square,
            ),
            (&HCV::WHITE, "hcv_white", "The lightest grey", Shape::Circle),
            (&HCV::BLACK, "hcv_black", "The darkest grey", Shape::Circle),
        ] {
            wheel.add_item(ColouredShape::new(colour, name, tooltip, shape));
        }

        let (main_id, open_main) = window::open(window::Settings {
            size: Size::new(860.0, 520.0),
            ..window::Settings::default()
        });

        let app = Self {
            main_window: Some(main_id),
            sampler_window: None,
            scale_factor: 1.0,
            colour_editor,
            editor_ui,
            standalone_wheel: wheel,
            wheel_ui: HueWheelUiState::default(),
            wheel_attributes: vec![
                ScalarAttributeType::Value,
                ScalarAttributeType::Chroma,
                ScalarAttributeType::Warmth,
            ],
            status: String::from("Shift = large step, Ctrl = small step"),
        };

        let get_scale = window::scale_factor(main_id).map(Message::ScaleFactorFetched);
        (
            app,
            Task::batch([open_main.map(Message::MainWindowOpened), get_scale]),
        )
    }

    fn title(&self, window: window::Id) -> String {
        if Some(window) == self.sampler_window {
            String::from("Select Screen Sample")
        } else {
            String::from("ColourMath Iced Demo")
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
    fn subscription(&self) -> Subscription<Message> {
        let keys = keyboard::listen().filter_map(|event| match event {
            keyboard::Event::ModifiersChanged(mods) => Some(Message::Editor(
                ColourEditorMessage::Manipulator(ManipulatorMessage::ModifiersChanged(mods)),
            )),
            keyboard::Event::KeyPressed { key, modifiers, .. } => Some(Message::Editor(
                ColourEditorMessage::Hex(RGBHexMessage::KeyPressed(key, modifiers)),
            )),
            _ => None,
        });

        let closes = window::close_events().map(Message::WindowClosed);

        Subscription::batch([keys, closes])
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::MainWindowOpened(id) => {
                self.main_window = Some(id);
                window::scale_factor(id).map(Message::ScaleFactorFetched)
            }
            Message::SamplerWindowOpened(id) => {
                self.sampler_window = Some(id);
                Task::none()
            }
            Message::ScaleFactorFetched(sf) => {
                self.scale_factor = f64::from(sf);
                Task::none()
            }
            Message::WindowClosed(id) => {
                if Some(id) == self.main_window {
                    return iced::exit();
                }
                if Some(id) == self.sampler_window {
                    self.sampler_window = None;
                    let sampler = &mut self.colour_editor.manipulator.colour_display.screen_sampler;
                    if let Some((p0, p1, sf)) = sampler.pending_capture.take() {
                        return Task::perform(
                            async move { ScreenSampler::capture_between_points(p0, p1, sf) },
                            Message::SampleCaptured,
                        );
                    }
                }
                Task::none()
            }
            Message::SampleCaptured(result) => {
                match result {
                    Ok(Some(img)) => {
                        self.colour_editor
                            .manipulator
                            .colour_display
                            .screen_sampler
                            .clipboard = Some(img);
                        self.status =
                            String::from("Sample captured! Right-click colour block to Paste.");
                    }
                    Ok(None) => {}
                    Err(err) => {
                        self.status = format!("Capture error: {err}");
                    }
                }
                Task::none()
            }
            Message::Editor(ed_msg) => {
                let is_take_sample = matches!(ed_msg, ColourEditorMessage::TakeSample);
                if update_colour_editor(&mut self.colour_editor, &mut self.editor_ui, &ed_msg) {
                    let rgb = self.colour_editor.colour;
                    self.status = format!("RGB: #{:02X}{:02X}{:02X}", rgb.0[0], rgb.0[1], rgb.0[2]);
                }
                if is_take_sample && self.sampler_window.is_none() {
                    let (id, open_task) = window::open(window::Settings {
                        decorations: false,
                        transparent: true,
                        fullscreen: true,
                        level: window::Level::AlwaysOnTop,
                        ..window::Settings::default()
                    });
                    self.sampler_window = Some(id);
                    return open_task.map(Message::SamplerWindowOpened);
                }
                Task::none()
            }
            Message::Wheel(w_msg) => {
                update_hue_wheel(&mut self.standalone_wheel, &mut self.wheel_ui, &w_msg);
                if let HueWheelMessage::ShapeClicked(id) = w_msg {
                    self.status = format!("Clicked wheel item: {id}");
                }
                Task::none()
            }
            Message::Sampler(s_msg) => {
                let sampler = &mut self.colour_editor.manipulator.colour_display.screen_sampler;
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
                        sampler.finish_selection(self.scale_factor);
                        if let Some(id) = self.sampler_window {
                            window::close(id)
                        } else {
                            Task::none()
                        }
                    }
                }
            }
        }
    }

    fn view(&self, window: window::Id) -> Element<'_, Message> {
        if Some(window) == self.sampler_window {
            return view_screen_sampler_overlay(
                &self.colour_editor.manipulator.colour_display.screen_sampler,
            )
            .map(Message::Sampler);
        }

        let left_col = column![
            view_colour_editor(&self.colour_editor, &self.editor_ui).map(Message::Editor),
            text(&self.status).size(12),
        ]
        .spacing(8);

        let right_col = column![
            text("Reference Hue Wheel").size(16),
            rule::horizontal(1),
            HueWheelView::new(
                &self.standalone_wheel,
                &self.wheel_attributes,
                &self.wheel_ui
            )
            .view(360.0)
            .map(Message::Wheel),
        ]
        .spacing(8);

        let content = row![left_col, rule::vertical(1), right_col]
            .spacing(16)
            .height(Length::Fill);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(12)
            .into()
    }
}
