//! The Rune window (`crates/yapfast-rune`), chosen over the iced window for
//! a start with `YAPFAST_UI=rune` while the migration goes on
//! (docs/client/rune.md). It has none of the desktop around it yet: no
//! tray, notifications or keybinds.

use std::{path::PathBuf, sync::Arc};

use yapfast_core::runtime::BackgroundRuntime;

/// Whether this start asked for the Rune window.
pub fn chosen() -> bool {
    std::env::var("YAPFAST_UI").is_ok_and(|ui| ui == "rune")
}

/// `gpu` is `--renderer` for this start, if given; otherwise the Rune
/// window's setting chooses, the GPU by default.
pub fn run(
    runtime: Arc<BackgroundRuntime>,
    root: PathBuf,
    preview: bool,
    gpu: Option<bool>,
) -> anyhow::Result<()> {
    // Rune's own flags, such as `--snap out.png`, separated by spaces.
    let rune_args = std::env::var("YAPFAST_RUNE_ARGS")
        .map(|args| args.split_whitespace().map(str::to_owned).collect())
        .unwrap_or_default();
    yapfast_rune::run(
        runtime,
        root,
        yapfast_rune::Options {
            preview,
            rune_args,
            gpu,
        },
    )
}
