//! The rail down the left: the DM home, the unread DMs, Favorites, then the
//! servers and folders, with initials for missing icons
//! (docs/client/navigation.md). A server's pill is tall while it's open and
//! a dot while it's unread; its mentions show in a red count and a speaker
//! on its corner says people are in its voice channels (green in a call
//! this account is in). A folder opens to show its servers, and a server or
//! folder is dragged to another place (`drag.rs`).

mod drag;
mod tile;

use rune::{El, ScrollSpec, col, el};
use yapfast_core::application::{Action, DmScreen, Navigation};

use super::kit::line;
use crate::{
    plugins::look::Part,
    rail::{Item, Kind},
    window::Window,
};

pub const WIDTH: f32 = 72.0;
const ICON: f32 = 48.0;

pub fn view(w: &Window) -> El {
    let look = &w.look;
    if w.plugin_hides(Part::Rail) {
        return el().key("rail").w(0.0).h_full();
    }
    let model = &w.areas.rail.model;
    let state = w.client.state();
    let mut list = col()
        .key("rail/list")
        .w_full()
        .gap(8.0)
        .py(12.0)
        .items_center()
        .child(tile::home(w, &model.home))
        .child(el().w(32.0).child(line(look)));
    let mut items = model.items.iter().peekable();
    let mut first = true;
    while let Some(item) = items.next() {
        match &item.kind {
            Kind::Divider => {
                // Nothing above it to divide from: no line.
                if !first {
                    list = list.child(el().w(32.0).child(line(look)));
                }
            }
            Kind::Folder {
                open: true, tint, ..
            } => {
                let mut group = col()
                    .w(ICON + 8.0)
                    .items_center()
                    .gap(8.0)
                    .py(4.0)
                    .radius(16.0 + 4.0)
                    .fill(tile::tinted(*tint, 0.22))
                    .child(tile::item(w, item));
                while let Some(nested) =
                    items.next_if(|next| matches!(next.kind, Kind::Nested { .. }))
                {
                    group = group.child(tile::item(w, nested));
                }
                list = list.child(group);
            }
            _ => list = list.child(tile::item(w, item)),
        }
        first = false;
    }
    let _ = state;
    // The buttons plugins add, at the foot.
    for button in w.plugin_rail_buttons(ICON) {
        list = list.child(button);
    }
    col()
        .key("rail")
        .w(WIDTH)
        .h_full()
        .min_h(0.0)
        .fill(look.rail)
        .child(
            list.scroll(ScrollSpec {
                stick_bottom: false,
            })
            .grow(1.0)
            .min_h(0.0),
        )
}

/// What pressing a tile does.
fn press(w: &mut Window, item: &Item) {
    match &item.kind {
        Kind::Dm => w.dispatch(Action::Open(item.id.clone())),
        Kind::Favorites => w.dispatch(Action::Navigate(Navigation::Favorites)),
        Kind::Server | Kind::Nested { .. } => {
            w.dispatch(Action::Navigate(Navigation::Server(item.id.clone())));
        }
        Kind::Folder { .. } => w.toggle_folder(&item.id),
        Kind::Add => w.dispatch(Action::OpenJoinServer),
        Kind::Discover => w.dispatch(Action::OpenDiscover),
        Kind::Divider => {}
    }
}

/// The DM home: Discovery stands in the direct messages without being Home,
/// so Home leaves it for the friends list.
fn press_home(w: &mut Window) {
    let state = w.client.state();
    let discover = state.navigation == Navigation::DirectMessages
        && state.dm_screen == Some(DmScreen::Discover);
    w.dispatch(if discover {
        Action::OpenDmScreen(DmScreen::Friends)
    } else {
        Action::Navigate(Navigation::DirectMessages)
    });
}
