// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::UFDRNum;
use colour_math_beigui::{ColourAttributeType, ColourEditor};

use epaint::{Paint, Properties, PropertyTypes};

use crate::{
    MaskedCondns, SAV_NAME_CHANGED, SAV_NAME_READY, SAV_NOTES_CHANGED, SAV_NOTES_READY, TextEntry,
};
#[cfg(feature = "paints_have_ids")]
use crate::{SAV_ID_CHANGED, SAV_ID_READY};

#[derive(Debug, Default, Clone, Copy)]
pub struct State(pub MaskedCondns);

impl State {
    pub fn update(&mut self, masked_condns: MaskedCondns) {
        self.0 |= masked_condns;
    }
}

#[derive(Debug)]
pub struct PaintEditor {
    current_paint: Option<Paint>,
    #[cfg(feature = "paints_have_ids")]
    id_entry: TextEntry,
    name_entry: TextEntry,
    notes_entry: TextEntry,
    properties: Properties,
    colour_editor: ColourEditor,
    current_state: State,
}

pub struct PaintEditorBuilder {
    attribute_types: Vec<ColourAttributeType>,
    property_types: PropertyTypes,
    colour_display_size: Option<(UFDRNum, UFDRNum)>,
}

impl PaintEditorBuilder {
    pub fn colour_display_size(&mut self, width: UFDRNum, height: UFDRNum) -> &mut Self {
        self.colour_display_size = Some((width, height));
        self
    }

    pub fn new(attribute_types: Vec<ColourAttributeType>, property_types: PropertyTypes) -> Self {
        Self {
            attribute_types,
            property_types,
            colour_display_size: None,
        }
    }

    pub fn build(&self) -> PaintEditor {
        let colour_editor = if let Some((width, height)) = self.colour_display_size {
            ColourEditor::builder()
                .collour_display_size(width, height)
                .attribute_types(&self.attribute_types)
                .build()
        } else {
            ColourEditor::builder()
                .attribute_types(&self.attribute_types)
                .build()
        };
        let properties = Properties::from(&self.property_types);
        #[cfg(feature = "paints_have_ids")]
        let id_entry = TextEntry::new("Id:", true, SAV_ID_READY, SAV_ID_CHANGED);
        let name_entry = TextEntry::new("Name:", true, SAV_NAME_READY, SAV_NAME_CHANGED);
        let notes_entry = TextEntry::new("Notes:", false, SAV_NOTES_READY, SAV_NOTES_CHANGED);

        PaintEditor {
            current_paint: None,
            #[cfg(feature = "paints_have_ids")]
            id_entry,
            name_entry,
            notes_entry,
            properties,
            colour_editor,
            current_state: State::default(),
        }
    }
}
