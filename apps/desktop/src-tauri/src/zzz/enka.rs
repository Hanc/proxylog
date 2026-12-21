// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Enka.Network Zenless Zone Zero public UID showcase client helpers.
//!
//! No account login or Cookie is required: only players' publicly shared
//! showcase agents and drive discs are returned.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Base endpoint for public ZZZ showcase queries.
pub const ENKA_ZZZ_ENDPOINT: &str = "https://enka.network/api/zzz/uid";

/// Source tag persisted in `zzz_showcase.source`.
pub const ENKA_ZZZ_SOURCE: &str = "enka_zzz";

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

/// Validates a Zenless Zone Zero UID (digits only, 9–10 characters).
pub fn is_valid_uid(uid: &str) -> bool {
    (9..=10).contains(&uid.len()) && uid.bytes().all(|b| b.is_ascii_digit())
}

/// Builds the public Enka.Network ZZZ showcase URL for `uid`.
pub fn showcase_url(uid: &str) -> Option<String> {
    if !is_valid_uid(uid) {
        return None;
    }
    Some(format!("{ENKA_ZZZ_ENDPOINT}/{uid}"))
}

/// Minimal normalized header returned to the frontend without exposing raw internals.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShowcaseSummary {
    pub ttl_seconds: u64,
    pub showcase_count: usize,
}

/// Parses `ttl` and `AvatarList` length from an Enka ZZZ JSON payload.
pub fn parse_showcase_summary(payload_json: &str) -> Result<ShowcaseSummary> {
    let value: Value = serde_json::from_str(payload_json).context("invalid showcase JSON")?;
    let ttl_seconds = value.get("ttl").and_then(Value::as_u64).unwrap_or(60);
    let showcase_count = value
        .get("PlayerInfo")
        .and_then(|p| p.get("ShowcaseDetail"))
        .and_then(|d| d.get("AvatarList"))
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    Ok(ShowcaseSummary {
        ttl_seconds,
        showcase_count,
    })
}

/// Fetches a public Zenless Zone Zero showcase JSON snapshot from Enka.Network.
/// Never logs the UID or response body.
pub async fn fetch_showcase(uid: &str) -> Result<(String, ShowcaseSummary)> {
    let url = showcase_url(uid).context("invalid Zenless Zone Zero UID")?;
    let client = reqwest::Client::builder()
        .user_agent(crate::user_agent::moongazer())
        .timeout(REQUEST_TIMEOUT)
        .build()
        .context("failed to build HTTP client")?;
    let response = client
        .get(url)
        .send()
        .await
        .context("failed to request Enka ZZZ showcase")?;
    let status = response.status();
    if !status.is_success() {
        bail!("Enka ZZZ showcase returned HTTP {status}");
    }
    let body = response
        .text()
        .await
        .context("failed to read Enka ZZZ showcase response")?;
    let summary = parse_showcase_summary(&body)?;
    Ok((body, summary))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_uids() {
        assert!(is_valid_uid("100000001"));
        assert!(is_valid_uid("1000000001"));
        assert!(!is_valid_uid("12345"));
        assert!(!is_valid_uid("10000abc1"));
        assert_eq!(
            showcase_url("100000001").as_deref(),
            Some("https://enka.network/api/zzz/uid/100000001")
        );
    }
}
