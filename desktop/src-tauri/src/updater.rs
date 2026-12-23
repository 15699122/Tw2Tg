use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/15699122/Tw2Tg/releases/latest";
const GITHUB_RELEASES_LIST_URL: &str =
    "https://api.github.com/repos/15699122/Tw2Tg/releases?per_page=20";
const ALLOWED_RELEASE_PAGE_PREFIX: &str = "https://github.com/15699122/Tw2Tg/releases/";
const ALLOWED_DOWNLOAD_PREFIXES: [&str; 3] = [
    "https://github.com/15699122/Tw2Tg/releases/download/",
    "https://objects.githubusercontent.com/",
    "https://release-assets.githubusercontent.com/",
];

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum UpdateChannel {
    #[default]
    Stable,
    Beta,
}

impl UpdateChannel {
    pub fn default_for_build() -> Self {
        if crate::build_channel::release_channel()
            == crate::build_channel::ReleaseChannel::PreRelease
            || env!("CARGO_PKG_VERSION").contains('-')
        {
            Self::Beta
        } else {
            Self::Stable
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct GitHubReleasePayload {
    pub tag_name: String,
    #[serde(default)]
    pub html_url: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub draft: bool,
    #[serde(default)]
    pub assets: Vec<GitHubReleaseAsset>,
}

#[derive(Debug, Clone, Deserialize)]
pub(crate) struct GitHubReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
    pub size: u64,
    #[serde(default)]
    pub digest: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, ts_rs::TS)]
pub(crate) struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub channel: UpdateChannel,
    pub is_prerelease: bool,
    pub update_available: bool,
    pub release_url: String,
    pub release_notes: String,
    pub asset_name: Option<String>,
    pub download_url: Option<String>,
    #[ts(type = "number | null")]
    pub asset_size: Option<u64>,
    pub sha256_hex: Option<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq, ts_rs::TS)]
pub(crate) struct DownloadedUpdateResult {
    pub path: String,
    pub file_name: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
    pub sha256_hex: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum PreToken {
    Numeric(u64),
    Alpha(String),
}

fn tokenize_prerelease(pre: &str) -> Vec<PreToken> {
    let mut tokens = Vec::new();
    for segment in pre.split(['.', '-']).filter(|s| !s.is_empty()) {
        let mut chars = segment.chars().peekable();
        while let Some(&ch) = chars.peek() {
            if ch.is_ascii_digit() {
                let mut num = String::new();
                while let Some(&c) = chars.peek() {
                    if c.is_ascii_digit() {
                        num.push(c);
                        chars.next();
                    } else {
                        break;
                    }
                }
                if let Ok(value) = num.parse::<u64>() {
                    tokens.push(PreToken::Numeric(value));
                } else {
                    tokens.push(PreToken::Alpha(num));
                }
            } else {
                let mut alpha = String::new();
                while let Some(&c) = chars.peek() {
                    if !c.is_ascii_digit() {
                        alpha.push(c.to_ascii_lowercase());
                        chars.next();
                    } else {
                        break;
                    }
                }
                tokens.push(PreToken::Alpha(alpha));
            }
        }
    }
    tokens
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ParsedSemver {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Option<String>,
}

impl ParsedSemver {
    pub fn display_version(&self) -> String {
        match self.pre.as_deref() {
            Some(pre) => format!("{}.{}.{}-{pre}", self.major, self.minor, self.patch),
            None => format!("{}.{}.{}", self.major, self.minor, self.patch),
        }
    }
}

impl Ord for ParsedSemver {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (&self.pre, &other.pre) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Greater,
                (Some(_), None) => Ordering::Less,
                (Some(a), Some(b)) => {
                    let ta = tokenize_prerelease(a);
                    let tb = tokenize_prerelease(b);
                    for (lhs, rhs) in ta.iter().zip(tb.iter()) {
                        let ord = match (lhs, rhs) {
                            (PreToken::Numeric(x), PreToken::Numeric(y)) => x.cmp(y),
                            (PreToken::Numeric(_), PreToken::Alpha(_)) => Ordering::Less,
                            (PreToken::Alpha(_), PreToken::Numeric(_)) => Ordering::Greater,
                            (PreToken::Alpha(x), PreToken::Alpha(y)) => x.cmp(y),
                        };
                        if ord != Ordering::Equal {
                            return ord;
                        }
                    }
                    ta.len().cmp(&tb.len())
                }
            })
    }
}

