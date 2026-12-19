//! The Rune window (`crates/yapfast-rune`), chosen over the iced window for
//! a start with `YAPFAST_UI=rune` while the migration goes on
//! (docs/client/rune.md). It takes the same desktop as the iced window
//! (`desktop::Shell`): the tray, notifications, later starts handing over
//! and updates; as it ends, Yapfast restarts or finishes an update as the
//! iced window's end asks.

use std::{path::PathBuf, sync::Arc};

use yapfast_core::runtime::BackgroundRuntime;

use crate::{Start, build_info, desktop::Shell, finish_update, relaunch};

/// Whether this start asked for the Rune window.
pub fn chosen() -> bool {
    std::env::var("YAPFAST_UI").is_ok_and(|ui| ui == "rune")
}

/// Makes this start the data folder's only Yapfast before anything opens
/// (`claim::claim`), through Rune's single instance: false when another runs
/// there and took this start, so `main` ends. `alone` is false where Settings
/// allows more windows.
pub fn claim(root: &std::path::Path, alone: bool) -> bool {
    yapfast_rune::claim_instance(crate::APP_ID, root, alone)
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
            build: {
                let build = build_info::current();
                yapfast_rune::Build {
                    headline: build.headline(),
                    channel: build.channel().label(),
                    details: build.details(),
                    tone: build.channel().tone(),
                    summary: build.summary(),
                }
            },
        },
    );
    shell.closed();
    // So the next start claims the folder at once, not once this process is gone.
    yapfast_rune::release_instance();
    let restart = start.restart_arguments();
    match ran? {
        yapfast_rune::Exit::Closed => Ok(()),
        yapfast_rune::Exit::Update => match shell.take_prepared() {
            Some(prepared) => finish_update(prepared, &restart),
            None => Ok(()),
        },
        yapfast_rune::Exit::Restart => relaunch(&restart, None, None),
    }
}
