// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::{Colour, RGB, RGBConstants, UFDRNum};

use crate::{
    ColourAttributeType, ColourAttributesDisplay, ColourManipulator, Image, Point, RGBHexEntry,
    Size,
};

#[derive(Debug, Default)]
pub struct ColourEditor {
    pub colour: RGB<u8>,
    pub cads: ColourAttributesDisplay,
    pub rgb_hex_entry: RGBHexEntry,
    pub manipulator: ColourManipulator,
    pub auto_match_on_insert: bool,
    pub width: UFDRNum,
    default_colour: RGB<u8>,
}

impl ColourEditor {
    pub fn builder() -> ColourEditorBuilder {
        ColourEditorBuilder::default()
    }

    pub fn set_colour(&mut self, colour: &impl Colour) {
        self.colour = colour.into_rgb::<u8>();
        self.cads.set_colour(Some(colour));
        self.rgb_hex_entry.set_colour(colour);
        self.manipulator.set_colour(colour);
    }

    pub fn set_width(&mut self, width: UFDRNum) {
        self.cads.set_width(width);
        self.rgb_hex_entry.set_width(width);
        self.manipulator.set_width(width);
        self.width = width
    }

    pub fn insert_sample_image_at(&mut self, image: Image, centre: Point) {
        self.manipulator
            .colour_display
            .insert_image_at(image, centre);
        if self.auto_match_on_insert {
            self.auto_match_sample_rgb_average()
        }
    }

    pub fn has_samples(&self) -> bool {
        self.manipulator.has_samples()
    }

    pub fn auto_match_sample_rgb_average(&mut self) {
        if let Some(rgb) = self.manipulator.colour_display.average_sample_rgb() {
            self.set_colour(&rgb)
        }
    }

    pub fn reset(&mut self) {
        let colour = self.default_colour;
        self.set_colour(&colour)
    }
}

#[derive(Debug, Default)]
pub struct ColourEditorBuilder {
    default_colour: Option<RGB<u8>>,
    attribute_types: Option<Vec<ColourAttributeType>>,
    colour_display_size: Option<(UFDRNum, UFDRNum)>,
    attribute_display_size: Option<(UFDRNum, UFDRNum)>,
}

impl ColourEditorBuilder {
    pub fn initial_colour(&mut self, colour: &impl Colour) -> &mut Self {
        self.default_colour = Some(colour.into_rgb());
        self
    }

    pub fn attribute_types(&mut self, attribute_types: &[ColourAttributeType]) -> &mut Self {
        self.attribute_types = Some(attribute_types.to_vec());
        self
    }

    pub fn collour_display_size(&mut self, width: UFDRNum, height: UFDRNum) -> &mut Self {
        self.colour_display_size = Some((width, height));
        self
    }

    pub fn build(&self) -> ColourEditor {
        let default_colour = if let Some(colour) = self.default_colour {
            colour
        } else {
            RGB::<u8>::MEDIUM_GREY
        };

        let attribute_display_size = if let Some((width, height)) = self.attribute_display_size {
            Size { width, height }
        } else {
            Size {
                width: 400.0.into(),
                height: 34.0.into(),
            }
        };
        let mut width = attribute_display_size.width;

        let mut cads = if let Some(ref colour_attribute_types) = self.attribute_types {
            ColourAttributesDisplay::new(&colour_attribute_types, attribute_display_size)
        } else {
            ColourAttributesDisplay::new(
                &[
                    ColourAttributeType::Hue,
                    ColourAttributeType::Value,
                    ColourAttributeType::Chroma,
                ],
                attribute_display_size,
            )
        };

        if cads.width() > width {
            width = cads.width()
        }

        let mut rgb_hex_entry = RGBHexEntry::default();

        if rgb_hex_entry.width > width {
            width = rgb_hex_entry.width
        }

        let mut manipulator = if let Some((width, height)) = self.colour_display_size {
            ColourManipulator::builder()
                .colour_display_size(width, height)
                .build()
        } else {
            ColourManipulator::default()
        };

        if manipulator.width() > width {
            width = manipulator.width()
        }

        cads.set_width(width);
        rgb_hex_entry.set_width(width);
        manipulator.set_width(width);

        let mut colour_editor = ColourEditor {
            colour: default_colour,
            cads,
            rgb_hex_entry,
            manipulator,
            auto_match_on_insert: false,
            default_colour,
            width,
        };

        colour_editor.set_colour(&default_colour);

        colour_editor
    }
}
