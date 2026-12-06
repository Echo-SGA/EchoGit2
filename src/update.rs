//! GitHub release checks and the single-file self updater.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

pub const REPO: &str = "Echo-SGA/EchoGit2";
pub const RELEASES_URL: &str = "https://github.com/Echo-SGA/EchoGit2/releases";
const ASSET_NAME: &str = "EchoGit2.exe";
const USER_AGENT: &str = "EchoGit2-updater";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub version: String,
    pub tag: String,
    pub name: String,
    pub html_url: String,
    pub notes: String,
    pub asset_url: Option<String>,
    pub asset_size: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum UpdateStatus {
    Idle,
    Checking,
    UpToDate {
        current: String,
    },
    Available {
        release: ReleaseInfo,
    },
    Downloading {
        version: String,
    },
    Installing {
        version: String,
    },
    Error(String),
}

static STATUS: OnceLock<Mutex<UpdateStatus>> = OnceLock::new();

fn status_lock() -> &'static Mutex<UpdateStatus> {
    STATUS.get_or_init(|| Mutex::new(UpdateStatus::Idle))
}

pub fn status() -> UpdateStatus {
    status_lock()
        .lock()
        .map(|status| status.clone())
        .unwrap_or(UpdateStatus::Idle)
}

pub fn set_status(status: UpdateStatus) {
    if let Ok(mut current) = status_lock().lock() {
        *current = status;
    }
}

pub fn current_version() -> String {
    crate::settings::VERSION.to_string()
}

pub fn check_latest() -> Result<Option<ReleaseInfo>, String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(20))
        .build();
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let response = agent
        .get(&url)
        .set("User-Agent", USER_AGENT)
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|err| format!("Could not reach GitHub: {err}"))?;
    let body = response
        .into_string()
        .map_err(|err| format!("Could not read the release response: {err}"))?;
    let release = parse_release(&body)?;
    if is_newer(&release.version, &current_version()) {
        Ok(Some(release))
    } else {
        Ok(None)
    }
}

fn parse_release(body: &str) -> Result<ReleaseInfo, String> {
    let value: serde_json::Value = serde_json::from_str(body)
        .map_err(|err| format!("GitHub returned invalid update data: {err}"))?;
    let tag = value["tag_name"]
        .as_str()
        .ok_or_else(|| "The latest release has no tag.".to_string())?
        .to_string();
    let version = tag.trim_start_matches(['v', 'V']).to_string();
    if version.trim().is_empty() {
        return Err("The latest release has an empty version tag.".to_string());
    }
    let name = value["name"].as_str().unwrap_or(&tag).to_string();
    let html_url = value["html_url"]
        .as_str()
        .unwrap_or(RELEASES_URL)
        .to_string();
    let notes = value["body"].as_str().unwrap_or("").to_string();

    let mut asset_url = None;
    let mut asset_size = None;
    if let Some(assets) = value["assets"].as_array() {
        for asset in assets {
            if asset["name"].as_str() == Some(ASSET_NAME) {
                asset_url = asset["browser_download_url"]
                    .as_str()
                    .map(|url| url.to_string());
                asset_size = asset["size"].as_u64();
                break;
            }
        }
    }

    Ok(ReleaseInfo {
        version,
        tag,
        name,
        html_url,
        notes,
        asset_url,
        asset_size,
    })
}

pub fn is_newer(latest: &str, current: &str) -> bool {
    let latest = version_parts(latest);
    let current = version_parts(current);
    let len = latest.len().max(current.len());
    for i in 0..len {
        let a = *latest.get(i).unwrap_or(&0);
        let b = *current.get(i).unwrap_or(&0);
        if a != b {
            return a > b;
        }
    }
    false
}

fn version_parts(version: &str) -> Vec<u64> {
    version
        .trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .map(|part| {
            part.chars()
                .take_while(|ch| ch.is_ascii_digit())
                .collect::<String>()
                .parse::<u64>()
                .unwrap_or(0)
        })
        .collect()
}

pub fn download(release: &ReleaseInfo) -> Result<PathBuf, String> {
    let url = release
        .asset_url
        .as_deref()
        .ok_or_else(|| "The latest release has no EchoGit2.exe file.".to_string())?;
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(300))
        .build();
    let response = agent
        .get(url)
        .set("User-Agent", USER_AGENT)
        .call()
        .map_err(|err| format!("Could not download the update: {err}"))?;
    let dir = crate::settings::data_dir().join("update");
    fs::create_dir_all(&dir)
        .map_err(|err| format!("Could not create the update folder: {err}"))?;
    let target = dir.join(format!("EchoGit2-{}.exe", safe_file_version(&release.version)));
    let mut file = fs::File::create(&target)
        .map_err(|err| format!("Could not write the update file: {err}"))?;
    let mut reader = response.into_reader();
    let copied = std::io::copy(&mut reader, &mut file);
    drop(file);
    if let Err(err) = copied {
        let _ = fs::remove_file(&target);
        return Err(format!("Could not save the update file: {err}"));
    }
    if let Some(expected) = release.asset_size {
        let actual = fs::metadata(&target).map(|meta| meta.len()).unwrap_or(0);
        if actual != expected {
            let _ = fs::remove_file(&target);
            return Err(format!(
                "The update download was incomplete ({actual} of {expected} bytes)."
            ));
        }
    }
    Ok(target)
}

