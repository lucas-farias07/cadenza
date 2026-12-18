//! Colours, spacing and corners. The only place they are defined.

/// 0xRRGGBB colours. Green is for the status bar only; blue marks tabs and selection.
pub struct Palette {
    pub background: u32,
    pub pane: u32,
    pub border: u32,
    pub text: u32,
    pub text_muted: u32,
    pub selection: u32,
    pub accent: u32,
    pub error: u32,
    pub warning: u32,
    pub status_bg: u32,
    pub status_text: u32,
}

pub const DARK: Palette = Palette {
    background: 0x2B2E33,
    pane: 0x1E2024,
    border: 0x474C55,
    text: 0xE3E5E9,
    text_muted: 0x9AA0AA,
    selection: 0x2F4A70,
    accent: 0x4F8FE0,
    error: 0xE5534B,
    warning: 0xD9A441,
    status_bg: 0x2F7A50,
    status_text: 0xFFFFFF,
};

pub const LIGHT: Palette = Palette {
    background: 0xEEF0F3,
    pane: 0xFFFFFF,
    border: 0xB9BFC9,
    text: 0x1D222B,
    text_muted: 0x5C6573,
    selection: 0xCFE0F7,
    accent: 0x2C5C9A,
    error: 0xC62828,
    warning: 0xB26A00,
    status_bg: 0x2A7048,
    status_text: 0xFFFFFF,
};

pub const BORDER_WIDTH: f32 = 1.0;
pub const CORNER: f32 = 2.0;
pub const TAB_MARKER: f32 = 2.0;
pub const PAD_X: f32 = 6.0;
pub const PAD_Y: f32 = 3.0;
pub const GAP: f32 = 14.0;
pub const GAP_TIGHT: f32 = 4.0;
pub const PAD_WIDE: f32 = 8.0;
pub const ICON_SIZE: f32 = 14.0;
pub const TREE_INDENT: f32 = 10.0;
pub const LINE_NUMBER_WIDTH: f32 = 18.0;
pub const CODE_GAP: f32 = 12.0;
pub const FONT_SIZE_SMALL: f32 = 11.0;
pub const FONT_SIZE_SAMPLE: f32 = 14.0;
pub const LEFT_PANE_WIDTH: f32 = 170.0;
pub const BOTTOM_PANEL_HEIGHT: f32 = 90.0;
pub const FONT_SIZE_UI: f32 = 12.0;
pub const FONT_SIZE_CODE: f32 = 13.0;
pub const MAIN_WINDOW: (f32, f32) = (1100.0, 700.0);
pub const FONT_CHECK_WINDOW: (f32, f32) = (1000.0, 900.0);
pub const SETTINGS_LABEL_WIDTH: f32 = 220.0;
pub const SETTINGS_FIELD_WIDTH: f32 = 260.0;
pub const MENU_MIN_WIDTH: f32 = 220.0;
