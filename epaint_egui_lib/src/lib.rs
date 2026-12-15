// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

pub mod components;
pub mod widgets;

pub trait Show {
    type Output;

    fn show(&mut self, ui: &mut egui::Ui) -> Self::Output;
}