fn safe_file_version(version: &str) -> String {
    let cleaned: String = version
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | '_') {
                ch
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.is_empty() {
        "latest".to_string()
    } else {
        cleaned
    }
}

/// Replaces the running executable with `downloaded` and starts the new copy.
pub fn install_and_restart(downloaded: &Path) -> Result<(), String> {
    let current = std::env::current_exe()
        .map_err(|err| format!("Could not locate the running program: {err}"))?;
    let file_name = current
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| ASSET_NAME.to_string());
    let old = current.with_file_name(format!("{file_name}.old"));
    let staged = current.with_file_name(format!("{file_name}.new"));
    let _ = fs::remove_file(&old);
    let _ = fs::remove_file(&staged);

    // Stage the new executable beside the old one first. This keeps the final
    // swap to renames, so a failed copy cannot leave a half-written program.
    if let Err(err) = fs::copy(downloaded, &staged) {
        let _ = fs::remove_file(&staged);
        return Err(format!("Could not prepare the new program: {err}"));
    }
    if fs::metadata(&staged).map(|meta| meta.len()).unwrap_or(0) == 0 {
        let _ = fs::remove_file(&staged);
        return Err("The downloaded update is empty.".to_string());
    }
    {
        use std::io::Read;
        let mut header = [0u8; 2];
        let ok = fs::File::open(&staged)
            .and_then(|mut file| file.read_exact(&mut header))
            .is_ok()
            && &header == b"MZ";
        if !ok {
            let _ = fs::remove_file(&staged);
            return Err("The downloaded update is not a Windows program.".to_string());
        }
    }

    fs::rename(&current, &old)
        .map_err(|err| format!("Could not move the old program aside: {err}"))?;
    if let Err(err) = fs::rename(&staged, &current) {
        let _ = fs::rename(&old, &current);
        let _ = fs::remove_file(&staged);
        return Err(format!("Could not replace the program: {err}"));
    }
    let _ = fs::remove_file(downloaded);
    Command::new(&current)
        .args(std::env::args_os().skip(1))
        .spawn()
        .map_err(|err| format!("Could not start the updated program: {err}"))?;
    Ok(())
}

/// Removes the previous executable left behind by an update.
pub fn cleanup_old_executable() {
    let Ok(current) = std::env::current_exe() else { return };
    let file_name = current
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| ASSET_NAME.to_string());
    let _ = fs::remove_file(current.with_file_name(format!("{file_name}.old")));
    let _ = fs::remove_file(current.with_file_name(format!("{file_name}.new")));
}

pub fn open_releases_page() {
    let mut command = Command::new("cmd");
    command.args(["/c", "start", "", RELEASES_URL]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000);
    }
    let _ = command.spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_with_asset_parses() {
        let body = r#"{
            "tag_name": "v1.5.0",
            "name": "EchoGit2 1.5.0",
            "html_url": "https://github.com/Echo-SGA/EchoGit2/releases/tag/v1.5.0",
            "body": "Notes",
            "assets": [
                { "name": "source.zip", "browser_download_url": "https://example.com/source.zip", "size": 10 },
                { "name": "EchoGit2.exe", "browser_download_url": "https://example.com/EchoGit2.exe", "size": 42 }
            ]
        }"#;
        let release = parse_release(body).expect("release should parse");
        assert_eq!(release.version, "1.5.0");
        assert_eq!(release.tag, "v1.5.0");
        assert_eq!(release.name, "EchoGit2 1.5.0");
        assert_eq!(
            release.asset_url.as_deref(),
            Some("https://example.com/EchoGit2.exe")
        );
        assert_eq!(release.asset_size, Some(42));
    }

    #[test]
    fn release_without_asset_is_still_available() {
        let body = r#"{ "tag_name": "v1.5.0", "assets": [] }"#;
        let release = parse_release(body).expect("release should parse");
        assert_eq!(release.asset_url, None);
        assert_eq!(release.version, "1.5.0");
    }

    #[test]
    fn release_without_tag_is_rejected() {
        assert!(parse_release(r#"{ "name": "no tag" }"#).is_err());
        assert!(parse_release(r#"{ "tag_name": "v" }"#).is_err());
    }

    #[test]
    fn download_file_name_is_sanitised() {
        assert_eq!(safe_file_version("1.4.2"), "1.4.2");
        assert_eq!(safe_file_version("1.4.2-beta"), "1.4.2-beta");
        assert_eq!(safe_file_version("1.4/2"), "1.4_2");
        assert_eq!(safe_file_version(""), "latest");
    }
}
