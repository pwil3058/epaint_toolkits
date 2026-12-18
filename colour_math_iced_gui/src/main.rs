// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{HCV, HueConstants, RGB, RGBConstants, ScalarAttributeType};
use colour_math_beigui::{ColourAttributeType, ColourEditor, ColouredShape, HueWheel, Shape};
use colour_math_iced_lib::{
    ColourEditorMessage, HueWheelMessage, HueWheelView, ManipulatorMessage, update_colour_editor,
    update_hue_wheel, view_colour_editor,
};
use iced::keyboard;
use iced::widget::{column, container, row, rule, text};
use iced::{Element, Length, Size, Subscription, Theme, window};
pub fn main() -> iced::Result {
    iced::application(GuiRunner::boot, GuiRunner::update, GuiRunner::view)
        .title("ColourMath Iced Demo")
        .theme(GuiRunner::theme)
        .subscription(GuiRunner::subscription)
        .window(window::Settings {
            size: Size::new(860.0, 520.0),
            ..window::Settings::default()
        })
        .run()
}

#[derive(Debug, Clone)]
enum Message {
    Editor(ColourEditorMessage),
    Wheel(HueWheelMessage),
}

struct GuiRunner {
    colour_editor: ColourEditor,
    standalone_wheel: HueWheel,
    wheel_attributes: Vec<ScalarAttributeType>,
    status: String,
}

impl GuiRunner {
    fn boot() -> Self {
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

        Self {
            colour_editor,
            standalone_wheel: wheel,
            wheel_attributes: vec![
                ScalarAttributeType::Value,
                ScalarAttributeType::Chroma,
                ScalarAttributeType::Warmth,
            ],
            status: String::from("Shift = fine step, Ctrl = large step"),
        }
    }

    fn subscription(&self) -> Subscription<Message> {
        keyboard::listen().filter_map(|event| match event {
            keyboard::Event::ModifiersChanged(mods) => Some(Message::Editor(
                ColourEditorMessage::Manipulator(ManipulatorMessage::ModifiersChanged(mods)),
            )),
            _ => None,
        })
    }

    fn update(&mut self, message: Message) {
        match message {
            Message::Editor(ed_msg) => {
                if update_colour_editor(&mut self.colour_editor, &ed_msg) {
                    let rgb = self.colour_editor.colour;
                    self.status = format!("RGB: #{:02X}{:02X}{:02X}", rgb.0[0], rgb.0[1], rgb.0[2]);
                }
            }
            Message::Wheel(w_msg) => {
                update_hue_wheel(&mut self.standalone_wheel, &w_msg);
                if let HueWheelMessage::ShapeClicked(id) = w_msg {
                    self.status = format!("Clicked wheel item: {id}");
                }
            }
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let left_col = column![
            view_colour_editor(&self.colour_editor).map(Message::Editor),
            text(&self.status).size(12),
        ]
        .spacing(8);

        let right_col = column![
            text("Reference Hue Wheel").size(16),
            rule::horizontal(1),
            HueWheelView::new(&self.standalone_wheel, &self.wheel_attributes)
                .view(360.0)
                .map(Message::Wheel),
        ]
        .spacing(8);

        container(
            row![left_col, rule::vertical(1), right_col]
                .spacing(16)
                .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .padding(12)
        .into()
    }

    fn theme(&self) -> Theme {
        Theme::Dark
    }
}
