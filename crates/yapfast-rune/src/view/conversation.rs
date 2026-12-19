//! The open conversation: its header, its messages, who is typing and the
//! composer (docs/client/timeline.md, docs/client/writing.md).

use rune::{Align, El, col, el, row, text, text_input};
use yapfast_core::i18n::{self, tr};

use super::{kit::line, mobile, timeline};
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
    let glyph = if room.direct {
        "@"
    } else if room.voice {
        "🔊"
    } else if room.forum {
        "💬"
    } else {
        "#"
    };
    // The actions beside the name; in the compact layout the sheet holds them.
    let mut header = mobile::tools(w);
    if room.voice_chat() {
        let chat_open = state.voice_chat;
        header = header.child(
            row()
                .key("voice/chat-toggle")
                .role("button")
                .label(if chat_open { "Voice" } else { "Chat" })
                .focusable(true)
                .px(10.0)
                .h(30.0)
                .center()
                .radius(6.0)
                .fill(if chat_open { look.active } else { look.chat })
                .hover(look.hover)
                .child(
                    text(if chat_open { "Voice" } else { "Chat" })
                        .font(type_::SMALL)
                        .color(look.secondary),
                )
                .on_press(move |w: &mut Window| {
                    w.dispatch(yapfast_core::application::Action::ShowVoiceChat(!chat_open));
                }),
        );
    } else if room.direct && state.can_join_voice(&room.id) {
        let call_id = room.id.clone();
        header = header.child(
            row()
                .key("conversation/call")
                .role("button")
                .label(tr("Join Voice"))
                .focusable(true)
                .px(10.0)
                .h(30.0)
                .center()
                .radius(6.0)
                .fill(look.chat)
                .hover(look.hover)
                .child(text("📞").font(type_::SMALL).color(look.secondary))
                .on_press(move |w: &mut Window| {
                    w.dispatch(yapfast_core::application::Action::RequestJoinVoice(
                        call_id.clone(),
                    ));
                }),
        );
    }
    if state.threads_channel().is_some() {
        let open = state.thread_list().is_some();
        header = header.child(
            row()
                .key("threads/toggle")
                .role("button")
                .label(tr("Threads"))
                .focusable(true)
                .px(10.0)
                .h(30.0)
                .center()
                .radius(6.0)
                .fill(if open { look.active } else { look.chat })
                .hover(look.hover)
                .child(text(tr("Threads")).font(type_::SMALL).color(look.secondary))
                .on_press(move |w: &mut Window| {
                    w.dispatch(yapfast_core::application::Action::ShowThreads(!open));
                }),
        );
    }
    if room.capabilities.pins {
        let open = state.pins.is_some();
        header = header.child(
            row()
                .key("pins/toggle")
                .role("button")
                .label(tr("Pins"))
                .focusable(true)
                .px(10.0)
                .h(30.0)
                .center()
                .radius(6.0)
                .fill(if open { look.active } else { look.chat })
                .hover(look.hover)
                .child(text(tr("Pins")).font(type_::SMALL).color(look.secondary))
                .on_press(move |w: &mut Window| {
                    if !open && w.client.state().profile.is_some() {
                        w.save_profile_note();
                        w.dispatch(yapfast_core::application::Action::CloseProfile);
                    }
                    w.dispatch(yapfast_core::application::Action::ShowPins(!open));
                }),
        );
    }
    if state.lists_members() {
        let active = members
            && state.profile.is_none()
            && state.pins.is_none()
            && state.search_shown().is_none();
        header = header.child(
            row()
                .key("members/toggle")
                .role("button")
                .label(tr("Members"))
                .focusable(true)
                .px(10.0)
                .h(30.0)
                .center()
                .radius(6.0)
                .fill(if active { look.active } else { look.chat })
                .hover(look.hover)
                .child(text(tr("Members")).font(type_::SMALL).color(look.secondary))
                .on_press(move |w: &mut Window| {
                    let covered = w.client.state().profile.is_some()
                        || w.client.state().pins.is_some()
                        || w.client.state().search_shown().is_some();
                    if w.client.state().profile.is_some() {
                        w.save_profile_note();
                        w.dispatch(yapfast_core::application::Action::CloseProfile);
                    }
                    if w.client.state().pins.is_some() {
                        w.dispatch(yapfast_core::application::Action::ShowPins(false));
                    }
                    if w.client.state().search_shown().is_some() {
                        w.dispatch(yapfast_core::application::Action::Search(String::new()));
                    }
                    w.roster.open = Some(covered || !members);
                }),
        );
    } else if room.direct && room.person.is_some() {
        let open = state.profile.is_some();
        let dm = room.id.clone();
        header = header.child(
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
    if state.search_place().is_some() {
        header = header.child(
            text_input(&w.search_input, type_::SMALL)
                .key("search/input")
                .label(tr("Search"))
                .placeholder(tr("Search"), look.faint)
                .align_y(Align::Center)
                .color(look.text)
                .w(180.0)
                .h(30.0)
                .px(10.0)
                .radius(6.0)
                .fill(look.field)
                .on_edit(|w: &mut Window| &mut w.search_input)
                .on_submit(|w: &mut Window, _| {
                    let query = w.search_input.text.trim().to_owned();
                    if query.is_empty() {
                        w.dispatch(yapfast_core::application::Action::Search(String::new()));
                    } else {
                        if w.client.state().profile.is_some() {
                            w.save_profile_note();
                            w.dispatch(yapfast_core::application::Action::CloseProfile);
                        }
                        if w.client.state().pins.is_some() {
                            w.dispatch(yapfast_core::application::Action::ShowPins(false));
                        }
                        w.dispatch(yapfast_core::application::Action::Search(query));
                    }
                }),
        );
    }
    let inbox_open = w.inbox_ui.open;
    header = header.child(
        row()
            .key("inbox/toggle")
            .role("button")
            .label(tr("Inbox"))
            .focusable(true)
            .px(10.0)
            .h(30.0)
            .center()
            .radius(6.0)
            .fill(if inbox_open { look.active } else { look.chat })
            .hover(look.hover)
            .child(text(tr("Inbox")).font(type_::SMALL).color(look.secondary))
            .on_press(|w: &mut Window| w.toggle_inbox()),
    );
    let header = if w.compact() {
        mobile::header(w, glyph, &room.name, header)
    } else {
        row()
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
            )
            .child(el().grow(1.0))
            .child(header)
    };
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
    if let Some(banners) = super::mfa::global_banners(w) {
        conversation = conversation.child(banners);
    }
    if let Some(banner) = super::onboarding::banner(w) {
        conversation = conversation.child(banner);
    }
    if let Some(banner) = super::voice::incoming_banner(w) {
        conversation = conversation.child(banner);
    }
    if let Some(banner) = crate::plugins::plugin_banner(w) {
        conversation = conversation.child(banner);
    }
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
    if room.voice && !state.voice_chat {
        return conversation.child(super::voice::stage(w, room));
    }
    if room.forum
        && let Some(forum) = state.forum()
    {
        return conversation.child(super::forum::view(w, room, forum));
    }
    conversation = conversation.child(timeline::view(w));
    if state.detached {
        conversation = conversation.child(detached_bar(w));
    }
    if let Some(url) = &w.leaving {
        conversation.child(leaving(w, url))
    } else {
        conversation.child(super::actions::reply(
            w,
            composer(w, &room.name, room.read_only),
        ))
    }
}

