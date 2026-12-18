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

use rune::{App, AppSpec};
use yapfast_core::{application::Action, runtime::BackgroundRuntime};

use crate::{client::Client, window::Window};

/// How the window starts.
pub struct Options {
    /// The core's sample conversations, without connecting.
    pub preview: bool,
    /// Rune's own flags (`--snap out.png`, `--tree tree.json`, ...), from
    /// `YAPFAST_RUNE_ARGS`: Yapfast owns its command line, so Rune reads
    /// only these.
    pub rune_args: Vec<String>,
}

/// The window's size at start, as yapfast-iced's.
const SIZE: (f32, f32) = (1120.0, 760.0);

/// Opens the window and runs until it closes.
pub fn run(runtime: Arc<BackgroundRuntime>, root: PathBuf, options: Options) -> anyhow::Result<()> {
    pictures::install();
    let restore = !options.preview && yapfast_core::chat::can_restore(&root);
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
    tracing::info!(preview = options.preview, "starting the Rune window");
    App::new(spec)
        .init(move || Window::new(client))
        .args(options.rune_args)
        .try_run()
        .map_err(|error| anyhow::anyhow!("the Rune window failed: {error}"))
}
