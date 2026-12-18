//! The open conversation: its header, its messages, who is typing and the
//! composer (docs/client/timeline.md, docs/client/writing.md).

use rune::{Align, El, col, el, row, text, text_input};
use yapfast_core::i18n::{self, tr};

use super::{kit::line, timeline};
use crate::{look::type_, window::Window};

pub fn view(w: &Window, members: bool) -> El {
    let look = &w.look;
    let state = w.client.state();
    let Some(room) = state
        .selected
        .as_deref()
        .and_then(|id| state.rooms.iter().find(|room| room.id == id))
    else {
        return col()
            .key("conversation")
            .grow(1.0)
            .h_full()
            .center()
            .fill(look.chat)
            .child(
                text("Pick a conversation")
                    .font(type_::TITLE)
                    .color(look.muted),
            );
    };
    let glyph = if room.direct { "@" } else { "#" };
    let mut header = row()
        .key("conversation/header")
        .w_full()
        .h(48.0)
        .px(16.0)
        .gap(8.0)
        .items_center()
        .child(text(glyph).font(type_::TITLE).color(look.faint))
        .child(
            text(room.name.clone())
                .font(type_::TITLE)
                .color(look.text)
                .truncate(),
        );
    if state.lists_members() {
        header = header.child(el().grow(1.0)).child(
            row()
                .key("members/toggle")
                .role("button")
                .label(tr("Members"))
                .focusable(true)
                .px(10.0)
                .h(30.0)
                .center()
                .radius(6.0)
                .fill(if members { look.active } else { look.chat })
                .hover(look.hover)
                .child(text(tr("Members")).font(type_::SMALL).color(look.secondary))
                .on_press(move |w: &mut Window| {
                    let profile = w.client.state().profile.is_some();
                    if profile {
                        w.save_profile_note();
                        w.dispatch(yapfast_core::application::Action::CloseProfile);
                    }
                    w.roster.open = Some(profile || !members);
                }),
        );
    } else if room.direct && room.person.is_some() {
        let open = state.profile.is_some();
        let dm = room.id.clone();
        header = header.child(el().grow(1.0)).child(
            row()
                .key("profile/toggle")
                .role("button")
                .label(tr("Profile"))
                .focusable(true)
                .px(10.0)
                .h(30.0)
                .center()
                .radius(6.0)
                .fill(if open { look.active } else { look.chat })
                .hover(look.hover)
                .child(text(tr("Profile")).font(type_::SMALL).color(look.secondary))
                .on_press(move |w: &mut Window| {
                    if w.client.state().profile.is_some() {
                        w.save_profile_note();
                        w.dispatch(yapfast_core::application::Action::CloseProfile);
                    } else {
                        w.dispatch(yapfast_core::application::Action::ShowDmProfile(dm.clone()));
                    }
                }),
        );
    }
    let mut conversation = col()
        .key("conversation")
        .grow(1.0)
        .shrink()
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(look.chat)
        .child(header)
        .child(line(look));
    if state.preview {
        conversation = conversation.child(
            row()
                .key("preview/banner")
                .w_full()
                .px(16.0)
                .py(8.0)
                .fill(look.raised)
                .child(
                    text(tr(
                        "Local preview: sample data. Nothing leaves this computer.",
                    ))
                    .font(type_::SMALL)
                    .color(look.secondary)
                    .wrap(),
                ),
        );
    }
    conversation = conversation.child(timeline::view(w));
    if let Some(url) = &w.leaving {
        conversation.child(leaving(w, url))
    } else {
        conversation.child(super::actions::reply(
            w,
            composer(w, &room.name, room.read_only),
        ))
    }
}

fn composer(w: &Window, name: &str, read_only: bool) -> El {
    let look = &w.look;
    let state = w.client.state();
    let placeholder = if read_only {
        tr("You do not have permission to send messages in this channel.").to_owned()
    } else {
        i18n::fill(tr("Message {}"), &[&name])
    };
    let mut field = text_input(&w.composer, type_::BODY)
        .key("composer")
        .label(tr("Message"))
        .placeholder(placeholder, look.faint)
        .align_y(Align::Center)
        .color(look.text)
        .w_full()
        .min_h(44.0)
        .px(16.0)
        .py(12.0)
        .radius(8.0)
        .fill(look.field);
    if !read_only {
        field = field
            .on_edit(|w: &mut Window| &mut w.composer)
            .on_submit(|w: &mut Window, _| w.send());
    }
    // Who else is typing, as the core words it.
    let typing: String = state.typing_line().iter().map(|piece| piece.0).collect();
    col()
        .key("composer/frame")
        .w_full()
        .px(16.0)
        .pb(8.0)
        .child(field)
        .child(
            el().h(20.0).child(
                text(typing)
                    .font(type_::SMALL)
                    .color(look.secondary)
                    .truncate(),
            ),
        )
}

/// Show the actual destination even when the message used a different label.
fn leaving(w: &Window, url: &str) -> El {
    use super::kit::{Kind, button};
    use yapfast_core::links;
    let look = &w.look;
    col()
        .key("leaving")
        .w_full()
        .gap(6.0)
        .padding(12.0)
        .fill(look.raised)
        .child(
            text(tr("Leaving Yapfast"))
                .font(type_::TITLE)
                .color(look.text),
        )
        .child(
            text(links::host(url).to_owned())
                .font(type_::NAME)
                .color(look.text)
                .truncate(),
        )
        .child(
            text(url.to_owned())
                .font(type_::SMALL)
                .color(look.secondary)
                .truncate()
                .selectable(true)
                .help(url),
        )
        .child(
            row()
                .gap(8.0)
                .child(button(
                    look,
                    "leaving/cancel",
                    tr("Cancel"),
                    Kind::Plain,
                    Some(|w| w.leaving = None),
                ))
                .child(button(
                    look,
                    "leaving/open",
                    tr("Visit site"),
                    Kind::Primary,
                    Some(|w| {
                        if let Some(url) = w.leaving.take().filter(|url| links::openable(url)) {
                            crate::client::open_page(&url);
                        }
                    }),
                )),
        )
}
