//! Plugin UI integration for the Rune window (`yapfast-core/plugins`).
//!
//! Covers safe-mode crash dialog, host consent / powerful capability / sign-in
//! / link-confirmation dialogs, floating toast cards, status/recording/rate
//! indicators, web-named key forwarding, and the declarative `Tree` renderer.

#[cfg(feature = "plugins")]
pub(crate) mod keys;
#[cfg(feature = "plugins")]
pub(crate) mod safe_mode;
#[cfg(feature = "plugins")]
pub(crate) mod toasts;
#[cfg(feature = "plugins")]
pub(crate) mod tree;

#[cfg(feature = "plugins")]
use std::collections::{BTreeMap, HashSet};

#[cfg(feature = "plugins")]
use rune::{El, TextEdit};
#[cfg(feature = "plugins")]
use yapfast_core::application::{Action, plugins::Action as PluginAction};

use crate::window::Window;

/// Window-local state for the plugin UI.
#[derive(Default)]
pub(crate) struct PluginsUi {
    #[cfg(feature = "plugins")]
    pub crash_later: bool,
    #[cfg(feature = "plugins")]
    pub consent_remember: bool,
    #[cfg(feature = "plugins")]
    pub sign_in_input: TextEdit,
    #[cfg(feature = "plugins")]
    pub sign_in_plugin: Option<String>,
    #[cfg(feature = "plugins")]
    pub confirm_open: Option<(String, String)>,
    #[cfg(feature = "plugins")]
    pub dismissed_toasts: HashSet<String>,
    #[cfg(feature = "plugins")]
    pub toasts_expanded: bool,
    #[cfg(feature = "plugins")]
    pub tabs: BTreeMap<String, usize>,
    #[cfg(feature = "plugins")]
    pub collapsed: BTreeMap<String, bool>,
}

#[cfg(feature = "plugins")]
impl Window {
    pub(crate) fn sync_plugins(&mut self, tx: &mut rune::Tx) {
        let sign_in_id = self
            .client
            .state()
            .plugin_sign_in
            .as_ref()
            .map(|ask| ask.plugin.as_str().to_owned());
        if self.plugins_ui.sign_in_plugin != sign_in_id {
            self.plugins_ui.sign_in_plugin = sign_in_id;
            self.plugins_ui.sign_in_input = TextEdit::new("");
        }
        for text in self.client.take_plugin_copy_texts() {
            tx.copy(&text);
        }
        if let Some((url, plugin)) = self.client.take_plugin_confirm_open() {
            self.plugins_ui.confirm_open = Some((url, plugin));
        }
        if let Some(section) = self.client.take_plugin_open_settings() {
            self.open_settings_section_by_name(&section);
        }
        if let Some(change) = self.client.take_plugin_voice_settings() {
            if let Some(vol) = change.input_volume {
                self.prefs.set_input_volume(vol);
            }
            if let Some(vol) = change.output_volume {
                self.prefs.set_output_volume(vol);
            }
            if let Some(sup) = change.suppressor {
                self.prefs.set_noise_suppression(sup);
            }
        }
    }

    fn open_settings_section_by_name(&mut self, name: &str) {
        use crate::view::settings::Section;
        let section = match name {
            "account" => Section::Account,
            "voice" => Section::Voice,
            "sounds" => Section::Sounds,
            "streamer" | "streamer_mode" => Section::StreamerMode,
            "appearance" => Section::Appearance,
            "notifications" => Section::Notifications,
            "window" => Section::Window,
            "keybinds" => Section::Keybinds,
            "plugins" => Section::Plugins,
            "advanced" => Section::Advanced,
            "about" => Section::About,
            _ => Section::Plugins,
        };
        self.open_settings_on(section);
    }

    pub(crate) fn plugin_escape(&mut self) -> bool {
        if self.plugins_ui.confirm_open.take().is_some() {
            return true;
        }
        let state = self.client.state();
        if let Some(ask) = &state.plugin_sign_in {
            let plugin = ask.plugin.clone();
            self.dispatch(Action::Plugin(PluginAction::SignInClosed(plugin)));
            return true;
        }
        if let Some(ask) = &state.plugin_consent {
            let plugin = ask.plugin.clone();
            let host = ask.host.clone();
            self.dispatch(Action::Plugin(PluginAction::AnswerConsent {
                plugin,
                host,
                allow: false,
                remember: false,
            }));
            return true;
        }
        if let Some(ask) = &state.plugin_powerful {
            let plugin = ask.plugin.clone();
            let capability = ask.capability;
            self.dispatch(Action::Plugin(PluginAction::AnswerPowerful {
                plugin,
                capability,
                allow: false,
                folder: None,
            }));
            return true;
        }
        if state.plugin_crash.is_some() && !self.plugins_ui.crash_later {
            self.plugins_ui.crash_later = true;
            return true;
        }
        false
    }

    pub(crate) fn plugin_has_overlay(&self) -> bool {
        let state = self.client.state();
        self.plugins_ui.confirm_open.is_some()
            || (state.plugin_crash.is_some() && !self.plugins_ui.crash_later)
            || state.plugin_consent.is_some()
            || state.plugin_powerful.is_some()
            || state.plugin_sign_in.is_some()
            || state.plugin_rate_warning.is_some()
            || state.plugin_recording.is_some()
            || state.plugin_agent.is_some()
            || state.plugin_activity.is_some()
            || toasts::has_visible(self)
    }

    pub(crate) fn plugin_overlays(&self, mut root: El) -> El {
        if let Some(bar) = toasts::status_bars(self) {
            root = root.child(bar);
        }
        if let Some(stack) = toasts::layer(self) {
            root = root.child(stack);
        }
        if let Some(dialog) = safe_mode::active_dialog(self) {
            root = root.child(dialog);
        }
        root
    }
}

#[cfg(not(feature = "plugins"))]
impl Window {
    pub(crate) fn sync_plugins(&mut self, _: &mut rune::Tx) {}
    pub(crate) fn plugin_escape(&mut self) -> bool {
        false
    }
    pub(crate) fn plugin_has_overlay(&self) -> bool {
        false
    }
    pub(crate) fn plugin_overlays(&self, root: rune::El) -> rune::El {
        root
    }
}
