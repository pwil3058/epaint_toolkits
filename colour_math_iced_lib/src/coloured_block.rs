// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cell::RefCell;

use colour_math::Colour;
use colour_math::fixed_denominator_rational_numbers::{FDRNum, UFDRNum};
use colour_math_beigui::{
    Canvas, ColouredBlock, DrawLines, DrawPolygon, Image, InsertImage, Point, Size,
};
use iced::mouse;
use iced::widget::canvas::{self, Action, Frame, Path, Program, Stroke};
use iced::widget::{button, column, container, stack, text};
use iced::{Color, Element, Length, Padding, Rectangle};

use crate::{ColourMathFrom, ColourMathInto, FromColourMath};

#[derive(Debug, Clone)]
pub enum ColouredBlockMessage {
    SecondaryClicked(Point),
    PasteSample,
    DeleteSample,
    DismissMenu,
}

#[derive(Debug, Default, Clone)]
pub struct ColouredBlockUiState {
    pub menu_pos: Option<Point>,
    pub cached_clipboard: Option<Image>,
}

struct BlockDrawState<'a> {
    frame: &'a mut Frame,
    fill_colour: Color,
    line_colour: Color,
    line_width: f32,
}

struct IcedBlock<'a> {
    state: RefCell<BlockDrawState<'a>>,
    size: Size,
}

impl<'a> IcedBlock<'a> {
    fn new(frame: &'a mut Frame) -> Self {
        let size = Size::cm_from(frame.size());
        Self {
            state: RefCell::new(BlockDrawState {
                frame,
                fill_colour: Color::BLACK,
                line_colour: Color::BLACK,
                line_width: 1.0,
            }),
            size,
        }
    }

    fn transform_point(&self, point: Point) -> iced::Point {
        iced::Point::from_cm(point)
    }

    fn transform_points(&self, points: &[Point]) -> Vec<iced::Point> {
        points.iter().map(|p| self.transform_point(*p)).collect()
    }
}

impl<'a> Canvas for IcedBlock<'a> {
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

impl<'a> DrawLines for IcedBlock<'a> {
    fn set_line_colour(&self, colour: &impl Colour) {
        self.state.borrow_mut().line_colour = colour.into_rgb::<u8>().cm_into();
    }

    fn set_line_width(&self, width: UFDRNum) {
        self.state.borrow_mut().line_width = f32::from(width);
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

impl<'a> DrawPolygon for IcedBlock<'a> {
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

impl<'a> InsertImage for IcedBlock<'a> {
    fn insert_image(&self, at_point: Point, image: &Image) {
        let rgba = if image.has_alpha {
            image.bytes.clone()
        } else {
            let mut buf = Vec::with_capacity(image.width * image.height() * 4);
            for rgb in image.bytes.chunks_exact(3) {
                buf.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
            buf
        };
        let handle = canvas::Image::new(iced::widget::image::Handle::from_rgba(
            image.width as u32,
            image.height() as u32,
            rgba,
        ));
        let top_left = iced::Point::from_cm(at_point);
        let rect = Rectangle::new(
            top_left,
            iced::Size::new(image.width as f32, image.height() as f32),
        );
        self.state.borrow_mut().frame.draw_image(rect, handle);
    }
}

struct BlockProgram<'a> {
    block: &'a ColouredBlock,
}

impl<'a> Program<ColouredBlockMessage> for BlockProgram<'a> {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: &canvas::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<ColouredBlockMessage>> {
        if let canvas::Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) = event
            && let Some(pos) = cursor.position_in(bounds)
        {
            let pt = Point::from([FDRNum::from(pos.x as f64), FDRNum::from(pos.y as f64)]);
            return Some(Action::publish(ColouredBlockMessage::SecondaryClicked(pt)).and_capture());
        }
        None
    }

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &iced::Renderer,
        _theme: &iced::Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let iced_block = IcedBlock::new(&mut frame);
        self.block.draw(&iced_block);
        vec![frame.into_geometry()]
    }
}

pub fn view_coloured_block<'a>(
    block: &'a ColouredBlock,
    ui_state: &'a ColouredBlockUiState,
) -> Element<'a, ColouredBlockMessage> {
    let width = f32::from(block.size.width);
    let height = f32::from(block.size.height);

    let base: Element<'a, ColouredBlockMessage> = iced::widget::canvas(BlockProgram { block })
        .width(Length::Fixed(width))
        .height(Length::Fixed(height))
        .into();

    if let Some(pos) = ui_state.menu_pos {
        let has_clip = block.screen_sampler.clipboard.is_some();
        let has_samples = block.has_samples();

        let mut items = column![].spacing(3);
        if has_clip {
            items = items.push(
                button(text("Paste Sample").size(12))
                    .width(Length::Fixed(120.0))
                    .padding([3, 8])
                    .on_press(ColouredBlockMessage::PasteSample),
            );
        }
        if has_samples {
            items = items.push(
                button(text("Delete Sample").size(12))
                    .width(Length::Fixed(120.0))
                    .padding([3, 8])
                    .on_press(ColouredBlockMessage::DeleteSample),
            );
        }
        items = items.push(
            button(text("Close").size(12))
                .width(Length::Fixed(120.0))
                .padding([3, 8])
                .on_press(ColouredBlockMessage::DismissMenu),
        );

        let menu = container(items).padding(6).style(|theme: &iced::Theme| {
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
            .width(Length::Fixed(width))
            .height(Length::Fixed(height))
            .padding(Padding {
                top: (f64::from(pos.y) as f32).clamp(0.0, (height - 60.0).max(0.0)),
                left: (f64::from(pos.x) as f32).clamp(0.0, (width - 130.0).max(0.0)),
                right: 0.0,
                bottom: 0.0,
            });

        stack![base, positioned].into()
    } else {
        base
    }
}

pub fn update_coloured_block(
    block: &mut ColouredBlock,
    ui_state: &mut ColouredBlockUiState,
    msg: &ColouredBlockMessage,
) -> bool {
    match msg {
        ColouredBlockMessage::SecondaryClicked(pt) => {
            ui_state.menu_pos = Some(*pt);
            false
        }
        ColouredBlockMessage::PasteSample => {
            let pos = ui_state
                .menu_pos
                .take()
                .unwrap_or_else(|| block.size.centre());
            if let Some(sample) = block.screen_sampler.clipboard.clone() {
                block.insert_image_at(sample, pos);
                return block.auto_match_on_insert;
            }
            false
        }
        ColouredBlockMessage::DeleteSample => {
            if let Some(pos) = ui_state.menu_pos.take() {
                block.remove_image_at(&pos);
            }
            false
        }
        ColouredBlockMessage::DismissMenu => {
            ui_state.menu_pos = None;
            false
        }
    }
}
