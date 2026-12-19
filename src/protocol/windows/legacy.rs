//! keep-yapfast-file
//!
//! What Yapfast registered in the registry for its links, taken over by
//! Icebreak: the note of who had `discord:` links before it claimed them, kept
//! under the old name's key, and the old `yapfast:` scheme's command, which
//! pointed at a program that is gone. See `docs/legacy.md`.

use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteKeyW};

use super::{
    BACKUP, HAD_COMMAND, HAD_URL_PROTOCOL, PREVIOUS_COMMAND, query_string, query_value, set_string,
    set_value, wide,
};

/// Where Yapfast kept who had `discord:` links before it.
const OLD_BACKUP: &str = r"Software\Yapfast\DiscordProtocol";
/// The old scheme's open command, which `refresh` points at this Icebreak.
const OLD_COMMAND: &str = r"Software\Classes\yapfast\shell\open\command";
/// The old program's file name, as a registered command names it.
const OLD_EXE: &str = "yapfast.exe";

/// Whether a registered command runs Yapfast's program.
pub(super) fn is_old_program(command: &str) -> bool {
    command.to_ascii_lowercase().contains(OLD_EXE)
}

/// Moves the note of who had `discord:` links to the key Icebreak reads, unless
/// it has one already, so giving the links back still works.
pub(super) fn adopt_backup() {
    if query_string(BACKUP, Some(HAD_COMMAND)).is_some() {
        return;
    }
    let Some(had) = query_string(OLD_BACKUP, Some(HAD_COMMAND)) else {
        return;
    };
    let _ = set_string(BACKUP, Some(HAD_COMMAND), &had);
    if let Some((previous, kind)) = query_value(OLD_BACKUP, Some(PREVIOUS_COMMAND)) {
        let _ = set_value(BACKUP, Some(PREVIOUS_COMMAND), &previous, kind);
    }
    if let Some(url) = query_string(OLD_BACKUP, Some(HAD_URL_PROTOCOL)) {
        let _ = set_string(BACKUP, Some(HAD_URL_PROTOCOL), &url);
    }
    // SAFETY: the NUL-terminated key path lives through the registry call.
    let _ = unsafe { RegDeleteKeyW(HKEY_CURRENT_USER, wide(OLD_BACKUP).as_ptr()) };
}

/// Points the old scheme's command at `ours`, if Yapfast registered one.
pub(super) fn repoint_scheme(ours: &str) {
    if query_string(OLD_COMMAND, None).is_some() {
        let _ = set_string(OLD_COMMAND, None, ours);
    }
}
