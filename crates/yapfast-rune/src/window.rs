//! The window's state: the client, what the window keeps of its own (the
//! fields being typed in, the look) and the pump that brings the backend's
//! events. Rune calls [`Window::poll`] at the start of each frame it draws
//! and after every handler, which is where the backend's events and the
//! composer's text meet the core.

use std::sync::Weak;

use rune::{Key, KeyEvent, TextEdit, Tx};
use yapfast_core::{
    application::{Action, DiscordLink, ProfileView},
    chat::RelationshipChange,
};

use crate::{
    client::Client,
    lists::Lists,
    look::Look,
    prefs::Prefs,
    pump::{Inbound, Pump},
    view::qr,
};

pub struct Window {
    pub client: Client,
    pub prefs: Prefs,
    /// This start draws on the GPU; Advanced's setting applies from the next.
    pub gpu: bool,
    pub look: Look,
    pub(crate) pump: Pump,
    /// The tray, notifications and the rest of the desktop around the window.
    pub(crate) around: crate::desktop::Around,
    /// Push to talk's key and the Keybinds page's, as the desktop watches them.
    pub(crate) keybinds: crate::keybinds::Keybinds,
    /// Looking for updates, and the build About shows.
    pub(crate) updates: crate::updates::UpdatesUi,
    /// Away detection via `rune::power::system_idle_time()`.
    pub(crate) away: crate::away::Away,
    /// Plugin dialogs, toasts, and widget state.
    pub(crate) plugins_ui: crate::plugins::PluginsUi,
    /// The open room's composer, and which selection its text belongs to,
    /// so moving to another room shows that room's draft rather than
    /// carrying this one's text over (`AppState::selection_version`).
    pub composer: TextEdit,
    composer_selection: u64,
    /// What the composer last told the core, so a frame with no typing
    /// sends nothing.
    told_draft: String,
    /// The Discord token being pasted on the sign-in screen.
    pub token: TextEdit,
    /// The code to scan while linking shows one.
    pub qr: qr::Code,
    /// What the rail and the sidebar list.
    pub lists: Lists,
    pub roster: crate::view::members::Roster,
    pub friends: crate::view::friends::FriendsState,
    pub account_ui: crate::view::account::AccountUi,
    pub switcher: crate::view::switcher::SwitcherUi,
    pub settings: crate::view::settings::SettingsUi,
    pub threads_ui: crate::view::threads::ThreadsUi,
    pub forum_ui: crate::view::forum::ForumUi,
    pub composer_tools: crate::view::composer_tools::ComposerToolsUi,
    pub servers_ui: crate::view::servers::ServersUi,
    pub discover_ui: crate::view::discover::DiscoverUi,
    pub interactions_ui: crate::view::interactions::InteractionsUi,
    pub inbox_ui: crate::view::inbox::InboxUi,
    pub mfa_ui: crate::view::mfa::MfaUi,
    pub server_settings_ui: crate::view::server_settings::ServerSettingsUi,
    pub channel_settings_ui: crate::view::channel_settings::ChannelSettingsUi,
    pub person_text: crate::view::person_dialog::PersonText,
    pub uploads: crate::view::uploads::UploadsUi,
    pub picker: crate::view::picker::PickerUi,
    pub playback: crate::view::playback::PlaybackUi,
    pub call_video: crate::view::call_video::CallVideoUi,
    pub member_menu: Option<String>,
    pub profile_note: TextEdit,
    pub profile_note_user: Option<String>,
    pub profile_note_saved: String,
    pub profile_confirm: Option<(String, RelationshipChange)>,
    pub(crate) profile_pictures: Weak<ProfileView>,
    pub leaving: Option<String>,
    pub menu: Option<String>,
    pub editing: Option<String>,
    pub editor: TextEdit,
    pub search_input: TextEdit,
    pub forward_search: TextEdit,
    pub forward_note: TextEdit,
    pub(crate) forward_open: bool,
    pub(crate) told_forward_query: String,
    /// Text and attachment spoilers uncovered in the open conversation.
    pub revealed: std::collections::HashSet<String>,
}

impl Window {
    #[cfg(test)]
    pub fn new(client: Client) -> Self {
        let prefs = Prefs::load(client.root());
        Self::with_prefs(client, prefs, true)
    }

