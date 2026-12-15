// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use epaint::{Properties, PropertyTypes};

#[derive(Debug)]
pub struct PropertiesEditor {
    pub min_width: UFDRNum,
    pub properties: Properties,
}

impl PropertiesEditor {
    pub fn set_min_width(&mut self, min_width: UFDRNum) {
        self.min_width = min_width;
    }
}

impl From<&PropertyTypes> for PropertiesEditor {
    fn from(property_types: &PropertyTypes) -> Self {
        let properties = Properties::from(property_types);
        let min_width = UFDRNum::from(240u64);
        PropertiesEditor {
            min_width,
            properties,
        }
    }
}
