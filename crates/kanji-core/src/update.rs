//! Optional read-only GitHub Releases update checker and persisted app preferences.
//!
//! Benkyou sends zero user, study, or telemetry data over the network. The only optional
//! outbound request is a single read-only `GET` to [`GITHUB_LATEST_RELEASE_API`].

use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const GITHUB_LATEST_RELEASE_API: &str =
    "https://api.github.com/repos/aanunthe/benkyou/releases/latest";
pub const GITHUB_RELEASES_PAGE_URL: &str =
    "https://github.com/aanunthe/benkyou/releases/latest";
const ALLOWED_RELEASE_PREFIX: &str = "https://github.com/aanunthe/benkyou/";
const ALLOWED_ASSET_DOWNLOAD_PREFIX: &str =
    "https://github.com/aanunthe/benkyou/releases/download/";
const MAX_RELEASE_NOTES_CHARS: usize = 240;

fn default_auto_check_updates() -> bool {
    true
}

/// Persisted lightweight app-level preferences stored alongside user data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppPreferences {
    #[serde(default)]
    pub onboarding_completed: bool,
    #[serde(default = "default_auto_check_updates")]
    pub auto_check_updates: bool,
}

impl Default for AppPreferences {
    fn default() -> Self {
        Self {
            onboarding_completed: false,
            auto_check_updates: true,
        }
    }
}

/// Target platform used when picking a direct download asset from a GitHub Release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleasePlatform {
    Android,
    Ios,
    Other,
}

/// Metadata for a newer public Benkyou release found on GitHub Releases.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateInfo {
    pub tag_name: String,
    pub version: String,
    pub download_url: String,
    pub release_url: String,
    pub release_notes: String,
}

/// Ensures Benkyou only ever opens URLs under its own GitHub repository.
pub fn is_allowed_release_url(url: &str) -> bool {
    url.starts_with(ALLOWED_RELEASE_PREFIX)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ParsedVersion {
    major: u64,
    minor: u64,
    patch: u64,
    is_prerelease: bool,
}

fn parse_version(raw: &str) -> Option<ParsedVersion> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    if trimmed.is_empty() {
        return None;
    }
    let without_build = trimmed.split('+').next()?;
    let (core, is_prerelease) = match without_build.split_once('-') {
        Some((c, pre)) => (c, !pre.is_empty()),
        None => (without_build, false),
    };
    let mut parts = core.split('.');
    let major: u64 = parts.next()?.parse().ok()?;
    let minor: u64 = parts.next()?.parse().ok()?;
    let patch: u64 = match parts.next() {
        Some(p) => p.parse().ok()?,
        None => 0,
    };
    if parts.next().is_some() {
        return None;
    }
    Some(ParsedVersion {
        major,
        minor,
        patch,
        is_prerelease,
    })
}

/// Returns `true` if `candidate` is strictly newer than `current`.
pub fn is_newer_version(current: &str, candidate: &str) -> bool {
    let (Some(cur), Some(cand)) = (parse_version(current), parse_version(candidate)) else {
        return false;
    };
    let core_cmp = (cand.major, cand.minor, cand.patch).cmp(&(cur.major, cur.minor, cur.patch));
    match core_cmp {
        std::cmp::Ordering::Greater => true,
        std::cmp::Ordering::Less => false,
        std::cmp::Ordering::Equal => cur.is_prerelease && !cand.is_prerelease,
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let trimmed = text.trim();
    let mut chars = trimmed.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{}…", prefix.trim_end())
    } else {
        prefix
    }
}

/// Parses a GitHub Releases `/releases/latest` JSON payload and compares it against `current_version`.
///
/// Returns `Ok(None)` when the release is a draft/prerelease or not newer than `current_version`.
pub fn parse_github_release_status(
    raw_json: &str,
    current_version: &str,
    platform: ReleasePlatform,
) -> Result<Option<UpdateInfo>, String> {
    let root: Value =
        serde_json::from_str(raw_json).map_err(|e| format!("invalid release JSON: {e}"))?;

    if root.get("draft").and_then(Value::as_bool).unwrap_or(false)
        || root
            .get("prerelease")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    {
        return Ok(None);
    }

    let tag_name = root
        .get("tag_name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "release JSON missing tag_name".to_string())?
        .to_string();

    if !is_newer_version(current_version, &tag_name) {
        return Ok(None);
    }

    let version = tag_name.trim_start_matches(['v', 'V']).to_string();
    let tag_release_url = if !tag_name
        .chars()
        .any(|c| c.is_whitespace() || matches!(c, '/' | '?' | '#'))
    {
        Some(format!(
            "https://github.com/aanunthe/benkyou/releases/tag/{tag_name}"
        ))
        .filter(|u| is_allowed_release_url(u))
    } else {
        None
    };
    let release_url = match root.get("html_url").and_then(Value::as_str) {
        Some(u) if is_allowed_release_url(u) => u.to_string(),
        Some(_) => GITHUB_RELEASES_PAGE_URL.to_string(),
        None => tag_release_url.unwrap_or_else(|| GITHUB_RELEASES_PAGE_URL.to_string()),
    };

    let desired_ext = match platform {
        ReleasePlatform::Android => Some(".apk"),
        ReleasePlatform::Ios => Some(".ipa"),
        ReleasePlatform::Other => None,
    };

    let download_url = desired_ext
        .and_then(|ext| {
            root.get("assets")?.as_array()?.iter().find_map(|asset| {
                let url = asset.get("browser_download_url")?.as_str()?;
                let name = asset
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or_default();
                let matches_ext = name.to_ascii_lowercase().ends_with(ext)
                    || url.to_ascii_lowercase().ends_with(ext);
                if matches_ext && url.starts_with(ALLOWED_ASSET_DOWNLOAD_PREFIX) {
                    Some(url.to_string())
                } else {
                    None
                }
            })
        })
        .unwrap_or_else(|| release_url.clone());

    let release_notes = root
        .get("body")
        .and_then(Value::as_str)
        .map(|b| truncate_chars(b, MAX_RELEASE_NOTES_CHARS))
        .unwrap_or_default();

    Ok(Some(UpdateInfo {
        tag_name,
        version,
        download_url,
        release_url,
        release_notes,
    }))
}
