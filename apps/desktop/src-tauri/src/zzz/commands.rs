// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Tauri commands for Zenless Zone Zero login-free data sync and UIGF v4.0 (`nap`).

use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use account::zzz::{SignalRecord, UIGF_VERSION, UigfInfo, UigfNapAccount, UigfV4Nap};
use serde::Serialize;
use tauri::State;

use crate::snapshots::{SnapshotError, Storage};
use crate::zzz::{SyncOutcome, SyncSource, enka, webcache};

/// Result of checking a Zenless Zone Zero install directory for a Signal Search cache URL.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WebCacheCheck {
    pub cache_found: bool,
    pub signal_url_found: bool,
}

/// Checks whether a local ZZZ `webCaches` file exists and contains a Signal Search URL.
/// The extracted URL itself is never logged or returned in plaintext.
#[tauri::command]
pub fn zzz_check_webcache(game_dir: String) -> WebCacheCheck {
    let Some(cache_path) = webcache::find_cache_file(Path::new(&game_dir)) else {
        return WebCacheCheck {
            cache_found: false,
            signal_url_found: false,
        };
    };
    let signal_url_found = fs::read(&cache_path)
        .ok()
        .and_then(|bytes| webcache::extract_latest_signal_url(&bytes))
        .is_some();
    WebCacheCheck {
        cache_found: true,
        signal_url_found,
    }
}

/// Imports a UIGF v4.0 (`nap`) JSON document into the local SQLite database.
#[tauri::command]
pub async fn zzz_import_uigf_nap(
    storage: State<'_, Storage>,
    json: String,
) -> Result<SyncOutcome, SnapshotError> {
    let doc = UigfV4Nap::parse(json.as_bytes()).map_err(|err| {
        SnapshotError::Storage(format!("invalid UIGF v4.0 nap payload: {err:?}"))
    })?;
    let mut inserted_total = 0usize;
    let mut total_signals = 0usize;
    storage.with_db(|db| {
        for account in &doc.nap {
            inserted_total += db.insert_zzz_signals(&account.uid, &account.list)?;
            total_signals += db.count_zzz_signals(&account.uid)? as usize;
        }
        Ok(())
    })?;
    tracing::info!(
        accounts = doc.nap.len(),
        inserted = inserted_total,
        "imported zzz uigf v4 nap records"
    );
    Ok(SyncOutcome {
        source: SyncSource::UigfV4Nap,
        inserted_signals: inserted_total,
        total_signals,
        showcase_updated: false,
    })
}

/// Exports stored ZZZ signal records for `uid` as a pretty-printed UIGF v4.0 (`nap`) JSON string.
#[tauri::command]
pub async fn zzz_export_uigf_nap(
    storage: State<'_, Storage>,
    uid: String,
) -> Result<String, SnapshotError> {
    let list = storage.with_db(|db| db.list_zzz_signals(&uid, None))?;
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    let doc = UigfV4Nap {
        info: UigfInfo {
            export_timestamp: timestamp,
            export_app: "ProxyLog".to_string(),
            export_app_version: env!("CARGO_PKG_VERSION").to_string(),
            version: UIGF_VERSION.to_string(),
        },
        nap: vec![UigfNapAccount {
            uid,
            timezone: 8,
            list,
        }],
    };
    doc.to_json_pretty()
        .map_err(|err| SnapshotError::Storage(format!("failed to serialize UIGF v4.0 nap: {err}")))
}

/// Lists stored ZZZ signal records for `uid`, optionally filtered by `gacha_type`.
#[tauri::command]
pub async fn zzz_list_signals(
    storage: State<'_, Storage>,
    uid: String,
    gacha_type: Option<String>,
) -> Result<Vec<SignalRecord>, SnapshotError> {
    storage.with_db(|db| db.list_zzz_signals(&uid, gacha_type.as_deref()))
}

/// Counts stored ZZZ signal records for `uid`.
#[tauri::command]
pub async fn zzz_count_signals(
    storage: State<'_, Storage>,
    uid: String,
) -> Result<u64, SnapshotError> {
    storage.with_db(|db| db.count_zzz_signals(&uid))
}

/// Validates a Zenless Zone Zero UID (9–10 ASCII digits) for Enka.Network showcase queries.
#[tauri::command]
pub fn zzz_validate_uid(uid: String) -> bool {
    enka::is_valid_uid(&uid)
}

/// Cached Enka.Network ZZZ showcase payload returned to the frontend.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CachedShowcase {
    pub fetched_at: i64,
    pub source: String,
    pub summary: enka::ShowcaseSummary,
    pub payload_json: String,
}

/// Fetches a public ZZZ showcase snapshot from Enka.Network and caches it in SQLite.
#[tauri::command]
pub async fn zzz_fetch_showcase(
    storage: State<'_, Storage>,
    uid: String,
) -> Result<CachedShowcase, SnapshotError> {
    let (payload_json, summary) = enka::fetch_showcase(&uid)
        .await
        .map_err(|err| SnapshotError::Storage(format!("{err:#}")))?;
    let fetched_at = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64);
    storage.with_db(|db| {
        db.save_zzz_showcase(&uid, fetched_at, enka::ENKA_ZZZ_SOURCE, &payload_json)
    })?;
    tracing::info!(
        showcase_count = summary.showcase_count,
        ttl_seconds = summary.ttl_seconds,
        "cached zzz showcase snapshot"
    );
    Ok(CachedShowcase {
        fetched_at,
        source: enka::ENKA_ZZZ_SOURCE.to_string(),
        summary,
        payload_json,
    })
}

/// Loads the last cached ZZZ showcase snapshot for `uid`, if present.
#[tauri::command]
pub async fn zzz_load_showcase(
    storage: State<'_, Storage>,
    uid: String,
) -> Result<Option<CachedShowcase>, SnapshotError> {
    let row = storage.with_db(|db| db.load_zzz_showcase(&uid))?;
    let Some((fetched_at, source, payload_json)) = row else {
        return Ok(None);
    };
    let summary = enka::parse_showcase_summary(&payload_json).unwrap_or(enka::ShowcaseSummary {
        ttl_seconds: 60,
        showcase_count: 0,
    });
    Ok(Some(CachedShowcase {
        fetched_at,
        source,
        summary,
        payload_json,
    }))
}
