// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use colour_math_beigui::Image;

const SAMPLE_CLIPBOARD_ID: &str = "colour_math_sample_clipboard";

pub fn set_clipboard_sample(ctx: &egui::Context, image: Image) {
    let key = egui::Id::unique(SAMPLE_CLIPBOARD_ID);
    ctx.data_mut(|d| d.insert_temp(key, Some(image)));
}

pub fn get_clipboard_sample(ctx: &egui::Context) -> Option<Image> {
    let key = egui::Id::unique(SAMPLE_CLIPBOARD_ID);
    ctx.data(|d| d.get_temp::<Option<Image>>(key).flatten())
}
