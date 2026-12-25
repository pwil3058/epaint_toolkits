// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::marker::PhantomData;

use serde::{Serialize, de::DeserializeOwned};

use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math::{
    Colour, HCV, IntoHCV, RGB, RGBConstants, ScalarAttributeType, WeightedAverageMixer,
};
use colour_math_beigui::{ColourAttributeType, ColourAttributesDisplay, ColouredBlock};

use epaint::TooltipText;
use epaint::new_mixtures::{Mixture, MixtureBuilder};
use epaint::new_paint::RangePaint;
use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::{MediumMixer, PaintMedium};

use crate::{ManagerRole, PaintRangeManager, TextEntry};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteSlot<M: PaintMedium> {
    pub range_paint: RangePaint<M>,
    pub parts: u64,
}

impl<M: PaintMedium> PaletteSlot<M> {
    pub fn new(range_paint: RangePaint<M>, parts: u64) -> Self {
        Self { range_paint, parts }
    }

    pub fn colour_u8(&self) -> RGB<u8> {
        self.range_paint.colour()
    }

    pub fn tooltip_text(&self) -> String {
        format!("{} ({} parts)", self.range_paint.tooltip_text(), self.parts)
    }
}

#[derive(Debug)]
pub struct Palette<M: PaintMedium> {
    pub range_manager: PaintRangeManager<M>,
    pub manager_open: bool,
    pub slots: Vec<PaletteSlot<M>>,
    pub next_mix_num: u32,
    pub current_mix_id: String,
    pub name_entry: TextEntry,
    pub notes_entry: TextEntry,
    pub attributes_display: ColourAttributesDisplay,
    pub colour_display: ColouredBlock,
    pub mixed_colour: HCV,
    pub mixed_medium: M,
    pub has_active_mix: bool,
    pub width: UFDRNum,
    pub status_message: String,
}

impl<M: PaintMedium> Palette<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn builder() -> PaletteBuilder<M> {
        PaletteBuilder::default()
    }

    pub fn format_mix_id(num: u32) -> String {
        format!("Mix:{num:03}")
    }

    pub fn is_ready_to_save(&self) -> bool {
        self.has_active_mix && !self.name_entry.text.trim().is_empty()
    }

    pub fn set_target_colour(&mut self, colour: Option<&impl Colour>) {
        self.colour_display.set_target_colour(colour);
        self.attributes_display.set_target_colour(colour);
        self.range_manager.set_target_colour(colour);
    }

    pub fn set_target_from_samples(&mut self) -> bool {
        if let Some(avg) = self.colour_display.average_sample_rgb() {
            self.set_target_colour(Some(&avg));
            true
        } else {
            false
        }
    }

    pub fn clear_target(&mut self) {
        self.set_target_colour(Option::<&HCV>::None);
    }

    pub fn add_paint(&mut self, range_paint: RangePaint<M>) {
        if let Some(slot) = self
            .slots
            .iter_mut()
            .find(|s| s.range_paint.key() == range_paint.key())
        {
            slot.parts += 1;
        } else {
            self.slots.push(PaletteSlot::new(range_paint, 1));
        }
        self.recalculate();
    }

    pub fn incr_parts(&mut self, index: usize) {
        if let Some(slot) = self.slots.get_mut(index) {
            slot.parts += 1;
            self.recalculate();
        }
    }

    pub fn decr_parts(&mut self, index: usize) {
        if let Some(slot) = self.slots.get_mut(index)
            && slot.parts > 0
        {
            slot.parts -= 1;
            self.recalculate();
        }
    }

    pub fn remove_slot(&mut self, index: usize) {
        if index < self.slots.len() {
            self.slots.remove(index);
            self.recalculate();
        }
    }

    pub fn reset_mix(&mut self) {
        for slot in &mut self.slots {
            slot.parts = 0;
        }
        self.current_mix_id = Self::format_mix_id(self.next_mix_num);
        self.name_entry.reset();
        self.notes_entry.reset();
        self.recalculate();
    }

    pub fn recalculate(&mut self) {
        let mut colour_mixer = WeightedAverageMixer::new();
        let mut medium_mixer = MediumMixer::<M>::new();
        let mut total_parts = 0u64;

        for slot in &self.slots {
            if slot.parts > 0 {
                colour_mixer.add(&slot.range_paint.colour().into_hcv(), slot.parts);
                medium_mixer.add(slot.range_paint.medium(), slot.parts);
                total_parts += slot.parts;
            }
        }

        if total_parts > 0
            && let Some(mixed) = colour_mixer.mixed_colour()
        {
            self.mixed_colour = mixed;
            self.mixed_medium = medium_mixer.mixed_medium();
            self.has_active_mix = true;
        } else {
            self.mixed_colour = RGB::<u8>::WHITE.into_hcv();
            self.mixed_medium = M::default();
            self.has_active_mix = false;
        }

        self.colour_display.set_colour(&self.mixed_colour);
        self.attributes_display.set_colour(Some(&self.mixed_colour));
    }

    pub fn build_mixture(&self) -> Option<Mixture<M>> {
        if !self.is_ready_to_save() {
            return None;
        }
        let mut builder = MixtureBuilder::<M>::new(&self.current_mix_id);
        builder
            .name(self.name_entry.text.trim())
            .notes(self.notes_entry.text.trim())
            .targeted_colour(self.colour_display.target_colour.as_ref());

        let components: Vec<(RangePaint<M>, u64)> = self
            .slots
            .iter()
            .filter(|s| s.parts > 0)
            .map(|s| (s.range_paint.clone(), s.parts))
            .collect();
        builder.paint_components(components);
        builder.build()
    }
}

