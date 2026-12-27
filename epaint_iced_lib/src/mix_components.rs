// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{ColourAttributes, IntoRGB};
use colour_math_iced_lib::ColourMathInto;
use epaint::{PaintMedium, TooltipText, new_paint::RangePaint};
use epaint_beigui::{MixComponent, MixComponents};
use iced::mouse;
use iced::widget::{button, column, container, mouse_area, row, text, tooltip};
use iced::{Alignment, Color, Element};

#[derive(Debug, Clone, Copy)]
pub enum MixComponentMessage {
    Increment,
    Decrement,
    Remove,
}

#[derive(Debug, Clone, Copy)]
pub enum MixComponentsMessage {
    Component(usize, MixComponentMessage),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixComponentsAction<M: PaintMedium> {
    None,
    Changed,
    Removed(RangePaint<M>),
}

pub fn view_mix_component<'a, M: PaintMedium + 'a>(
    component: &'a MixComponent<M>,
) -> Element<'a, MixComponentMessage> {
    let bg: Color = component.range_paint.colour().cm_into();
    let fg: Color = component
        .range_paint
        .colour()
        .best_foreground()
        .into_rgb::<u8>()
        .cm_into();
    let tip = format!(
        "{}\nParts: {}",
        component.range_paint.tooltip_text(),
        component.parts
    );

    let mut decr_btn = button(text("−").size(13).color(fg)).padding([1, 5]);
    if component.parts > 0 {
        decr_btn = decr_btn.on_press(MixComponentMessage::Decrement);
    }

    let incr_btn = button(text("+").size(13).color(fg))
        .padding([1, 5])
        .on_press(MixComponentMessage::Increment);

    let controls = row![
        decr_btn,
        text(component.parts.to_string()).size(13).color(fg),
        incr_btn,
    ]
    .spacing(4)
    .align_y(Alignment::Center);

    let card = container(controls)
        .padding([8, 6])
        .style(move |_| container::Style {
            background: Some(bg.into()),
            border: iced::Border {
                radius: 4.0.into(),
                ..iced::Border::default()
            },
            ..container::Style::default()
        });

    let interactive = mouse_area(card)
        .on_press(MixComponentMessage::Increment)
        .on_right_release(MixComponentMessage::Remove)
        .interaction(mouse::Interaction::Pointer);

    tooltip(
        interactive,
        container(text(tip).size(12)).padding([4, 8]),
        tooltip::Position::Top,
    )
    .into()
}

pub fn view_mix_components<'a, M: PaintMedium + 'a>(
    components: &'a MixComponents<M>,
    width: f32,
) -> Element<'a, MixComponentsMessage> {
    if components.mix_components.is_empty() {
        return text("No paints on palette yet. Use Paint Ranges to add paints.")
            .size(12)
            .into();
    }

    let cols = ((width / 78.0).floor() as usize).max(2);
    let mut grid = column![].spacing(6);

    for (chunk_idx, chunk) in components.mix_components.chunks(cols).enumerate() {
        let base_idx = chunk_idx * cols;
        let mut r = row![].spacing(6);
        for (offset, component) in chunk.iter().enumerate() {
            let idx = base_idx + offset;
            r = r.push(
                view_mix_component(component).map(move |m| MixComponentsMessage::Component(idx, m)),
            );
        }
        grid = grid.push(r);
    }

    grid.into()
}

pub fn update_mix_components<M: PaintMedium>(
    components: &mut MixComponents<M>,
    msg: &MixComponentsMessage,
) -> MixComponentsAction<M> {
    match msg {
        MixComponentsMessage::Component(idx, MixComponentMessage::Increment) => {
            if let Some(comp) = components.mix_components.get_mut(*idx) {
                comp.parts += 1;
                MixComponentsAction::Changed
            } else {
                MixComponentsAction::None
            }
        }
        MixComponentsMessage::Component(idx, MixComponentMessage::Decrement) => {
            if let Some(comp) = components.mix_components.get_mut(*idx)
                && comp.parts > 0
            {
                comp.parts -= 1;
                MixComponentsAction::Changed
            } else {
                MixComponentsAction::None
            }
        }
        MixComponentsMessage::Component(idx, MixComponentMessage::Remove) => {
            if *idx < components.mix_components.len() {
                let removed = components.mix_components.remove(*idx);
                MixComponentsAction::Removed(removed.range_paint)
            } else {
                MixComponentsAction::None
            }
        }
    }
}
