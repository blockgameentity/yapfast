//! Inbox side panel: Unreads across channels and Recent Mentions with filters.

use rune::{El, col, el, row, text};
use yapfast_core::{
    application::{Action, Navigation},
    chat::MentionsQuery,
    i18n::tr,
};

use super::kit::{Kind, line, small_button};
use crate::{look::type_, window::Window};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum InboxTab {
    #[default]
    Unreads,
    Mentions,
}

/// Window-local state for the Inbox panel.
pub struct InboxUi {
    pub open: bool,
    pub tab: InboxTab,
    pub mentions_everyone: bool,
    pub mentions_roles: bool,
    pub mentions_server_only: bool,
}

impl Default for InboxUi {
    fn default() -> Self {
        Self {
            open: false,
            tab: InboxTab::Unreads,
            mentions_everyone: true,
            mentions_roles: true,
            mentions_server_only: false,
        }
    }
}

impl Window {
    pub(crate) fn toggle_inbox(&mut self) {
        if self.inbox_ui.open {
            self.close_inbox();
        } else {
            self.inbox_ui.open = true;
            let tab = self.inbox_ui.tab;
            self.refresh_inbox(tab);
        }
    }

    pub(crate) fn close_inbox(&mut self) {
        if self.inbox_ui.open {
            self.inbox_ui.open = false;
            self.dispatch(Action::ForgetUnreads);
        }
    }

    pub(crate) fn switch_inbox_tab(&mut self, tab: InboxTab) {
        self.inbox_ui.tab = tab;
        self.refresh_inbox(tab);
    }

    pub(crate) fn refresh_inbox(&mut self, tab: InboxTab) {
        match tab {
            InboxTab::Unreads => {
                let ids: Vec<String> = self
                    .client
                    .state()
                    .rooms
                    .iter()
                    .filter(|r| r.unread > 0)
                    .take(20)
                    .map(|r| r.id.clone())
                    .collect();
                if !ids.is_empty() {
                    self.dispatch(Action::LoadUnreads(ids));
                }
            }
            InboxTab::Mentions => {
                let server = if self.inbox_ui.mentions_server_only {
                    match &self.client.state().navigation {
                        Navigation::Server(id) => Some(id.clone()),
                        _ => None,
                    }
                } else {
                    None
                };
                self.dispatch(Action::LoadRecentMentions(MentionsQuery {
                    everyone: self.inbox_ui.mentions_everyone,
                    roles: self.inbox_ui.mentions_roles,
                    server,
                }));
            }
        }
    }
}

/// Right-hand Inbox side panel showing Unreads and Recent Mentions.
pub fn panel(w: &Window) -> El {
    let look = &w.look;
    let tab = w.inbox_ui.tab;
    let header = row()
        .w_full()
        .h(48.0)
        .px(12.0)
        .items_center()
        .children(w.back_lead())
        .gap(6.0)
        .child(text(tr("Inbox")).font(type_::TITLE).color(look.text))
        .child(el().grow(1.0))
        .child(small_button(
            look,
            "inbox/tab-unreads",
            tr("Unreads"),
            if tab == InboxTab::Unreads {
                Kind::Primary
            } else {
                Kind::Plain
            },
            |w| w.switch_inbox_tab(InboxTab::Unreads),
        ))
        .child(small_button(
            look,
            "inbox/tab-mentions",
            tr("Mentions"),
            if tab == InboxTab::Mentions {
                Kind::Primary
            } else {
                Kind::Plain
            },
            |w| w.switch_inbox_tab(InboxTab::Mentions),
        ))
        .child(small_button(look, "inbox/close", "×", Kind::Plain, |w| {
            w.close_inbox();
        }));

    let body = match tab {
        InboxTab::Unreads => unreads_body(w),
        InboxTab::Mentions => mentions_body(w),
    };

    col()
        .key("inbox/panel")
        .w(w.side(360.0))
        .h_full()
        .min_h(0.0)
        .fill(look.sidebar)
        .child(header)
        .child(line(look))
        .child(
            col()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(rune::ScrollSpec::default())
                .padding(12.0)
                .gap(10.0)
                .child(body),
        )
}

