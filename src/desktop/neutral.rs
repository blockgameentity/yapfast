//! The desktop's parts that don't need the window
//! (`yapfast_core::desktop::Desktop`), which both windows take: the tray,
//! notifications, the single instance, the icons' artwork, starting at
//! sign-in, Discord's links, copied and pasted pictures, keybinds, idle
//! time, the colour scheme and updates.

use std::{path::Path, sync::Arc};

use yapfast_core::{
    chat::Alert,
    desktop::{Autostart, Heard, IconChoice, IconTarget, Tell, TrayChoice},
    runtime::BackgroundRuntime,
};

use super::{Shell, pasted_files, release_memory};
#[cfg(target_os = "linux")]
use crate::paste;
use crate::{icon::Artwork, keybinds};

/// The tray, as `tray::Tray`.
struct Tray(crate::tray::Tray);

impl yapfast_core::desktop::Tray for Tray {
    fn available(&self) -> bool {
        self.0.available()
    }

    fn show(&self, unread: bool, call: bool) {
        self.0.show(crate::tray::Shown { unread, call });
    }

    fn set_icon(&self, root: &Path, source: IconTarget, choice: &IconChoice) {
        self.0.set_icon(&Artwork::load(root, source, choice));
    }
}

struct Notifier(crate::notify::Notifier);

impl yapfast_core::desktop::Notifier for Notifier {
    fn show(&self, alert: Alert, text: bool) {
        self.0.show(alert, crate::notify::Style { text });
    }
}

