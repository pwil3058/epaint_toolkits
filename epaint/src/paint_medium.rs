// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::fmt;

use serde::Serialize;

pub trait PaintMedium:
    Sized + Default + Serialize + Clone + Copy + PartialEq + Eq + fmt::Debug
{
    const NAME: &'static str;
}
