//! User Settings' pages for the desktop around the window: Notifications,
//! and Window's starting and closing (starting with the computer, closing
//! into the tray) and Discord's links. What the desktop says of starting
//! at sign-in and of the links is read as Settings opens, not each frame,
//! as it reads files.

use rune::{El, col};
use yapfast_core::{
    desktop::Autostart,
    i18n::{self, tr},
};

use super::{
    catalog::{Card, Key},
    form::{self, Words},
    restore::plain_flag,
    voice::linked,
};
use crate::window::Window;

/// What the desktop said of itself as Settings opened; none where it
/// can't do it (the preview, a build without the root crate).
#[derive(Clone, Copy, Debug, Default)]
pub struct Platform {
    pub autostart: Option<Autostart>,
    pub discord_links: Option<bool>,
}

impl Window {
    fn login_item_options(&self) -> rune::login_item::LoginItemOptions {
        let mut opts = rune::login_item::LoginItemOptions::new().display_name("Yapfast");
        let app_id = self.around.desktop().app_id();
        if !app_id.is_empty() {
            opts = opts.app_id(app_id);
        }
        opts
    }

    /// Reads what the desktop says of starting at sign-in and the links.
    pub(super) fn read_platform(&mut self) {
        let desktop = self.around.desktop();
        let root = self.client.root();
        let autostart = desktop.autostart().or_else(|| {
            if !self.around.has_window() {
                return None;
            }
            let opts = self.login_item_options();
            match rune::login_item::status_with(&opts) {
                rune::login_item::LoginItemStatus::Enabled => Some(Autostart::Window),
                rune::login_item::LoginItemStatus::Disabled => Some(Autostart::Off),
                _ => None,
            }
        });
        self.settings.platform = Platform {
            autostart,
            discord_links: desktop.discord_links(root),
        };
    }

    fn set_autostart(&mut self, mode: Autostart) {
        if self.around.desktop().autostart().is_some() {
            if let Err(error) = self.around.desktop().set_autostart(mode) {
                tracing::warn!(%error, "could not change starting at sign-in");
            }
        } else if self.around.has_window() {
            let mut opts = self.login_item_options();
            if mode == Autostart::Tray {
                opts = opts.arg("--background");
            }
            let res = match mode {
                Autostart::Off => rune::login_item::disable_with(&opts),
                Autostart::Window | Autostart::Tray => rune::login_item::enable_with(&opts),
            };
            if let Err(error) = res {
                tracing::warn!(%error, "could not change login item");
            }
        }
        self.read_platform();
    }

    pub(super) fn set_discord_links(&mut self, on: bool) {
        let root = self.client.root();
        if let Err(error) = self.around.desktop().set_discord_links(root, on) {
            tracing::warn!(%error, "could not change Discord's links");
        }
        self.read_platform();
    }
}

/// Notifications: desktop notifications, what they show, and on Windows
/// the taskbar's flash.
pub(super) fn notifications_page(w: &Window) -> El {
    let prefs = &w.prefs;
    let on = prefs.notifications;
    let rules = if cfg!(feature = "matrix") && linked(w) {
        tr("Each Discord server's notification settings and your Matrix notification rules decide")
    } else if cfg!(feature = "matrix") {
        tr("Your Matrix notification rules decide")
    } else {
        tr("Each Discord server's notification settings decide")
    };
    let more = i18n::fill(
        tr("{} which messages notify: usually DMs and mentions."),
        &[&rules],
    );
    let mut rows = vec![form::switch_with(
        w,
        "settings/notifications",
        Key::Notifications,
        Words {
            more: Some(&more),
            ..Words::default()
        },
        on,
        |w| {
            let on = !w.prefs.notifications;
            w.prefs.set_notifications(on);
        },
    )];
    if on {
        rows.push(form::switch(
            w,
            "settings/notification-text",
            Key::NotificationText,
            prefs.notification_text,
            |w| {
                let on = !w.prefs.notification_text;
                w.prefs.set_notification_text(on);
            },
        ));
    } else {
        rows.push(form::setting(
            w,
            "settings/notification-text",
            Key::NotificationText,
            Some(form::pill(w, prefs.notification_text)),
        ));
        rows.push(form::note(w, tr("Desktop notifications are off.")));
    }
    if cfg!(windows) {
        rows.push(flag_switch(w, "settings/flash-taskbar", Key::FlashTaskbar));
    }
    form::card(w, Card::Notifications, rows)
}

/// A switch kept under its `layout.json` key alone.
pub(super) fn flag_switch(w: &Window, id: &str, key: Key) -> El {
    let (name, default) = plain_flag(key).unwrap_or(("", false));
    form::switch(w, id, key, w.prefs.flag(name, default), move |w| {
        w.prefs.toggle(name, default);
    })
}

/// Window: the desktop's icons, the see-through window, and how Yapfast
/// starts and closes.
pub(super) fn window_page(w: &Window) -> El {
    col()
        .w_full()
        .gap(16.0)
        .child(super::themes::window_cards(w))
        .child(startup_card(w))
}

/// Starting with the computer (Discord's two startup switches, where the
/// desktop has a startup entry), closing to the tray, and a second
/// Yapfast.
fn startup_card(w: &Window) -> El {
    let platform = w.settings.platform;
    let mut rows = Vec::new();
    if let Some(start) = platform.autostart {
        let open = start != Autostart::Off;
        let minimized = start == Autostart::Tray;
        rows.push(form::switch(
            w,
            "settings/open-on-startup",
            Key::OpenOnStartup,
            open,
            move |w| {
                let open = w.settings.platform.autostart != Some(Autostart::Off);
                w.set_autostart(if open {
                    Autostart::Off
                } else {
                    Autostart::Window
                });
            },
        ));
        if open {
            rows.push(form::switch(
                w,
                "settings/start-minimized",
                Key::StartMinimized,
                minimized,
                |w| {
                    let minimized = w.settings.platform.autostart == Some(Autostart::Tray);
                    w.set_autostart(if minimized {
                        Autostart::Window
                    } else {
                        Autostart::Tray
                    });
                },
            ));
        } else {
            rows.push(form::setting(
                w,
                "settings/start-minimized",
                Key::StartMinimized,
                Some(form::pill(w, false)),
            ));
            rows.push(form::note(
                w,
                tr("Yapfast doesn't open when your computer starts."),
            ));
        }
    }
    let tray_hint = (!w.around.tray_available() && w.around.has_window()).then_some(tr(
        "No system tray is running, so closing the window quits Yapfast.",
    ));
    rows.push(form::switch_with(
        w,
        "settings/close-to-tray",
        Key::CloseToTray,
        Words {
            hint: tray_hint,
            ..Words::default()
        },
        w.prefs.close_to_tray,
        |w| {
            let on = !w.prefs.close_to_tray;
            w.prefs.set_close_to_tray(on);
        },
    ));
    rows.push(flag_switch(
        w,
        "settings/multiple-windows",
        Key::MultipleWindows,
    ));
    form::card(w, Card::Startup, rows)
}
