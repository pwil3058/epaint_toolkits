// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math::{RGB, ScalarAttributeType};
use colour_math_beigui::{ColouredItemKey, HueWheel, Point};
use epaint::PaintMedium;
use epaint::mixtures::Mixture;

use crate::hue_wheel::{ColouredItem, ColouredItemType, IntoColouredItemType};
use crate::{ContextMenu, MixComponents};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MixtureWheelAction {
    None,
    Selected(ColouredItemKey),
    EditMixture(ColouredItemKey),
    RemoveMixture(ColouredItemKey),
    InspectMixture(ColouredItemKey),
    InspectPaint(ColouredItemKey),
    RemovePaint(ColouredItemKey),
}

#[derive(Debug)]
pub struct MixtureHueWheel {
    pub wheel: HueWheel,
    pub selected_id: Option<ColouredItemKey>,
    pub mixture_menu: ContextMenu<MixtureWheelAction>,
    pub paint_menu: ContextMenu<MixtureWheelAction>,
}

impl Default for MixtureHueWheel {
    fn default() -> Self {
        Self::builder().build()
    }
}

impl MixtureHueWheel {
    pub fn builder() -> MixtureHueWheelBuilder {
        MixtureHueWheelBuilder::default()
    }

    pub fn set_target_colour(&mut self, colour: Option<&RGB<u8>>) {
        self.wheel.set_target_colour(colour);
    }

    pub fn menu_for_point(&self, point: &Point) -> Option<ContextMenu<MixtureWheelAction>> {
        let coloured_shape = self.wheel.item_at_point(*point)?;
        let ci_key = coloured_shape.key();
        match coloured_shape.shape().into_coloured_item_type() {
            ColouredItemType::Mixture => Some(
                ContextMenu::new()
                    .item("Edit", MixtureWheelAction::EditMixture(ci_key.to_owned()))
                    .item(
                        "Inspect",
                        MixtureWheelAction::InspectMixture(ci_key.to_owned()),
                    )
                    .item(
                        "Remove",
                        MixtureWheelAction::RemoveMixture(ci_key.to_owned()),
                    ),
            ),
            ColouredItemType::Paint => Some(
                ContextMenu::new()
                    .item(
                        "Inspect",
                        MixtureWheelAction::InspectPaint(ci_key.to_owned()),
                    )
                    .item(
                        "Remove from Palette",
                        MixtureWheelAction::RemovePaint(ci_key.to_owned()),
                    ),
            ),
            _ => None,
        }
    }

    /// Rebuilds the wheel shapes from the active palette paints (squares) and saved mixtures (diamonds).
    pub fn sync_items<M: PaintMedium>(
        &mut self,
        components: &MixComponents<M>,
        mixtures: &[Mixture<M>],
    ) {
        self.wheel.remove_all();
        for comp in &components.mix_components {
            self.wheel.add_item(comp.range_paint.coloured_shape());
        }
        for mix in mixtures {
            self.wheel.add_item(mix.coloured_shape());
        }
    }
}

#[derive(Debug, Default)]
pub struct MixtureHueWheelBuilder {
    scalar_attributes: Option<Vec<ScalarAttributeType>>,
    side_dimension: Option<UFDRNum>,
}

impl MixtureHueWheelBuilder {
    pub fn scalar_attributes(&mut self, attrs: &[ScalarAttributeType]) -> &mut Self {
        self.scalar_attributes = Some(attrs.to_vec());
        self
    }

    pub fn side_dimension(&mut self, side: UFDRNum) -> &mut Self {
        self.side_dimension = Some(side);
        self
    }

    pub fn build(&self) -> MixtureHueWheel {
        let mut wb = HueWheel::builder();
        if let Some(ref attrs) = self.scalar_attributes {
            wb.scalar_attributes(attrs);
        }
        if let Some(side) = self.side_dimension {
            wb.side_dimension(side);
        }
        MixtureHueWheel {
            wheel: wb.build(),
            selected_id: None,
            mixture_menu: ContextMenu::new(),
            paint_menu: ContextMenu::new(),
        }
    }
}