impl PartialOrd for ParsedSemver {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

pub(crate) fn parse_semver(raw: &str) -> Option<ParsedSemver> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    if trimmed.is_empty() || trimmed.contains('+') {
        return None;
    }
    let (core, pre) = match trimmed.split_once('-') {
        Some((c, p)) => {
            let p = p.trim();
            if p.is_empty() {
                return None;
            }
            (c, Some(p.to_owned()))
        }
        None => (trimmed, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    Some(ParsedSemver {
        major,
        minor,
        patch,
        pre,
    })
}

pub(crate) fn is_newer_release_for_channel(
    current_version: &str,
    latest_tag: &str,
    channel: UpdateChannel,
) -> bool {
    let (Some(current), Some(latest)) = (parse_semver(current_version), parse_semver(latest_tag))
    else {
        return false;
    };
    if channel == UpdateChannel::Stable && latest.pre.is_some() {
        return false;
    }
    latest > current
}

pub(crate) fn parse_sha256_digest(digest: Option<&str>) -> Option<String> {
    let raw = digest?.trim();
    let hex = raw
        .strip_prefix("sha256:")
        .or_else(|| raw.strip_prefix("SHA256:"))
        .unwrap_or(raw);
    if hex.len() == 64 && hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        Some(hex.to_ascii_lowercase())
    } else {
        None
    }
}

pub(crate) fn is_allowed_download_url(url: &str) -> bool {
    ALLOWED_DOWNLOAD_PREFIXES
        .iter()
        .any(|prefix| url.starts_with(prefix))
}

pub(crate) fn is_safe_update_filename(name: &str) -> bool {
    !name.is_empty()
        && !name.contains('/')
        && !name.contains('\\')
        && !name.contains("..")
        && name.starts_with("XArchive-v")
        && (name.ends_with(".exe") || name.ends_with(".7z"))
}

pub(crate) fn parse_github_release_response_for_channel(
    current_version: &str,
    payload: &GitHubReleasePayload,
    channel: UpdateChannel,
) -> Result<UpdateCheckResult, String> {
    if payload.draft {
        return Err("release endpoint returned a draft release".to_owned());
    }
    if channel == UpdateChannel::Stable && payload.prerelease {
        return Err("latest release endpoint returned a draft or prerelease".to_owned());
    }
    let latest_semver = parse_semver(&payload.tag_name)
        .ok_or_else(|| format!("unsupported release tag format: {}", payload.tag_name))?;
    if channel == UpdateChannel::Stable && latest_semver.pre.is_some() {
        return Err(format!(
            "unsupported release tag format: {}",
            payload.tag_name
        ));
    }
    let is_prerelease = payload.prerelease || latest_semver.pre.is_some();
    let latest_version = latest_semver.display_version();
    let update_available =
        is_newer_release_for_channel(current_version, &payload.tag_name, channel);
    let tag_trimmed = payload.tag_name.trim();
    let candidate_names = [
        format!("XArchive-{tag_trimmed}-windows-x64.exe"),
        format!("XArchive-{tag_trimmed}-windows-x64-full.7z"),
        format!("XArchive-{tag_trimmed}-windows-x64.7z"),
    ];
    let selected = candidate_names
        .iter()
        .find_map(|expected| payload.assets.iter().find(|asset| asset.name == *expected));
    let (asset_name, download_url, asset_size, sha256_hex) = match selected {
        Some(asset) if is_allowed_download_url(&asset.browser_download_url) => (
            Some(asset.name.clone()),
            Some(asset.browser_download_url.clone()),
            Some(asset.size),
            parse_sha256_digest(asset.digest.as_deref()),
        ),
        _ => (None, None, None, None),
    };
    let release_url = if payload.html_url.starts_with(ALLOWED_RELEASE_PAGE_PREFIX) {
        payload.html_url.clone()
    } else {
        format!("https://github.com/15699122/Tw2Tg/releases/tag/{tag_trimmed}")
    };
    let release_notes = payload
        .body
        .as_deref()
        .unwrap_or("")
        .trim()
        .chars()
        .take(1200)
        .collect::<String>();
    Ok(UpdateCheckResult {
        current_version: current_version
            .trim()
            .trim_start_matches(['v', 'V'])
            .to_owned(),
        latest_version,
        channel,
        is_prerelease,
        update_available,
        release_url,
        release_notes,
        asset_name,
        download_url,
        asset_size,
        sha256_hex,
    })
}

#[cfg(test)]
pub(crate) fn parse_github_release_response(
    current_version: &str,
    payload: &GitHubReleasePayload,
) -> Result<UpdateCheckResult, String> {
    parse_github_release_response_for_channel(current_version, payload, UpdateChannel::Stable)
}

pub(crate) fn select_latest_release_for_channel(
    current_version: &str,
    payloads: &[GitHubReleasePayload],
    channel: UpdateChannel,
) -> Result<UpdateCheckResult, String> {
    let best = payloads
        .iter()
        .filter(|payload| !payload.draft)
        .filter(|payload| channel == UpdateChannel::Beta || !payload.prerelease)
        .filter_map(|payload| {
            let semver = parse_semver(&payload.tag_name)?;
            if channel == UpdateChannel::Stable && semver.pre.is_some() {
                return None;
            }
            Some((semver, payload))
        })
        .max_by(|(lhs, _), (rhs, _)| lhs.cmp(rhs))
        .map(|(_, payload)| payload)
        .ok_or_else(|| "GitHub Releases 中未找到符合当前更新通道的版本".to_owned())?;
    parse_github_release_response_for_channel(current_version, best, channel)
}

pub(crate) fn verify_update_payload(
    bytes: &[u8],
    expected_size: u64,
    expected_sha256_hex: &str,
) -> Result<String, String> {
    if bytes.is_empty() {
        return Err("downloaded update payload is empty".to_owned());
    }
    if expected_size == 0 || bytes.len() as u64 != expected_size {
        return Err(format!(
            "update size mismatch: expected {expected_size} bytes, got {}",
            bytes.len()
        ));
    }
    let normalized_expected = parse_sha256_digest(Some(expected_sha256_hex))
        .ok_or_else(|| "missing or invalid SHA-256 digest for update verification".to_owned())?;
    let actual_hex = xarchive_core::encode_hex_lower(&Sha256::digest(bytes));
    if actual_hex != normalized_expected {
        return Err(format!(
            "update SHA-256 mismatch: expected {normalized_expected}, got {actual_hex}"
        ));
    }
    Ok(actual_hex)
}

pub(crate) fn check_latest_release(
    current_version: &str,
    channel: UpdateChannel,
    network_config: &crate::config::NetworkConfig,
) -> Result<UpdateCheckResult, String> {
    let url = match channel {
        UpdateChannel::Stable => GITHUB_LATEST_RELEASE_URL,
        UpdateChannel::Beta => GITHUB_RELEASES_LIST_URL,
    };
    let network = crate::proxy::ProxyHttpClient::from_config(network_config);
    let mut last_error = String::from("no proxy candidate was available");
    for (client, candidate) in network.candidates_for(url)? {
        let label = candidate.redacted();
        let outcome = client
            .get(url)
            .timeout(Duration::from_secs(15))
            .header("Accept", "application/vnd.github+json")
            .header("User-Agent", format!("XArchive/{current_version}"))
            .send()
            .map_err(|error| format!("update check request failed: {error}"))
            .and_then(|response| {
                if !response.status().is_success() {
                    return Err(format!(
                        "GitHub release check returned HTTP {}",
                        response.status()
                    ));
                }
                match channel {
                    UpdateChannel::Stable => response
                        .json::<GitHubReleasePayload>()
                        .map_err(|error| format!("invalid GitHub release JSON: {error}"))
                        .and_then(|payload| {
                            parse_github_release_response_for_channel(
                                current_version,
                                &payload,
                                UpdateChannel::Stable,
                            )
                        }),
                    UpdateChannel::Beta => response
                        .json::<Vec<GitHubReleasePayload>>()
                        .map_err(|error| format!("invalid GitHub releases JSON: {error}"))
                        .and_then(|payloads| {
                            select_latest_release_for_channel(
                                current_version,
                                &payloads,
                                UpdateChannel::Beta,
                            )
                        }),
                }
            });
        match outcome {
            Ok(result) => return Ok(result),
            Err(error) => last_error = format!("{error} (via {label})"),
        }
    }
    Err(last_error)
}

pub(crate) fn download_and_verify_update(
    updates_dir: &Path,
    download_url: &str,
    asset_name: &str,
    expected_size: u64,
    expected_sha256_hex: &str,
    network_config: &crate::config::NetworkConfig,
) -> Result<DownloadedUpdateResult, String> {
    if !is_allowed_download_url(download_url) {
        return Err("refusing update download from untrusted URL".to_owned());
    }
    if !is_safe_update_filename(asset_name) {
        return Err("refusing update download with unsafe asset filename".to_owned());
    }
    let normalized_expected = parse_sha256_digest(Some(expected_sha256_hex))
        .ok_or_else(|| "refusing update download without a valid SHA-256 digest".to_owned())?;
    fs::create_dir_all(updates_dir).map_err(|error| error.to_string())?;
    let final_path: PathBuf = updates_dir.join(asset_name);
    let temp_path: PathBuf = updates_dir.join(format!("{asset_name}.{}.tmp", std::process::id()));

    let network = crate::proxy::ProxyHttpClient::from_config(network_config);
    let mut last_error = String::from("no proxy candidate was available");
    for (client, candidate) in network.candidates_for(download_url)? {
        let label = candidate.redacted();
        let outcome = client
            .get(download_url)
            .timeout(Duration::from_secs(120))
            .header("User-Agent", "XArchive-Updater")
            .send()
            .map_err(|error| format!("update download failed: {error}"))
            .and_then(|response| {
                if !response.status().is_success() {
                    return Err(format!(
                        "update download returned HTTP {}",
                        response.status()
                    ));
                }
                response
                    .bytes()
                    .map_err(|error| format!("failed to read update payload: {error}"))
            });
        match outcome {
            Ok(bytes) => {
                let verified_hex =
                    verify_update_payload(&bytes, expected_size, &normalized_expected)?;
                let write_result = (|| -> Result<(), String> {
                    fs::write(&temp_path, &bytes).map_err(|error| error.to_string())?;
                    if final_path.exists() {
                        fs::remove_file(&final_path).map_err(|error| error.to_string())?;
                    }
                    fs::rename(&temp_path, &final_path).map_err(|error| error.to_string())?;
                    Ok(())
                })();
                if write_result.is_err() {
                    let _ = fs::remove_file(&temp_path);
                }
                write_result?;
                return Ok(DownloadedUpdateResult {
                    path: final_path.display().to_string(),
                    file_name: asset_name.to_owned(),
                    size_bytes: bytes.len() as u64,
                    sha256_hex: verified_hex,
                });
            }
            Err(error) => last_error = format!("{error} (via {label})"),
        }
    }
    Err(last_error)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn semver_comparison_handles_v_prefix_and_channel_rules() {
        assert!(is_newer_release_for_channel(
            "0.2.1",
            "v0.3.0",
            UpdateChannel::Stable
        ));
        assert!(!is_newer_release_for_channel(
            "0.2.1",
            "v0.2.1",
            UpdateChannel::Stable
        ));
        assert!(!is_newer_release_for_channel(
            "0.3.0",
            "v0.2.1",
            UpdateChannel::Stable
        ));
        assert!(!is_newer_release_for_channel(
            "0.2.1",
            "v0.3.0-rc.1",
            UpdateChannel::Stable
        ));
        assert!(is_newer_release_for_channel(
            "0.4.0",
            "v0.5.0-pre1",
            UpdateChannel::Beta
        ));
        assert!(is_newer_release_for_channel(
            "0.5.0-pre3",
            "v0.5.0",
            UpdateChannel::Stable
        ));
        assert!(is_newer_release_for_channel(
            "0.5.0-pre3",
            "v0.5.0",
            UpdateChannel::Beta
        ));
        assert!(!is_newer_release_for_channel(
            "0.5.0",
            "v0.5.0-pre3",
            UpdateChannel::Beta
        ));
        let parsed = parse_semver("v1.2.3").expect("stable semver");
        assert_eq!((parsed.major, parsed.minor, parsed.patch), (1, 2, 3));
        assert!(parsed.pre.is_none());
    }

    #[test]
    fn parse_github_release_extracts_verified_windows_asset() {
        let payload = GitHubReleasePayload {
            tag_name: "v0.3.0".to_owned(),
            html_url: "https://github.com/15699122/Tw2Tg/releases/tag/v0.3.0".to_owned(),
            body: Some("Release notes body".to_owned()),
            prerelease: false,
            draft: false,
            assets: vec![GitHubReleaseAsset {
                name: "XArchive-v0.3.0-windows-x64.exe".to_owned(),
                browser_download_url:
                    "https://github.com/15699122/Tw2Tg/releases/download/v0.3.0/XArchive-v0.3.0-windows-x64.exe"
                        .to_owned(),
                size: 12345,
                digest: Some(format!("sha256:{}", "a".repeat(64))),
            }],
        };
        let parsed = parse_github_release_response("0.2.1", &payload).expect("parsed");
        assert!(parsed.update_available);
        assert_eq!(parsed.latest_version, "0.3.0");
        assert_eq!(
            parsed.asset_name.as_deref(),
            Some("XArchive-v0.3.0-windows-x64.exe")
        );
        assert_eq!(parsed.sha256_hex.as_deref(), Some("a".repeat(64).as_str()));
    }

    #[test]
    fn verify_update_payload_fails_closed_on_tamper_or_size_mismatch() {
        let payload = b"portable-update-bytes";
        let expected_hex = xarchive_core::encode_hex_lower(&Sha256::digest(payload));
        assert_eq!(
            verify_update_payload(payload, payload.len() as u64, &expected_hex).unwrap(),
            expected_hex
        );
        assert!(verify_update_payload(b"", 0, &expected_hex).is_err());
        assert!(verify_update_payload(payload, 999, &expected_hex).is_err());
        assert!(verify_update_payload(payload, payload.len() as u64, &"0".repeat(64)).is_err());
        assert!(verify_update_payload(payload, payload.len() as u64, "bad").is_err());
    }

    #[test]
    fn untrusted_urls_and_traversal_filenames_are_refused() {
        assert!(is_allowed_download_url(
            "https://github.com/15699122/Tw2Tg/releases/download/v0.3.0/XArchive-v0.3.0-windows-x64.exe"
        ));
        assert!(!is_allowed_download_url(
            "https://evil.example/XArchive-v0.3.0-windows-x64.exe"
        ));
        assert!(is_safe_update_filename("XArchive-v0.3.0-windows-x64.exe"));
        assert!(!is_safe_update_filename(
            "../XArchive-v0.3.0-windows-x64.exe"
        ));
        assert!(!is_safe_update_filename("payload.bat"));
    }

    #[test]
    fn beta_channel_compares_prereleases_and_selects_highest_non_draft() {
        assert!(is_newer_release_for_channel(
            "0.5.0-pre1",
            "v0.5.0-pre2",
            UpdateChannel::Beta
        ));
        assert!(is_newer_release_for_channel(
            "0.5.0-pre2",
            "v0.5.0-pre10",
            UpdateChannel::Beta
        ));
        assert!(is_newer_release_for_channel(
            "0.5.0-pre2",
            "v0.5.0",
            UpdateChannel::Beta
        ));
        assert!(is_newer_release_for_channel(
            "0.5.0-pre2",
            "v0.5.0",
            UpdateChannel::Stable
        ));
        assert!(!is_newer_release_for_channel(
            "0.5.0-pre2",
            "v0.5.0-pre3",
            UpdateChannel::Stable
        ));

        let releases = vec![
            GitHubReleasePayload {
                tag_name: "v0.4.2".to_owned(),
                html_url: "https://github.com/15699122/Tw2Tg/releases/tag/v0.4.2".to_owned(),
                body: Some("Stable".to_owned()),
                prerelease: false,
                draft: false,
                assets: vec![],
            },
            GitHubReleasePayload {
                tag_name: "v0.5.0-pre3".to_owned(),
                html_url: "https://github.com/15699122/Tw2Tg/releases/tag/v0.5.0-pre3".to_owned(),
                body: Some("Draft".to_owned()),
                prerelease: true,
                draft: true,
                assets: vec![],
            },
            GitHubReleasePayload {
                tag_name: "v0.5.0-pre2".to_owned(),
                html_url: "https://github.com/15699122/Tw2Tg/releases/tag/v0.5.0-pre2".to_owned(),
                body: Some("Beta notes".to_owned()),
                prerelease: true,
                draft: false,
                assets: vec![GitHubReleaseAsset {
                    name: "XArchive-v0.5.0-pre2-windows-x64-full.7z".to_owned(),
                    browser_download_url:
                        "https://github.com/15699122/Tw2Tg/releases/download/v0.5.0-pre2/XArchive-v0.5.0-pre2-windows-x64-full.7z"
                            .to_owned(),
                    size: 54321,
                    digest: Some(format!("sha256:{}", "b".repeat(64))),
                }],
            },
        ];

        let beta = select_latest_release_for_channel("0.5.0-pre1", &releases, UpdateChannel::Beta)
            .expect("beta release");
        assert_eq!(beta.latest_version, "0.5.0-pre2");
        assert!(beta.is_prerelease);
        assert!(beta.update_available);
        assert_eq!(beta.channel, UpdateChannel::Beta);
        assert_eq!(
            beta.asset_name.as_deref(),
            Some("XArchive-v0.5.0-pre2-windows-x64-full.7z")
        );

        let stable = select_latest_release_for_channel("0.4.1", &releases, UpdateChannel::Stable)
            .expect("stable release");
        assert_eq!(stable.latest_version, "0.4.2");
        assert!(!stable.is_prerelease);
        assert!(stable.update_available);
    }
}
