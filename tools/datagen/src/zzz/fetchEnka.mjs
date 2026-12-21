// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

/**
 * Fetches live open-source Zenless Zone Zero static data from EnkaNetwork/API-docs
 * (`store/zzz/`) and writes normalized JSON to `apps/desktop/src/generated/zzz/bundle.json`.
 *
 * Output directory `apps/desktop/src/generated/` is gitignored; run locally:
 *   node tools/datagen/src/zzz/fetchEnka.mjs
 */

import { mkdir, writeFile } from "node:fs/promises"
import { dirname, join } from "node:path"
import { fileURLToPath } from "node:url"

const BASE = "https://raw.githubusercontent.com/EnkaNetwork/API-docs/master/store/zzz"
const ROOT = join(dirname(fileURLToPath(import.meta.url)), "..", "..", "..", "..")
const OUTPUT = join(ROOT, "apps", "desktop", "src", "generated", "zzz", "bundle.json")

const ELEMENT_MAP = {
  Physics: "physical",
  Fire: "fire",
  Ice: "ice",
  Elec: "electric",
  Ether: "ether",
  Frost: "ice",
  AuricInk: "ether",
}

const SPECIALTY_MAP = {
  Attack: "attack",
  Stun: "stun",
  Anomaly: "anomaly",
  Support: "support",
  Defense: "defense",
  Rupture: "rupture",
}

const RARITY_MAP = {
  4: "S",
  3: "A",
  2: "B",
}

async function fetchJson(name) {
  const res = await fetch(`${BASE}/${name}.json`)
  if (!res.ok) throw new Error(`Failed to fetch ${name}.json: HTTP ${res.status}`)
  return res.json()
}

async function main() {
  const [avatars, weapons, equipments, locs] = await Promise.all([
    fetchJson("avatars"),
    fetchJson("weapons"),
    fetchJson("equipments"),
    fetchJson("locs"),
  ])

  const zh = locs["zh-cn"] ?? {}
  const en = locs.en ?? {}

  const agents = {}
  for (const [id, raw] of Object.entries(avatars)) {
    const key = raw.Name ?? ""
    const element = ELEMENT_MAP[raw.ElementTypes?.[0]] ?? "physical"
    const specialty = SPECIALTY_MAP[raw.ProfessionType] ?? "attack"
    agents[id] = {
      id,
      name: zh[key] ?? en[key] ?? key,
      nameEn: en[key] ?? zh[key] ?? key,
      rarity: RARITY_MAP[raw.Rarity] === "S" ? "S" : "A",
      element,
      specialty,
      icon: raw.CircleIcon ?? raw.Image ?? undefined,
      accent: raw.Colors?.Accent ?? undefined,
    }
  }

  const wengines = {}
  for (const [id, raw] of Object.entries(weapons)) {
    const key = raw.ItemName ?? ""
    wengines[id] = {
      id,
      name: zh[key] ?? en[key] ?? key,
      nameEn: en[key] ?? zh[key] ?? key,
      rarity: RARITY_MAP[raw.Rarity] ?? "B",
      specialty: SPECIALTY_MAP[raw.ProfessionType] ?? "attack",
      baseAtk: raw.MainStat?.PropertyValue ?? 0,
      icon: raw.ImagePath ?? undefined,
    }
  }

  const driveDiscSets = {}
  for (const [id, raw] of Object.entries(equipments.Suits ?? {})) {
    const key = raw.Name ?? ""
    driveDiscSets[id] = {
      id,
      name: zh[key] ?? en[key] ?? key,
      nameEn: en[key] ?? zh[key] ?? key,
      icon: raw.Icon ?? undefined,
      setBonusProps: raw.SetBonusProps ?? {},
    }
  }

  const bundle = {
    source: "EnkaNetwork/API-docs store/zzz",
    fetchedAt: new Date().toISOString(),
    counts: {
      agents: Object.keys(agents).length,
      wengines: Object.keys(wengines).length,
      driveDiscSets: Object.keys(driveDiscSets).length,
    },
    agents,
    wengines,
    driveDiscSets,
  }

  await mkdir(dirname(OUTPUT), { recursive: true })
  await writeFile(OUTPUT, `${JSON.stringify(bundle, null, 2)}\n`, "utf8")
  console.log(
    `Wrote ${OUTPUT}\n  agents: ${bundle.counts.agents}\n  wengines: ${bundle.counts.wengines}\n  driveDiscSets: ${bundle.counts.driveDiscSets}`,
  )
}

main().catch(err => {
  console.error(err)
  process.exit(1)
})