    /// The window over `prefs` as `run` loaded them, drawing on the GPU or not.
    pub fn with_prefs(mut client: Client, prefs: Prefs, gpu: bool) -> Self {
        let look = Look::from_id(prefs.theme.as_deref()).1;
        for action in prefs.startup_actions() {
            client.dispatch(action);
        }
        let composer = TextEdit::new(client.state().draft());
        let told_draft = composer.text.clone();
        let composer_selection = client.state().selection_version;
        let mut lists = Lists::default();
        lists.follow(client.state());
        Self {
            client,
            prefs,
            gpu,
            look,
            pump: Pump::default(),
            around: Default::default(),
            keybinds: Default::default(),
            updates: Default::default(),
            away: Default::default(),
            plugins_ui: Default::default(),
            composer,
            composer_selection,
            told_draft,
            token: TextEdit::new("").secure(),
            qr: qr::Code::default(),
            lists,
            roster: Default::default(),
            friends: Default::default(),
            account_ui: Default::default(),
            switcher: Default::default(),
            settings: Default::default(),
            threads_ui: Default::default(),
            forum_ui: Default::default(),
            composer_tools: Default::default(),
            servers_ui: Default::default(),
            discover_ui: Default::default(),
            interactions_ui: Default::default(),
            inbox_ui: Default::default(),
            mfa_ui: Default::default(),
            server_settings_ui: Default::default(),
            channel_settings_ui: Default::default(),
            person_text: Default::default(),
            uploads: Default::default(),
            picker: Default::default(),
            playback: Default::default(),
            call_video: Default::default(),
            member_menu: None,
            profile_note: TextEdit::new(""),
            profile_note_user: None,
            profile_note_saved: String::new(),
            profile_confirm: None,
            profile_pictures: Weak::new(),
            leaving: None,
            menu: None,
            editing: None,
            editor: TextEdit::new(""),
            search_input: TextEdit::new(""),
            forward_search: TextEdit::new(""),
            forward_note: TextEdit::new(""),
            forward_open: false,
            told_forward_query: String::new(),
            revealed: Default::default(),
        }
    }

    /// The window with the desktop around it, for a start of Yapfast.
    pub fn with_desktop(mut self, around: crate::desktop::Around) -> Self {
        self.around = around;
        self
    }

    /// Rune's waker, once: the backend started before the window ran is
    /// followed from here.
    pub fn setup(&mut self, waker: rune::Waker) {
        self.pump.set_waker(waker);
        self.pump.watch_control(self.client.runtime());
        self.start_desktop();
        self.watch_keybinds();
        self.rail_pictures();
        self.follow();
    }

    /// Takes in what the backend sent and what was typed; true when the
    /// view has something new to show.
    pub fn poll(&mut self, now: f64, tx: &mut Tx) -> bool {
        let mut changed = false;
        while let Some(inbound) = self.pump.next() {
            changed = true;
            match inbound {
                Inbound::Events(events) => {
                    for event in events {
                        self.client.apply(event);
                    }
                }
                Inbound::Stopped => self.client.stopped(),
                Inbound::Link(step) => self.client.linking(step),
                Inbound::Picked(kind, path) => {
                    self.client
                        .dispatch(Action::PickServerPicture { kind, path });
                }
                Inbound::PickedSound(path) => {
                    self.client.dispatch(Action::Soundboard(
                        yapfast_core::application::SoundInput::PickFile(path),
                    ));
                }
                Inbound::CustomSound(slot, result) => {
                    self.custom_sound_ready(slot, result);
                }
                Inbound::Attached(place, paths) => self.stage_picked(place, paths),
                Inbound::SaveAttachment { item, index, path } => {
                    self.client
                        .dispatch(Action::SaveAttachment { item, index, path });
                }
                Inbound::UploadPreview(path, picture) => {
                    self.pump.finish_preview(&path);
                    self.upload_preview(path, picture);
                }
                Inbound::CommandFile { index, value } => {
                    self.client
                        .dispatch(Action::SetCommandOption { index, value });
                }
                Inbound::Devices(result) => {
                    self.client.app.preview_devices(result);
                }
                Inbound::Heard(heard) => self.heard(heard),
                Inbound::Keybind(count, told) => self.keybind_told(count, told),
                Inbound::Control(command) => self.run_control(&command, tx),
                #[cfg(feature = "plugins")]
                Inbound::PluginSaved {
                    plugin,
                    call,
                    saved,
                } => self.plugin_saved(plugin, call, saved),
                #[cfg(feature = "plugins")]
                Inbound::PluginOpened {
                    plugin,
                    call,
                    opened,
                } => self.plugin_opened(plugin, call, opened),
                #[cfg(feature = "plugins")]
                Inbound::PluginWasm(path) => self.plugin_wasm(path),
            }
            self.follow();
        }
        changed |= self.sync_composer();
        self.sync_editor();
        self.sync_forward();
        self.sync_switcher();
        self.sync_threads();
        self.sync_forum();
        self.sync_composer_tools();
        self.sync_uploads();
        self.sync_picker();
        changed |= self.sync_video();
        changed |= self.sync_call_video();
        self.sync_servers();
        self.sync_discover();
        self.sync_interactions();
        self.sync_mfa();
        self.sync_server_settings();
        self.sync_channel_settings();
        self.sync_person_dialog();
        self.sync_profile_note();
        self.profile_pictures();
        self.sync_desktop();
        self.sync_plugins(tx);
        for url in self.client.take_open_urls() {
            if let Err(error) = tx.open_url(&url) {
                tracing::warn!(%error, "could not open the page in the browser");
            }
        }
        changed |= self.sync_updates(now, tx);
        self.poll_away(now, tx);
        if crate::pictures::has_active() {
            let reduced = self.around.reduced_motion();
            changed |= crate::pictures::tick(now, reduced, tx);
        }
        self.follow();
        let state = self.client.state();
        self.account_ui
            .sync(state.custom_status.as_ref().map(|c| c.text.as_str()));
        if (state.preview || state.account.is_some() || state.discord_linked)
            && !self.token.text.is_empty()
        {
            // Drop the editor and its undo history on leaving sign-in.
            self.token = TextEdit::new("").secure();
        }
        let address = match &state.discord_link {
            Some(DiscordLink::Code(address)) => Some(address.as_str()),
            _ => None,
        };
        self.qr.follow(address);
        self.roster.follow(state);
        self.friends.sync(state);
        if self.lists.follow(self.client.state()) {
            self.rail_pictures();
        }
        changed
    }

