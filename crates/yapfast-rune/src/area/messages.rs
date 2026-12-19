//! Messages: the right-click menu of a message, who reacted (and who
//! voted), the reaction picker and the timeline's lines around the rows.

use rune::{El, Tx};
use yapfast_core::application::Action;

use super::Layer;
use crate::{
    view::{message_menu, reactions},
    window::Window,
};

/// What this area keeps between frames.
#[derive(Default)]
pub struct Ui {
    /// The message menu, while it's open.
    pub menu: Option<message_menu::Menu>,
}

/// True when this area closed something at `layer`.
pub(super) fn escape(w: &mut Window, layer: Layer) -> bool {
    match layer {
        Layer::Dialog if w.client.state().reactions.is_some() => {
            w.dispatch(Action::CloseReactions);
            true
        }
        Layer::Menu => w.areas.messages.menu.take().is_some(),
        _ => false,
    }
}

/// True when this area changed what the view shows.
pub(super) fn sync(w: &mut Window, _tx: &mut Tx) -> bool {
    let state = w.client.state();
    // A menu about a message that is gone, or a room left, closes.
    let gone = w
        .areas
        .messages
        .menu
        .as_ref()
        .is_some_and(|menu| state.message(&menu.item).is_none());
    if gone {
        w.areas.messages.menu = None;
    }
    w.reactions_pictures();
    gone
}

/// Pushes this area's overlays over the workspace.
pub(super) fn overlays(w: &Window, out: &mut Vec<El>) {
    if let Some(menu) = &w.areas.messages.menu {
        out.push(message_menu::view(w, menu));
    }
    if let Some(window) = &w.client.state().reactions {
        out.push(reactions::view(w, window));
    }
}
