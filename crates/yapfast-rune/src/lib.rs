//! Yapfast's window in Rune, replacing `yapfast-iced` area by area
//! (docs/client/rune.md). The root crate's `rune` feature builds it in, and
//! `YAPFAST_UI=rune` chooses it over the iced window for a start.
//!
//! It drives `yapfast-core` as the iced window does, through `Action`s,
//! `AppState` and the backend's events ([`client`]); the backend's events
//! reach the window's thread through [`pump`], which wakes Rune only when
//! something arrived. [`window`] holds the window's state, [`lists`] what the
//! rail and sidebar list, and [`view`] draws it all.

mod client;
mod lists;
mod look;
mod pictures;
mod prefs;
mod pump;
mod view;
mod window;

#[cfg(test)]
mod tests;

use std::{path::PathBuf, sync::Arc};

use rune::{App, AppSpec, CpuFirst};
use yapfast_core::{application::Action, runtime::BackgroundRuntime};

use crate::{client::Client, prefs::Prefs, window::Window};

/// How the window starts.
pub struct Options {
    /// The core's sample conversations, without connecting.
    pub preview: bool,
    /// Rune's own flags (`--snap out.png`, `--tree tree.json`, ...), from
    /// `YAPFAST_RUNE_ARGS`: Yapfast owns its command line, so Rune reads
    /// only these.
    pub rune_args: Vec<String>,
    /// `--renderer gpu|software` for this start, over Advanced's setting.
    pub gpu: Option<bool>,
}

/// The window's size at start, as yapfast-iced's.
const SIZE: (f32, f32) = (1120.0, 760.0);

/// Opens the window and runs until it closes.
pub fn run(runtime: Arc<BackgroundRuntime>, root: PathBuf, options: Options) -> anyhow::Result<()> {
    pictures::install();
    let restore = !options.preview && yapfast_core::chat::can_restore(&root);
    let prefs = Prefs::load(&root);
    let gpu = options.gpu.unwrap_or(!prefs.software_rendering);
    let mut client = Client::new(runtime, root);
    if options.preview {
        client.dispatch(Action::Preview);
    } else if restore {
        client.dispatch(Action::Restore);
    }
    let mut spec = AppSpec::without_init("Yapfast", SIZE, view::view);
    spec.min_size = Some((800.0, 560.0));
    spec.setup = Some(Window::setup);
    spec.poll = Some(Window::poll);
    spec.on_key = Some(Window::on_key);
    tracing::info!(preview = options.preview, gpu, "starting the Rune window");
    App::new(spec)
        .cpu_first(renderer(gpu))
        .init(move || Window::with_prefs(client, prefs, gpu))
        .args(options.rune_args)
        .try_run()
        .map_err(|error| anyhow::anyhow!("the Rune window failed: {error}"))
}

/// How Rune draws: on the GPU, falling back to its CPU painter by itself
/// when no GPU starts (`CpuFirst::Gpu`); or, chosen in Advanced or with
/// `--renderer software`, only ever on the CPU (`CpuFirst::Only`).
/// `RUNE_CPU_FIRST` still overrides either, for debugging.
fn renderer(gpu: bool) -> CpuFirst {
    if gpu { CpuFirst::Gpu } else { CpuFirst::Only }
}

#[cfg(test)]
mod renderer_tests {
    use super::*;

    #[test]
    fn the_gpu_draws_unless_software_is_chosen() {
        assert_eq!(renderer(true), CpuFirst::Gpu);
        assert_eq!(renderer(false), CpuFirst::Only);
    }
}
