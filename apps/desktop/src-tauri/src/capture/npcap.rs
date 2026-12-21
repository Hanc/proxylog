// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Disabled Npcap commands stub: Phase 1 ZZZ sync does not require Npcap.

use serde::Serialize;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NpcapStatus {
    pub installed: bool,
    pub admin_only: bool,
}

#[tauri::command]
pub fn check_npcap() -> NpcapStatus {
    NpcapStatus::default()
}

#[tauri::command]
pub async fn install_npcap() -> Result<(), String> {
    Err("Npcap is not used by ProxyLog".to_string())
}

#[tauri::command]
pub fn open_npcap_page() -> Result<(), String> {
    Ok(())
}
