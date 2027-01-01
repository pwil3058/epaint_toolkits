// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::ops::{BitOr, BitOrAssign};

use epaint::PropertyType;

pub mod button_bar;
pub mod file_dialog;
pub mod hue_wheel;
pub mod icons;
pub mod legacy_hue_wheel;
pub mod menu;
pub mod mix_components;
pub mod mixing_session_editor;
pub mod mixture_hue_wheel;
pub mod mixture_list;
pub mod mixture_maker;
pub mod paint_editor;
pub mod paint_factory;
pub mod paint_hue_wheel;
pub mod paint_range_table;
pub mod palette;
pub mod properties_editor;
pub mod range_manager;
pub mod text_entry;

pub use button_bar::*;
pub use file_dialog::*;
pub use hue_wheel::*;
pub use icons::*;
pub use legacy_hue_wheel::*;
pub use menu::*;
pub use mix_components::*;
pub use mixing_session_editor::*;
pub use mixture_hue_wheel::*;
pub use mixture_list::*;
pub use mixture_maker::*;
pub use paint_editor::*;
pub use paint_factory::*;
pub use paint_hue_wheel::*;
pub use paint_range_table::*;
pub use palette::*;
pub use properties_editor::*;
pub use range_manager::*;
pub use text_entry::*;

pub type SaveFlag = u64;

pub const SAV_DONT_CARE: SaveFlag = 0;
/// Interesting conditions for a TreeSelection that are useful for
/// tailoring pop up menus.
pub const SAV_SELN_NONE: SaveFlag = 1; // << 0;
pub const SAV_SELN_MADE: SaveFlag = 1 << 1;
pub const SAV_SELN_UNIQUE: SaveFlag = 1 << 2;
pub const SAV_SELN_PAIR: SaveFlag = 1 << 3;
pub const SAV_SELN_MADE_OR_HOVER_OK: SaveFlag = 1 << 4;
pub const SAV_SELN_UNIQUE_OR_HOVER_OK: SaveFlag = 1 << 5;
pub const SAV_SELN_NONE_BUT_HOVER_OK: SaveFlag = 1 << 6;
pub const SAV_SELN_MASK: SaveFlag = (1 << 7) - 1;
pub const SAV_HOVER_OK: SaveFlag = 1 << 7;
pub const SAV_HOVER_NOT_OK: SaveFlag = 1 << 8;
pub const SAV_HOVER_MASK: SaveFlag = SAV_HOVER_OK | SAV_HOVER_NOT_OK;
pub const SAV_NEXT_CONDN: SaveFlag = 1 << 9;

pub const SAV_EDITING: SaveFlag = SAV_NEXT_CONDN;
pub const SAV_NOT_EDITING: SaveFlag = SAV_NEXT_CONDN << 1;
pub const SAV_ID_READY: SaveFlag = SAV_NEXT_CONDN << 2;
pub const SAV_NAME_READY: SaveFlag = SAV_NEXT_CONDN << 3;
pub const SAV_HAS_CHANGES: SaveFlag = SAV_NEXT_CONDN << 4;
pub const SAV_ID_CHANGED: SaveFlag = SAV_NEXT_CONDN << 5;
pub const SAV_NAME_CHANGED: SaveFlag = SAV_NEXT_CONDN << 6;
pub const SAV_NOTES_CHANGED: SaveFlag = SAV_NEXT_CONDN << 7;
pub const SAV_RGB_CHANGED: SaveFlag = SAV_NEXT_CONDN << 8;

pub const SAV_FINISH_CHANGED: SaveFlag = SAV_NEXT_CONDN << 9;
pub const SAV_PERMANENCE_CHANGED: SaveFlag = SAV_NEXT_CONDN << 10;
pub const SAV_TRANSPARENCY_CHANGED: SaveFlag = SAV_NEXT_CONDN << 11;
pub const SAV_FLUORESCENCE_CHANGED: SaveFlag = SAV_NEXT_CONDN << 12;
pub const SAV_METALLICNESS_CHANGED: SaveFlag = SAV_NEXT_CONDN << 13;
pub const SAV_OPACITY_CHANGED: SaveFlag = SAV_NEXT_CONDN << 14;
pub const SAV_LIGHTFASTNESS_CHANGED: SaveFlag = SAV_NEXT_CONDN << 15;
pub const SAV_GRANULATION_CHANGED: SaveFlag = SAV_NEXT_CONDN << 16;
pub const SAV_STAINING_CHANGED: SaveFlag = SAV_NEXT_CONDN << 17;
pub const SAV_LUMINESCENCE_CHANGED: SaveFlag = SAV_NEXT_CONDN << 18;

pub const CHANGED_MASK: SaveFlag = SAV_ID_CHANGED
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

pub const PROPERTY_CHANGED_MASK: SaveFlag = SAV_FINISH_CHANGED
    + SAV_PERMANENCE_CHANGED
    + SAV_TRANSPARENCY_CHANGED
    + SAV_FLUORESCENCE_CHANGED
    + SAV_METALLICNESS_CHANGED
    + SAV_OPACITY_CHANGED
    + SAV_LIGHTFASTNESS_CHANGED
    + SAV_GRANULATION_CHANGED
    + SAV_STAINING_CHANGED
    + SAV_LUMINESCENCE_CHANGED;

pub fn property_changed_flag(prop_type: PropertyType) -> SaveFlag {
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
    pub condns: SaveFlag,
    pub mask: SaveFlag,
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

impl From<(SaveFlag, SaveFlag)> for MaskedCondns {
    fn from((condns, mask): (SaveFlag, SaveFlag)) -> Self {
        MaskedCondns { condns, mask }
    }
}

pub fn hover_masked_conditions(hover_ok: bool) -> MaskedCondns {
    if hover_ok {
        MaskedCondns {
            condns: SAV_HOVER_OK,
            mask: SAV_HOVER_MASK,
        }
    } else {
        MaskedCondns {
            condns: SAV_HOVER_NOT_OK,
            mask: SAV_HOVER_MASK,
        }
    }
}

#[derive(Debug, Default, Clone, Copy)]
pub struct State(pub SaveFlag);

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
