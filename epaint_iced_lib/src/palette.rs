// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{ColourAttributes, IntoRGB};
use colour_math_iced_lib::{
    ColourMathInto, ColouredBlockMessage, ColouredBlockUiState, update_coloured_block,
    view_colour_attributes, view_coloured_block,
};
use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{Palette, RangeManagerAction};
use iced::mouse;
use iced::widget::{
    button, column, container, image, mouse_area, row, rule, space, stack, text, tooltip,
};
use iced::{Alignment, Color, Element, Length, Padding};
use serde::{Serialize, de::DeserializeOwned};

use crate::icons::get_icon;
use crate::range_manager::{
    RangeManagerMessage, RangeManagerUiState, update_range_manager, view_range_manager,
};
use crate::text_entry::view_text_entry;

#[derive(Debug, Clone)]
pub enum PaletteMessage {
    ToggleManager,
    CloseManager,
    SetTargetFromSamples,
    ClearTarget,
    Block(ColouredBlockMessage),
    NameChanged(String),
    NotesChanged(String),
    IncrParts(usize),
    DecrParts(usize),
    RemoveSlot(usize),
    ZeroParts,
    ClearPalette,
    Manager(RangeManagerMessage),
}

#[derive(Debug, Default, Clone)]
pub struct PaletteUiState {
    pub manager_ui: RangeManagerUiState,
    pub block_ui: ColouredBlockUiState,
}

