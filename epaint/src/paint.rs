// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use serde::{Deserialize, Serialize};
use serde_with::serde_as;

use colour_math::ScalarAttributeType;
use colour_math::{LightLevel, RGB};
use colour_math_beigui::{ColouredShape, MakeColouredShape, Shape};
use colour_math_derive::Colour;

use crate::paint_medium::PaintMedium;
use crate::{LabelText, PaintRangeId, TooltipText};

#[serde_as]
#[derive(Debug, Serialize, Deserialize, Colour, Clone, Hash)]
pub struct Paint<M: PaintMedium> {
    pub id: String,
    pub name: String,
    #[serde_as(as = "serde_with::hex::Hex")]
    #[colour]
    pub colour: RGB<u8>,
    pub notes: String,
    pub medium: M,
}

impl<M: PaintMedium> Paint<M> {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        colour: RGB<u8>,
        notes: impl Into<String>,
        medium: M,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            colour,
            notes: notes.into(),
            medium,
        }
    }

    pub fn key(&self) -> &str {
        &self.id
    }
}

impl<M: PaintMedium> MakeColouredShape for Paint<M> {
    fn coloured_shape(&self) -> ColouredShape {
        let tooltip_text = self.tooltip_text();
        ColouredShape::new(&self.colour, self.key(), &tooltip_text, Shape::Square)
    }
}

impl<M: PaintMedium> TooltipText for Paint<M> {
    fn tooltip_text(&self) -> String {
        let mut string = format!("{}\n{}", self.id, self.name);
        if !self.notes.is_empty() {
            string.push('\n');
            string.push_str(&self.notes);
        }
        string
    }
}

impl<M: PaintMedium> PartialEq for Paint<M> {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl<M: PaintMedium> Eq for Paint<M> {}

impl<M: PaintMedium> PartialOrd for Paint<M> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<M: PaintMedium> Ord for Paint<M> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.key().cmp(other.key())
    }
}

#[derive(Serialize, Deserialize, Debug, Colour, Clone, Hash)]
pub struct RangePaint<M: PaintMedium> {
    pub key: String,
    #[colour]
    pub paint: Paint<M>,
    pub series_id: PaintRangeId,
}

impl<M: PaintMedium> PartialEq for RangePaint<M> {
    fn eq(&self, other: &Self) -> bool {
        self.key.eq(&other.key)
    }
}

impl<M: PaintMedium> Eq for RangePaint<M> {}

impl<M: PaintMedium> Ord for RangePaint<M> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.key.cmp(&other.key)
    }
}

impl<M: PaintMedium> PartialOrd for RangePaint<M> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(&other))
    }
}

impl<M: PaintMedium> From<(&Paint<M>, &PaintRangeId)> for RangePaint<M> {
    fn from((paint, series_id): (&Paint<M>, &PaintRangeId)) -> Self {
        let key = format!("{}::{}", paint.key(), series_id);
        Self {
            key,
            paint: paint.clone(),
            series_id: series_id.clone(),
        }
    }
}

impl<M: PaintMedium> RangePaint<M> {
    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn id(&self) -> &str {
        &self.paint.id
    }

    pub fn name(&self) -> &str {
        &self.paint.name
    }

    pub fn notes(&self) -> &str {
        &self.paint.notes
    }

    pub fn colour(&self) -> RGB<u8> {
        self.paint.colour
    }

    pub fn medium(&self) -> &M {
        &self.paint.medium
    }

    pub fn series_id(&self) -> &PaintRangeId {
        &self.series_id
    }
}

impl<M: PaintMedium> MakeColouredShape for RangePaint<M> {
    fn coloured_shape(&self) -> ColouredShape {
        let tooltip_text = self.tooltip_text();
        ColouredShape::new(&self.paint.colour, &self.key, &tooltip_text, Shape::Square)
    }
}

impl<M: PaintMedium> TooltipText for RangePaint<M> {
    fn tooltip_text(&self) -> String {
        let mut string = format!("{}\n{}", self.paint.id, self.paint.name);
        if !self.paint.notes.is_empty() {
            string.push('\n');
            string.push_str(&self.paint.notes);
        }
        string.push('\n');
        string.push_str(&self.series_id.range_name);
        string.push('\n');
        string.push_str(&self.series_id.proprietor);
        string.push('\n');
        string.push_str(M::NAME);
        string
    }
}

impl<M: PaintMedium> LabelText for RangePaint<M> {
    fn label_text(&self) -> String {
        format!("{}:{}", self.paint.name, self.series_id)
    }
}

impl<M: PaintMedium> From<RangePaint<M>> for Paint<M> {
    fn from(range_paint: RangePaint<M>) -> Self {
        range_paint.paint
    }
}
