// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math_beigui::ColourAttributeType;

use epaint::{
    PaintMedium,
    new_mixtures::{MixingSession, Mixture},
};

use crate::TextEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MixtureSortColumn {
    #[default]
    Id,
    Name,
    Attribute(ColourAttributeType),
    Property(usize),
    Notes,
}

#[derive(Debug, Default)]
pub struct MixtureList<M: PaintMedium> {
    pub min_width: UFDRNum,
    pub attr_types: Vec<ColourAttributeType>,
    pub mixtures: Vec<Mixture<M>>,
    pub sort_column: MixtureSortColumn,
    pub sort_ascending: bool,
    pub selected_id: Option<String>,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixtureListAction {
    None,
    Selected(String),
    EditRequested(String),
    RemoveRequested(String),
    InspectComponents(String),
}

impl<M: PaintMedium> MixtureList<M> {
    pub fn toggle_sort(&mut self, col: MixtureSortColumn) {
        if self.sort_column == col {
            self.sort_ascending = !self.sort_ascending;
        } else {
            self.sort_column = col;
            self.sort_ascending = true;
        }
    }

    pub fn add_mixture(&mut self, mixture: Mixture<M>) -> Option<Mixture<M>> {
        if let Some(pos) = self.mixtures.iter().position(|m| m.id == mixture.id) {
            Some(std::mem::replace(&mut self.mixtures[pos], mixture))
        } else {
            self.mixtures.push(mixture);
            self.mixtures.sort_by(|a, b| a.id.cmp(&b.id));
            None
        }
    }

    pub fn remove_mixture(&mut self, id: &str) -> Option<Mixture<M>> {
        let pos = self.mixtures.iter().position(|m| m.id == id)?;
        if self.selected_id.as_deref() == Some(id) {
            self.selected_id = None;
        }
        Some(self.mixtures.remove(pos))
    }

    pub fn mixture(&self, id: &str) -> Option<&Mixture<M>> {
        self.mixtures.iter().find(|m| m.id == id)
    }

    pub fn sorted_mixtures(&self) -> Vec<&Mixture<M>> {
        use colour_math::ColourAttributes;
        let mut items: Vec<&Mixture<M>> = self.mixtures.iter().collect();
        items.sort_by(|a, b| {
            let ord = match self.sort_column {
                MixtureSortColumn::Id => a.id.cmp(&b.id),
                MixtureSortColumn::Name => a.name.cmp(&b.name),
                MixtureSortColumn::Attribute(attr) => match attr {
                    ColourAttributeType::Hue => a.colour.hue_angle().cmp(&b.colour.hue_angle()),
                    ColourAttributeType::Value => a.colour.value().cmp(&b.colour.value()),
                    ColourAttributeType::Chroma => a.colour.chroma().cmp(&b.colour.chroma()),
                    ColourAttributeType::Warmth => a.colour.warmth().cmp(&b.colour.warmth()),
                    ColourAttributeType::Greyness => a.colour.greyness().cmp(&b.colour.greyness()),
                },
                MixtureSortColumn::Property(idx) => a.medium.cmp_property(&b.medium, idx),
                MixtureSortColumn::Notes => a.notes.cmp(&b.notes),
            };
            if self.sort_ascending {
                ord
            } else {
                ord.reverse()
            }
        });
        items
    }
}

#[derive(Debug, Default)]
pub struct MixingSessionEditor<M: PaintMedium> {
    pub notes: TextEntry,
    pub mixtures: MixtureList<M>,
}

impl<M: PaintMedium> MixingSessionEditor<M> {
    pub fn mixing_session(&self) -> MixingSession<M> {
        MixingSession::<M> {
            notes: self.notes.text.clone(),
            mixtures: self.mixtures.mixtures.clone(),
        }
    }
}
