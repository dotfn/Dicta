//! Install-channel detection & hybrid update checker for Dicta.
//!
//! Automatically detects whether Dicta was installed via Homebrew Cask, direct DMG,
//! or a local dev build so Homebrew installations NEVER get desynced by in-app self-replacement:
//! - `Homebrew`: checks GitHub Releases passively and offers 1-click `brew upgrade --cask dicta`.
//! - `Direct`: enables full `tauri-plugin-updater` (Ed25519-verified in-app update + relaunch).
//! - `Dev`: read-only check without self-replacing `target/release`.

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::time::Duration;

pub const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/dotfn/Dicta/releases/latest";
pub const GITHUB_RELEASES_PAGE: &str = "https://github.com/dotfn/Dicta/releases";
pub const HOMEBREW_UPGRADE_CMD: &str = "brew upgrade --cask dicta";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InstallChannel {
    Homebrew,
    Direct,
    Dev,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppMeta {
    pub version: String,
    pub install_channel: InstallChannel,
    pub upgrade_command: Option<String>,
    pub releases_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseCheckResult {
    pub current_version: String,
    pub latest_version: Option<String>,
    pub update_available: bool,
    pub install_channel: InstallChannel,
    pub release_url: String,
    pub upgrade_command: Option<String>,
    pub notes: Option<String>,
}

/// Pure classifier so install-channel detection is thoroughly unit-tested off-macOS too.
pub fn classify_install_channel(
    exe_path: &Path,
    homebrew_caskroom_exists: bool,
) -> InstallChannel {
    let path_str = exe_path.to_string_lossy();
    let in_applications = path_str.contains("/Applications/Dicta.app/")
        || path_str.contains("/Applications/dicta.app/");

    if !in_applications {
        return InstallChannel::Dev;
    }

    if homebrew_caskroom_exists {
        InstallChannel::Homebrew
    } else {
        InstallChannel::Direct
    }
}

/// Detects how the currently running Dicta binary was installed (< 1 ms).
pub fn detect_install_channel() -> InstallChannel {
    let Ok(exe_path) = std::env::current_exe() else {
        return InstallChannel::Dev;
    };
    let caskroom_exists = Path::new("/opt/homebrew/Caskroom/dicta").is_dir()
        || Path::new("/usr/local/Caskroom/dicta").is_dir();
    classify_install_channel(&exe_path, caskroom_exists)
}

pub fn current_app_meta() -> AppMeta {
    let channel = detect_install_channel();
    AppMeta {
        version: env!("CARGO_PKG_VERSION").to_string(),
        install_channel: channel,
        upgrade_command: (channel == InstallChannel::Homebrew)
            .then(|| HOMEBREW_UPGRADE_CMD.to_string()),
        releases_url: GITHUB_RELEASES_PAGE.to_string(),
    }
}

/// Compares simple `MAJOR.MINOR.PATCH` semver strings (stripping leading `v`).
pub fn is_newer_version(current: &str, latest: &str) -> bool {
    let parse = |s: &str| -> Option<(u64, u64, u64)> {
        let clean = s
            .trim()
            .trim_start_matches(['v', 'V'])
            .split(['-', '+'])
            .next()?;
        let mut parts = clean.split('.');
        let major = parts.next()?.parse::<u64>().ok()?;
        let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
        let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
        Some((major, minor, patch))
    };

    match (parse(current), parse(latest)) {
        (Some(cur), Some(lat)) => lat > cur,
        _ => false,
    }
}

#[derive(Deserialize)]
struct GithubReleaseResponse {
    tag_name: String,
    html_url: Option<String>,
    body: Option<String>,
}

/// Lightweight GitHub Releases check used for Homebrew & Dev installs (zero self-replacement).
pub async fn check_github_latest_release() -> Result<ReleaseCheckResult, String> {
    let meta = current_app_meta();
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(4))
        .timeout(Duration::from_secs(6))
        .user_agent(format!("Dicta/{}", meta.version))
        .build()
        .map_err(|e| format!("HTTP client error: {e}"))?;

    let resp = client
        .get(GITHUB_LATEST_RELEASE_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Could not reach GitHub Releases: {e}"))?;

    if resp.status().as_u16() == 404 {
        // No release published yet
        return Ok(ReleaseCheckResult {
            current_version: meta.version,
            latest_version: None,
            update_available: false,
            install_channel: meta.install_channel,
            release_url: meta.releases_url,
            upgrade_command: meta.upgrade_command,
            notes: None,
        });
    }

    if !resp.status().is_success() {
        return Err(format!("GitHub Releases returned HTTP {}", resp.status()));
    }

    let parsed: GithubReleaseResponse = resp
        .json()
        .await
        .map_err(|e| format!("Invalid GitHub Release response: {e}"))?;

    let latest = parsed.tag_name.trim_start_matches(['v', 'V']).to_string();
    let update_available = is_newer_version(&meta.version, &latest);

    Ok(ReleaseCheckResult {
        current_version: meta.version,
        latest_version: Some(latest),
        update_available,
        install_channel: meta.install_channel,
        release_url: parsed.html_url.unwrap_or(meta.releases_url),
        upgrade_command: meta.upgrade_command,
        notes: parsed.body,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_homebrew_direct_and_dev_install_channels() {
        assert_eq!(
            classify_install_channel(
                Path::new("/Applications/Dicta.app/Contents/MacOS/dicta"),
                true
            ),
            InstallChannel::Homebrew
        );
        assert_eq!(
            classify_install_channel(
                Path::new("/Applications/Dicta.app/Contents/MacOS/dicta"),
                false
            ),
            InstallChannel::Direct
        );
        assert_eq!(
            classify_install_channel(
                Path::new("/tmp/dev/target/release/bundle/macos/Dicta.app/Contents/MacOS/dicta"),
                true
            ),
            InstallChannel::Dev
        );
    }

    #[test]
    fn compares_semver_versions_accurately() {
        assert!(is_newer_version("0.1.0", "0.1.1"));
        assert!(is_newer_version("0.1.0", "v0.2.0"));
        assert!(is_newer_version("0.9.9", "1.0.0"));
        assert!(!is_newer_version("0.1.0", "v0.1.0"));
        assert!(!is_newer_version("0.2.0", "0.1.9"));
    }
}
