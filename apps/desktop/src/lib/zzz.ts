// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

import { invoke } from "@tauri-apps/api/core"

export type ZzzSyncSource = "web_cache" | "uigf_v4_nap" | "enka_showcase"

export type ZzzSignalRecord = {
  id: string
  gacha_type: string
  item_id: string
  name: string
  item_type: string
  rank_type: string
  time: string
}

export type ZzzSyncOutcome = {
  source: ZzzSyncSource
  insertedSignals: number
  totalSignals: number
  showcaseUpdated: boolean
}

export type ZzzWebCacheCheck = {
  cacheFound: boolean
  signalUrlFound: boolean
}

export const ZZZ_CHANNELS = {
  stable: { code: "1001", hardPity: 90 },
  exclusive: { code: "2001", hardPity: 90 },
  wengine: { code: "3001", hardPity: 80 },
  bangboo: { code: "5001", hardPity: 80 },
} as const

export function zzzCheckWebCache(gameDir: string) {
  return invoke<ZzzWebCacheCheck>("zzz_check_webcache", { gameDir })
}

export function zzzImportUigfNap(json: string) {
  return invoke<ZzzSyncOutcome>("zzz_import_uigf_nap", { json })
}

export function zzzExportUigfNap(uid: string) {
  return invoke<string>("zzz_export_uigf_nap", { uid })
}

export function zzzListSignals(uid: string, gachaType?: string) {
  return invoke<ZzzSignalRecord[]>("zzz_list_signals", {
    uid,
    gachaType: gachaType ?? null,
  })
}

export function zzzCountSignals(uid: string) {
  return invoke<number>("zzz_count_signals", { uid })
}

export type ZzzShowcaseSummary = {
  ttlSeconds: number
  showcaseCount: number
}

export type ZzzCachedShowcase = {
  fetchedAt: number
  source: string
  summary: ZzzShowcaseSummary
  payloadJson: string
}

export function zzzValidateUid(uid: string) {
  return invoke<boolean>("zzz_validate_uid", { uid })
}

export function zzzFetchShowcase(uid: string) {
  return invoke<ZzzCachedShowcase>("zzz_fetch_showcase", { uid })
}

export function zzzLoadShowcase(uid: string) {
  return invoke<ZzzCachedShowcase | null>("zzz_load_showcase", { uid })
}
