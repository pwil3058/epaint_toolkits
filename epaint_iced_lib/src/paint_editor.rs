// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_iced_lib::{
    ColourEditorMessage, ColourEditorUiState, update_colour_editor, view_colour_editor,
};
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{
    MaskedCondns, PaintEditor, SAV_ID_CHANGED, SAV_ID_READY, SAV_NAME_CHANGED, SAV_NAME_READY,
    SAV_NOTES_CHANGED, SAV_RGB_CHANGED,
};
use iced::widget::{column, container, rule, space};
use iced::{Color, Element, Length};

use crate::medium_editor::IcedMediumEditor;
use crate::text_entry::view_text_entry;

#[derive(Debug, Clone)]
pub enum PaintEditorMessage<M: IcedMediumEditor> {
    IdChanged(String),
    NameChanged(String),
    NotesChanged(String),
    Medium(M::Message),
    Colour(ColourEditorMessage),
}

#[derive(Debug, Default, Clone)]
pub struct PaintEditorUiState {
    pub editor_ui: ColourEditorUiState,
}

pub fn view_paint_editor<'a, M>(
    editor: &'a PaintEditor<M>,
    ui_state: &'a PaintEditorUiState,
) -> Element<'a, PaintEditorMessage<M>>
where
    M: PaintMedium + IcedMediumEditor + 'a,
{
    let width = f32::from(editor.width);

    let ready_color = if editor.is_ready() {
        Color::from_rgb8(0x2E, 0xCC, 0x71)
    } else {
        Color::from_rgb8(0xF1, 0xC4, 0x0F)
    };
    let ready_bar = container(space())
        .width(Length::Fixed(width))
        .height(Length::Fixed(4.0))
        .style(move |_| container::Style {
            background: Some(ready_color.into()),
            ..container::Style::default()
        });

    let dirty_ready = editor.is_ready() && editor.has_changes();
    let dirty_bar = container(space())
        .width(Length::Fixed(width))
        .height(Length::Fixed(4.0))
        .style(move |_| container::Style {
            background: if dirty_ready {
                Some(Color::from_rgb8(0xE7, 0x4C, 0x3C).into())
            } else {
                None
            },
            ..container::Style::default()
        });

    column![
        view_text_entry(&editor.id_entry, PaintEditorMessage::IdChanged),
        view_text_entry(&editor.name_entry, PaintEditorMessage::NameChanged),
        view_text_entry(&editor.notes_entry, PaintEditorMessage::NotesChanged),
        rule::horizontal(1),
        M::view_medium(&editor.medium_editor).map(PaintEditorMessage::Medium),
        rule::horizontal(1),
        view_colour_editor(&editor.colour_editor, &ui_state.editor_ui)
            .map(PaintEditorMessage::Colour),
        ready_bar,
        dirty_bar,
    ]
    .width(Length::Fixed(width))
    .spacing(3)
    .into()
}

pub fn update_paint_editor<M>(
    editor: &mut PaintEditor<M>,
    ui_state: &mut PaintEditorUiState,
    msg: &PaintEditorMessage<M>,
) where
    M: PaintMedium + IcedMediumEditor,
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
            let flags = M::update_medium(&mut editor.medium_editor, m_msg);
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
