// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Locates Zenless Zone Zero Signal Search (`getGachaLog`) URLs inside the
//! game's embedded browser cache (`webCaches/Cache/Cache_Data/data_2`).
//!
//! Never log extracted URLs or `authkey` query parameters.

use std::fs;
use std::path::{Path, PathBuf};

/// Known executable folder names under a Zenless Zone Zero install directory.
pub const GAME_DATA_DIRS: &[&str] = &["ZenlessZoneZero_Data"];

/// Resolves the newest `webCaches/.../Cache/Cache_Data/data_2` file under `game_dir`.
pub fn find_cache_file(game_dir: &Path) -> Option<PathBuf> {
    for data_dir in GAME_DATA_DIRS {
        let web_caches = game_dir.join(data_dir).join("webCaches");
        let Ok(entries) = fs::read_dir(&web_caches) else {
            continue;
        };
        let mut best: Option<(std::time::SystemTime, PathBuf)> = None;
        for entry in entries.flatten() {
            let candidate = entry.path().join("Cache").join("Cache_Data").join("data_2");
            let Ok(meta) = fs::metadata(&candidate) else {
                continue;
            };
            let modified = meta.modified().unwrap_or(std::time::UNIX_EPOCH);
            if best.as_ref().is_none_or(|(prev, _)| modified > *prev) {
                best = Some((modified, candidate));
            }
        }
        if let Some((_, path)) = best {
            return Some(path);
        }
    }
    None
}

/// Extracts the latest `getGachaLog` URL containing `authkey=` from raw cache bytes.
pub fn extract_latest_signal_url(bytes: &[u8]) -> Option<String> {
    const MARKER: &[u8] = b"https://";
    let mut latest: Option<String> = None;
    let mut offset = 0usize;

    while let Some(rel) = bytes[offset..].windows(MARKER.len()).position(|w| w == MARKER) {
        let start = offset + rel;
        let end = bytes[start..]
            .iter()
            .position(|&b| b == 0 || b <= 0x20 || b >= 0x7f)
            .map_or(bytes.len(), |len| start + len);
        if let Ok(url) = std::str::from_utf8(&bytes[start..end])
            && url.contains("getGachaLog")
            && url.contains("authkey=")
            && (url.contains("nap_api") || url.contains("mihoyo.com") || url.contains("hoyoverse.com"))
        {
            latest = Some(url.to_string());
        }
        offset = start + MARKER.len();
    }

    latest
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_last_valid_signal_url() {
        let payload = b"noise\0https://public-operation-nap.mihoyo.com/common/gacha_record/api/getGachaLog?authkey=AAA&gacha_type=2001\0more\0https://public-operation-nap.mihoyo.com/common/gacha_record/api/getGachaLog?authkey=BBB&gacha_type=2001\0";
        let found = extract_latest_signal_url(payload).expect("url should be found");
        assert!(found.contains("authkey=BBB"));
    }

    #[test]
    fn ignores_non_signal_urls() {
        let payload = b"https://example.com/hello\0";
        assert!(extract_latest_signal_url(payload).is_none());
    }
}
