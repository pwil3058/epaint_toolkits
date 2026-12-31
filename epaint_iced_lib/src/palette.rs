// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use epaint::mixtures::MixingSession;
use epaint::paint_medium::PaintMedium;
use epaint::paint_range::PaintRange;
use epaint_beigui::{
    MixtureItemOp, MixtureMakerAction, MixtureTableAction, Palette, PaletteAction,
    RangeManagerAction, SessionAction, SessionConfirm, SessionToolbarOp,
};
use iced::widget::{button, column, container, image, row, rule, space, stack, text};
use iced::{Alignment, Color, Element, Length, Padding};
use serde::{Serialize, de::DeserializeOwned};

use crate::button_bar::view_button_bar;
use crate::icons::get_icon;
use crate::mixture_hue_wheel::{
    MixtureHueWheelMessage, MixtureHueWheelUiState, update_mixture_hue_wheel,
    view_mixture_hue_wheel,
};
use crate::mixture_list::{MixtureListMessage, update_mixture_list, view_mixture_list};
use crate::mixture_maker::{
    MixtureMakerMessage, MixtureMakerUiState, update_mixture_maker, view_mixture_maker,
};
use crate::paint_range_table::PaintTablePopup;
use crate::range_manager::{RangeManagerMessage, RangeManagerUiState, update_range_manager};
use crate::text_entry::view_text_entry;

#[derive(Debug, Clone)]
pub enum PaletteMessage {
    SessionToolbar(SessionToolbarOp),
    SessionNotesChanged(String),
    ToggleManager,
    Wheel(MixtureHueWheelMessage),
    Maker(MixtureMakerMessage),
    MixtureList(MixtureListMessage<MixtureItemOp>),
    Manager(RangeManagerMessage),
    ConfirmCancel,
    ConfirmContinue,
}

#[derive(Debug, Default, Clone)]
pub struct PaletteUiState {
    pub wheel_ui: MixtureHueWheelUiState,
    pub maker_ui: MixtureMakerUiState,
    pub manager_ui: RangeManagerUiState,
    pub mixture_list_popup: PaintTablePopup,
}

