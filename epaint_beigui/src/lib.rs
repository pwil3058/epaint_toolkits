// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::ops::{BitOr, BitOrAssign};

use epaint::PropertyType;

pub mod icons;
pub mod paint_editor;
pub mod paint_factory;
pub mod paint_range_table;
pub mod properties_editor;
pub mod text_entry;

pub use crate::icons::*;
pub use crate::paint_editor::*;
pub use crate::paint_factory::*;
pub use crate::paint_range_table::*;
pub use crate::properties_editor::*;
pub use crate::text_entry::*;

pub const SAV_NEXT_CONDN: u64 = 1;
pub const SAV_EDITING: u64 = SAV_NEXT_CONDN;
pub const SAV_NOT_EDITING: u64 = SAV_NEXT_CONDN << 1;
pub const SAV_ID_READY: u64 = SAV_NEXT_CONDN << 2;
pub const SAV_NAME_READY: u64 = SAV_NEXT_CONDN << 3;
pub const SAV_HAS_CHANGES: u64 = SAV_NEXT_CONDN << 4;
pub const SAV_ID_CHANGED: u64 = SAV_NEXT_CONDN << 5;
pub const SAV_NAME_CHANGED: u64 = SAV_NEXT_CONDN << 6;
pub const SAV_NOTES_CHANGED: u64 = SAV_NEXT_CONDN << 7;
pub const SAV_RGB_CHANGED: u64 = SAV_NEXT_CONDN << 8;

pub const SAV_FINISH_CHANGED: u64 = SAV_NEXT_CONDN << 9;
pub const SAV_PERMANENCE_CHANGED: u64 = SAV_NEXT_CONDN << 10;
pub const SAV_TRANSPARENCY_CHANGED: u64 = SAV_NEXT_CONDN << 11;
pub const SAV_FLUORESCENCE_CHANGED: u64 = SAV_NEXT_CONDN << 12;
pub const SAV_METALLICNESS_CHANGED: u64 = SAV_NEXT_CONDN << 13;
pub const SAV_OPACITY_CHANGED: u64 = SAV_NEXT_CONDN << 14;
pub const SAV_LIGHTFASTNESS_CHANGED: u64 = SAV_NEXT_CONDN << 15;
pub const SAV_GRANULATION_CHANGED: u64 = SAV_NEXT_CONDN << 16;
pub const SAV_STAINING_CHANGED: u64 = SAV_NEXT_CONDN << 17;
pub const SAV_LUMINESCENCE_CHANGED: u64 = SAV_NEXT_CONDN << 18;

pub const CHANGED_MASK: u64 = SAV_ID_CHANGED
    + SAV_NAME_CHANGED
    + SAV_NOTES_CHANGED
    + SAV_RGB_CHANGED
    + SAV_FINISH_CHANGED
    + SAV_PERMANENCE_CHANGED
    + SAV_TRANSPARENCY_CHANGED
    + SAV_FLUORESCENCE_CHANGED
    + SAV_METALLICNESS_CHANGED
    + SAV_OPACITY_CHANGED
    + SAV_LIGHTFASTNESS_CHANGED
    + SAV_GRANULATION_CHANGED
    + SAV_STAINING_CHANGED
    + SAV_LUMINESCENCE_CHANGED;

pub const PROPERTY_CHANGED_MASK: u64 = SAV_FINISH_CHANGED
    + SAV_PERMANENCE_CHANGED
    + SAV_TRANSPARENCY_CHANGED
    + SAV_FLUORESCENCE_CHANGED
    + SAV_METALLICNESS_CHANGED
    + SAV_OPACITY_CHANGED
    + SAV_LIGHTFASTNESS_CHANGED
    + SAV_GRANULATION_CHANGED
    + SAV_STAINING_CHANGED
    + SAV_LUMINESCENCE_CHANGED;

pub fn property_changed_flag(prop_type: PropertyType) -> u64 {
    match prop_type {
        PropertyType::Finish => SAV_FINISH_CHANGED,
        PropertyType::Permanence => SAV_PERMANENCE_CHANGED,
        PropertyType::Transparency => SAV_TRANSPARENCY_CHANGED,
        PropertyType::Fluorescence => SAV_FLUORESCENCE_CHANGED,
        PropertyType::Metallicness => SAV_METALLICNESS_CHANGED,
        PropertyType::Opacity => SAV_OPACITY_CHANGED,
        PropertyType::Lightfastness => SAV_LIGHTFASTNESS_CHANGED,
        PropertyType::Granulation => SAV_GRANULATION_CHANGED,
        PropertyType::Staining => SAV_STAINING_CHANGED,
        PropertyType::Luminescence => SAV_LUMINESCENCE_CHANGED,
    }
}

/// A struct that enables the state of a subset of the conditions to
/// be specified without effecting the other conditions.
#[derive(Debug, Default, Clone, Copy)]
pub struct MaskedCondns {
    pub condns: u64,
    pub mask: u64,
}

impl MaskedCondns {
    /// Check whether `MaskedCondns` is internally consistent.
    pub fn is_consistent(&self) -> bool {
        self.condns & !self.mask == 0
    }
}

impl BitOr for MaskedCondns {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self {
        MaskedCondns {
            condns: self.condns | rhs.condns,
            mask: self.mask | rhs.mask,
        }
    }
}

impl BitOrAssign for MaskedCondns {
    fn bitor_assign(&mut self, rhs: Self) {
        *self = *self | rhs;
    }
}

impl From<(u64, u64)> for MaskedCondns {
    fn from((condns, mask): (u64, u64)) -> Self {
        MaskedCondns { condns, mask }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct State(pub u64);

impl State {
    pub fn merge(&mut self, mc: MaskedCondns) {
        debug_assert!(mc.is_consistent());
        self.0 = (self.0 & !mc.mask) | (mc.condns & mc.mask);
        if (self.0 & CHANGED_MASK) != 0 {
            self.0 |= SAV_HAS_CHANGES;
        } else {
            self.0 &= !SAV_HAS_CHANGES;
        }
    }

    pub fn clear_change_states(&mut self) {
        self.merge(MaskedCondns {
            condns: 0,
            mask: CHANGED_MASK,
        })
    }
}
