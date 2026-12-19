//! Themes: installed themes, the marketplace and the creator.

use rune::{El, col};

use crate::window::Window;

pub(super) fn page(_w: &Window) -> El {
    col().w_full().gap(12.0)
}

/// Window's cards of the window's look: the desktop's icons, the title
/// bar and the see-through window.
pub(super) fn window_cards(_w: &Window) -> El {
    col().w_full().gap(16.0)
}
