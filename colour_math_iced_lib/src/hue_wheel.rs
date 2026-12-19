// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::ScalarAttributeType;
use colour_math::fixed_denominator_rational_numbers::FDRNum;
use colour_math_beigui::{HueWheel, Point};
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Event, Geometry};
use iced::widget::{button, column, container, radio, row, space, stack, text};
use iced::{Alignment, Color, Element, Length, Padding, Rectangle, Renderer, Theme, Vector};

use crate::ColourMathFrom;
use crate::drawer::IcedDrawer;

#[derive(Debug, Clone)]
pub enum HueWheelMessage {
    AttributeChanged(ScalarAttributeType),
    Recentre,
    Pan(Vector),
    ZoomIn,
    ZoomOut,
    HoverChanged(Option<(String, iced::Point)>),
    ShapeClicked(String),
    ShapeSecondaryClicked(String, iced::Point),
}

#[derive(Debug, Default, Clone)]
pub struct HueWheelUiState {
    pub tooltip: Option<(String, iced::Point)>,
}

#[derive(Debug, Default)]
pub struct HueWheelCanvasState {
    dragging_from: Option<iced::Point>,
    last_tooltip: Option<String>,
}

pub struct HueWheelView<'a> {
    pub wheel: &'a HueWheel,
    pub attributes: &'a [ScalarAttributeType],
    pub ui_state: &'a HueWheelUiState,
}

impl<'a> HueWheelView<'a> {
    pub fn new(
        wheel: &'a HueWheel,
        attributes: &'a [ScalarAttributeType],
        ui_state: &'a HueWheelUiState,
    ) -> Self {
        Self {
            wheel,
            attributes,
            ui_state,
        }
    }

    pub fn view(self, side: f32) -> Element<'a, HueWheelMessage> {
        let mut controls = row![].spacing(10).align_y(Alignment::Center);
        for &attr in self.attributes {
            let label = match attr {
                ScalarAttributeType::Value => "Value",
                ScalarAttributeType::Chroma => "Chroma",
                ScalarAttributeType::Warmth => "Warmth",
                ScalarAttributeType::Greyness => "Greyness",
            };
            controls = controls.push(
                radio(
                    label,
                    attr,
                    Some(self.wheel.scalar_attribute),
                    HueWheelMessage::AttributeChanged,
                )
                .size(13)
                .text_size(12),
            );
        }
        controls = controls.push(space().width(Length::Fill)).push(
            button(text("Recentre").size(12))
                .padding(Padding::new(2.0).left(8.0).right(8.0))
                .on_press(HueWheelMessage::Recentre),
        );

        let canvas_widget = Canvas::new(HueWheelProgram { wheel: self.wheel })
            .width(Length::Fixed(side))
            .height(Length::Fixed(side));

        let wheel_area: Element<'a, HueWheelMessage> =
            if let Some((ref tip, pos)) = self.ui_state.tooltip {
                let badge = container(text(tip.as_str()).size(11))
                    .padding(Padding::new(3.0).left(6.0).right(6.0))
                    .style(|theme: &Theme| {
                        let palette = theme.extended_palette();
                        container::Style {
                            background: Some(palette.background.strong.color.into()),
                            border: iced::Border {
                                color: Color::from_rgb8(0x66, 0x66, 0x66),
                                width: 1.0,
                                radius: 3.0.into(),
                            },
                            ..container::Style::default()
                        }
                    });

                let overlay = container(badge)
                    .width(Length::Fixed(side))
                    .height(Length::Fixed(side))
                    .padding(Padding {
                        top: (pos.y + 14.0).clamp(0.0, (side - 26.0).max(0.0)),
                        left: (pos.x + 12.0).clamp(0.0, (side - 140.0).max(0.0)),
                        right: 0.0,
                        bottom: 0.0,
                    });

                stack![canvas_widget, overlay].into()
            } else {
                canvas_widget.into()
            };

        column![controls, wheel_area].spacing(4).into()
    }
}

