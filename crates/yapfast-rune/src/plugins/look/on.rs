//! The plugin build's half of [`super`].

use std::{collections::BTreeSet, sync::Arc};

use rune::{El, row, text};
use yapfast_core::{
    application::{Action, MenuChoice},
    chat::Permission,
    plugins::{
        Input, Manifest,
        ui::{self, Checked, NetworkName, Subject, Target, UiOverrides},
    },
};

use super::{Part, PlaceKind};
use crate::{
    look::type_,
    view::menu::{Act, Row},
    window::Window,
};

/// Splits what a plugin's added row keeps in its `key`: its id, and what the
/// menu was about.
const SEPARATOR: char = '\u{1f}';

/// What these plugins' manifests ask of the interface, or nothing when none
/// changes it.
fn overrides(manifests: &[Manifest]) -> Option<Arc<UiOverrides>> {
    let checked: Vec<Checked> = manifests.iter().map(ui::check).collect();
    for plugin in checked.iter().filter(|plugin| !plugin.refused.is_empty()) {
        tracing::warn!(
            plugin = %plugin.id,
            refused = plugin.refused.len(),
            "some of a plugin's changes to the interface were refused"
        );
    }
    let (overrides, conflicts) = ui::derive(&checked, &Default::default());
    for conflict in &conflicts {
        tracing::warn!(
            kept = %conflict.kept,
            lost = %conflict.lost,
            "two plugins change the same part of the interface"
        );
    }
    overrides
}

