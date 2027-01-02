// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::ScalarAttributeType;
use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math_beigui::{ColouredItemKey, HueWheel};

use epaint::paint::Paint;
use epaint::paint_medium::PaintMedium;

use crate::{ColouredItem, ContextMenu};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaintWheelAction<A: Clone> {
    None,
    Selected(ColouredItemKey),
    Activated(ColouredItemKey),
    Action(A, ColouredItemKey),
}

#[derive(Debug)]
pub struct PaintHueWheel<A = ()> {
    pub wheel: HueWheel,
    pub selected_key: Option<ColouredItemKey>,
    pub context_menu: ContextMenu<A>,
}

impl<A: Clone> PaintHueWheel<A> {
    pub fn builder() -> PaintHueWheelBuilder<A> {
        PaintHueWheelBuilder::<A>::default()
    }

    pub fn add_paint<M: PaintMedium>(&mut self, paint: &Paint<M>) {
        let _ = self.wheel.add_item(paint.coloured_shape());
    }

    pub fn remove_paint(&mut self, key: &ColouredItemKey) {
        let _ = self.wheel.remove_item(key);
        if self.selected_key == Some(key.clone()) {
            self.selected_key = None;
        }
    }

    pub fn clear(&mut self) {
        self.wheel.remove_all();
        self.selected_key = None;
    }
}

#[derive(Debug)]
pub struct PaintHueWheelBuilder<A> {
    side_dimension: Option<UFDRNum>,
    scalar_attributes: Option<Vec<ScalarAttributeType>>,
    default_scalar_attribute: Option<ScalarAttributeType>,
    context_menu: ContextMenu<A>,
}

impl<A> Default for PaintHueWheelBuilder<A> {
    fn default() -> Self {
        Self {
            side_dimension: None,
            scalar_attributes: None,
            default_scalar_attribute: None,
            context_menu: ContextMenu::default(),
        }
    }
}

impl<A: Clone> PaintHueWheelBuilder<A> {
    pub fn scalar_attributes(&mut self, scalar_attributes: &[ScalarAttributeType]) -> &mut Self {
        self.scalar_attributes = Some(scalar_attributes.to_vec());
        self
    }

    pub fn side_dimension(&mut self, side_dimension: UFDRNum) -> &mut Self {
        self.side_dimension = Some(side_dimension);
        self
    }

    pub fn default_scalar_attribute(
        &mut self,
        default_scalar_attrribute: ScalarAttributeType,
    ) -> &mut Self {
        self.default_scalar_attribute = Some(default_scalar_attrribute);
        self
    }

    pub fn context_menu(&mut self, context_menu: ContextMenu<A>) -> &mut Self {
        self.context_menu = context_menu;
        self
    }

    pub fn build(&self) -> PaintHueWheel<A> {
        let mut wheel_builder = HueWheel::builder();

        if let Some(ref scalar_attributes) = self.scalar_attributes {
            wheel_builder.scalar_attributes(&scalar_attributes);
        }

        if let Some(side_dimension) = self.side_dimension {
            wheel_builder.side_dimension(side_dimension);
        }

        if let Some(default_scalar_attribute) = self.default_scalar_attribute {
            wheel_builder.default_scalar_attribute(default_scalar_attribute);
        }

        let wheel = wheel_builder.build();

        PaintHueWheel {
            wheel,
            selected_key: None,
            context_menu: self.context_menu.clone(),
        }
    }
}
