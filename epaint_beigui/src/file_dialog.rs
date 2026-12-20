// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::path::{Path, PathBuf};

/// File extensions supported by `PaintRange`
pub const PAINT_FILE_EXTENSIONS: &[&str] = &["json", "epaint", "ron"];

fn configure_sync_dialog(
    title: &str,
    current_path: Option<&Path>,
    default_name: Option<&str>,
) -> rfd::FileDialog {
    let mut dialog = rfd::FileDialog::new()
        .set_title(title)
        .add_filter("Paint Range Files", PAINT_FILE_EXTENSIONS)
        .add_filter("All Files", &["*"]);

    if let Some(dir) = current_path.and_then(|p| p.parent())
        && dir.as_os_str() != ""
    {
        dialog = dialog.set_directory(dir);
    }

    if let Some(name) = current_path
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .or(default_name)
    {
        dialog = dialog.set_file_name(name);
    }

    dialog
}

fn configure_async_dialog(
    title: &str,
    current_path: Option<&Path>,
    default_name: Option<&str>,
) -> rfd::AsyncFileDialog {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_title(title)
        .add_filter("Paint Range Files", PAINT_FILE_EXTENSIONS)
        .add_filter("All Files", &["*"]);

    if let Some(dir) = current_path.and_then(|p| p.parent())
        && dir.as_os_str() != ""
    {
        dialog = dialog.set_directory(dir);
    }

    if let Some(name) = current_path
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .or(default_name)
    {
        dialog = dialog.set_file_name(name);
    }

    dialog
}

/// Synchronous file picker for `egui`
pub fn pick_paint_file(current_path: Option<&Path>) -> Option<PathBuf> {
    configure_sync_dialog("Load Paint Range", current_path, None).pick_file()
}

/// Synchronous Save-As picker for `egui`
pub fn save_paint_file(current_path: Option<&Path>, default_name: Option<&str>) -> Option<PathBuf> {
    configure_sync_dialog("Save Paint Range As", current_path, default_name).save_file()
}

/// Asynchronous file picker for `iced` (`Task::perform`)
pub async fn pick_paint_file_async(current_path: Option<PathBuf>) -> Option<PathBuf> {
    configure_async_dialog("Load Paint Range", current_path.as_deref(), None)
        .pick_file()
        .await
        .map(|h| h.path().to_path_buf())
}

/// Asynchronous Save-As picker for `iced` (`Task::perform`)
pub async fn save_paint_file_async(
    current_path: Option<PathBuf>,
    default_name: Option<String>,
) -> Option<PathBuf> {
    configure_async_dialog(
        "Save Paint Range As",
        current_path.as_deref(),
        default_name.as_deref(),
    )
    .save_file()
    .await
    .map(|h| h.path().to_path_buf())
}
