// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::UFDRNum;
use colour_math_beigui::{ColourAttributeType, ColourEditor};

use epaint::{Paint, Properties, PropertyTypes};

use crate::{
    PropertiesEditor, SAV_NAME_CHANGED, SAV_NAME_READY, SAV_NOTES_CHANGED, SAV_NOTES_READY, State,
    TextEntry,
};
#[cfg(feature = "paints_have_ids")]
use crate::{SAV_ID_CHANGED, SAV_ID_READY};

pub enum TakenPaint {
    New(Paint),
    Edited { edited: Paint, original: Paint },
}

#[derive(Debug)]
pub struct PaintEditor {
    pub edited_paint: Option<Paint>,
    #[cfg(feature = "paints_have_ids")]
    pub id_entry: TextEntry,
    pub name_entry: TextEntry,
    pub notes_entry: TextEntry,
    pub properties_editor: PropertiesEditor,
    pub colour_editor: ColourEditor,
    pub current_state: State,
    pub width: UFDRNum,
}

impl PaintEditor {
    pub fn builder(
        attribute_types: &[ColourAttributeType],
        property_types: PropertyTypes,
    ) -> PaintEditorBuilder {
        PaintEditorBuilder::new(attribute_types, property_types)
    }

    pub fn set_width(&mut self, width: UFDRNum) {
        #[cfg(feature = "paints_have_ids")]
        self.id_entry.set_min_width(width);
        self.name_entry.set_min_width(width);
        self.notes_entry.set_min_width(width);
        self.properties_editor.set_min_width(width);
        self.colour_editor.set_width(width);
        self.width = width
    }

    pub fn take_paint(&mut self) -> Result<TakenPaint, &'static str> {
        #[cfg(feature = "paints_have_ids")]
        let ready = self.current_state.0 & (SAV_NAME_READY | SAV_ID_READY)
            == (SAV_NAME_READY | SAV_ID_READY);
        #[cfg(not(feature = "paints_have_ids"))]
        let ready = self.current_state.0 & SAV_NAME_READY == SAV_NAME_READY;
        if !ready {
            return Err("Paint not complete.");
        };
        #[cfg(feature = "paints_have_ids")]
        let id = self.id_entry.text.clone();
        let name = self.name_entry.text.clone();
        let notes = self.notes_entry.text.clone();
        let colour = self.colour_editor.colour;
        let properties = self.properties_editor.properties.clone();
        let paint = Paint {
            #[cfg(feature = "paints_have_ids")]
            id,
            name,
            notes,
            colour,
            properties,
        };
        let edited_paint = self.edited_paint.clone();
        self.edited_paint = Some(paint.clone());
        self.current_state.clear_change_states();
        if let Some(original) = edited_paint {
            Ok(TakenPaint::Edited {
                edited: paint,
                original,
            })
        } else {
            Ok(TakenPaint::New(paint))
        }
    }

    pub fn is_editing(&self) -> bool {
        self.edited_paint.is_some()
    }

    pub fn is_ready(&self) -> bool {
        #[cfg(feature = "paints_have_ids")]
        let mask = SAV_ID_READY | SAV_NAME_READY | SAV_NOTES_READY;
        #[cfg(not(feature = "paints_have_ids"))]
        let mask = SAV_NAME_READY | SAV_NOTES_READY;

        (self.current_state.0 & mask) == mask
    }

    pub fn has_changes(&self) -> bool {
        (self.current_state.0 & crate::SAV_HAS_CHANGES) != 0
    }

    pub fn edit_paint(&mut self, paint: &Paint) {
        self.edited_paint = Some(paint.clone());

        #[cfg(feature = "paints_have_ids")]
        {
            self.id_entry.text = paint.id.clone();
        }
        self.name_entry.text = paint.name.clone();
        self.notes_entry.text = paint.notes.clone();
        self.properties_editor.properties = paint.properties.clone();
        self.colour_editor.set_colour(&paint.colour);

        #[cfg(not(feature = "paints_have_ids"))]
        let condns = SAV_NAME_READY | SAV_NOTES_READY;
        #[cfg(feature = "paints_have_ids")]
        let condns = SAV_NAME_READY | SAV_NOTES_READY | SAV_ID_READY;
        self.current_state = State(condns);
    }

    pub fn reset(&mut self) {
        self.edited_paint = None;
        #[cfg(feature = "paints_have_ids")]
        self.id_entry.reset();
        self.name_entry.reset();
        self.notes_entry.reset();

        let prop_types = self.properties_editor.properties.property_types();
        self.properties_editor = PropertiesEditor::from(&prop_types);
        self.colour_editor.reset();

        self.current_state = State(SAV_NOTES_READY);
    }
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

    pub fn new(attribute_types: &[ColourAttributeType], property_types: PropertyTypes) -> Self {
        Self {
            attribute_types: attribute_types.into(),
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
        let mut width = colour_editor.width;
        let properties = PropertiesEditor::from(&self.property_types);
        if properties.min_width > width {
            width = properties.min_width
        }
        #[cfg(feature = "paints_have_ids")]
        let id_entry = TextEntry::required("Id:");
        #[cfg(feature = "paints_have_ids")]
        if id_entry.min_width > width {
            width = id_entry.min_width
        }
        let name_entry = TextEntry::required("Name:");
        if name_entry.min_width > width {
            width = name_entry.min_width
        }
        let notes_entry = TextEntry::optional("Notes:");
        if notes_entry.min_width > width {
            width = notes_entry.min_width
        }

        let mut paint_editor = PaintEditor {
            edited_paint: None,
            #[cfg(feature = "paints_have_ids")]
            id_entry,
            name_entry,
            notes_entry,
            properties_editor: properties,
            colour_editor,
            current_state: State::default(),
            width,
        };

        paint_editor.set_width(width);

        paint_editor
    }
}
