//! Conflict model, ported from `src/ConflictResolver.cs` and `src/ConflictPaint.cs`.

use std::path::{Path, PathBuf};

use crate::git::GitClient;
use crate::theme;

pub const MAX_COLOR_LINES: usize = 120_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Current,
    Incoming,
    Both,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DocMode {
    Text,
    Binary,
    Deleted,
}

#[derive(Clone, Debug, Default)]
pub struct Region {
    pub start_line: usize,
    pub sep_line: usize,
    pub end_line: usize,
    pub base_line: Option<usize>,
    pub current_label: String,
    pub incoming_label: String,
    pub malformed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EncodingKind {
    Utf8,
    Utf8Bom,
    Utf16,
    Ansi,
}

#[derive(Clone, Debug)]
pub struct ConflictDoc {
    pub lines: Vec<String>,
    pub regions: Vec<Region>,
    original_text: String,
    encoding: EncodingKind,
    line_end: String,
    trailing_newline: bool,

    pub path_rel: String,
    pub path_full: PathBuf,
    pub mode: DocMode,
    pub file_exists: bool,
    pub current_side_exists: bool,
    pub incoming_side_exists: bool,
    pub current_branch: String,
    pub incoming_name: String,
    pub current_blob: String,
    pub incoming_blob: String,
    pub binary: bool,
    pub synthetic: bool,
}

impl Default for ConflictDoc {
    fn default() -> Self {
        Self {
            lines: Vec::new(),
            regions: Vec::new(),
            original_text: String::new(),
            encoding: EncodingKind::Utf8,
            line_end: "\r\n".into(),
            trailing_newline: false,
            path_rel: String::new(),
            path_full: PathBuf::new(),
            mode: DocMode::Text,
            file_exists: true,
            current_side_exists: true,
            incoming_side_exists: true,
            current_branch: String::new(),
            incoming_name: "Incoming change".into(),
            current_blob: String::new(),
            incoming_blob: String::new(),
            binary: false,
            synthetic: false,
        }
    }
}

pub fn looks_binary(text: &str) -> bool {
    for c in text.chars().take(8000) {
        if c == '\0' {
            return true;
        }
        if (c as u32) < 9 && c != '\r' && c != '\n' && c != '\u{c}' {
            return true;
        }
    }
    false
}

/// Decode a file and report the encoding it was stored in, so saving the
/// resolved conflict can write the same bytes back instead of silently
/// converting the file to plain UTF-8.
fn decode_auto(raw: &[u8]) -> (String, EncodingKind) {
    if raw.len() >= 3 && raw[0] == 0xEF && raw[1] == 0xBB && raw[2] == 0xBF {
        return (
            String::from_utf8_lossy(&raw[3..]).into_owned(),
            EncodingKind::Utf8Bom,
        );
    }
    if raw.len() >= 2 && raw[0] == 0xFF && raw[1] == 0xFE {
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return (String::from_utf16_lossy(&units), EncodingKind::Utf16);
    }
    if raw.len() >= 2 && raw[0] == 0xFE && raw[1] == 0xFF {
        let units: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        // Saving always writes little-endian UTF-16, which is what Windows
        // tools expect; the decoded text itself is unaffected.
        return (String::from_utf16_lossy(&units), EncodingKind::Utf16);
    }
    match std::str::from_utf8(raw) {
        Ok(s) => (s.to_string(), EncodingKind::Utf8),
        Err(_) => (decode_cp1251(raw), EncodingKind::Ansi),
    }
}

const CP1251_HIGH: [char; 128] = [
    '\u{0402}', '\u{0403}', '\u{201A}', '\u{0453}', '\u{201E}', '\u{2026}', '\u{2020}', '\u{2021}',
    '\u{20AC}', '\u{2030}', '\u{0409}', '\u{2039}', '\u{040A}', '\u{040C}', '\u{040B}', '\u{040F}',
    '\u{0452}', '\u{2018}', '\u{2019}', '\u{201C}', '\u{201D}', '\u{2022}', '\u{2013}', '\u{2014}',
    '\u{0098}', '\u{2122}', '\u{0459}', '\u{203A}', '\u{045A}', '\u{045C}', '\u{045B}', '\u{045F}',
    '\u{00A0}', '\u{040E}', '\u{045E}', '\u{0408}', '\u{00A4}', '\u{0490}', '\u{00A6}', '\u{00A7}',
    '\u{0401}', '\u{00A9}', '\u{0404}', '\u{00AB}', '\u{00AC}', '\u{00AD}', '\u{00AE}', '\u{0407}',
    '\u{00B0}', '\u{00B1}', '\u{0406}', '\u{0456}', '\u{0491}', '\u{00B5}', '\u{00B6}', '\u{00B7}',
    '\u{0451}', '\u{2116}', '\u{0454}', '\u{00BB}', '\u{0458}', '\u{0405}', '\u{0455}', '\u{0457}',
    '\u{0410}', '\u{0411}', '\u{0412}', '\u{0413}', '\u{0414}', '\u{0415}', '\u{0416}', '\u{0417}',
    '\u{0418}', '\u{0419}', '\u{041A}', '\u{041B}', '\u{041C}', '\u{041D}', '\u{041E}', '\u{041F}',
    '\u{0420}', '\u{0421}', '\u{0422}', '\u{0423}', '\u{0424}', '\u{0425}', '\u{0426}', '\u{0427}',
    '\u{0428}', '\u{0429}', '\u{042A}', '\u{042B}', '\u{042C}', '\u{042D}', '\u{042E}', '\u{042F}',
    '\u{0430}', '\u{0431}', '\u{0432}', '\u{0433}', '\u{0434}', '\u{0435}', '\u{0436}', '\u{0437}',
    '\u{0438}', '\u{0439}', '\u{043A}', '\u{043B}', '\u{043C}', '\u{043D}', '\u{043E}', '\u{043F}',
    '\u{0440}', '\u{0441}', '\u{0442}', '\u{0443}', '\u{0444}', '\u{0445}', '\u{0446}', '\u{0447}',
    '\u{0448}', '\u{0449}', '\u{044A}', '\u{044B}', '\u{044C}', '\u{044D}', '\u{044E}', '\u{044F}',
];

pub fn decode_cp1251(raw: &[u8]) -> String {
    raw.iter()
        .map(|&b| {
            if b < 0x80 {
                b as char
            } else {
                CP1251_HIGH[(b - 0x80) as usize]
            }
        })
        .collect()
}

pub fn encode_cp1251(text: &str) -> Vec<u8> {
    let mut out = Vec::with_capacity(text.len());
    for ch in text.chars() {
        if (ch as u32) < 0x80 {
            out.push(ch as u8);
        } else if let Some(pos) = CP1251_HIGH.iter().position(|&c| c == ch) {
            out.push(0x80 + pos as u8);
        } else {
            out.push(b'?');
        }
    }
    out
}

/// Split a conflict marker line into its marker character and the trimmed
/// label that follows it. Accepts any run of at least seven identical marker
/// characters so non-default `conflict-marker-size` settings still work.
fn marker_parts(line: &str) -> Option<(char, &str)> {
    let marker = line.chars().next()?;
    if !matches!(marker, '<' | '>' | '=' | '|') {
        return None;
    }
    // All marker characters are ASCII, so their char count is also the byte
    // offset where the label starts.
    let count = line.chars().take_while(|&c| c == marker).count();
    if count < 7 {
        return None;
    }
    Some((marker, line[count..].trim()))
}

impl ConflictDoc {
    pub fn remaining(&self) -> usize {
        self.regions.len()
    }

