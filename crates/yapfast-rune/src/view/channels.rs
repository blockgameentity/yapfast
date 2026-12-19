//! The sidebar beside the rail: the open server's channels under their
//! categories, or the DM list, and the account's card at its foot
//! (docs/client/navigation.md). Rows are virtualized, so a server with
//! hundreds of channels builds only those in view.

use rune::{El, GrowthSpec, ScrollSpec, col, el, row, text};
use yapfast_core::{
    application::{Action, Navigation},
    chat::ChatRoom,
    i18n::tr,
};

use super::kit::{count_pill, initials, line};
use crate::{
    lists::Row,
    look::{Look, type_},
    window::Window,
};

pub const WIDTH: f32 = 240.0;
const ROW: f32 = 34.0;

pub fn view(w: &Window) -> El {
    let look = &w.look;
    let state = w.client.state();
    let title = match &state.navigation {
        Navigation::Server(id) => state
            .servers
            .iter()
            .find(|server| server.id == *id)
            .map_or_else(String::new, |server| server.name.clone()),
        Navigation::DirectMessages => tr("Direct Messages").to_owned(),
        Navigation::Favorites => tr("Favorites").to_owned(),
    };
    let mut header = row()
        .key("sidebar/header")
        .w_full()
        .h(48.0)
        .px(16.0)
        .gap(8.0)
        .items_center()
        .child(
            text(title)
                .font(type_::TITLE)
                .color(look.text)
                .grow(1.0)
                .truncate(),
        );
    if state.navigation == Navigation::DirectMessages {
        header = header.child(
            row()
                .key("dm/new")
                .role("button")
                .label("New DM")
                .focusable(true)
                .size(28.0, 28.0)
                .center()
                .radius(6.0)
                .hover(look.hover)
                .on_press(|w: &mut Window| w.dispatch(Action::OpenNewDm))
                .child(text("+").font(type_::TITLE).color(look.secondary)),
        );
    } else if matches!(state.navigation, Navigation::Server(_)) {
        header = header.child(
            row()
                .key("server/menu-toggle")
                .role("button")
                .label("Server Menu")
                .focusable(true)
                .size(28.0, 28.0)
                .center()
                .radius(6.0)
                .hover(look.hover)
                .on_press(|w: &mut Window| {
                    w.servers_ui.server_menu_open = !w.servers_ui.server_menu_open;
                })
                .child(text("▾").font(type_::TITLE).color(look.secondary)),
        );
    }
    if let Navigation::Server(server_id) = &state.navigation {
        let server_id = server_id.clone();
        header = header.on_secondary_press(move |w: &mut Window, at, _| {
            w.open_place_menu(&server_id, (at.x, at.y), true);
        });
    }
    let count = w.lists.rows.len();
    let rows = col()
        .key("sidebar/rows")
        .w_full()
        .px(8.0)
        .growth(GrowthSpec::default())
        .virtual_rows(
            count,
            ROW,
            |w: &Window, index| match w.lists.rows.get(index) {
                Some(Row::Room(room)) => room.id.as_str().into(),
                Some(Row::Heading(heading)) => format!("heading/{heading}").into(),
                None => "".into(),
            },
            |w: &Window, index| match w.lists.rows.get(index) {
                Some(Row::Heading(heading)) => heading_row(&w.look, heading),
                Some(Row::Room(room)) => room_row(w, room),
                None => el(),
            },
        )
        .on_visible_rows(Window::sidebar_visible);
    let list = col()
        .key("sidebar/list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec {
            stick_bottom: false,
        })
        .child(rows);
    let mut sidebar = col()
        .key("sidebar")
        .w(WIDTH)
        .h_full()
        .min_h(0.0)
        .fill(look.sidebar)
        .child(header)
        .child(line(look));
    if let Some(banner) = crate::plugins::plugin_sidebar_banner(w) {
        sidebar = sidebar.child(
            col()
                .key("plugin-slot/sidebar-banner")
                .w_full()
                .px(8.0)
                .pt(6.0)
                .child(banner),
        );
    }
    if let Navigation::Server(server_id) = &state.navigation
        && state.discord_online
        && state
            .servers
            .iter()
            .any(|s| s.id == *server_id && s.community)
    {
        let active = state.browse.is_some();
        sidebar = sidebar.child(
            col().w_full().px(8.0).pt(6.0).child(
                row()
                    .key("sidebar/browse")
                    .role("button")
                    .label(tr("Browse Channels"))
                    .focusable(true)
                    .w_full()
                    .h(ROW - 2.0)
                    .px(8.0)
                    .items_center()
                    .radius(6.0)
                    .fill(if active { look.active } else { look.sidebar })
                    .hover(look.hover)
                    .on_press(|w: &mut Window| w.dispatch(Action::BrowseChannels))
                    .child(
                        text(tr("Browse Channels"))
                            .font(if active { type_::NAME } else { type_::ROW })
                            .color(if active { look.text } else { look.muted })
                            .truncate(),
                    ),
            ),
        );
    }
    if state.navigation == Navigation::DirectMessages {
        let screen = state
            .selected
            .is_none()
            .then_some(state.dm_screen)
            .flatten();
        let pending = super::requests::waiting(state) as u64;
        let nav_row =
            |key: &str, label: &str, target: yapfast_core::application::DmScreen, badge: u64| {
                let active = screen == Some(target);
                let mut r = row()
                    .key(key)
                    .role("button")
                    .label(label)
                    .focusable(true)
                    .w_full()
                    .h(ROW - 2.0)
                    .px(8.0)
                    .gap(8.0)
                    .items_center()
                    .radius(6.0)
                    .hover(look.hover)
                    .on_press(move |w: &mut Window| w.dispatch(Action::OpenDmScreen(target)))
                    .child(
                        text(label)
                            .font(if active { type_::NAME } else { type_::ROW })
                            .color(if active { look.text } else { look.muted })
                            .grow(1.0)
                            .truncate(),
                    );
                if active {
                    r = r.fill(look.active);
                }
                if badge > 0 {
                    r = r.child(count_pill(look, badge));
                }
                r
            };
        sidebar = sidebar.child(
            col()
                .w_full()
                .px(8.0)
                .py(6.0)
                .gap(2.0)
                .child(
                    row()
                        .key("sidebar/switcher")
                        .role("button")
                        .label(tr("Find or start a conversation"))
                        .focusable(true)
                        .w_full()
                        .h(28.0)
                        .px(8.0)
                        .items_center()
                        .radius(6.0)
                        .fill(look.field)
                        .hover(look.hover)
                        .on_press(|w: &mut Window| w.dispatch(Action::ToggleSwitcher))
                        .child(
                            text(tr("Find or start a conversation"))
                                .font(type_::SMALL)
                                .color(look.faint)
                                .truncate(),
                        ),
                )
                .child(nav_row(
                    "dm/friends",
                    tr("Friends"),
                    yapfast_core::application::DmScreen::Friends,
                    0,
                ))
                .child(nav_row(
                    "dm/requests",
                    tr("Requests"),
                    yapfast_core::application::DmScreen::Requests,
                    pending,
                )),
        );
    }
    sidebar = sidebar.child(list);
    if let Some(dock) = super::voice::dock(w) {
        sidebar = sidebar.child(dock);
    }
    sidebar.child(super::account::bar(w))
}

