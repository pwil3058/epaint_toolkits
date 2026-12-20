// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

pub mod attributes;
pub mod cads;
pub mod colour_edit;
pub mod hex_entry;
pub mod hue_wheel;
pub mod manipulator;
pub mod rgb_entry;
// pub mod screen_sample;

pub mod colour {
    use gtk3_ext::gdk;

    use colour_math::fixed_denominator_rational_numbers::*;
    use colour_math::{HCV, IntoProps, LightLevel, RGB, manipulate::ManipulatedColour};

    pub trait GdkColour: colour_math::Colour {
        fn gdk_rgba(&self) -> gdk::RGBA {
            let rgb = self.into_rgb::<u64>().into_proportions();
            gdk::RGBA::new(
                rgb[0].prop_into(),
                rgb[1].prop_into(),
                rgb[2].prop_into(),
                1.0,
            )
        }
    }

    impl<L: LightLevel> GdkColour for RGB<L> {}
    impl GdkColour for HCV {}

    pub trait ManipGdkColour: GdkColour + ManipulatedColour {}

    impl<L: LightLevel> ManipGdkColour for RGB<L> {}
    impl ManipGdkColour for HCV {}
}

pub mod coloured {
    use gtk3_ext::gtk;
    use gtk3_ext::gtk::prelude::LabelExt;
    use gtk3_ext::gtkx::coloured::*;
    use gtk3_ext::gtkx::placard::Placard;
    use gtk3_ext::wrapper::*;

    use crate::colour::*;

    #[derive(PWO)]
    pub struct GtkColouredLabel {
        label: gtk::Label,
    }

    impl From<colour_math_beigui::ColouredLabel> for GtkColouredLabel {
        fn from(label: colour_math_beigui::ColouredLabel) -> GtkColouredLabel {
            use colour_math::Colour;
            let (label, rgb) = label.into();
            let markup = format!(
                "<span foreground =\"{}\"><b>{}</b></span>",
                rgb.pango_string(),
                label
            );
            let label = gtk::Label::new(None);
            label.set_markup(&markup);
            Self { label }
        }
    }

    #[allow(deprecated)]
    pub trait Colourable: ColourableWidgetExt {
        fn set_widget_colour(&self, colour: &impl GdkColour) {
            let bg_gdk_rgba = colour.gdk_rgba();
            let fg_gdk_rgba = colour.best_foreground().gdk_rgba();
            self.set_widget_colours(&bg_gdk_rgba, &fg_gdk_rgba);
        }
    }

    impl Colourable for Placard {}

    impl Colourable for gtk::Bin {}
    impl Colourable for gtk::Box {}
    impl Colourable for gtk::Button {}
    impl Colourable for gtk::ButtonBox {}
    impl Colourable for gtk::CheckButton {}
    impl Colourable for gtk::ComboBox {}
    impl Colourable for gtk::ComboBoxText {}
    impl Colourable for gtk::Container {}
    impl Colourable for gtk::Entry {}
    impl Colourable for gtk::EventBox {}
    impl Colourable for gtk::FlowBox {}
    impl Colourable for gtk::Frame {}
    impl Colourable for gtk::Grid {}
    impl Colourable for gtk::Label {}
    impl Colourable for gtk::LinkButton {}
    impl Colourable for gtk::MenuBar {}
    impl Colourable for gtk::RadioButton {}
    impl Colourable for gtk::Scrollbar {}
    impl Colourable for gtk::SpinButton {}
    impl Colourable for gtk::ToggleButton {}
    impl Colourable for gtk::ToolButton {}
    impl Colourable for gtk::Toolbar {}
    impl Colourable for gtk::Widget {}
}