    pub fn load_from_text(&mut self, text: &str) {
        let had_bom = text.starts_with('\u{feff}');
        self.load_decoded(
            text,
            if had_bom { EncodingKind::Utf8Bom } else { EncodingKind::Utf8 },
        );
    }

    fn load_decoded(&mut self, text: &str, encoding: EncodingKind) {
        // `original_text` never contains the BOM: it is part of the encoding
        // metadata, not of the logical content, and `final_text` never adds it.
        let mut s = text;
        if s.starts_with('\u{feff}') {
            s = &s[3..];
        }
        self.original_text = s.to_string();
        self.encoding = encoding;
        self.line_end = if s.is_empty() {
            "\r\n".to_string()
        } else if s.contains("\r\n") {
            "\r\n".to_string()
        } else {
            "\n".to_string()
        };
        self.build_lines(s);
        self.binary = looks_binary(s);
        self.parse();
    }

    pub fn load(&mut self, git: &GitClient, repo_root: &str, rel_path: &str) -> bool {
        self.path_rel = rel_path.to_string();
        self.path_full = Path::new(repo_root).join(rel_path.replace('/', &std::path::MAIN_SEPARATOR.to_string()));
        self.file_exists = self.path_full.is_file();
        if self.file_exists {
            match std::fs::read(&self.path_full) {
                Ok(raw) => {
                    let (text, encoding) = decode_auto(&raw);
                    self.load_decoded(&text, encoding);
                }
                Err(_) => self.load_from_text(""),
            }
        } else {
            self.load_from_text("");
        }

        let stages = git.stage_info(rel_path);
        self.current_side_exists = stages.contains(&2);
        self.incoming_side_exists = stages.contains(&3);
        if self.current_side_exists {
            let (blob, ok) = git.stage_blob(rel_path, 2);
            self.current_blob = if ok { blob } else { String::new() };
        }
        if self.incoming_side_exists {
            let (blob, ok) = git.stage_blob(rel_path, 3);
            self.incoming_blob = if ok { blob } else { String::new() };
        }
        self.current_branch = git.current_branch();
        if self.current_branch.is_empty() {
            self.current_branch = "HEAD".into();
        }
        self.incoming_name = "Incoming change".into();

        if self.binary || looks_binary(&self.current_blob) || looks_binary(&self.incoming_blob) {
            self.mode = DocMode::Binary;
        } else if !self.file_exists {
            self.mode = DocMode::Deleted;
        } else {
            self.mode = DocMode::Text;
        }

        if self.mode == DocMode::Text
            && self.regions.is_empty()
            && (self.current_side_exists || self.incoming_side_exists)
        {
            self.build_synthetic_region();
        }
        !self.regions.is_empty() || self.mode != DocMode::Text
    }