fn heading_row(look: &Look, heading: &str) -> El {
    row().w_full().h(ROW).px(8.0).pt(12.0).items_center().child(
        text(heading.to_owned())
            .font(type_::HEADING)
            .color(look.muted)
            .truncate(),
    )
}

fn room_row(w: &Window, room: &ChatRoom) -> El {
    let look = &w.look;
    let state = w.client.state();
    let open = state.selected.as_deref() == Some(room.id.as_str());
    let unread = room.unread > 0 && !room.muted;
    let ink = if open || unread {
        look.text
    } else if room.muted {
        look.faint
    } else {
        look.muted
    };
    let lead = if room.direct {
        if let Some(picture) = w.icon(room.avatar.as_deref(), 24.0, 12.0) {
            picture
        } else if let Some(group) = &room.group_avatars {
            super::kit::group_avatar(w, group, 24.0, look.sidebar)
        } else {
            initials(look, &room.name, 24.0)
        }
    } else {
        el().w(20.0).center().child(
            text(if room.voice {
                "🔊"
            } else if room.forum {
                "💬"
            } else {
                "#"
            })
            .font(type_::ROW)
            .color(look.faint),
        )
    };
    let id = room.id.clone();
    let in_call = state.voice.active() && state.voice.room.as_deref() == Some(room.id.as_str());
    let occupants = if in_call {
        state.voice.participants.len()
    } else {
        room.people.len()
    };
    let menu_id = room.id.clone();
    let mut item = row()
        .key("row")
        .role("button")
        .label(room.name.as_str())
        .focusable(true)
        .w_full()
        .h(ROW - 2.0)
        .px(8.0)
        .gap(8.0)
        .items_center()
        .radius(6.0)
        .hover(look.hover)
        .on_press(move |w: &mut Window| w.dispatch(Action::SelectRoom(id.clone())))
        .on_secondary_press(move |w: &mut Window, at, _| {
            w.open_place_menu(&menu_id, (at.x, at.y), false);
        })
        .child(lead)
        .child(
            text(room.name.clone())
                .font(if unread { type_::NAME } else { type_::ROW })
                .color(ink)
                .grow(1.0)
                .truncate(),
        );
    if open {
        item = item.fill(look.active);
    }
    if room.voice && occupants > 0 {
        item = item.child(
            text(occupants.to_string())
                .font(type_::SMALL)
                .color(look.muted),
        );
    }
    if room.mentions > 0 {
        item = item.child(count_pill(look, room.mentions));
    }
    el().w_full().h(ROW).child(item)
}
