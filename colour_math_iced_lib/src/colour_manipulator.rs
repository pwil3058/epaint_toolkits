// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::{ColourManipulator, DeltaSize};
use iced::alignment::Horizontal;
use iced::keyboard;
use iced::widget::{button, column, container, row, space, text};
use iced::{Alignment, Element, Length, Padding};

use crate::ColourMathInto;

#[derive(Debug, Clone)]
pub enum ManipulatorMessage {
    IncrValue,
    DecrValue,
    IncrChroma,
    DecrChroma,
    RotateAntiClockwise,
    RotateClockwise,
    ModifiersChanged(keyboard::Modifiers),
}

pub fn view_colour_manipulator<'a>(
    manip: &'a ColourManipulator,
) -> Element<'a, ManipulatorMessage> {
    let total_width = f32::from(manip.width());
    let spacing = f32::from(manip.spacing).max(6.0);
    let side_w = 46.0;
    let swatch_w = (total_width - side_w * 2.0 - spacing * 2.0).max(160.0);
    let swatch_h = f32::from(manip.colour_display.size.height).min(150.0);
    let swatch_bg: iced::Color = manip.colour_display.colour.cm_into();

    let side_btn = |label: &'a str, msg: ManipulatorMessage| {
        button(
            text(label)
                .size(13)
                .width(Length::Fill)
                .align_x(Horizontal::Center),
        )
        .width(Length::Fixed(side_w))
        .padding(Padding::new(4.0).left(2.0).right(2.0))
        .on_press(msg)
    };

    let left_col = column![
        side_btn("V +", ManipulatorMessage::IncrValue),
        side_btn("V -", ManipulatorMessage::DecrValue),
        space().height(8),
        side_btn("H ⟲", ManipulatorMessage::RotateAntiClockwise),
    ]
    .spacing(4)
    .align_x(Alignment::Center);

    let swatch = container(space())
        .width(Length::Fixed(swatch_w))
        .height(Length::Fixed(swatch_h))
        .style(move |_theme| container::Style {
            background: Some(swatch_bg.into()),
            border: iced::Border {
                color: iced::Color::from_rgb8(0x44, 0x44, 0x44),
                width: 1.0,
                radius: 4.0.into(),
            },
            ..container::Style::default()
        });

    let right_col = column![
        side_btn("C +", ManipulatorMessage::IncrChroma),
        side_btn("C -", ManipulatorMessage::DecrChroma),
        space().height(8),
        side_btn("H ⟳", ManipulatorMessage::RotateClockwise),
    ]
    .spacing(4)
    .align_x(Alignment::Center);

    row![left_col, swatch, right_col]
        .width(Length::Fixed(total_width))
        .spacing(spacing)
        .align_y(Alignment::Center)
        .into()
}

pub fn update_colour_manipulator(manip: &mut ColourManipulator, msg: &ManipulatorMessage) -> bool {
    match msg {
        ManipulatorMessage::IncrValue => manip.incr_value(),
        ManipulatorMessage::DecrValue => manip.decr_value(),
        ManipulatorMessage::IncrChroma => manip.incr_chroma(),
        ManipulatorMessage::DecrChroma => manip.decr_chroma(),
        ManipulatorMessage::RotateAntiClockwise => manip.rotate_anti_clockwise(),
        ManipulatorMessage::RotateClockwise => manip.rotate_clockwise(),
        ManipulatorMessage::ModifiersChanged(mods) => {
            let delta = if mods.control() {
                DeltaSize::Large
            } else if mods.shift() {
                DeltaSize::Small
            } else {
                DeltaSize::Normal
            };
            manip.set_delta_size(delta);
            false
        }
    }
}
