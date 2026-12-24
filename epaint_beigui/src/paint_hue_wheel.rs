// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math::ScalarAttributeType;
use colour_math_beigui::{HueWheel, MakeColouredShape};
use epaint::new_paint::Paint;
use epaint::paint_medium::PaintMedium;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PaintWheelAction {
    None,
    Selected(String),
    EditRequested(String),
    RemoveRequested(String),
}

#[derive(Debug, Default)]
pub struct PaintHueWheel {
    pub wheel: HueWheel,
    pub attributes: Vec<ScalarAttributeType>,
    pub selected_key: Option<String>,
}

impl PaintHueWheel {
    pub fn builder() -> PaintHueWheelBuilder {
        PaintHueWheelBuilder::default()
    }

    // pub fn new(attributes: &[ScalarAttributeType]) -> Self {
    // let mut wheel = HueWheel::new();
    // if let Some(&first) = attributes.first() {
    // wheel.set_scalar_attribute(first);
    // }
    // Self {
    // wheel,
    // attributes: attributes.to_vec(),
    // selected_key: None,
    // }
    // }

    pub fn add_paint<M: PaintMedium>(&mut self, paint: &Paint<M>) {
        let _ = self.wheel.add_item(paint.coloured_shape());
    }

    pub fn remove_paint(&mut self, key: &str) {
        let _ = self.wheel.remove_item(key);
        if self.selected_key.as_deref() == Some(key) {
            self.selected_key = None;
        }
    }

    pub fn clear(&mut self) {
        self.wheel.remove_all();
        self.selected_key = None;
    }
}

#[derive(Debug, Default)]
pub struct PaintHueWheelBuilder {
    pub attributes: Option<Vec<ScalarAttributeType>>,
}

impl PaintHueWheelBuilder {
    pub fn attributes(&mut self, attributes: &[ScalarAttributeType]) -> &mut Self {
        self.attributes = Some(attributes.to_vec());
        self
    }

    pub fn build(&self) -> PaintHueWheel {
        let mut wheel = HueWheel::new();

        let attributes = self.attributes.clone().unwrap_or(vec![
            ScalarAttributeType::Value,
            ScalarAttributeType::Chroma,
        ]);

        if let Some(&first) = attributes.first() {
            wheel.set_scalar_attribute(first);
        }

        PaintHueWheel {
            wheel,
            attributes,
            selected_key: None,
        }
    }
}
