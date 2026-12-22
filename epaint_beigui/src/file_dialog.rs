// Copyright (c) 2026 Peter Williams <pwil3058@bigpond.net.au> <pwil3058@gmail.com>.

use std::path::{Path, PathBuf};

use path_utilities::{absolute_path_buf, relative_path_buf_or_mine};

/// File extensions supported by `PaintRange`
pub const PAINT_FILE_EXTENSIONS: &[&str] = &["json", "epaint", "ron"];

const KEY_LAST_PAINT_FILE: &str = "epaint.last_paint_file";
const KEY_LAST_PAINT_DIR: &str = "epaint.last_paint_dir";

/// Returns the initial path (relative to cwd when possible) to pre-fill into the Load file entry:
/// prefers `current_path`, falling back to the last remembered file.
pub fn initial_load_path(current_path: Option<&Path>) -> Option<PathBuf> {
    let raw = current_path
        .map(Path::to_path_buf)
        .or_else(|| recollections::recall(KEY_LAST_PAINT_FILE).map(PathBuf::from))?;
    Some(relative_path_buf_or_mine(raw))
}

/// Returns the initial path (relative to cwd when possible) to pre-fill into the Save As file entry:
/// prefers `current_path`, falling back to `last_dir/<default_name>`.
pub fn initial_save_path(current_path: Option<&Path>, default_name: &str) -> PathBuf {
    let raw = if let Some(p) = current_path {
        p.to_path_buf()
    } else if let Some(dir) = recollections::recall(KEY_LAST_PAINT_DIR) {
        PathBuf::from(dir).join(default_name)
    } else {
        PathBuf::from(default_name)
    };
    relative_path_buf_or_mine(raw)
}

/// Saves the canonical absolute file path and parent directory to `recollections`
/// after a successful Load or Save.
pub fn remember_paint_path(path: &Path) {
    let abs = absolute_path_buf(path).unwrap_or_else(|_| path.to_path_buf());
    recollections::remember(KEY_LAST_PAINT_FILE, &abs.to_string_lossy());
    if let Some(dir) = abs.parent()
        && !dir.as_os_str().is_empty()
    {
        recollections::remember(KEY_LAST_PAINT_DIR, &dir.to_string_lossy());
    }
}

fn resolve_dir(current_path: Option<&Path>) -> Option<PathBuf> {
    current_path
        .and_then(|p| {
            let abs = absolute_path_buf(p).unwrap_or_else(|_| p.to_path_buf());
            if abs.is_dir() {
                Some(abs)
            } else {
                abs.parent()
                    .filter(|d| !d.as_os_str().is_empty())
                    .map(Path::to_path_buf)
            }
        })
        .or_else(|| recollections::recall(KEY_LAST_PAINT_DIR).map(PathBuf::from))
}

fn configure_sync_dialog(
    title: &str,
    current_path: Option<&Path>,
    default_name: Option<&str>,
) -> rfd::FileDialog {
    let mut dialog = rfd::FileDialog::new()
        .set_title(title)
        .add_filter("Paint Range Files", PAINT_FILE_EXTENSIONS)
        .add_filter("All Files", &["*"]);

    if let Some(dir) = resolve_dir(current_path) {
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

    if let Some(dir) = resolve_dir(current_path) {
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

/// Synchronous file picker for `egui`, returning a path relative to cwd when possible
pub fn pick_paint_file(current_path: Option<&Path>) -> Option<PathBuf> {
    configure_sync_dialog("Load Paint Range", current_path, None)
        .pick_file()
        .map(relative_path_buf_or_mine)
}

/// Synchronous Save-As picker for `egui`, returning a path relative to cwd when possible
pub fn save_paint_file(current_path: Option<&Path>, default_name: Option<&str>) -> Option<PathBuf> {
    configure_sync_dialog("Save Paint Range As", current_path, default_name)
        .save_file()
        .map(relative_path_buf_or_mine)
}

/// Asynchronous file picker for `iced` (`Task::perform`), returning a path relative to cwd when possible
pub async fn pick_paint_file_async(current_path: Option<PathBuf>) -> Option<PathBuf> {
    configure_async_dialog("Load Paint Range", current_path.as_deref(), None)
        .pick_file()
        .await
        .map(|h| relative_path_buf_or_mine(h.path()))
}

/// Asynchronous Save-As picker for `iced` (`Task::perform`), returning a path relative to cwd when possible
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
    .map(|h| relative_path_buf_or_mine(h.path()))
}