    fn build_lines(&mut self, s: &str) {
        self.lines.clear();
        let mut start = 0;
        let bytes = s.as_bytes();
        for (i, &b) in bytes.iter().enumerate() {
            if b == b'\n' {
                let mut end = i;
                if end > start && bytes[end - 1] == b'\r' {
                    end -= 1;
                }
                self.lines.push(s[start..end].to_string());
                start = i + 1;
            }
        }
        if start < s.len() {
            self.lines.push(s[start..].to_string());
        }
        self.trailing_newline = s.ends_with('\n');
    }

    fn split_text(text: &str) -> Vec<String> {
        if text.is_empty() {
            return Vec::new();
        }
        let s = text.replace("\r\n", "\n").replace('\r', "\n");
        let s = s.strip_suffix('\n').unwrap_or(&s);
        s.split('\n').map(|l| l.to_string()).collect()
    }

    fn build_synthetic_region(&mut self) {
        self.synthetic = true;
        let mut synth = Vec::new();
        synth.push(format!("<<<<<<< {}", self.current_branch));
        if self.current_side_exists {
            synth.extend(Self::split_text(&self.current_blob));
        }
        synth.push("=======".into());
        if self.incoming_side_exists {
            synth.extend(Self::split_text(&self.incoming_blob));
        }
        synth.push(format!(">>>>>>> {}", self.incoming_name));
        self.lines = synth;
        self.original_text = self.editor_text().replace('\n', &self.line_end);
        self.parse();
    }

    pub fn parse(&mut self) {
        self.regions.clear();
        let mut depth = 0usize;
        let mut start: Option<usize> = None;
        let mut sep: Option<usize> = None;
        let mut base: Option<usize> = None;
        let mut cur_label = String::new();
        for (i, ln) in self.lines.clone().iter().enumerate() {
            match marker_parts(ln) {
                Some(('<', label)) => {
                    if depth == 0 {
                        start = Some(i);
                        sep = None;
                        base = None;
                        cur_label = label.to_string();
                    }
                    depth += 1;
                }
                Some(('|', _)) if depth > 0 => {
                    if base.is_none() {
                        base = Some(i);
                    }
                }
                Some(('=', _)) if depth == 1 => {
                    if sep.is_none() {
                        sep = Some(i);
                    }
                }
                Some(('>', label)) => {
                    if depth > 0 {
                        depth -= 1;
                    }
                    if depth == 0 {
                        if let Some(s) = start {
                            let mut r = Region {
                                start_line: s,
                                sep_line: sep.unwrap_or(i),
                                end_line: i,
                                base_line: base,
                                current_label: std::mem::take(&mut cur_label),
                                incoming_label: label.to_string(),
                                malformed: sep.is_none(),
                            };
                            if r.sep_line > r.end_line {
                                r.sep_line = r.end_line;
                            }
                            self.regions.push(r);
                        }
                        start = None;
                        sep = None;
                        base = None;
                    }
                }
                _ => {}
            }
        }
    }

