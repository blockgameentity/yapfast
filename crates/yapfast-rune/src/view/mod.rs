//! The window's view: the sign-in screen, or the rail, the sidebar and the
//! open conversation side by side. Rune builds it again after each change
//! the window takes in, and keeps what didn't change (keyed elements,
//! virtualized rows), so a view only reads.

mod actions;
mod attachment;
mod channels;
mod conversation;
mod embed;
mod kit;
mod markdown;
pub mod qr;
mod rail;
mod signin;
mod timeline;

use rune::{Cx, El, row};

use crate::window::Window;

pub fn view(w: &Window, _: &mut Cx<Window>) -> El {
    let state = w.client.state();
    if !(state.preview || state.account.is_some()) {
        return signin::view(w);
    }
    row()
        .key("workspace")
        .w_full()
        .h_full()
        .min_h(0.0)
        .fill(w.look.chat)
        .child(rail::view(w))
        .child(channels::view(w))
        .child(conversation::view(w))
}
