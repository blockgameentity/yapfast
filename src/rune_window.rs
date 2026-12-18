//! The Rune window (`crates/yapfast-rune`), chosen over the iced window for
//! a start with `YAPFAST_UI=rune` while the migration goes on
//! (docs/client/rune.md). It takes the same desktop as the iced window
//! (`desktop::Shell`): the tray, notifications and later starts handing
//! over.

use std::{path::PathBuf, sync::Arc};

use yapfast_core::runtime::BackgroundRuntime;

use crate::{Start, desktop::Shell};

/// Whether this start asked for the Rune window.
pub fn chosen() -> bool {
    std::env::var("YAPFAST_UI").is_ok_and(|ui| ui == "rune")
}

/// Runs the window until Yapfast quits. `--renderer`, if given, chooses
/// how it draws this once; otherwise its setting does, the GPU by default.
pub fn run(
    runtime: Arc<BackgroundRuntime>,
    root: PathBuf,
    preview: bool,
    start: &Start<'_>,
    shell: &Arc<Shell>,
) -> anyhow::Result<()> {
    // Rune's own flags, such as `--snap out.png`, separated by spaces.
    let rune_args = std::env::var("YAPFAST_RUNE_ARGS")
        .map(|args| args.split_whitespace().map(str::to_owned).collect())
        .unwrap_or_default();
    let ran = yapfast_rune::run(
        runtime,
        root,
        yapfast_rune::Options {
            preview,
            rune_args,
            gpu: start.renderer.map(|renderer| renderer == "gpu"),
            desktop: shell.clone(),
            background: start.background,
            open_link: start.open_link.clone(),
        },
    );
    shell.closed();
    ran
}
