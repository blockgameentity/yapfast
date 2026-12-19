//! Yapfast's window, in Rune (docs/client/rune.md). The root crate's
//! `desktop` feature builds it in.
//!
//! It drives `yapfast-core` through `Action`s,
//! `AppState` and the backend's events ([`client`]); the backend's events
//! reach the window's thread through [`pump`], which wakes Rune only when
//! something arrived. [`window`] holds the window's state, [`lists`] what the
//! rail and sidebar list, and [`view`] draws it all.

mod activation;
mod appearance;
mod apply;
mod area;
#[cfg_attr(desktop, path = "autostart.rs")]
#[cfg_attr(not(desktop), path = "autostart_unsupported.rs")]
mod autostart;
mod away;
mod client;
mod clipboard;
mod control_file;
#[cfg(desktop)]
mod crash_dialog;
mod custom_sounds;
mod desktop;
mod dialogs;
mod idle;
#[cfg(desktop)]
mod instance;
mod keybinds;
mod links;
mod lists;
mod look;
mod native;
mod notify;
mod pictures;
mod plugins;
mod prefs;
mod pump;
mod rail;
mod see_through;
mod shell;
mod shortcuts;
mod sidebar_rows;
mod staging;
mod system_clock;
pub mod theme_cli;
mod titlebar;
#[cfg_attr(desktop, path = "tray.rs")]
#[cfg_attr(not(desktop), path = "tray_unsupported.rs")]
mod tray;
mod updates;
mod view;
mod voice_prefs;
mod window;

#[cfg(test)]
mod tests;

use std::{path::PathBuf, sync::Arc};

use rune::{App, AppSpec, ColorScheme, CpuFirst, Titlebar, WindowOptions};
use yapfast_core::{application::Action, desktop::Desktop, runtime::BackgroundRuntime};

use crate::{client::Client, prefs::Prefs, window::Window};

#[cfg(desktop)]
pub use crash_dialog::show as show_crash_dialog;
#[cfg(desktop)]
pub use desktop::release_discord_links;
#[cfg(desktop)]
pub use instance::{claim_instance, instance_id, release_instance};
pub use links::link_to_open;
pub use updates::{Build, Exit};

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
    /// The tray, notifications and the rest of the desktop, which the root
    /// crate fills in.
    pub desktop: Arc<dyn Desktop>,
    /// Start in the tray (`--background`), where there is one.
    pub background: bool,
    /// A Discord link this start was given (`--open-link`).
    pub open_link: Option<String>,
    /// Which build this is, for About.
    pub build: Build,
}

/// The window's size at start, as yapfast-iced's.
const SIZE: (f32, f32) = (1120.0, 760.0);

/// Opens the window and runs until Yapfast quits: the window closing, or
/// the tray's Quit while it's closed into the tray. Says how it ended, for
/// `main` to restart Yapfast or finish an update.
pub fn run(
    runtime: Arc<BackgroundRuntime>,
    root: PathBuf,
    options: Options,
) -> anyhow::Result<Exit> {
    pictures::install();
    view::call_video::install_frames();
    let restore = !options.preview && yapfast_core::chat::can_restore(&root);
    let prefs = Prefs::load(&root);
    prefs.voice.apply();
    view::settings::apply(&prefs);
    let gpu = options.gpu.unwrap_or(!prefs.software_rendering);
    let mut client = Client::new(runtime, root);
    if options.preview {
        client.dispatch(Action::Preview);
    } else if restore {
        client.dispatch(Action::Restore);
    }
    let mut spec = AppSpec::without_init("Yapfast", SIZE, view::view);
    // Narrower than the compact layout's breakpoint the window shows one page at a time.
    spec.min_size = Some((360.0, 480.0));
    spec.setup = Some(Window::setup);
    spec.poll = Some(Window::poll);
    spec.on_key = Some(Window::on_key);
    // The desktop entry's name, which the desktop finds the icon by.
    let app_id = options.desktop.app_id();
    if !app_id.is_empty() {
        rune::set_app_id(app_id);
        crate::shell::set_linux_desktop_id(app_id);
    }
    // Before the window opens, so Windows groups it with its notifications.
    notify::identity(options.desktop.as_ref(), client.root());
    if let Some(png) = options
        .desktop
        .window_icon_png(client.root(), &prefs.application_icon)
        && let Err(error) = rune::set_app_icon(png)
    {
        tracing::debug!(%error, "could not set application icon");
    }
    tracing::info!(
        preview = options.preview,
        gpu,
        background = options.background,
        "starting the Rune window"
    );
    // Rune ends the process the moment the app quits unless told to return
    // from `try_run`; `main` starts Yapfast again, finishes an update and lets
    // go of the data folder (`release_instance`) only after it.
    rune::orderly_exit();
    // Closing the window leaves Yapfast running in the tray where there
    // is one; `Window::on_close_request` quits otherwise.
    let mut app = links::hear_links(keybinds::hear_keys(App::new(spec)))
        .cpu_first(renderer(gpu))
        // Follows the desktop's light or dark, live (see `appearance`).
        .color_scheme(ColorScheme::System)
        .font_smoothing(prefs.font_smoothing())
        .keep_running()
        .on_focus(Window::on_focus)
        .on_back_gesture(Window::on_back_gesture)
        .on_close_request(Window::on_close_request);
    if options.background {
        app = app.windowless();
    }
    // The window's own handle, for what only it can do (`native`): flashing the
    // taskbar, and blur behind it on X11.
    let window_handle = app.handle();
    app = app.on_window(move |window| {
        let window = window.clone();
        window_handle.update(move |w, _| w.window_made(window));
    });
    // Scroll speed: Rune takes the wheel's line when the app is made.
    if let Some(line) = apply::wheel_line(&prefs) {
        app = app.wheel_line(line);
    }
    // Yapfast's own title bar: the window opens without the desktop's frame, and
    // the view draws the band (`view/title_bar.rs`). Appearance's switch
    // applies at the next start, as the frame is chosen when the window is made.
    let own_bar = titlebar::own(&prefs);
    titlebar::started(own_bar);
    if own_bar {
        let discord = titlebar::discord(&prefs);
        app = app.titlebar(Titlebar::new(titlebar::height(true, discord)).own_frame(true));
    }
    // See-through: a window that starts transparent isn't made again for it.
    let backdrop = prefs.see_through.wanted(gpu);
    if backdrop.0 {
        app = app
            .window_options(WindowOptions::default().transparent(true))
            .window_backdrop(backdrop.1);
    }
    let mut around = desktop::Around::new(
        options.desktop,
        app.handle(),
        options.open_link,
        options.background,
    );
    around.backdrop = backdrop;
    let build = options.build;
    app.init(move || {
        Window::with_prefs(client, prefs, gpu)
            .with_desktop(around)
            .with_build(build)
    })
    .args(options.rune_args)
    .try_run()
    .map_err(|error| anyhow::anyhow!("the Rune window failed: {error}"))?;
    Ok(updates::exit())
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
