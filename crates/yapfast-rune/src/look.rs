//! The window's colours and type. The colours are the core's built-in
//! themes (`yapfast_core::theme`), the same ones yapfast-iced draws, read
//! into Rune's colours once at start; the type sizes follow yapfast-iced's.

use rune::{Color, TextStyle};
use yapfast_core::theme::{BUILT_IN, Colour, Theme};

/// The theme the window starts in until Appearance is ported.
const DEFAULT: &str = "bonfire";

/// The colours the views read.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    pub rail: Color,
    pub sidebar: Color,
    pub chat: Color,
    pub raised: Color,
    pub field: Color,
    pub hover: Color,
    pub active: Color,
    pub line: Color,
    pub text: Color,
    pub secondary: Color,
    pub muted: Color,
    pub faint: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub danger: Color,
    pub on_danger: Color,
    pub avatar: Color,
}

impl Look {
    pub fn of(theme: &Theme) -> Self {
        Self {
            rail: colour(theme.rail),
            sidebar: colour(theme.sidebar),
            chat: colour(theme.chat),
            raised: colour(theme.raised),
            field: colour(theme.field),
            hover: colour(theme.hover),
            active: colour(theme.active),
            line: colour(theme.line),
            text: colour(theme.text),
            secondary: colour(theme.secondary),
            muted: colour(theme.muted),
            faint: colour(theme.faint),
            accent: colour(theme.accent),
            on_accent: colour(theme.on_accent),
            danger: colour(theme.danger),
            on_danger: colour(theme.on_danger),
            avatar: colour(theme.avatar),
        }
    }
    pub fn from_id(id: Option<&str>) -> (&'static str, Self) {
        let wanted = id.unwrap_or(DEFAULT);
        let built_in = BUILT_IN
            .iter()
            .find(|built_in| built_in.id == wanted)
            .or_else(|| BUILT_IN.iter().find(|built_in| built_in.id == DEFAULT))
            .unwrap_or(&BUILT_IN[0]);
        (built_in.id, Self::of(&built_in.theme))
    }
}

impl Default for Look {
    fn default() -> Self {
        Self::from_id(None).1
    }
}

pub(crate) fn colour(colour: Colour) -> Color {
    Color::srgba_u8(colour.red(), colour.green(), colour.blue(), colour.alpha())
}

/// A name's colour as Discord gives it (`0xRRGGBB`).
pub fn rgb(rgb: u32) -> Color {
    Color::srgb(rgb)
}

/// Type sizes, as yapfast-iced's `fonts` sets them.
pub mod type_ {
    use super::TextStyle;

    pub const BODY: TextStyle = TextStyle::new(15.0, 400.0);
    pub const NAME: TextStyle = TextStyle::new(15.0, 600.0);
    pub const ROW: TextStyle = TextStyle::new(15.0, 500.0);
    pub const SMALL: TextStyle = TextStyle::new(12.0, 500.0);
    pub const HEADING: TextStyle = TextStyle::new(12.0, 600.0);
    pub const TITLE: TextStyle = TextStyle::new(16.0, 600.0);
    pub const HERO: TextStyle = TextStyle::new(24.0, 700.0);
}
