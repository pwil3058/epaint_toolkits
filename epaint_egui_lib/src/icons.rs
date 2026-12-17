// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::collections::HashMap;
use std::sync::LazyLock;

use eframe::egui;
use epaint_beigui::icons::{XPMS, XpmData};

pub static ICON_IMAGES: LazyLock<HashMap<&'static str, egui::ColorImage>> = LazyLock::new(|| {
    XPMS.iter()
        .map(|&(name, xpm)| (name, xpm_to_color_image(xpm)))
        .collect()
});

pub fn xpm_to_color_image(xpm: XpmData) -> egui::ColorImage {
    let mut header = xpm[0].split_whitespace();
    let width: usize = header.next().unwrap().parse().unwrap();
    let height: usize = header.next().unwrap().parse().unwrap();
    let num_colors: usize = header.next().unwrap().parse().unwrap();
    let chars_per_pixel: usize = header.next().unwrap().parse().unwrap();

    let mut palette: HashMap<&str, egui::Color32> = HashMap::with_capacity(num_colors);
    for line in &xpm[1..=num_colors] {
        let key = &line[..chars_per_pixel];
        let tokens: Vec<&str> = line[chars_per_pixel..].split_whitespace().collect();
        let color_spec = tokens
            .iter()
            .position(|&t| t == "c")
            .and_then(|i| tokens.get(i + 1))
            .copied()
            .unwrap_or("None");

        let color = if color_spec.eq_ignore_ascii_case("None") {
            egui::Color32::TRANSPARENT
        } else {
            let hex = color_spec.trim_start_matches('#');
            let r = u8::from_str_radix(&hex[0..2], 16).unwrap();
            let g = u8::from_str_radix(&hex[2..4], 16).unwrap();
            let b = u8::from_str_radix(&hex[4..6], 16).unwrap();
            egui::Color32::from_rgb(r, g, b)
        };
        palette.insert(key, color);
    }

    let mut pixels = Vec::with_capacity(width * height);
    for row in &xpm[1 + num_colors..1 + num_colors + height] {
        let mut idx = 0;
        for _ in 0..width {
            let key = &row[idx..idx + chars_per_pixel];
            pixels.push(*palette.get(key).unwrap_or(&egui::Color32::TRANSPARENT));
            idx += chars_per_pixel;
        }
    }

    egui::ColorImage::new([width, height], pixels)
}

pub fn xpm_to_icon_data(xpm: XpmData) -> egui::IconData {
    let img = xpm_to_color_image(xpm);
    let rgba = img.pixels().iter().flat_map(|c| c.to_array()).collect();
    egui::IconData {
        rgba,
        width: img.resolution()[0] as u32,
        height: img.resolution()[1] as u32,
    }
}

#[derive(Default, Clone)]
pub struct IconSet(HashMap<&'static str, egui::TextureHandle>);

impl IconSet {
    pub fn new(ctx: &egui::Context) -> Self {
        let textures = ICON_IMAGES
            .iter()
            .map(|(&name, img)| {
                let handle = ctx.load_texture(
                    format!("epaint_icon_{name}"),
                    img.clone(),
                    egui::TextureOptions::LINEAR,
                );
                (name, handle)
            })
            .collect();
        Self(textures)
    }

    pub fn install(ctx: &egui::Context) {
        let set = Self::new(ctx);
        ctx.data_mut(|d| d.insert_temp(egui::Id::NULL, set));
    }

    pub fn from_ctx(ctx: &egui::Context) -> Self {
        ctx.data(|d| d.get_temp::<IconSet>(egui::Id::NULL))
            .unwrap_or_else(|| {
                let set = Self::new(ctx);
                ctx.data_mut(|d| d.insert_temp(egui::Id::NULL, set.clone()));
                set
            })
    }

    pub fn get(&self, name: &str) -> Option<&egui::TextureHandle> {
        self.0.get(name)
    }

    pub fn button(
        &self,
        ui: &mut egui::Ui,
        icon_name: &str,
        label: &str,
        size: f32,
    ) -> egui::Response {
        if let Some(tex) = self.get(icon_name) {
            let sized = egui::load::SizedTexture::new(tex.id(), egui::vec2(size, size));
            ui.add(egui::Button::image_and_text(sized, label))
        } else {
            ui.button(label)
        }
    }

    pub fn image(&self, ui: &mut egui::Ui, icon_name: &str, size: f32) -> Option<egui::Response> {
        let tex = self.get(icon_name)?;
        let sized = egui::load::SizedTexture::new(tex.id(), egui::vec2(size, size));
        Some(ui.add(egui::Image::new(sized)))
    }
}
