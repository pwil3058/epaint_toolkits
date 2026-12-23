// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::UFDRNum;
use colour_math_beigui::{ColourAttributeType, ColourEditor};
use epaint::new_paint::Paint;
use epaint::paint_medium::PaintMedium;

use crate::{SAV_ID_READY, SAV_NAME_READY, State, TextEntry};

pub enum TakenPaint<M: PaintMedium> {
    New(Paint<M>),
    Edited {
        edited: Paint<M>,
        original: Paint<M>,
    },
}

#[derive(Debug)]
pub struct MediumEditor<M: PaintMedium> {
    pub medium: M,
    pub min_width: UFDRNum,
    pub max_prompt_chars: usize,
    pub max_variant_chars: usize,
}

impl<M: PaintMedium> MediumEditor<M> {
    pub fn new(medium: M) -> Self {
        let max_prompt_chars = M::PROPERTY_TYPES
            .iter()
            .map(|pt| pt.prompt().chars().count())
            .max()
            .unwrap_or(0);
        let max_variant_chars = M::PROPERTY_TYPES
            .iter()
            .flat_map(|pt| pt.variant_strings())
            .map(|s| s.chars().count())
            .max()
            .unwrap_or(0);

        // ~7.5px per character + ~44px for spacing & dropdown arrow button
        let min_width =
            UFDRNum::from(((max_prompt_chars + max_variant_chars) as f64 * 7.5 + 44.0) as u32);
        Self {
            medium,
            min_width,
            max_variant_chars,
            max_prompt_chars,
        }
    }

    pub fn set_min_width(&mut self, min_width: UFDRNum) {
        self.min_width = min_width;
    }
}

#[derive(Debug)]
pub struct PaintEditor<M: PaintMedium> {
    pub edited_paint: Option<Paint<M>>,
    pub id_entry: TextEntry,
    pub name_entry: TextEntry,
    pub notes_entry: TextEntry,
    pub medium_editor: MediumEditor<M>,
    pub colour_editor: ColourEditor,
    pub current_state: State,
    pub width: UFDRNum,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorIndicator {
    /// Not editing an existing paint and no unsaved changes
    Idle,
    /// Unsaved changes and ready to add/save
    ReadyWithChanges,
    /// Unsaved changes but missing required fields (ID / Name)
    IncompleteWithChanges,
    /// Editing an existing paint with no unsaved changes
    CleanEditing,
}

impl<M: PaintMedium> PaintEditor<M> {
    pub fn indicator(&self) -> EditorIndicator {
        if !self.is_editing() && !self.has_changes() {
            EditorIndicator::Idle
        } else if self.has_changes() {
            if self.is_ready() {
                EditorIndicator::ReadyWithChanges
            } else {
                EditorIndicator::IncompleteWithChanges
            }
        } else {
            EditorIndicator::CleanEditing
        }
    }
}

impl<M: PaintMedium> PaintEditor<M> {
    pub fn builder(attribute_types: &[ColourAttributeType]) -> PaintEditorBuilder<M> {
        PaintEditorBuilder::new(attribute_types)
    }

    pub fn set_width(&mut self, width: UFDRNum) {
        self.id_entry.set_min_width(width);
        self.name_entry.set_min_width(width);
        self.notes_entry.set_min_width(width);
        self.medium_editor.set_min_width(width);
        self.colour_editor.set_width(width);
        self.width = width;
    }

    pub fn take_paint(&mut self) -> Result<TakenPaint<M>, &'static str> {
        if !self.is_ready() {
            return Err("Paint not complete.");
        }
        let paint = Paint {
            id: self.id_entry.text.clone(),
            name: self.name_entry.text.clone(),
            notes: self.notes_entry.text.clone(),
            colour: self.colour_editor.colour,
            medium: self.medium_editor.medium.clone(),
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
        let mask = SAV_ID_READY | SAV_NAME_READY;
        (self.current_state.0 & mask) == mask
    }

    pub fn has_changes(&self) -> bool {
        (self.current_state.0 & crate::SAV_HAS_CHANGES) != 0
    }

    pub fn edit_paint(&mut self, paint: &Paint<M>) {
        self.edited_paint = Some(paint.clone());
        self.id_entry.text = paint.id.clone();
        self.name_entry.text = paint.name.clone();
        self.notes_entry.text = paint.notes.clone();
        self.medium_editor.medium = paint.medium.clone();
        self.colour_editor.set_colour(&paint.colour);
        self.current_state = State(SAV_NAME_READY | SAV_ID_READY);
    }

    pub fn reset(&mut self) {
        self.edited_paint = None;
        self.id_entry.reset();
        self.name_entry.reset();
        self.notes_entry.reset();
        self.medium_editor.medium = M::default();
        self.colour_editor.reset();
        self.current_state = State::default();
    }
}

pub struct PaintEditorBuilder<M: PaintMedium> {
    attribute_types: Vec<ColourAttributeType>,
    colour_display_size: Option<(UFDRNum, UFDRNum)>,
    _medium: std::marker::PhantomData<M>,
}

impl<M: PaintMedium> PaintEditorBuilder<M> {
    pub fn colour_display_size(&mut self, width: UFDRNum, height: UFDRNum) -> &mut Self {
        self.colour_display_size = Some((width, height));
        self
    }

    pub fn new(attribute_types: &[ColourAttributeType]) -> Self {
        Self {
            attribute_types: attribute_types.into(),
            colour_display_size: None,
            _medium: std::marker::PhantomData,
        }
    }

    pub fn build(&self) -> PaintEditor<M> {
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

        let id_entry = TextEntry::required("ID/Catalogue Number:");
        width = width.max(id_entry.min_width);

        let name_entry = TextEntry::required("Name:");
        width = width.max(name_entry.min_width);

        let notes_entry = TextEntry::optional("Notes:");
        width = width.max(notes_entry.min_width);

        let medium_editor = MediumEditor::new(M::default());
        width = width.max(medium_editor.min_width);

        let mut paint_editor = PaintEditor {
            edited_paint: None,
            id_entry,
            name_entry,
            notes_entry,
            medium_editor,
            colour_editor,
            current_state: State::default(),
            width,
        };

        paint_editor.set_width(width);

        paint_editor
    }
}