    /// Sends the composer's text as the room's draft, and sends the
    /// message.
    pub fn send(&mut self) {
        self.sync_composer();
        self.client.dispatch(Action::Send);
        self.composer
            .replace_text(self.client.state().draft().to_owned());
        self.told_draft.clone_from(&self.composer.text);
        self.follow();
    }

    pub fn dispatch(&mut self, action: Action) {
        self.client.dispatch(action);
        self.follow();
    }

    /// Global key shortcuts: Ctrl+K (quick switcher), Ctrl+, (settings),
    /// viewer/switcher navigation, Escape dismissing the topmost layer, and
    /// lone modifier keys for keybinds.
    pub fn on_key(&mut self, event: &KeyEvent, tx: &mut Tx) -> bool {
        if self.modifier_key(event, tx) {
            return true;
        }
        let signed_in = self.client.state().preview || self.client.state().account.is_some();
        if signed_in && event.mods.alt && !event.mods.primary() {
            match event.key {
                Key::Left => {
                    self.dispatch(Action::NavigateBack);
                    return true;
                }
                Key::Right => {
                    self.dispatch(Action::NavigateForward);
                    return true;
                }
                _ => {}
            }
        }
        if signed_in
            && event.mods.primary()
            && !event.mods.alt
            && let Key::Text(text) = &event.key
        {
            if text.eq_ignore_ascii_case("k") {
                self.account_ui.open = false;
                self.dispatch(Action::ToggleSwitcher);
                return true;
            }
            if text == "," {
                self.account_ui.open = false;
                self.toggle_settings();
                return true;
            }
        }
        if self.client.state().viewer.is_some() {
            match event.key {
                Key::Escape => {
                    self.dispatch(Action::CloseImage);
                    return true;
                }
                Key::Left => {
                    self.dispatch(Action::StepImage(-1));
                    return true;
                }
                Key::Right => {
                    self.dispatch(Action::StepImage(1));
                    return true;
                }
                _ => {}
            }
        }
        if self.client.state().switcher.is_some() {
            match event.key {
                Key::Escape => {
                    self.dispatch(Action::CloseSwitcher);
                    return true;
                }
                Key::Down => {
                    self.step_switcher(1);
                    return true;
                }
                Key::Up => {
                    self.step_switcher(-1);
                    return true;
                }
                Key::Tab => {
                    self.step_switcher(if event.mods.shift { -1 } else { 1 });
                    return true;
                }
                Key::Enter => {
                    self.go_switcher();
                    return true;
                }
                _ => {}
            }
        }
        if event.key == Key::Escape {
            if self.plugin_escape() {
                return true;
            }
            if self.escape_video_fullscreen() {
                return true;
            }
            if self.uploads.refusal.take().is_some() {
                return true;
            }
            if !self.client.state().mfa.is_empty() {
                self.dispatch(Action::CancelMfa);
                return true;
            }
            if self.client.state().person_dialog.is_some() {
                self.dispatch(Action::ClosePersonDialog);
                return true;
            }
            if self.escape_server_settings() {
                return true;
            }
            if self.escape_channel_settings() {
                return true;
            }
            if self.client.state().select_menu.is_some() {
                self.dispatch(Action::CloseSelect);
                return true;
            }
            if self.client.state().interaction_modal.is_some() {
                self.dispatch(Action::CloseModal);
                return true;
            }
            if self.client.state().forwarding.is_some() {
                self.dispatch(Action::CloseForward);
                return true;
            }
            if self.client.state().switch_voice.is_some() {
                self.dispatch(Action::CancelVoiceSwitch);
                return true;
            }
            if self.client.state().channel_dialog.is_some() {
                self.dispatch(Action::CloseChannelDialog);
                return true;
            }
            if self.client.state().leave.is_some() {
                self.dispatch(Action::CloseLeave);
                return true;
            }
            if self.client.state().invite.is_some() {
                self.dispatch(Action::CloseInvite);
                return true;
            }
            if self.client.state().join.is_some() {
                self.dispatch(Action::CloseJoin);
                return true;
            }
            if self.client.state().create_server.is_some() {
                self.dispatch(Action::CloseCreateServer);
                return true;
            }
            if self.client.state().poll_draft.is_some() {
                self.dispatch(Action::ClosePollDraft);
                return true;
            }
            if self.client.state().new_dm.is_some() {
                self.dispatch(Action::CloseNewDm);
                return true;
            }
            if self.picker.open {
                self.close_picker();
                return true;
            }
            if self.settings.open {
                self.settings.open = false;
                return true;
            }
            if self.account_ui.open {
                self.account_ui.open = false;
                return true;
            }
            if self.servers_ui.server_menu_open {
                self.servers_ui.server_menu_open = false;
                return true;
            }
            if self.composer_tools.tools_open {
                self.composer_tools.tools_open = false;
                return true;
            }
            if self.leaving.take().is_some() {
                return true;
            }
            if self.menu.take().is_some() || self.member_menu.take().is_some() {
                return true;
            }
            if self.client.state().command_draft().is_some()
                || self.client.state().slash_query().is_some()
            {
                self.dispatch(Action::CloseCommand(false));
                return true;
            }
            if self.client.state().edit().is_some() {
                self.dispatch(Action::CancelEdit);
                return true;
            }
            if self.client.state().compose().is_some() {
                self.dispatch(Action::CancelCompose);
                return true;
            }
            if self.client.state().new_post().is_some() {
                self.dispatch(Action::CloseNewPost);
                return true;
            }
            if self.client.state().new_thread().is_some() {
                self.dispatch(Action::CloseNewThread);
                return true;
            }
            if self.client.state().aside.is_some() {
                self.dispatch(Action::CloseAside);
                return true;
            }
            if self.client.state().thread_list().is_some() {
                self.dispatch(Action::ShowThreads(false));
                return true;
            }
            if self.inbox_ui.open {
                self.close_inbox();
                return true;
            }
            if self.client.state().profile.is_some() {
                self.save_profile_note();
                self.dispatch(Action::CloseProfile);
                return true;
            }
            if self.client.state().pins.is_some() {
                self.dispatch(Action::ShowPins(false));
                return true;
            }
            if self.client.state().search_shown().is_some() {
                self.dispatch(Action::Search(String::new()));
                return true;
            }
        }
        false
    }

