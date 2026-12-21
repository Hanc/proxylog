// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Minimal sync settings stub (packet capture methods disabled for ZZZ).

use serde::{Deserialize, Serialize};
use tauri::State;

use crate::snapshots::Storage;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Method {
    #[default]
    Auto,
    Pktmon,
    Npcap,
    Raw,
}

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncSettings {
    pub auto_start: bool,
    pub wish_auto_read: bool,
    pub method: Method,
}

#[tauri::command]
pub fn sync_settings(_storage: State<'_, Storage>) -> SyncSettings {
    SyncSettings::default()
}

#[tauri::command]
pub fn set_sync_auto_start(_storage: State<'_, Storage>, _on: bool) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn set_wish_auto_read(_storage: State<'_, Storage>, _on: bool) -> Result<(), String> {
    Ok(())
}

#[tauri::command]
pub fn set_capture_method(_storage: State<'_, Storage>, _method: Method) -> Result<(), String> {
    Ok(())
}