fn detached_bar(w: &Window) -> El {
    use super::kit::{Kind, small_button};
    let look = &w.look;
    row()
        .key("timeline/detached")
        .w_full()
        .px(16.0)
        .py(8.0)
        .gap(12.0)
        .items_center()
        .fill(look.raised)
        .child(
            text(tr("You're viewing older messages"))
                .font(type_::SMALL)
                .color(look.secondary)
                .grow(1.0)
                .truncate(),
        )
        .child(small_button(
            look,
            "timeline/jump-present",
            tr("Jump to present"),
            Kind::Primary,
            |w| w.dispatch(yapfast_core::application::Action::JumpToPresent),
        ))
}

fn composer(w: &Window, name: &str, read_only: bool) -> El {
    let look = &w.look;
    let state = w.client.state();
    let placeholder = if read_only {
        tr("You do not have permission to send messages in this channel.").to_owned()
    } else if let Some(cmd_placeholder) = super::commands::placeholder(w) {
        cmd_placeholder
    } else {
        i18n::fill(tr("Message {}"), &[&name])
    };
    let mut field = text_input(&w.composer, type_::BODY)
        .key("composer")
        .label(tr("Message"))
        .placeholder(placeholder, look.faint)
        .align_y(Align::Center)
        .color(look.text)
        .grow(1.0)
        .min_w(0.0)
        .min_h(44.0)
        .px(12.0)
        .py(12.0)
        .radius(8.0)
        .fill(look.field);
    if !read_only {
        field = field
            .on_edit(|w: &mut Window| &mut w.composer)
            .on_submit(|w: &mut Window, _| w.send());
    }
    let mut input_row = row().w_full().gap(8.0).items_center();
    if !read_only {
        let tools_open = w.composer_tools.tools_open;
        input_row = input_row.child(
            row()
                .key("composer/tools-toggle")
                .role("button")
                .label(tr("Add"))
                .focusable(true)
                .size(36.0, 36.0)
                .center()
                .radius(8.0)
                .fill(if tools_open { look.active } else { look.field })
                .hover(look.hover)
                .on_press(|w: &mut Window| {
                    w.composer_tools.tools_open = !w.composer_tools.tools_open;
                })
                .child(text("+").font(type_::TITLE).color(look.secondary)),
        );
        if state.can_attach() {
            input_row = input_row.child(
                row()
                    .key("composer/attach")
                    .role("button")
                    .label(tr("Attach files"))
                    .focusable(true)
                    .size(36.0, 36.0)
                    .center()
                    .radius(8.0)
                    .fill(look.field)
                    .hover(look.hover)
                    .on_press(|w: &mut Window| {
                        w.attach_files(super::uploads::Place::Channel);
                    })
                    .child(text("📎").font(type_::ROW).color(look.secondary)),
            );
        }
    }
    input_row = input_row.child(field);
    if !read_only {
        let picker_open = w.picker.open;
        input_row = input_row.child(
            row()
                .key("composer/emoji-toggle")
                .role("button")
                .label(tr("Emoji"))
                .focusable(true)
                .size(36.0, 36.0)
                .center()
                .radius(8.0)
                .fill(if picker_open { look.active } else { look.field })
                .hover(look.hover)
                .on_press(|w: &mut Window| {
                    w.open_picker(super::picker::PickerTab::Emoji);
                })
                .child(text("😊").font(type_::ROW).color(look.secondary)),
        );
    }
    // Who else is typing, as the core words it.
    let typing: String = state.typing_line().iter().map(|piece| piece.0).collect();
    let mut frame = col().key("composer/frame").w_full();
    if let Some(commands) = super::commands::list_bar(w) {
        frame = frame.child(commands);
    } else if let Some(mentions) = super::composer_tools::mentions_bar(w) {
        frame = frame.child(mentions);
    }
    if let Some(pills) = super::commands::pills_bar(w) {
        frame = frame.child(pills);
    }
    if let Some(tools) = super::composer_tools::tools_bar(w) {
        frame = frame.child(tools);
    }
    if let Some(tray) = super::uploads::tray(w) {
        frame = frame.child(tray);
    }
    if let Some(extra) = crate::plugins::plugin_composer(w) {
        frame = frame.child(extra);
    }
    frame.child(row().w_full().px(16.0).child(input_row)).child(
        el().w_full().h(20.0).px(16.0).pb(4.0).child(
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
                            w.client.queue_open_url(url);
                        }
                    }),
                )),
        )
}
