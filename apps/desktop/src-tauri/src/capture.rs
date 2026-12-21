// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Minimal capture compatibility layer for ProxyLog (Zenless Zone Zero).
//!
//! Genshin Impact's `teyvatme-*` packet-capture decoder, `pktmon` backend, and
//! raw socket capture have been stripped. ProxyLog uses login-free ZZZ sync
//! sources implemented under `crate::zzz`.

#[cfg(windows)]
pub mod grant;
pub mod helper;
pub mod npcap;
pub mod service;
pub mod settings;
pub mod wishes;

pub use wishes::{ItemIds, Refresh};

/// Legacy decoder thread name retained for the panic hook in `main.rs`.
pub const DECODER_THREAD: &str = "proxylog-decoder";