/// The overrides with what the running plugins asked for (`ui.hide_parts`)
/// laid over them, leaving out a plugin whose changes to Yapfast's look the
/// person turned off.
fn with_asked(
    overrides: Option<Arc<UiOverrides>>,
    hidden: &[(ui::Part, String)],
    colours: &[(&'static str, u32, String)],
    looks_off: &BTreeSet<String>,
) -> Option<Arc<UiOverrides>> {
    let hidden: Vec<ui::Part> = hidden
        .iter()
        .filter(|(_, plugin)| !looks_off.contains(plugin))
        .map(|(part, _)| *part)
        .collect();
    let colours: Vec<_> = colours
        .iter()
        .filter(|(_, _, plugin)| !looks_off.contains(plugin))
        .collect();
    if hidden.is_empty() && colours.is_empty() {
        return overrides;
    }
    let mut merged = overrides.map_or_else(UiOverrides::default, |overrides| (*overrides).clone());
    for part in hidden {
        merged.hide(part);
    }
    // A colour a manifest sets keeps over a running plugin's; a plugin that
    // sets one and declares no `ui` joins the names.
    for (token, colour, plugin) in colours {
        if merged.colours.iter().any(|(set, _, _)| set == token) {
            continue;
        }
        let index = match merged.plugins.iter().position(|name| name.id == *plugin) {
            Some(index) => index,
            None => {
                merged.plugins.push(ui::PluginName {
                    id: plugin.clone(),
                    name: plugin.clone(),
                });
                merged.plugins.len() - 1
            }
        };
        merged.colours.push((token, *colour, index));
    }
    Some(Arc::new(merged))
}

fn part(part: Part) -> ui::Part {
    match part {
        Part::TimelineTyping => ui::Part::TimelineTyping,
        Part::MessageReply => ui::Part::MessageReply,
        Part::MessageReact => ui::Part::MessageReact,
        Part::MessageMore => ui::Part::MessageMore,
        Part::AccountIdentity => ui::Part::AccountIdentity,
        Part::TimelineIntro => ui::Part::TimelineIntro,
        Part::ComposerGif => ui::Part::ComposerGif,
        Part::ComposerSticker => ui::Part::ComposerSticker,
        Part::ComposerEmoji => ui::Part::ComposerEmoji,
        Part::ComposerPlus => ui::Part::ComposerPlus,
        Part::Rail => ui::Part::Rail,
        Part::Sidebar => ui::Part::Sidebar,
        Part::Header => ui::Part::Header,
        Part::AccountPanel => ui::Part::AccountPanel,
        Part::Members => ui::Part::Members,
    }
}

fn target(kind: PlaceKind) -> Target {
    match kind {
        PlaceKind::Folder => Target::Folder,
        PlaceKind::Category => Target::Category,
        PlaceKind::Server => Target::Server,
        PlaceKind::ServerHeader => Target::ServerHeader,
        PlaceKind::Dm => Target::Dm,
        PlaceKind::GroupDm => Target::GroupDm,
        PlaceKind::Thread => Target::Thread,
        PlaceKind::Channel => Target::Channel,
    }
}

impl Window {
    /// Builds what the enabled plugins ask of the window again, after one was
    /// turned on or off, installed, updated or removed: their changes to the
    /// interface, and their names in the slots, which is what lets their
    /// toasts, banners, dialogs, buttons and badges draw.
    ///
    /// The plugins of the development folder (`YAPFAST_PLUGINS_DIR`) come
    /// first, then the store's enabled ones; a plugin in both is the
    /// folder's. A plugin turned off keeps its place in the slots with
    /// nothing drawn, so what the others drew stays theirs.
    pub(crate) fn refresh_plugins(&mut self) {
        let found = yapfast_core::plugins::load_from_environment();
        // What a development folder's `slots.json` shows, once: a stand-in
        // for what its module would draw, for trying the widgets.
        let previews: Vec<_> = if self.plugins_ui.look.previewed {
            Vec::new()
        } else {
            self.plugins_ui.look.previewed = true;
            found
                .iter()
                .flat_map(yapfast_core::plugins::preview)
                .collect()
        };
        let mut manifests: Vec<Manifest> = found.into_iter().map(|found| found.manifest).collect();
        let store: Vec<_> = self
            .client
            .app
            .plugin_interfaces()
            .into_iter()
            .filter(|manifest| !manifests.iter().any(|found| found.id == manifest.id))
            .collect();
        manifests.extend(store);
        let names = manifests
            .iter()
            .map(|manifest| ui::PluginName {
                id: manifest.id.clone(),
                name: manifest.name.clone(),
            })
            .collect();
        self.client.app.add_plugin_names(names);
        // A plugin whose changes to Yapfast's look the person turned off
        // keeps its rows and buttons.
        let looks_off: BTreeSet<String> = self.prefs.get("plugin_looks_off").unwrap_or_default();
        for manifest in manifests
            .iter_mut()
            .filter(|manifest| looks_off.contains(&manifest.id))
        {
            manifest.ui = None;
        }
        // A menu row that follows one of its plugin's settings shows only
        // while the setting says so.
        for manifest in manifests
            .iter_mut()
            .filter(|manifest| manifest.menus_follow_settings())
        {
            if let Some(values) = self.client.app.plugin_setting_values(&manifest.id) {
                manifest.keep_menus_for(&values);
            }
        }
        // A plugin turned off where the person is changes nothing of the
        // window there.
        if let Some(slots) = self.client.state().plugin_slots.as_deref() {
            for manifest in manifests
                .iter_mut()
                .filter(|manifest| slots.is_off_here(&manifest.id))
            {
                manifest.ui = None;
            }
        }
        self.plugins_ui.look.overrides = with_asked(
            overrides(&manifests),
            &self.client.app.plugin_hidden_parts(),
            &self.client.app.plugin_colours(),
            &looks_off,
        );
        self.plugins_ui.look.version += 1;
        for output in previews {
            self.client
                .apply(yapfast_core::chat::Event::PluginSlot(output));
        }
    }

    /// Whether the plugins hide `part`.
    pub(crate) fn plugin_hides(&self, hidden: Part) -> bool {
        self.plugins_ui
            .look
            .overrides
            .as_deref()
            .is_some_and(|overrides| overrides.hides(part(hidden)))
    }

    /// The Discord permissions this account holds at `place` (a server, or a
    /// channel of one), by the names a menu row's `when.permission` uses.
    fn plugin_granted(&self, place: &str) -> Vec<&'static str> {
        const NAMED: [(&str, Permission); 21] = [
            ("create_instant_invite", Permission::CreateInvite),
            ("kick_members", Permission::Kick),
            ("ban_members", Permission::Ban),
            ("moderate_members", Permission::Moderate),
            ("manage_roles", Permission::ManageRoles),
            ("manage_channels", Permission::ManageChannels),
            ("manage_guild", Permission::ManageServer),
            ("change_nickname", Permission::ChangeNickname),
            ("manage_nicknames", Permission::ManageNicknames),
            ("view_channel", Permission::ViewChannel),
            ("send_messages", Permission::SendMessages),
            ("read_message_history", Permission::ReadHistory),
            ("manage_messages", Permission::ManageMessages),
            ("manage_threads", Permission::ManageThreads),
            ("connect", Permission::Connect),
            ("mute_members", Permission::MuteMembers),
            ("deafen_members", Permission::DeafenMembers),
            ("move_members", Permission::MoveMembers),
            ("view_audit_log", Permission::ViewAuditLog),
            ("manage_guild_expressions", Permission::ManageExpressions),
            ("create_events", Permission::CreateEvents),
        ];
        if !place.starts_with("discord:") {
            return Vec::new();
        }
        let core = &self.client.app;
        let mut granted: Vec<&'static str> = NAMED
            .into_iter()
            .filter(|(_, permission)| core.may(place, *permission))
            .map(|(name, _)| name)
            .collect();
        // Discord's administrator holds every permission, so every bit says so.
        if granted.len() == NAMED.len() {
            granted.push("administrator");
        }
        granted
    }

    /// A place's menu with the plugins' changes: its built-in rows hidden,
    /// relabelled or moved, and the rows they add after them.
    pub(crate) fn plugin_edit_place_rows(&self, kind: PlaceKind, id: &str, rows: &mut Vec<Row>) {
        let Some(overrides) = self.plugins_ui.look.overrides.clone() else {
            return;
        };
        let state = self.client.state();
        let room = state.rooms.iter().find(|room| room.id == id);
        let granted = self.plugin_granted(id);
        let subject = Subject {
            network: match room.map(|room| room.network) {
                Some(yapfast_core::network::Network::Discord) => NetworkName::Discord,
                _ => NetworkName::Matrix,
            },
            own: false,
            // One-to-one, as `when.dm` says: a group DM's menu is `group_dm`.
            dm: room.is_some_and(|room| room.direct && room.person.is_some()),
            has_attachment: false,
            has_embeds: false,
            voice: room.is_some_and(|room| room.voice),
            is_bot: false,
            roles: &[],
            granted: &granted,
        };
        let target = target(kind);
        edit_rows(&overrides, target, &subject, rows);
        // A server as `servers.list` and `room_selected` name it, the bare
        // guild, rather than the rail's own `discord:<guild>`.
        let named = match target {
            Target::Server | Target::ServerHeader => yapfast_plugin_api::shapes::server(id),
            _ => id,
        };
        rows.extend(added_rows(&overrides, target, &subject, named));
    }

    /// Someone's menu with the plugins' changes, and the rows they add to a
    /// profile's own menu when `profile` is where it opened.
    pub(crate) fn plugin_edit_person_rows(&self, user: &str, profile: bool, rows: &mut Vec<Row>) {
        let Some(overrides) = self.plugins_ui.look.overrides.clone() else {
            return;
        };
        let state = self.client.state();
        let granted = state
            .selected
            .as_deref()
            .map(|place| self.plugin_granted(place))
            .unwrap_or_default();
        let member = state.person(user);
        let room = state.selected_room();
        let subject = Subject {
            network: match room.map(|room| room.network) {
                Some(yapfast_core::network::Network::Discord) => NetworkName::Discord,
                _ => NetworkName::Matrix,
            },
            // The account by its Discord id, as the menu's person is named.
            own: state.discord_user.as_deref() == Some(user)
                || state.account.as_deref() == Some(user),
            dm: room.is_some_and(|room| room.direct),
            has_attachment: false,
            has_embeds: false,
            voice: false,
            is_bot: member.as_ref().is_some_and(|person| person.bot),
            roles: member.as_ref().map_or(&[][..], |person| &person.roles[..]),
            granted: &granted,
        };
        edit_rows(&overrides, Target::User, &subject, rows);
        rows.extend(added_rows(&overrides, Target::User, &subject, user));
        if profile {
            rows.extend(added_rows(&overrides, Target::UserProfile, &subject, user));
        }
    }

    /// A plugin's added menu row was chosen: its plugin is told, with what the
    /// menu was about.
    pub(crate) fn plugin_menu_row(&mut self, key: &str) {
        let Some((id, about)) = key.split_once(SEPARATOR) else {
            return;
        };
        let Some(overrides) = self.plugins_ui.look.overrides.clone() else {
            return;
        };
        if let Some((plugin, action)) = overrides.chosen(id) {
            self.dispatch(Action::PluginInput(Input::Menu {
                plugin: plugin.id.clone(),
                action: action.to_owned(),
                target: about.to_owned(),
                emoji: None,
            }));
        }
    }

    /// The buttons plugins add at the foot of the server rail: a `side` tile
    /// each, named by its label and its plugin on hover, so none passes for
    /// Yapfast's own.
    pub(crate) fn plugin_rail_buttons(&self, side: f32) -> Vec<El> {
        let Some(overrides) = self.plugins_ui.look.overrides.as_deref() else {
            return Vec::new();
        };
        let look = &self.look;
        overrides
            .rail
            .iter()
            .enumerate()
            .map(|(at, (button, plugin))| {
                let credit = credit(overrides, *plugin, &button.label);
                let id = UiOverrides::row_id(*plugin, &button.action);
                let initial: String = button.label.chars().take(1).collect();
                row()
                    .key(format!("rail/plugin/{at}"))
                    .role("button")
                    .label(credit.clone())
                    .help(credit)
                    .focusable(true)
                    .size(side, side)
                    .center()
                    .radius(side / 3.0)
                    .fill(look.chat)
                    .hover(look.hover)
                    .child(text(initial).font(type_::TITLE).color(look.text))
                    .on_press(move |w: &mut Window| w.plugin_button(&id))
            })
            .collect()
    }

    /// The buttons plugins add at the end of a conversation's header.
    pub(crate) fn plugin_header_buttons(&self) -> Vec<El> {
        let Some(overrides) = self.plugins_ui.look.overrides.as_deref() else {
            return Vec::new();
        };
        let look = &self.look;
        overrides
            .header
            .iter()
            .enumerate()
            .map(|(at, (button, plugin))| {
                let credit = credit(overrides, *plugin, &button.label);
                let id = UiOverrides::row_id(*plugin, &button.action);
                row()
                    .key(format!("header/plugin/{at}"))
                    .role("button")
                    .label(credit.clone())
                    .help(credit)
                    .focusable(true)
                    .px(10.0)
                    .h(30.0)
                    .center()
                    .radius(6.0)
                    .fill(look.chat)
                    .hover(look.hover)
                    .child(
                        text(button.label.clone())
                            .font(type_::SMALL)
                            .color(look.secondary),
                    )
                    .on_press(move |w: &mut Window| w.plugin_button(&id))
            })
            .collect()
    }

    /// A rail item or header button was pressed: its plugin is told, with the
    /// open conversation as its target, as a menu row's is.
    fn plugin_button(&mut self, id: &str) {
        let target = self
            .client
            .state()
            .selected_room()
            .map_or_else(String::new, |room| room.id.clone());
        self.plugin_menu_row(&format!("{id}{SEPARATOR}{target}"));
    }
}

/// A button's label with its plugin's name.
fn credit(overrides: &UiOverrides, plugin: usize, label: &str) -> String {
    match overrides.plugins.get(plugin) {
        Some(name) => format!("{label} \u{b7} {}", name.name),
        None => label.to_owned(),
    }
}

/// The rows `target`'s menu gains, under a line, after its own.
fn added_rows(
    overrides: &UiOverrides,
    target: Target,
    subject: &Subject<'_>,
    about: &str,
) -> Vec<Row> {
    overrides
        .added
        .iter()
        .filter(|(added, _)| added.target.covers(target) && added.when.matches(subject))
        .filter_map(|(added, index)| {
            let plugin = overrides.plugins.get(*index)?;
            Some(Row {
                separated: true,
                // Whose row it is, so no plugin's row passes for Yapfast's own.
                subtitle: Some(plugin.name.clone()),
                key: format!(
                    "{}{SEPARATOR}{about}",
                    UiOverrides::row_id(*index, &added.action)
                ),
                ..Row::plain(Act::Plugin, added.label.clone())
            })
        })
        .collect()
}

/// Applies the plugins' changes to `target`'s built-in rows: a row hidden,
/// relabelled (its plugin named under it, so no row passes for Yapfast's own
/// words), or moved before or after another. Only the rows in
/// `ui::EDITABLE_ROWS` are touched.
fn edit_rows(overrides: &UiOverrides, target: Target, subject: &Subject<'_>, rows: &mut Vec<Row>) {
    for (change, plugin) in &overrides.rows {
        if !change.target.covers(target) || !change.when.matches(subject) {
            continue;
        }
        let Some(at) = rows
            .iter()
            .position(|row| row_name(&row.act) == Some(change.row.as_str()))
        else {
            continue;
        };
        if change.hide {
            rows.remove(at);
            continue;
        }
        if let Some(label) = &change.label {
            let row = &mut rows[at];
            row.label = label.clone().into();
            if row.subtitle.is_none()
                && let Some(name) = overrides.plugins.get(*plugin)
            {
                row.subtitle = Some(format!("Renamed by the {} plugin", name.name));
            }
        }
        if let Some(place) = &change.place {
            let (anchor, after) = match place {
                ui::Place::Before(anchor) => (anchor, false),
                ui::Place::After(anchor) => (anchor, true),
            };
            if !ui::EDITABLE_ROWS.contains(&anchor.as_str()) {
                continue;
            }
            let row = rows.remove(at);
            match rows
                .iter()
                .position(|other| row_name(&other.act) == Some(anchor.as_str()))
            {
                Some(other) => rows.insert(if after { other + 1 } else { other }, row),
                // The anchor isn't in this menu: the row stays where it was.
                None => rows.insert(at, row),
            }
        }
    }
}

/// The id a manifest names a built-in row by (`ui::EDITABLE_ROWS`), when the
/// row is one a plugin may change.
fn row_name(act: &Act) -> Option<&'static str> {
    use MenuChoice as C;
    let name = match act {
        Act::Place(choice) | Act::Person(choice) => match choice {
            C::MarkRead => "mark-read",
            C::JoinVoice => "join-voice",
            C::OpenChat => "open-chat",
            C::Profile => "profile",
            C::Message => "message",
            C::Pin => "pin",
            C::Unpin => "unpin",
            C::Call => "call",
            C::AddNote => "add-note",
            C::AddNickname => "add-nickname",
            C::EditNickname => "edit-nickname",
            C::CloseDm => "close-dm",
            C::InviteToServer => "invite-to-server",
            C::Ignore => "ignore",
            C::Unignore => "unignore",
            C::Mute => "mute",
            C::Unmute => "unmute",
            C::CopyLink => "copy-link",
            C::CopyId => "copy-id",
            C::Mention => "mention",
            C::ServerNickname => "server-nickname",
            C::Roles => "roles",
            C::ChannelMute => "channel-mute",
            C::ChannelNotifications => "channel-notifications",
            C::MuteServer => "mute-server",
            C::UnmuteServer => "unmute-server",
            C::ServerNotifications => "server-notifications",
            C::HideMuted => "hide-muted",
            C::ShowAllChannels => "show-all-channels",
            C::Invite => "invite",
            C::PinChannel => "pin-channel",
            C::UnpinChannel => "unpin-channel",
            C::AddToChannelList => "add-to-channel-list",
            C::RemoveFromChannelList => "remove-from-channel-list",
            C::UnfollowCategory => "unfollow-category",
            C::JoinThread => "join-thread",
            C::LeaveThread => "leave-thread",
            C::EditThread => "edit-thread",
            C::EditThreadTags => "edit-thread-tags",
            C::CloseThread => "close-thread",
            C::ReopenThread => "reopen-thread",
            C::ExpandThread => "expand-thread",
            C::SearchThread => "search-thread",
            C::ThreadPins => "thread-pins",
            C::CreateChannel => "create-channel",
            C::CreateCategory => "create-category",
            C::EditChannel => "edit-channel",
            C::ServerSettings => "server-settings",
            _ => return None,
        },
        Act::ShowAll => "show-all-channels",
        _ => return None,
    };
    ui::EDITABLE_ROWS.contains(&name).then_some(name)
}

#[cfg(test)]
impl Window {
    /// Takes `manifests` as the enabled plugins' interface changes, as
    /// `refresh_plugins` does with the ones it finds.
    pub(crate) fn use_plugin_manifests(&mut self, manifests: &[Manifest]) {
        self.plugins_ui.look.overrides = overrides(manifests);
        self.plugins_ui.look.version += 1;
    }
}
