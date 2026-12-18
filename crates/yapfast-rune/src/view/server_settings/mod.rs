//! A Discord server's settings, over the dimmed window: the pages this
//! account may change down the left under Discord's groups, headed by the
//! server's name, with Delete Server last for its owner; the open page on
//! the right, and Discord's bar over its foot once its draft differs from
//! what Discord has. Leaving with changes nudges the bar instead.
//!
//! What each page holds, and what this account may do there, is the core's
//! (`ServerSettings`, opened by `Action::OpenServerSettings`); the window
//! keeps only the fields being typed in and which dropdown is open
//! ([`ServerSettingsUi`]), and lets go of them as the settings close.
//! Pages still to port show where to change them for now.

mod audit;
mod form;
mod general;
mod invites;
mod moderation;
mod ownership;
mod people;

use rune::{El, ScrollSpec, TextEdit, col, row, text};
use yapfast_core::{
    application::{
        Action, AuditInput, BanInput, InviteInput, OwnershipInput, ServerSettings, SettingsPage,
        SettingsText,
    },
    chat::{ServerPicture, SettingsSection},
    i18n::tr,
};

use super::kit::{Kind, button, line, small_button};
use crate::{
    look::{rgb, type_},
    window::Window,
};

/// Which dropdown is open, at most one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drop {
    SystemChannel,
    AfkChannel,
    AfkTimeout,
    MembersSort,
    MembersPageSize,
    AuditUser,
    AuditAction,
    PauseHours,
}

impl Drop {
    fn key(self) -> &'static str {
        match self {
            Self::SystemChannel => "system-channel",
            Self::AfkChannel => "afk-channel",
            Self::AfkTimeout => "afk-timeout",
            Self::MembersSort => "members-sort",
            Self::MembersPageSize => "members-page-size",
            Self::AuditUser => "audit-user",
            Self::AuditAction => "audit-action",
            Self::PauseHours => "pause-hours",
        }
    }
}

/// A field the window types in, and what it last told the core, so a
/// frame with no typing sends nothing and a change the core made (Reset)
/// shows.
pub struct Typed {
    pub edit: TextEdit,
    told: String,
}

impl Typed {
    fn new(text: &str) -> Self {
        Self {
            edit: TextEdit::new(text),
            told: text.to_owned(),
        }
    }

    /// What was typed since the last look, to tell the core; otherwise
    /// the core's text, when it changed it, replaces the field's.
    fn follow(&mut self, core: &str) -> Option<String> {
        if self.edit.text != self.told {
            self.told.clone_from(&self.edit.text);
            return Some(self.told.clone());
        }
        if core != self.told {
            self.edit.replace_text(core.to_owned());
            core.clone_into(&mut self.told);
        }
        None
    }
}

impl Default for Typed {
    fn default() -> Self {
        Self::new("")
    }
}

/// The window's own while the settings are open.
#[derive(Default)]
pub struct ServerSettingsUi {
    /// The server whose settings these are, while they're open.
    server: Option<String>,
    pub open: Option<Drop>,
    /// The member on Members whose moderation shows, by id.
    pub menu: Option<String>,
    pub name: Typed,
    pub description: Typed,
    pub member_search: Typed,
    pub ban_query: Typed,
    /// The server's name to delete it, or the emailed code to give it away.
    pub ownership: Typed,
}