#[derive(Debug, Default)]
pub struct PaletteBuilder<M: PaintMedium> {
    manager_role: Option<ManagerRole>,
    table_width: Option<UFDRNum>,
    table_attr_types: Option<Vec<ColourAttributeType>>,
    wheel_attr_types: Option<Vec<ScalarAttributeType>>,
    display_attr_types: Option<Vec<ColourAttributeType>>,
    colour_display_size: Option<(UFDRNum, UFDRNum)>,
    _medium: PhantomData<M>,
}

impl<M: PaintMedium> PaletteBuilder<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn manager_role(&mut self, manager_role: ManagerRole) -> &mut Self {
        self.manager_role = Some(manager_role);
        self
    }

    pub fn table_width(&mut self, width: UFDRNum) -> &mut Self {
        self.table_width = Some(width);
        self
    }

    pub fn table_attr_types(&mut self, attr_types: &[ColourAttributeType]) -> &mut Self {
        self.table_attr_types = Some(attr_types.to_vec());
        self
    }

    pub fn wheel_attr_types(&mut self, attr_types: &[ScalarAttributeType]) -> &mut Self {
        self.wheel_attr_types = Some(attr_types.to_vec());
        self
    }

    pub fn display_attr_types(&mut self, attr_types: &[ColourAttributeType]) -> &mut Self {
        self.display_attr_types = Some(attr_types.to_vec());
        self
    }

    pub fn colour_display_size(&mut self, width: UFDRNum, height: UFDRNum) -> &mut Self {
        self.colour_display_size = Some((width, height));
        self
    }

    pub fn build(&self) -> Palette<M> {
        let mut mgr_builder = PaintRangeManager::builder();
        if let Some(manager_role) = self.manager_role {
            mgr_builder.manager_role(manager_role);
        }
        if let Some(w) = self.table_width {
            mgr_builder.table_width(w);
        }
        if let Some(ref attrs) = self.table_attr_types {
            mgr_builder.table_attr_types(attrs);
        }
        if let Some(ref attrs) = self.wheel_attr_types {
            mgr_builder.wheel_attr_types(attrs);
        }

        let mut block_builder = ColouredBlock::builder();
        let (bw, bh) = self
            .colour_display_size
            .unwrap_or((UFDRNum::from(240u32), UFDRNum::from(140u32)));
        block_builder.size(bw, bh);
        let colour_display = block_builder.build();

        let mut name_entry = TextEntry::required("Name/Description:");
        let mut notes_entry = TextEntry::optional("Notes:");
        let width = UFDRNum::from(340u32)
            .max(colour_display.size.width)
            .max(name_entry.min_width)
            .max(notes_entry.min_width);
        name_entry.set_min_width(width);
        notes_entry.set_min_width(width);

        let attributes_display = ColourAttributesDisplay::builder()
            .colour_attribute_types(self.display_attr_types.as_deref())
            .width(Some(width))
            .build();

        let mut palette = Palette {
            range_manager: mgr_builder.build(),
            manager_open: false,
            slots: Vec::new(),
            next_mix_num: 1,
            current_mix_id: Palette::<M>::format_mix_id(1),
            name_entry,
            notes_entry,
            attributes_display,
            colour_display,
            mixed_colour: RGB::<u8>::WHITE.into_hcv(),
            mixed_medium: M::default(),
            has_active_mix: false,
            width,
            status_message: String::new(),
        };
        palette.recalculate();
        palette
    }
}