impl yapfast_core::desktop::Desktop for Shell {
    fn app_id(&self) -> &'static str {
        crate::APP_ID
    }

    fn start(&self, tell: Tell) {
        #[cfg(target_os = "linux")]
        watch_wayland_drops(tell.clone());
        let _ = self.tell.set(tell.clone());
        self.instance
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .listen(move |launch| {
                tell(Heard::Launched {
                    token: launch.token,
                    link: launch.link,
                });
            });
    }

    fn tray(
        &self,
        tell: Tell,
        root: &Path,
        source: IconTarget,
        choice: &IconChoice,
    ) -> Option<Box<dyn yapfast_core::desktop::Tray>> {
        let artwork = Artwork::load(root, source, choice);
        let chosen = Arc::new(move |choice| {
            tell(Heard::Tray(match choice {
                crate::tray::Choice::Open => TrayChoice::Open,
                crate::tray::Choice::Disconnect => TrayChoice::Disconnect,
                crate::tray::Choice::CheckForUpdates => TrayChoice::CheckForUpdates,
                crate::tray::Choice::Restart => TrayChoice::Restart,
                crate::tray::Choice::Quit => TrayChoice::Quit,
                crate::tray::Choice::Available => TrayChoice::Available,
            }));
        });
        let tray = crate::tray::Tray::start(chosen, &artwork)?;
        Some(Box::new(Tray(tray)))
    }

    fn tray_icons(
        &self,
        root: &Path,
        source: IconTarget,
        choice: &IconChoice,
        unread: bool,
        sizes: &[u32],
    ) -> Vec<(Vec<u8>, u32, u32)> {
        let artwork = Artwork::load(root, source, choice);
        sizes
            .iter()
            .filter_map(|&size| artwork.tray(size, unread))
            .map(|icon| (icon.pixels, icon.width, icon.height))
            .collect()
    }

    fn notification_icon(&self) -> Option<&'static [u8]> {
        #[cfg(windows)]
        {
            crate::notify::icon_png()
        }
        #[cfg(not(windows))]
        {
            None
        }
    }

    fn tray_token(&self) -> Option<String> {
        crate::tray::take_activation_token()
    }

    fn notifier(
        &self,
        root: &Path,
        tell: Tell,
    ) -> Option<Box<dyn yapfast_core::desktop::Notifier>> {
        let notifier =
            crate::notify::Notifier::start(Arc::new(move |room| tell(Heard::Opened(room))), root);
        Some(Box::new(Notifier(notifier)))
    }

    #[cfg(target_os = "linux")]
    fn launcher_unread(&self, unread: i64) {
        if !self.preview
            && let Ok(mut taskbar) = self.taskbar.lock()
        {
            taskbar
                .get_or_insert_with(crate::taskbar::Badge::start)
                .show(unread);
        }
    }

    #[cfg(target_os = "linux")]
    fn window_icon(&self, root: &Path, choice: &IconChoice) -> Option<(Vec<u8>, u32, u32)> {
        let icon = Artwork::load(root, IconTarget::Application, choice).window(64)?;
        Some((icon.pixels, icon.width, icon.height))
    }

    /// The Rune window's icon on Windows, which Rune sets itself (the iced
    /// window's is `set_window_icon`).
    #[cfg(windows)]
    fn window_icon_png(&self, root: &Path, choice: &IconChoice) -> Option<Vec<u8>> {
        crate::icon::window_png(&Artwork::load(root, IconTarget::Application, choice))
    }

    fn supports_desktop_icons(&self) -> bool {
        cfg!(any(windows, target_os = "linux"))
    }

    #[cfg(any(windows, target_os = "linux"))]
    fn icon_preview(
        &self,
        root: &Path,
        target: IconTarget,
        choice: &IconChoice,
    ) -> Option<(Vec<u8>, u32, u32)> {
        let artwork = Artwork::load(root, target, choice);
        if *choice == IconChoice::Custom && !matches!(artwork, Artwork::Custom(_)) {
            return None;
        }
        let icon = match target {
            IconTarget::Application => artwork.window(48),
            IconTarget::Tray => artwork.tray(48, false),
        }?;
        Some((icon.pixels, icon.width, icon.height))
    }

    fn prepare_icon(&self, path: &Path) -> Result<Vec<u8>, String> {
        crate::icon::prepare(path)
    }

    fn save_icon(&self, root: &Path, target: IconTarget, png: &[u8]) -> Result<(), String> {
        crate::icon::save(root, target, png)
    }

    fn autostart(&self) -> Option<Autostart> {
        (crate::autostart::SUPPORTED && !self.preview).then(crate::autostart::mode)
    }

    fn set_autostart(&self, mode: Autostart) -> Result<(), String> {
        crate::autostart::set(mode).map_err(|error| error.to_string())
    }

    fn discord_links(&self, root: &Path) -> Option<bool> {
        (crate::protocol::SUPPORTED && !self.preview)
            .then(|| crate::protocol::discord_enabled(root))
    }

    fn set_discord_links(&self, root: &Path, on: bool) -> Result<(), String> {
        crate::protocol::set_discord_enabled(root, on).map_err(|error| error.to_string())
    }

    fn copy_picture(&self, bytes: Vec<u8>) {
        crate::copy::picture(bytes);
    }

    fn release_memory(&self) {
        release_memory();
    }

    fn reduced_motion(&self) -> Option<bool> {
        crate::motion::reduced()
    }

    fn system_idle(&self) -> Option<std::time::Duration> {
        crate::idle::time()
    }

    #[cfg(target_os = "linux")]
    fn color_schemes(&self) -> Option<yapfast_core::desktop::ColorSchemes> {
        Some(crate::color_scheme::changes())
    }

    fn paste_reader(&self) -> Option<yapfast_core::desktop::PasteReader> {
        let pasted = self.pasted.clone();
        Some(Box::new(move || pasted_files(&pasted)))
    }

    fn watch_keybinds(
        &self,
        watched: Vec<keybinds::Watched>,
        runtime: &BackgroundRuntime,
        toggled: yapfast_core::desktop::Toggled,
        told: Box<dyn Fn(keybinds::Status) + Send + Sync>,
    ) -> Option<Box<dyn std::any::Any>> {
        if watched.is_empty() {
            return None;
        }
        let watcher = keybinds::Watcher::start(watched, runtime, toggled, move |status| {
            tracing::info!(note = status.page_note(), "keybinds");
            told(status);
        });
        Some(Box::new(watcher))
    }

    fn pause_keybinds(&self, paused: bool) {
        keybinds::pause(paused);
    }

    fn window_key(&self, scancode: Option<u32>, pressed: bool) {
        keybinds::window_key(scancode, pressed);
    }

    fn updates(&self) -> Option<&dyn yapfast_core::desktop::Updates> {
        Some(self)
    }
}

/// Files dragged over a Wayland window, through Iced's clipboard device.
#[cfg(target_os = "linux")]
fn watch_wayland_drops(tell: Tell) {
    use smithay_clipboard::FileDrop;
    use yapfast_core::desktop::Drag;

    smithay_clipboard::on_file_drop(move |event| {
        let drag = match event {
            FileDrop::Entered { x, y } => {
                tell(Heard::Drag(Drag::Moved(x, y)));
                Drag::Entered
            }
            FileDrop::Moved { x, y } => Drag::Moved(x, y),
            FileDrop::Left => Drag::Left,
            FileDrop::Dropped(uris) => {
                let report = tell.clone();
                // Checking a file on a mounted filesystem can block.
                let checked = std::thread::Builder::new()
                    .name("yapfast-drop".into())
                    .stack_size(128 * 1024)
                    .spawn(move || {
                        let files = paste::files(&uris);
                        let drag = if files.is_empty() {
                            Drag::Left
                        } else {
                            Drag::Dropped(files)
                        };
                        report(Heard::Drag(drag));
                    });
                if let Err(error) = checked {
                    tracing::warn!(%error, "could not check dropped files");
                    return tell(Heard::Drag(Drag::Left));
                }
                return;
            }
        };
        tell(Heard::Drag(drag));
    });
}
