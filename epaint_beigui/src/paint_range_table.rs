// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cmp::Ordering;
use std::marker::PhantomData;

use colour_math::{ColourAttributes, fixed_denominator_rational_numbers::UFDRNum};
use colour_math_beigui::ColourAttributeType;

use epaint::new_paint::Paint;
use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortColumn {
    Id,
    Name,
    Attribute(ColourAttributeType),
    Property(usize),
    Notes,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaintTableAction {
    None,
    Selected(String),
    EditRequested(String),
    RemoveRequested(String),
}

#[derive(Debug)]
pub struct PaintRangeTable<M: PaintMedium> {
    pub width: UFDRNum,
    pub paint_range: PaintRange<M>,
    pub attr_types: Vec<ColourAttributeType>,
    pub selected_key: Option<String>,
    pub sort_column: SortColumn,
    pub sort_ascending: bool,
}

impl<M: PaintMedium> PaintRangeTable<M> {
    pub fn builder() -> PaintRangeTableBuilder<M> {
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

#[derive(Debug, Default)]
pub struct PaintRangeTableBuilder<M: PaintMedium> {
    width: Option<UFDRNum>,
    attr_types: Option<Vec<ColourAttributeType>>,
    phantom: PhantomData<M>,
}

impl<M: PaintMedium> PaintRangeTableBuilder<M> {
    pub fn width(&mut self, width: UFDRNum) -> &mut Self {
        self.width = Some(width);
        self
    }

    pub fn attr_types(&mut self, attr_types: &[ColourAttributeType]) -> &mut Self {
        self.attr_types = Some(attr_types.to_vec());
        self
    }

    pub fn build(&self, paint_range: PaintRange<M>) -> PaintRangeTable<M> {
        let width = self.width.unwrap_or(640u64.into());
        let attr_types = self.attr_types.clone().unwrap_or(vec![
            ColourAttributeType::Hue,
            ColourAttributeType::Value,
            ColourAttributeType::Chroma,
            ColourAttributeType::Warmth,
        ]);

        PaintRangeTable::<M> {
            width,
            paint_range,
            attr_types,
            selected_key: None,
            sort_column: SortColumn::Id,
            sort_ascending: true,
        }
    }
}
