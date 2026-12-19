//! Which Yapfast owns a data folder: one for each, unless Settings allows
//! more. The iced window uses `instance`; the Rune window (`YAPFAST_UI=rune`)
//! uses Rune's own single instance, which hands this start's arguments to the
//! running one as its window hears them (docs/client/rune.md).

use std::path::Path;

use crate::{Start, instance};

/// This start's hold on the folder `root`, or none when another Yapfast runs
/// there and took this start, which has nothing left to do. `alone` is false
/// where Settings allows more windows; the preview never claims.
pub fn claim(
    root: &Path,
    preview: bool,
    alone: bool,
    start: &Start<'_>,
) -> Option<instance::Instance> {
    if preview {
        return Some(instance::Instance::default());
    }
    #[cfg(feature = "rune")]
    if crate::rune_window::chosen() {
        return crate::rune_window::claim(root, alone).then(instance::Instance::default);
    }
    match instance::claim(root, alone, start.background, start.open_link.clone()) {
        instance::Start::Run(instance) => Some(instance),
        instance::Start::Handed => None,
    }
}
