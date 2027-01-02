// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::fs::File;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use serde::{Serialize, de::DeserializeOwned};

use colour_math::ScalarAttributeType;
use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math_beigui::{ColourAttributeType, ColouredItemKey};

use epaint::PaintRangeId;
use epaint::paint::Paint;
use epaint::paint_medium::PaintMedium;
use epaint::paint_range::PaintRange;

use crate::{
    ButtonBar, ButtonItem, ColouredItem, ContextMenu, PaintEditor, PaintHueWheel, PaintRangeTable,
    TakenPaint, TextEntry,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FactoryTab {
    #[default]
    PaintList,
    HueWheel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactoryToolbarOp {
    New,
    Load,
    Save,
    SaveAs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactoryEditorOp {
    Commit,
    Reset,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FactoryPaintOp {
    Edit,
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FactoryAction {
    None,
    LoadRequested,
    SaveAsRequested,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PendingConfirm {
    RemovePaint(ColouredItemKey),
    EditDiscardingChanges(ColouredItemKey),
    ResetDiscardingRange,
    LoadDiscardingRange,
}

pub struct PaintFactory<M: PaintMedium> {
    pub series_name_entry: TextEntry,
    pub proprietor_entry: TextEntry,
    pub paint_table: PaintRangeTable<M, FactoryPaintOp>,
    pub hue_wheel: PaintHueWheel<FactoryPaintOp>,
    pub paint_editor: PaintEditor<M>,
    pub active_tab: FactoryTab,
    pub current_path: Option<PathBuf>,
    pub saved_digest: Vec<u8>,
    pub pending_confirm: Option<PendingConfirm>,
    pub status_message: String,
    pub toolbar: ButtonBar<FactoryToolbarOp>,
    pub editor_buttons: ButtonBar<FactoryEditorOp>,
}

impl<M: PaintMedium> PaintFactory<M>
where
    PaintRange<M>: Serialize + DeserializeOwned,
{
    pub fn builder() -> PaintFactoryBuilder<M> {
        PaintFactoryBuilder::default()
    }

    pub fn range_id(&self) -> &PaintRangeId {
        self.paint_table.paint_range.range_id()
    }

    pub fn is_saveable(&self) -> bool {
        let id = self.range_id();
        !id.proprietor.trim().is_empty() && !id.range_name.trim().is_empty()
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
                let cs_key = paint.coloured_item_key();
                self.add_or_replace_paint(paint);
                self.status_message = format!("Added paint '{key}'");
                self.paint_table.selected_key = Some(cs_key.to_owned());
                self.hue_wheel.selected_key = Some(cs_key);
            }
            Ok(TakenPaint::Edited { edited, original }) => {
                if edited.key() != original.key() {
                    let _ = self.paint_table.paint_range.remove(original.key());
                    self.hue_wheel.remove_paint(&original.coloured_item_key());
                }
                let key = edited.key().to_string();
                let cs_key = edited.coloured_item_key();
                self.add_or_replace_paint(edited);
                self.status_message = format!("Updated paint '{key}'");
                self.paint_table.selected_key = Some(cs_key.to_owned());
                self.hue_wheel.selected_key = Some(cs_key);
            }
            Err(err) => {
                self.status_message = err.to_string();
            }
        }
    }

    fn add_or_replace_paint(&mut self, paint: Paint<M>) {
        if let Some(old) = self.paint_table.paint_range.add(paint.clone()) {
            self.hue_wheel.remove_paint(&old.coloured_item_key());
        }
        self.hue_wheel.add_paint(&paint);
    }

    pub fn request_edit_paint(&mut self, key: &ColouredItemKey) {
        if self.paint_editor.has_changes() {
            self.pending_confirm = Some(PendingConfirm::EditDiscardingChanges(key.to_owned()));
        } else {
            self.perform_edit_paint(key);
        }
    }

    pub fn perform_edit_paint(&mut self, key: &ColouredItemKey) {
        if let Some(paint) = self.paint_table.paint_range.get_paint(key.id()).cloned() {
            self.paint_editor.edit_paint(&paint);
            self.paint_table.selected_key = Some(paint.coloured_item_key());
            self.hue_wheel.selected_key = Some(paint.coloured_item_key());
            self.status_message = format!("Editing '{}:{}'", paint.id, paint.name);
        }
    }

    pub fn request_remove_paint(&mut self, key: &ColouredItemKey) {
        self.pending_confirm = Some(PendingConfirm::RemovePaint(key.to_owned()));
    }

    pub fn perform_remove_paint(&mut self, key: &ColouredItemKey) {
        if let Some(paint) = self.paint_table.remove_paint(key) {
            self.hue_wheel.remove_paint(&paint.coloured_item_key());
            if self
                .paint_editor
                .edited_paint
                .as_ref()
                .is_some_and(|p| p.key() == key.id())
            {
                self.paint_editor.reset();
            }
            self.status_message = format!("Removed paint '{}:{}'", paint.id, paint.name);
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
        self.hue_wheel.clear();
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
        self.series_name_entry.text = new_range.range_id().range_name.clone();
        self.proprietor_entry.text = new_range.range_id().proprietor.clone();
        for paint in new_range.paints() {
            self.hue_wheel.add_paint(paint);
        }
        self.saved_digest = new_range.digest().unwrap_or_default();
        self.paint_table.paint_range = new_range;
        self.current_path = Some(path.to_path_buf());
        self.status_message = format!("Loaded '{}'", path.display());
        Ok(())
    }

    pub fn sync_button_states(&mut self) {
        let can_save_as = self.is_saveable();
        let can_save = can_save_as && self.range_needs_saving();
        self.toolbar.set_enabled(&FactoryToolbarOp::Save, can_save);
        self.toolbar
            .set_enabled(&FactoryToolbarOp::SaveAs, can_save_as);

        let is_editing = self.paint_editor.is_editing();
        let can_commit =
            self.paint_editor.is_ready() && (!is_editing || self.paint_editor.has_changes());
        let can_reset = is_editing || self.paint_editor.has_changes();
        if let Some(btn) = self
            .editor_buttons
            .items
            .iter_mut()
            .find(|b| b.action == FactoryEditorOp::Commit)
        {
            btn.label = Some(if is_editing {
                "Accept Changes"
            } else {
                "Add Paint"
            });
            btn.enabled = can_commit;
        }
        self.editor_buttons
            .set_enabled(&FactoryEditorOp::Reset, can_reset);
    }

    pub fn apply_toolbar_op(&mut self, op: FactoryToolbarOp) -> FactoryAction {
        match op {
            FactoryToolbarOp::New => {
                self.request_reset();
                FactoryAction::None
            }
            FactoryToolbarOp::Load => {
                if self.needs_saving() {
                    self.pending_confirm = Some(PendingConfirm::LoadDiscardingRange);
                    FactoryAction::None
                } else {
                    FactoryAction::LoadRequested
                }
            }
            FactoryToolbarOp::Save => {
                if let Some(path) = self.current_path.clone() {
                    if let Err(err) = self.write_to_file(path) {
                        self.status_message = format!("Save failed: {err}");
                    }
                    FactoryAction::None
                } else {
                    FactoryAction::SaveAsRequested
                }
            }
            FactoryToolbarOp::SaveAs => FactoryAction::SaveAsRequested,
        }
    }

    pub fn apply_editor_op(&mut self, op: FactoryEditorOp) {
        match op {
            FactoryEditorOp::Commit => self.commit_editor_paint(),
            FactoryEditorOp::Reset => {
                self.paint_editor.reset();
                self.paint_table.selected_key = None;
                self.hue_wheel.selected_key = None;
                self.status_message = String::from("Editor reset");
            }
        }
    }

    pub fn apply_menu_action(&mut self, op: FactoryPaintOp, key: &ColouredItemKey) {
        match op {
            FactoryPaintOp::Edit => self.request_edit_paint(key),
            FactoryPaintOp::Remove => self.request_remove_paint(key),
        }
    }
}

#[derive(Debug, Default)]
pub struct PaintFactoryBuilder<M: PaintMedium> {
    table_width: Option<UFDRNum>,
    table_attr_types: Option<Vec<ColourAttributeType>>,
    wheel_attr_types: Option<Vec<ScalarAttributeType>>,
    phantom_data: PhantomData<M>,
}

impl<M: PaintMedium> PaintFactoryBuilder<M> {
    pub fn table_width(&mut self, table_width: UFDRNum) -> &mut Self {
        self.table_width = Some(table_width);
        self
    }

    pub fn table_attr_types(&mut self, table_attr_types: &[ColourAttributeType]) -> &mut Self {
        self.table_attr_types = Some(table_attr_types.to_vec());
        self
    }

    pub fn wheel_attr_types(&mut self, wheel_attr_types: &[ScalarAttributeType]) -> &mut Self {
        self.wheel_attr_types = Some(wheel_attr_types.to_vec());
        self
    }

    pub fn build(&self) -> PaintFactory<M>
    where
        M: DeserializeOwned,
    {
        let paint_range = PaintRange::<M>::default();
        let saved_digest = paint_range.digest().unwrap_or_default();

        let mut series_name_entry = TextEntry::required("Series Name:");
        series_name_entry.set_min_width(UFDRNum::from(340u32));
        let mut proprietor_entry = TextEntry::required("Proprietor:");
        proprietor_entry.set_min_width(UFDRNum::from(340u32));

        let mut paint_table_builder = PaintRangeTable::<M, FactoryPaintOp>::builder();
        paint_table_builder.context_menu(
            ContextMenu::new()
                .item("Edit", FactoryPaintOp::Edit)
                .item("Remove", FactoryPaintOp::Remove),
        );
        if let Some(table_width) = self.table_width {
            paint_table_builder.width(table_width);
        }
        if let Some(ref attr_types) = self.table_attr_types {
            paint_table_builder.attr_types(&attr_types);
        }
        let paint_table = paint_table_builder.build(paint_range);

        let mut hue_wheel_builder = PaintHueWheel::<FactoryPaintOp>::builder();
        hue_wheel_builder.context_menu(
            ContextMenu::new()
                .item("Edit", FactoryPaintOp::Edit)
                .item("Remove", FactoryPaintOp::Remove),
        );
        if let Some(ref attributes) = self.wheel_attr_types {
            hue_wheel_builder.scalar_attributes(&attributes);
        }
        let hue_wheel = hue_wheel_builder.build();

        let mut toolbar = ButtonBar::new().icon_size(18);
        toolbar
            .add_item(
                ButtonItem::builder(FactoryToolbarOp::New)
                    .label("New")
                    .icon_name("colln_new")
                    .tooltip("Start a new paint collection")
                    .build(),
            )
            .add_item(
                ButtonItem::builder(FactoryToolbarOp::Load)
                    .label("Load")
                    .icon_name("colln_load")
                    .tooltip("Load a paint collection from file")
                    .build(),
            )
            .add_item(
                ButtonItem::builder(FactoryToolbarOp::Save)
                    .label("Save")
                    .icon_name("colln_save")
                    .tooltip("Save collection to current file")
                    .enabled(false)
                    .build(),
            )
            .add_item(
                ButtonItem::builder(FactoryToolbarOp::SaveAs)
                    .label("Save As")
                    .icon_name("colln_save_as")
                    .tooltip("Save collection to a new file")
                    .enabled(false)
                    .build(),
            );

        let mut editor_buttons = ButtonBar::new();
        editor_buttons
            .add_item(
                ButtonItem::builder(FactoryEditorOp::Commit)
                    .label("Add Paint")
                    .enabled(false)
                    .build(),
            )
            .add_item(
                ButtonItem::builder(FactoryEditorOp::Reset)
                    .label("New / Reset")
                    .enabled(false)
                    .build(),
            );

        let mut factory = PaintFactory::<M> {
            series_name_entry,
            proprietor_entry,
            paint_table,
            hue_wheel,
            paint_editor: PaintEditor::builder().build(),
            active_tab: FactoryTab::PaintList,
            current_path: None,
            saved_digest,
            pending_confirm: None,
            status_message: String::from("Ready"),
            editor_buttons,
            toolbar,
        };
        factory.sync_button_states();

        factory
    }
}
