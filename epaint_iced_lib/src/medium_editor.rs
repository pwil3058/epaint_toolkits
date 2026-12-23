// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use epaint::Property;
use epaint::paint_medium::PaintMedium;
use epaint_beigui::{MediumEditor, property_changed_flag};
use iced::alignment::Horizontal;
use iced::widget::{column, container, pick_list, row, text};
use iced::{Alignment, Element, Length};

use crate::text_entry::LABEL_WIDTH;

#[derive(Debug, Clone)]
pub enum MediumEditorMessage {
    Selected(usize, &'static str),
}

pub fn view_medium_editor<'a, M: PaintMedium + 'a>(
    editor: &'a MediumEditor<M>,
) -> Element<'a, MediumEditorMessage> {
    let label_width = (editor.max_prompt_chars as f32 * 7.2).max(LABEL_WIDTH);
    let combo_width = (f32::from(editor.min_width) - label_width - 8.0).max(150.0);

    let mut rows = column![].spacing(2);
    for (idx, property) in editor.medium.properties().enumerate() {
        let prop_type = property.property_type();
        let options: Vec<&'static str> = prop_type.variant_strings().collect();

        let label = container(text(prop_type.prompt()).size(12))
            .width(Length::Fixed(label_width))
            .align_x(Horizontal::Right);

        let picker = pick_list(options, Some(property.value()), move |selected| {
            MediumEditorMessage::Selected(idx, selected)
        })
        .width(Length::Fixed(combo_width))
        .text_size(12)
        .padding([2, 6]);

        rows = rows.push(row![label, picker].spacing(8).align_y(Alignment::Center));
    }

    rows.into()
}

pub fn update_medium_editor<M: PaintMedium>(
    editor: &mut MediumEditor<M>,
    msg: &MediumEditorMessage,
) -> u64 {
    match msg {
        MediumEditorMessage::Selected(idx, val) => {
            if let Some(property) = editor.medium.properties_mut().nth(*idx)
                && property.value() != *val
            {
                let prop_type = property.property_type();
                *property = Property::from((prop_type, *val));
                property_changed_flag(prop_type)
            } else {
                0
            }
        }
    }
}
