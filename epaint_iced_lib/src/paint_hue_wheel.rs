// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_iced_lib::{HueWheelMessage, HueWheelUiState, HueWheelView, update_hue_wheel};
use epaint_beigui::{PaintHueWheel, PaintWheelAction};
use iced::widget::{button, column, container, stack, text};
use iced::{Element, Length, Padding, Point};

#[derive(Debug, Clone)]
pub enum PaintHueWheelMessage {
    Wheel(HueWheelMessage),
    MenuEdit(String),
    MenuRemove(String),
    DismissMenu,
}

#[derive(Debug, Default, Clone)]
pub struct PaintHueWheelPopup {
    pub target_key: Option<String>,
    pub position: Point,
    pub wheel_ui: HueWheelUiState,
}

pub fn view_paint_hue_wheel<'a>(
    paint_wheel: &'a PaintHueWheel,
    popup: &'a PaintHueWheelPopup,
    side: f32,
) -> Element<'a, PaintHueWheelMessage> {
    let base = HueWheelView::new(
        &paint_wheel.wheel,
        &paint_wheel.wheel.scalar_attributes,
        &popup.wheel_ui,
    )
    .view(side)
    .map(PaintHueWheelMessage::Wheel);

    if let Some(ref key) = popup.target_key {
        let menu = container(
            column![
                text(key.as_str()).size(12),
                button(text("Edit").size(12))
                    .width(Length::Fixed(90.0))
                    .padding([3, 8])
                    .on_press(PaintHueWheelMessage::MenuEdit(key.clone())),
                button(text("Remove").size(12))
                    .width(Length::Fixed(90.0))
                    .padding([3, 8])
                    .on_press(PaintHueWheelMessage::MenuRemove(key.clone())),
            ]
            .spacing(3),
        )
        .padding(6)
        .style(|theme: &iced::Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(palette.background.strong.color.into()),
                border: iced::Border {
                    color: palette.background.strong.text,
                    width: 1.0,
                    radius: 4.0.into(),
                },
                ..container::Style::default()
            }
        });

        let positioned = container(menu)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: popup.position.y.max(0.0),
                left: popup.position.x.max(0.0),
                right: 0.0,
                bottom: 0.0,
            });

        stack![base, positioned].into()
    } else {
        base
    }
}

pub fn update_paint_hue_wheel(
    paint_wheel: &mut PaintHueWheel,
    popup: &mut PaintHueWheelPopup,
    msg: &PaintHueWheelMessage,
) -> PaintWheelAction {
    match msg {
        PaintHueWheelMessage::Wheel(wheel_msg) => {
            update_hue_wheel(&mut paint_wheel.wheel, &mut popup.wheel_ui, wheel_msg);
            match wheel_msg {
                HueWheelMessage::ShapeClicked(key) => {
                    popup.target_key = None;
                    paint_wheel.selected_key = Some(key.clone());
                    PaintWheelAction::Selected(key.clone())
                }
                HueWheelMessage::ShapeSecondaryClicked(key, pos) => {
                    paint_wheel.selected_key = Some(key.clone());
                    popup.target_key = Some(key.clone());
                    popup.position = *pos;
                    PaintWheelAction::Selected(key.clone())
                }
                _ => PaintWheelAction::None,
            }
        }
        PaintHueWheelMessage::MenuEdit(key) => {
            let k = key.clone();
            popup.target_key = None;
            PaintWheelAction::EditRequested(k)
        }
        PaintHueWheelMessage::MenuRemove(key) => {
            let k = key.clone();
            popup.target_key = None;
            PaintWheelAction::RemoveRequested(k)
        }
        PaintHueWheelMessage::DismissMenu => {
            popup.target_key = None;
            PaintWheelAction::None
        }
    }
}
