// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

/**
 * Runtime loader for the locally generated Zenless Zone Zero static bundle
 * (`apps/desktop/src/generated/zzz/bundle.json`), produced by:
 *   node tools/datagen/src/zzz/fetchEnka.mjs
 */

import type { ZzzElement, ZzzRarity, ZzzSpecialty } from "../../../tools/datagen/src/zzz/schema"

export type ZzzBundleAgent = {
  id: string
  name: string
  nameEn: string
  rarity: "S" | "A"
  element: ZzzElement
  specialty: ZzzSpecialty
  icon?: string
  accent?: string
}

export type ZzzBundleWEngine = {
  id: string
  name: string
  nameEn: string
  rarity: ZzzRarity
  specialty: ZzzSpecialty
  baseAtk: number
  icon?: string
}

export type ZzzBundleDiscSet = {
  id: string
  name: string
  nameEn: string
  icon?: string
  setBonusProps: Record<string, number>
}

export type ZzzRuntimeBundle = {
  source: string
  fetchedAt: string
  counts: {
    agents: number
    wengines: number
    driveDiscSets: number
  }
  agents: Record<string, ZzzBundleAgent>
  wengines: Record<string, ZzzBundleWEngine>
  driveDiscSets: Record<string, ZzzBundleDiscSet>
}

/** Loads the generated ZZZ bundle lazily, returning null if it has not been generated yet. */
export async function loadZzzBundle(): Promise<ZzzRuntimeBundle | null> {
  try {
    const mod = await import("@/generated/zzz/bundle.json")
    return (mod.default ?? mod) as unknown as ZzzRuntimeBundle
  } catch {
    return null
  }
}