impl Window {
    /// Follows the core's settings: fresh fields as they open (or open on
    /// another server), typing to the core, the core's texts to the fields.
    pub(crate) fn sync_server_settings(&mut self) {
        let Some(core) = self.client.state().server_settings.as_ref() else {
            if self.server_settings_ui.server.is_some() {
                self.server_settings_ui = ServerSettingsUi::default();
            }
            return;
        };
        if self.server_settings_ui.server.as_deref() != Some(core.server.as_str()) {
            self.server_settings_ui = ServerSettingsUi {
                server: Some(core.server.clone()),
                ..ServerSettingsUi::default()
            };
        }
        let mut actions = Vec::new();
        let ui = &mut self.server_settings_ui;
        match &core.page {
            Some(SettingsPage::Profile(page)) => {
                if let Some(text) = ui.name.follow(&page.name) {
                    actions.push(Action::WriteServerSetting {
                        field: SettingsText::Name,
                        text,
                    });
                }
                if let Some(text) = ui.description.follow(&page.description) {
                    actions.push(Action::WriteServerSetting {
                        field: SettingsText::Description,
                        text,
                    });
                }
            }
            Some(SettingsPage::Bans(page)) => {
                if let Some(text) = ui.ban_query.follow(&page.query) {
                    actions.push(Action::Bans(BanInput::Query(text)));
                }
            }
            Some(SettingsPage::Members(page)) => {
                // Searched on Enter, as the typing settles in iced.
                if ui.member_search.edit.text.is_empty() && !page.text.is_empty() {
                    actions.push(Action::Members(
                        yapfast_core::application::MemberInput::Search(String::new()),
                    ));
                }
            }
            _ => {}
        }
        let typed = core.ownership.as_ref().map(|ownership| match ownership {
            yapfast_core::application::Ownership::Delete(ask) => ask.typed.clone(),
            yapfast_core::application::Ownership::Transfer(ask) => {
                ask.code.clone().unwrap_or_default()
            }
        });
        match typed {
            Some(typed) => {
                if let Some(text) = ui.ownership.follow(&typed) {
                    actions.push(Action::Ownership(OwnershipInput::Type(text)));
                }
            }
            None => ui.ownership = Typed::default(),
        }
        let urls = pictures(core);
        for action in actions {
            self.client.dispatch(action);
        }
        let urls = self.missing(urls.iter().map(String::as_str));
        self.load(urls);
    }

    /// Escape in the settings: an open dropdown closes, then a dialog over
    /// the page, then the settings (unless they have changes, which nudges
    /// the bar). False when they aren't open.
    pub(crate) fn escape_server_settings(&mut self) -> bool {
        let Some(core) = self.client.state().server_settings.as_ref() else {
            return false;
        };
        if self.server_settings_ui.open.take().is_some() {
            return true;
        }
        let action = dialog_cancel(core).unwrap_or(Action::CloseServerSettings);
        self.dispatch(action);
        true
    }

    /// The system's file dialog for one of the server's pictures; what's
    /// chosen comes back through the pump.
    pub(crate) fn pick_server_picture(&mut self, kind: ServerPicture) {
        let runtime = self.client.runtime().clone();
        self.pump.pick_picture(&runtime, kind);
    }
}

/// The pictures the open page shows.
fn pictures(core: &ServerSettings) -> Vec<String> {
    let mut urls = Vec::new();
    match &core.page {
        Some(SettingsPage::Profile(page)) => urls.extend(page.icon().0.map(str::to_owned)),
        Some(SettingsPage::BoostPerks(page)) => {
            for kind in [ServerPicture::Banner, ServerPicture::Splash] {
                urls.extend(page.picture(kind).0.map(str::to_owned));
            }
        }
        Some(SettingsPage::Members(page)) => {
            urls.extend(page.on_page().iter().map(|m| m.person.avatar.clone()));
        }
        Some(SettingsPage::Bans(page)) => {
            urls.extend(page.on_page().iter().map(|ban| ban.user.avatar.clone()));
        }
        Some(SettingsPage::Invites(page)) => urls.extend(
            page.invites
                .iter()
                .filter_map(|invite| invite.inviter.as_ref().map(|i| i.avatar.clone())),
        ),
        Some(SettingsPage::AuditLog(page)) => {
            urls.extend(page.actors.iter().map(|(_, user)| user.avatar.clone()));
        }
        _ => {}
    }
    urls
}

/// What closes the dialog open over the page, if one is.
fn dialog_cancel(core: &ServerSettings) -> Option<Action> {
    if core.ownership.is_some() {
        return Some(Action::Ownership(OwnershipInput::Cancel));
    }
    match core.page.as_ref()? {
        SettingsPage::Bans(page) if page.open.is_some() => Some(Action::Bans(BanInput::Close)),
        SettingsPage::Invites(page) if page.security.is_some() => {
            Some(Action::Invites(InviteInput::CloseSecurity))
        }
        _ => None,
    }
}

/// A page's name in the column, and the group it's under.
fn section_look(section: SettingsSection) -> (&'static str, &'static str) {
    match section {
        SettingsSection::Profile => (tr("Server Profile"), ""),
        SettingsSection::Engagement => (tr("Engagement"), ""),
        SettingsSection::BoostPerks => (tr("Boost Perks"), ""),
        SettingsSection::Emoji => (tr("Emoji"), tr("EXPRESSION")),
        SettingsSection::Stickers => (tr("Stickers"), tr("EXPRESSION")),
        SettingsSection::Soundboard => (tr("Soundboard"), tr("EXPRESSION")),
        SettingsSection::Members => (tr("Members"), tr("PEOPLE")),
        SettingsSection::Roles => (tr("Roles"), tr("PEOPLE")),
        SettingsSection::Invites => (tr("Invites"), tr("PEOPLE")),
        SettingsSection::Integrations => (tr("Integrations"), tr("APPS")),
        SettingsSection::Safety => (tr("Safety Setup"), tr("MODERATION")),
        SettingsSection::AuditLog => (tr("Audit Log"), tr("MODERATION")),
        SettingsSection::Bans => (tr("Bans"), tr("MODERATION")),
        SettingsSection::Template => (tr("Server Template"), ""),
    }
}

