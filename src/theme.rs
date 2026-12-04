//! Palette, type scale and metrics from the original `src/Theme.cs`.
//!
//! The C# app ran at 96 dpi and multiplied every metric by the monitor scale.
//! GPUI works in logical pixels, so the same numbers apply unchanged.
//!
//! Colours are read through the `c_*` accessors instead of compile-time
//! constants so the settings window can switch themes at runtime.

use std::sync::{OnceLock, RwLock};

use gpui_kit::{px, Pixels};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeKind {
    Default,
    FreezingWhite,
    Blackout,
    Custom,
}

impl ThemeKind {
    pub const ALL: [ThemeKind; 4] = [
        ThemeKind::Default,
        ThemeKind::FreezingWhite,
        ThemeKind::Blackout,
        ThemeKind::Custom,
    ];

    pub fn key(self) -> &'static str {
        match self {
            ThemeKind::Default => "default",
            ThemeKind::FreezingWhite => "freezing-white",
            ThemeKind::Blackout => "blackout",
            ThemeKind::Custom => "custom",
        }
    }

    pub fn from_key(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "default" | "dark" => Some(ThemeKind::Default),
            "freezing-white" | "freezing_white" | "freezingwhite" | "light" => {
                Some(ThemeKind::FreezingWhite)
            }
            "blackout" | "black" => Some(ThemeKind::Blackout),
            "custom" => Some(ThemeKind::Custom),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeKind::Default => "Default",
            ThemeKind::FreezingWhite => "Freezing White",
            ThemeKind::Blackout => "Blackout",
            ThemeKind::Custom => "Custom",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ThemeKind::Default => "The original dark palette.",
            ThemeKind::FreezingWhite => "Bright, icy light theme.",
            ThemeKind::Blackout => "Pure black, low glow.",
            ThemeKind::Custom => "Pick every palette colour yourself.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Palette {
    pub bg: u32,
    pub surface: u32,
    pub surface2: u32,
    pub surface3: u32,
    pub border: u32,
    pub border_soft: u32,
    pub text: u32,
    pub muted: u32,
    pub faint: u32,
    pub accent: u32,
    pub accent_deep: u32,
    pub green: u32,
    pub red: u32,
    pub yellow: u32,
    pub purple: u32,
    pub console_bg: u32,
    pub primary_hover: u32,
    pub primary_text: u32,
    pub danger_hover_fill: u32,
    pub danger_hover_border: u32,
    pub selection: u32,
    pub incoming_fill: u32,
    pub incoming_hover: u32,
    pub incoming_text: u32,
    pub console_stderr: u32,
    pub console_cyan: u32,
    pub done_green: u32,
    pub conflict_current_bg: u32,
    pub conflict_incoming_bg: u32,
    pub conflict_base_bg: u32,
}

impl Default for Palette {
    fn default() -> Self {
        Self::DEFAULT
    }
}

impl Palette {
    pub const DEFAULT: Palette = Palette {
        bg: 0x16181c,
        surface: 0x1c1f24,
        surface2: 0x22262d,
        surface3: 0x2b3038,
        border: 0x333942,
        border_soft: 0x292e36,
        text: 0xe6e9ee,
        muted: 0x98a0ac,
        faint: 0x6c7480,
        accent: 0x5b9dff,
        accent_deep: 0x2f68bf,
        green: 0x70ca84,
        red: 0xf06e6e,
        yellow: 0xe2b85c,
        purple: 0xbe91f5,
        console_bg: 0x101215,
        primary_hover: 0x7ab1ff,
        primary_text: 0x09111e,
        danger_hover_fill: 0x341b1e,
        danger_hover_border: 0x602e32,
        selection: 0x2e343f,
        incoming_fill: 0x4a2226,
        incoming_hover: 0x602e32,
        incoming_text: 0xffcdcd,
        console_stderr: 0xdeb6b6,
        console_cyan: 0x78d2dc,
        done_green: 0x5a8c64,
        conflict_current_bg: 0x253143,
        conflict_incoming_bg: 0x3e2c30,
        conflict_base_bg: 0x252930,
    };

