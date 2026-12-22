// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cell::RefCell;

use colour_math::fixed_denominator_rational_numbers::{FDRNum, FromProp, Prop, UFDRNum};
use colour_math::{Colour, HCV, IntoRGB};
use colour_math_beigui::{
    Canvas, DrawIsosceles, DrawLines, DrawPolygon, DrawShapes, DrawText, PaintLinearGradient,
    Point, Size, TextPosn,
};
use iced::alignment::{Horizontal, Vertical};
use iced::widget::canvas::{self, Frame, Path, Stroke, Text};
use iced::{Color, Pixels, Vector};

use crate::{ColourMathFrom, ColourMathInto, FromColourMath, IntoColourMath};

impl FromColourMath<Point> for iced::Point {
    fn from_cm(point: Point) -> Self {
        iced::Point {
            x: f32::from(point.x),
            y: f32::from(point.y),
        }
    }
}

impl ColourMathFrom<iced::Point> for Point {
    fn cm_from(pos: iced::Point) -> Self {
        Point {
            x: FDRNum::from(pos.x),
            y: FDRNum::from(pos.y),
        }
    }
}

impl ColourMathFrom<Vector> for Point {
    fn cm_from(vec: Vector) -> Self {
        Point {
            x: FDRNum::from(vec.x),
            y: FDRNum::from(vec.y),
        }
    }
}

impl FromColourMath<Size> for iced::Size {
    fn from_cm(size: Size) -> Self {
        iced::Size {
            width: f32::from(size.width),
            height: f32::from(size.height),
        }
    }
}

impl FromColourMath<Point> for Vector {
    fn from_cm(point: Point) -> Self {
        Vector {
            x: f32::from(point.x),
            y: f32::from(point.y),
        }
    }
}

impl ColourMathFrom<iced::Size> for Size {
    fn cm_from(size: iced::Size) -> Self {
        Self {
            width: UFDRNum::from(size.width.abs()),
            height: UFDRNum::from(size.height.abs()),
        }
    }
}

impl FromColourMath<TextPosn> for (Point, Horizontal, Vertical) {
    fn from_cm(text_posn: TextPosn) -> Self {
        match text_posn {
            TextPosn::Centre(p) => (p, Horizontal::Center, Vertical::Center),
            TextPosn::TopLeftCorner(p) => (p, Horizontal::Left, Vertical::Top),
            TextPosn::TopRightCorner(p) => (p, Horizontal::Right, Vertical::Top),
            TextPosn::BottomLeftCorner(p) => (p, Horizontal::Left, Vertical::Bottom),
            TextPosn::BottomRightCorner(p) => (p, Horizontal::Right, Vertical::Bottom),
        }
    }
}

struct DrawState<'a> {
    frame: &'a mut Frame,
    fill_colour: Color,
    line_colour: Color,
    text_colour: Color,
    line_width: f32,
}

pub struct IcedDrawer<'a> {
    state: RefCell<DrawState<'a>>,
    size: Size,
    scale: f32,
    offset_centre: Option<iced::Point>,
}

impl<'a> IcedDrawer<'a> {
    pub fn new(frame: &'a mut Frame, offset: Option<Vector>) -> Self {
        let frame_size = frame.size();
        let size = Size::cm_from(frame_size);
        let scale = if size.height > size.width {
            f32::from(size.width) / 2.15
        } else {
            f32::from(size.height) / 2.15
        };
        let centre = iced::Point::new(frame_size.width / 2.0, frame_size.height / 2.0);
        let offset_centre = offset.map(|off| centre + off);

        Self {
            state: RefCell::new(DrawState {
                frame,
                fill_colour: Color::BLACK,
                line_colour: Color::BLACK,
                text_colour: Color::WHITE,
                line_width: 1.0,
            }),
            size,
            scale,
            offset_centre,
        }
    }

    /// Transform a `Point` in the virtual canvas to a screen position.
    pub fn transform_point(&self, point: Point) -> iced::Point {
        if let Some(offset_centre) = self.offset_centre {
            offset_centre + Vector::from_cm(point) * self.scale
        } else {
            iced::Point::ORIGIN + Vector::from_cm(point)
        }
    }

    /// Transform a screen position into a `Point` in the virtual canvas.
    pub fn transform_pos(&self, pos: iced::Point) -> Point {
        if let Some(offset_centre) = self.offset_centre {
            ((pos - offset_centre) * (1.0 / self.scale)).into_cm()
        } else {
            (pos - iced::Point::ORIGIN).into_cm()
        }
    }

    /// Transform a list of `Point`s in the virtual canvas to a list of screen positions.
    pub fn transform_points(&self, points: &[Point]) -> Vec<iced::Point> {
        points.iter().map(|p| self.transform_point(*p)).collect()
    }
}

impl<'a> Canvas for IcedDrawer<'a> {
    fn size(&self) -> Size {
        self.size
    }

