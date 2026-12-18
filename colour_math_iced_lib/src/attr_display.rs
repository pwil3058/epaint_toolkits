// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::{ColourAttributeDisplay, ColourAttributesDisplay, DrawAll};
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Geometry};
use iced::widget::column;
use iced::{Element, Length, Rectangle, Renderer, Theme};

use crate::drawer::IcedDrawer;

pub fn view_colour_attributes<'a, Message: 'a>(
    cads: &'a ColourAttributesDisplay,
) -> Element<'a, Message> {
    let width = f32::from(cads.width());
    let height = f32::from(cads.individual_display_size.height).min(24.0);

    let mut col = column![].spacing(2);
    for cad in cads.iter() {
        let bar = Canvas::new(AttributeBarProgram { cad })
            .width(Length::Fixed(width))
            .height(Length::Fixed(height));
        col = col.push(bar);
    }
    col.into()
}

struct AttributeBarProgram<'a> {
    cad: &'a ColourAttributeDisplay,
}

impl<'a, Message> canvas::Program<Message> for AttributeBarProgram<'a> {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let drawer = IcedDrawer::new(&mut frame, None);
        self.cad.draw_all(&drawer);
        vec![frame.into_geometry()]
    }
}
