// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cmp::Ordering;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::properties::{
    Finish, Fluorescence, Granulation, Lightfastness, Luminescence, Metallicness, Opacity,
    Permanence, PropertyIfce, Staining, Transparency,
};

pub trait PaintMedium: Default + Serialize + Clone + Copy + PartialEq + Eq + fmt::Debug {
    const NAME: &'static str;
    const LIST_HEADERS: &'static [&'static str];

    fn abbrev_values(&self) -> Vec<&'static str>;
    fn full_values(&self) -> Vec<&'static str>;
    fn cmp_property(&self, other: &Self, index: usize) -> Ordering;
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct AllPropertiesMedium {
    pub transparency: Transparency,
    pub lightfastness: Lightfastness,
    pub permanence: Permanence,
    pub staining: Staining,
    pub granulation: Granulation,
    pub opacity: Opacity,
    pub finish: Finish,
    pub metallicness: Metallicness,
    pub fluorescence: Fluorescence,
    pub luminescence: Luminescence,
}

impl PaintMedium for AllPropertiesMedium {
    const NAME: &'static str = "All Properties Test";
    const LIST_HEADERS: &'static [&'static str] = &[
        Transparency::LIST_HEADER,
        Lightfastness::LIST_HEADER,
        Permanence::LIST_HEADER,
        Staining::LIST_HEADER,
        Granulation::LIST_HEADER,
        Opacity::LIST_HEADER,
        Finish::LIST_HEADER,
        Metallicness::LIST_HEADER,
        Fluorescence::LIST_HEADER,
        Luminescence::LIST_HEADER,
    ];

    fn abbrev_values(&self) -> Vec<&'static str> {
        vec![
            self.transparency.abbrev_value(),
            self.lightfastness.abbrev_value(),
            self.permanence.abbrev_value(),
            self.staining.abbrev_value(),
            self.granulation.abbrev_value(),
            self.opacity.abbrev_value(),
            self.finish.abbrev_value(),
            self.metallicness.abbrev_value(),
            self.fluorescence.abbrev_value(),
            self.luminescence.abbrev_value(),
        ]
    }

    fn full_values(&self) -> Vec<&'static str> {
        vec![
            self.transparency.value(),
            self.lightfastness.value(),
            self.permanence.value(),
            self.staining.value(),
            self.granulation.value(),
            self.opacity.value(),
            self.finish.value(),
            self.metallicness.value(),
            self.fluorescence.value(),
            self.luminescence.value(),
        ]
    }

    fn cmp_property(&self, other: &Self, index: usize) -> Ordering {
        match index {
            0 => self.transparency.cmp(&other.transparency),
            1 => self.lightfastness.cmp(&other.lightfastness),
            2 => self.permanence.cmp(&other.permanence),
            3 => self.staining.cmp(&other.staining),
            4 => self.granulation.cmp(&other.granulation),
            5 => self.opacity.cmp(&other.opacity),
            6 => self.finish.cmp(&other.finish),
            7 => self.metallicness.cmp(&other.metallicness),
            8 => self.fluorescence.cmp(&other.fluorescence),
            9 => self.luminescence.cmp(&other.luminescence),
            _ => Ordering::Equal,
        }
    }
}
