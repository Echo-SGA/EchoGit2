//! Persistence of window state and recent repositories, from `src/MainForm.Actions.cs`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::theme::{Palette, ThemeKind, ThemeRole};

pub const NAME: &str = "EchoGit2";
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
pub const TAGLINE: &str = "A fast, friendly Git client \u{2014} no installs, no fuss.";

pub fn title() -> String {
    format!("{NAME} {VERSION}")
}

fn appdata() -> PathBuf {
    PathBuf::from(std::env::var("APPDATA").unwrap_or_default())
}

pub fn data_dir() -> PathBuf {
    appdata().join(NAME)
}

pub fn ensure_data_dir() {
    let dir = data_dir();
    if dir.is_dir() {
        return;
    }
    let _ = fs::create_dir_all(&dir);
    let old = appdata().join("EasyGit");
    if !old.is_dir() {
        return;
    }
    for name in ["settings.txt", "recent.txt"] {
        let src = old.join(name);
        let dst = dir.join(name);
        if src.is_file() && !dst.exists() {
            let _ = fs::copy(src, dst);
        }
    }
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub width: Option<f32>,
    pub height: Option<f32>,
    pub maximized: bool,
    pub split: Option<i32>,
    pub help_lang: String,
    pub last_repo: Option<String>,
    pub theme: ThemeKind,
    pub custom_theme: Palette,
    pub auto_update: bool,
    pub refresh_on_focus: bool,
    pub layout_saved: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            width: None,
            height: None,
            maximized: false,
            split: None,
            help_lang: String::new(),
            last_repo: None,
            theme: ThemeKind::Default,
            custom_theme: Palette::DEFAULT,
            auto_update: true,
            refresh_on_focus: true,
            layout_saved: false,
        }
    }
}

fn settings_file() -> PathBuf {
    data_dir().join("settings.txt")
}

fn recent_file() -> PathBuf {
    data_dir().join("recent.txt")
}

fn parse_hex(value: &str) -> Option<u32> {
    let value = value.trim().trim_start_matches('#');
    if value.len() != 6 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    u32::from_str_radix(value, 16).ok()
}

pub fn load_settings() -> Settings {
    ensure_data_dir();
    let mut s = Settings::default();
    let Ok(text) = fs::read_to_string(settings_file()) else {
        return s;
    };
    for line in text.lines() {
        let Some(eq) = line.find('=') else { continue };
        if eq == 0 {
            continue;
        }
        let k = line[..eq].trim();
        let v = line[eq + 1..].trim();
        match k {
            "w" => {
                if let Ok(w) = v.parse::<f32>() {
                    if w > 400.0 {
                        s.width = Some(w);
                    }
                }
            }
            "h" => {
                if let Ok(h) = v.parse::<f32>() {
                    if h > 300.0 {
                        s.height = Some(h);
                    }
                }
            }
            "max" => s.maximized = v == "1",
            "split" => s.split = v.parse::<i32>().ok(),
            "helpLang" => {
                if v == "ru" || v == "en" {
                    s.help_lang = v.to_string();
                }
            }
            "theme" => {
                if let Some(theme) = ThemeKind::from_key(v) {
                    s.theme = theme;
                }
            }
            "autoUpdate" => s.auto_update = v != "0",
            "refreshOnFocus" => s.refresh_on_focus = v != "0",
            "windowLayout" => s.layout_saved = v == "1",
            "lastRepo" => {
                let p = v.to_string();
                if !p.is_empty() && Path::new(&p).is_dir() {
                    s.last_repo = Some(p);
                }
            }
            _ => {
                if let Some(role_key) = k.strip_prefix("custom.") {
                    if let (Some(role), Some(color)) =
                        (ThemeRole::from_key(role_key), parse_hex(v))
                    {
                        role.set(&mut s.custom_theme, color);
                    }
                }
            }
        }
    }
    s
}

pub fn save_settings(
    last_repo: Option<&str>,
    width: f32,
    height: f32,
    maximized: bool,
    split: i32,
    help_lang: &str,
    theme: ThemeKind,
    custom_theme: &Palette,
    auto_update: bool,
    refresh_on_focus: bool,
) {
    ensure_data_dir();
    let mut text = format!(
        "lastRepo={}\nw={}\nh={}\nmax={}\nsplit={}\nhelpLang={}\ntheme={}\nautoUpdate={}\nrefreshOnFocus={}\nwindowLayout=1\n",
        last_repo.unwrap_or(""),
        width.round() as i32,
        height.round() as i32,
        if maximized { "1" } else { "0" },
        split,
        help_lang,
        theme.key(),
        if auto_update { "1" } else { "0" },
        if refresh_on_focus { "1" } else { "0" }
    );
    for role in ThemeRole::ALL {
        text.push_str(&format!("custom.{}={:06x}\n", role.key(), role.get(custom_theme)));
    }
    let _ = fs::write(settings_file(), text);
}

pub fn read_recent() -> Vec<String> {
    let mut list = Vec::new();
    if let Ok(text) = fs::read_to_string(recent_file()) {
        for line in text.lines() {
            let s = line.trim();
            if !s.is_empty() && !list.iter().any(|x: &String| x == s) {
                list.push(s.to_string());
            }
        }
    }
    list
}

pub fn write_recent(list: &[String]) {
    let _ = fs::write(recent_file(), list.join("\n") + "\n");
}

pub fn add_recent(path: &str) -> Vec<String> {
    let mut list = read_recent();
    list.retain(|s| !s.eq_ignore_ascii_case(path));
    list.insert(0, path.to_string());
    if list.len() > 12 {
        list.truncate(12);
    }
    let _ = ensure_data_dir();
    write_recent(&list);
    list
}

pub fn remove_recent(path: &str) -> Vec<String> {
    let mut list = read_recent();
    list.retain(|s| !s.eq_ignore_ascii_case(path));
    write_recent(&list);
    list
}

/// File-name part of a path, tolerating trailing separators.
pub fn file_name(path: &str) -> String {
    Path::new(path.trim_end_matches(['\\', '/']))
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}