    pub fn has_conflict_markers(&self) -> bool {
        self.lines.iter().any(|ln| marker_parts(ln).is_some())
    }

    pub fn resolve_conflict(&mut self, region_index: usize, choice: Choice) -> bool {
        if region_index >= self.regions.len() || self.lines.is_empty() {
            return false;
        }
        let r = self.regions[region_index].clone();
        if r.start_line >= self.lines.len() {
            return false;
        }
        let last = self.lines.len() - 1;
        let from = r.start_line + 1;
        let mut to = r.end_line.saturating_sub(1);
        if to < from {
            to = from;
        }
        let to = to.min(last);
        let mut keep: Vec<String> = Vec::new();
        if r.malformed {
            if choice != Choice::Incoming && from <= last {
                keep.extend(self.lines[from..=to].iter().cloned());
            }
        } else if choice == Choice::Current {
            let cur_end = r.base_line.unwrap_or(r.sep_line).min(last + 1);
            if from < cur_end {
                keep.extend(self.lines[from..cur_end].iter().cloned());
            }
        } else if choice == Choice::Incoming {
            let inc_start = (r.sep_line + 1).min(last + 1);
            if inc_start <= last && inc_start <= to {
                keep.extend(self.lines[inc_start..=to].iter().cloned());
            }
        } else {
            let cur_end = r.base_line.unwrap_or(r.sep_line).min(last + 1);
            if from < cur_end {
                keep.extend(self.lines[from..cur_end].iter().cloned());
            }
            let inc_start = (r.sep_line + 1).min(last + 1);
            if inc_start <= last && inc_start <= to {
                keep.extend(self.lines[inc_start..=to].iter().cloned());
            }
        }
        let end = r.end_line.min(last);
        self.lines.splice(r.start_line..=end, keep);
        self.regions.remove(region_index);
        true
    }

    pub fn accept_all(&mut self, choice: Choice) -> usize {
        let n = self.regions.len();
        for i in (0..self.regions.len()).rev() {
            self.resolve_conflict(i, choice);
        }
        n
    }

    pub fn restore_original(&mut self) {
        let text = self.original_text.clone();
        self.build_lines(&text);
        self.parse();
    }

    /// Replace the document from text typed in the editor, preserving the
    /// exact number of trailing newlines instead of duplicating the last one.
    pub fn set_text(&mut self, text: &str) {
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        self.trailing_newline = normalized.ends_with('\n');
        let body = normalized.strip_suffix('\n').unwrap_or(&normalized);
        self.lines = if body.is_empty() {
            if normalized.is_empty() {
                Vec::new()
            } else {
                vec![String::new()]
            }
        } else {
            body.split('\n').map(|l| l.to_string()).collect()
        };
        self.parse();
    }

    /// Text shown in the resolver editor, using `\n` line endings.
    pub fn editor_text(&self) -> String {
        let mut t = self.lines.join("\n");
        if self.trailing_newline && !self.lines.is_empty() {
            t.push('\n');
        }
        t
    }

    pub fn final_text(&self) -> String {
        let mut t = self.lines.join(&self.line_end);
        if self.trailing_newline && !self.lines.is_empty() {
            t.push_str(&self.line_end);
        }
        t
    }

    pub fn dirty(&self) -> bool {
        self.final_text() != self.original_text
    }

    pub fn encoding_kind(&self) -> EncodingKind {
        self.encoding
    }

    pub fn line_end(&self) -> &str {
        &self.line_end
    }

    pub fn set_encoding(&mut self, name: &str) {
        self.encoding = match name {
            "UTF-8 (BOM)" => EncodingKind::Utf8Bom,
            "UTF-16" => EncodingKind::Utf16,
            "ANSI" => EncodingKind::Ansi,
            _ => EncodingKind::Utf8,
        };
    }

    pub fn set_line_ending(&mut self, name: &str) {
        self.line_end = if name == "LF" { "\n".into() } else { "\r\n".into() };
    }

    pub fn encoding_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        let cur = match self.encoding {
            EncodingKind::Utf8 => "UTF-8",
            EncodingKind::Utf8Bom => "UTF-8 (BOM)",
            EncodingKind::Utf16 => "UTF-16",
            EncodingKind::Ansi => "ANSI",
        };
        names.push(cur.to_string());
        for n in ["UTF-8", "UTF-8 (BOM)", "UTF-16", "ANSI"] {
            if !names.iter().any(|x| x == n) {
                names.push(n.to_string());
            }
        }
        names
    }

