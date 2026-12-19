//! keep-yapfast-file
//!
//! The entries Yapfast left on this computer, before the project was renamed
//! Icebreak, which the first starts of Icebreak take over so nothing is
//! duplicated or left pointing at a program that is gone: the autostart entry,
//! and on Linux the AppImage's own desktop entry and icon. The data folder, the
//! environment and the rest are in `icebreak_core::legacy`. See
//! `docs/legacy.md`; delete this file and its callers to end the compatibility.

#[cfg(target_os = "linux")]
pub use linux::*;
#[cfg(windows)]
pub use windows::*;

#[cfg(target_os = "linux")]
mod linux {
    use std::path::{Path, PathBuf};

    /// The app ID of Yapfast's desktop and autostart entries and its icon.
    const APP_ID: &str = "io.github.yapfast.Yapfast";

    /// Where Yapfast's autostart entry was, in the config folder.
    pub fn autostart_entry(config: &Path) -> PathBuf {
        config.join("autostart").join(format!("{APP_ID}.desktop"))
    }

    /// Takes Yapfast's autostart entry away, as Icebreak's own has replaced it.
    pub fn remove_autostart(config: &Path) {
        let _ = std::fs::remove_file(autostart_entry(config));
    }

    /// `mimeapps.list`'s text with Yapfast's desktop entry named as `current`
    /// instead, or nothing when it names none: a person who had Icebreak's
    /// predecessor open `discord:` links still has it do so.
    pub fn retarget_desktop(text: &str, current: &str) -> Option<String> {
        let old = format!("{APP_ID}.desktop");
        text.contains(&old).then(|| text.replace(&old, current))
    }

    /// [`retarget_desktop`] for the file `list`, if it can be read.
    pub fn retarget_list(list: &Path, current: &str) -> Option<String> {
        retarget_desktop(&std::fs::read_to_string(list).ok()?, current)
    }

    /// Takes away the app-menu entry and icon an old AppImage wrote into `data`
    /// (`$XDG_DATA_HOME`), if its entry runs `image`: that AppImage is the one
    /// Icebreak is now, updated in place, and the entry would show it twice
    /// under the old name. One that runs another file is left to that file.
    pub fn remove_appimage_entry(data: &Path, image: &str) {
        let entry = data.join("applications").join(format!("{APP_ID}.desktop"));
        let Ok(text) = std::fs::read_to_string(&entry) else {
            return;
        };
        if text
            .lines()
            .any(|line| line.starts_with("Exec=") && line.contains(image))
        {
            let _ = std::fs::remove_file(&entry);
            let icon = data
                .join("icons/hicolor/scalable/apps")
                .join(format!("{APP_ID}.svg"));
            let _ = std::fs::remove_file(icon);
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_default_naming_the_old_entry_names_the_new_one() {
            let list = "[Default Applications]\nx-scheme-handler/discord=io.github.yapfast.Yapfast.desktop;\n";
            assert_eq!(
                retarget_desktop(list, "new.desktop").unwrap(),
                "[Default Applications]\nx-scheme-handler/discord=new.desktop;\n"
            );
            assert_eq!(
                retarget_desktop("[Default Applications]\n", "new.desktop"),
                None
            );
        }

        #[test]
        fn an_old_appimage_entry_goes_when_it_runs_this_appimage() {
            let data = tempfile::tempdir().unwrap();
            let entry = data.path().join(format!("applications/{APP_ID}.desktop"));
            let icon = data
                .path()
                .join(format!("icons/hicolor/scalable/apps/{APP_ID}.svg"));
            for file in [&entry, &icon] {
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, "x").unwrap();
            }
            std::fs::write(
                &entry,
                "[Desktop Entry]\nExec=\"/a/Yapfast.AppImage\" --open-link %u\n",
            )
            .unwrap();
            remove_appimage_entry(data.path(), "/b/Other.AppImage");
            assert!(
                entry.exists() && icon.exists(),
                "another AppImage's entry stays"
            );
            remove_appimage_entry(data.path(), "/a/Yapfast.AppImage");
            assert!(!entry.exists() && !icon.exists());
        }
    }
}

#[cfg(windows)]
mod windows {
    /// The name of Yapfast's value in the registry's Run key.
    pub const RUN_VALUE: &str = "Yapfast";
}
