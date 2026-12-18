//! Language & Time: the language, time and date formats.

use rune::{El, col};

use crate::window::Window;

pub(super) fn page(_w: &Window) -> El {
    col().w_full().gap(12.0)
}
