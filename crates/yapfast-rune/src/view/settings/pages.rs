//! User Settings' My Account, Appearance and Messages pages.

use rune::{El, col, el, row, text};
use yapfast_core::{
    application::Action,
    i18n::{self, Language, tr},
    theme::BUILT_IN,
};

use super::toggle_row;
use crate::{
    look::{Look, type_},
    view::kit::{Kind, avatar, button, small_button},
    window::Window,
};

pub(super) fn account_page(w: &Window) -> El {
    let look = &w.look;
    let state = w.client.state();
    let name = state
        .account_name
        .clone()
        .or_else(|| state.account.clone())
        .unwrap_or_else(|| tr("Preview").to_owned());
    let detail = state.account.as_deref().unwrap_or("");

    let mut page = col().w_full().gap(12.0).child(
        row()
            .w_full()
            .padding(14.0)
            .gap(12.0)
            .items_center()
            .radius(8.0)
            .fill(look.raised)
            .child(avatar(
                w,
                state.account_avatar.as_deref(),
                &name,
                48.0,
                None,
                look.raised,
            ))
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .child(text(name).font(type_::TITLE).color(look.text).truncate())
                    .child(text(detail).font(type_::SMALL).color(look.muted).truncate()),
            )
            .child(button(
                look,
                "settings/signout",
                tr("Sign out"),
                Kind::Plain,
                Some(|w| {
                    w.settings.open = false;
                    w.dispatch(Action::Logout);
                }),
            )),
    );

    if state.discord_accounts.len() > 1 {
        let mut list = col().w_full().gap(6.0).child(
            text(tr("Switch Accounts"))
                .font(type_::HEADING)
                .color(look.muted),
        );
        for acct in &state.discord_accounts {
            let id = acct.id.clone();
            let active = state.discord_user.as_deref() == Some(acct.id.as_str());
            list = list.child(
                row()
                    .key(format!("settings/account/{}", acct.id))
                    .role("button")
                    .label(acct.label())
                    .focusable(true)
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .items_center()
                    .radius(6.0)
                    .fill(if active { look.active } else { look.raised })
                    .hover(look.hover)
                    .on_press(move |w: &mut Window| {
                        w.dispatch(Action::SwitchDiscordAccount(id.clone()));
                    })
                    .child(text(acct.label()).font(type_::ROW).color(look.text)),
            );
        }
        page = page.child(list);
    }
    page
}

pub(super) fn appearance_page(w: &Window) -> El {
    let look = &w.look;
    let active_theme = Look::from_id(w.prefs.theme.as_deref()).0;

    let mut themes = col()
        .w_full()
        .gap(6.0)
        .child(text(tr("Theme")).font(type_::HEADING).color(look.muted));
    for built_in in BUILT_IN {
        let id = built_in.id;
        let selected = id == active_theme;
        let sample = Look::of(&built_in.theme);
        themes = themes.child(
            row()
                .key(format!("settings/theme/{id}"))
                .role("button")
                .label(built_in.name)
                .focusable(true)
                .w_full()
                .px(12.0)
                .py(8.0)
                .gap(10.0)
                .items_center()
                .radius(8.0)
                .fill(if selected { look.active } else { look.raised })
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.prefs.set_theme(id);
                    w.look = Look::from_id(Some(id)).1;
                })
                .child(el().size(18.0, 18.0).radius(9.0).fill(sample.chat))
                .child(el().size(18.0, 18.0).radius(9.0).fill(sample.accent))
                .child(
                    text(built_in.name)
                        .font(if selected { type_::NAME } else { type_::ROW })
                        .color(look.text)
                        .grow(1.0),
                ),
        );
    }

    let current_lang = w.prefs.interface_language.as_deref();
    let mut langs = col()
        .w_full()
        .gap(4.0)
        .child(text(tr("Language")).font(type_::HEADING).color(look.muted))
        .child(small_button(
            look,
            "settings/lang/default",
            tr("Default"),
            if current_lang.is_none() {
                Kind::Primary
            } else {
                Kind::Plain
            },
            |w| w.prefs.set_language(None),
        ));
    for lang in Language::offered() {
        let selected = current_lang == Some(lang.code())
            || (current_lang.is_none() && i18n::language() == lang);
        langs = langs.child(
            row()
                .key(format!("settings/lang/{}", lang.code()))
                .role("button")
                .label(lang.name())
                .focusable(true)
                .w_full()
                .px(10.0)
                .py(6.0)
                .items_center()
                .radius(6.0)
                .fill(if selected { look.active } else { look.raised })
                .hover(look.hover)
                .on_press(move |w: &mut Window| w.prefs.set_language(Some(lang)))
                .child(text(lang.name()).font(type_::ROW).color(look.text)),
        );
    }

    col()
        .w_full()
        .gap(16.0)
        .child(toggle_row(
            w,
            "settings/compact",
            tr("Compact"),
            w.prefs.message_display_compact,
            |w| {
                let next = !w.prefs.message_display_compact;
                w.prefs.set_compact(next);
            },
        ))
        .child(themes)
        .child(langs)
}

pub(super) fn messages_page(w: &Window) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(toggle_row(
            w,
            "settings/reply-ping",
            "Mention author when replying by default",
            w.prefs.reply_ping,
            |w| {
                let next = !w.prefs.reply_ping;
                w.prefs.set_reply_ping(next);
                w.dispatch(Action::ReplyPing(next));
            },
        ))
        .child(toggle_row(
            w,
            "settings/strip-tracking",
            "Strip tracking parameters from links",
            w.prefs.strip_tracking,
            |w| {
                let next = !w.prefs.strip_tracking;
                w.prefs.set_strip_tracking(next);
                w.dispatch(Action::StripTracking(next));
            },
        ))
        .child(toggle_row(
            w,
            "settings/hide-blocked",
            "Hide blocked messages completely",
            w.prefs.hide_blocked,
            |w| {
                let next = !w.prefs.hide_blocked;
                w.prefs.set_hide_blocked(next);
                w.dispatch(Action::HideBlocked(next));
            },
        ))
        .child(toggle_row(
            w,
            "settings/hidden-channels",
            "Show hidden channels",
            w.prefs.show_hidden_channels,
            |w| {
                let next = !w.prefs.show_hidden_channels;
                w.prefs.set_show_hidden_channels(next);
                w.dispatch(Action::ShowHiddenChannels(next));
            },
        ))
        .child(toggle_row(
            w,
            "settings/sync-reads",
            "Sync read state with Discord",
            w.prefs.sync_discord_reads,
            |w| {
                let next = !w.prefs.sync_discord_reads;
                w.prefs.set_sync_discord_reads(next);
                w.dispatch(Action::SyncDiscordReads(next));
            },
        ))
}
