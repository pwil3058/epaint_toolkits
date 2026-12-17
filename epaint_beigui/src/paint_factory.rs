// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::fs::File;
use std::path::{Path, PathBuf};

use serde::{Serialize, de::DeserializeOwned};

use colour_math::ScalarAttributeType;
use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math_beigui::{ColourAttributeType, HueWheel, MakeColouredShape};

use epaint::PaintRangeId;
use epaint::new_paint::Paint;
use epaint::paint_medium::PaintMedium;
use epaint::paint_range::PaintRange;

use crate::{PaintEditor, PaintRangeTable, TakenPaint, TextEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FactoryTab {
    #[default]
    PaintList,
    HueWheel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactoryAction {
    None,
    LoadRequested,
    SaveAsRequested,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingConfirm {
    RemovePaint(String),
    EditDiscardingChanges(String),
    ResetDiscardingRange,
    LoadDiscardingRange,
}

pub struct PaintFactory<M: PaintMedium> {
    pub series_name_entry: TextEntry,
    pub proprietor_entry: TextEntry,
    pub paint_table: PaintRangeTable<M>,
    pub hue_wheel: HueWheel,
    pub paint_editor: PaintEditor<M>,
    pub active_tab: FactoryTab,
    pub current_path: Option<PathBuf>,
    pub saved_digest: Vec<u8>,
    pub pending_confirm: Option<PendingConfirm>,
    pub status_message: String,
}

impl<M: PaintMedium> PaintFactory<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn new(
        table_width: UFDRNum,
        editor_attr_types: &[ColourAttributeType],
        wheel_attr_types: &[ScalarAttributeType],
    ) -> Self {
        let paint_range = PaintRange::<M>::default();
        let saved_digest = paint_range.digest().unwrap_or_default();

        let mut hue_wheel = HueWheel::new();
        if let Some(&first_attr) = wheel_attr_types.first() {
            hue_wheel.set_scalar_attribute(first_attr);
        }

        let mut series_name_entry = TextEntry::required("Series Name:");
        series_name_entry.set_min_width(UFDRNum::from(340u32));
        let mut proprietor_entry = TextEntry::required("Proprietor:");
        proprietor_entry.set_min_width(UFDRNum::from(340u32));

        Self {
            series_name_entry,
            proprietor_entry,
            paint_table: PaintRangeTable::new(table_width, paint_range, editor_attr_types),
            hue_wheel,
            paint_editor: PaintEditor::builder(editor_attr_types).build(),
            active_tab: FactoryTab::PaintList,
            current_path: None,
            saved_digest,
            pending_confirm: None,
            status_message: String::from("Ready"),
        }
    }

    pub fn range_id(&self) -> &PaintRangeId {
        self.paint_table.paint_range.range_id()
    }

    pub fn is_saveable(&self) -> bool {
        let id = self.range_id();
        !id.proprietor.trim().is_empty() && !id.name.trim().is_empty()
    }

    pub fn range_needs_saving(&self) -> bool {
        self.paint_table
            .paint_range
            .digest()
            .map(|d| d != self.saved_digest)
            .unwrap_or(true)
    }

    pub fn needs_saving(&self) -> bool {
        self.range_needs_saving() || self.paint_editor.has_changes()
    }

    /// Returns `(icon_name, tooltip)` for the far-right save status indicator.
    pub fn save_status_icon(&self) -> (&'static str, &'static str) {
        if self.paint_editor.has_changes() {
            (
                "needs_save_not_ready",
                "Unsaved changes in the paint editor",
            )
        } else if self.range_needs_saving() {
            if self.is_saveable() {
                ("needs_save_ready", "Collection modified — ready to save")
            } else {
                (
                    "needs_save_not_ready",
                    "Collection modified — Series Name and Proprietor are required to save",
                )
            }
        } else {
            ("up_to_date", "Collection is up to date")
        }
    }

    pub fn sync_range_id_from_entries(&mut self) {
        self.paint_table
            .paint_range
            .set_range_name(&self.series_name_entry.text);
        self.paint_table
            .paint_range
            .set_proprietor(&self.proprietor_entry.text);
    }

    pub fn commit_editor_paint(&mut self) {
        match self.paint_editor.take_paint() {
            Ok(TakenPaint::New(paint)) => {
                let key = paint.key().to_string();
                self.add_or_replace_paint(paint);
                self.paint_table.selected_key = Some(key.clone());
                self.status_message = format!("Added paint '{key}'");
            }
            Ok(TakenPaint::Edited { edited, original }) => {
                if edited.key() != original.key() {
                    let _ = self.paint_table.paint_range.remove(original.key());
                    let _ = self.hue_wheel.remove_item(original.key());
                }
                let key = edited.key().to_string();
                self.add_or_replace_paint(edited);
                self.paint_table.selected_key = Some(key.clone());
                self.status_message = format!("Updated paint '{key}'");
            }
            Err(err) => {
                self.status_message = err.to_string();
            }
        }
    }

    fn add_or_replace_paint(&mut self, paint: Paint<M>) {
        if let Some(old) = self.paint_table.paint_range.add(paint.clone()) {
            let _ = self.hue_wheel.remove_item(old.key());
        }
        self.hue_wheel.add_item(paint.coloured_shape());
    }

    pub fn request_edit_paint(&mut self, key: &str) {
        if self.paint_editor.has_changes() {
            self.pending_confirm = Some(PendingConfirm::EditDiscardingChanges(key.to_string()));
        } else {
            self.perform_edit_paint(key);
        }
    }

    pub fn perform_edit_paint(&mut self, key: &str) {
        if let Some(paint) = self.paint_table.paint_range.get_paint(key).cloned() {
            self.paint_editor.edit_paint(&paint);
            self.paint_table.selected_key = Some(key.to_string());
            self.status_message = format!("Editing '{key}'");
        }
    }

    pub fn request_remove_paint(&mut self, key: &str) {
        self.pending_confirm = Some(PendingConfirm::RemovePaint(key.to_string()));
    }

    pub fn perform_remove_paint(&mut self, key: &str) {
        if self.paint_table.paint_range.remove(key).is_ok() {
            let _ = self.hue_wheel.remove_item(key);
            if self.paint_table.selected_key.as_deref() == Some(key) {
                self.paint_table.selected_key = None;
            }
            if self
                .paint_editor
                .edited_paint
                .as_ref()
                .is_some_and(|p| p.key() == key)
            {
                self.paint_editor.reset();
            }
            self.status_message = format!("Removed paint '{key}'");
        }
    }

    pub fn request_reset(&mut self) {
        if self.needs_saving() {
            self.pending_confirm = Some(PendingConfirm::ResetDiscardingRange);
        } else {
            self.unguarded_reset();
        }
    }

    pub fn unguarded_reset(&mut self) {
        self.paint_editor.reset();
        self.series_name_entry.reset();
        self.proprietor_entry.reset();
        self.paint_table.paint_range = PaintRange::default();
        self.paint_table.selected_key = None;
        self.hue_wheel.remove_all();
        self.current_path = None;
        self.saved_digest = self.paint_table.paint_range.digest().unwrap_or_default();
        self.status_message = String::from("New collection ready");
    }

    pub fn write_to_file(&mut self, path: impl AsRef<Path>) -> epaint::Result<()> {
        let path = path.as_ref();
        let mut file = File::create(path)?;
        let digest = self.paint_table.paint_range.write(&mut file)?;
        self.saved_digest = digest;
        self.current_path = Some(path.to_path_buf());
        self.status_message = format!("Saved '{}'", path.display());
        Ok(())
    }

    pub fn load_from_file(&mut self, path: impl AsRef<Path>) -> epaint::Result<()> {
        let path = path.as_ref();
        let mut file = File::open(path)?;
        let new_range = PaintRange::<M>::read(&mut file)?;
        self.unguarded_reset();
        self.series_name_entry.text = new_range.range_id().name.clone();
        self.proprietor_entry.text = new_range.range_id().proprietor.clone();
        for paint in new_range.paints() {
            self.hue_wheel.add_item(paint.coloured_shape());
        }
        self.saved_digest = new_range.digest().unwrap_or_default();
        self.paint_table.paint_range = new_range;
        self.current_path = Some(path.to_path_buf());
        self.status_message = format!("Loaded '{}'", path.display());
        Ok(())
    }
}
