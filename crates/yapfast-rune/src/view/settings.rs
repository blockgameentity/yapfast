//! User Settings overlay (`Ctrl+,` or Account bar gear button).
//! Persists window preferences to `layout.json` via `Prefs` and dispatches
//! core preference and voice-device actions immediately.

use rune::{El, ScrollSpec, col, el, row, text};
use yapfast_core::{
    application::Action,
    i18n::{self, Language, tr},
    theme::BUILT_IN,
    voice,
};

use super::kit::{Kind, avatar, button, line, small_button};
use crate::{
    look::{Look, type_},
    window::Window,
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Section {
    #[default]
    Account,
    Appearance,
    Messages,
    Voice,
    Advanced,
}

impl Section {
    const ALL: [Self; 5] = [
        Self::Account,
        Self::Appearance,
        Self::Messages,
        Self::Voice,
        Self::Advanced,
    ];

    fn key(self) -> &'static str {
        match self {
            Self::Account => "account",
            Self::Appearance => "appearance",
            Self::Messages => "messages",
            Self::Voice => "voice",
            Self::Advanced => "advanced",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Account => tr("My Account"),
            Self::Appearance => tr("Appearance"),
            Self::Messages => tr("Messages"),
            Self::Voice => tr("Voice & Video"),
            Self::Advanced => tr("Advanced"),
        }
    }
}

#[derive(Default)]
pub struct SettingsUi {
    pub open: bool,
    pub section: Section,
}

impl Window {
    pub fn open_settings(&mut self) {
        self.settings.open = true;
        self.dispatch(Action::Voice(voice::Command::Devices));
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
    for section in Section::ALL {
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
                .on_press(move |w: &mut Window| w.settings.section = section)
                .child(
                    text(section.label())
                        .font(if active { type_::NAME } else { type_::ROW })
                        .color(if active { look.text } else { look.secondary })
                        .truncate(),
                ),
        );
    }