fn section_key(section: SettingsSection) -> &'static str {
    match section {
        SettingsSection::Profile => "profile",
        SettingsSection::Engagement => "engagement",
        SettingsSection::BoostPerks => "boost",
        SettingsSection::Emoji => "emoji",
        SettingsSection::Stickers => "stickers",
        SettingsSection::Soundboard => "soundboard",
        SettingsSection::Members => "members",
        SettingsSection::Roles => "roles",
        SettingsSection::Invites => "invites",
        SettingsSection::Integrations => "integrations",
        SettingsSection::Safety => "safety",
        SettingsSection::AuditLog => "audit-log",
        SettingsSection::Bans => "bans",
        SettingsSection::Template => "template",
    }
}

/// The settings over the dimmed window, with what's open over them.
pub fn view(w: &Window, core: &ServerSettings) -> El {
    let look = &w.look;
    let mut page = col().w_full().padding(24.0).gap(20.0);
    if core.loading() {
        page = page.child(form::note(look, tr("Loading...")));
    }
    if let Some(shown) = &core.page {
        page = page.child(match shown {
            SettingsPage::Profile(page) => general::profile(w, core, page),
            SettingsPage::Engagement(page) => general::engagement(w, core, page),
            SettingsPage::BoostPerks(page) => general::boost(w, core, page),
            SettingsPage::Members(page) => people::members(w, core, page),
            SettingsPage::Invites(page) => invites::invites(w, core, page),
            SettingsPage::Safety(page) => moderation::safety(w, core, page),
            SettingsPage::AuditLog(page) => audit::audit_log(w, page),
            SettingsPage::Bans(page) => moderation::bans(w, page),
            SettingsPage::Roles(_)
            | SettingsPage::Emoji(_)
            | SettingsPage::Stickers(_)
            | SettingsPage::Soundboard(_)
            | SettingsPage::Integrations(_)
            | SettingsPage::Template(_) => not_yet(w, core.section),
        });
    }
    if let Some(problem) = core.problem() {
        page = page.child(form::error(look, &problem));
    }
    if let Some(error) = &core.error {
        page = page.child(form::error(look, error));
    }
    let mut right = col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(look.chat)
        .child(
            row()
                .w_full()
                .h(52.0)
                .px(20.0)
                .items_center()
                .child(el_grow())
                .child(button(
                    look,
                    "server-settings/close",
                    tr("Close"),
                    Kind::Plain,
                    Some(|w| w.dispatch(Action::CloseServerSettings)),
                )),
        )
        .child(
            col()
                .key("server-settings/body")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(page),
        );
    if (core.changed() || core.saving) && !core.immediate() {
        right = right.child(bar(w, core));
    }
    let card = row()
        .key("server-settings")
        .w(900.0)
        .h(640.0)
        .max_w_full()
        .radius(12.0)
        .fill(look.chat)
        .child(nav(w, core))
        .child(right);
    let mut layers = rune::el()
        .key("server-settings/layers")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .child(over(look, card).key("server-settings/backdrop"));
    match &core.page {
        Some(SettingsPage::Bans(page)) if page.open.is_some() => {
            layers = layers.child(moderation::ban_dialog(w, core, page));
        }
        Some(SettingsPage::Invites(page)) if page.security.is_some() => {
            layers = layers.child(invites::security_dialog(w, page));
        }
        _ => {}
    }
    if let Some(ownership) = &core.ownership {
        layers = layers.child(ownership::dialog(w, core, ownership));
    }
    layers
}

fn el_grow() -> El {
    rune::el().grow(1.0)
}