    pub const FREEZING_WHITE: Palette = Palette {
        bg: 0xf4f8fd,
        surface: 0xffffff,
        surface2: 0xe9f0f8,
        surface3: 0xdde7f2,
        border: 0xc5d2e0,
        border_soft: 0xd9e3ee,
        text: 0x17212b,
        muted: 0x526274,
        faint: 0x7b8897,
        accent: 0x2d6fca,
        accent_deep: 0x1d4f97,
        green: 0x2f7d46,
        red: 0xc23b32,
        yellow: 0x9a6a00,
        purple: 0x7446b8,
        console_bg: 0xeef3f8,
        primary_hover: 0x4a87dc,
        primary_text: 0xffffff,
        danger_hover_fill: 0xfbe4e2,
        danger_hover_border: 0xe6aaa4,
        selection: 0xd5e4f6,
        incoming_fill: 0xfbe1df,
        incoming_hover: 0xf4c3bf,
        incoming_text: 0x8a1f1a,
        console_stderr: 0x9b2f2f,
        console_cyan: 0x0b6f7b,
        done_green: 0x3f7f50,
        conflict_current_bg: 0xdceafa,
        conflict_incoming_bg: 0xfae1df,
        conflict_base_bg: 0xedf1f5,
    };

    pub const BLACKOUT: Palette = Palette {
        bg: 0x000000,
        surface: 0x070809,
        surface2: 0x0e1012,
        surface3: 0x16191c,
        border: 0x24272b,
        border_soft: 0x181b1e,
        text: 0xe6e9ee,
        muted: 0x8b929c,
        faint: 0x5c636d,
        accent: 0x5b9dff,
        accent_deep: 0x2a5fae,
        green: 0x70ca84,
        red: 0xf06e6e,
        yellow: 0xe2b85c,
        purple: 0xbe91f5,
        console_bg: 0x000000,
        primary_hover: 0x7ab1ff,
        primary_text: 0x09111e,
        danger_hover_fill: 0x2a1618,
        danger_hover_border: 0x55292d,
        selection: 0x1d232b,
        incoming_fill: 0x3b1b1e,
        incoming_hover: 0x52262a,
        incoming_text: 0xffcdcd,
        console_stderr: 0xdeb6b6,
        console_cyan: 0x78d2dc,
        done_green: 0x5a8c64,
        conflict_current_bg: 0x18222f,
        conflict_incoming_bg: 0x2f2023,
        conflict_base_bg: 0x171a1e,
    };

