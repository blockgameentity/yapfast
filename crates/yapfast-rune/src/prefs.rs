//! Window preferences stored in the data folder's `layout.json`.
//! Reads and writes the same top-level keys as `yapfast-iced`, leaving any
//! unknown keys untouched so switching between windows preserves everything.

use std::path::{Path, PathBuf};

use serde_json::{Map, Value};
use yapfast_core::{
    application::Action,
    i18n::{Language, set_language},
    layout_file::{self, LAYOUT},
};

#[derive(Clone, Debug)]
pub struct Prefs {
    root: PathBuf,
    raw: Map<String, Value>,
    pub theme: Option<String>,
    pub interface_language: Option<String>,
    pub message_display_compact: bool,
    pub developer_mode: bool,
    pub hide_blocked: bool,
    pub reply_ping: bool,
    pub strip_tracking: bool,
    pub show_hidden_channels: bool,
    pub sync_discord_reads: bool,
    pub unmute_on_join: bool,
    pub deafen_on_join: bool,
    /// Advanced's software rendering, from the next start: the Rune window
    /// draws on the GPU unless this is on. Its own key, not iced's
    /// `gpu_rendering`, whose default is the CPU.
    pub software_rendering: bool,
}

impl Prefs {
    pub fn load(root: &Path) -> Self {
        let raw = std::fs::read(root.join(LAYOUT))
            .ok()
            .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
            .and_then(|value| match value {
                Value::Object(map) => Some(map),
                _ => None,
            })
            .unwrap_or_default();

        let string = |key: &str| {
            raw.get(key)
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        };
        let flag =
            |key: &str, default: bool| raw.get(key).and_then(Value::as_bool).unwrap_or(default);

        let interface_language = string("interface_language");
        if let Some(code) = &interface_language
            && let Some(lang) = Language::from_code(code)
        {
            set_language(lang);
        }

        Self {
            root: root.to_path_buf(),
            theme: string("theme"),
            interface_language,
            message_display_compact: flag("message_display_compact", false),
            developer_mode: flag("developer_mode", false),
            hide_blocked: flag("hide_blocked", false),
            reply_ping: flag("reply_ping", true),
            strip_tracking: flag("strip_tracking", true),
            show_hidden_channels: flag("show_hidden_channels", false),
            sync_discord_reads: flag("sync_discord_reads", true),
            unmute_on_join: flag("unmute_on_join", true),
            deafen_on_join: flag("deafen_on_join", false),
            software_rendering: flag("software_rendering", false),
            raw,
        }
    }

    /// Actions to inform the core of persisted preferences on startup.
    pub fn startup_actions(&self) -> [Action; 5] {
        [
            Action::HideBlocked(self.hide_blocked),
            Action::ReplyPing(self.reply_ping),
            Action::StripTracking(self.strip_tracking),
            Action::ShowHiddenChannels(self.show_hidden_channels),
            Action::SyncDiscordReads(self.sync_discord_reads),
        ]
    }

    pub fn set_theme(&mut self, id: &str) {
        self.theme = Some(id.to_owned());
        self.raw
            .insert("theme".into(), Value::String(id.to_owned()));
        self.save();
    }

    pub fn set_language(&mut self, language: Option<Language>) {
        match language {
            Some(lang) => {
                set_language(lang);
                let code = lang.code().to_owned();
                self.interface_language = Some(code.clone());
                self.raw
                    .insert("interface_language".into(), Value::String(code));
            }
            None => {
                set_language(Language::system());
                self.interface_language = None;
                self.raw.remove("interface_language");
            }
        }
        self.save();
    }

    pub fn set_compact(&mut self, on: bool) {
        self.message_display_compact = on;
        self.set_bool("message_display_compact", on);
    }

    pub fn set_developer_mode(&mut self, on: bool) {
        self.developer_mode = on;
        self.set_bool("developer_mode", on);
    }

    pub fn set_hide_blocked(&mut self, on: bool) {
        self.hide_blocked = on;
        self.set_bool("hide_blocked", on);
    }

    pub fn set_reply_ping(&mut self, on: bool) {
        self.reply_ping = on;
        self.set_bool("reply_ping", on);
    }

    pub fn set_strip_tracking(&mut self, on: bool) {
        self.strip_tracking = on;
        self.set_bool("strip_tracking", on);
    }

    pub fn set_show_hidden_channels(&mut self, on: bool) {
        self.show_hidden_channels = on;
        self.set_bool("show_hidden_channels", on);
    }

    pub fn set_sync_discord_reads(&mut self, on: bool) {
        self.sync_discord_reads = on;
        self.set_bool("sync_discord_reads", on);
    }

    pub fn set_unmute_on_join(&mut self, on: bool) {
        self.unmute_on_join = on;
        self.set_bool("unmute_on_join", on);
    }

    pub fn set_deafen_on_join(&mut self, on: bool) {
        self.deafen_on_join = on;
        self.set_bool("deafen_on_join", on);
    }

    pub fn set_software_rendering(&mut self, on: bool) {
        self.software_rendering = on;
        self.set_bool("software_rendering", on);
    }

    fn set_bool(&mut self, key: &str, value: bool) {
        self.raw.insert(key.into(), Value::Bool(value));
        self.save();
    }

    fn save(&self) {
        if let Ok(bytes) = serde_json::to_vec_pretty(&self.raw)
            && let Err(error) = layout_file::write(&self.root, &bytes)
        {
            tracing::warn!(%error, "could not write layout.json");
        }
    }
}
