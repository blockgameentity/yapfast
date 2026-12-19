//! The parts of the Friends screen around its list: the Add Friend page,
//! the note about blocked accounts, and the empty states.

use rune::{TextEdit, col, el, row, text, text_input};
use yapfast_core::{
    application::{Action, AddFriend},
    i18n::{self, tr},
};

use super::kit::{Kind, button, small_button};
use crate::{look::type_, window::Window};

use super::settings::Section;

/// Discord's Add Friend page, in place of the list: the title, then the
/// username and its button in one box.
pub(super) fn add_friend_view(w: &Window, dialog: &AddFriend) -> rune::El {
    let look = &w.look;
    let ready = !dialog.sending && !w.friends.add_name.text.trim().is_empty();
    let send = button(
        look,
        "friends/add-submit",
        tr("Send Friend Request"),
        Kind::Primary,
        ready.then_some(submit_add as fn(&mut Window)),
    );
    let mut panel = col()
        .key("friends/add")
        .w_full()
        .padding(20.0)
        .gap(7.0)
        .child(text(tr("Add Friend")).font(type_::TITLE).color(look.text))
        .child(
            text(tr("You can add friends with their Discord username."))
                .font(type_::NAME)
                .color(look.text)
                .wrap(),
        )
        .child(el().h(8.0))
        .child(
            row()
                .w_full()
                .px(12.0)
                .py(10.0)
                .gap(12.0)
                .items_center()
                .radius(8.0)
                .fill(look.field)
                .border(1.0, look.line)
                .child(
                    text_input(&w.friends.add_name, type_::BODY)
                        .key("friends/add-input")
                        .label(tr("Enter a username"))
                        .placeholder(tr("Enter a username"), look.faint)
                        .grow(1.0)
                        .color(look.text)
                        .on_edit(|w: &mut Window| &mut w.friends.add_name)
                        .on_submit(|w: &mut Window, _| submit_add(w)),
                )
                .child(send),
        );
    let status = match dialog {
        AddFriend { sending: true, .. } => Some((tr("Sending...").to_owned(), look.muted)),
        AddFriend {
            outcome: Some(Ok(name)),
            ..
        } => Some((
            i18n::fill(tr("Sent {} a friend request."), &[name]),
            look.text,
        )),
        AddFriend {
            outcome: Some(Err(error)),
            ..
        } => Some((error.clone(), look.danger)),
        _ => None,
    };
    if let Some((message, ink)) = status {
        panel = panel.child(text(message).font(type_::ROW).color(ink).wrap());
    }
    panel
}

fn submit_add(w: &mut Window) {
    let name = w.friends.add_name.text.trim().to_owned();
    if !name.is_empty() {
        w.dispatch(Action::AddFriend(name));
    }
}

/// With no friends: what to do about it.
pub(super) fn no_friends(w: &Window) -> rune::El {
    let look = &w.look;
    let mut empty = col()
        .key("friends/empty")
        .w_full()
        .padding(16.0)
        .gap(8.0)
        .child(
            text(tr("No friends yet"))
                .font(type_::TITLE)
                .color(look.text),
        )
        .child(
            text(tr("Add someone with their Discord username."))
                .font(type_::ROW)
                .color(look.muted)
                .wrap(),
        );
    if w.client.state().discord_user.is_some() {
        empty = empty.child(row().child(small_button(
            look,
            "friends/empty-add",
            tr("Add a friend"),
            Kind::Primary,
            |w| {
                w.friends.add_name = TextEdit::new("");
                w.dispatch(Action::OpenAddFriend);
            },
        )));
    }
    empty
}

/// The blocked tab's empty line.
pub(super) fn no_blocked(w: &Window, filtered: bool) -> rune::El {
    let words = if filtered {
        tr("No blocked account matches that.")
    } else {
        tr("You haven't blocked anyone.")
    };
    text(words)
        .font(type_::ROW)
        .color(w.look.muted)
        .padding(16.0)
}

/// Discord's note over the friends: accounts blocked or ignored are in
/// the settings. It shows once some account is, and can be closed.
pub(super) fn blocked_note(w: &Window) -> Option<rune::El> {
    let state = w.client.state();
    let user = state.discord_user.as_ref()?;
    if (state.discord_blocked.is_empty() && state.discord_ignored.is_empty())
        || w.prefs.blocked_notice_closed(user)
    {
        return None;
    }
    let look = &w.look;
    let user = user.clone();
    Some(
        row()
            .key("friends/blocked-note")
            .w_full()
            .px(16.0)
            .py(12.0)
            .gap(8.0)
            .items_center()
            .radius(8.0)
            .fill(look.raised)
            .child(
                text(tr("Looking for accounts you've blocked or ignored?"))
                    .font(type_::NAME)
                    .color(look.text),
            )
            .child(
                row()
                    .key("friends/blocked-note-settings")
                    .role("button")
                    .label(tr("Go to Settings"))
                    .focusable(true)
                    .child(
                        text(tr("Go to Settings"))
                            .font(type_::NAME)
                            .color(look.accent),
                    )
                    .on_press(|w: &mut Window| w.open_settings_on(Section::Discord)),
            )
            .child(el().grow(1.0))
            .child(small_button(
                look,
                "friends/blocked-note-dismiss",
                tr("Dismiss"),
                Kind::Plain,
                move |w| w.prefs.close_blocked_notice(&user),
            )),
    )
}
