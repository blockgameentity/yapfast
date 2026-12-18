//! The application and its backend: actions go to the application, its
//! effects to the backend, and the backend's events back to the
//! application. The same loop as yapfast-iced's `client.rs`, carrying the
//! effects the Rune window shows so far; the rest are dropped here until
//! the parts of the window that use them are ported (docs/client/rune.md).

use std::{path::PathBuf, sync::Arc};

use tokio::sync::mpsc::UnboundedReceiver;
use yapfast_core::{
    application::{Action, AppState, Application, Effect},
    backend::Backend,
    chat::Event,
    discord_link::Progress,
    runtime::{BackgroundRuntime, BackgroundTask},
};

pub struct Client {
    runtime: Arc<BackgroundRuntime>,
    root: PathBuf,
    pub app: Application,
    backend: Option<Backend>,
    /// The backend's events, until the window's pump takes them.
    events: Option<UnboundedReceiver<Event>>,
    /// Linking a Discord account, while it runs: dropping it stops it.
    linking: Option<BackgroundTask<()>>,
    link_progress: Option<UnboundedReceiver<Progress>>,
    /// An external URL the core asked to confirm before opening.
    ask_to_open: Option<String>,
}

impl Client {
    pub fn new(runtime: Arc<BackgroundRuntime>, root: PathBuf) -> Self {
        Self {
            runtime,
            root,
            app: Application::default(),
            backend: None,
            events: None,
            linking: None,
            link_progress: None,
            ask_to_open: None,
        }
    }

    pub fn runtime(&self) -> &Arc<BackgroundRuntime> {
        &self.runtime
    }

    #[cfg(test)]
    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    pub fn state(&self) -> &AppState {
        &self.app.state
    }

    /// The backend's events once it has started, for the pump.
    pub fn take_events(&mut self) -> Option<UnboundedReceiver<Event>> {
        self.events.take()
    }

    /// Linking's progress once linking has started, for the pump.
    pub fn take_linking(&mut self) -> Option<UnboundedReceiver<Progress>> {
        self.link_progress.take()
    }

    /// An external link the core asked to confirm before leaving Yapfast.
    pub fn take_ask_to_open(&mut self) -> Option<String> {
        self.ask_to_open.take()
    }

    pub fn dispatch(&mut self, action: Action) {
        let effects = self.app.dispatch(action);
        self.execute(effects);
    }

    pub fn apply(&mut self, event: Event) {
        let effects = self.app.apply(event);
        self.execute(effects);
    }

    pub fn linking(&mut self, step: Progress) {
        let effects = self.app.linking(step);
        self.execute(effects);
    }

    /// The backend's events ended: it stopped.
    pub fn stopped(&mut self) {
        self.app.stopped();
        self.backend = None;
    }

    fn execute(&mut self, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Start(start) => {
                    self.backend = None;
                    let (backend, events) =
                        Backend::start(self.runtime.clone(), self.root.clone(), start);
                    self.backend = Some(backend);
                    self.events = Some(events);
                }
                Effect::Backend(command) => {
                    let result = match &self.backend {
                        Some(backend) => backend.send(command),
                        None => Err(command),
                    };
                    if let Err(command) = result {
                        self.app.backend_failed(&command);
                    }
                }
                Effect::LinkDiscord => self.link_discord(None),
                Effect::LinkDiscordToken(token) => self.link_discord(Some(token)),
                Effect::KeepDiscordLoginInFile => yapfast_core::discord_link::keep_login_in_file(),
                Effect::StopDiscordLink => {
                    self.linking = None;
                    self.link_progress = None;
                }
                Effect::OpenPage(page) => open_page(&page),
                Effect::AskToOpen(url) => self.ask_to_open = Some(url),
                // Sounds, notifications, clipboard, plugins and camera preview
                // follow with the platform hooks that drive them.
                _ => {}
            }
        }
    }

    fn link_discord(&mut self, token: Option<String>) {
        let (task, progress) = yapfast_core::discord_link::start(&self.runtime, token);
        self.linking = Some(task);
        self.link_progress = Some(progress);
    }
}

/// Open the captcha or a confirmed web link in the browser.
pub(crate) fn open_page(page: &str) {
    #[cfg(target_os = "linux")]
    let opened = std::process::Command::new("xdg-open").arg(page).spawn();
    #[cfg(target_os = "windows")]
    let opened = std::process::Command::new("explorer").arg(page).spawn();
    #[cfg(target_os = "macos")]
    let opened = std::process::Command::new("open").arg(page).spawn();
    if let Err(error) = opened {
        tracing::warn!(%error, "could not open the page in the browser");
    }
}
