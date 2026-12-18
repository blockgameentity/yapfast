//! The window's view: the sign-in screen, or the rail, the sidebar and the
//! open conversation side by side. Rune builds it again after each change
//! the window takes in, and keeps what didn't change (keyed elements,
//! virtualized rows), so a view only reads.

pub(crate) mod account;
mod actions;
mod aside;
mod attachment;
mod channels;
pub(crate) mod composer_tools;
mod conversation;
mod embed;
pub(crate) mod forum;
mod forward;
pub(crate) mod friends;
mod kit;
mod markdown;
pub(crate) mod members;
mod new_dm;
mod panels;
mod poll;
mod profile;
pub mod qr;
mod rail;
mod requests;
pub(crate) mod settings;
mod signin;
pub(crate) mod switcher;
pub(crate) mod threads;
mod timeline;
mod viewer;
mod voice;

use rune::{Cx, El, el, row};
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
    let search = state.search_shown();
    let members = dm_screen.is_none()
        && state.lists_members()
        && w.roster.open.unwrap_or(cx.window_size().0 >= 1000.0);
    let main = match dm_screen {
        Some(screen) => friends::view(w, screen),
        None => conversation::view(w, members),
    };
    let mut workspace = row()
        .key("workspace")
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(w.look.chat)
        .child(rail::view(w))
        .child(channels::view(w))
        .child(main);
    if let Some(profile) = &state.profile {
        workspace = workspace.child(profile::view(w, profile));
    } else if let Some(pins) = &state.pins {
        workspace = workspace.child(panels::pins(w, pins));
    } else if let Some(search) = search {
        workspace = workspace.child(panels::search(w, search));
    } else if let Some(form) = state.new_thread() {
        workspace = workspace.child(threads::new_thread_panel(w, form));
    } else if state.aside.is_some() {
        workspace = workspace.child(aside::panel(w));
    } else if let Some(list) = state.thread_list() {
        workspace = workspace.child(threads::list_panel(w, list));
    } else if members {
        workspace = workspace.child(members::view(w));
    }
    let has_overlay = state.viewer.is_some()
        || state.forwarding.is_some()
        || state.switch_voice.is_some()
        || state.poll_draft.is_some()
        || state.new_dm.is_some()
        || state.switcher.is_some()
        || w.settings.open
        || w.account_ui.open;
    if !has_overlay {
        return workspace;
    }
    let mut root = el().w_full().h_full().child(workspace);
    if w.account_ui.open {
        root = root.child(account::popover(w));
    }
    if w.settings.open {
        root = root.child(settings::view(w));
    }
    if state.switcher.is_some() {
        root = root.child(switcher::view(w));
    }
    if let Some(dm) = &state.new_dm {
        root = root.child(new_dm::modal(w, dm));
    }
    if let Some(draft) = &state.poll_draft {
        root = root.child(composer_tools::poll_modal(w, draft));
    }
    if let Some(target) = &state.switch_voice {
        root = root.child(voice::switch_modal(w, target));
    }
    if let Some(forwarding) = &state.forwarding {
        root = root.child(forward::view(w, forwarding));
    }
    if let Some(v) = &state.viewer {
        root = root.child(viewer::view(w, v));
    }
    root
}
