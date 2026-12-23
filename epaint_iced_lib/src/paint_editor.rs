// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_iced_lib::{
    ColourEditorMessage, ColourEditorUiState, update_colour_editor, view_colour_editor,
};
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{
    EditorIndicator, MaskedCondns, PaintEditor, SAV_ID_CHANGED, SAV_ID_READY, SAV_NAME_CHANGED,
    SAV_NAME_READY, SAV_NOTES_CHANGED, SAV_RGB_CHANGED,
};
use iced::widget::{column, container, rule, space};
use iced::{Color, Element, Length};

use crate::medium_editor::MediumEditorMessage;
use crate::text_entry::view_text_entry;
use crate::{update_medium_editor, view_medium_editor};

#[derive(Debug, Clone)]
pub enum PaintEditorMessage {
    IdChanged(String),
    NameChanged(String),
    NotesChanged(String),
    Medium(MediumEditorMessage),
    Colour(ColourEditorMessage),
}

#[derive(Debug, Default, Clone)]
pub struct PaintEditorUiState {
    pub editor_ui: ColourEditorUiState,
}

pub fn view_paint_editor<'a, M>(
    editor: &'a PaintEditor<M>,
    ui_state: &'a PaintEditorUiState,
) -> Element<'a, PaintEditorMessage>
where
    M: PaintMedium + 'a,
{
    let width = f32::from(editor.width);

    let (bar_color, bar_tip) = match editor.indicator() {
        EditorIndicator::Idle => (Color::BLACK, "Idle: no paint loaded and no unsaved changes"),
        EditorIndicator::ReadyWithChanges => (
            Color::from_rgb8(0xF1, 0xC4, 0x0F),
            "Ready: unsaved changes can be added/saved",
        ),
        EditorIndicator::IncompleteWithChanges => (
            Color::from_rgb8(0xE7, 0x4C, 0x3C),
            "Incomplete: ID and Name are required before saving",
        ),
        EditorIndicator::CleanEditing => (
            Color::from_rgb8(0x2E, 0xCC, 0x71),
            "Editing: paint loaded with no unsaved changes",
        ),
    };

    let status_bar = iced::widget::tooltip(
        container(space())
            .width(Length::Fixed(width))
            .height(Length::Fixed(6.0))
            .style(move |_| container::Style {
                background: Some(bar_color.into()),
                border: iced::Border {
                    radius: 2.0.into(),
                    ..iced::Border::default()
                },
                ..container::Style::default()
            }),
        container(iced::widget::text(bar_tip).size(12))
            .padding([4, 8])
            .style(|theme: &iced::Theme| {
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
            }),
        iced::widget::tooltip::Position::Top,
    );

    column![
        view_text_entry(&editor.id_entry, PaintEditorMessage::IdChanged),
        view_text_entry(&editor.name_entry, PaintEditorMessage::NameChanged),
        view_text_entry(&editor.notes_entry, PaintEditorMessage::NotesChanged),
        rule::horizontal(1),
        view_medium_editor(&editor.medium_editor).map(PaintEditorMessage::Medium),
        rule::horizontal(1),
        view_colour_editor(&editor.colour_editor, &ui_state.editor_ui)
            .map(PaintEditorMessage::Colour),
        status_bar,
    ]
    .width(Length::Fixed(width))
    .spacing(3)
    .into()
}

pub fn update_paint_editor<M>(
    editor: &mut PaintEditor<M>,
    ui_state: &mut PaintEditorUiState,
    msg: &PaintEditorMessage,
) where
    M: PaintMedium,
{
    match msg {
        PaintEditorMessage::IdChanged(text) => {
            if editor.id_entry.text != *text {
                editor.id_entry.text = text.clone();
                let condns = SAV_ID_CHANGED
                    | if editor.id_entry.is_ready() {
                        SAV_ID_READY
                    } else {
                        0
                    };
                editor.current_state.merge(MaskedCondns {
                    condns,
                    mask: SAV_ID_READY | SAV_ID_CHANGED,
                });
            }
        }
        PaintEditorMessage::NameChanged(text) => {
            if editor.name_entry.text != *text {
                editor.name_entry.text = text.clone();
                let condns = SAV_NAME_CHANGED
                    | if editor.name_entry.is_ready() {
                        SAV_NAME_READY
                    } else {
                        0
                    };
                editor.current_state.merge(MaskedCondns {
                    condns,
                    mask: SAV_NAME_READY | SAV_NAME_CHANGED,
                });
            }
        }
        PaintEditorMessage::NotesChanged(text) => {
            if editor.notes_entry.text != *text {
                editor.notes_entry.text = text.clone();
                editor.current_state.merge(MaskedCondns {
                    condns: SAV_NOTES_CHANGED,
                    mask: SAV_NOTES_CHANGED,
                });
            }
        }
        PaintEditorMessage::Medium(m_msg) => {
            let flags = update_medium_editor(&mut editor.medium_editor, m_msg);
            if flags != 0 {
                editor.current_state.merge(MaskedCondns {
                    condns: flags,
                    mask: flags,
                });
            }
        }
        PaintEditorMessage::Colour(c_msg) => {
            if update_colour_editor(&mut editor.colour_editor, &mut ui_state.editor_ui, c_msg) {
                editor.current_state.merge(MaskedCondns {
                    condns: SAV_RGB_CHANGED,
                    mask: SAV_RGB_CHANGED,
                });
            }
        }
    }
}
