//! The changes enabled plugins make to the window's own interface: buttons
//! at the foot of the server rail and in a conversation's header, rows added
//! to a menu and the built-in rows they hide, relabel or move, and the parts
//! of the window they hide.
//!
//! What they ask for is their manifests' `ui` sections, checked and merged by
//! `yapfast_core::plugins::ui`; this holds the result for the views to read,
//! taken again whenever the core says the plugins changed
//! (`Effect::Interface`). Without the `plugins` feature nothing changes.

#[cfg(feature = "plugins")]
mod dress;
#[cfg(feature = "plugins")]
mod on;

/// A part of the window a plugin may hide (`ui.hide_parts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    TimelineTyping,
    MessageReply,
    MessageReact,
    MessageMore,
    AccountIdentity,
    TimelineIntro,
    ComposerGif,
    ComposerSticker,
    ComposerEmoji,
    ComposerPlus,
    Rail,
    Sidebar,
    Header,
    AccountPanel,
    Members,
}

/// What the plugins changed of the interface; nothing in a build without them.
#[derive(Default)]
pub(crate) struct Look {
    #[cfg(feature = "plugins")]
    pub(super) overrides: Option<std::sync::Arc<yapfast_core::plugins::ui::UiOverrides>>,
    /// The development folders' stand-in slots, shown once.
    #[cfg(feature = "plugins")]
    pub(super) previewed: bool,
    /// The person's own look while the plugins' colours are over it.
    #[cfg(feature = "plugins")]
    worn: Option<dress::Worn>,
    /// How many times the plugins' asks were taken, to tell a look made from
    /// the last ones.
    #[cfg(feature = "plugins")]
    version: u64,
    /// The person's own look as the core last heard it.
    #[cfg(feature = "plugins")]
    told: Option<crate::look::Look>,
}

#[cfg(not(feature = "plugins"))]
mod off {
    use super::Part;
    use crate::view::menu::Row;
    use crate::window::Window;

    impl Window {
        pub(crate) fn plugin_hides(&self, _: Part) -> bool {
            false
        }
        pub(crate) fn plugin_rail_buttons(&self, _: f32) -> Vec<rune::El> {
            Vec::new()
        }
        pub(crate) fn plugin_header_buttons(&self) -> Vec<rune::El> {
            Vec::new()
        }
        pub(crate) fn plugin_edit_place_rows(
            &self,
            _: super::PlaceKind,
            _: &str,
            _: &mut Vec<Row>,
        ) {
        }
        pub(crate) fn plugin_edit_person_rows(&self, _: &str, _: bool, _: &mut Vec<Row>) {}
        pub(crate) fn plugin_menu_row(&mut self, _: &str) {}
        pub(crate) fn plugin_size(&self, _: super::Sized) -> Option<f32> {
            None
        }
        pub(crate) fn shown_chat(&self, chosen: crate::look::Chat) -> crate::look::Chat {
            chosen
        }
        pub(crate) fn sync_look(&mut self) -> bool {
            false
        }
    }
}

/// Which of the menus plugins name a place's menu is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PlaceKind {
    Folder,
    Category,
    Server,
    ServerHeader,
    Dm,
    GroupDm,
    Thread,
    Channel,
}

/// A size a plugin may set (`ui.sizes`), as the views name it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Sized {
    /// Messages' text.
    Text,
    SidebarWidth,
    MembersWidth,
    ChannelRow,
    MessageGap,
    GroupGap,
}