pub fn view_palette<'a, M>(
    palette: &'a Palette<M>,
    ui_state: &'a PaletteUiState,
) -> Element<'a, PaletteMessage>
where
    M: PaintMedium + 'a,
    PaintRange<M>: Serialize + DeserializeOwned,
    MixingSession<M>: Serialize + DeserializeOwned,
{
    let path_text = palette
        .session_editor
        .current_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| String::from("<Unsaved Session>"));

    let (status_icon_name, _tip) = palette.session_editor.save_status_icon();
    let status_indicator: Element<'a, PaletteMessage> =
        if let Some(handle) = get_icon(status_icon_name) {
            image(handle)
                .width(Length::Fixed(20.0))
                .height(Length::Fixed(20.0))
                .into()
        } else {
            text(status_icon_name).size(12).into()
        };

    let mgr_label = if palette.manager_open {
        "Close Paint Ranges"
    } else {
        "Paint Ranges"
    };
    let mut mgr_btn_row = row![].spacing(4).align_y(Alignment::Center);
    if let Some(handle) = get_icon("series_paint_load") {
        mgr_btn_row = mgr_btn_row.push(
            image(handle)
                .width(Length::Fixed(18.0))
                .height(Length::Fixed(18.0)),
        );
    }
    mgr_btn_row = mgr_btn_row.push(text(mgr_label).size(12));

    let toolbar = row![
        view_button_bar(&palette.session_editor.toolbar).map(PaletteMessage::SessionToolbar),
        text(path_text).size(12),
        status_indicator,
        space().width(Length::Fill),
        button(mgr_btn_row)
            .padding(Padding::new(3.0).left(8.0).right(8.0))
            .on_press(PaletteMessage::ToggleManager),
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let wheel_side = f32::from(palette.hue_wheel.wheel.side_dimension).min(380.0);
    let middle = row![
        view_mixture_hue_wheel(&palette.hue_wheel, &ui_state.wheel_ui, wheel_side)
            .map(PaletteMessage::Wheel),
        rule::vertical(1),
        view_mixture_maker(&palette.mixture_maker, &ui_state.maker_ui).map(PaletteMessage::Maker),
    ]
    .spacing(10)
    .height(Length::FillPortion(3));

    let bottom = container(
        view_mixture_list(
            &palette.session_editor.mixture_list,
            &ui_state.mixture_list_popup,
        )
        .map(PaletteMessage::MixtureList),
    )
    .width(Length::Fill)
    .height(Length::FillPortion(2));

    let main_layout = container(
        column![
            toolbar,
            rule::horizontal(1),
            view_text_entry(
                &palette.session_editor.notes_entry,
                PaletteMessage::SessionNotesChanged,
            ),
            rule::horizontal(1),
            middle,
            rule::horizontal(1),
            bottom,
            text(palette.session_editor.status_message.as_str()).size(12),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .spacing(4),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(6);

    if let Some(ref confirm) = palette.session_editor.pending_confirm {
        let prompt = match confirm {
            SessionConfirm::RemoveMixture(id) => format!("Remove mixture '{id}'?"),
            SessionConfirm::ResetDiscardingSession => {
                String::from("Session has unsaved changes! Discard them and reset?")
            }
            SessionConfirm::LoadDiscardingSession => {
                String::from("Session has unsaved changes! Discard them and load?")
            }
        };

        let dialog = container(
            column![
                text("Confirm Session Action").size(14),
                text(prompt).size(12),
                row![
                    button(text("Cancel").size(12))
                        .padding(Padding::new(3.0).left(10.0).right(10.0))
                        .on_press(PaletteMessage::ConfirmCancel),
                    button(text("Continue").size(12))
                        .padding(Padding::new(3.0).left(10.0).right(10.0))
                        .on_press(PaletteMessage::ConfirmContinue),
                ]
                .spacing(8),
            ]
            .spacing(8),
        )
        .padding(14)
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
            .align_x(Alignment::Center)
            .align_y(Alignment::Center)
            .style(|_| container::Style {
                background: Some(Color::from_rgba8(0, 0, 0, 0.45).into()),
                ..container::Style::default()
            });

        stack![main_layout, backdrop].into()
    } else {
        main_layout.into()
    }
}

pub fn update_palette<M>(
    palette: &mut Palette<M>,
    ui_state: &mut PaletteUiState,
    msg: &PaletteMessage,
) -> PaletteAction
where
    M: PaintMedium,
    PaintRange<M>: Serialize + DeserializeOwned,
    MixingSession<M>: Serialize + DeserializeOwned,
{
    let mut action = PaletteAction::None;

    match msg {
        PaletteMessage::SessionToolbar(op) => {
            let act = palette.session_editor.apply_toolbar_op(*op);
            if act != SessionAction::None {
                action = PaletteAction::from(act);
            }
        }
        PaletteMessage::SessionNotesChanged(s) => {
            palette.session_editor.notes_entry.text = s.clone();
        }
        PaletteMessage::ToggleManager => {
            palette.manager_open = !palette.manager_open;
        }
        PaletteMessage::Wheel(w_msg) => {
            update_mixture_hue_wheel(&mut palette.hue_wheel, &mut ui_state.wheel_ui, w_msg);
        }
        PaletteMessage::Maker(m_msg) => {
            match update_mixture_maker(&mut palette.mixture_maker, &mut ui_state.maker_ui, m_msg) {
                MixtureMakerAction::TargetChanged(target) => {
                    palette.set_target_colour(target.as_ref());
                }
                MixtureMakerAction::PaintRemoved(rp) => {
                    palette.remove_paint(rp.key());
                }
                MixtureMakerAction::MixtureCommitted(mix) => {
                    palette.commit_mixture(mix);
                }
                MixtureMakerAction::None => {}
            }
        }
        PaletteMessage::MixtureList(l_msg) => {
            match update_mixture_list(
                &mut palette.session_editor.mixture_list,
                &mut ui_state.mixture_list_popup,
                l_msg,
            ) {
                MixtureTableAction::Selected(id) => {
                    palette.session_editor.status_message = format!("Selected '{id}'");
                }
                MixtureTableAction::Activated(id) => {
                    if let Some(mix) = palette.session_editor.mixture_list.mixture(&id).cloned() {
                        palette.edit_mixture(&mix);
                    }
                }
                MixtureTableAction::Action(op, id) => {
                    if let Some(mix) = palette.session_editor.apply_menu_action(op, &id) {
                        palette.edit_mixture(&mix);
                    }
                }
                MixtureTableAction::None => {}
            }
        }
        PaletteMessage::Manager(mgr_msg) => {
            match update_range_manager(
                &mut palette.range_manager,
                &mut ui_state.manager_ui,
                mgr_msg,
            ) {
                RangeManagerAction::AddToPalette(rp) => {
                    palette.add_paint(&rp);
                }
                RangeManagerAction::LoadRangeRequested => {
                    action = PaletteAction::LoadRangeRequested;
                }
                RangeManagerAction::None => {}
            }
        }
        PaletteMessage::ConfirmCancel => {
            palette.session_editor.pending_confirm = None;
        }
        PaletteMessage::ConfirmContinue => {
            if let Some(confirm) = palette.session_editor.pending_confirm.take() {
                match confirm {
                    SessionConfirm::RemoveMixture(id) => {
                        palette.remove_mixture_from_wheel(&id);
                        palette.session_editor.perform_remove_mixture(&id);
                    }
                    SessionConfirm::ResetDiscardingSession => {
                        palette.session_editor.unguarded_reset();
                        palette.sync_hue_wheel_from_session();
                    }
                    SessionConfirm::LoadDiscardingSession => {
                        action = PaletteAction::LoadSessionRequested;
                    }
                }
            }
        }
    }
    palette.session_editor.sync_button_states();
    action
}
