// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::cell::RefCell;
use std::rc::Rc;

use colour_math::{IntoRGB, ScalarAttributeType};
use colour_math_gtk::colour_edit::ColourEditor;
use gtk3_ext::{
    gtk::{self, Button, prelude::*},
    sav_state::{ConditionalWidgetGroups, MaskedCondns, WidgetStatesControlled},
    wrapper::*,
};

use epaint::legacy_paint::LegacyPaint;
use epaint::properties::{Properties, Property, PropertyType, PropertyTypes};

use crate::properties::{PropertyEntries, PropertyEntry};
use crate::sav_state::*;

type AddCallback = Box<dyn Fn(&LegacyPaint)>;
type AcceptCallback = Box<dyn Fn(&str, &LegacyPaint)>;
type ChangeCallback = Box<dyn Fn(u64)>;

const CHANGED_MASK: u64 = SAV_ID_CHANGED
    + SAV_NAME_CHANGED
    + SAV_NOTES_CHANGED
    + SAV_RGB_CHANGED
    + SAV_FINISH_CHANGED
    + SAV_PERMANENCE_CHANGED
    + SAV_TRANSPARENCY_CHANGED
    + SAV_FLUORESCENCE_CHANGED
    + SAV_METALLICNESS_CHANGED
    + SAV_OPACITY_CHANGED
    + SAV_LIGHTFASTNESS_CHANGED
    + SAV_GRANULATION_CHANGED
    + SAV_STAINING_CHANGED
    + SAV_LUMINESCENCE_CHANGED;

#[cfg(feature = "paints_have_ids")]
const SAV_KEY_READY: u64 = SAV_ID_READY + SAV_NAME_READY;
#[cfg(not(feature = "paints_have_ids"))]
const SAV_KEY_READY: u64 = SAV_NAME_READY;

pub trait PropertySavFlag {
    fn sav_flag(&self) -> u64;
}

impl PropertySavFlag for PropertyType {
    fn sav_flag(&self) -> u64 {
        match self {
            PropertyType::Finish => SAV_FINISH_CHANGED,
            PropertyType::Transparency => SAV_TRANSPARENCY_CHANGED,
            PropertyType::Metallicness => SAV_METALLICNESS_CHANGED,
            PropertyType::Opacity => SAV_OPACITY_CHANGED,
            PropertyType::Permanence => SAV_PERMANENCE_CHANGED,
            PropertyType::Luminescence => SAV_LIGHTFASTNESS_CHANGED,
            PropertyType::Granulation => SAV_GRANULATION_CHANGED,
            PropertyType::Staining => SAV_STAINING_CHANGED,
            PropertyType::Lightfastness => SAV_GRANULATION_CHANGED,
            PropertyType::Fluorescence => SAV_FLUORESCENCE_CHANGED,
        }
    }
}

#[derive(PWO, Wrapper)]
pub struct PaintEditor {
    vbox: gtk::Box,
    #[cfg(feature = "paints_have_ids")]
    id_entry: gtk::Entry,
    name_entry: gtk::Entry,
    notes_entry: gtk::Entry,
    colour_editor: Rc<ColourEditor>,
    property_entries: Vec<Rc<PropertyEntry>>,
    buttons: ConditionalWidgetGroups<gtk::Button>,
    current_paint: RefCell<Option<LegacyPaint>>,
    add_callbacks: RefCell<Vec<AddCallback>>,
    accept_callbacks: RefCell<Vec<AcceptCallback>>,
    change_callbacks: RefCell<Vec<ChangeCallback>>,
}

