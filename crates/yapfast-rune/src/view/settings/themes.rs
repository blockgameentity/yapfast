//! Themes: installed themes, the marketplace and the creator.

use rune::{El, col};

use crate::window::Window;

pub(super) fn page(_w: &Window) -> El {
    col().w_full().gap(12.0)
}