    /// A new room's draft replaces the composer's text, as does a draft the
    /// core changed itself (a sent message's, once the network took it);
    /// otherwise typed text goes to the core as the draft. True when the
    /// composer changed.
    fn sync_composer(&mut self) -> bool {
        let selection = self.client.state().selection_version;
        if selection != self.composer_selection {
            self.composer_selection = selection;
            self.revealed.clear();
            self.leaving = None;
            self.menu = None;
            self.member_menu = None;
            self.composer_tools.tools_open = false;
            self.composer_tools.told_mention = None;
            self.composer
                .replace_text(self.client.state().draft().to_owned());
            self.told_draft.clone_from(&self.composer.text);
            return true;
        }
        if self.composer.text != self.told_draft {
            self.told_draft.clone_from(&self.composer.text);
            self.client
                .dispatch(Action::SetDraft(self.told_draft.clone()));
            return false;
        }
        let draft = self.client.state().draft();
        if draft != self.told_draft {
            self.composer.replace_text(draft.to_owned());
            self.told_draft.clone_from(&self.composer.text);
            return true;
        }
        false
    }

    /// A backend or a linking started since the last look: the pump
    /// follows it in place of the one before.
    pub(crate) fn follow(&mut self) {
        if let Some(url) = self.client.take_ask_to_open() {
            self.leaving = Some(url);
        }
        if !self.pump.ready() {
            return;
        }
        let runtime = self.client.runtime().clone();
        if let Some(events) = self.client.take_events() {
            self.pump.follow_events(&runtime, events);
        }
        if let Some(progress) = self.client.take_linking() {
            self.pump.follow_linking(&runtime, progress);
        }
        if self.client.state().discord_link.is_none() {
            self.pump.stop_linking();
        }
    }
}
