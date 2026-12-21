// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

/**
 * Target static data schemas for Zenless Zone Zero (`apps/desktop/src/generated/zzz/`).
 * Replaces Moongazer's Genshin Impact ExcelBinOutput/GOOD tables during migration.
 */

export type ZzzElement = "physical" | "fire" | "ice" | "electric" | "ether"
export type ZzzSpecialty = "attack" | "stun" | "anomaly" | "support" | "defense" | "rupture"
export type ZzzRarity = "S" | "A" | "B"

export type ZzzAgentMeta = {
  id: string
  name: string
  nameEn: string
  faction: string
  rarity: "S" | "A"
  element: ZzzElement
  specialty: ZzzSpecialty
  icon?: string
}

export type ZzzWEngineMeta = {
  id: string
  name: string
  nameEn: string
  rarity: ZzzRarity
  specialty: ZzzSpecialty
  baseAtk: number
  subStat: string
}

export type ZzzDriveDiscSetMeta = {
  id: string
  name: string
  nameEn: string
  twoPiece: string
  fourPiece: string
}

export type ZzzBangbooMeta = {
  id: string
  name: string
  nameEn: string
  rarity: "S" | "A"
  faction?: string
}

export type ZzzSignalItemMeta = {
  itemId: string
  name: string
  itemType: "agent" | "wengine" | "bangboo"
  rarity: ZzzRarity
}

export type ZzzStaticBundle = {
  version: string
  agents: Record<string, ZzzAgentMeta>
  wengines: Record<string, ZzzWEngineMeta>
  driveDiscSets: Record<string, ZzzDriveDiscSetMeta>
  bangboos: Record<string, ZzzBangbooMeta>
  signalItems: Record<string, ZzzSignalItemMeta>
}
