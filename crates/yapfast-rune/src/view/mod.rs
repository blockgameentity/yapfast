//! The window's view: the sign-in screen, or the rail, the sidebar and the
//! open conversation side by side. Rune builds it again after each change
//! the window takes in, and keeps what didn't change (keyed elements,
//! virtualized rows), so a view only reads.

mod actions;
mod attachment;
mod channels;
mod conversation;
mod embed;
pub(crate) mod friends;
mod kit;
mod markdown;
pub(crate) mod members;
mod profile;
pub mod qr;
mod rail;
mod requests;
mod signin;
mod timeline;

use rune::{Cx, El, row};
use yapfast_core::application::Navigation;

use crate::window::Window;

pub fn view(w: &Window, cx: &mut Cx<Window>) -> El {
    let state = w.client.state();
    if !(state.preview || state.account.is_some()) {
        return signin::view(w);
    }
    let dm_screen = (state.navigation == Navigation::DirectMessages && state.selected.is_none())
        .then_some(state.dm_screen)
        .flatten();
    let members = dm_screen.is_none()
        && state.lists_members()
        && w.roster.open.unwrap_or(cx.window_size().0 >= 1000.0);
    let main = match dm_screen {
        Some(screen) => friends::view(w, screen),
        None => conversation::view(w, members),
    };
    let workspace = row()
        .key("workspace")
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(w.look.chat)
        .child(rail::view(w))
        .child(channels::view(w))
        .child(main);
    if let Some(profile) = &state.profile {
        workspace.child(profile::view(w, profile))
    } else if members {
        workspace.child(members::view(w))
    } else {
        workspace
    }
}
