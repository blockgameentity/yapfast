//! Carries the backend's events and linking's progress from the Tokio
//! runtime to the window's thread. A task per stream receives on the
//! runtime, hands what came in batches to a channel and wakes the window,
//! whose `poll` takes them ([`Pump::next`]). No timer polls: an idle window
//! does nothing until something arrives.

use std::{
    path::PathBuf,
    sync::mpsc::{Receiver, Sender, channel},
};

use rune::Waker;
use tokio::sync::mpsc::UnboundedReceiver;
use yapfast_core::{
    chat::{self, Event, Picture, ServerPicture},
    desktop::{Heard, Tell},
    discord_link::Progress,
    i18n::tr,
    runtime::{BackgroundRuntime, BackgroundTask},
};

use crate::view::uploads::Place as UploadPlace;

/// The most events one batch carries, so a burst at sign-in still lets the
/// window draw between batches.
const BATCH: usize = 256;

/// What a dialog's icon is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogIcon {
    NewServer,
    Group,
}

pub enum Inbound {
    Events(Vec<Event>),
    /// The backend's events ended: it stopped.
    Stopped,
    Link(Progress),
    /// A picture chosen in the system's file dialog for a server's settings.
    Picked(ServerPicture, PathBuf),
    /// An icon chosen for a server being made or a group being edited.
    PickedIcon(DialogIcon, PathBuf),
    /// An audio file chosen in the system's file dialog for the server soundboard.
    PickedSound(PathBuf),
    /// A custom app sound decoded and saved off the UI thread.
    CustomSound(
        yapfast_core::themes::media::SoundSlot,
        Result<std::sync::Arc<[i16]>, String>,
    ),
    /// Files chosen in the system's file dialog to attach to a message.
    Attached(UploadPlace, Vec<PathBuf>),
    /// Files chosen in the system's file dialog for a bot form's file upload.
    ModalFiles(usize, Vec<PathBuf>),
    /// A path chosen in the system's save dialog for an attachment.
    SaveAttachment {
        item: String,
        index: usize,
        path: PathBuf,
    },
    /// A staged image's thumbnail preview finished decoding.
    UploadPreview(PathBuf, Option<std::sync::Arc<Picture>>),
    /// A file chosen for a slash command's attachment option.
    CommandFile {
        index: usize,
        value: String,
    },
    /// Audio and camera devices listed off the UI thread.
    Devices(Result<yapfast_core::voice::Devices, String>),
    /// What the desktop heard: the tray, a notification's click, a later
    /// start of Yapfast.
    Heard(Heard),
    /// What the keybinds' watcher told, by the watch's count.
    Keybind(u64, crate::keybinds::Told),
    /// A command line from `YAPFAST_UI_TEST_CONTROL` on the isolated test display.
    Control(String),
    #[cfg(feature = "plugins")]
    PluginSaved {
        plugin: yapfast_plugin_api::PluginId,
        call: u64,
        saved: Result<Option<String>, String>,
    },
    #[cfg(feature = "plugins")]
    PluginOpened {
        plugin: yapfast_plugin_api::PluginId,
        call: u64,
        opened: Result<Option<yapfast_core::application::plugins::OpenedFile>, String>,
    },
    #[cfg(feature = "plugins")]
    PluginWasm(PathBuf),
}

pub struct Pump {
    waker: Option<Waker>,
    sender: Sender<(u64, Inbound)>,
    receiver: Receiver<(u64, Inbound)>,
    /// Counts the backends followed; what an earlier one sent is dropped.
    generation: u64,
    link_generation: u64,
    /// The tasks receiving, which stop when dropped.
    backend: Option<BackgroundTask<()>>,
    linking: Option<BackgroundTask<()>>,
    /// The file dialog, while it's open; another replaces it.
    picking: Option<BackgroundTask<()>>,
    /// The save dialog, while it's open; another replaces it.
    saving: Option<BackgroundTask<()>>,
    /// Device enumeration task, kept alive until delivered.
    devices: Option<BackgroundTask<()>>,
    /// Test control file watcher (`scripts/ui-session`), when enabled.
    control: Option<BackgroundTask<()>>,
    /// Staged image thumbnail decoders, kept alive until delivered.
    previews: std::collections::HashMap<PathBuf, BackgroundTask<()>>,
}

impl Default for Pump {
    fn default() -> Self {
        let (sender, receiver) = channel();
        Self {
            waker: None,
            sender,
            receiver,
            generation: 0,
            link_generation: 0,
            backend: None,
            linking: None,
            picking: None,
            saving: None,
            devices: None,
            control: None,
            previews: std::collections::HashMap::new(),
        }
    }
}

