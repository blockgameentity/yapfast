//! Account footer bar at the bottom of the channel sidebar and the interactive
//! status / account popover (presence, custom status, account switcher, sign out).

use rune::{El, TextEdit, col, el, row, text, text_input};
use yapfast_core::{
    application::{Action, ClearAfter},
    chat::{AccountPresence, Presence},
    i18n::tr,
};

use super::kit::{Kind, avatar, line, presence_color, small_button};
use crate::{look::type_, window::Window};

#[derive(Default)]
pub struct AccountUi {
    pub open: bool,
    pub custom_status: TextEdit,
    synced_status: String,
}

impl AccountUi {
    pub fn sync(&mut self, w_status: Option<&str>) {
        if !self.open {
            let current = w_status.unwrap_or("");
            if self.synced_status != current {
                current.clone_into(&mut self.synced_status);
                self.custom_status = TextEdit::new(current);
            }
        }
    }
}

fn to_presence(status: Option<AccountPresence>, preview: bool) -> Presence {
    match status {
        Some(AccountPresence::Online) => Presence::Online,
        Some(AccountPresence::Idle) => Presence::Idle,
        Some(AccountPresence::DoNotDisturb) => Presence::DoNotDisturb,
        Some(AccountPresence::Invisible) => Presence::Offline,
        None if preview => Presence::Online,
        None => Presence::Offline,
    }
}

fn presence_label(status: AccountPresence) -> &'static str {
    match status {
        AccountPresence::Online => tr("Online"),
        AccountPresence::Idle => tr("Idle"),
        AccountPresence::DoNotDisturb => tr("Do Not Disturb"),
        AccountPresence::Invisible => tr("Invisible"),
    }
}

/// The account footer bar at the bottom of the sidebar.
pub fn bar(w: &Window) -> El {
    let look = &w.look;
    let state = w.client.state();
    let name = state
        .account_name
        .clone()
        .or_else(|| state.account.clone())
        .unwrap_or_else(|| tr("Preview").to_owned());
    let presence = to_presence(state.discord_presence, state.preview);
    let subtitle = state
        .custom_status
        .as_ref()
        .and_then(|cs| {
            let trimmed = cs.text.trim();
            if trimmed.is_empty() {
                cs.emoji.clone()
            } else if let Some(emoji) = &cs.emoji {
                Some(format!("{emoji} {trimmed}"))
            } else {
                Some(trimmed.to_owned())
            }
        })
        .unwrap_or_else(|| match state.discord_presence {
            Some(status) => presence_label(status).to_owned(),
            None if state.preview => tr("Preview").to_owned(),
            None => state.account.clone().unwrap_or_default(),
        });

    let identity = row()
        .key("account/card")
        .role("button")
        .label(&name)
        .focusable(true)
        .grow(1.0)
        .min_w(0.0)
        .px(6.0)
        .py(4.0)
        .gap(8.0)
        .items_center()
        .radius(6.0)
        .hover(look.hover)
        .on_press(|w: &mut Window| {
            w.account_ui.open = !w.account_ui.open;
            if w.account_ui.open {
                let text = w
                    .client
                    .state()
                    .custom_status
                    .as_ref()
                    .map(|c| c.text.as_str())
                    .unwrap_or("");
                w.account_ui.custom_status = TextEdit::new(text);
                w.account_ui.synced_status = text.to_owned();
            }
        })
        .child(avatar(
            w,
            state.account_avatar.as_deref(),
            &name,
            32.0,
            Some(presence),
            look.rail,
        ))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .child(text(name).font(type_::NAME).color(look.text).truncate())
                .child(
                    text(subtitle)
                        .font(type_::SMALL)
                        .color(look.muted)
                        .truncate(),
                ),
        );

    let settings_btn = row()
        .key("account/settings")
        .role("button")
        .label(tr("Settings"))
        .focusable(true)
        .size(32.0, 32.0)
        .center()
        .radius(6.0)
        .hover(look.hover)
        .on_press(|w: &mut Window| w.toggle_settings())
        .child(text("⚙").font(type_::TITLE).color(look.secondary));

    let identity = if let Some(custom) = crate::plugins::plugin_account_identity(w) {
        row()
            .key("plugin-slot/account-identity")
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .child(custom)
    } else {
        identity
    };

    row()
        .key("sidebar/account")
        .w_full()
        .h(54.0)
        .px(6.0)
        .gap(4.0)
        .items_center()
        .fill(look.rail)
        .child(identity)
        .child(settings_btn)
}

