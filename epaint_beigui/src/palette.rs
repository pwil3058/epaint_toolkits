// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::marker::PhantomData;

use serde::{Serialize, de::DeserializeOwned};

use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math::{Colour, RGB, ScalarAttributeType};
use colour_math_beigui::ColourAttributeType;

use epaint::mixtures::{MixingSession, Mixture};
use epaint::paint::RangePaint;
use epaint::paint_medium::PaintMedium;
use epaint::paint_range::PaintRange;

use crate::{
    MakeColouredShape, MixingSessionEditor, MixtureHueWheel, MixtureMaker, PaintRangeManager,
    SessionAction,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaletteAction {
    None,
    LoadRangeRequested,
    LoadSessionRequested,
    SaveSessionAsRequested,
}

impl From<SessionAction> for PaletteAction {
    fn from(action: SessionAction) -> Self {
        match action {
            SessionAction::None => PaletteAction::None,
            SessionAction::LoadRequested => PaletteAction::LoadSessionRequested,
            SessionAction::SaveAsRequested => PaletteAction::SaveSessionAsRequested,
        }
    }
}

#[derive(Debug)]
pub struct Palette<M: PaintMedium> {
    pub range_manager: PaintRangeManager<M>,
    pub manager_open: bool,
    pub mixture_maker: MixtureMaker<M>,
    pub session_editor: MixingSessionEditor<M>,
    pub status_message: String,
    pub hue_wheel: MixtureHueWheel,
    pub inspected_mixtures: Vec<Mixture<M>>,
}

impl<M: PaintMedium> Palette<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
    MixingSession<M>: Serialize + DeserializeOwned,
{
    pub fn builder() -> PaletteBuilder<M> {
        PaletteBuilder::default()
    }

    pub fn add_paint(&mut self, range_paint: &RangePaint<M>) {
        self.mixture_maker.add_paint(range_paint);
        self.hue_wheel.wheel.add_item(range_paint.coloured_shape());
        self.mixture_maker.sync_button_states();
    }

    pub fn remove_paint(&mut self, range_paint: &RangePaint<M>) {
        if self
            .mixture_maker
            .mix_components
            .remove_paint(range_paint.id())
            .is_some()
        {
            self.mixture_maker.update_colour();
        }
        self.hue_wheel
            .wheel
            .remove_item(&range_paint.coloured_shape_key());
        self.mixture_maker.sync_button_states();
    }

    pub fn set_target_colour(&mut self, colour: Option<&impl Colour>) {
        let rgb = colour.map(|c| c.into_rgb::<u8>());
        self.mixture_maker.target_rgb = rgb;
        self.mixture_maker
            .mixed_colour_display
            .set_target_colour(rgb.as_ref());
        self.mixture_maker
            .attributes_display
            .set_target_colour(rgb.as_ref());
        self.range_manager.set_target_colour(rgb.as_ref());
        self.hue_wheel.set_target_colour(rgb.as_ref());
        self.mixture_maker.sync_button_states();
    }

    pub fn commit_mixture(&mut self, mixture: Mixture<M>) {
        self.hue_wheel
            .wheel
            .remove_item(&mixture.coloured_shape_key());
        self.hue_wheel.wheel.set_target_colour(None::<&RGB<u8>>);
        self.hue_wheel.wheel.add_item(mixture.coloured_shape());
        if let Some(targeted_colour) = mixture.targeted_colour {
            self.hue_wheel
                .wheel
                .set_target_colour(Some(&targeted_colour));
        }
        self.session_editor.add_or_update_mixture(mixture);
    }

    pub fn edit_mixture(&mut self, mixture: &Mixture<M>) {
        for (rp, _) in &mixture.components {
            self.hue_wheel.wheel.add_item(rp.coloured_shape());
        }
        self.mixture_maker.load_mixture_for_edit(mixture);
        self.set_target_colour(mixture.targeted_colour.as_ref());
    }

    pub fn remove_mixture_from_wheel(&mut self, mixture: &Mixture<M>) {
        if self
            .session_editor
            .mixture_list
            .mixture(mixture.id())
            .is_some()
        {
            self.hue_wheel.wheel.set_target_colour(None::<&RGB<u8>>);
        }
        self.hue_wheel
            .wheel
            .remove_item(&mixture.coloured_shape_key());
    }

    pub fn sync_hue_wheel_from_session(&mut self) {
        self.hue_wheel.wheel.remove_all();
        for rp in self.session_editor.to_mixing_session().series_paints() {
            self.add_paint(&rp);
        }
        for mix in &self.session_editor.mixture_list.mixtures {
            self.hue_wheel.wheel.add_item(mix.coloured_shape());
            if let Some(targeted_colour) = mix.targeted_colour {
                self.hue_wheel
                    .wheel
                    .set_target_colour(Some(&targeted_colour));
            }
        }
        self.inspected_mixtures
            .retain(|m| self.session_editor.mixture_list.mixture(&m.id).is_some());
    }

    pub fn inspect_mixture(&mut self, id: &str) {
        if let Some(mix) = self.session_editor.mixture_list.mixture(id).cloned() {
            if let Some(existing) = self.inspected_mixtures.iter_mut().find(|m| m.id == mix.id) {
                *existing = mix;
            } else {
                self.inspected_mixtures.push(mix);
            }
        }
    }

    pub fn close_inspected_mixture(&mut self, id: &str) {
        self.inspected_mixtures.retain(|m| m.id != id);
    }
}

#[derive(Debug, Default)]
pub struct PaletteBuilder<M: PaintMedium> {
    table_width: Option<UFDRNum>,
    table_attr_types: Option<Vec<ColourAttributeType>>,
    wheel_attr_types: Option<Vec<ScalarAttributeType>>,
    display_attr_types: Option<Vec<ColourAttributeType>>,
    _medium: PhantomData<M>,
}

impl<M: PaintMedium> PaletteBuilder<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
    MixingSession<M>: Serialize + DeserializeOwned,
{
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

    pub fn build(&self) -> Palette<M> {
        let mut mgr_builder = PaintRangeManager::builder();
        if let Some(w) = self.table_width {
            mgr_builder.table_width(w);
        }
        if let Some(ref attrs) = self.table_attr_types {
            mgr_builder.table_attr_types(attrs);
        }
        if let Some(ref attrs) = self.wheel_attr_types {
            mgr_builder.wheel_attr_types(attrs);
        }

        let mut maker_builder = MixtureMaker::builder();
        if let Some(ref attrs) = self.display_attr_types {
            maker_builder.colour_attribute_types(attrs);
        }

        let mut wheel_maker = MixtureHueWheel::builder();
        if let Some(ref wheel_attrs) = self.wheel_attr_types {
            wheel_maker.scalar_attributes(wheel_attrs);
        }

        let mut session_builder = MixingSessionEditor::builder();
        if let Some(ref attrs) = self.table_attr_types {
            session_builder.list_attr_types(attrs);
        }

        Palette {
            range_manager: mgr_builder.build(),
            manager_open: false,
            mixture_maker: maker_builder.build(),
            session_editor: session_builder.build(),
            status_message: String::new(),
            hue_wheel: wheel_maker.build(),
            inspected_mixtures: Vec::new(),
        }
    }
}
