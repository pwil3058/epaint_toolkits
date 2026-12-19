// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::FDRNum;
use colour_math_beigui::{Point, ScreenSampler};
use iced::keyboard::{self, key::Named};
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Event, Geometry, Path, Stroke};
use iced::{Color, Element, Length, Rectangle, Renderer, Theme};

#[derive(Debug, Clone)]
pub enum ScreenSamplerMessage {
    DragUpdated(Point),
    Finished,
    Cancelled,
}

pub fn view_screen_sampler_overlay<'a>(
    sampler: &'a ScreenSampler,
) -> Element<'a, ScreenSamplerMessage> {
    Canvas::new(ScreenSamplerProgram { sampler })
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

struct ScreenSamplerProgram<'a> {
    sampler: &'a ScreenSampler,
}

impl<'a> canvas::Program<ScreenSamplerMessage> for ScreenSamplerProgram<'a> {
    type State = bool; // true while left button is dragging

    fn update(
        &self,
        is_dragging: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<ScreenSamplerMessage>> {
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Named(Named::Escape),
                ..
            })
            | Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                *is_dragging = false;
                Some(canvas::Action::publish(ScreenSamplerMessage::Cancelled))
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                let pos = cursor.position_in(bounds)?;
                *is_dragging = true;
                let pt = Point::from([FDRNum::from(pos.x as f64), FDRNum::from(pos.y as f64)]);
                Some(canvas::Action::publish(ScreenSamplerMessage::DragUpdated(
                    pt,
                )))
            }
            Event::Mouse(mouse::Event::CursorMoved { .. }) if *is_dragging => {
                let pos = cursor.position_in(bounds)?;
                let pt = Point::from([FDRNum::from(pos.x as f64), FDRNum::from(pos.y as f64)]);
                Some(canvas::Action::publish(ScreenSamplerMessage::DragUpdated(
                    pt,
                )))
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if *is_dragging => {
                *is_dragging = false;
                Some(canvas::Action::publish(ScreenSamplerMessage::Finished))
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
        // Subtle tint so the user sees selection mode is active
        frame.fill_rectangle(
            iced::Point::ORIGIN,
            bounds.size(),
            Color::from_rgba(0.0, 0.0, 0.0, 0.05),
        );

        if let (Some(p0), Some(p1)) = (self.sampler.drag_start, self.sampler.drag_current) {
            let x0 = f64::from(p0.x) as f32;
            let y0 = f64::from(p0.y) as f32;
            let x1 = f64::from(p1.x) as f32;
            let y1 = f64::from(p1.y) as f32;

            let top_left = iced::Point::new(x0.min(x1), y0.min(y1));
            let size = iced::Size::new((x1 - x0).abs(), (y1 - y0).abs());
            if size.width > 0.0 && size.height > 0.0 {
                let rect = Path::rectangle(top_left, size);
                frame.stroke(
                    &rect,
                    Stroke::default()
                        .with_color(Color::from_rgb(1.0, 0.0, 0.0))
                        .with_width(2.0),
                );
            }
        }

        vec![frame.into_geometry()]
    }

    fn mouse_interaction(
        &self,
        _state: &Self::State,
        _bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        mouse::Interaction::Crosshair
    }
}