/// The pages' column: the server's name over the pages this account may
/// change, under Discord's groups, then Delete Server for its owner. A
/// heading with nothing under it goes.
fn nav(w: &Window, core: &ServerSettings) -> El {
    let look = &w.look;
    let app = &w.client.app;
    let name = app
        .state
        .servers
        .iter()
        .find(|known| known.id == core.server)
        .map(|known| known.name.to_uppercase())
        .unwrap_or_default();
    let mut column = col()
        .key("server-settings/nav")
        .w(220.0)
        .h_full()
        .padding(12.0)
        .gap(2.0)
        .fill(look.rail)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(nav_heading(look, &name));
    let mut group = "";
    for section in app.settings_sections(&core.server) {
        let (label, heading) = section_look(section);
        if section == SettingsSection::Template {
            column = column.child(line(look));
        } else if heading != group {
            group = heading;
            if !heading.is_empty() {
                column = column.child(nav_heading(look, heading));
            }
        }
        let active = core.section == section;
        column = column.child(nav_row(
            look,
            format!("server-settings/nav/{}", section_key(section)),
            label,
            active,
            false,
            move |w| {
                w.server_settings_ui.open = None;
                w.dispatch(Action::ServerSettingsSection(section));
            },
        ));
    }
    if app.may_give_up(&core.server) {
        column = column.child(line(look)).child(nav_row(
            look,
            "server-settings/nav/delete".to_owned(),
            tr("Delete Server"),
            false,
            true,
            |w| w.dispatch(Action::Ownership(OwnershipInput::Delete)),
        ));
    }
    column
}

fn nav_heading(look: &crate::look::Look, words: &str) -> El {
    text(words.to_owned())
        .font(type_::HEADING)
        .color(look.muted)
        .w_full()
        .pt(12.0)
        .pb(4.0)
        .px(10.0)
        .truncate()
}

fn nav_row(
    look: &crate::look::Look,
    key: String,
    label: &str,
    active: bool,
    danger: bool,
    press: impl Fn(&mut Window) + 'static,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .w_full()
        .h(32.0)
        .px(10.0)
        .items_center()
        .radius(6.0)
        .fill(if active { look.active } else { look.rail })
        .hover(look.hover)
        .on_press(press)
        .child(
            text(label.to_owned())
                .font(if active { type_::NAME } else { type_::ROW })
                .color(if danger {
                    look.danger
                } else if active {
                    look.text
                } else {
                    look.secondary
                })
                .truncate(),
        )
}

/// Discord's bar: Reset and Save Changes, redder each time leaving was
/// refused.
fn bar(w: &Window, core: &ServerSettings) -> El {
    let look = &w.look;
    let ground = if core.nudge > 0 {
        rgb(0xda373c)
    } else {
        look.rail
    };
    let save = if core.saving {
        tr("Saving...")
    } else {
        tr("Save Changes")
    };
    let mut save_button = row()
        .key("server-settings/save")
        .role("button")
        .label(save)
        .focusable(core.ready())
        .h(34.0)
        .px(16.0)
        .center()
        .radius(6.0)
        .fill(rgb(0x248046).alpha(if core.ready() { 1.0 } else { 0.5 }))
        .child(text(save.to_owned()).font(type_::ROW).color(rgb(0xffffff)));
    if core.ready() {
        save_button = save_button.on_press(|w: &mut Window| w.dispatch(Action::SaveServerSettings));
    }
    row()
        .key("server-settings/bar")
        .w_full()
        .padding(12.0)
        .gap(10.0)
        .items_center()
        .fill(ground)
        .child(
            text(tr("Careful — you have unsaved changes!").to_owned())
                .font(type_::NAME)
                .color(look.text)
                .grow(1.0)
                .truncate(),
        )
        .child(small_button(
            look,
            "server-settings/reset",
            tr("Reset"),
            Kind::Plain,
            |w| w.dispatch(Action::UndoServerSettings),
        ))
        .child(save_button)
}

/// A page the Rune window doesn't show yet.
fn not_yet(w: &Window, section: SettingsSection) -> El {
    let look = &w.look;
    let (label, _) = section_look(section);
    col()
        .w_full()
        .gap(12.0)
        .child(form::title(look, label))
        .child(form::note(
            look,
            "This page isn't in the Rune window yet: change it in the iced window (start without YAPFAST_UI=rune) or in Discord.",
        ))
}

/// The audit log's filters and the ban dialog share these.
pub(super) fn audit(input: AuditInput) -> Action {
    Action::AuditLog(input)
}

/// Something over the dimmed window, in its middle.
pub(super) fn over(look: &crate::look::Look, card: El) -> El {
    col()
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(look.rail.alpha(0.75))
        .center()
        .child(card)
}
