// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::marker::PhantomData;

use serde::{Serialize, de::DeserializeOwned};

use colour_math::ScalarAttributeType;
use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math_beigui::ColourAttributeType;
use epaint::new_paint_range::PaintRange;
use epaint::paint_medium::PaintMedium;

use crate::{ManagerRole, MixtureMaker, PaintRangeManager};

#[derive(Debug)]
pub struct Palette<M: PaintMedium> {
    pub range_manager: PaintRangeManager<M>,
    pub manager_open: bool,
    pub mixture_maker: MixtureMaker<M>,
    pub status_message: String,
}

impl<M: PaintMedium> Palette<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn builder() -> PaletteBuilder<M> {
        PaletteBuilder::default()
    }
}

#[derive(Debug, Default)]
pub struct PaletteBuilder<M: PaintMedium> {
    manager_role: Option<ManagerRole>,
    table_width: Option<UFDRNum>,
    table_attr_types: Option<Vec<ColourAttributeType>>,
    wheel_attr_types: Option<Vec<ScalarAttributeType>>,
    display_attr_types: Option<Vec<ColourAttributeType>>,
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

        let mut maker_builder = MixtureMaker::builder();
        if let Some(ref attrs) = self.display_attr_types {
            maker_builder.colour_attribute_types(attrs);
        }

        Palette {
            range_manager: mgr_builder.build(),
            manager_open: false,
            mixture_maker: maker_builder.build(),
            status_message: String::new(),
        }
    }
}