/// Floating account & status popover anchored near the bottom-left.
pub fn popover(w: &Window) -> El {
    let look = &w.look;
    let state = w.client.state();
    let current = state.discord_presence;

    let mut statuses = col().w_full().gap(2.0);
    for status in [
        AccountPresence::Online,
        AccountPresence::Idle,
        AccountPresence::DoNotDisturb,
        AccountPresence::Invisible,
    ] {
        let dot_presence = to_presence(Some(status), false);
        let active = current == Some(status);
        let label = presence_label(status);
        statuses = statuses.child(
            row()
                .key(format!("account/status/{}", status.as_wire()))
                .role("button")
                .label(label)
                .focusable(true)
                .w_full()
                .h(30.0)
                .px(8.0)
                .gap(8.0)
                .items_center()
                .radius(6.0)
                .fill(if active { look.active } else { look.sidebar })
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.dispatch(Action::SetStatus(status));
                    w.account_ui.open = false;
                })
                .child(
                    el().size(10.0, 10.0)
                        .radius(5.0)
                        .fill(presence_color(look, dot_presence)),
                )
                .child(text(label).font(type_::ROW).color(look.text)),
        );
    }

    let mut card = col()
        .key("account/popover")
        .w(280.0)
        .padding(12.0)
        .gap(10.0)
        .radius(10.0)
        .fill(look.sidebar)
        .child(statuses)
        .child(line(look))
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    text_input(&w.account_ui.custom_status, type_::ROW)
                        .key("account/custom-status")
                        .label("Custom status")
                        .placeholder("Set a custom status...", look.faint)
                        .w_full()
                        .padding(8.0)
                        .fill(look.field)
                        .radius(6.0)
                        .color(look.text)
                        .on_edit(|w: &mut Window| &mut w.account_ui.custom_status)
                        .on_submit(|w: &mut Window, _| save_custom_status(w)),
                )
                .child(
                    row()
                        .w_full()
                        .gap(6.0)
                        .child(small_button(
                            look,
                            "account/status-save",
                            tr("Save"),
                            Kind::Primary,
                            save_custom_status,
                        ))
                        .child(small_button(
                            look,
                            "account/status-clear",
                            tr("Clear"),
                            Kind::Plain,
                            |w| {
                                w.account_ui.custom_status = TextEdit::new("");
                                w.dispatch(Action::ClearCustomStatus);
                                w.account_ui.open = false;
                            },
                        )),
                ),
        );

    if state.discord_accounts.len() > 1 {
        let mut switcher = col().w_full().gap(4.0).child(
            text(tr("Switch Accounts"))
                .font(type_::HEADING)
                .color(look.muted),
        );
        for acct in &state.discord_accounts {
            let id = acct.id.clone();
            let active = state.discord_user.as_deref() == Some(acct.id.as_str());
            switcher = switcher.child(
                row()
                    .key(format!("account/switch/{}", acct.id))
                    .role("button")
                    .label(acct.label())
                    .focusable(true)
                    .w_full()
                    .h(30.0)
                    .px(8.0)
                    .items_center()
                    .radius(6.0)
                    .fill(if active { look.active } else { look.raised })
                    .hover(look.hover)
                    .on_press(move |w: &mut Window| {
                        w.dispatch(Action::SwitchDiscordAccount(id.clone()));
                        w.account_ui.open = false;
                    })
                    .child(
                        text(acct.label())
                            .font(type_::ROW)
                            .color(look.text)
                            .grow(1.0)
                            .truncate(),
                    ),
            );
        }
        card = card.child(line(look)).child(switcher);
    }

    card = card.child(line(look)).child(
        row()
            .w_full()
            .gap(8.0)
            .child(small_button(
                look,
                "account/open-settings",
                tr("Settings"),
                Kind::Plain,
                |w| {
                    w.account_ui.open = false;
                    w.open_settings();
                },
            ))
            .child(small_button(
                look,
                "account/signout",
                tr("Sign out"),
                Kind::Plain,
                |w| {
                    w.account_ui.open = false;
                    w.dispatch(Action::Logout);
                },
            )),
    );

    el().key("account/popover-layer")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(look.rail.alpha(0.35))
        .on_press(|w: &mut Window| w.account_ui.open = false)
        .child(
            el().absolute(72.0, 0.0)
                .h_full()
                .pb(62.0)
                .child(col().h_full().child(el().grow(1.0)).child(card)),
        )
}

fn save_custom_status(w: &mut Window) {
    let text = w.account_ui.custom_status.text.trim().to_owned();
    if text.is_empty() {
        w.dispatch(Action::ClearCustomStatus);
    } else {
        w.dispatch(Action::SetCustomStatus {
            emoji: None,
            text,
            clear_after: ClearAfter::Never,
        });
    }
    w.account_ui.open = false;
}
