// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::marker::PhantomData;

use colour_math::{RGB, RGBConstants};
use colour_math_beigui::{ColourAttributeType, ColourAttributesDisplay, ColouredBlock};

use epaint::{PaintMedium, mixtures::Mixture, paint::RangePaint};

use crate::{ButtonBar, ButtonItem, MixComponents, TextEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixtureMakerOp {
    SetTargetFromSamples,
    ClearTarget,
    TakeSample,
    ZeroParts,
    CommitMixture,
    ResetMixture,
    NormaliseParts,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixtureMakerAction<M: PaintMedium> {
    None,
    TargetChanged(Option<RGB<u8>>),
    PaintRemoved(RangePaint<M>),
    MixtureCommitted(Mixture<M>),
}

impl<M: PaintMedium> MixtureMaker<M> {
    pub fn apply_op(&mut self, op: MixtureMakerOp) -> MixtureMakerAction<M> {
        let action = match op {
            MixtureMakerOp::SetTargetFromSamples => {
                if let Some(avg) = self.mixed_colour_display.average_sample_rgb() {
                    self.target_rgb = Some(avg);
                    self.mixed_colour_display.set_target_colour(Some(&avg));
                    self.attributes_display.set_target_colour(Some(&avg));
                    MixtureMakerAction::TargetChanged(Some(avg))
                } else {
                    MixtureMakerAction::None
                }
            }
            MixtureMakerOp::ClearTarget => {
                self.target_rgb = None;
                self.mixed_colour_display
                    .set_target_colour(Option::<&RGB<u8>>::None);
                self.attributes_display
                    .set_target_colour(Option::<&RGB<u8>>::None);
                MixtureMakerAction::TargetChanged(None)
            }
            MixtureMakerOp::TakeSample => {
                self.mixed_colour_display.screen_sampler.start_selection();
                MixtureMakerAction::None
            }
            MixtureMakerOp::ZeroParts => {
                self.mix_components.zero_all_parts();
                self.update_colour();
                MixtureMakerAction::None
            }
            MixtureMakerOp::CommitMixture => {
                if let Some(mix) = self.mixture() {
                    if self.editing_mix_id.is_none() {
                        self.next_mix_num += 1;
                    }
                    self.reset_mixture();
                    MixtureMakerAction::MixtureCommitted(mix)
                } else {
                    MixtureMakerAction::None
                }
            }
            MixtureMakerOp::ResetMixture => {
                self.reset_mixture();
                MixtureMakerAction::None
            }
            MixtureMakerOp::NormaliseParts => {
                self.mix_components.normalize_parts();
                self.update_colour();
                MixtureMakerAction::None
            }
        };
        self.sync_button_states();
        action
    }
}

#[derive(Debug)]
pub struct MixtureMaker<M: PaintMedium> {
    pub next_mix_num: u32,
    pub editing_mix_id: Option<String>,
    pub current_mix_id: String,
    pub name_entry: TextEntry,
    pub notes_entry: TextEntry,
    pub attributes_display: ColourAttributesDisplay,
    pub mixed_colour_display: ColouredBlock,
    pub mix_components: MixComponents<M>,
    pub target_rgb: Option<RGB<u8>>,
    pub action_buttons: ButtonBar<MixtureMakerOp>,
    pub zero_parts_button: ButtonBar<MixtureMakerOp>,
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

    pub fn average_sample_rgb(&self) -> Option<RGB<u8>> {
        self.mixed_colour_display.average_sample_rgb()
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

    pub fn set_target_colour(&mut self, target_colour: Option<&RGB<u8>>) {
        self.target_rgb = target_colour.copied();
        self.mixed_colour_display.set_target_colour(target_colour);
        self.attributes_display.set_target_colour(target_colour);
    }

    pub fn sync_button_states(&mut self) {
        self.action_buttons.set_enabled(
            &MixtureMakerOp::SetTargetFromSamples,
            self.mixed_colour_display.has_samples(),
        );
        self.action_buttons
            .set_enabled(&MixtureMakerOp::ClearTarget, self.target_rgb.is_some());

        let is_editing = self.editing_mix_id.is_some();
        let can_commit = self.is_ready_to_save();
        if let Some(btn) = self
            .action_buttons
            .items
            .iter_mut()
            .find(|b| b.action == MixtureMakerOp::CommitMixture)
        {
            btn.label = Some(if is_editing {
                "Update Mixture"
            } else {
                "Save Mixture"
            });
            btn.enabled = can_commit;
        }

        let can_reset = is_editing
            || !self.name_entry.text.trim().is_empty()
            || !self.notes_entry.text.trim().is_empty()
            || self.mix_components.non_zero_component_count() > 0;
        self.action_buttons
            .set_enabled(&MixtureMakerOp::ResetMixture, can_reset);

        let has_components = !self.mix_components.mix_components.is_empty();
        self.zero_parts_button
            .set_enabled(&MixtureMakerOp::ZeroParts, has_components);
        self.zero_parts_button
            .set_enabled(&MixtureMakerOp::NormaliseParts, has_components);
    }

    pub fn load_mixture_for_edit(&mut self, mixture: &Mixture<M>) {
        self.editing_mix_id = Some(mixture.id.clone());
        self.current_mix_id = mixture.id.clone();
        self.name_entry.text = mixture.name.clone();
        self.notes_entry.text = mixture.notes.clone();
        self.target_rgb = mixture.targeted_colour;
        self.mixed_colour_display
            .set_target_colour(mixture.targeted_colour.as_ref());
        self.attributes_display
            .set_target_colour(mixture.targeted_colour.as_ref());

        self.mix_components.zero_all_parts();
        for (rp, parts) in &mixture.components {
            self.mix_components.add_paint(rp);
            if let Some(comp) = self
                .mix_components
                .mix_components
                .iter_mut()
                .find(|c| c.range_paint.key() == rp.key())
            {
                comp.parts = *parts;
            }
        }

        self.update_colour();
        self.sync_button_states();
    }

    pub fn reset_mixture(&mut self) {
        self.editing_mix_id = None;
        self.current_mix_id = format!("Mix:{:03}", self.next_mix_num);
        self.name_entry.text.clear();
        self.notes_entry.text.clear();
        self.mix_components.zero_all_parts();
        self.update_colour();
        self.sync_button_states();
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

        let mut action_buttons = ButtonBar::new();
        action_buttons
            .add_item(
                ButtonItem::builder(MixtureMakerOp::SetTargetFromSamples)
                    .label("Set Target from Samples")
                    .enabled(false)
                    .build(),
            )
            .add_item(
                ButtonItem::builder(MixtureMakerOp::ClearTarget)
                    .label("Clear Target")
                    .enabled(false)
                    .build(),
            )
            .add_item(
                ButtonItem::builder(MixtureMakerOp::TakeSample)
                    .label("Take Sample")
                    .build(),
            )
            .add_item(
                ButtonItem::builder(MixtureMakerOp::CommitMixture)
                    .label("Save Mixture")
                    .enabled(false)
                    .build(),
            )
            .add_item(
                ButtonItem::builder(MixtureMakerOp::ResetMixture)
                    .label("New / Reset")
                    .enabled(false)
                    .build(),
            );

        let mut zero_parts_button = ButtonBar::new();
        zero_parts_button
            .add_item(
                ButtonItem::builder(MixtureMakerOp::ZeroParts)
                    .label("Zero Parts")
                    .enabled(false)
                    .build(),
            )
            .add_item(
                ButtonItem::builder(MixtureMakerOp::NormaliseParts)
                    .label("Normalise Parts")
                    .enabled(false)
                    .build(),
            );

        MixtureMaker::<M> {
            next_mix_num: 2,
            current_mix_id,
            name_entry,
            notes_entry,
            attributes_display,
            mixed_colour_display,
            mix_components: MixComponents::default(),
            target_rgb: None,
            action_buttons,
            zero_parts_button,
            editing_mix_id: None,
        }
    }
}