impl PaintEditor {
    pub fn new(attributes: &[ScalarAttributeType], property_types: &PropertyTypes) -> Rc<Self> {
        let vbox = gtk::Box::new(gtk::Orientation::Vertical, 0);
        let grid = gtk::Grid::builder().hexpand(true).build();
        vbox.pack_start(&grid, false, false, 0);

        let mut row = 1;
        #[cfg(feature = "paints_have_ids")]
        let id_entry = gtk::Entry::builder().hexpand(true).build();
        #[cfg(feature = "paints_have_ids")]
        {
            let label = gtk::Label::builder()
                .label("Id:")
                .halign(gtk::Align::End)
                .build();
            grid.attach(&label, 0, row, 1, 1);
            grid.attach(&id_entry, 1, row, 1, 1);
            row += 1;
        }

        let label = gtk::Label::builder()
            .label("Name:")
            .halign(gtk::Align::End)
            .build();
        grid.attach(&label, 0, row, 1, 1);
        let name_entry = gtk::Entry::builder().hexpand(true).build();
        grid.attach(&name_entry, 1, row, 1, 1);
        row += 1;

        let label = gtk::Label::builder()
            .label("Notes:")
            .halign(gtk::Align::End)
            .build();
        grid.attach(&label, 0, row, 1, 1);
        let notes_entry = gtk::Entry::builder().hexpand(true).build();
        grid.attach(&notes_entry, 1, row, 1, 1);
        row += 1;

        let property_entries: Vec<Rc<PropertyEntry>> = property_types.property_entries().collect();

        // let mut row: i32 = 3;
        for property_entry in property_entries.iter() {
            grid.attach(&property_entry.prompt(gtk::Align::End), 0, row, 1, 1);
            grid.attach(property_entry.pwo(), 1, row, 1, 1);
            row += 1;
        }

        let add_btn = gtk::Button::builder().label("Add").build();
        let accept_btn = gtk::Button::builder().label("Accept").build();
        let reset_btn = gtk::Button::builder().label("Reset").build();
        let colour_editor = ColourEditor::builder()
            .attributes(attributes)
            .extra_buttons(&[add_btn.clone(), accept_btn.clone(), reset_btn.clone()])
            .build();
        vbox.pack_start(colour_editor.pwo(), true, true, 0);
        let buttons = ConditionalWidgetGroups::<Button>::builder()
            .widget_states_controlled(WidgetStatesControlled::Sensitivity)
            .build::<gtk::Button>();
        buttons
            .add_widget("add", &add_btn, SAV_KEY_READY + SAV_NOT_EDITING)
            .expect("Duplicate key or button: add");
        buttons
            .add_widget(
                "accept",
                &accept_btn,
                SAV_KEY_READY + SAV_HAS_CHANGES + SAV_EDITING,
            )
            .expect("Duplicate key or button: accept");
        buttons
            .add_widget("reset", &reset_btn, 0)
            .expect("Duplicate key or button: reset");
        let bpe = Rc::new(Self {
            vbox,
            #[cfg(feature = "paints_have_ids")]
            id_entry,
            name_entry,
            notes_entry,
            colour_editor,
            property_entries,
            buttons,
            current_paint: RefCell::new(None),
            add_callbacks: RefCell::new(Vec::new()),
            accept_callbacks: RefCell::new(Vec::new()),
            change_callbacks: RefCell::new(Vec::new()),
        });

        let bpe_c = Rc::clone(&bpe);
        add_btn.connect_clicked(move |_| bpe_c.process_add_action());

        let bpe_c = Rc::clone(&bpe);
        accept_btn.connect_clicked(move |_| bpe_c.process_accept_action());

        let bpe_c = Rc::clone(&bpe);
        reset_btn.connect_clicked(move |_| bpe_c.process_reset_action());

        #[cfg(feature = "paints_have_ids")]
        {
            let bpe_c = Rc::clone(&bpe);
            bpe.id_entry.connect_changed(move |entry| {
                let mut masked_condns = MaskedCondns {
                    condns: 0,
                    mask: crate::sav_state::SAV_ID_READY + crate::sav_state::SAV_ID_CHANGED,
                };
                if entry.text_length() > 0 {
                    masked_condns.condns += crate::sav_state::SAV_ID_READY;
                };
                if let Some(paint) = bpe_c.current_paint.borrow().as_ref()
                    && paint.id != entry.text()
                {
                    masked_condns.condns += crate::sav_state::SAV_ID_CHANGED;
                }
                bpe_c.buttons.update_condns(masked_condns);
                bpe_c.update_has_changes();
                bpe_c.inform_changed();
            });
        }

        let bpe_c = Rc::clone(&bpe);
        bpe.name_entry.connect_changed(move |entry| {
            let mut masked_condns = MaskedCondns {
                condns: 0,
                mask: SAV_NAME_READY + SAV_NAME_CHANGED,
            };
            if entry.text_length() > 0 {
                masked_condns.condns += SAV_NAME_READY;
            };
            if let Some(paint) = bpe_c.current_paint.borrow().as_ref()
                && paint.name != entry.text()
            {
                masked_condns.condns += SAV_NAME_CHANGED;
            }
            bpe_c.buttons.update_condns(masked_condns);
            bpe_c.update_has_changes();
            bpe_c.inform_changed();
        });

        let bpe_c = Rc::clone(&bpe);
        bpe.notes_entry.connect_changed(move |entry| {
            let mut masked_condns = MaskedCondns {
                condns: 0,
                mask: SAV_NOTES_READY + SAV_NOTES_CHANGED,
            };
            if entry.text_length() > 0 {
                masked_condns.condns += SAV_NOTES_READY;
            };
            if let Some(paint) = bpe_c.current_paint.borrow().as_ref()
                && paint.notes != entry.text()
            {
                masked_condns.condns += SAV_NOTES_CHANGED;
            }
            bpe_c.buttons.update_condns(masked_condns);
            bpe_c.update_has_changes();
            bpe_c.inform_changed();
        });

        let bpe_c = Rc::clone(&bpe);
        bpe.colour_editor.connect_changed(move |hcv| {
            let mut masked_condns = MaskedCondns {
                condns: 0,
                mask: SAV_RGB_CHANGED,
            };
            if let Some(paint) = bpe_c.current_paint.borrow().as_ref()
                && paint.colour != hcv.into_rgb::<u8>()
            {
                masked_condns.condns += SAV_RGB_CHANGED;
            }
            bpe_c.buttons.update_condns(masked_condns);
            bpe_c.update_has_changes();
            bpe_c.inform_changed();
        });

        for property_entry in bpe.property_entries.iter() {
            let sav_condn = property_entry.property_type().sav_flag();
            let bpe_c = Rc::clone(&bpe);
            property_entry.connect_changed(move |property_entry| {
                if let Some(paint) = bpe_c.current_paint.borrow().as_ref() {
                    let mut masked_condns = MaskedCondns {
                        condns: 0,
                        mask: sav_condn,
                    };
                    let property = paint
                        .properties
                        .get_property(property_entry.property_type())
                        .expect("programmer error");
                    if property != property_entry.value() {
                        masked_condns.condns += sav_condn;
                    }
                    bpe_c.buttons.update_condns(masked_condns);
                    bpe_c.update_has_changes();
                    bpe_c.inform_changed();
                }
            })
        }

        // NB: needed to correctly set the current state
        bpe.set_current_paint(None);
        bpe.update_has_changes();

        bpe
    }

