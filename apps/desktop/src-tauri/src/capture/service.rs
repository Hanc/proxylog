// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Minimal `AutoSync` service stub replacing Genshin Impact's packet capture supervisor.

use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use serde::Serialize;
use tauri::AppHandle;

use super::settings::Method;
use super::wishes::Refresh;
use crate::snapshots::SnapshotError;
use crate::wishes::{ArchiveSelection, DeleteArchiveResult};

pub const STATUS_EVENT: &str = "capture-status";
pub(crate) const GAME_PROCESSES: [&str; 2] = ["ZenlessZoneZero.exe", "ZenlessZoneZero.exe"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    #[default]
    Off,
    Starting,
    WaitingGame,
    WaitingLogin,
    Connected,
    Interrupted,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub uid: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub phase: Phase,
    pub message: Option<String>,
    pub entered: bool,
    pub account: Option<Account>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum GameEvent {
    Locked { guid: u64, locked: bool },
    Equipped { guids: Vec<u64> },
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Batch {
    pub id: i64,
}

#[derive(Default)]
pub struct AutoSync;

impl AutoSync {
    pub fn spawn(_app: &AppHandle, _owner: Option<isize>, _shown: bool) -> Self {
        Self
    }

    pub fn watch_game(&self) -> Receiver<GameEvent> {
        let (_tx, rx) = mpsc::channel();
        rx
    }

    pub fn save_changes(&self, _wait: Duration) {}

    pub fn status(&self) -> Status {
        Status::default()
    }

    pub fn shutdown(&self) -> bool {
        true
    }

    pub fn update_failed(&self) {}

    pub fn set_wish_auto_read(&self, _on: bool) {}

    pub fn cancel_wish_read(&self) {}

    pub async fn delete_account(
        &self,
        _uid: Option<u64>,
        _snapshots: Vec<i64>,
        _settings: Vec<String>,
    ) -> Result<bool, SnapshotError> {
        Ok(false)
    }

    pub async fn delete_wish_archive(
        &self,
        _selection: ArchiveSelection,
    ) -> Result<DeleteArchiveResult, SnapshotError> {
        Ok(DeleteArchiveResult::Changed)
    }

    pub async fn refresh_wishes(&self, _uid: u64, _all: bool) -> Refresh {
        Refresh::NoKey
    }

    pub async fn read_wish_link(&self, _url: String) -> bool {
        false
    }

    pub async fn wish_link(&self, _uid: u64) -> Option<String> {
        None
    }

    pub fn set_method(&self, _method: Method) {}

    pub fn npcap_installed(&self) {}
}

#[tauri::command]
pub fn capture_status(sync: tauri::State<'_, AutoSync>) -> Status {
    sync.status()
}

#[tauri::command]
pub fn capture_changes(_sync: tauri::State<'_, AutoSync>) -> Vec<Batch> {
    Vec::new()
}

#[tauri::command]
pub fn capture_start(_sync: tauri::State<'_, AutoSync>) {}

#[tauri::command]
pub fn capture_stop(_sync: tauri::State<'_, AutoSync>) {}

#[tauri::command]
pub fn capture_save_now(_sync: tauri::State<'_, AutoSync>) {}

pub fn needs_elevation(_method: Method, _npcap_admin_only: impl FnOnce() -> bool) -> bool {
    false
}
