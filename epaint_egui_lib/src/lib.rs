// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

pub mod button_bar;
pub mod icons;
pub mod medium_editor;
pub mod mix_components;
pub mod mixing_session_editor;
pub mod mixture_hue_wheel;
pub mod mixture_inspector;
pub mod mixture_list;
pub mod mixture_maker;
pub mod paint_editor;
pub mod paint_factory;
pub mod paint_hue_wheel;
pub mod paint_range_table;
pub mod palette;
pub mod properties;
pub mod properties_editor;
pub mod range_manager;
pub mod text_entry;

// pub use medium_editor::*;
// pub use paint_editor::*;
// pub use paint_factory::*;
// pub use paint_range_table::*;
// pub use properties::*;
// pub use properties_editor::*;
// pub use range_manager::*;
// pub use text_entry::*;

pub use icons::*;
// pub use medium_editor::*;

pub trait ShowEpaint {
    type Output;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output;
}
