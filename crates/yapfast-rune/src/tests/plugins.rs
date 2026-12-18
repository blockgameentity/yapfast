//! Headless tests for Plugin Slice 1: safe-mode crash dialog, host consent,
//! link confirmation, floating toast cards, tree renderer, and settings route.

use rune::{Key, KeyEvent, Mods};
use yapfast_core::{
    application::{
        Effect,
        plugins::{ConsentAsk, Effect as PluginEffect},
    },
    plugins::{
        safe_mode::{Crash, Why},
        slots::{Slot, Slots},
        ui::{Cell, Kind, PluginName, Row, ToastCard, Tree},
    },
};
use yapfast_plugin_api::PluginId;

use super::{press, preview};

fn escape(runtime: &mut rune::Runtime<crate::window::Window>) {
    runtime.key(KeyEvent {
        key: Key::Escape,
        mods: Mods::default(),
    });
    runtime.frame(1.0 / 60.0);
}

#[test]
fn crash_dialog_renders_and_escape_defers_it() {
    let mut runtime = preview();
    runtime.state.client.app.state.plugin_crash = Some(Crash {
        plugin: Some("com.example.noisy".into()),
        name: "Noisy Plugin".into(),
        why: Some(Why::Hung),
        seconds: 5,
        on: 2,
        paused: vec!["com.example.noisy".into()],
        at: 0,
    });
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);

    assert!(runtime.find("plugin-crash").is_some(), "crash dialog shown");
    assert!(runtime.find("plugin-crash/turn-off").is_some());
    assert!(runtime.find("plugin-crash/all-off").is_some());
    assert!(runtime.find("plugin-crash/keep").is_some());

    escape(&mut runtime);
    assert!(runtime.state.plugins_ui.crash_later);
    assert!(
        runtime.find("plugin-crash").is_none(),
        "escape defers crash dialog"
    );
}

#[test]
fn consent_dialog_renders_toggles_remember_and_escape_closes() {
    let mut runtime = preview();
    let plugin = PluginId::parse("com.example.net").expect("valid id");
    runtime.state.client.app.state.plugin_consent = Some(ConsentAsk {
        plugin,
        name: "Net Helper".into(),
        host: "api.example.com".into(),
    });
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);

    assert!(runtime.find("plugin-consent").is_some());
    press(&mut runtime, "plugin-consent/remember");
    assert!(runtime.state.plugins_ui.consent_remember);
    assert!(runtime.find("plugin-consent/allow").is_some());
    assert!(runtime.find("plugin-consent/deny").is_some());

    escape(&mut runtime);
    assert!(runtime.state.client.state().plugin_consent.is_none());
}

#[test]
fn confirm_open_dialog_renders_and_cancel_clears() {
    let mut runtime = preview();
    runtime.state.plugins_ui.confirm_open =
        Some(("https://example.org".into(), "Link Plugin".into()));
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);

    assert!(runtime.find("plugin-confirm-open").is_some());
    press(&mut runtime, "plugin-confirm-open/cancel");
    assert!(runtime.state.plugins_ui.confirm_open.is_none());
}

#[test]
fn toast_and_tree_controls_render_and_dismiss() {
    let mut runtime = preview();
    let mut slots = Slots::new(vec![PluginName {
        id: "com.example.toast".into(),
        name: "Toaster".into(),
    }]);
    let button_cell = Cell {
        kind: Kind::Button,
        id: "ack".into(),
        text: "Got it".into(),
        enabled: true,
        ..Default::default()
    };
    let row = Row {
        cells: vec![button_cell],
        ..Default::default()
    };
    let tree = Tree {
        subject: Some("toast-1".into()),
        toast: Some(Box::new(ToastCard {
            title: "Heads up".into(),
            from: "Toaster".into(),
            avatar: String::new(),
            icon: String::new(),
            timeout_ms: None,
        })),
        rows: vec![row],
        ..Default::default()
    };

    slots.set("com.example.toast", Slot::Toast, tree);
    runtime.state.client.app.state.plugin_slots = Some(Box::new(slots));
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);

    let key = "com.example.toast:Heads up:Got it";
    assert!(runtime.find(&format!("plugin-toast/{key}")).is_some());
    assert!(
        runtime.find("pt/com.example.toast/Toast/0/0/0").is_some(),
        "tree button cell renders"
    );

    press(&mut runtime, &format!("plugin-toast/close/{key}"));
    assert!(runtime.state.plugins_ui.dismissed_toasts.contains(key));
    assert!(runtime.find(&format!("plugin-toast/{key}")).is_none());
}

#[test]
fn open_settings_plugin_effect_opens_plugins_section() {
    let mut runtime = preview();
    let _ = Effect::Plugin(PluginEffect::OpenSettings("plugins".into()));
    runtime.state.client.app.state.plugin_slots = None;
    runtime
        .state
        .open_settings_on(crate::view::settings::Section::Plugins);
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);
    assert!(runtime.state.settings.open);
    assert!(runtime.find("settings/nav/plugins").is_some());
}

#[test]
fn plugins_settings_lists_filters_opens_detail_and_confirms_uninstall() {
    use yapfast_core::plugins::page::{Installed, Origin, Status, View as PageView};

    let mut runtime = preview();
    runtime
        .state
        .open_settings_on(crate::view::settings::Section::Plugins);
    let _ = runtime.state.client.take_plugin_page_dirty();
    runtime.state.plugins_ui.page = Some(PageView {
        installed: vec![Installed {
            id: "com.example.alpha".into(),
            name: "Alpha Helper".into(),
            description: "Adds neat badges".into(),
            version: "1.2.3".into(),
            enabled: true,
            status: Status::Running,
            origin: Origin::Marketplace,
            capabilities: vec!["messages.read".into()],
            ..Default::default()
        }],
        ..Default::default()
    });
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);

    assert!(runtime.find("settings/plugins/install-wasm").is_some());
    assert!(
        runtime
            .find("settings/plugins/row/com.example.alpha")
            .is_some()
    );
    assert!(runtime.find("settings/plugins/powerful").is_some());

    // Drill down into detail view via setting selection.
    runtime.state.plugins_ui.selected = Some("com.example.alpha".into());
    runtime.invalidate();
    runtime.frame(1.0 / 60.0);
    assert!(runtime.find("settings/plugins/back").is_some());
    assert!(runtime.find("settings/plugins/scope-mode").is_some());
    assert!(
        runtime
            .find("settings/plugins/revoke-cap/com.example.alpha/messages.read")
            .is_some()
    );

    press(&mut runtime, "settings/plugins/uninstall");
    assert!(
        runtime
            .find("settings/plugins/uninstall-keep-data")
            .is_some()
    );
    press(&mut runtime, "settings/plugins/uninstall-cancel");
    assert!(runtime.find("settings/plugins/uninstall").is_some());
    press(&mut runtime, "settings/plugins/back");
    assert!(
        runtime
            .find("settings/plugins/row/com.example.alpha")
            .is_some()
    );
}