    fn update_has_changes(&self) {
        let mut masked_condns = MaskedCondns {
            condns: 0,
            mask: SAV_HAS_CHANGES,
        };
        if self.current_paint.borrow().is_some() {
            if self.buttons.current_condns() & CHANGED_MASK != 0 {
                masked_condns.condns = SAV_HAS_CHANGES;
            }
        } else if self.buttons.current_condns() & SAV_KEY_READY != 0 {
            masked_condns.condns = SAV_HAS_CHANGES;
        }
        self.buttons.update_condns(masked_condns);
    }

    fn paint_from_entries(&self) -> LegacyPaint {
        let properties: Properties =
            Properties(self.property_entries.iter().map(|e| e.value()).collect());
        LegacyPaint {
            #[cfg(feature = "paints_have_ids")]
            id: self.id_entry.text().to_string(),
            colour: self.colour_editor.hcv().into_rgb(),
            name: self.name_entry.text().to_string(),
            notes: self.notes_entry.text().to_string(),
            properties,
        }
    }

    fn process_add_action(&self) {
        let paint = self.paint_from_entries();
        self.set_current_paint(Some(&paint));
        self.update_has_changes();
        for callback in self.add_callbacks.borrow().iter() {
            callback(&paint);
        }
    }

    fn process_accept_action(&self) {
        let edited_paint = self
            .current_paint
            .borrow()
            .clone()
            .expect("programming error");
        let paint = self.paint_from_entries();
        self.set_current_paint(Some(&paint));
        self.update_has_changes();
        for callback in self.accept_callbacks.borrow().iter() {
            callback(&edited_paint.name, &paint);
        }
    }