impl Pump {
    /// The window's waker, which Rune gives once it runs.
    pub fn set_waker(&mut self, waker: Waker) {
        self.waker = Some(waker);
    }

    pub fn ready(&self) -> bool {
        self.waker.is_some()
    }

    /// Starts watching `YAPFAST_UI_TEST_CONTROL` when running on the isolated test display.
    pub fn watch_control(&mut self, runtime: &BackgroundRuntime) {
        let Some(path) = crate::control_file::path() else {
            return;
        };
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.control = Some(crate::control_file::watch(runtime, path, move |line| {
            if sender.send((0, Inbound::Control(line))).is_ok() {
                waker();
            }
        }));
    }

    /// Follows a new backend's events in place of the last one's.
    pub fn follow_events(
        &mut self,
        runtime: &BackgroundRuntime,
        mut events: UnboundedReceiver<Event>,
    ) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        self.generation += 1;
        let generation = self.generation;
        let sender = self.sender.clone();
        self.backend = Some(runtime.spawn(async move {
            while let Some(first) = events.recv().await {
                let mut batch = vec![first];
                while batch.len() < BATCH {
                    match events.try_recv() {
                        Ok(event) => batch.push(event),
                        Err(_) => break,
                    }
                }
                if sender.send((generation, Inbound::Events(batch))).is_err() {
                    return;
                }
                waker();
            }
            if sender.send((generation, Inbound::Stopped)).is_ok() {
                waker();
            }
        }));
    }

    /// Follows linking's progress in place of an earlier linking's.
    pub fn follow_linking(
        &mut self,
        runtime: &BackgroundRuntime,
        mut progress: UnboundedReceiver<Progress>,
    ) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        self.link_generation += 1;
        let generation = self.link_generation;
        let sender = self.sender.clone();
        self.linking = Some(runtime.spawn(async move {
            while let Some(step) = progress.recv().await {
                if sender.send((generation, Inbound::Link(step))).is_err() {
                    return;
                }
                waker();
            }
        }));
    }

    /// The system's file dialog (the desktop portal on Linux) for one of a
    /// server's pictures, on the runtime so the window keeps drawing; what's
    /// chosen comes back as [`Inbound::Picked`], nothing if it's cancelled.
    pub fn pick_picture(&mut self, runtime: &BackgroundRuntime, kind: ServerPicture) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.picking = Some(runtime.spawn(async move {
            let title = match kind {
                ServerPicture::Icon => tr("Change Server Icon"),
                ServerPicture::Banner => tr("Upload Server Banner"),
                ServerPicture::Splash => tr("Upload Invite Background"),
                ServerPicture::RoleIcon => tr("Choose Role Icon"),
                ServerPicture::Emoji => tr("Upload Emoji"),
                ServerPicture::Sticker => tr("Upload Sticker"),
            };
            // Discord's stickers are PNG, APNG, JPEG or GIF.
            let kinds: &[&str] = if kind == ServerPicture::Sticker {
                &["png", "apng", "jpg", "jpeg", "gif"]
            } else {
                &["png", "jpg", "jpeg", "gif", "webp"]
            };
            let chosen = rfd::AsyncFileDialog::new()
                .set_title(title)
                .add_filter(tr("Pictures"), kinds)
                .pick_file()
                .await;
            if let Some(file) = chosen
                && sender
                    .send((0, Inbound::Picked(kind, file.path().to_owned())))
                    .is_ok()
            {
                waker();
            }
        }));
    }

    /// The system's file dialog for the icon of a server being made or of a
    /// group being edited; what's chosen comes back as [`Inbound::PickedIcon`].
    pub fn pick_dialog_icon(&mut self, runtime: &BackgroundRuntime, target: DialogIcon) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.picking = Some(runtime.spawn(async move {
            let title = match target {
                DialogIcon::NewServer => tr("Upload Server Icon"),
                DialogIcon::Group => tr("Edit Group Icon"),
            };
            let chosen = rfd::AsyncFileDialog::new()
                .set_title(title)
                .add_filter(tr("Pictures"), &["png", "jpg", "jpeg", "gif", "webp"])
                .pick_file()
                .await;
            if let Some(file) = chosen
                && sender
                    .send((0, Inbound::PickedIcon(target, file.path().to_owned())))
                    .is_ok()
            {
                waker();
            }
        }));
    }

    /// The system's file dialog for a soundboard audio file (MP3/OGG).
    pub fn pick_sound(&mut self, runtime: &BackgroundRuntime) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.picking = Some(runtime.spawn(async move {
            let chosen = rfd::AsyncFileDialog::new()
                .set_title(tr("Upload Sound"))
                .add_filter(tr("Audio"), &["mp3", "ogg"])
                .pick_file()
                .await;
            if let Some(file) = chosen
                && sender
                    .send((0, Inbound::PickedSound(file.path().to_owned())))
                    .is_ok()
            {
                waker();
            }
        }));
    }

    /// The system's file dialog for a custom app sound file, decoded and saved off the UI thread.
    pub fn pick_custom_sound(
        &mut self,
        runtime: &BackgroundRuntime,
        root: PathBuf,
        slot: yapfast_core::themes::media::SoundSlot,
    ) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.picking = Some(runtime.spawn(async move {
            let chosen = rfd::AsyncFileDialog::new()
                .set_title(tr("Choose sound"))
                .add_filter(tr("Audio"), &["wav", "mp3", "ogg", "flac"])
                .pick_file()
                .await;
            let Some(file) = chosen else {
                return;
            };
            let path = file.path().to_owned();
            let result = tokio::task::spawn_blocking(move || {
                let samples = crate::custom_sounds::decode(slot, &path)?;
                crate::custom_sounds::save(&root, slot, &samples)
                    .map_err(|error| format!("Couldn't save sound: {error}"))?;
                Ok(samples)
            })
            .await
            .unwrap_or_else(|error| Err(format!("Sound decode failed: {error}")));
            if sender.send((0, Inbound::CustomSound(slot, result))).is_ok() {
                waker();
            }
        }));
    }

    /// The system's file dialog for the files of a bot form's upload at `index`.
    pub fn pick_modal_files(&mut self, runtime: &BackgroundRuntime, index: usize) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.picking = Some(runtime.spawn(async move {
            let chosen = rfd::AsyncFileDialog::new()
                .set_title(tr("Choose files"))
                .pick_files()
                .await;
            if let Some(files) = chosen {
                let paths = files.iter().map(|file| file.path().to_owned()).collect();
                if sender.send((0, Inbound::ModalFiles(index, paths))).is_ok() {
                    waker();
                }
            }
        }));
    }

    /// The system's file dialog for one or more files to attach to a message.
    pub fn pick_attachments(&mut self, runtime: &BackgroundRuntime, place: UploadPlace) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.picking = Some(runtime.spawn(async move {
            let chosen = rfd::AsyncFileDialog::new()
                .set_title(tr("Attach files"))
                .pick_files()
                .await;
            if let Some(files) = chosen {
                let paths = files.iter().map(|file| file.path().to_owned()).collect();
                if sender.send((0, Inbound::Attached(place, paths))).is_ok() {
                    waker();
                }
            }
        }));
    }

    /// Reads pasted files or pictures from the desktop clipboard off the UI
    /// thread and delivers them as [`Inbound::Attached`].
    pub fn read_paste(
        &mut self,
        runtime: &BackgroundRuntime,
        place: UploadPlace,
        reader: yapfast_core::desktop::PasteReader,
    ) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.picking = Some(runtime.spawn(async move {
            let paths = tokio::task::spawn_blocking(reader).await.ok().flatten();
            if let Some(paths) = paths
                && !paths.is_empty()
                && sender.send((0, Inbound::Attached(place, paths))).is_ok()
            {
                waker();
            }
        }));
    }

    /// The system's save dialog for downloading a message attachment.
    pub fn pick_save_attachment(
        &mut self,
        runtime: &BackgroundRuntime,
        item: String,
        index: usize,
        name: String,
    ) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.saving = Some(runtime.spawn(async move {
            let chosen = rfd::AsyncFileDialog::new()
                .set_title(tr("Save"))
                .set_file_name(name)
                .save_file()
                .await;
            if let Some(file) = chosen
                && sender
                    .send((
                        0,
                        Inbound::SaveAttachment {
                            item,
                            index,
                            path: file.path().to_owned(),
                        },
                    ))
                    .is_ok()
            {
                waker();
            }
        }));
    }

    /// Decodes a staged image's thumbnail off the window thread and delivers it.
    pub fn preview_upload(&mut self, runtime: &BackgroundRuntime, path: PathBuf) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        let key = path.clone();
        let task = runtime.spawn(async move {
            let target = path.clone();
            let picture = tokio::task::spawn_blocking(move || {
                std::fs::read(&target)
                    .ok()
                    .and_then(|data| chat::decode_picture(&data, 240, 240))
                    .map(std::sync::Arc::new)
            })
            .await
            .ok()
            .flatten();
            if sender
                .send((0, Inbound::UploadPreview(path, picture)))
                .is_ok()
            {
                waker();
            }
        });
        self.previews.insert(key, task);
    }

    pub fn finish_preview(&mut self, path: &std::path::Path) {
        self.previews.remove(path);
    }

    pub fn retain_previews(&mut self, keep: impl Fn(&PathBuf) -> bool) {
        self.previews.retain(|path, _| keep(path));
    }

    /// The system's file dialog for a slash command's attachment option.
    pub fn pick_command_file(&mut self, runtime: &BackgroundRuntime, index: usize) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.picking = Some(runtime.spawn(async move {
            let chosen = rfd::AsyncFileDialog::new()
                .set_title(tr("Choose a file"))
                .pick_file()
                .await;
            if let Some(file) = chosen {
                let value = file.path().to_string_lossy().into_owned();
                if sender
                    .send((0, Inbound::CommandFile { index, value }))
                    .is_ok()
                {
                    waker();
                }
            }
        }));
    }

    /// Hands what the desktop hears, from its own threads, to the window's
    /// `poll`: always delivered, whichever backend runs. `first` runs on
    /// the hearing thread before the window wakes, for what has to happen
    /// even while the window is closed (opening it). None until Rune gives
    /// the waker.
    pub fn tell(&self, first: impl Fn(&Heard) + Send + Sync + 'static) -> Option<Tell> {
        let send = self.sender()?;
        Some(std::sync::Arc::new(move |heard: Heard| {
            first(&heard);
            send(Inbound::Heard(heard));
        }))
    }

    /// Hands what another thread has for the window to its `poll`, waking
    /// it: always delivered, whichever backend runs. None until Rune gives
    /// the waker.
    pub fn sender(&self) -> Option<impl Fn(Inbound) + Send + Sync + 'static> {
        let waker = self.waker.clone()?;
        let sender = self.sender.clone();
        Some(move |inbound| {
            if sender.send((0, inbound)).is_ok() {
                waker();
            }
        })
    }

    /// Lists audio and camera devices off the UI thread, sending the result
    /// back as [`Inbound::Devices`].
    pub fn list_devices(&mut self, runtime: &BackgroundRuntime) {
        let Some(waker) = self.waker.clone() else {
            return;
        };
        let sender = self.sender.clone();
        self.devices = Some(runtime.spawn(async move {
            let result = tokio::task::spawn_blocking(yapfast_core::voice::list_devices)
                .await
                .map_err(|e| e.to_string())
                .and_then(|r| r.map_err(|e| e.to_string()));
            if sender.send((0, Inbound::Devices(result))).is_ok() {
                waker();
            }
        }));
    }

    /// Linking stopped: its task goes.
    pub fn stop_linking(&mut self) {
        if self.linking.take().is_some() {
            self.link_generation += 1;
        }
    }

    /// Check the source again after each delivery. A sign-in update can
    /// start a replacement stream while older updates are still queued.
    pub fn next(&self) -> Option<Inbound> {
        self.receiver.try_iter().find_map(|(source, inbound)| {
            let current = match inbound {
                Inbound::Link(_) => self.link_generation,
                Inbound::Picked(..)
                | Inbound::PickedIcon(..)
                | Inbound::PickedSound(_)
                | Inbound::CustomSound(..)
                | Inbound::Attached(..)
                | Inbound::ModalFiles(..)
                | Inbound::SaveAttachment { .. }
                | Inbound::UploadPreview(..)
                | Inbound::CommandFile { .. }
                | Inbound::Devices(_)
                | Inbound::Heard(_)
                | Inbound::Keybind(..)
                | Inbound::Control(_) => {
                    return Some(inbound);
                }
                #[cfg(feature = "plugins")]
                Inbound::PluginSaved { .. }
                | Inbound::PluginOpened { .. }
                | Inbound::PluginWasm(_) => {
                    return Some(inbound);
                }
                Inbound::Events(_) | Inbound::Stopped => self.generation,
            };
            (source == current).then_some(inbound)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_sign_in_discards_queued_progress_but_keeps_backend_events() {
        let mut pump = Pump::default();
        pump.sender
            .send((0, Inbound::Link(Progress::Expired)))
            .unwrap();
        pump.sender.send((0, Inbound::Stopped)).unwrap();
        pump.link_generation += 1;
        assert!(matches!(pump.next(), Some(Inbound::Stopped)));
        assert!(pump.next().is_none());
    }
}
