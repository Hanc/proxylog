// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

//! Persistent storage for Zenless Zone Zero signal records (`nap`) and
//! cached public showcase snapshots (e.g. Enka.Network ZZZ).

use account::zzz::SignalRecord;
use anyhow::Result;
use rusqlite::{OptionalExtension, Transaction, params};

use super::Db;

/// Creates tables for Zenless Zone Zero signal search records and showcase cache.
pub(super) fn create_zzz_tables(tx: &Transaction<'_>) -> Result<()> {
    tx.execute_batch(
        "
        CREATE TABLE zzz_signals (
            uid TEXT NOT NULL,
            id TEXT NOT NULL,
            -- Official channel code: 1001, 2001, 3001 or 5001.
            gacha_type TEXT NOT NULL,
            item_id TEXT NOT NULL DEFAULT '',
            name TEXT NOT NULL DEFAULT '',
            item_type TEXT NOT NULL DEFAULT '',
            rank_type TEXT NOT NULL DEFAULT '',
            -- Source timestamp string (local server timezone).
            time TEXT NOT NULL,
            PRIMARY KEY (uid, id)
        ) WITHOUT ROWID;

        CREATE INDEX idx_zzz_signals_channel
            ON zzz_signals (uid, gacha_type, time DESC);

        CREATE TABLE zzz_showcase (
            uid TEXT PRIMARY KEY,
            fetched_at INTEGER NOT NULL,
            source TEXT NOT NULL,
            payload_json TEXT NOT NULL
        );
        ",
    )?;
    Ok(())
}

impl Db {
    /// Inserts signal search records for `uid`, skipping duplicates by `(uid, id)`.
    /// Returns the number of newly inserted rows.
    pub fn insert_zzz_signals(&mut self, uid: &str, records: &[SignalRecord]) -> Result<usize> {
        let tx = self.conn.transaction()?;
        let mut inserted = 0usize;
        {
            let mut stmt = tx.prepare(
                "
                INSERT OR IGNORE INTO zzz_signals
                    (uid, id, gacha_type, item_id, name, item_type, rank_type, time)
                VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                ",
            )?;
            for rec in records {
                let changed = stmt.execute(params![
                    uid,
                    rec.id,
                    rec.gacha_type,
                    rec.item_id,
                    rec.name,
                    rec.item_type,
                    rec.rank_type,
                    rec.time,
                ])?;
                inserted += changed;
            }
        }
        tx.commit()?;
        Ok(inserted)
    }

    /// Lists stored signal search records for `uid`, optionally filtered by `gacha_type`.
    pub fn list_zzz_signals(
        &self,
        uid: &str,
        gacha_type: Option<&str>,
    ) -> Result<Vec<SignalRecord>> {
        let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<SignalRecord> {
            Ok(SignalRecord {
                id: row.get(0)?,
                gacha_type: row.get(1)?,
                item_id: row.get(2)?,
                name: row.get(3)?,
                item_type: row.get(4)?,
                rank_type: row.get(5)?,
                time: row.get(6)?,
            })
        };

        let mut records = Vec::new();
        match gacha_type {
            Some(ch) => {
                let mut stmt = self.conn.prepare(
                    "
                    SELECT id, gacha_type, item_id, name, item_type, rank_type, time
                    FROM zzz_signals
                    WHERE uid = ?1 AND gacha_type = ?2
                    ORDER BY time DESC, id DESC
                    ",
                )?;
                let rows = stmt.query_map(params![uid, ch], map_row)?;
                for row in rows {
                    records.push(row?);
                }
            }
            None => {
                let mut stmt = self.conn.prepare(
                    "
                    SELECT id, gacha_type, item_id, name, item_type, rank_type, time
                    FROM zzz_signals
                    WHERE uid = ?1
                    ORDER BY time DESC, id DESC
                    ",
                )?;
                let rows = stmt.query_map(params![uid], map_row)?;
                for row in rows {
                    records.push(row?);
                }
            }
        }
        Ok(records)
    }

    /// Counts stored signal records for `uid`.
    pub fn count_zzz_signals(&self, uid: &str) -> Result<u64> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM zzz_signals WHERE uid = ?1",
            params![uid],
            |row| row.get(0),
        )?;
        Ok(count.max(0) as u64)
    }

    /// Saves the latest raw JSON showcase snapshot for `uid`.
    pub fn save_zzz_showcase(
        &self,
        uid: &str,
        fetched_at: i64,
        source: &str,
        payload_json: &str,
    ) -> Result<()> {
        self.conn.execute(
            "
            INSERT INTO zzz_showcase (uid, fetched_at, source, payload_json)
            VALUES (?1, ?2, ?3, ?4)
            ON CONFLICT(uid) DO UPDATE SET
                fetched_at = excluded.fetched_at,
                source = excluded.source,
                payload_json = excluded.payload_json
            ",
            params![uid, fetched_at, source, payload_json],
        )?;
        Ok(())
    }

    /// Loads the cached showcase JSON snapshot for `uid`, if present.
    pub fn load_zzz_showcase(&self, uid: &str) -> Result<Option<(i64, String, String)>> {
        self.conn
            .query_row(
                "SELECT fetched_at, source, payload_json FROM zzz_showcase WHERE uid = ?1",
                params![uid],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .optional()
            .map_err(Into::into)
    }
}
