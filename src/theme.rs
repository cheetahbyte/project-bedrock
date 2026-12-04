//! Obsidian's default theme resolved to concrete colours, its geometry, and the small widgets
//! every part of the shell shares.

use rune::color::hex;
use rune::{Color, Cursor, El, Family, Icon, TextStyle, el, icon};

/// Obsidian's palette. Names follow its CSS variables so values can be checked against them.
pub struct Palette {
    /// Tint over the macOS sidebar material; headless renders show it alone.
    pub sidebar_tint: Color,
    /// A chosen row of the sidebar.
    pub sidebar_selected: Color,
    pub bg_primary: Color,
    pub bg_secondary: Color,
    pub hover: Color,
    pub border: Color,
    pub divider: Color,
    pub divider_hover: Color,
    pub text: Color,
    pub text_muted: Color,
    pub text_faint: Color,
    pub text_accent: Color,
    pub accent: Color,
    pub tab_text: Color,
    pub tab_divider: Color,
    pub indent_guide: Color,
    pub code_bg: Color,
    pub graph_node: Color,
    pub graph_line: Color,
    pub graph_focused: Color,
    pub graph_unresolved: Color,
}

fn h(s: &str) -> Color {
    hex(s).expect("palette colours are valid hex")
}

pub fn palette(dark: bool) -> Palette {
    if dark {
        Palette {
            sidebar_tint: h("#1c1c1c80"),
            sidebar_selected: h("#ffffff1a"),
            bg_primary: h("#1c1c1c"),
            bg_secondary: h("#282828"),
            hover: h("#ffffff11"),
            border: h("#333333"),
            divider: h("#333333"),
            divider_hover: h("#8a5cf5"),
            text: h("#dadada"),
            text_muted: h("#b3b3b3"),
            text_faint: h("#666666"),
            text_accent: h("#a68af9"),
            accent: h("#8a5cf5"),
            tab_text: h("#666666"),
            tab_divider: h("#3f3f3f"),
            indent_guide: h("#ffffff1f"),
            code_bg: h("#232323"),
            graph_node: h("#b3b3b3"),
            graph_line: h("#3f3f3f"),
            graph_focused: h("#a68af9"),
            graph_unresolved: h("#666666"),
        }
    } else {
        Palette {
            sidebar_tint: h("#f6f6f699"),
            sidebar_selected: h("#00000014"),
            bg_primary: h("#ffffff"),
            bg_secondary: h("#f6f6f6"),
            hover: h("#00000011"),
            border: h("#e4e4e4"),
            divider: h("#e4e4e4"),
            divider_hover: h("#9873f7"),
            text: h("#222222"),
            text_muted: h("#5c5c5c"),
            text_faint: h("#ababab"),
            text_accent: h("#8a5cf5"),
            accent: h("#9873f7"),
            tab_text: h("#ababab"),
            tab_divider: h("#dadada"),
            indent_guide: h("#0000001f"),
            code_bg: h("#fafafa"),
            graph_node: h("#5c5c5c"),
            graph_line: h("#dadada"),
            graph_focused: h("#8a5cf5"),
            graph_unresolved: h("#ababab"),
        }
    }
}

// Geometry, in points, from Obsidian's stylesheet.
pub const HEADER_HEIGHT: f32 = 40.0; // tab bars, view headers, the sidebar's top
pub const TRAFFIC_LIGHTS: f32 = 80.0; // room the macOS window controls take
pub const LINE_WIDTH: f32 = 700.0; // readable line width of notes
pub const FILE_MARGIN: f32 = 32.0;
pub const FONT_TEXT: f32 = 16.0;

/// The system UI font (SF on macOS), as Obsidian's default stack resolves there.
const UI: Family = Family::Named("System Font");

/// UI text: 13 points (`--font-ui-small`) at a weight.
pub fn ui(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).family(UI)
}

/// Obsidian's `.clickable-icon`: a 16 point icon in a 28 × 24 box with rounded corners, muted at
/// rest and full colour with a fill under the pointer or while active.
pub fn icon_button(p: &Palette, key: impl Into<String>, glyph: &'static Icon, label: &str, active: bool) -> El {
    let b = el()
        .key(key)
        .size(28.0, 24.0)
        .radius(8.0)
        .center()
        .label(label)
        .help(label)
        .cursor(Cursor::Default)
        .hover_group()
        .hover_fill(p.hover);
    let ink = if active { p.text } else { p.text_muted };
    let b = if active { b.fill(p.hover) } else { b };
    b.child(icon(glyph, 16.0).color(ink).group_color(p.text).opacity(0.85))
}

/// A vertical divider the pointer drags, as Obsidian's resize handle: a 1 point line in a
/// 3 point grip that overlaps its neighbours and fills with the accent under the pointer.
pub fn grip(p: &Palette, key: impl Into<String>) -> El {
    el().key(key)
        .w(3.0)
        .h_full()
        .mx(-1.0)
        .paint_order(10)
        .justify_center()
        .cursor(Cursor::ResizeEw)
        .hover_fill(p.divider_hover)
        .child(el().w(1.0).h_full().fill(p.divider))
}
