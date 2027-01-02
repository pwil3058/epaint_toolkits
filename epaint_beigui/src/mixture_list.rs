// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cmp::Ordering;
use std::marker::PhantomData;

use colour_math::{ColourAttributes, fixed_denominator_rational_numbers::UFDRNum};
use colour_math_beigui::{ColourAttributeType, ColouredItemKey};

use epaint::mixtures::Mixture;
use epaint::paint_medium::PaintMedium;

use crate::{ColouredItem, menu::*};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixtureSortColumn {
    Id,
    Name,
    Attribute(ColourAttributeType),
    Property(usize),
    Notes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixtureTableAction<A> {
    None,
    Selected(ColouredItemKey),
    Activated(ColouredItemKey),
    Action(A, ColouredItemKey),
}

#[derive(Debug)]
pub struct MixtureList<M: PaintMedium, A: Clone> {
    pub min_width: UFDRNum,
    pub mixtures: Vec<Mixture<M>>,
    pub attr_types: Vec<ColourAttributeType>,
    pub selected_key: Option<ColouredItemKey>,
    pub sort_column: MixtureSortColumn,
    pub sort_ascending: bool,
    pub context_menu: ContextMenu<A>,
}

impl<M: PaintMedium, A: Clone> MixtureList<M, A> {
    pub fn builder() -> MixtureListBuilder<M, A> {
        MixtureListBuilder::default()
    }

    pub fn toggle_sort(&mut self, column: MixtureSortColumn) {
        if self.sort_column == column {
            self.sort_ascending = !self.sort_ascending;
        } else {
            self.sort_column = column;
            self.sort_ascending = true;
        }
    }

    pub fn sorted_mixtures(&self) -> Vec<&Mixture<M>> {
        let mut mixtures: Vec<&Mixture<M>> = self.mixtures.iter().collect();
        mixtures.sort_by(|a, b| {
            let ord = self.compare_mixtures(a, b);
            if self.sort_ascending {
                ord
            } else {
                ord.reverse()
            }
        });
        mixtures
    }

    fn compare_mixtures(&self, a: &Mixture<M>, b: &Mixture<M>) -> Ordering {
        match self.sort_column {
            MixtureSortColumn::Id => a.id.cmp(&b.id),
            MixtureSortColumn::Name => a.name.cmp(&b.name).then_with(|| a.id.cmp(&b.id)),
            MixtureSortColumn::Attribute(attr_type) => {
                Self::compare_attr(a, b, attr_type).then_with(|| a.id.cmp(&b.id))
            }
            MixtureSortColumn::Property(idx) => a
                .medium
                .cmp_property(&b.medium, idx)
                .then_with(|| a.id.cmp(&b.id)),
            MixtureSortColumn::Notes => a.notes.cmp(&b.notes).then_with(|| a.id.cmp(&b.id)),
        }
    }

    fn compare_attr(a: &Mixture<M>, b: &Mixture<M>, attr_type: ColourAttributeType) -> Ordering {
        match attr_type {
            ColourAttributeType::Hue => {
                let ha = a.colour.hue().map(|h| h.angle());
                let hb = b.colour.hue().map(|h| h.angle());
                ha.cmp(&hb)
            }
            ColourAttributeType::Value => a.colour.value().cmp(&b.colour.value()),
            ColourAttributeType::Chroma => a.colour.chroma().cmp(&b.colour.chroma()),
            ColourAttributeType::Warmth => a.colour.warmth().cmp(&b.colour.warmth()),
            ColourAttributeType::Greyness => a.colour.greyness().cmp(&b.colour.greyness()),
        }
    }

    pub fn components_summary(mixture: &Mixture<M>) -> String {
        mixture
            .components
            .iter()
            .map(|(rp, parts)| format!("{parts}×{}", rp.paint.name))
            .collect::<Vec<_>>()
            .join(" + ")
    }

    pub fn add_mixture(&mut self, mixture: Mixture<M>) -> Option<Mixture<M>> {
        debug_assert!(self.is_sorted_unique());
        match self
            .mixtures
            .binary_search_by_key(&mixture.id(), |m| m.id())
        {
            Ok(index) => {
                self.mixtures.push(mixture);
                let old = self.mixtures.swap_remove(index);
                debug_assert!(self.is_sorted_unique());
                Some(old)
            }
            Err(index) => {
                self.mixtures.insert(index, mixture);
                None
            }
        }
    }

    pub fn remove_mixture(&mut self, key: &ColouredItemKey) -> Option<Mixture<M>> {
        debug_assert!(self.is_sorted_unique());
        let index = self
            .mixtures
            .binary_search_by_key(&key.id(), |m| m.id())
            .ok()?;
        let mixture = self.mixtures.remove(index);
        let needs_clearing = if let Some(selected_key) = &self.selected_key {
            selected_key == &mixture.coloured_item_key()
        } else {
            false
        };
        if needs_clearing {
            self.selected_key = None;
        }
        Some(mixture)
    }

    pub fn mixture(&self, id: &str) -> Option<&Mixture<M>> {
        debug_assert!(self.is_sorted_unique());
        let index = self.mixtures.binary_search_by_key(&id, |p| p.id()).ok()?;
        self.mixtures.get(index)
    }

    pub fn is_sorted_unique(&self) -> bool {
        self.mixtures
            .windows(2)
            .all(|pair| pair[0].id <= pair[1].id)
    }
}

#[derive(Debug)]
pub struct MixtureListBuilder<M: PaintMedium, A = ()> {
    min_width: UFDRNum,
    attr_types: Vec<ColourAttributeType>,
    context_menu: ContextMenu<A>,
    _medium: PhantomData<M>,
}

impl<M: PaintMedium, A> Default for MixtureListBuilder<M, A> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: PaintMedium, A> MixtureListBuilder<M, A> {
    pub fn new() -> Self {
        Self {
            min_width: UFDRNum::from(680u32),
            attr_types: vec![
                ColourAttributeType::Hue,
                ColourAttributeType::Value,
                ColourAttributeType::Chroma,
                ColourAttributeType::Warmth,
            ],
            context_menu: ContextMenu::default(),
            _medium: PhantomData,
        }
    }

    pub fn width(&mut self, width: UFDRNum) -> &mut Self {
        self.min_width = width;
        self
    }

    pub fn attr_types(&mut self, attr_types: &[ColourAttributeType]) -> &mut Self {
        self.attr_types = attr_types.to_vec();
        self
    }

    pub fn context_menu(&mut self, context_menu: ContextMenu<A>) -> &mut Self {
        self.context_menu = context_menu;
        self
    }

    pub fn build(&self) -> MixtureList<M, A>
    where
        A: Clone,
    {
        MixtureList {
            mixtures: Vec::new(),
            min_width: self.min_width,
            attr_types: self.attr_types.clone(),
            sort_column: MixtureSortColumn::Id,
            sort_ascending: true,
            selected_key: None,
            context_menu: self.context_menu.clone(),
        }
    }
}
