//! Exact palette, type scale and metrics from the original `src/Theme.cs`.
//!
//! The C# app ran at 96 dpi and multiplied every metric by the monitor scale.
//! GPUI works in logical pixels, so the same numbers apply unchanged.

use gpui_kit::{px, Pixels};

pub const BG: u32 = 0x16181c; // 22, 24, 28
pub const SURFACE: u32 = 0x1c1f24; // 28, 31, 36
pub const SURFACE2: u32 = 0x22262d; // 34, 38, 45
pub const SURFACE3: u32 = 0x2b3038; // 43, 48, 56
pub const BORDER: u32 = 0x333942; // 51, 57, 66
pub const BORDER_SOFT: u32 = 0x292e36; // 41, 46, 54
pub const TEXT: u32 = 0xe6e9ee; // 230, 233, 238
pub const MUTED: u32 = 0x98a0ac; // 152, 160, 172
pub const FAINT: u32 = 0x6c7480; // 108, 116, 128
pub const ACCENT: u32 = 0x5b9dff; // 91, 157, 255
pub const ACCENT_DEEP: u32 = 0x2f68bf; // 47, 104, 191
pub const GREEN: u32 = 0x70ca84; // 112, 202, 132
pub const RED: u32 = 0xf06e6e; // 240, 110, 110
pub const YELLOW: u32 = 0xe2b85c; // 226, 184, 92
pub const PURPLE: u32 = 0xbe91f5; // 190, 145, 245
pub const CONSOLE_BG: u32 = 0x101215; // 16, 18, 21

pub const PRIMARY_HOVER: u32 = 0x7ab1ff; // 122, 177, 255
pub const PRIMARY_TEXT: u32 = 0x09111e; // 9, 17, 30
pub const DANGER_HOVER_FILL: u32 = 0x341b1e; // 52, 27, 30
pub const DANGER_HOVER_BORDER: u32 = 0x602e32; // 96, 46, 50
pub const SELECTION: u32 = 0x2e343f; // 46, 52, 63
pub const INCOMING_FILL: u32 = 0x4a2226; // 74, 34, 38
pub const INCOMING_HOVER: u32 = 0x602e32; // 96, 46, 50
pub const INCOMING_TEXT: u32 = 0xffcdcd; // 255, 205, 205
pub const CONSOLE_STDERR: u32 = 0xdeb6b6; // 222, 182, 182
pub const CONSOLE_CYAN: u32 = 0x78d2dc; // 120, 210, 220
pub const DONE_GREEN: u32 = 0x5a8c64; // 90, 140, 100
pub const CONFLICT_CURRENT_BG: u32 = 0x253143; // 37, 49, 67
pub const CONFLICT_INCOMING_BG: u32 = 0x3e2c30; // 62, 44, 48
pub const CONFLICT_BASE_BG: u32 = 0x252930; // 37, 41, 48

// ---- fonts (points converted to logical pixels: pt * 96 / 72) ----
pub const UI_FAMILY: &str = "Segoe UI";
pub const UI_SEMI_FAMILY: &str = "Segoe UI Semibold";
pub const MONO_FAMILY: &str = "Consolas";

pub const UI: Pixels = px(12.6667); // 9.5 pt
pub const UI_SMALL: Pixels = px(11.0); // 8.25 pt
pub const UI_SEMI: Pixels = px(12.0); // 9 pt
pub const UI_SEMI_SMALL: Pixels = px(11.0); // 8.25 pt
pub const UI_TITLE: Pixels = px(16.0); // 12 pt
pub const MONO: Pixels = px(13.0); // 9.75 pt
pub const MONO_SMALL: Pixels = px(12.0); // 9 pt
pub const TITLE_BIG: Pixels = px(26.6667); // 20 pt
pub const REPO_TITLE: Pixels = px(14.6667); // 11 pt
pub const PROMPT: Pixels = px(14.6667); // 11 pt
pub const MULTILINE_INPUT: Pixels = px(13.0); // 9.75 pt

// rich-text (RTF half-points)
pub const RTF_BODY: Pixels = px(13.3333); // fs20 = 10 pt
pub const HELP_H1: Pixels = px(20.0); // fs30
pub const HELP_H2: Pixels = px(16.0); // fs24
pub const HELP_BODY: Pixels = px(14.6667); // fs22
pub const HELP_SMALL: Pixels = px(13.3333); // fs20
pub const HELP_CODE: Pixels = px(12.6667); // fs19

/// Linear mix of two 0xRRGGBB colors, like `Theme.Mix`.
pub fn mix(a: u32, b: u32, t: f32) -> u32 {
    let t = t.clamp(0.0, 1.0);
    let ch = |shift: u32| {
        let av = ((a >> shift) & 0xff) as f32;
        let bv = ((b >> shift) & 0xff) as f32;
        (av + (bv - av) * t).round() as u32
    };
    (ch(16) << 16) | (ch(8) << 8) | ch(0)
}

/// `Color.FromArgb(alpha, c)` over an opaque background.
pub fn with_alpha_over(color: u32, alpha: u8, bg: u32) -> u32 {
    let a = alpha as f32 / 255.0;
    mix(bg, color, a)
}
