//! What the window asks of the desktop beyond iced. The toolkit-neutral
//! parts, and their types, are `yapfast_core::desktop`'s; here are the ones
//! that act on iced's window: bringing it forward, blurring behind it, its
//! taskbar count and icon, and where it and the pointer are.

use std::{path::Path, sync::Arc};

pub use yapfast_core::desktop::Nothing;
pub use yapfast_core::desktop::{
    ABOUT, Autostart, ColorSchemes, Drag, Heard, IconChoice, IconTarget, Notifier, Offered,
    PasteReader, Tell, Toggled, Tray, TrayChoice, UpdateChoices, UpdateStatus, Updates,
    UpdatesShown,
};

/// Where the pointer is over the window, asked of the platform while files
/// hover over it where winit says nothing of where (X11 and Windows): in
/// the desktop's logical pixels, as [`Drag::Moved`].
pub trait PointerAt: Send + Sync {
    fn at(&self) -> Option<(f64, f64)>;
}

/// The desktop's parts that act on the window, beside the neutral ones,
/// which the root crate fills in.
pub trait Desktop: yapfast_core::desktop::Desktop {
    /// Brings a shown window forward with a later start's token.
    fn activate(&self, _window: &dyn iced::window::Window, _token: &str) {}
    /// Asks the desktop to blur what's behind the see-through `window`, with
    /// Windows' material `backdrop`, or with none to stop; `fresh` is a
    /// window just made. Whether the desktop blurs it, as far as it says;
    /// none where it can't say.
    fn blur_behind(
        &self,
        _window: &dyn iced::window::Window,
        _backdrop: Option<crate::see_through::Backdrop>,
        _fresh: bool,
    ) -> Option<bool> {
        Some(false)
    }
    /// Updates the notification count on the window's taskbar icon on Windows.
    #[cfg(windows)]
    fn taskbar_unread(&self, _window: &dyn iced::window::Window, _unread: u8) {}
    /// Asks where the pointer is over `window`, whose physical pixels are
    /// `scale` of its logical ones; none where the platform says itself
    /// (Wayland) or won't.
    fn pointer(
        &self,
        _window: &dyn iced::window::Window,
        _scale: f64,
    ) -> Option<Box<dyn PointerAt>> {
        None
    }
    /// The scale of the display `window` is on, where the window's own may
    /// not be it: Windows, where a compatibility setting, HIGHDPIAWARE,
    /// holds the window to the primary display's density on every display
    /// and sends no change of scale, while each monitor still names its
    /// own. None elsewhere, as a Wayland monitor names only a whole scale
    /// and the window has its fractional one.
    fn monitor_scale(&self, _window: &dyn iced::window::Window) -> Option<f32> {
        None
    }
    /// Where `window`'s frame is on the desktop, its top left corner in
    /// the desktop's pixels, while it's neither maximized, minimized nor
    /// full screen. None where the place isn't kept: Wayland doesn't say
    /// it, and on X11 a monitor gone since could leave the next window off
    /// screen, so only Windows, which tells where the monitors are, does.
    fn window_place(&self, _window: &dyn iced::window::Window) -> Option<[i32; 2]> {
        None
    }
    /// Puts a window not yet shown at `at`, as [`Desktop::window_place`]
    /// gave it, unless its title bar would show on no monitor then, as
    /// after one was unplugged; and shrinks it to the work area of the
    /// monitor it's on if it no longer fits there.
    fn put_window(&self, _window: &dyn iced::window::Window, _at: [i32; 2]) {}
    /// Windows has separate native icons for the title bar and taskbar.
    fn set_window_icon(
        &self,
        _window: &dyn iced::window::Window,
        _root: &Path,
        _choice: &IconChoice,
        _unread: u8,
    ) {
    }
}

/// A build without the root crate's modules does nothing with the window
/// either.
impl Desktop for Nothing {}

/// The root crate's desktop, set once as the window opens.
static DESKTOP: std::sync::OnceLock<Arc<dyn Desktop>> = std::sync::OnceLock::new();

pub(crate) fn install(desktop: Arc<dyn Desktop>) {
    DESKTOP.set(desktop).ok();
}

/// The desktop's parts, or [`Nothing`].
pub(crate) fn desktop() -> &'static dyn Desktop {
    match DESKTOP.get() {
        Some(desktop) => desktop.as_ref(),
        None => &Nothing,
    }
}
