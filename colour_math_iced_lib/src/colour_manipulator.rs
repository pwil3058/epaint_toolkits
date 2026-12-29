// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::RGB;
use colour_math_beigui::colour_manipulator::{
    AttributeModifier, AttributeModifierIfce, ColourManipulator, DeltaSize, Dimensions,
};
use colour_math_beigui::{CLUMS_INCR_LABEL, CLUMSY_DECR_LABEL, ColourAttributeDisplayIfce};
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeModifierMessage {
    Decr,
    Incr,
}

#[derive(Debug, Clone)]
pub enum ManipulatorMessage {
    Hue(AttributeModifierMessage),
    Value(AttributeModifierMessage),
    Chroma(AttributeModifierMessage),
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

impl<'a, T: ColourAttributeDisplayIfce> canvas::Program<AttributeModifierMessage>
    for CadProgram<'a, T>
{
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
    msg: AttributeModifierMessage,
) -> Element<'a, AttributeModifierMessage> {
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

pub fn view_attribute_modifier<'a, A>(
    modifier: &'a AttributeModifier<A>,
    // left_id: &'static str,
    left_tip: &'a str,
    // right_id: &'static str,
    right_tip: &'a str,
) -> Element<'a, AttributeModifierMessage>
where
    A: ColourAttributeDisplayIfce,
    AttributeModifier<A>: AttributeModifierIfce<A>,
{
    let btn_size = modifier.button_size();
    let bar_size = modifier.bar_size();
    let btn_w = f32::from(btn_size.width);
    let btn_h = f32::from(btn_size.height);
    let bar_w = f32::from(bar_size.width);
    let bar_h = f32::from(bar_size.height);
    let spacing = f32::from(modifier.button_spacing());

    let bar = Canvas::new(CadProgram { cad: &modifier.cad })
        .width(Length::Fixed(bar_w))
        .height(Length::Fixed(bar_h));

    row![
        step_btn(
            // left_id,
            CLUMSY_DECR_LABEL,
            left_tip,
            btn_w,
            btn_h,
            AttributeModifierMessage::Decr
        ),
        bar,
        step_btn(
            // right_id,
            CLUMS_INCR_LABEL,
            right_tip,
            btn_w,
            btn_h,
            AttributeModifierMessage::Incr
        ),
    ]
    .spacing(spacing)
    .align_y(Alignment::Center)
    .into()
}

pub fn update_attribute_modifier<A>(
    modifier: &mut AttributeModifier<A>,
    msg: AttributeModifierMessage,
) -> Option<RGB<u8>>
where
    A: ColourAttributeDisplayIfce,
    AttributeModifier<A>: AttributeModifierIfce<A>,
{
    match msg {
        AttributeModifierMessage::Decr => modifier.decr(),
        AttributeModifierMessage::Incr => modifier.incr(),
    }
}

pub fn view_colour_manipulator<'a>(
    manip: &'a ColourManipulator,
    ui_state: &'a ColourManipulatorUiState,
) -> Element<'a, ManipulatorMessage> {
    let total_width = f32::from(manip.width());

    let hue_row = view_attribute_modifier(
        &manip.hue_modifier,
        "Rotate hue clockwise",
        "Rotate hue anti-clockwise",
    )
    .map(ManipulatorMessage::Hue);

    let value_row = view_attribute_modifier(
        &manip.value_modifier,
        "Decrease value (darker)",
        "Increase value (lighter)",
    )
    .map(ManipulatorMessage::Value);

    let chroma_row = view_attribute_modifier(
        &manip.chroma_modifier,
        "Decrease chroma (less saturated)",
        "Increase chroma (more saturated)",
    )
    .map(ManipulatorMessage::Chroma);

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
        ManipulatorMessage::Hue(m) => {
            if let Some(rgb) = update_attribute_modifier(&mut manip.hue_modifier, *m) {
                manip.set_colour(&rgb);
                true
            } else {
                false
            }
        }
        ManipulatorMessage::Value(m) => {
            if let Some(rgb) = update_attribute_modifier(&mut manip.value_modifier, *m) {
                manip.set_colour(&rgb);
                true
            } else {
                false
            }
        }
        ManipulatorMessage::Chroma(m) => {
            if let Some(rgb) = update_attribute_modifier(&mut manip.chroma_modifier, *m) {
                manip.set_colour(&rgb);
                true
            } else {
                false
            }
        }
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
