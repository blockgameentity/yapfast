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
    pump::{Inbound, Pump},
    view::qr,
};

pub struct Window {
    pub client: Client,
    pub look: Look,
    pump: Pump,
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
    pub fn new(client: Client) -> Self {
        let composer = TextEdit::new(client.state().draft());
        let told_draft = composer.text.clone();
        let composer_selection = client.state().selection_version;
        let mut lists = Lists::default();
        lists.follow(client.state());
        Self {
            client,
            look: Look::default(),
            pump: Pump::default(),
            composer,
            composer_selection,
            told_draft,
            token: TextEdit::new("").secure(),
            qr: qr::Code::default(),
            lists,
            roster: Default::default(),
            friends: Default::default(),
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

    /// Rune's waker, once: the backend started before the window ran is
    /// followed from here.
    pub fn setup(&mut self, waker: rune::Waker) {
        self.pump.set_waker(waker);
        self.rail_pictures();
        self.follow();
    }

    /// Takes in what the backend sent and what was typed; true when the
    /// view has something new to show.
    pub fn poll(&mut self, _: f64, _: &mut Tx) -> bool {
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
            }
            self.follow();
        }
        changed |= self.sync_composer();
        self.sync_editor();
        self.sync_forward();
        self.sync_profile_note();
        self.profile_pictures();
        self.follow();
        let state = self.client.state();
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

    /// Global key shortcuts: Escape dismisses the topmost overlay or side panel;
    /// Left/Right step through the image viewer when open.
    pub fn on_key(&mut self, event: &KeyEvent, _: &mut Tx) -> bool {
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
        if event.key == Key::Escape {
            if self.client.state().forwarding.is_some() {
                self.dispatch(Action::CloseForward);
                return true;
            }
            if self.leaving.take().is_some() {
                return true;
            }
            if self.menu.take().is_some() || self.member_menu.take().is_some() {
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
    fn follow(&mut self) {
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
