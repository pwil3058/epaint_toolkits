// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

pub mod icons;
pub mod medium_editor;
pub mod paint_editor;
pub mod paint_factory;
pub mod paint_range_table;
pub mod properties;
pub mod properties_editor;
pub mod text_entry;

pub use icons::*;
// pub use medium_editor::*;

pub trait ShowEpaint {
    type Output;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output;
}
