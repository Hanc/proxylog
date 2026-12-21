// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Minimal wish-reader types retained while legacy wish commands are migrated to ZZZ.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Refresh {
    #[default]
    Incremental,
    Full,
}

#[derive(Clone, Debug, Default)]
pub struct ItemIds {
    by_name: HashMap<String, u32>,
}

impl ItemIds {
    pub fn lookup(&self, name: &str) -> Option<u32> {
        self.by_name.get(name).copied()
    }
}
