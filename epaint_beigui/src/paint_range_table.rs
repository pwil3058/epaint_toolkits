// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cmp::Ordering;
use std::marker::PhantomData;

use colour_math::{ColourAttributes, fixed_denominator_rational_numbers::UFDRNum};
use colour_math_beigui::{ColourAttributeType, ColouredItemKey};

use epaint::paint::Paint;
use epaint::paint_medium::PaintMedium;
use epaint::paint_range::PaintRange;

use crate::menu::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Id,
    Name,
    Attribute(ColourAttributeType),
    Property(usize),
    Notes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaintTableAction<A> {
    None,
    Selected(ColouredItemKey),
    Activated(ColouredItemKey),
    Action(A, ColouredItemKey),
}

#[derive(Debug)]
pub struct PaintRangeTable<M: PaintMedium, A: Clone> {
    pub min_width: UFDRNum,
    pub paint_range: PaintRange<M>,
    pub attr_types: Vec<ColourAttributeType>,
    pub selected_key: Option<ColouredItemKey>,
    pub sort_column: SortColumn,
    pub sort_ascending: bool,
    pub context_menu: ContextMenu<A>,
}

impl<M: PaintMedium, A: Clone> PaintRangeTable<M, A> {
    pub fn builder() -> PaintRangeTableBuilder<M, A> {
        PaintRangeTableBuilder::default()
    }

    pub fn toggle_sort(&mut self, column: SortColumn) {
        if self.sort_column == column {
            self.sort_ascending = !self.sort_ascending;
        } else {
            self.sort_column = column;
            self.sort_ascending = true;
        }
    }

    pub fn sorted_paints(&self) -> Vec<&Paint<M>> {
        let mut paints: Vec<&Paint<M>> = self.paint_range.paints().collect();
        paints.sort_by(|a, b| {
            let ord = self.compare_paints(a, b);
            if self.sort_ascending {
                ord
            } else {
                ord.reverse()
            }
        });
        paints
    }

    pub fn remove_paint(&mut self, key: &ColouredItemKey) -> Option<Paint<M>> {
        let paint = self.paint_range.remove(key.id()).ok()?;
        if Some(key) == self.selected_key.as_ref() {
            self.selected_key = None;
        }
        Some(paint)
    }

    fn compare_paints(&self, a: &Paint<M>, b: &Paint<M>) -> Ordering {
        match self.sort_column {
            SortColumn::Id => a.id.cmp(&b.id),
            SortColumn::Name => a.name.cmp(&b.name).then_with(|| a.key().cmp(b.key())),
            SortColumn::Attribute(attr_type) => {
                Self::compare_attr(a, b, attr_type).then_with(|| a.key().cmp(b.key()))
            }
            SortColumn::Property(idx) => a
                .medium
                .cmp_property(&b.medium, idx)
                .then_with(|| a.key().cmp(b.key())),
            SortColumn::Notes => a.notes.cmp(&b.notes).then_with(|| a.key().cmp(b.key())),
        }
    }

    fn compare_attr(a: &Paint<M>, b: &Paint<M>, attr_type: ColourAttributeType) -> Ordering {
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
}

#[derive(Debug)]
pub struct PaintRangeTableBuilder<M: PaintMedium, A = ()> {
    min_width: UFDRNum,
    attr_types: Vec<ColourAttributeType>,
    context_menu: ContextMenu<A>,
    _medium: PhantomData<M>,
}

impl<M: PaintMedium, A> Default for PaintRangeTableBuilder<M, A> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: PaintMedium, A> PaintRangeTableBuilder<M, A> {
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

    pub fn build(&self, paint_range: PaintRange<M>) -> PaintRangeTable<M, A>
    where
        A: Clone,
    {
        PaintRangeTable {
            paint_range,
            min_width: self.min_width,
            attr_types: self.attr_types.clone(),
            sort_column: SortColumn::Id,
            sort_ascending: true,
            selected_key: None,
            context_menu: self.context_menu.clone(),
        }
    }
}
