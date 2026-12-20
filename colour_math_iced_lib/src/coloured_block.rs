// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cell::RefCell;

use colour_math::Colour;
use colour_math::fixed_denominator_rational_numbers::FDRNum;
use colour_math_beigui::{Canvas, ColouredBlock, Image, InsertImage, Point, Size};
use iced::mouse;
use iced::widget::canvas::{self, Canvas as IcedCanvas, Event, Geometry};
use iced::widget::image::Handle as ImageHandle;
use iced::widget::{button, column, container, stack, text};
use iced::{Color, Element, Length, Padding, Rectangle, Renderer, Theme};

use crate::{ColourMathFrom, ColourMathInto, FromColourMath};

#[derive(Debug, Clone)]
pub enum ColouredBlockMessage {
    OpenContextMenu(iced::Point),
    CloseContextMenu,
    PasteSample(Point),
    DeleteSample(Point),
}

#[derive(Debug, Default, Clone)]
pub struct ColouredBlockUiState {
    pub context_menu_pos: Option<iced::Point>,
}

impl ColourMathFrom<&Image> for ImageHandle {
    fn cm_from(image: &Image) -> Self {
        let [w, h] = image.dimensions();
        if image.has_alpha {
            ImageHandle::from_rgba(w as u32, h as u32, image.bytes.clone())
        } else {
            let mut rgba = Vec::with_capacity(w * h * 4);
            for rgb in image.bytes.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[rgb[0], rgb[1], rgb[2], 255]);
            }
            ImageHandle::from_rgba(w as u32, h as u32, rgba)
        }
    }
}

struct BlockDrawer<'a> {
    frame: RefCell<&'a mut canvas::Frame>,
    size: Size,
}

impl<'a> BlockDrawer<'a> {
    fn new(frame: &'a mut canvas::Frame) -> Self {
        let size = Size::cm_from(frame.size());
        Self {
            frame: RefCell::new(frame),
            size,
        }
    }
}

impl<'a> Canvas for BlockDrawer<'a> {
    fn size(&self) -> Size {
        self.size
    }

    fn set_background_colour(&self, colour: &impl Colour) {
        let bg: Color = colour.into_rgb::<u8>().cm_into();
        let mut frame = self.frame.borrow_mut();
        let size = frame.size();
        frame.fill_rectangle(iced::Point::ORIGIN, size, bg);
    }
}

impl<'a> InsertImage for BlockDrawer<'a> {
    fn insert_image(&self, at_point: Point, image: &Image) {
        let handle = ImageHandle::cm_from(image);
        let [w, h] = image.dimensions();
        let top_left = iced::Point::from_cm(at_point);
        let bounds = Rectangle::new(top_left, iced::Size::new(w as f32, h as f32));
        self.frame.borrow_mut().draw_image(bounds, &handle);
    }
}

struct BlockProgram<'a> {
    block: &'a ColouredBlock,
}

impl<'a> canvas::Program<ColouredBlockMessage> for BlockProgram<'a> {
    type State = ();

    fn update(
        &self,
        _state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<ColouredBlockMessage>> {
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => {
                let pos = cursor.position_in(bounds)?;
                Some(canvas::Action::publish(
                    ColouredBlockMessage::OpenContextMenu(pos),
                ))
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => Some(
                canvas::Action::publish(ColouredBlockMessage::CloseContextMenu),
            ),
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
        if bounds.width <= 0.0 || bounds.height <= 0.0 {
            return vec![];
        }
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let drawer = BlockDrawer::new(&mut frame);
        self.block.draw(&drawer);
        vec![frame.into_geometry()]
    }
}

pub fn view_coloured_block<'a>(
    block: &'a ColouredBlock,
    ui_state: &'a ColouredBlockUiState,
) -> Element<'a, ColouredBlockMessage> {
    let w = f32::from(block.size.width);
    let h = f32::from(block.size.height);

    let canvas_widget = IcedCanvas::new(BlockProgram { block })
        .width(Length::Fixed(w))
        .height(Length::Fixed(h));

    let base = container(canvas_widget)
        .width(Length::Fixed(w))
        .height(Length::Fixed(h))
        .style(|_theme| container::Style {
            border: iced::Border {
                color: Color::from_rgb8(0x44, 0x44, 0x44),
                width: 1.0,
                radius: 4.0.into(),
            },
            ..container::Style::default()
        });

    if let Some(menu_pos) = ui_state.context_menu_pos {
        let click_pt = Point::from([
            FDRNum::from(menu_pos.x as f64),
            FDRNum::from(menu_pos.y as f64),
        ]);

        let mut menu_items = column![].spacing(2);
        if block.screen_sampler.clipboard.is_some() {
            menu_items = menu_items.push(
                button(text("Paste Sample").size(11))
                    .width(Length::Fill)
                    .padding(Padding::new(3.0).left(6.0).right(6.0))
                    .on_press(ColouredBlockMessage::PasteSample(click_pt)),
            );
        }
        if block.has_samples() {
            menu_items = menu_items.push(
                button(text("Delete Active Sample").size(11))
                    .width(Length::Fill)
                    .padding(Padding::new(3.0).left(6.0).right(6.0))
                    .on_press(ColouredBlockMessage::DeleteSample(click_pt)),
            );
        }
        menu_items = menu_items.push(
            button(text("Close").size(11))
                .width(Length::Fill)
                .padding(Padding::new(3.0).left(6.0).right(6.0))
                .on_press(ColouredBlockMessage::CloseContextMenu),
        );

        let menu_box = container(menu_items)
            .width(Length::Fixed(130.0))
            .padding(4)
            .style(|theme: &Theme| {
                let palette = theme.extended_palette();
                container::Style {
                    background: Some(palette.background.strong.color.into()),
                    border: iced::Border {
                        color: Color::from_rgb8(0x66, 0x66, 0x66),
                        width: 1.0,
                        radius: 4.0.into(),
                    },
                    ..container::Style::default()
                }
            });

        let overlay = container(menu_box)
            .width(Length::Fixed(w))
            .height(Length::Fixed(h))
            .padding(Padding {
                top: menu_pos.y.clamp(0.0, (h - 70.0).max(0.0)),
                left: menu_pos.x.clamp(0.0, (w - 134.0).max(0.0)),
                right: 0.0,
                bottom: 0.0,
            });

        stack![base, overlay].into()
    } else {
        base.into()
    }
}

pub fn update_coloured_block(
    block: &mut ColouredBlock,
    ui_state: &mut ColouredBlockUiState,
    msg: &ColouredBlockMessage,
) -> bool {
    match msg {
        ColouredBlockMessage::OpenContextMenu(pos) => {
            ui_state.context_menu_pos = Some(*pos);
            false
        }
        ColouredBlockMessage::CloseContextMenu => {
            ui_state.context_menu_pos = None;
            false
        }
        ColouredBlockMessage::PasteSample(pt) => {
            ui_state.context_menu_pos = None;
            if let Some(sample) = block.screen_sampler.clipboard.clone() {
                block.insert_image_at(sample, *pt);
                true
            } else {
                false
            }
        }
        ColouredBlockMessage::DeleteSample(pt) => {
            ui_state.context_menu_pos = None;
            block.remove_image_at(pt);
            true
        }
    }
}