    pub fn for_theme(kind: ThemeKind, custom: Palette) -> Palette {
        match kind {
            ThemeKind::Default => Palette::DEFAULT,
            ThemeKind::FreezingWhite => Palette::FREEZING_WHITE,
            ThemeKind::Blackout => Palette::BLACKOUT,
            ThemeKind::Custom => custom,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeRole {
    Bg,
    Surface,
    Surface2,
    Surface3,
    Border,
    BorderSoft,
    Text,
    Muted,
    Faint,
    Accent,
    AccentDeep,
    Green,
    Red,
    Yellow,
    Purple,
    ConsoleBg,
    PrimaryHover,
    PrimaryText,
    DangerHoverFill,
    DangerHoverBorder,
    Selection,
    IncomingFill,
    IncomingHover,
    IncomingText,
    ConsoleStderr,
    ConsoleCyan,
    DoneGreen,
    ConflictCurrentBg,
    ConflictIncomingBg,
    ConflictBaseBg,
}

impl ThemeRole {
    pub const ALL: &'static [ThemeRole] = &[
        ThemeRole::Bg,
        ThemeRole::Surface,
        ThemeRole::Surface2,
        ThemeRole::Surface3,
        ThemeRole::Border,
        ThemeRole::BorderSoft,
        ThemeRole::Text,
        ThemeRole::Muted,
        ThemeRole::Faint,
        ThemeRole::Accent,
        ThemeRole::AccentDeep,
        ThemeRole::Green,
        ThemeRole::Red,
        ThemeRole::Yellow,
        ThemeRole::Purple,
        ThemeRole::ConsoleBg,
        ThemeRole::PrimaryHover,
        ThemeRole::PrimaryText,
        ThemeRole::DangerHoverFill,
        ThemeRole::DangerHoverBorder,
        ThemeRole::Selection,
        ThemeRole::IncomingFill,
        ThemeRole::IncomingHover,
        ThemeRole::IncomingText,
        ThemeRole::ConsoleStderr,
        ThemeRole::ConsoleCyan,
        ThemeRole::DoneGreen,
        ThemeRole::ConflictCurrentBg,
        ThemeRole::ConflictIncomingBg,
        ThemeRole::ConflictBaseBg,
    ];

    pub fn key(self) -> &'static str {
        match self {
            ThemeRole::Bg => "bg",
            ThemeRole::Surface => "surface",
            ThemeRole::Surface2 => "surface2",
            ThemeRole::Surface3 => "surface3",
            ThemeRole::Border => "border",
            ThemeRole::BorderSoft => "border_soft",
            ThemeRole::Text => "text",
            ThemeRole::Muted => "muted",
            ThemeRole::Faint => "faint",
            ThemeRole::Accent => "accent",
            ThemeRole::AccentDeep => "accent_deep",
            ThemeRole::Green => "green",
            ThemeRole::Red => "red",
            ThemeRole::Yellow => "yellow",
            ThemeRole::Purple => "purple",
            ThemeRole::ConsoleBg => "console_bg",
            ThemeRole::PrimaryHover => "primary_hover",
            ThemeRole::PrimaryText => "primary_text",
            ThemeRole::DangerHoverFill => "danger_hover_fill",
            ThemeRole::DangerHoverBorder => "danger_hover_border",
            ThemeRole::Selection => "selection",
            ThemeRole::IncomingFill => "incoming_fill",
            ThemeRole::IncomingHover => "incoming_hover",
            ThemeRole::IncomingText => "incoming_text",
            ThemeRole::ConsoleStderr => "console_stderr",
            ThemeRole::ConsoleCyan => "console_cyan",
            ThemeRole::DoneGreen => "done_green",
            ThemeRole::ConflictCurrentBg => "conflict_current_bg",
            ThemeRole::ConflictIncomingBg => "conflict_incoming_bg",
            ThemeRole::ConflictBaseBg => "conflict_base_bg",
        }
    }

    pub fn from_key(value: &str) -> Option<Self> {
        ThemeRole::ALL.iter().copied().find(|role| role.key() == value)
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeRole::Bg => "Background",
            ThemeRole::Surface => "Surface",
            ThemeRole::Surface2 => "Surface 2",
            ThemeRole::Surface3 => "Surface 3",
            ThemeRole::Border => "Border",
            ThemeRole::BorderSoft => "Soft border",
            ThemeRole::Text => "Text",
            ThemeRole::Muted => "Muted text",
            ThemeRole::Faint => "Faint text",
            ThemeRole::Accent => "Accent",
            ThemeRole::AccentDeep => "Accent (deep)",
            ThemeRole::Green => "Green",
            ThemeRole::Red => "Red",
            ThemeRole::Yellow => "Yellow",
            ThemeRole::Purple => "Purple",
            ThemeRole::ConsoleBg => "Console background",
            ThemeRole::PrimaryHover => "Primary hover",
            ThemeRole::PrimaryText => "Primary text",
            ThemeRole::DangerHoverFill => "Danger hover fill",
            ThemeRole::DangerHoverBorder => "Danger hover border",
            ThemeRole::Selection => "Selection",
            ThemeRole::IncomingFill => "Incoming fill",
            ThemeRole::IncomingHover => "Incoming hover",
            ThemeRole::IncomingText => "Incoming text",
            ThemeRole::ConsoleStderr => "Console stderr",
            ThemeRole::ConsoleCyan => "Console cyan",
            ThemeRole::DoneGreen => "Done green",
            ThemeRole::ConflictCurrentBg => "Conflict: current",
            ThemeRole::ConflictIncomingBg => "Conflict: incoming",
            ThemeRole::ConflictBaseBg => "Conflict: base",
        }
    }

    pub fn get(self, palette: &Palette) -> u32 {
        match self {
            ThemeRole::Bg => palette.bg,
            ThemeRole::Surface => palette.surface,
            ThemeRole::Surface2 => palette.surface2,
            ThemeRole::Surface3 => palette.surface3,
            ThemeRole::Border => palette.border,
            ThemeRole::BorderSoft => palette.border_soft,
            ThemeRole::Text => palette.text,
            ThemeRole::Muted => palette.muted,
            ThemeRole::Faint => palette.faint,
            ThemeRole::Accent => palette.accent,
            ThemeRole::AccentDeep => palette.accent_deep,
            ThemeRole::Green => palette.green,
            ThemeRole::Red => palette.red,
            ThemeRole::Yellow => palette.yellow,
            ThemeRole::Purple => palette.purple,
            ThemeRole::ConsoleBg => palette.console_bg,
            ThemeRole::PrimaryHover => palette.primary_hover,
            ThemeRole::PrimaryText => palette.primary_text,
            ThemeRole::DangerHoverFill => palette.danger_hover_fill,
            ThemeRole::DangerHoverBorder => palette.danger_hover_border,
            ThemeRole::Selection => palette.selection,
            ThemeRole::IncomingFill => palette.incoming_fill,
            ThemeRole::IncomingHover => palette.incoming_hover,
            ThemeRole::IncomingText => palette.incoming_text,
            ThemeRole::ConsoleStderr => palette.console_stderr,
            ThemeRole::ConsoleCyan => palette.console_cyan,
            ThemeRole::DoneGreen => palette.done_green,
            ThemeRole::ConflictCurrentBg => palette.conflict_current_bg,
            ThemeRole::ConflictIncomingBg => palette.conflict_incoming_bg,
            ThemeRole::ConflictBaseBg => palette.conflict_base_bg,
        }
    }

