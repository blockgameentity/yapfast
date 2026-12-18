//! User Settings overlay (`Ctrl+,` or Account bar gear button).
//! Persists window preferences to `layout.json` via `Prefs` and dispatches
//! core preference and voice-device actions immediately.

mod about;
mod desktop;
mod keybinds;
mod pages;
#[cfg(feature = "plugins")]
mod plugins;
mod sounds;
mod voice;

use rune::{El, ScrollSpec, col, el, row, text};
use yapfast_core::{application::Action, i18n::tr};

use super::kit::{Kind, button, line};
use crate::{look::type_, window::Window};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Section {
    #[default]
    Account,
    Appearance,
    Messages,
    Notifications,
    Sounds,
    Voice,
    Keybinds,
    StreamerMode,
    Window,
    #[cfg(feature = "plugins")]
    Plugins,
    Advanced,
    About,
}

impl Section {
    const ALL: &[Self] = &[
        Self::Account,
        Self::Appearance,
        Self::Messages,
        Self::Notifications,
        Self::Sounds,
        Self::Voice,
        Self::Keybinds,
        Self::StreamerMode,
        Self::Window,
        #[cfg(feature = "plugins")]
        Self::Plugins,
        Self::Advanced,
        Self::About,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::Appearance => "appearance",
            Self::Messages => "messages",
            Self::Notifications => "notifications",
            Self::Sounds => "sounds",
            Self::Window => "window",
            Self::Keybinds => "keybinds",
            Self::StreamerMode => "streamer-mode",
            Self::Voice => "voice",
            #[cfg(feature = "plugins")]
            Self::Plugins => "plugins",
            Self::Advanced => "advanced",
            Self::About => "about",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Account => tr("My Account"),
            Self::Appearance => tr("Appearance"),
            Self::Messages => tr("Messages"),
            Self::Notifications => tr("Notifications"),
            Self::Sounds => tr("Sounds"),
            Self::Window => tr("Window"),
            Self::Keybinds => tr("Keybinds"),
            Self::StreamerMode => tr("Streamer Mode"),
            Self::Voice => tr("Voice & Video"),
            #[cfg(feature = "plugins")]
            Self::Plugins => tr("Plugins"),
            Self::Advanced => tr("Advanced"),
            Self::About => tr("About"),
        }
    }
}

#[derive(Default)]
pub struct SettingsUi {
    pub open: bool,
    pub section: Section,
    pub platform: desktop::Platform,
}

impl Window {
    pub fn open_settings(&mut self) {
        self.settings.open = true;
        self.read_platform();
        self.dispatch(Action::Voice(yapfast_core::voice::Command::Devices));
    }

    /// Settings, open on `section`, as a notification of a release opens
    /// About.
    pub fn open_settings_on(&mut self, section: Section) {
        self.open_settings();
        self.settings.section = section;
        #[cfg(feature = "plugins")]
        if section == Section::Plugins {
            self.open_plugin_page();
        }
    }

    pub fn toggle_settings(&mut self) {
        if self.settings.open {
            self.settings.open = false;
        } else {
            self.open_settings();
        }
    }
}

pub fn view(w: &Window) -> El {
    let look = &w.look;
    let mut nav = col()
        .w(220.0)
        .h_full()
        .padding(12.0)
        .gap(4.0)
        .fill(look.rail);
    for &section in Section::ALL {
        let active = w.settings.section == section;
        nav = nav.child(
            row()
                .key(format!("settings/nav/{}", section.key()))
                .role("button")
                .label(section.label())
                .focusable(true)
                .w_full()
                .h(34.0)
                .px(10.0)
                .items_center()
                .radius(6.0)
                .fill(if active { look.active } else { look.rail })
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.settings.section = section;
                    #[cfg(feature = "plugins")]
                    if section == Section::Plugins {
                        w.open_plugin_page();
                    }
                })
                .child(
                    text(section.label())
                        .font(if active { type_::NAME } else { type_::ROW })
                        .color(if active { look.text } else { look.secondary })
                        .truncate(),
                ),
        );
    }
    if let Some(notice) = about::update_notice(w) {
        nav = nav.child(el().h(8.0)).child(notice);
    }

    let page = match w.settings.section {
        Section::Account => pages::account_page(w),
        Section::Appearance => pages::appearance_page(w),
        Section::Messages => pages::messages_page(w),
        Section::Notifications => desktop::notifications_page(w),
        Section::Sounds => sounds::sounds_page(w),
        Section::Voice => voice::voice_page(w),
        Section::Window => desktop::window_page(w),
        Section::Keybinds => keybinds::keybinds_page(w),
        Section::StreamerMode => sounds::streamer_page(w),
        #[cfg(feature = "plugins")]
        Section::Plugins => plugins::plugins_page(w),
        Section::Advanced => voice::advanced_page(w),
        Section::About => about::about_page(w),
    };

    let right = col()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .min_h(0.0)
        .fill(look.chat)
        .child(
            row()
                .w_full()
                .h(52.0)
                .px(20.0)
                .items_center()
                .child(
                    text(w.settings.section.label())
                        .font(type_::TITLE)
                        .color(look.text)
                        .grow(1.0),
                )
                .child(button(
                    look,
                    "settings/close",
                    tr("Close"),
                    Kind::Plain,
                    Some(|w| w.settings.open = false),
                )),
        )
        .child(line(look))
        .child(
            col()
                .key("settings/body")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .scroll(ScrollSpec {
                    stick_bottom: false,
                })
                .child(col().w_full().padding(20.0).gap(14.0).child(page)),
        );

    let card = row()
        .key("settings")
        .w(820.0)
        .h(620.0)
        .radius(12.0)
        .fill(look.chat)
        .child(nav)
        .child(right);

    col()
        .key("settings/backdrop")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .fill(look.rail.alpha(0.75))
        .center()
        .child(card)
}

pub(super) fn toggle_row(
    w: &Window,
    key: &str,
    label: &str,
    on: bool,
    on_toggle: impl Fn(&mut Window) + 'static,
) -> El {
    let look = &w.look;
    row()
        .key(key)
        .role("button")
        .label(label)
        .focusable(true)
        .w_full()
        .px(12.0)
        .py(10.0)
        .gap(12.0)
        .items_center()
        .radius(8.0)
        .fill(look.raised)
        .hover(look.hover)
        .on_press(on_toggle)
        .child(
            text(label)
                .font(type_::ROW)
                .color(look.text)
                .grow(1.0)
                .wrap(),
        )
        .child(
            el().px(10.0)
                .py(4.0)
                .radius(12.0)
                .fill(if on { look.accent } else { look.sidebar })
                .child(
                    text(if on { "ON" } else { "OFF" })
                        .font(type_::SMALL)
                        .color(if on { look.on_accent } else { look.muted }),
                ),
        )
}
