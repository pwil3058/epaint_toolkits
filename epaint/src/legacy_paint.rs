// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use serde::{Deserialize, Serialize};
use serde_with::serde_as;

use colour_math::ScalarAttributeType;
use colour_math::{LightLevel, RGB};
use colour_math_beigui::{ColouredShape, MakeColouredShape, Shape};
use colour_math_derive::Colour;

use crate::properties::{Properties, Property};
use crate::{LabelText, PaintRangeId, TooltipText};

#[serde_as]
#[derive(Debug, Serialize, Deserialize, Colour, Clone)]
pub struct LegacyPaint {
    #[cfg(feature = "paints_have_ids")]
    pub id: String,
    pub name: String,
    #[serde_as(as = "serde_with::hex::Hex")]
    #[colour]
    pub colour: RGB<u8>,
    pub notes: String,
    pub properties: Properties,
}

impl LegacyPaint {
    #[cfg(feature = "paints_have_ids")]
    pub fn key(&self) -> &str {
        &self.id
    }

    #[cfg(not(feature = "paints_have_ids"))]
    pub fn key(&self) -> &str {
        &self.name
    }
}

impl MakeColouredShape for LegacyPaint {
    fn coloured_shape(&self) -> ColouredShape {
        let tooltip_text = self.tooltip_text();
        ColouredShape::new(&self.colour, self.key(), &tooltip_text, Shape::Square)
    }
}

impl TooltipText for LegacyPaint {
    fn tooltip_text(&self) -> String {
        let mut string = String::new();
        #[cfg(feature = "paints_have_ids")]
        {
            string.push_str(&self.id);
            string.push('\n');
        }
        string.push_str(&self.name);
        string.push('\n');
        string.push_str(&self.notes);
        string.push('\n');

        string
    }
}

impl PartialEq for LegacyPaint {
    fn eq(&self, other: &Self) -> bool {
        self.key() == other.key()
    }
}

impl Eq for LegacyPaint {}

impl PartialOrd for LegacyPaint {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for LegacyPaint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.key().cmp(other.key())
    }
}

#[derive(Serialize, Deserialize, Debug, Colour, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct LegacyRangePaint {
    pub key: String,
    #[colour]
    pub paint: LegacyPaint,
    pub series_id: PaintRangeId,
}

impl From<(&LegacyPaint, &PaintRangeId)> for LegacyRangePaint {
    fn from((paint, series_id): (&LegacyPaint, &PaintRangeId)) -> Self {
        let key = format!("{}::{}", paint.key(), series_id);
        Self {
            key,
            paint: paint.clone(),
            series_id: series_id.clone(),
        }
    }
}

impl LegacyRangePaint {
    pub fn key(&self) -> &str {
        &self.key
    }

    #[cfg(feature = "paints_have_ids")]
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

    pub fn properties(&self) -> impl Iterator<Item = Property> {
        self.paint.properties.iter()
    }

    pub fn series_id(&self) -> &PaintRangeId {
        &self.series_id
    }
}

impl MakeColouredShape for LegacyRangePaint {
    fn coloured_shape(&self) -> ColouredShape {
        let tooltip_text = self.tooltip_text();
        ColouredShape::new(&self.paint.colour, &self.key, &tooltip_text, Shape::Square)
    }
}

impl TooltipText for LegacyRangePaint {
    fn tooltip_text(&self) -> String {
        let mut string = String::new();
        #[cfg(feature = "paints_have_ids")]
        {
            string.push_str(&self.paint.id);
            string.push('\n');
        }
        string.push_str(&self.paint.name);
        string.push('\n');
        string.push_str(&self.paint.notes);
        string.push('\n');
        string.push_str(&self.series_id.range_name);
        string.push('\n');
        string.push_str(&self.series_id.proprietor);

        string
    }
}

impl LabelText for LegacyRangePaint {
    fn label_text(&self) -> String {
        format!("{}:{}", self.paint.name, self.series_id)
    }
}

impl From<LegacyRangePaint> for LegacyPaint {
    fn from(range_paint: LegacyRangePaint) -> Self {
        range_paint.paint.clone()
    }
}

#[cfg(test)]
mod paint_tests {
    use std::convert::From;

    use super::*;
    use colour_math::HueConstants;
    use colour_math::{HCV, IntoRGB};

    use crate::legacy_paint::LegacyPaint;
    use crate::properties::PropertyType;
    use crate::properties::*;
    use crate::*;

    #[test]
    fn test_paint_from() {
        let series_id = PaintRangeId {
            range_name: "name".to_string(),
            proprietor: "Proprieter".to_string(),
        };
        let target_paint = LegacyRangePaint {
            key: "Magenta::name:(Proprieter)".to_string(),
            paint: LegacyPaint {
                #[cfg(feature = "paints_have_ids")]
                id: "Magenta".to_string(),
                colour: HCV::MAGENTA.into_rgb(),
                name: "Magenta".to_string(),
                notes: "".to_string(),
                properties: Properties(vec![Property::from((PropertyType::Transparency, 1))]),
            },
            series_id: series_id.clone(),
        };
        let paint = LegacyPaint {
            #[cfg(feature = "paints_have_ids")]
            id: "Magenta".to_string(),
            colour: HCV::MAGENTA.into_rgb(),
            name: "Magenta".to_string(),
            notes: String::new(),
            properties: Properties(vec![Property::from((PropertyType::Transparency, 1))]),
        };
        let colln_paint: LegacyRangePaint = (&paint, &series_id).into();
        assert_eq!(colln_paint, target_paint);
    }

    #[test]
    fn test_paint_to_from() {
        let paint = LegacyPaint {
            #[cfg(feature = "paints_have_ids")]
            id: "red magenta".to_string(),
            colour: HCV::RED_MAGENTA.into_rgb(),
            name: "Red Magenta".to_string(),
            notes: "".to_string(),
            properties: Properties(vec![Property::from((PropertyType::Transparency, 2))]),
        };
        let series_id = PaintRangeId {
            range_name: "DS".to_string(),
            proprietor: "WC".to_string(),
        };
        let colln_paint: LegacyRangePaint = (&paint, &series_id).into();
        // assert_eq!(colln_paint.hcv(), HCV::RED_MAGENTA);
        assert_eq!(colln_paint.name(), "Red Magenta");
        assert_eq!(colln_paint.notes(), "");
        assert_eq!(colln_paint.series_id, series_id);
        assert_eq!(
            colln_paint.paint.properties,
            Properties(vec![Property::from((PropertyType::Transparency, 2))])
        );
        for (target, actual) in paint.properties.iter().zip(colln_paint.properties()) {
            assert_eq!(target, actual);
        }
        let recovered_paint_spec: LegacyPaint = colln_paint.into();
        assert_eq!(recovered_paint_spec, paint);
    }
}
