//! The rail down the left: Direct Messages, then the servers, with initials
//! for missing icons (docs/client/navigation.md). A
//! server's pill shows while it's open; its mentions in a red count.

use rune::{El, ScrollSpec, col, el, row, text};
use yapfast_core::{
    application::{Action, Navigation},
    i18n::{self, tr},
};

use super::kit::{count_pill, line};
use crate::{
    look::{Look, type_},
    window::Window,
};

pub const WIDTH: f32 = 72.0;
const ICON: f32 = 48.0;

pub fn view(w: &Window) -> El {
    let look = &w.look;
    let state = w.client.state();
    let home = matches!(state.navigation, Navigation::DirectMessages);
    let mut list = col()
        .key("rail/list")
        .w_full()
        .gap(8.0)
        .py(12.0)
        .items_center()
        .child(item(
            look,
            "rail/dms",
            tr("Direct messages"),
            label(look, "DM", home),
            home,
            w.lists.dm_mentions,
            |w: &mut Window| w.dispatch(Action::Navigate(Navigation::DirectMessages)),
        ))
        .child(el().w(32.0).child(line(look)));
    for server in &state.servers {
        let open = matches!(&state.navigation, Navigation::Server(id) if *id == server.id);
        let id = server.id.clone();
        let menu_id = server.id.clone();
        let name = if server.unavailable {
            i18n::fill(tr("{} (unavailable in a Discord outage)"), &[&server.name])
        } else {
            server.name.clone()
        };
        list = list.child(
            item(
                look,
                &format!("rail/{}", server.id),
                &name,
                w.icon(
                    server.icon.as_deref(),
                    ICON,
                    if open { 16.0 } else { ICON / 2.0 },
                )
                .unwrap_or_else(|| label(look, &short_name(&server.name), open)),
                open,
                w.lists
                    .server_mentions
                    .get(&server.id)
                    .copied()
                    .unwrap_or(0),
                move |w: &mut Window| w.dispatch(Action::Navigate(Navigation::Server(id.clone()))),
            )
            .on_secondary_press(move |w: &mut Window, at, _| {
                w.open_place_menu(&menu_id, (at.x, at.y), false);
            }),
        );
    }
    let discover_open = matches!(state.navigation, Navigation::DirectMessages)
        && state.selected.is_none()
        && state.dm_screen == Some(yapfast_core::application::DmScreen::Discover);
    list = list
        .child(el().w(32.0).child(line(look)))
        .child(item(
            look,
            "rail/add-server",
            tr("Join a Server"),
            label(look, "+", false),
            false,
            0,
            |w: &mut Window| w.dispatch(Action::OpenJoinServer),
        ))
        .child(item(
            look,
            "rail/discover",
            tr("Discover"),
            label(look, "🧭", discover_open),
            discover_open,
            0,
            |w: &mut Window| w.dispatch(Action::OpenDiscover),
        ));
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

fn item(
    look: &Look,
    key: &str,
    name: &str,
    face: El,
    open: bool,
    mentions: u64,
    press: impl Fn(&mut Window) + 'static,
) -> El {
    let pill = el()
        .w(4.0)
        .h(if open { 40.0 } else { 0.0 })
        .radius(2.0)
        .fill(look.text)
        .absolute(-14.0, (ICON - 40.0) / 2.0);
    let mut icon = el()
        .key(key)
        .role("button")
        .label(name)
        .help(name)
        .focusable(true)
        .size(ICON, ICON)
        .radius(if open { 16.0 } else { ICON / 2.0 })
        .fill(if open { look.accent } else { look.raised })
        .hover(look.accent)
        .center()
        .on_press(press)
        .child(face)
        .child(pill);
    if mentions > 0 {
        icon = icon.child(count_pill(look, mentions).absolute(ICON - 18.0, ICON - 16.0));
    }
    row().child(icon)
}

/// The first letters of a server's words, as Discord shows a server with
/// no icon.
fn short_name(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().next())
        .take(3)
        .collect()
}

fn label(look: &Look, short: &str, open: bool) -> El {
    text(short.to_owned())
        .font(type_::ROW)
        .color(if open { look.on_accent } else { look.text })
}
