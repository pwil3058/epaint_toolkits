// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{Colour, RGB};

use crate::{ColourAttributeType, ColourAttributesDisplay, ColourManipulator, RGBHexEntry, Size};

#[derive(Debug, Default)]
pub struct ColourEditor {
    pub colour: RGB<u8>,
    pub cads: ColourAttributesDisplay,
    pub rgb_hex_entry: RGBHexEntry,
    pub manipulator: ColourManipulator,
}

impl ColourEditor {
    pub fn new(colour_attribute_types: &[ColourAttributeType]) -> Self {
        let mut colour_editor = Self::default();
        colour_editor.cads = ColourAttributesDisplay::new(colour_attribute_types);
        colour_editor
    }

    pub fn set_colour(&mut self, colour: &impl Colour) {
        self.colour = colour.into_rgb::<u8>();
        self.cads.set_colour(Some(colour));
        self.rgb_hex_entry.set_colour(colour);
        self.manipulator.set_colour(colour);
    }
}
