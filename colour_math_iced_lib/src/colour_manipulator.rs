// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::{
    BLACK_LEFT_TRIANGLE, BLACK_RIGHT_TRIANGLE, ColourAttributeDisplayIfce, ColourManipulator,
    DeltaSize,
};
use iced::alignment::Horizontal;
use iced::keyboard;
use iced::mouse;
use iced::widget::canvas::{self, Canvas, Geometry};
use iced::widget::{button, column, container, row, text, tooltip};
use iced::{Alignment, Element, Length, Padding, Rectangle, Renderer, Theme};

use crate::coloured_block::{
    ColouredBlockMessage, ColouredBlockUiState, update_coloured_block, view_coloured_block,
};
use crate::drawer::IcedDrawer;

#[derive(Debug, Clone)]
pub enum ManipulatorMessage {
    IncrValue,
    DecrValue,
    IncrChroma,
    DecrChroma,
    RotateAntiClockwise,
    RotateClockwise,
    Block(ColouredBlockMessage),
    ModifiersChanged(keyboard::Modifiers),
}

#[derive(Debug, Default, Clone)]
pub struct ColourManipulatorUiState {
    pub block: ColouredBlockUiState,
}

struct CadProgram<'a, T: ColourAttributeDisplayIfce> {
    cad: &'a T,
}

impl<'a, T: ColourAttributeDisplayIfce> canvas::Program<ManipulatorMessage> for CadProgram<'a, T> {
    type State = ();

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
        let drawer = IcedDrawer::new(&mut frame, None);
        self.cad.draw_all(&drawer);
        vec![frame.into_geometry()]
    }
}

fn step_btn<'a>(
    label: &'a str,
    tip: &'a str,
    width: f32,
    height: f32,
    msg: ManipulatorMessage,
) -> Element<'a, ManipulatorMessage> {
    let btn = button(
        text(label)
            .size(12)
            .width(Length::Fill)
            .align_x(Horizontal::Center),
    )
    .width(Length::Fixed(width))
    .height(Length::Fixed(height))
    .padding(Padding::new(2.0).left(2.0).right(2.0))
    .on_press(msg);

    tooltip(
        btn,
        container(text(tip).size(11))
            .padding(Padding::new(3.0).left(6.0).right(6.0))
            .style(container::rounded_box),
        tooltip::Position::Top,
    )
    .into()
}

#[allow(clippy::too_many_arguments)]
fn cad_row<'a, T: ColourAttributeDisplayIfce>(
    cad: &'a T,
    bar_w: f32,
    bar_h: f32,
    btn_w: f32,
    spacing: f32,
    left_tip: &'a str,
    left_msg: ManipulatorMessage,
    right_tip: &'a str,
    right_msg: ManipulatorMessage,
) -> Element<'a, ManipulatorMessage> {
    let bar = Canvas::new(CadProgram { cad })
        .width(Length::Fixed(bar_w))
        .height(Length::Fixed(bar_h));

    row![
        step_btn(BLACK_LEFT_TRIANGLE, left_tip, btn_w, bar_h, left_msg),
        bar,
        step_btn(BLACK_RIGHT_TRIANGLE, right_tip, btn_w, bar_h, right_msg),
    ]
    .spacing(spacing)
    .align_y(Alignment::Center)
    .into()
}

pub fn view_colour_manipulator<'a>(
    manip: &'a ColourManipulator,
    ui_state: &'a ColourManipulatorUiState,
) -> Element<'a, ManipulatorMessage> {
    let total_width = f32::from(manip.width());
    let btn_w = f32::from(manip.button_width);
    let bar_w = f32::from(manip.bar_width());
    let bar_h = f32::from(manip.bar_height);
    let spacing = f32::from(manip.spacing);

    let hue_row = cad_row(
        &manip.hue_cad,
        bar_w,
        bar_h,
        btn_w,
        spacing,
        "Rotate hue anti-clockwise",
        ManipulatorMessage::RotateAntiClockwise,
        "Rotate hue clockwise",
        ManipulatorMessage::RotateClockwise,
    );

    let value_row = cad_row(
        &manip.value_cad,
        bar_w,
        bar_h,
        btn_w,
        spacing,
        "Decrease value (darker)",
        ManipulatorMessage::DecrValue,
        "Increase value (lighter)",
        ManipulatorMessage::IncrValue,
    );

    let chroma_row = cad_row(
        &manip.chroma_cad,
        bar_w,
        bar_h,
        btn_w,
        spacing,
        "Decrease chroma (less saturated)",
        ManipulatorMessage::DecrChroma,
        "Increase chroma (more saturated)",
        ManipulatorMessage::IncrChroma,
    );

    let block_view =
        view_coloured_block(&manip.colour_display, &ui_state.block).map(ManipulatorMessage::Block);

    column![hue_row, value_row, chroma_row, block_view]
        .width(Length::Fixed(total_width))
        .spacing(3.0)
        .align_x(Alignment::Center)
        .into()
}

pub fn update_colour_manipulator(
    manip: &mut ColourManipulator,
    ui_state: &mut ColourManipulatorUiState,
    msg: &ManipulatorMessage,
) -> bool {
    match msg {
        ManipulatorMessage::IncrValue => manip.incr_value(),
        ManipulatorMessage::DecrValue => manip.decr_value(),
        ManipulatorMessage::IncrChroma => manip.incr_chroma(),
        ManipulatorMessage::DecrChroma => manip.decr_chroma(),
        ManipulatorMessage::RotateAntiClockwise => manip.rotate_anti_clockwise(),
        ManipulatorMessage::RotateClockwise => manip.rotate_clockwise(),
        ManipulatorMessage::Block(blk_msg) => {
            update_coloured_block(&mut manip.colour_display, &mut ui_state.block, blk_msg)
        }
        ManipulatorMessage::ModifiersChanged(mods) => {
            let delta = if mods.shift() {
                DeltaSize::Large
            } else if mods.control() {
                DeltaSize::Small
            } else {
                DeltaSize::Normal
            };
            manip.set_delta_size(delta);
            false
        }
    }
}