    pub fn save(&mut self) -> std::io::Result<()> {
        let text = self.final_text();
        let mut bytes = Vec::new();
        match self.encoding {
            EncodingKind::Utf8 => bytes.extend_from_slice(text.as_bytes()),
            EncodingKind::Utf8Bom => {
                bytes.extend_from_slice(&[0xEF, 0xBB, 0xBF]);
                bytes.extend_from_slice(text.as_bytes());
            }
            EncodingKind::Utf16 => {
                bytes.extend_from_slice(&[0xFF, 0xFE]);
                for u in text.encode_utf16() {
                    bytes.extend_from_slice(&u.to_le_bytes());
                }
            }
            EncodingKind::Ansi => bytes.extend_from_slice(&encode_cp1251(&text)),
        }
        std::fs::write(&self.path_full, bytes)?;
        self.original_text = text;
        Ok(())
    }
}

// ---- ConflictPaint -------------------------------------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    Plain,
    Current,
    Base,
    Incoming,
    OpenMarker,
    BaseMarker,
    SepMarker,
    CloseMarker,
    Info,
}

#[derive(Clone, Debug)]
pub struct PaintedLine {
    pub text: String,
    pub kind: LineKind,
}

impl LineKind {
    /// (text color, background) like the RTF color/background pair.
    pub fn colors(self) -> (u32, Option<u32>) {
        match self {
            LineKind::Plain => (theme::c_text(), None),
            LineKind::Current => (theme::c_text(), Some(theme::c_conflict_current_bg())),
            LineKind::Base => (theme::c_muted(), Some(theme::c_conflict_base_bg())),
            LineKind::Incoming => (theme::c_text(), Some(theme::c_conflict_incoming_bg())),
            LineKind::OpenMarker => (theme::c_faint(), Some(theme::c_conflict_current_bg())),
            LineKind::BaseMarker => (theme::c_faint(), Some(theme::c_conflict_base_bg())),
            LineKind::SepMarker | LineKind::CloseMarker => (theme::c_faint(), Some(theme::c_conflict_incoming_bg())),
            LineKind::Info => (theme::c_muted(), None),
        }
    }
}

pub fn classify_for_paint(lines: &[String]) -> Vec<LineKind> {
    let n = lines.len();
    let mut kind = vec![LineKind::Plain; n];
    let mut sep_seen = [false; 128];
    let mut base_seen = [false; 128];
    let mut depth = 0usize;
    for i in 0..n {
        let ln = &lines[i];
        let open = ln.len() >= 7 && ln.starts_with("<<<<<<<");
        let close = ln.len() >= 7 && ln.starts_with(">>>>>>>");
        let base_mark = depth > 0 && ln.len() >= 7 && ln.starts_with("|||||||");
        let sep = depth > 0 && ln.len() >= 7 && ln.starts_with("=======");
        if open {
            let d = (depth).min(127);
            sep_seen[d] = false;
            base_seen[d] = false;
            kind[i] = LineKind::OpenMarker;
            depth += 1;
        } else if close && depth > 0 {
            depth -= 1;
            kind[i] = LineKind::CloseMarker;
        } else if base_mark && depth > 0 && !base_seen[depth.min(127)] {
            base_seen[depth.min(127)] = true;
            kind[i] = LineKind::BaseMarker;
        } else if sep && depth > 0 && !sep_seen[depth.min(127)] {
            sep_seen[depth.min(127)] = true;
            kind[i] = LineKind::SepMarker;
        } else if depth > 0 {
            let d = depth.min(127);
            kind[i] = if sep_seen[d] {
                LineKind::Incoming
            } else if base_seen[d] {
                LineKind::Base
            } else {
                LineKind::Current
            };
        }
    }
    kind
}

pub fn paint_lines(lines: &[String], max_lines: usize) -> Vec<PaintedLine> {
    let kinds = classify_for_paint(lines);
    let n = lines.len();
    let truncated = n > max_lines;
    let show = if truncated { max_lines } else { n };
    let mut out = Vec::with_capacity(show + 1);
    for i in 0..show {
        out.push(PaintedLine { text: lines[i].clone(), kind: kinds[i] });
    }
    if truncated {
        out.push(PaintedLine {
            text: format!(
                "\u{2026} file truncated for display, {} more lines below",
                lines.len() - show
            ),
            kind: LineKind::Info,
        });
    }
    out
}
