//! User Settings' pages for the desktop around the window: Notifications,
//! and Window's starting and closing (starting with the computer, closing
//! into the tray) and Discord's links. What the desktop says of starting
//! at sign-in and of the links is read as Settings opens, not each frame,
//! as it reads files.

use rune::{El, col, text};
use yapfast_core::{desktop::Autostart, i18n::tr};

use super::toggle_row;
use crate::{look::type_, window::Window};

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
    pub(crate) fn read_platform(&mut self) {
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
            discord_links: if self.around.has_window() {
                self.around.discord_links()
            } else {
                desktop.discord_links(root)
            },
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

    fn set_discord_links(&mut self, on: bool) {
        if self.around.has_window() {
            self.change_discord_links(on);
            return;
        }
        let root = self.client.root();
        if let Err(error) = self.around.desktop().set_discord_links(root, on) {
            tracing::warn!(%error, "could not change Discord's links");
        }
        self.read_platform();
    }
}

pub(super) fn notifications_page(w: &Window) -> El {
    let mut page = col().w_full().gap(12.0).child(toggle_row(
        w,
        "settings/notifications",
        tr("Show desktop notifications"),
        w.prefs.notifications,
        |w| {
            let on = !w.prefs.notifications;
            w.prefs.set_notifications(on);
        },
    ));
    if w.prefs.notifications {
        page = page.child(toggle_row(
            w,
            "settings/notification-text",
            tr("Show what messages say"),
            w.prefs.notification_text,
            |w| {
                let on = !w.prefs.notification_text;
                w.prefs.set_notification_text(on);
            },
        ));
    }
    page
}

pub(super) fn window_page(w: &Window) -> El {
    let platform = w.settings.platform;
    let mut page = col().w_full().gap(12.0);
    // Discord's two startup switches: the second only while the first is on.
    if let Some(start) = platform.autostart {
        let open = start != Autostart::Off;
        page = page.child(toggle_row(
            w,
            "settings/open-on-startup",
            tr("Automatically open Yapfast when your computer starts up"),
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
            page = page.child(toggle_row(
                w,
                "settings/start-minimized",
                tr("Start Yapfast minimized"),
                start == Autostart::Tray,
                |w| {
                    let minimized = w.settings.platform.autostart == Some(Autostart::Tray);
                    w.set_autostart(if minimized {
                        Autostart::Window
                    } else {
                        Autostart::Tray
                    });
                },
            ));
        }
    }
    page = page.child(toggle_row(
        w,
        "settings/close-to-tray",
        tr("Close to tray"),
        w.prefs.close_to_tray,
        |w| {
            let on = !w.prefs.close_to_tray;
            w.prefs.set_close_to_tray(on);
        },
    ));
    if let Some(on) = platform.discord_links {
        page = page.child(toggle_row(
            w,
            "settings/discord-links",
            tr("Open Discord links in Yapfast"),
            on,
            move |w| {
                let on = w.settings.platform.discord_links == Some(true);
                w.set_discord_links(!on);
            },
        ));
    }
    page.child(
        text(tr(
            "Without a system tray, closing the window quits Yapfast.",
        ))
        .font(type_::SMALL)
        .color(w.look.muted)
        .w_full()
        .wrap(),
    )
}