pub fn view_palette<'a, M>(
    palette: &'a Palette<M>,
    ui_state: &'a PaletteUiState,
) -> Element<'a, PaletteMessage>
where
    M: PaintMedium + 'a,
    PaintRange<M>: Serialize + DeserializeOwned,
{
    let btn_content: Element<'a, PaletteMessage> =
        if let Some(handle) = get_icon("series_paint_load") {
            row![
                image(handle)
                    .width(Length::Fixed(20.0))
                    .height(Length::Fixed(20.0)),
                text("Paint Ranges").size(12),
            ]
            .spacing(4)
            .align_y(Alignment::Center)
            .into()
        } else {
            text("Paint Ranges").size(12).into()
        };

    let toolbar = row![
        button(btn_content)
            .padding(Padding::new(3.0).left(8.0).right(8.0))
            .on_press(PaletteMessage::ToggleManager),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let mut set_target_btn = button(text("Set Target from Samples").size(12))
        .padding(Padding::new(3.0).left(8.0).right(8.0));
    if palette.colour_display.has_samples() {
        set_target_btn = set_target_btn.on_press(PaletteMessage::SetTargetFromSamples);
    }

    let mut clear_target_btn =
        button(text("Clear Target").size(12)).padding(Padding::new(3.0).left(8.0).right(8.0));
    if palette.colour_display.target_colour.is_some() {
        clear_target_btn = clear_target_btn.on_press(PaletteMessage::ClearTarget);
    }

    let width = f32::from(palette.width);
    let mixer_column = column![
        row![
            text("Mix ID:").size(12),
            text(palette.current_mix_id.as_str()).size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        view_text_entry(&palette.name_entry, PaletteMessage::NameChanged),
        view_text_entry(&palette.notes_entry, PaletteMessage::NotesChanged),
        view_colour_attributes(&palette.attributes_display),
        view_coloured_block(&palette.colour_display, &ui_state.block_ui).map(PaletteMessage::Block),
        row![set_target_btn, clear_target_btn]
            .spacing(6)
            .align_y(Alignment::Center),
        rule::horizontal(1),
        view_parts_grid(palette, width),
    ]
    .width(Length::Fixed(width))
    .spacing(6);

    let base = container(
        column![
            toolbar,
            rule::horizontal(1),
            mixer_column,
            space().height(Length::Fill),
        ]
        .spacing(6),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(6);

    if palette.manager_open {
        let dialog = container(
            column![
                row![
                    text("Paint Range Manager").size(14),
                    space().width(Length::Fill),
                    button(text("Close").size(12))
                        .padding(Padding::new(3.0).left(8.0).right(8.0))
                        .on_press(PaletteMessage::CloseManager),
                ]
                .align_y(Alignment::Center),
                rule::horizontal(1),
                view_range_manager(&palette.range_manager, &ui_state.manager_ui)
                    .map(PaletteMessage::Manager),
            ]
            .spacing(6),
        )
        .width(Length::Fixed(980.0))
        .height(Length::Fixed(540.0))
        .padding(12)
        .style(|theme: &iced::Theme| {
            let palette = theme.extended_palette();
            container::Style {
                background: Some(palette.background.strong.color.into()),
                border: iced::Border {
                    color: palette.primary.strong.color,
                    width: 1.5,
                    radius: 6.0.into(),
                },
                ..container::Style::default()
            }
        });

        let backdrop = container(dialog)
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(iced::alignment::Horizontal::Center)
            .align_y(iced::alignment::Vertical::Center)
            .style(|_| container::Style {
                background: Some(Color::from_rgba8(0, 0, 0, 0.45).into()),
                ..container::Style::default()
            });

        stack![base, backdrop].into()
    } else {
        base.into()
    }
}

fn view_parts_grid<'a, M: PaintMedium + 'a>(
    palette: &'a Palette<M>,
    width: f32,
) -> Element<'a, PaletteMessage> {
    if palette.slots.is_empty() {
        return text("No paints on palette yet. Use Paint Ranges to add paints.")
            .size(12)
            .into();
    }

    let header = row![
        text("Palette Paints:").size(12),
        button(text("Zero Parts").size(11))
            .padding([2, 6])
            .on_press(PaletteMessage::ZeroParts),
        button(text("Clear Palette").size(11))
            .padding([2, 6])
            .on_press(PaletteMessage::ClearPalette),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let cols = ((width / 76.0).floor() as usize).max(2);
    let mut grid = column![header].spacing(6);

    for chunk in palette.slots.chunks(cols) {
        let base_idx =
            (chunk.as_ptr() as usize - palette.slots.as_ptr() as usize) / size_of_val(&chunk[0]);
        let mut r = row![].spacing(6);
        for (offset, slot) in chunk.iter().enumerate() {
            let idx = base_idx + offset;
            let bg: Color = slot.colour_u8().cm_into();
            let fg: Color = slot
                .colour_u8()
                .best_foreground()
                .into_rgb::<u8>()
                .cm_into();
            let tip = slot.tooltip_text();

            let tile_content = row![
                button(text("−").size(13).color(fg))
                    .padding([1, 5])
                    .on_press(PaletteMessage::DecrParts(idx)),
                text(slot.parts.to_string()).size(13).color(fg),
                button(text("+").size(13).color(fg))
                    .padding([1, 5])
                    .on_press(PaletteMessage::IncrParts(idx)),
            ]
            .spacing(4)
            .align_y(Alignment::Center);

            let card = container(tile_content)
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
                .on_press(PaletteMessage::IncrParts(idx))
                .on_right_release(PaletteMessage::RemoveSlot(idx))
                .interaction(mouse::Interaction::Pointer);

            let with_tip = tooltip(
                interactive,
                container(text(tip).size(12)).padding([4, 8]),
                tooltip::Position::Top,
            );

            r = r.push(with_tip);
        }
        grid = grid.push(r);
    }

    grid.into()
}

pub fn update_palette<M>(
    palette: &mut Palette<M>,
    ui_state: &mut PaletteUiState,
    msg: &PaletteMessage,
) -> RangeManagerAction<M>
where
    M: PaintMedium,
    PaintRange<M>: Serialize + DeserializeOwned,
{
    match msg {
        PaletteMessage::ToggleManager => {
            palette.manager_open = !palette.manager_open;
            RangeManagerAction::None
        }
        PaletteMessage::CloseManager => {
            palette.manager_open = false;
            RangeManagerAction::None
        }
        PaletteMessage::SetTargetFromSamples => {
            palette.set_target_from_samples();
            RangeManagerAction::None
        }
        PaletteMessage::ClearTarget => {
            palette.clear_target();
            RangeManagerAction::None
        }
        PaletteMessage::Block(b_msg) => {
            update_coloured_block(&mut palette.colour_display, &mut ui_state.block_ui, b_msg);
            RangeManagerAction::None
        }
        PaletteMessage::NameChanged(s) => {
            palette.name_entry.text = s.clone();
            RangeManagerAction::None
        }
        PaletteMessage::NotesChanged(s) => {
            palette.notes_entry.text = s.clone();
            RangeManagerAction::None
        }
        PaletteMessage::IncrParts(idx) => {
            palette.incr_parts(*idx);
            RangeManagerAction::None
        }
        PaletteMessage::DecrParts(idx) => {
            palette.decr_parts(*idx);
            RangeManagerAction::None
        }
        PaletteMessage::RemoveSlot(idx) => {
            palette.remove_slot(*idx);
            RangeManagerAction::None
        }
        PaletteMessage::ZeroParts => {
            palette.reset_mix();
            RangeManagerAction::None
        }
        PaletteMessage::ClearPalette => {
            palette.slots.clear();
            palette.reset_mix();
            RangeManagerAction::None
        }
        PaletteMessage::Manager(m_msg) => {
            let act =
                update_range_manager(&mut palette.range_manager, &mut ui_state.manager_ui, m_msg);
            match act {
                RangeManagerAction::AddToPalette(rp) => {
                    palette.add_paint(rp);
                    RangeManagerAction::None
                }
                RangeManagerAction::SetAsTarget(rp) => {
                    palette.set_target_colour(Some(&rp.colour()));
                    RangeManagerAction::None
                }
                other => other,
            }
        }
    }
}
