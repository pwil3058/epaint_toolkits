// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::marker::PhantomData;

use colour_math::{RGB, RGBConstants};
use colour_math_beigui::{ColourAttributeType, ColourAttributesDisplay, ColouredBlock};

use epaint::{PaintMedium, new_mixtures::Mixture, new_paint::RangePaint};

use crate::{MixComponents, TextEntry};

#[derive(Debug)]
pub struct MixtureMaker<M: PaintMedium> {
    pub next_mix_num: u32,
    pub current_mix_id: String,
    pub name_entry: TextEntry,
    pub notes_entry: TextEntry,
    pub attributes_display: ColourAttributesDisplay,
    pub mixed_colour_display: ColouredBlock,
    pub mix_components: MixComponents<M>,
    pub target_rgb: Option<RGB<u8>>,
}

impl<M: PaintMedium> MixtureMaker<M> {
    pub fn builder() -> MixtureMakerBuilder<M> {
        MixtureMakerBuilder::default()
    }

    pub fn is_ready_to_save(&self) -> bool {
        self.mix_components.non_zero_component_count() > 1
            && !self.name_entry.text.trim().is_empty()
    }

    pub fn add_paint(&mut self, range_paint: &RangePaint<M>) {
        self.mix_components.add_paint(&range_paint);
    }

    pub fn mixture(&self) -> Option<Mixture<M>> {
        if !self.is_ready_to_save() {
            None
        } else {
            let gcd = self.mix_components.parts_gcd();
            let series_components: Vec<(RangePaint<M>, u64)> = self
                .mix_components
                .paint_contributions()
                .filter(|(_, parts)| parts > &0)
                .map(|(paint, parts)| (paint.clone(), parts / gcd))
                .collect();
            Mixture::builder(&self.current_mix_id)
                .name(&self.name_entry.text)
                .notes(&self.notes_entry.text)
                .paint_components(series_components)
                .targeted_colour(self.target_rgb.as_ref())
                .build()
        }
    }

    pub fn update_colour(&mut self) {
        let colour = if let Some(colour) = self.mix_components.current_colour() {
            colour
        } else {
            RGB::<u8>::MEDIUM_GREY
        };
        self.attributes_display.set_colour(Some(&colour));
        self.mixed_colour_display.set_colour(&colour);
    }
}

#[derive(Debug, Default)]
pub struct MixtureMakerBuilder<M: PaintMedium> {
    colour_attribute_types: Option<Vec<ColourAttributeType>>,
    phantom: PhantomData<M>,
}

impl<M: PaintMedium> MixtureMakerBuilder<M> {
    pub fn colour_attribute_types(
        &mut self,
        colour_attribute_types: &[ColourAttributeType],
    ) -> &mut Self {
        self.colour_attribute_types = Some(colour_attribute_types.to_vec());
        self
    }

    pub fn build(&self) -> MixtureMaker<M> {
        let mut attributes_display = ColourAttributesDisplay::builder()
            .colour_attribute_types(self.colour_attribute_types.as_deref())
            .build();
        let mut width = attributes_display.width();

        let mut mixed_colour_display = ColouredBlock::builder().build();
        width = width.max(mixed_colour_display.width());

        let mut name_entry = TextEntry::required("Name/Description:");
        width = width.max(name_entry.min_width);

        let mut notes_entry = TextEntry::optional("Notes:");
        width = width.max(notes_entry.min_width);

        attributes_display.set_width(width);
        mixed_colour_display.set_width(width);
        name_entry.set_min_width(width);
        notes_entry.set_min_width(width);

        let current_mix_id = format!("Mix:{:03}", 1);

        MixtureMaker::<M> {
            next_mix_num: 2,
            current_mix_id,
            name_entry,
            notes_entry,
            attributes_display,
            mixed_colour_display,
            mix_components: MixComponents::default(),
            target_rgb: None,
        }
    }
}