fn unreads_body(w: &Window) -> El {
    let look = &w.look;
    let state = w.client.state();
    let unread_rooms: Vec<_> = state.rooms.iter().filter(|r| r.unread > 0).collect();
    if unread_rooms.is_empty() {
        return text("You're all caught up!")
            .font(type_::ROW)
            .color(look.muted);
    }
    let mut list = col().w_full().gap(10.0);
    for room in unread_rooms {
        let rid = room.id.clone();
        let rid_open = room.id.clone();
        let mut card = col()
            .key(format!("inbox/unread/{}", room.id))
            .w_full()
            .padding(10.0)
            .gap(6.0)
            .radius(8.0)
            .fill(look.chat)
            .child(
                row()
                    .w_full()
                    .items_center()
                    .gap(6.0)
                    .child(
                        row()
                            .key(format!("inbox/open/{}", room.id))
                            .role("button")
                            .label(&room.name)
                            .focusable(true)
                            .grow(1.0)
                            .child(
                                text(format!("#{} ({})", room.name, room.unread))
                                    .font(type_::HEADING)
                                    .color(look.text)
                                    .truncate(),
                            )
                            .on_press(move |w: &mut Window| {
                                w.dispatch(Action::SelectRoom(rid_open.clone()));
                            }),
                    )
                    .child(small_button(
                        look,
                        format!("inbox/mark-read/{}", room.id),
                        "✓",
                        Kind::Plain,
                        move |w| w.dispatch(Action::MarkRead(rid.clone())),
                    )),
            );
        match state.unreads.get(&room.id) {
            Some(Some(Ok(page))) => {
                for msg in page.messages.iter().take(4) {
                    let room_id = room.id.clone();
                    let item = msg.item.clone();
                    card = card.child(
                        col()
                            .key(format!("inbox/msg/{}/{}", room.id, msg.item))
                            .role("button")
                            .label(&msg.author)
                            .focusable(true)
                            .w_full()
                            .padding(6.0)
                            .gap(2.0)
                            .radius(6.0)
                            .hover(look.hover)
                            .child(
                                text(msg.author.clone())
                                    .font(type_::SMALL)
                                    .color(look.secondary),
                            )
                            .child(
                                text(msg.body.clone())
                                    .font(type_::ROW)
                                    .color(look.text)
                                    .wrap(),
                            )
                            .on_press(move |w: &mut Window| {
                                w.dispatch(Action::JumpInRoom {
                                    room: room_id.clone(),
                                    item: item.clone(),
                                });
                            }),
                    );
                }
            }
            Some(Some(Err(err))) => {
                card = card.child(text(err.clone()).font(type_::SMALL).color(look.danger));
            }
            _ => {
                card = card.child(text("Loading…").font(type_::SMALL).color(look.muted));
            }
        }
        list = list.child(card);
    }
    list
}

fn mentions_body(w: &Window) -> El {
    let look = &w.look;
    let state = w.client.state();
    let ui = &w.inbox_ui;
    let filters = row()
        .w_full()
        .gap(6.0)
        .flex_wrap()
        .child(small_button(
            look,
            "inbox/filter-everyone",
            "@everyone",
            if ui.mentions_everyone {
                Kind::Primary
            } else {
                Kind::Plain
            },
            |w| {
                w.inbox_ui.mentions_everyone = !w.inbox_ui.mentions_everyone;
                w.refresh_inbox(InboxTab::Mentions);
            },
        ))
        .child(small_button(
            look,
            "inbox/filter-roles",
            "Roles",
            if ui.mentions_roles {
                Kind::Primary
            } else {
                Kind::Plain
            },
            |w| {
                w.inbox_ui.mentions_roles = !w.inbox_ui.mentions_roles;
                w.refresh_inbox(InboxTab::Mentions);
            },
        ))
        .child(small_button(
            look,
            "inbox/filter-server",
            "This Server",
            if ui.mentions_server_only {
                Kind::Primary
            } else {
                Kind::Plain
            },
            |w| {
                w.inbox_ui.mentions_server_only = !w.inbox_ui.mentions_server_only;
                w.refresh_inbox(InboxTab::Mentions);
            },
        ));

    let mut list = col().w_full().gap(8.0).child(filters);
    if state.recent_mentions.is_empty() {
        list = list.child(
            text("No recent mentions.")
                .font(type_::ROW)
                .color(look.muted),
        );
        return list;
    }

    for (room_id, msg) in state.recent_mentions.iter() {
        let rname = state
            .rooms
            .iter()
            .find(|r| &r.id == room_id)
            .map(|r| r.name.as_str())
            .unwrap_or("channel");
        let rid = room_id.clone();
        let item = msg.item.clone();
        list = list.child(
            col()
                .key(format!("inbox/mention/{room_id}/{}", msg.item))
                .role("button")
                .label(&msg.author)
                .focusable(true)
                .w_full()
                .padding(10.0)
                .gap(4.0)
                .radius(8.0)
                .fill(look.chat)
                .hover(look.hover)
                .child(
                    row()
                        .w_full()
                        .gap(6.0)
                        .child(
                            text(msg.author.clone())
                                .font(type_::HEADING)
                                .color(look.text),
                        )
                        .child(
                            text(format!("#{rname}"))
                                .font(type_::SMALL)
                                .color(look.muted)
                                .truncate(),
                        ),
                )
                .child(
                    text(msg.body.clone())
                        .font(type_::ROW)
                        .color(look.secondary)
                        .wrap(),
                )
                .on_press(move |w: &mut Window| {
                    w.dispatch(Action::JumpInRoom {
                        room: rid.clone(),
                        item: item.clone(),
                    });
                }),
        );
    }
    list
}
