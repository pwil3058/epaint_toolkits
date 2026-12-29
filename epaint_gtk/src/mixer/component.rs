// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gcd::Gcd;

use gtk3_ext::{
    gdk, glib,
    gtk::{self, prelude::*},
    gtkx::menu::{ManagedMenu, ManagedMenuBuilder, MenuItemSpec},
    sav_state::{MaskedCondns, SAV_NEXT_CONDN},
    wrapper::*,
};

// use crate::colour::PartsColour;
use colour_math::{HCV, IntoHCV, IntoRGB, LightLevel, RGB};
use colour_math_gtk::coloured::Colourable;

use epaint::TooltipText;
use epaint::legacy_paint::LegacyRangePaint;
use gtk3_ext::gtk::Orientation;

type RemoveCallback = Box<dyn Fn(&LegacyRangePaint)>;

const HAS_NO_PARTS: u64 = SAV_NEXT_CONDN;

#[derive(PWO)]
pub struct PartsSpinButton {
    event_box: gtk::EventBox,
    spin_button: gtk::SpinButton,
    popup_menu: ManagedMenu,
    range_paint: LegacyRangePaint,
    changed_callbacks: RefCell<Vec<Box<dyn Fn() + 'static>>>,
    remove_me_callbacks: RefCell<Vec<RemoveCallback>>,
}

impl PartsSpinButton {
    pub fn new(range_paint: &LegacyRangePaint, sensitive: bool) -> Rc<Self> {
        let event_box = gtk::EventBox::builder()
            .tooltip_text(range_paint.tooltip_text())
            .events(gdk::EventMask::BUTTON_PRESS_MASK | gdk::EventMask::BUTTON_RELEASE_MASK)
            .hexpand(false)
            .build();
        event_box.set_widget_colour(&range_paint.colour().into_hcv());
        let spin_button = gtk::SpinButton::builder()
            .adjustment(&gtk::Adjustment::new(0.0, 0.0, 999.0, 1.0, 10.0, 0.0))
            .climb_rate(0.0)
            .digits(0)
            .sensitive(sensitive)
            .numeric(true)
            .hexpand(true)
            .build();
        spin_button.set_widget_colour(&range_paint.colour().into_hcv());
        let hbox = gtk::Box::builder()
            .orientation(Orientation::Horizontal)
            .hexpand(false)
            .halign(gtk::Align::Start)
            .border_width(2)
            .build();
        hbox.set_widget_colour(&range_paint.colour().into_hcv());
        hbox.pack_start(&spin_button, false, false, 2);
        let frame = gtk::Frame::builder().build();
        frame.add(&hbox);
        event_box.add(&frame);
        let psb = Rc::new(Self {
            event_box,
            spin_button,
            popup_menu: ManagedMenuBuilder::new().build(),
            range_paint: (*range_paint).clone(),
            changed_callbacks: RefCell::new(vec![]),
            remove_me_callbacks: RefCell::new(vec![]),
        });

        let psb_c = Rc::clone(&psb);
        psb.spin_button
            .connect_value_changed(move |_| psb_c.inform_changed());

        let menu_item_spec = MenuItemSpec::from((
            "Remove Me",
            None,
            Some("Remove this paint form the palette/mixer"),
        ));
        let psb_c = Rc::clone(&psb);
        psb.popup_menu
            .append_item("remove", &menu_item_spec, HAS_NO_PARTS)
            .expect("Duplicate menu item: remove")
            .connect_activate(move |_| psb_c.inform_remove_me());

        let psb_c = Rc::clone(&psb);
        psb.event_box.connect_button_press_event(move |_, event| {
            if event.event_type() == gdk::EventType::ButtonPress && event.button() == 3 {
                if psb_c.parts() == 0 {
                    psb_c.popup_menu.update_condns(MaskedCondns {
                        condns: HAS_NO_PARTS,
                        mask: HAS_NO_PARTS,
                    });
                } else {
                    psb_c.popup_menu.update_condns(MaskedCondns {
                        condns: 0,
                        mask: HAS_NO_PARTS,
                    });
                }
                psb_c.popup_menu.popup_at_event(event);
                return glib::Propagation::Stop;
                // return Inhibit(true);
            };
            glib::Propagation::Proceed
            // gtk::Inhibit(false)
        });

        psb
    }

    fn parts(&self) -> u64 {
        self.spin_button.value_as_int() as u64
    }

    pub fn set_parts(&self, parts: u64) {
        self.spin_button.set_value(parts as f64);
    }

    pub fn divide_parts_by(&self, divisor: u64) {
        self.set_parts(self.parts() / divisor);
    }

    pub fn colour_parts(&self) -> (HCV, u64) {
        (self.range_paint.colour().into_hcv(), self.parts())
    }

    pub fn rgb_parts<L: LightLevel>(&self) -> (RGB<L>, u64) {
        (self.range_paint.colour().into_rgb::<L>(), self.parts())
    }

    pub fn paint_parts(&self) -> (&LegacyRangePaint, u64) {
        (&self.range_paint, self.parts())
    }

    pub fn connect_changed<F: Fn() + 'static>(&self, callback: F) {
        self.changed_callbacks.borrow_mut().push(Box::new(callback));
    }

    fn inform_changed(&self) {
        for callback in self.changed_callbacks.borrow().iter() {
            callback();
        }
    }

    pub fn connect_remove_me<F: Fn(&LegacyRangePaint) + 'static>(&self, callback: F) {
        self.remove_me_callbacks
            .borrow_mut()
            .push(Box::new(callback));
    }

    fn inform_remove_me(&self) {
        for callback in self.remove_me_callbacks.borrow().iter() {
            callback(&self.range_paint)
        }
    }
}

