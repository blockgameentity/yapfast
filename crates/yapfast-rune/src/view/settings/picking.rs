//! The system's file dialog for Settings' pages: Game Activity's Browse,
//! Appearance's font files and theme import, a desktop icon. The dialog
//! runs on the core's runtime; what it chose waits in a slot the page takes
//! from as the window next polls, woken by the window's waker.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

use yapfast_core::runtime::BackgroundTask;

use crate::window::Window;

/// What a page asked a file for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Game Activity: a game's executable.
    Game,
    /// Game Activity: a program never shown as a game.
    NeverGame,
    /// Appearance: a theme file to import.
    ThemeImport,
    /// Themes' editor: where to save the theme as a file.
    ThemeExport,
    /// Appearance: font files to draw the window in.
    Fonts,
    /// Window: a picture for the app's icon, or the tray's when false.
    Icon(bool),
}

/// What a dialog chose, and for what, until the window takes it.
type Chosen = Arc<Mutex<Option<(Purpose, Vec<PathBuf>)>>>;

/// The dialog's slot and its task, kept while it's open.
#[derive(Default)]
pub struct Picking {
    chosen: Chosen,
    task: Option<BackgroundTask<()>>,
}

impl Picking {
    /// What the dialog chose, once.
    pub fn take(&mut self) -> Option<(Purpose, Vec<PathBuf>)> {
        let chosen = self.chosen.lock().ok()?.take();
        if chosen.is_some() {
            self.task = None;
        }
        chosen
    }
}

/// Opens the dialog for `purpose`, titled `title`, with `filters` (a name
/// and extensions each); `many` lets it choose more than one.
pub(super) fn pick(
    w: &mut Window,
    purpose: Purpose,
    title: &'static str,
    filters: Vec<(&'static str, &'static [&'static str])>,
    many: bool,
) {
    let waker = w.pump.waker();
    let slot = w.areas.settings.picking.chosen.clone();
    let task = w.client.runtime().spawn(async move {
        let mut dialog = rfd::AsyncFileDialog::new().set_title(title);
        for (name, extensions) in filters {
            dialog = dialog.add_filter(name, extensions);
        }
        let paths: Vec<PathBuf> = if many {
            dialog
                .pick_files()
                .await
                .unwrap_or_default()
                .iter()
                .map(|file| file.path().to_owned())
                .collect()
        } else {
            dialog
                .pick_file()
                .await
                .map(|file| vec![file.path().to_owned()])
                .unwrap_or_default()
        };
        if paths.is_empty() {
            return;
        }
        if let Ok(mut slot) = slot.lock() {
            *slot = Some((purpose, paths));
        }
        if let Some(waker) = waker {
            waker();
        }
    });
    w.areas.settings.picking.task = Some(task);
}

/// Opens the dialog that asks where to save a file for `purpose`,
/// suggesting `file_name`.
pub(super) fn save(
    w: &mut Window,
    purpose: Purpose,
    title: &'static str,
    filters: Vec<(&'static str, &'static [&'static str])>,
    file_name: String,
) {
    let waker = w.pump.waker();
    let slot = w.areas.settings.picking.chosen.clone();
    let task = w.client.runtime().spawn(async move {
        let mut dialog = rfd::AsyncFileDialog::new()
            .set_title(title)
            .set_file_name(file_name);
        for (name, extensions) in filters {
            dialog = dialog.add_filter(name, extensions);
        }
        let Some(file) = dialog.save_file().await else {
            return;
        };
        if let Ok(mut slot) = slot.lock() {
            *slot = Some((purpose, vec![file.path().to_owned()]));
        }
        if let Some(waker) = waker {
            waker();
        }
    });
    w.areas.settings.picking.task = Some(task);
}
