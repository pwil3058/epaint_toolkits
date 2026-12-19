// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{Colour, RGB, RGBConstants, UFDRNum};

use crate::{ColourAttributeType, ColourManipulator, RGBHexEntry};

#[derive(Debug, Default)]
pub struct ColourEditor {
    pub colour: RGB<u8>,
    pub rgb_hex_entry: RGBHexEntry,
    pub manipulator: ColourManipulator,
    pub width: UFDRNum,
    default_colour: RGB<u8>,
}

impl ColourEditor {
    pub fn builder() -> ColourEditorBuilder {
        ColourEditorBuilder::default()
    }

    pub fn set_colour(&mut self, colour: &impl Colour) {
        self.colour = colour.into_rgb::<u8>();
        self.rgb_hex_entry.set_colour(colour);
        self.manipulator.set_colour(colour);
    }

    pub fn set_width(&mut self, width: UFDRNum) {
        self.rgb_hex_entry.set_width(width);
        self.manipulator.set_width(width);
        self.width = width;
    }

    pub fn reset(&mut self) {
        let colour = self.default_colour;
        self.set_colour(&colour);
    }
}

#[derive(Debug, Default)]
pub struct ColourEditorBuilder {
    default_colour: Option<RGB<u8>>,
    colour_display_size: Option<(UFDRNum, UFDRNum)>,
}

impl ColourEditorBuilder {
    pub fn initial_colour(&mut self, colour: &impl Colour) -> &mut Self {
        self.default_colour = Some(colour.into_rgb());
        self
    }

    pub fn attribute_types(&mut self, _attribute_types: &[ColourAttributeType]) -> &mut Self {
        self
    }

    pub fn collour_display_size(&mut self, width: UFDRNum, height: UFDRNum) -> &mut Self {
        self.colour_display_size = Some((width, height));
        self
    }

    pub fn build(&self) -> ColourEditor {
        let default_colour = self.default_colour.unwrap_or(RGB::<u8>::MEDIUM_GREY);
        let rgb_hex_entry = RGBHexEntry::default();
        let mut width = rgb_hex_entry.width;

        let manipulator = if let Some((w, h)) = self.colour_display_size {
            ColourManipulator::builder()
                .colour_display_size(w, h)
                .build()
        } else {
            ColourManipulator::default()
        };

        if manipulator.width() > width {
            width = manipulator.width();
        }

        let mut colour_editor = ColourEditor {
            colour: default_colour,
            rgb_hex_entry,
            manipulator,
            default_colour,
            width,
        };

        colour_editor.set_colour(&default_colour);
        colour_editor.set_width(width);

        colour_editor
    }
}
