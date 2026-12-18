//! Menus: place menus, context menus, the header and its popovers, the switcher, unreads and the timeline's actions.

use rune::{El, Tx};

use super::Layer;
use crate::window::Window;

/// What this area keeps between frames.
#[derive(Default)]
pub struct Ui {}

/// True when this area closed something at `layer`.
pub(super) fn escape(_w: &mut Window, _layer: Layer) -> bool {
    false
}

/// True when this area changed what the view shows.
pub(super) fn sync(_w: &mut Window, _tx: &mut Tx) -> bool {
    false
}

/// Pushes this area's overlays over the workspace.
pub(super) fn overlays(_w: &Window, _out: &mut Vec<El>) {}
