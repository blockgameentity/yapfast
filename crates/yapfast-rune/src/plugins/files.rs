//! Native file dialogs for plugins (`files.save`, `files.open`, and
//! installing a local `.wasm` file), wired through `Pump` and `rfd`.

use yapfast_core::{
    application::plugins::{OpenAsk, SaveAsk, hold_opened},
    runtime::BackgroundRuntime,
};

use crate::pump::Inbound;

/// Open a save dialog for `ask`, write its bytes where chosen, and report
/// back via `Inbound::PluginSaved`. Only the filename ever returns to core.
pub(crate) fn pick_save(
    runtime: &BackgroundRuntime,
    send: impl Fn(Inbound) + Send + Sync + 'static,
    ask: SaveAsk,
) {
    runtime.spawn(async move {
        let title = format!("Save file from {}", ask.plugin_name);
        let picked = rfd::AsyncFileDialog::new()
            .set_title(&title)
            .set_file_name(&ask.name)
            .save_file()
            .await;
        let saved = match picked {
            None => Ok(None),
            Some(handle) => {
                let path = handle.path();
                match std::fs::write(path, &ask.bytes) {
                    Ok(()) => Ok(path.file_name().map(|n| n.to_string_lossy().into_owned())),
                    Err(error) => Err(error.to_string()),
                }
            }
        };
        send(Inbound::PluginSaved {
            plugin: ask.plugin,
            call: ask.call,
            saved,
        });
    });
}

/// Open a file picker for `ask`, copy the picked file into `ask.hold` within
/// `ask.max_bytes`, and report back via `Inbound::PluginOpened`.
pub(crate) fn pick_open(
    runtime: &BackgroundRuntime,
    send: impl Fn(Inbound) + Send + Sync + 'static,
    ask: OpenAsk,
) {
    runtime.spawn(async move {
        let title = ask.dialog_title();
        let mut dialog = rfd::AsyncFileDialog::new().set_title(&title);
        if !ask.extensions.is_empty() {
            let exts: Vec<&str> = ask.extensions.iter().map(String::as_str).collect();
            dialog = dialog.add_filter("Allowed files", &exts);
        }
        let picked = dialog.pick_file().await;
        let opened = match picked {
            None => Ok(None),
            Some(handle) => hold_opened(handle.path(), &ask.hold, ask.max_bytes).map(Some),
        };
        send(Inbound::PluginOpened {
            plugin: ask.plugin,
            call: ask.call,
            opened,
        });
    });
}

/// Open a file picker for a local `.wasm` plugin file.
pub(crate) fn pick_wasm(
    runtime: &BackgroundRuntime,
    send: impl Fn(Inbound) + Send + Sync + 'static,
) {
    runtime.spawn(async move {
        let picked = rfd::AsyncFileDialog::new()
            .set_title("Install plugin (.wasm)")
            .add_filter("WebAssembly plugin", &["wasm"])
            .pick_file()
            .await
            .map(|h| h.path().to_path_buf());
        if let Some(path) = picked {
            send(Inbound::PluginWasm(path));
        }
    });
}
