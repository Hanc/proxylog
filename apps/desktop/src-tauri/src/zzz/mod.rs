// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Zenless Zone Zero login-free synchronization providers.
//!
//! Phase 1 supports:
//! - Local `webCaches` Signal Search URL discovery (`webcache`)
//! - UIGF v4.0 (`nap`) JSON import/export (`account::zzz`)
//! - Enka.Network ZZZ public UID showcase (`enka`)

pub mod commands;
pub mod enka;
pub mod webcache;

use serde::{Deserialize, Serialize};

/// Identifiers for available ZZZ sync sources.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SyncSource {
    WebCache,
    UigfV4Nap,
    EnkaShowcase,
}

/// Summary returned after a sync operation (counts and timestamps only; no account identifiers).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncOutcome {
    pub source: SyncSource,
    pub inserted_signals: usize,
    pub total_signals: usize,
    pub showcase_updated: bool,
}