    fn process_reset_action(&self) {
        if self.buttons.current_condns() & SAV_HAS_CHANGES != 0 {
            if self.buttons.current_condns() & SAV_KEY_READY != 0 {
                let buttons = &[
                    ("Cancel", gtk::ResponseType::Other(0)),
                    ("Save and Continue", gtk::ResponseType::Other(1)),
                    ("Continue Discarding Changes", gtk::ResponseType::Other(2)),
                ];
                match self.ask_question("There are unsaved changes!", None, buttons) {
                    gtk::ResponseType::Other(0) => return,
                    gtk::ResponseType::Other(1) => {
                        if self.buttons.current_condns() & SAV_EDITING != 0 {
                            self.process_accept_action()
                        } else {
                            self.process_add_action()
                        }
                    }
                    _ => (),
                }
            } else {
                let buttons = &[
                    ("Cancel", gtk::ResponseType::Cancel),
                    ("Continue Discarding Changes", gtk::ResponseType::Accept),
                ];
                if self.ask_question("There are unsaved changes!", None, buttons)
                    == gtk::ResponseType::Cancel
                {
                    return;
                }
            }
        }
        self.set_current_paint(None);
        #[cfg(feature = "paints_have_ids")]
        self.id_entry.set_text("");
        self.name_entry.set_text("");
        self.notes_entry.set_text("");
        // NB: do not reset properties
        self.colour_editor.reset();
        self.update_has_changes();
    }

    fn set_current_paint(&self, paint: Option<&LegacyPaint>) {
        let mut masked_condns = MaskedCondns {
            condns: 0,
            mask: SAV_EDITING + SAV_NOT_EDITING + CHANGED_MASK,
        };
        if let Some(paint) = paint {
            *self.current_paint.borrow_mut() = Some(paint.clone());
            masked_condns.condns = SAV_EDITING;
        } else {
            *self.current_paint.borrow_mut() = None;
            masked_condns.condns = SAV_NOT_EDITING;
        };
        self.buttons.update_condns(masked_condns);
    }

    pub fn edit(&self, paint: &LegacyPaint) {
        self.set_current_paint(Some(paint));
        self.name_entry.set_text(&paint.name);
        self.notes_entry.set_text(&paint.notes);
        self.colour_editor.set_colour(&paint.colour);
        for (property_entry, value) in self
            .property_entries
            .iter()
            .zip(paint.properties.iter().map(|p| p.value()))
        {
            let property = Property::from((property_entry.property_type(), value));
            property_entry.set_value(Some(property))
        }
        self.update_has_changes();
    }

    pub fn un_edit(&self, name: &str) {
        let is_being_edited = if let Some(paint) = self.current_paint.borrow().as_ref() {
            name == paint.name
        } else {
            false
        };
        if is_being_edited {
            self.set_current_paint(None);
            self.update_has_changes();
        }
    }

    pub fn connect_add_action<F: Fn(&LegacyPaint) + 'static>(&self, callback: F) {
        self.add_callbacks.borrow_mut().push(Box::new(callback))
    }

    pub fn connect_accept_action<F: Fn(&str, &LegacyPaint) + 'static>(&self, callback: F) {
        self.accept_callbacks.borrow_mut().push(Box::new(callback))
    }

    pub fn inform_changed(&self) {
        let status = self.buttons.current_condns();
        for callback in self.change_callbacks.borrow().iter() {
            callback(status)
        }
    }

    pub fn connect_changed<F: Fn(u64) + 'static>(&self, callback: F) {
        self.change_callbacks.borrow_mut().push(Box::new(callback))
    }

    pub fn hard_reset(&self) {
        self.set_current_paint(None);
        #[cfg(feature = "paints_have_ids")]
        self.id_entry.set_text("");
        self.name_entry.set_text("");
        self.notes_entry.set_text("");
        for property_entry in self.property_entries.iter() {
            property_entry.set_value(None)
        }
        self.colour_editor.reset();
        self.update_has_changes();
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.buttons.current_condns() & SAV_HAS_CHANGES != 0
    }
}
