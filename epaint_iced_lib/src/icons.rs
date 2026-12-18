// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::collections::HashMap;
use std::sync::LazyLock;

use epaint_beigui::icons::{XpmData, XPMS};
use iced::widget::image;

pub static ICONS: LazyLock<HashMap<&'static str, image::Handle>> = LazyLock::new(|| {
    XPMS.iter()
        .map(|&(name, xpm)| {
            let (w, h, rgba) = xpm_to_rgba(xpm);
            (name, image::Handle::from_rgba(w, h, rgba))
        })
        .collect()
});

pub fn get_icon(name: &str) -> Option<image::Handle> {
    ICONS.get(name).cloned()
}

pub fn xpm_to_rgba(xpm: XpmData) -> (u32, u32, Vec<u8>) {
    let mut header = xpm[0].split_whitespace();
    let width: usize = header.next().unwrap().parse().unwrap();
    let height: usize = header.next().unwrap().parse().unwrap();
    let num_colors: usize = header.next().unwrap().parse().unwrap();
    let chars_per_pixel: usize = header.next().unwrap().parse().unwrap();

    let mut palette: HashMap<&str, [u8; 4]> = HashMap::with_capacity(num_colors);
    for line in &xpm[1..=num_colors] {
        let key = &line[..chars_per_pixel];
        let tokens: Vec<&str> = line[chars_per_pixel..].split_whitespace().collect();
        let color_spec = tokens
            .iter()
            .position(|&t| t == "c")
            .and_then(|i| tokens.get(i + 1))
            .copied()
            .unwrap_or("None");

        let rgba = if color_spec.eq_ignore_ascii_case("None") {
            [0, 0, 0, 0]
        } else {
            let hex = color_spec.trim_start_matches('#');
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap();
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap();
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap();
            [r, g, b, 255]
        };
        palette.insert(key, rgba);
    }

    let mut bytes = Vec::with_capacity(width * height * 4);
    for row in &xpm[1 + num_colors..1 + num_colors + height] {
        let mut idx = 0;
        for _ in 0..width {
            let key = &row[idx..idx + chars_per_pixel];
            bytes.extend_from_slice(palette.get(key).unwrap_or(&[0, 0, 0, 0]));
            idx += chars_per_pixel;
        }
    }

    (width as u32, height as u32, bytes)
}

pub fn xpm_to_window_icon(xpm: XpmData) -> Option<iced::window::Icon> {
    let (w, h, rgba) = xpm_to_rgba(xpm);
    iced::window::icon::from_rgba(rgba, w, h).ok()
}
