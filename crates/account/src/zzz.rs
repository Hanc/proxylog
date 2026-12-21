// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Zenless Zone Zero domain types and UIGF v4.0 (`nap`) serialization.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::canonical;

/// Supported UIGF major.minor version for Zenless Zone Zero signal exports.
pub const UIGF_VERSION: &str = "v4.0";

/// Official Zenless Zone Zero attributes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Element {
    Physical,
    Fire,
    Ice,
    Electric,
    Ether,
}

/// Official Zenless Zone Zero agent specialties.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Specialty {
    Attack,
    Stun,
    Anomaly,
    Support,
    Defense,
    Rupture,
}

/// Item rarity rank (`S`, `A`, `B`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rarity {
    S,
    A,
    B,
}

/// Signal Search channels mapped to official `gacha_type` codes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SignalChannel {
    /// Standard Channel (`1001`).
    Stable,
    /// Exclusive Channel (`2001`).
    Exclusive,
    /// W-Engine Channel (`3001`).
    WEngine,
    /// Bangboo Channel (`5001`).
    Bangboo,
}

impl SignalChannel {
    pub const fn gacha_type(self) -> u32 {
        match self {
            Self::Stable => 1001,
            Self::Exclusive => 2001,
            Self::WEngine => 3001,
            Self::Bangboo => 5001,
        }
    }

    pub const fn from_gacha_type(code: u32) -> Option<Self> {
        match code {
            1001 => Some(Self::Stable),
            2001 => Some(Self::Exclusive),
            3001 => Some(Self::WEngine),
            5001 => Some(Self::Bangboo),
            _ => None,
        }
    }

    pub const fn hard_pity(self) -> u32 {
        match self {
            Self::Stable | Self::Exclusive => 90,
            Self::WEngine | Self::Bangboo => 80,
        }
    }
}

/// One Signal Search record in storage or UIGF v4.0 (`nap`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignalRecord {
    pub id: String,
    pub gacha_type: String,
    #[serde(default)]
    pub item_id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub item_type: String,
    #[serde(default)]
    pub rank_type: String,
    pub time: String,
}

/// One account block inside a UIGF v4.0 (`nap`) file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UigfNapAccount {
    pub uid: String,
    #[serde(default = "default_timezone")]
    pub timezone: i32,
    pub list: Vec<SignalRecord>,
}

const fn default_timezone() -> i32 {
    8
}

/// Metadata header of a UIGF v4.0 document.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UigfInfo {
    pub export_timestamp: i64,
    pub export_app: String,
    pub export_app_version: String,
    pub version: String,
}

/// UIGF v4.0 document scoped to Zenless Zone Zero (`nap`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct UigfV4Nap {
    pub info: UigfInfo,
    pub nap: Vec<UigfNapAccount>,
}

/// Errors returned while validating a UIGF v4.0 (`nap`) document.
#[derive(Debug)]
pub enum ZzzParseError {
    Json(serde_json::Error),
    UnsupportedVersion(String),
    MissingNapSection,
}

impl UigfV4Nap {
    pub fn parse(bytes: &[u8]) -> Result<Self, ZzzParseError> {
        let doc: Self = serde_json::from_slice(bytes).map_err(ZzzParseError::Json)?;
        if doc.info.version != UIGF_VERSION {
            return Err(ZzzParseError::UnsupportedVersion(doc.info.version));
        }
        if doc.nap.is_empty() {
            return Err(ZzzParseError::MissingNapSection);
        }
        Ok(doc)
    }

    pub fn to_json_pretty(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

/// Compact summary for a Zenless Zone Zero account snapshot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ZzzSummary {
    pub agents: u32,
    pub wengines: u32,
    pub drive_discs: u32,
    pub bangboos: u32,
    pub polychrome: Option<u64>,
    pub dennies: Option<u64>,
}

/// Drive Disc slot index (`1..=6`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DiscSlot(u8);

impl DiscSlot {
    pub const fn new(slot: u8) -> Option<Self> {
        if slot >= 1 && slot <= 6 {
            Some(Self(slot))
        } else {
            None
        }
    }

    pub const fn get(self) -> u8 {
        self.0
    }
}

/// Daily Battery Charge and activity snapshot (`max_battery = 240`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyStatus {
    pub battery: u32,
    pub max_battery: u32,
    pub daily_errands: u32,
    pub max_daily_errands: u32,
    pub scratch_card_done: bool,
    pub coffee_done: bool,
    pub video_store_opened: bool,
}

impl Default for DailyStatus {
    fn default() -> Self {
        Self {
            battery: 0,
            max_battery: 240,
            daily_errands: 0,
            max_daily_errands: 400,
            scratch_card_done: false,
            coffee_done: false,
            video_store_opened: false,
        }
    }
}

/// Computes a canonical SHA-256 hash over an arbitrary ZZZ snapshot payload.
pub fn snapshot_hash(value: &Value) -> [u8; 32] {
    canonical::hash(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signal_channel_codes_match_uigf() {
        assert_eq!(SignalChannel::from_gacha_type(1001), Some(SignalChannel::Stable));
        assert_eq!(SignalChannel::from_gacha_type(2001), Some(SignalChannel::Exclusive));
        assert_eq!(SignalChannel::from_gacha_type(3001), Some(SignalChannel::WEngine));
        assert_eq!(SignalChannel::from_gacha_type(5001), Some(SignalChannel::Bangboo));
        assert_eq!(SignalChannel::Exclusive.hard_pity(), 90);
        assert_eq!(SignalChannel::WEngine.hard_pity(), 80);
    }

    #[test]
    fn uigf_v4_nap_roundtrip() {
        let doc = UigfV4Nap {
            info: UigfInfo {
                export_timestamp: 1_766_300_000,
                export_app: "ProxyLog".to_string(),
                export_app_version: "0.1.0".to_string(),
                version: UIGF_VERSION.to_string(),
            },
            nap: vec![UigfNapAccount {
                uid: "100000001".to_string(),
                timezone: 8,
                list: vec![SignalRecord {
                    id: "10001".to_string(),
                    gacha_type: "2001".to_string(),
                    item_id: "1091".to_string(),
                    name: "SampleAgent".to_string(),
                    item_type: "Agent".to_string(),
                    rank_type: "4".to_string(),
                    time: "2026-12-21 12:00:00".to_string(),
                }],
            }],
        };

        let json = doc.to_json_pretty().expect("serialize");
        let parsed = UigfV4Nap::parse(json.as_bytes()).expect("parse");
        assert_eq!(parsed.nap.len(), 1);
        assert_eq!(parsed.nap[0].list.len(), 1);
    }
}
