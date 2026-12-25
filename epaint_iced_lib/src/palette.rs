// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_iced_lib::{
    ColouredBlockMessage, ColouredBlockUiState, update_coloured_block, view_colour_attributes,
    view_coloured_block,
};
use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{Palette, RangeManagerAction};
use iced::widget::{button, column, container, image, row, rule, space, stack, text};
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

    let toggle_btn = button(btn_content)
        .padding(Padding::new(3.0).left(8.0).right(8.0))
        .on_press(PaletteMessage::ToggleManager);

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

    let toolbar = row![toggle_btn, set_target_btn, clear_target_btn]
        .spacing(6)
        .align_y(Alignment::Center);

    let width = f32::from(palette.width);
    let mixer_column = column![
        view_colour_attributes(&palette.attributes_display),
        view_coloured_block(&palette.colour_display, &ui_state.block_ui).map(PaletteMessage::Block),
        row![
            text("Mix ID:").size(12),
            text(palette.current_mix_id.as_str()).size(12),
        ]
        .spacing(6)
        .align_y(Alignment::Center),
        view_text_entry(&palette.name_entry, PaletteMessage::NameChanged),
        view_text_entry(&palette.notes_entry, PaletteMessage::NotesChanged),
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