pub fn update_hue_wheel(
    wheel: &mut HueWheel,
    ui_state: &mut HueWheelUiState,
    message: &HueWheelMessage,
) {
    match message {
        HueWheelMessage::AttributeChanged(attr) => wheel.set_scalar_attribute(*attr),
        HueWheelMessage::Recentre => wheel.recentre(),
        HueWheelMessage::Pan(delta) => {
            let scale = 220.0;
            let scaled = Vector::new(delta.x / scale, delta.y / scale);
            wheel.move_pan_offset(Point::cm_from(scaled));
        }
        HueWheelMessage::ZoomIn => wheel.incr_zoom(),
        HueWheelMessage::ZoomOut => wheel.decr_zoom(),
        HueWheelMessage::HoverChanged(tip) => {
            ui_state.tooltip = tip.clone();
        }
        HueWheelMessage::ShapeClicked(_) | HueWheelMessage::ShapeSecondaryClicked(_, _) => {}
    }
}

struct HueWheelProgram<'a> {
    wheel: &'a HueWheel,
}

impl<'a> canvas::Program<HueWheelMessage> for HueWheelProgram<'a> {
    type State = HueWheelCanvasState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<HueWheelMessage>> {
        let Some(pos) = cursor.position_in(bounds) else {
            if state.last_tooltip.take().is_some() {
                return Some(canvas::Action::publish(HueWheelMessage::HoverChanged(None)));
            }
            return None;
        };

        let scale = bounds.width.min(bounds.height) / 2.15;
        let pan = Vector::new(
            f32::from(self.wheel.pan_offset.x) * scale,
            f32::from(self.wheel.pan_offset.y) * scale,
        );
        let pt = Point {
            x: FDRNum::from((pos.x - bounds.width / 2.0 - pan.x) / scale),
            y: FDRNum::from((pos.y - bounds.height / 2.0 - pan.y) / scale),
        };

        match event {
            Event::Mouse(mouse::Event::WheelScrolled { delta }) => {
                let y = match delta {
                    mouse::ScrollDelta::Lines { y, .. } => *y,
                    mouse::ScrollDelta::Pixels { y, .. } => *y,
                };
                if y > 0.0 {
                    Some(canvas::Action::publish(HueWheelMessage::ZoomIn))
                } else if y < 0.0 {
                    Some(canvas::Action::publish(HueWheelMessage::ZoomOut))
                } else {
                    None
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                if let Some(shape) = self.wheel.item_at_point(pt) {
                    Some(canvas::Action::publish(HueWheelMessage::ShapeClicked(
                        shape.id().to_string(),
                    )))
                } else {
                    state.dragging_from = Some(pos);
                    Some(canvas::Action::capture())
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                state.dragging_from = None;
                Some(canvas::Action::capture())
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) => {
                if let Some(prev) = state.dragging_from {
                    state.dragging_from = Some(pos);
                    Some(canvas::Action::publish(HueWheelMessage::Pan(pos - prev)))
                } else {
                    let tip = self.wheel.tooltip_for_point(pt);
                    if tip != state.last_tooltip {
                        state.last_tooltip = tip.clone();
                        Some(canvas::Action::publish(HueWheelMessage::HoverChanged(
                            tip.map(|t| (t, pos)),
                        )))
                    } else if tip.is_some() {
                        Some(canvas::Action::publish(HueWheelMessage::HoverChanged(
                            tip.map(|t| (t, pos)),
                        )))
                    } else {
                        None
                    }
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                let shape = self.wheel.item_at_point(pt)?;
                let screen_pos = cursor.position()?;
                Some(canvas::Action::publish(
                    HueWheelMessage::ShapeSecondaryClicked(shape.id().to_string(), screen_pos),
                ))
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let scale = bounds.width.min(bounds.height) / 2.15;
        let pan = Vector::new(
            f32::from(self.wheel.pan_offset.x) * scale,
            f32::from(self.wheel.pan_offset.y) * scale,
        );
        let drawer = IcedDrawer::new(&mut frame, Some(pan));
        self.wheel.draw(&drawer);
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.dragging_from.is_some() {
            mouse::Interaction::Grabbing
        } else if cursor.is_over(bounds) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }
}
