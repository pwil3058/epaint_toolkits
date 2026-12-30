// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use epaint::mixtures::{MixingSession, Mixture};
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{
    MixingSessionEditor, MixtureItemOp, MixtureTableAction, SessionAction, SessionConfirm,
    SessionToolbarOp,
};
use iced::widget::{button, column, container, image, row, rule, space, stack, text};
use iced::{Alignment, Color, Element, Length, Padding};
use serde::{Serialize, de::DeserializeOwned};

use crate::button_bar::view_button_bar;
use crate::icons::get_icon;
use crate::mixture_list::{MixtureListMessage, update_mixture_list, view_mixture_list};
use crate::paint_range_table::PaintTablePopup;
use crate::text_entry::view_text_entry;

#[derive(Debug, Clone)]
pub enum MixingSessionEditorMessage {
    Toolbar(SessionToolbarOp),
    NotesChanged(String),
    List(MixtureListMessage<MixtureItemOp>),
    ConfirmCancel,
    ConfirmContinue,
}

#[derive(Debug, Default, Clone)]
pub struct MixingSessionEditorUiState {
    pub list_popup: PaintTablePopup,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixingSessionEditorOutput<M: PaintMedium> {
    None,
    Session(SessionAction),
    EditMixture(Mixture<M>),
}

pub fn view_mixing_session_editor<'a, M>(
    editor: &'a MixingSessionEditor<M>,
    ui_state: &'a MixingSessionEditorUiState,
) -> Element<'a, MixingSessionEditorMessage>
where
    M: PaintMedium + 'a,
    MixingSession<M>: Serialize + DeserializeOwned,
{
    let path_text = editor
        .current_path
        .as_ref()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| String::from("<Unsaved Session>"));

    let (status_icon_name, _tip) = editor.save_status_icon();
    let status_indicator: Element<'a, MixingSessionEditorMessage> =
        if let Some(handle) = get_icon(status_icon_name) {
            image(handle)
                .width(Length::Fixed(24.0))
                .height(Length::Fixed(24.0))
                .into()
        } else {
            text(status_icon_name).size(12).into()
        };

    let toolbar = row![
        view_button_bar(&editor.toolbar).map(MixingSessionEditorMessage::Toolbar),
        text(path_text).size(12),
        space().width(Length::Fill),
        status_indicator,
    ]
    .spacing(6)
    .align_y(Alignment::Center);

    let main_layout = container(
        column![
            toolbar,
            rule::horizontal(1),
            view_text_entry(
                &editor.notes_entry,
                MixingSessionEditorMessage::NotesChanged,
            ),
            rule::horizontal(1),
            view_mixture_list(&editor.mixture_list, &ui_state.list_popup)
                .map(MixingSessionEditorMessage::List),
            text(editor.status_message.as_str()).size(12),
        ]
        .width(Length::Fill)
        .height(Length::Fill)
        .spacing(4),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(6);

    if let Some(ref confirm) = editor.pending_confirm {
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
                        .on_press(MixingSessionEditorMessage::ConfirmCancel),
                    button(text("Continue").size(12))
                        .padding(Padding::new(3.0).left(10.0).right(10.0))
                        .on_press(MixingSessionEditorMessage::ConfirmContinue),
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

pub fn update_mixing_session_editor<M>(
    editor: &mut MixingSessionEditor<M>,
    ui_state: &mut MixingSessionEditorUiState,
    msg: &MixingSessionEditorMessage,
) -> MixingSessionEditorOutput<M>
where
    M: PaintMedium,
    MixingSession<M>: Serialize + DeserializeOwned,
{
    let output = match msg {
        MixingSessionEditorMessage::Toolbar(op) => {
            let act = editor.apply_toolbar_op(*op);
            if act != SessionAction::None {
                MixingSessionEditorOutput::Session(act)
            } else {
                MixingSessionEditorOutput::None
            }
        }
        MixingSessionEditorMessage::NotesChanged(s) => {
            editor.notes_entry.text = s.clone();
            MixingSessionEditorOutput::None
        }
        MixingSessionEditorMessage::List(l_msg) => {
            match update_mixture_list(&mut editor.mixture_list, &mut ui_state.list_popup, l_msg) {
                MixtureTableAction::Selected(id) => {
                    editor.status_message = format!("Selected '{id}'");
                    MixingSessionEditorOutput::None
                }
                MixtureTableAction::Activated(id) => {
                    if let Some(mix) = editor.mixture_list.mixture(&id).cloned() {
                        MixingSessionEditorOutput::EditMixture(mix)
                    } else {
                        MixingSessionEditorOutput::None
                    }
                }
                MixtureTableAction::Action(op, id) => {
                    if let Some(mix) = editor.apply_menu_action(op, &id) {
                        MixingSessionEditorOutput::EditMixture(mix)
                    } else {
                        MixingSessionEditorOutput::None
                    }
                }
                MixtureTableAction::None => MixingSessionEditorOutput::None,
            }
        }
        MixingSessionEditorMessage::ConfirmCancel => {
            editor.pending_confirm = None;
            MixingSessionEditorOutput::None
        }
        MixingSessionEditorMessage::ConfirmContinue => {
            if let Some(confirm) = editor.pending_confirm.take() {
                match confirm {
                    SessionConfirm::RemoveMixture(id) => {
                        editor.perform_remove_mixture(&id);
                        MixingSessionEditorOutput::None
                    }
                    SessionConfirm::ResetDiscardingSession => {
                        editor.unguarded_reset();
                        MixingSessionEditorOutput::None
                    }
                    SessionConfirm::LoadDiscardingSession => {
                        MixingSessionEditorOutput::Session(SessionAction::LoadRequested)
                    }
                }
            } else {
                MixingSessionEditorOutput::None
            }
        }
    };
    editor.sync_button_states();
    output
}