    let page = match w.settings.section {
        Section::Account => account_page(w),
        Section::Appearance => appearance_page(w),
        Section::Messages => messages_page(w),
        Section::Voice => voice_page(w),
        Section::Advanced => advanced_page(w),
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

fn toggle_row(w: &Window, key: &str, label: &str, on: bool, on_toggle: fn(&mut Window)) -> El {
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

fn account_page(w: &Window) -> El {
    let look = &w.look;
    let state = w.client.state();
    let name = state
        .account_name
        .clone()
        .or_else(|| state.account.clone())
        .unwrap_or_else(|| tr("Preview").to_owned());
    let detail = state.account.as_deref().unwrap_or("");

    let mut page = col().w_full().gap(12.0).child(
        row()
            .w_full()
            .padding(14.0)
            .gap(12.0)
            .items_center()
            .radius(8.0)
            .fill(look.raised)
            .child(avatar(
                w,
                state.account_avatar.as_deref(),
                &name,
                48.0,
                None,
                look.raised,
            ))
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .child(text(name).font(type_::TITLE).color(look.text).truncate())
                    .child(text(detail).font(type_::SMALL).color(look.muted).truncate()),
            )
            .child(button(
                look,
                "settings/signout",
                tr("Sign out"),
                Kind::Plain,
                Some(|w| {
                    w.settings.open = false;
                    w.dispatch(Action::Logout);
                }),
            )),
    );

    if state.discord_accounts.len() > 1 {
        let mut list = col().w_full().gap(6.0).child(
            text(tr("Switch Accounts"))
                .font(type_::HEADING)
                .color(look.muted),
        );
        for acct in &state.discord_accounts {
            let id = acct.id.clone();
            let active = state.discord_user.as_deref() == Some(acct.id.as_str());
            list = list.child(
                row()
                    .key(format!("settings/account/{}", acct.id))
                    .role("button")
                    .label(acct.label())
                    .focusable(true)
                    .w_full()
                    .px(12.0)
                    .py(8.0)
                    .items_center()
                    .radius(6.0)
                    .fill(if active { look.active } else { look.raised })
                    .hover(look.hover)
                    .on_press(move |w: &mut Window| {
                        w.dispatch(Action::SwitchDiscordAccount(id.clone()));
                    })
                    .child(text(acct.label()).font(type_::ROW).color(look.text)),
            );
        }
        page = page.child(list);
    }
    page
}

fn appearance_page(w: &Window) -> El {
    let look = &w.look;
    let active_theme = Look::from_id(w.prefs.theme.as_deref()).0;

    let mut themes = col()
        .w_full()
        .gap(6.0)
        .child(text(tr("Theme")).font(type_::HEADING).color(look.muted));
    for built_in in BUILT_IN {
        let id = built_in.id;
        let selected = id == active_theme;
        let sample = Look::of(&built_in.theme);
        themes = themes.child(
            row()
                .key(format!("settings/theme/{id}"))
                .role("button")
                .label(built_in.name)
                .focusable(true)
                .w_full()
                .px(12.0)
                .py(8.0)
                .gap(10.0)
                .items_center()
                .radius(8.0)
                .fill(if selected { look.active } else { look.raised })
                .hover(look.hover)
                .on_press(move |w: &mut Window| {
                    w.prefs.set_theme(id);
                    w.look = Look::from_id(Some(id)).1;
                })
                .child(el().size(18.0, 18.0).radius(9.0).fill(sample.chat))
                .child(el().size(18.0, 18.0).radius(9.0).fill(sample.accent))
                .child(
                    text(built_in.name)
                        .font(if selected { type_::NAME } else { type_::ROW })
                        .color(look.text)
                        .grow(1.0),
                ),
        );
    }

    let current_lang = w.prefs.interface_language.as_deref();
    let mut langs = col()
        .w_full()
        .gap(4.0)
        .child(text(tr("Language")).font(type_::HEADING).color(look.muted))
        .child(small_button(
            look,
            "settings/lang/default",
            tr("Default"),
            if current_lang.is_none() {
                Kind::Primary
            } else {
                Kind::Plain
            },
            |w| w.prefs.set_language(None),
        ));
    for lang in Language::offered() {
        let selected = current_lang == Some(lang.code())
            || (current_lang.is_none() && i18n::language() == lang);
        langs = langs.child(
            row()
                .key(format!("settings/lang/{}", lang.code()))
                .role("button")
                .label(lang.name())
                .focusable(true)
                .w_full()
                .px(10.0)
                .py(6.0)
                .items_center()
                .radius(6.0)
                .fill(if selected { look.active } else { look.raised })
                .hover(look.hover)
                .on_press(move |w: &mut Window| w.prefs.set_language(Some(lang)))
                .child(text(lang.name()).font(type_::ROW).color(look.text)),
        );
    }

    col()
        .w_full()
        .gap(16.0)
        .child(toggle_row(
            w,
            "settings/compact",
            tr("Compact"),
            w.prefs.message_display_compact,
            |w| {
                let next = !w.prefs.message_display_compact;
                w.prefs.set_compact(next);
            },
        ))
        .child(themes)
        .child(langs)
}

fn messages_page(w: &Window) -> El {
    col()
        .w_full()
        .gap(8.0)
        .child(toggle_row(
            w,
            "settings/reply-ping",
            "Mention author when replying by default",
            w.prefs.reply_ping,
            |w| {
                let next = !w.prefs.reply_ping;
                w.prefs.set_reply_ping(next);
                w.dispatch(Action::ReplyPing(next));
            },
        ))
        .child(toggle_row(
            w,
            "settings/strip-tracking",
            "Strip tracking parameters from links",
            w.prefs.strip_tracking,
            |w| {
                let next = !w.prefs.strip_tracking;
                w.prefs.set_strip_tracking(next);
                w.dispatch(Action::StripTracking(next));
            },
        ))
        .child(toggle_row(
            w,
            "settings/hide-blocked",
            "Hide blocked messages completely",
            w.prefs.hide_blocked,
            |w| {
                let next = !w.prefs.hide_blocked;
                w.prefs.set_hide_blocked(next);
                w.dispatch(Action::HideBlocked(next));
            },
        ))
        .child(toggle_row(
            w,
            "settings/hidden-channels",
            "Show hidden channels",
            w.prefs.show_hidden_channels,
            |w| {
                let next = !w.prefs.show_hidden_channels;
                w.prefs.set_show_hidden_channels(next);
                w.dispatch(Action::ShowHiddenChannels(next));
            },
        ))
        .child(toggle_row(
            w,
            "settings/sync-reads",
            "Sync read state with Discord",
            w.prefs.sync_discord_reads,
            |w| {
                let next = !w.prefs.sync_discord_reads;
                w.prefs.set_sync_discord_reads(next);
                w.dispatch(Action::SyncDiscordReads(next));
            },
        ))
}

fn voice_page(w: &Window) -> El {
    let look = &w.look;
    let voice = &w.client.state().voice;

    let device_list = |title: &str,
                       prefix: &str,
                       devices: &[voice::Device],
                       chosen: Option<&str>,
                       pick: fn(String) -> voice::Command| {
        let mut group = col()
            .w_full()
            .gap(4.0)
            .child(text(title).font(type_::HEADING).color(look.muted));
        if devices.is_empty() {
            group = group.child(
                text(tr("Default"))
                    .font(type_::ROW)
                    .color(look.secondary)
                    .padding(8.0),
            );
        } else {
            for dev in devices {
                let active = chosen == Some(dev.id.as_str());
                let id = dev.id.clone();
                group = group.child(
                    row()
                        .key(format!("settings/{prefix}/{}", dev.id))
                        .role("button")
                        .label(&dev.name)
                        .focusable(true)
                        .w_full()
                        .px(10.0)
                        .py(8.0)
                        .items_center()
                        .radius(6.0)
                        .fill(if active { look.active } else { look.raised })
                        .hover(look.hover)
                        .on_press(move |w: &mut Window| w.dispatch(Action::Voice(pick(id.clone()))))
                        .child(text(&dev.name).font(type_::ROW).color(look.text).truncate()),
                );
            }
        }
        group
    };

    col()
        .w_full()
        .gap(14.0)
        .child(device_list(
            "Input Device",
            "mic",
            &voice.microphones,
            voice.microphone.as_deref(),
            voice::Command::Microphone,
        ))
        .child(device_list(
            "Output Device",
            "speaker",
            &voice.speakers,
            voice.speaker.as_deref(),
            voice::Command::Speaker,
        ))
        .child(toggle_row(
            w,
            "settings/unmute-on-join",
            "Join calls unmuted",
            w.prefs.unmute_on_join,
            |w| {
                let next = !w.prefs.unmute_on_join;
                w.prefs.set_unmute_on_join(next);
            },
        ))
        .child(toggle_row(
            w,
            "settings/deafen-on-join",
            "Join calls deafened",
            w.prefs.deafen_on_join,
            |w| {
                let next = !w.prefs.deafen_on_join;
                w.prefs.set_deafen_on_join(next);
            },
        ))
}

fn advanced_page(w: &Window) -> El {
    let look = &w.look;
    let gpu_setting = !w.prefs.software_rendering;
    let renderer_note = if gpu_setting == w.gpu {
        if w.gpu {
            tr("Yapfast draws with the GPU, and with the CPU if no GPU starts.")
        } else {
            tr("Yapfast draws with the CPU.")
        }
    } else {
        tr("Takes effect when Yapfast starts again.")
    };
    col()
        .w_full()
        .gap(12.0)
        .child(toggle_row(
            w,
            "settings/gpu-rendering",
            tr("Render with the GPU"),
            gpu_setting,
            |w| {
                let software = !w.prefs.software_rendering;
                w.prefs.set_software_rendering(software);
            },
        ))
        .child(
            text(renderer_note)
                .font(type_::SMALL)
                .color(look.muted)
                .w_full()
                .wrap(),
        )
        .child(toggle_row(
            w,
            "settings/developer-mode",
            tr("Developer Mode"),
            w.prefs.developer_mode,
            |w| {
                let next = !w.prefs.developer_mode;
                w.prefs.set_developer_mode(next);
            },
        ))
        .child(
            text(format!("Yapfast (Rune) v{}", env!("CARGO_PKG_VERSION")))
                .font(type_::SMALL)
                .color(look.muted),
        )
}
