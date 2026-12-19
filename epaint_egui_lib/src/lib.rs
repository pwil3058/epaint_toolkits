// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

pub mod components;
pub mod icons;
pub mod widgets;

pub use components::*;
pub use icons::*;
pub use widgets::*;

pub trait ShowEpaint {
    type Output;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output;
}
