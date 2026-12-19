// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

pub mod attr_display;
pub mod colour;
pub mod colour_editor;
pub mod colour_manipulator;
pub mod coloured_block;
pub mod drawer;
pub mod hue_wheel;
pub mod rgb_hex_entry;
pub mod screen_sampler;

pub use attr_display::*;
pub use colour_editor::*;
pub use colour_manipulator::*;
pub use coloured_block::*;
pub use drawer::*;
pub use hue_wheel::*;
pub use rgb_hex_entry::*;
pub use screen_sampler::*;

// Converation traits for where From/Into forbidden.
// Use for traits to make direction of conversion clear.
// Like from/into it is only necessary to implement the *_from trait and the _into tarit will
// be implemented autmatically.

pub trait FromColourMath<T>: Sized {
    fn from_cm(arg: T) -> Self;
}

pub trait ColourMathInto<T>: Sized {
    fn cm_into(self) -> T;
}

impl<S, T: FromColourMath<S>> ColourMathInto<T> for S {
    fn cm_into(self) -> T {
        T::from_cm(self)
    }
}

pub trait ColourMathFrom<T>: Sized {
    fn cm_from(arg: T) -> Self;
}

pub trait IntoColourMath<T>: Sized {
    fn into_cm(self) -> T;
}

impl<S, T: ColourMathFrom<S>> IntoColourMath<T> for S {
    fn into_cm(self) -> T {
        T::cm_from(self)
    }
}