#[derive(PWO)]
pub struct PartsSpinButtonBox {
    frame: gtk::Frame,
    vbox: gtk::Box,
    spinners: RefCell<Vec<Rc<PartsSpinButton>>>,
    sensitive: Cell<bool>,
    n_cols: Cell<u32>,
    contributions_changed_callbacks: RefCell<Vec<Box<dyn Fn() + 'static>>>,
    removal_requested_callbacks: RefCell<Vec<RemoveCallback>>,
}

impl PartsSpinButtonBox {
    pub fn new(title: &str, n_cols: u32, sensitive: bool) -> Rc<Self> {
        let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let frame = gtk::Frame::builder().label(title).build();
        frame.add(&vbox);
        Rc::new(Self {
            frame,
            vbox,
            spinners: RefCell::new(vec![]),
            sensitive: Cell::new(sensitive),
            n_cols: Cell::new(n_cols),
            contributions_changed_callbacks: RefCell::new(vec![]),
            removal_requested_callbacks: RefCell::new(vec![]),
        })
    }

    pub fn colour_contributions(&self) -> Vec<(HCV, u64)> {
        self.spinners
            .borrow()
            .iter()
            .map(|s| s.colour_parts())
            .collect()
    }

    pub fn rgb_contributions<L: LightLevel>(&self) -> Vec<(RGB<L>, u64)> {
        self.spinners
            .borrow()
            .iter()
            .map(|s| s.rgb_parts::<L>())
            .collect()
    }

    pub fn paint_contributions(&self) -> Vec<(LegacyRangePaint, u64)> {
        self.spinners
            .borrow()
            .iter()
            .filter_map(|s| {
                let (paint, parts) = s.paint_parts();
                if parts > 0 {
                    Some((paint.clone(), parts))
                } else {
                    None
                }
            })
            .collect()
    }

    fn binary_search_paint(&self, range_paint: &LegacyRangePaint) -> Result<usize, usize> {
        self.spinners
            .borrow()
            .binary_search_by_key(&range_paint, |s| &s.range_paint)
    }

    fn repack_all(&self) {
        for row_widget in self.vbox.children() {
            let row = row_widget.downcast::<gtk::Box>().unwrap();
            for child in row.children() {
                row.remove(&child)
            }
            self.vbox.remove(&row);
        }
        if !self.spinners.borrow().is_empty() {
            let mut current_row = gtk::Box::builder()
                .orientation(gtk::Orientation::Horizontal)
                .halign(gtk::Align::Start)
                .build();
            self.vbox.pack_start(&current_row, false, false, 0);
            for (count, spinner) in self.spinners.borrow().iter().enumerate() {
                if count > 0 && count % self.n_cols.get() as usize == 0 {
                    current_row = gtk::Box::new(gtk::Orientation::Horizontal, 1);
                    self.vbox.pack_start(&current_row, false, false, 0);
                }
                current_row.pack_start(spinner.pwo(), true, true, 0);
            }
        };
        self.frame.show_all()
    }

    pub fn remove_paint(&self, range_paint: &LegacyRangePaint) {
        if let Ok(index) = self.binary_search_paint(range_paint) {
            let spinner = self.spinners.borrow_mut().remove(index);
            self.repack_all();
            if spinner.parts() > 0 {
                self.inform_contributions_changed();
            }
        }
    }

    pub fn connect_contributions_changed<F: Fn() + 'static>(&self, callback: F) {
        self.contributions_changed_callbacks
            .borrow_mut()
            .push(Box::new(callback));
    }

    fn inform_contributions_changed(&self) {
        for callback in self.contributions_changed_callbacks.borrow().iter() {
            callback();
        }
    }

    pub fn connect_removal_requested<F: Fn(&LegacyRangePaint) + 'static>(&self, callback: F) {
        self.removal_requested_callbacks
            .borrow_mut()
            .push(Box::new(callback));
    }

    fn inform_removal_requested(&self, range_paint: &LegacyRangePaint) {
        for callback in self.removal_requested_callbacks.borrow().iter() {
            callback(range_paint);
        }
    }

    pub fn parts_gcd(&self) -> u64 {
        self.spinners
            .borrow()
            .iter()
            .fold(0, |gcd, s| gcd.gcd(s.parts()))
    }

    pub fn zero_all_parts(&self) {
        for spinner in self.spinners.borrow().iter() {
            spinner.set_parts(0);
        }
    }

    pub fn div_all_parts_by(&self, divisor: u64) {
        if divisor > 0 {
            for spinner in self.spinners.borrow().iter() {
                spinner.divide_parts_by(divisor);
            }
        }
    }
}

pub trait RcPartsSpinButtonBox {
    fn add_paint(&self, range_paint: &LegacyRangePaint);
}

impl RcPartsSpinButtonBox for Rc<PartsSpinButtonBox> {
    fn add_paint(&self, range_paint: &LegacyRangePaint) {
        if let Err(index) = self.binary_search_paint(range_paint) {
            let spinner = PartsSpinButton::new(range_paint, self.sensitive.get());
            let self_c = Rc::clone(self);
            spinner.connect_changed(move || self_c.inform_contributions_changed());
            let self_c = Rc::clone(self);
            spinner.connect_remove_me(move |paint| self_c.inform_removal_requested(paint));
            self.spinners.borrow_mut().insert(index, spinner);
            self.repack_all();
            self.frame.show_all();
        } else {
            // quietly ignore request to add a paint already in the mixer
        }
    }
}
