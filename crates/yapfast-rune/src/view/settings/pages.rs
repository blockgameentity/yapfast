//! User Settings' My Account and Messages pages.

use rune::{El, col, row, text};
use yapfast_core::{
    application::Action,
    i18n::{self, tr},
};

use super::{
    catalog::{Card, Key},
    desktop::flag_switch,
    form::{self, Words},
    voice::linked,
};
use crate::{
    look::type_,
    view::kit::{Kind, avatar, button},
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

/// Messages: how messages show, what sending one tells others, and the
/// shortcuts around them.
pub(super) fn messages_page(w: &Window) -> El {
    let look = &w.look;
    let prefs = &w.prefs;
    let sample = row()
        .key("settings/messages/sample")
        .w_full()
        .padding(14.0)
        .gap(12.0)
        .items_center()
        .radius(8.0)
        .fill(look.raised)
        .child(avatar(w, None, "Yapfast", 36.0, None, look.raised))
        .child(
            text(tr("Thinking co-op after nine, if people are up for it."))
                .font(super::accessibility::chat_font(w))
                .color(look.text)
                .grow(1.0)
                .wrap(),
        );
    let compact = prefs.message_display_compact;
    let avatars_on = prefs.flag("display_compact_avatars", false);
    let avatars = if compact {
        flag_switch(w, "settings/compact-avatars", Key::CompactAvatars)
    } else {
        form::setting_with(
            w,
            "settings/compact-avatars",
            Key::CompactAvatars,
            Words {
                hint: Some(tr(
                    "To hide avatars, go to Accessibility and select Compact under Chat Message Display.",
                )),
                ..Words::default()
            },
            Some(form::pill(w, !compact || avatars_on)),
            None,
        )
    };
    let display = vec![
        flag_switch(w, "settings/link-previews", Key::LinkPreviews),
        avatars,
        flag_switch(w, "settings/collapse-long", Key::CollapseLong),
        flag_switch(w, "settings/boost-gems", Key::BoostGems),
    ];
    let networks = if cfg!(feature = "matrix") && linked(w) {
        tr("Discord and Matrix show")
    } else if cfg!(feature = "matrix") {
        tr("Matrix shows")
    } else {
        tr("Discord shows")
    };
    let typing_hint = i18n::fill(
        tr("{} \"typing...\" while you write. Others still show here when they type."),
        &[&networks],
    );
    let sharing = prefs.flag("share_typing", true);
    let sending = vec![
        form::switch_with(
            w,
            "settings/share-typing",
            Key::ShareTyping,
            Words {
                hint: Some(&typing_hint),
                ..Words::default()
            },
            sharing,
            |w| {
                w.prefs.toggle("share_typing", true);
            },
        ),
        form::switch(
            w,
            "settings/reply-ping",
            Key::ReplyPing,
            prefs.reply_ping,
            |w| {
                let next = !w.prefs.reply_ping;
                w.prefs.set_reply_ping(next);
                w.dispatch(Action::ReplyPing(next));
            },
        ),
        form::switch(
            w,
            "settings/strip-tracking",
            Key::StripTracking,
            prefs.strip_tracking,
            |w| {
                let next = !w.prefs.strip_tracking;
                w.prefs.set_strip_tracking(next);
                w.dispatch(Action::StripTracking(next));
            },
        ),
    ];
    let shortcuts = vec![
        flag_switch(w, "settings/peek-channels", Key::PeekChannels),
        flag_switch(w, "settings/reaction-digits", Key::ReactionDigits),
        flag_switch(w, "settings/dm-search-switcher", Key::DmSearchSwitcher),
    ];
    col()
        .w_full()
        .gap(16.0)
        .child(sample)
        .child(form::card(w, Card::MessageDisplay, display))
        .child(form::card(w, Card::MessageSending, sending))
        .child(form::card(w, Card::MessageShortcuts, shortcuts))
}