    pub fn set(self, palette: &mut Palette, color: u32) {
        match self {
            ThemeRole::Bg => palette.bg = color,
            ThemeRole::Surface => palette.surface = color,
            ThemeRole::Surface2 => palette.surface2 = color,
            ThemeRole::Surface3 => palette.surface3 = color,
            ThemeRole::Border => palette.border = color,
            ThemeRole::BorderSoft => palette.border_soft = color,
            ThemeRole::Text => palette.text = color,
            ThemeRole::Muted => palette.muted = color,
            ThemeRole::Faint => palette.faint = color,
            ThemeRole::Accent => palette.accent = color,
            ThemeRole::AccentDeep => palette.accent_deep = color,
            ThemeRole::Green => palette.green = color,
            ThemeRole::Red => palette.red = color,
            ThemeRole::Yellow => palette.yellow = color,
            ThemeRole::Purple => palette.purple = color,
            ThemeRole::ConsoleBg => palette.console_bg = color,
            ThemeRole::PrimaryHover => palette.primary_hover = color,
            ThemeRole::PrimaryText => palette.primary_text = color,
            ThemeRole::DangerHoverFill => palette.danger_hover_fill = color,
            ThemeRole::DangerHoverBorder => palette.danger_hover_border = color,
            ThemeRole::Selection => palette.selection = color,
            ThemeRole::IncomingFill => palette.incoming_fill = color,
            ThemeRole::IncomingHover => palette.incoming_hover = color,
            ThemeRole::IncomingText => palette.incoming_text = color,
            ThemeRole::ConsoleStderr => palette.console_stderr = color,
            ThemeRole::ConsoleCyan => palette.console_cyan = color,
            ThemeRole::DoneGreen => palette.done_green = color,
            ThemeRole::ConflictCurrentBg => palette.conflict_current_bg = color,
            ThemeRole::ConflictIncomingBg => palette.conflict_incoming_bg = color,
            ThemeRole::ConflictBaseBg => palette.conflict_base_bg = color,
        }
    }
}

static CURRENT: OnceLock<RwLock<Palette>> = OnceLock::new();

fn current_lock() -> &'static RwLock<Palette> {
    CURRENT.get_or_init(|| RwLock::new(Palette::DEFAULT))
}

pub fn palette() -> Palette {
    current_lock().read().map(|palette| *palette).unwrap_or(Palette::DEFAULT)
}

/// Re-map a colour that was stored while `old` was active to the matching
/// role in `new`. Console output and already-parsed diffs cache raw colours, so
/// they need this when the user switches themes.
pub fn remap_cached_color(color: u32, old: &Palette, new: &Palette) -> u32 {
    for role in ThemeRole::ALL {
        if role.get(old) == color {
            return role.get(new);
        }
    }
    color
}

pub fn set_palette(palette: Palette) {
    if let Ok(mut current) = current_lock().write() {
        *current = palette;
    }
}

pub fn apply(kind: ThemeKind, custom: Palette) {
    set_palette(Palette::for_theme(kind, custom));
}

macro_rules! palette_accessors {
    ($($name:ident => $field:ident),* $(,)?) => {
        $(
            pub fn $name() -> u32 {
                palette().$field
            }
        )*
    };
}

palette_accessors! {
    c_bg => bg,
    c_surface => surface,
    c_surface2 => surface2,
    c_surface3 => surface3,
    c_border => border,
    c_border_soft => border_soft,
    c_text => text,
    c_muted => muted,
    c_faint => faint,
    c_accent => accent,
    c_accent_deep => accent_deep,
    c_green => green,
    c_red => red,
    c_yellow => yellow,
    c_purple => purple,
    c_console_bg => console_bg,
    c_primary_hover => primary_hover,
    c_primary_text => primary_text,
    c_danger_hover_fill => danger_hover_fill,
    c_danger_hover_border => danger_hover_border,
    c_selection => selection,
    c_incoming_fill => incoming_fill,
    c_incoming_hover => incoming_hover,
    c_incoming_text => incoming_text,
    c_console_stderr => console_stderr,
    c_console_cyan => console_cyan,
    c_done_green => done_green,
    c_conflict_current_bg => conflict_current_bg,
    c_conflict_incoming_bg => conflict_incoming_bg,
    c_conflict_base_bg => conflict_base_bg,
}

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
