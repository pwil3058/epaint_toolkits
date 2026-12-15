// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use epaint::Properties;

pub struct PropertiesDisplay {
    pub min_width: UFDRNum,
    pub properties: Properties,
}

impl PropertiesDisplay {
    pub fn set_min_width(&mut self, min_width: UFDRNum) {
        self.min_width = min_width;
    }
}