    fn set_background_colour(&self, colour: &impl Colour) {
        let bg: Color = colour.into_rgb::<u8>().cm_into();
        let mut st = self.state.borrow_mut();
        let size = st.frame.size();
        st.frame.fill_rectangle(iced::Point::ORIGIN, size, bg);
    }
}

impl<'a> DrawLines for IcedDrawer<'a> {
    fn set_line_colour(&self, colour: &impl Colour) {
        self.state.borrow_mut().line_colour = colour.into_rgb::<u8>().cm_into();
    }

    fn set_line_width(&self, width: UFDRNum) {
        self.state.borrow_mut().line_width = f32::from(width) * self.scale;
    }

    fn draw_line(&self, line: &[Point]) {
        if line.len() > 1 {
            let points = self.transform_points(line);
            let path = Path::new(|b| {
                b.move_to(points[0]);
                for &pt in &points[1..] {
                    b.line_to(pt);
                }
            });
            let mut st = self.state.borrow_mut();
            let stroke = Stroke::default()
                .with_color(st.line_colour)
                .with_width(st.line_width);
            st.frame.stroke(&path, stroke);
        }
    }
}

impl<'a> DrawPolygon for IcedDrawer<'a> {
    fn set_fill_colour(&self, colour: &impl Colour) {
        self.state.borrow_mut().fill_colour = colour.into_rgb::<u8>().cm_into();
    }

    fn draw_polygon(&self, polygon: &[Point], fill: bool) {
        if polygon.len() > 1 {
            let points = self.transform_points(polygon);
            let path = Path::new(|b| {
                b.move_to(points[0]);
                for &pt in &points[1..] {
                    b.line_to(pt);
                }
                b.close();
            });
            let mut st = self.state.borrow_mut();
            if fill {
                let color = st.fill_colour;
                st.frame.fill(&path, color);
            } else {
                let stroke = Stroke::default()
                    .with_color(st.line_colour)
                    .with_width(st.line_width);
                st.frame.stroke(&path, stroke);
            }
        }
    }
}

impl<'a> DrawText for IcedDrawer<'a> {
    fn set_text_colour(&self, colour: &impl Colour) {
        self.state.borrow_mut().text_colour = colour.into_rgb::<u8>().cm_into();
    }

    fn draw_text(&self, text: &str, posn: TextPosn, font_size: UFDRNum) {
        if text.is_empty() {
            return;
        }
        let (point, align_x, align_y) = posn.cm_into();
        let pos = self.transform_point(point);
        let mut st = self.state.borrow_mut();
        let color = st.text_colour;
        st.frame.fill_text(Text {
            content: text.to_string(),
            position: pos,
            color,
            size: Pixels(f32::from(font_size)),
            align_x: align_x.into(),
            align_y,
            ..Text::default()
        });
    }
}

impl<'a> PaintLinearGradient for IcedDrawer<'a> {
    fn paint_linear_gradient(&self, posn: Point, size: Size, colour_stops: &[(HCV, Prop)]) {
        if colour_stops.len() < 2 {
            return;
        }
        let mut sorted_stops: Vec<(HCV, Prop)> = colour_stops.to_vec();
        sorted_stops.sort_by_key(|(_, prop)| *prop);

        let top_left = self.transform_point(posn);
        let rect_size: iced::Size = size.cm_into();
        if rect_size.width <= 0.0 || rect_size.height <= 0.0 {
            return;
        }

        let mut st = self.state.borrow_mut();
        for window in sorted_stops.windows(2) {
            let (c1, p1) = window[0];
            let (c2, p2) = window[1];
            let x1 = top_left.x + rect_size.width * f64::from_prop(p1) as f32;
            let x2 = top_left.x + rect_size.width * f64::from_prop(p2) as f32;
            let seg_width = x2 - x1;
            if seg_width <= 0.0 {
                continue;
            }

            let col1: Color = c1.into_rgb::<u8>().cm_into();
            let col2: Color = c2.into_rgb::<u8>().cm_into();

            let grad = canvas::gradient::Linear::new(
                iced::Point::new(x1, top_left.y),
                iced::Point::new(x2, top_left.y),
            )
            .add_stop(0.0, col1)
            .add_stop(1.0, col2);

            st.frame.fill_rectangle(
                iced::Point::new(x1, top_left.y),
                iced::Size::new(seg_width, rect_size.height),
                grad,
            );
        }
    }
}

impl<'a> DrawIsosceles for IcedDrawer<'a> {}

impl<'a> DrawShapes for IcedDrawer<'a> {
    fn draw_circle(&self, centre: Point, radius: UFDRNum, fill: bool) {
        let screen_center = self.transform_point(centre);
        let screen_radius = f32::from(radius) * self.scale;
        let path = Path::circle(screen_center, screen_radius);
        let mut st = self.state.borrow_mut();
        if fill {
            let color = st.fill_colour;
            st.frame.fill(&path, color);
        } else {
            let stroke = Stroke::default()
                .with_color(st.line_colour)
                .with_width(st.line_width);
            st.frame.stroke(&path, stroke);
        }
    }
}
