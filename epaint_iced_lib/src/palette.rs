// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{Palette, RangeManagerAction};
use iced::widget::{button, column, container, image, row, rule, space, stack, text};
use iced::{Alignment, Color, Element, Length, Padding};
use serde::{Serialize, de::DeserializeOwned};

use crate::icons::get_icon;
use crate::mixture_maker::{
    MixtureMakerAction, MixtureMakerMessage, MixtureMakerUiState, update_mixture_maker,
    view_mixture_maker,
};
use crate::range_manager::{
    RangeManagerMessage, RangeManagerUiState, update_range_manager, view_range_manager,
};

#[derive(Debug, Clone)]
pub enum PaletteMessage {
    ToggleManager,
    CloseManager,
    Maker(MixtureMakerMessage),
    Manager(RangeManagerMessage),
}

#[derive(Debug, Default, Clone)]
pub struct PaletteUiState {
    pub manager_ui: RangeManagerUiState,
    pub maker_ui: MixtureMakerUiState,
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

    let base = container(
        column![
            toolbar,
            rule::horizontal(1),
            view_mixture_maker(&palette.mixture_maker, &ui_state.maker_ui)
                .map(PaletteMessage::Maker),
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
        PaletteMessage::Maker(m_msg) => {
            if let MixtureMakerAction::TargetChanged(target) =
                update_mixture_maker(&mut palette.mixture_maker, &mut ui_state.maker_ui, m_msg)
            {
                palette.range_manager.set_target_colour(target.as_ref());
            }
            RangeManagerAction::None
        }
        PaletteMessage::Manager(m_msg) => {
            let act =
                update_range_manager(&mut palette.range_manager, &mut ui_state.manager_ui, m_msg);
            match act {
                RangeManagerAction::AddToPalette(rp) => {
                    palette.mixture_maker.add_paint(&rp);
                    RangeManagerAction::None
                }
                RangeManagerAction::SetAsTarget(rp) => {
                    let rgb = rp.colour();
                    palette.mixture_maker.target_rgb = Some(rgb);
                    palette
                        .mixture_maker
                        .mixed_colour_display
                        .set_target_colour(Some(&rgb));
                    palette
                        .mixture_maker
                        .attributes_display
                        .set_target_colour(Some(&rgb));
                    palette.range_manager.set_target_colour(Some(&rgb));
                    RangeManagerAction::None
                }
                other => other,
            }
        }
    }
}
