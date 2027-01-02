// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use colour_math::fixed_denominator_rational_numbers::UFDRNum;
use colour_math_beigui::{ColourAttributeType, ColouredItemKey};
use epaint::mixtures::{MixingSession, Mixture};
use epaint::paint_medium::PaintMedium;
use serde::{Serialize, de::DeserializeOwned};

use crate::{ButtonBar, ButtonItem, ContextMenu, MixtureList, MixtureSortColumn, TextEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionToolbarOp {
    New,
    Load,
    Save,
    SaveAs,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MixtureItemOp {
    Edit,
    Inspect,
    Remove,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionAction {
    None,
    LoadRequested,
    SaveAsRequested,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SessionConfirm {
    RemoveMixture(ColouredItemKey),
    ResetDiscardingSession,
    LoadDiscardingSession,
}

#[derive(Debug)]
pub struct MixingSessionEditor<M: PaintMedium> {
    pub toolbar: ButtonBar<SessionToolbarOp>,
    pub notes_entry: TextEntry,
    pub mixture_list: MixtureList<M, MixtureItemOp>,
    pub current_path: Option<PathBuf>,
    pub saved_digest: Vec<u8>,
    pub status_message: String,
    pub pending_confirm: Option<SessionConfirm>,
}

impl<M: PaintMedium> MixingSessionEditor<M>
where
    MixingSession<M>: Serialize + DeserializeOwned,
{
    pub fn builder() -> MixingSessionEditorBuilder<M> {
        MixingSessionEditorBuilder::default()
    }

    pub fn to_mixing_session(&self) -> MixingSession<M> {
        MixingSession {
            notes: self.notes_entry.text.clone(),
            mixtures: self.mixture_list.mixtures.clone(),
        }
    }

    pub fn is_saveable(&self) -> bool {
        !self.mixture_list.mixtures.is_empty() || !self.notes_entry.text.trim().is_empty()
    }

    pub fn needs_saving(&self) -> bool {
        let current_digest = self.to_mixing_session().digest().unwrap_or_default();
        current_digest != self.saved_digest
    }

    pub fn save_status_icon(&self) -> (&'static str, &'static str) {
        if self.needs_saving() {
            ("colln_needs_saving", "Session has unsaved changes")
        } else {
            ("colln_saved", "Session is saved")
        }
    }

    pub fn sync_button_states(&mut self) {
        let can_save_as = self.is_saveable();
        let can_save = can_save_as && self.needs_saving();
        self.toolbar.set_enabled(&SessionToolbarOp::Save, can_save);
        self.toolbar
            .set_enabled(&SessionToolbarOp::SaveAs, can_save_as);
    }

    pub fn add_or_update_mixture(&mut self, mixture: Mixture<M>) {
        let id = mixture.id.clone();
        let replaced = self.mixture_list.add_mixture(mixture).is_some();
        self.status_message = if replaced {
            format!("Updated mixture '{id}'")
        } else {
            format!("Added mixture '{id}'")
        };
        self.sync_button_states();
    }

    pub fn request_remove_mixture(&mut self, key: &ColouredItemKey) {
        self.pending_confirm = Some(SessionConfirm::RemoveMixture(key.clone()));
    }

    pub fn perform_remove_mixture(&mut self, key: &ColouredItemKey) {
        if let Some(mixture) = self.mixture_list.remove_mixture(key) {
            self.status_message = format!("Removed mixture '{}:{}'", mixture.id(), mixture.name());
        }
        self.sync_button_states();
    }

    pub fn apply_toolbar_op(&mut self, op: SessionToolbarOp) -> SessionAction {
        match op {
            SessionToolbarOp::New => {
                if self.needs_saving() {
                    self.pending_confirm = Some(SessionConfirm::ResetDiscardingSession);
                } else {
                    self.unguarded_reset();
                }
                SessionAction::None
            }
            SessionToolbarOp::Load => {
                if self.needs_saving() {
                    self.pending_confirm = Some(SessionConfirm::LoadDiscardingSession);
                    SessionAction::None
                } else {
                    SessionAction::LoadRequested
                }
            }
            SessionToolbarOp::Save => {
                if let Some(path) = self.current_path.clone() {
                    if let Err(err) = self.write_to_file(&path) {
                        self.status_message = format!("Save failed: {err}");
                    }
                    SessionAction::None
                } else {
                    SessionAction::SaveAsRequested
                }
            }
            SessionToolbarOp::SaveAs => SessionAction::SaveAsRequested,
        }
    }

    pub fn apply_menu_action(
        &mut self,
        op: MixtureItemOp,
        key: &ColouredItemKey,
    ) -> Option<Mixture<M>> {
        match op {
            MixtureItemOp::Edit => self.mixture_list.mixture(key.id()).cloned(),
            MixtureItemOp::Inspect => None,
            MixtureItemOp::Remove => {
                self.request_remove_mixture(key);
                None
            }
        }
    }

    pub fn unguarded_reset(&mut self) {
        self.notes_entry.text.clear();
        self.mixture_list.mixtures.clear();
        self.mixture_list.selected_key = None;
        self.mixture_list.sort_column = MixtureSortColumn::Id;
        self.mixture_list.sort_ascending = true;
        self.current_path = None;
        self.saved_digest = self.to_mixing_session().digest().unwrap_or_default();
        self.status_message = String::from("New mixing session");
        self.sync_button_states();
    }

    pub fn load_from_file(&mut self, path: &Path) -> Result<(), epaint::Error> {
        let file = File::open(path)?;
        let mut reader = BufReader::new(file);
        let session = MixingSession::<M>::read(&mut reader)?;
        self.notes_entry.text = session.notes;
        self.mixture_list.mixtures = session.mixtures;
        self.mixture_list.selected_key = None;
        self.current_path = Some(path.to_path_buf());
        self.saved_digest = self.to_mixing_session().digest().unwrap_or_default();
        self.status_message = format!("Loaded {}", path.display());
        self.sync_button_states();
        Ok(())
    }

    pub fn write_to_file(&mut self, path: &Path) -> Result<(), epaint::Error> {
        let session = self.to_mixing_session();
        let file = File::create(path)?;
        let mut writer = BufWriter::new(file);
        let digest = session.write(&mut writer)?;
        self.current_path = Some(path.to_path_buf());
        self.saved_digest = digest;
        self.status_message = format!("Saved {}", path.display());
        self.sync_button_states();
        Ok(())
    }
}

#[derive(Debug, Default)]
pub struct MixingSessionEditorBuilder<M: PaintMedium> {
    list_width: Option<UFDRNum>,
    list_attr_types: Option<Vec<ColourAttributeType>>,
    _medium: PhantomData<M>,
}

impl<M: PaintMedium> MixingSessionEditorBuilder<M>
where
    MixingSession<M>: Serialize + DeserializeOwned,
{
    pub fn list_width(&mut self, width: UFDRNum) -> &mut Self {
        self.list_width = Some(width);
        self
    }

    pub fn list_attr_types(&mut self, attr_types: &[ColourAttributeType]) -> &mut Self {
        self.list_attr_types = Some(attr_types.to_vec());
        self
    }

    pub fn build(&self) -> MixingSessionEditor<M> {
        let mut toolbar = ButtonBar::new().icon_size(18);
        toolbar
            .add_item(
                ButtonItem::builder(SessionToolbarOp::New)
                    .label("New")
                    .icon_name("colln_new")
                    .tooltip("Start a new mixing session")
                    .build(),
            )
            .add_item(
                ButtonItem::builder(SessionToolbarOp::Load)
                    .label("Load")
                    .icon_name("colln_load")
                    .tooltip("Load a mixing session from file")
                    .build(),
            )
            .add_item(
                ButtonItem::builder(SessionToolbarOp::Save)
                    .label("Save")
                    .icon_name("colln_save")
                    .tooltip("Save mixing session to current file")
                    .enabled(false)
                    .build(),
            )
            .add_item(
                ButtonItem::builder(SessionToolbarOp::SaveAs)
                    .label("Save As")
                    .icon_name("colln_save_as")
                    .tooltip("Save mixing session to a new file")
                    .enabled(false)
                    .build(),
            );

        let mut list_builder = MixtureList::<M, MixtureItemOp>::builder();
        if let Some(w) = self.list_width {
            list_builder.width(w);
        }
        if let Some(ref attrs) = self.list_attr_types {
            list_builder.attr_types(attrs);
        }
        list_builder.context_menu(
            ContextMenu::new()
                .item("Edit", MixtureItemOp::Edit)
                .item("Inspect", MixtureItemOp::Inspect)
                .item("Remove", MixtureItemOp::Remove),
        );

        let mut notes_entry = TextEntry::optional("Session Notes:");
        notes_entry.set_min_width(UFDRNum::from(480u32));

        let mut editor = MixingSessionEditor {
            toolbar,
            notes_entry,
            mixture_list: list_builder.build(),
            current_path: None,
            saved_digest: Vec::new(),
            status_message: String::from("Ready"),
            pending_confirm: None,
        };
        editor.saved_digest = editor.to_mixing_session().digest().unwrap_or_default();
        editor
    }
}
