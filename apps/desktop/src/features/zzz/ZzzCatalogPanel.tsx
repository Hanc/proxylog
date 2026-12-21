// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

import { useEffect, useMemo, useState } from "react"
import { loadZzzBundle, type ZzzRuntimeBundle } from "@/lib/zzzData"

type CatalogTab = "agents" | "wengines" | "discs"

const ELEMENT_LABEL: Record<string, string> = {
  physical: "物理",
  fire: "火",
  ice: "冰",
  electric: "电",
  ether: "以太",
}

const SPECIALTY_LABEL: Record<string, string> = {
  attack: "强攻",
  stun: "击破",
  anomaly: "异常",
  support: "支援",
  defense: "防护",
  rupture: "命破",
}

/**
 * Displays the live locally generated Zenless Zone Zero static bundle
 * (`apps/desktop/src/generated/zzz/bundle.json` from `pnpm gen:zzz`).
 * Uses theme tokens only so `light`, `dark`, and `eridu` all render consistently.
 */
export function ZzzCatalogPanel() {
  const [bundle, setBundle] = useState<ZzzRuntimeBundle | null>(null)
  const [loaded, setLoaded] = useState(false)
  const [tab, setTab] = useState<CatalogTab>("agents")
  const [query, setQuery] = useState("")

  useEffect(() => {
    let active = true
    void loadZzzBundle().then(data => {
      if (!active) return
      setBundle(data)
      setLoaded(true)
    })
    return () => {
      active = false
    }
  }, [])

  const q = query.trim().toLowerCase()

  const agents = useMemo(() => {
    if (!bundle) return []
    return Object.values(bundle.agents).filter(
      a =>
        !q ||
        a.name.toLowerCase().includes(q) ||
        a.nameEn.toLowerCase().includes(q) ||
        a.id.includes(q),
    )
  }, [bundle, q])

  const wengines = useMemo(() => {
    if (!bundle) return []
    return Object.values(bundle.wengines).filter(
      w =>
        !q ||
        w.name.toLowerCase().includes(q) ||
        w.nameEn.toLowerCase().includes(q) ||
        w.id.includes(q),
    )
  }, [bundle, q])

  const discs = useMemo(() => {
    if (!bundle) return []
    return Object.values(bundle.driveDiscSets).filter(
      d =>
        !q ||
        d.name.toLowerCase().includes(q) ||
        d.nameEn.toLowerCase().includes(q) ||
        d.id.includes(q),
    )
  }, [bundle, q])

  if (!loaded) {
    return (
      <section className="glass rounded-xl border border-(--border) bg-surface p-5 text-sm text-muted">
        正在读取绝区零静态数据包…
      </section>
    )
  }

  if (!bundle) {
    return (
      <section className="glass rounded-xl border border-(--border) bg-surface p-5 text-sm text-muted">
        尚未生成本地数据包，请在仓库根目录执行{" "}
        <code className="rounded bg-(--surface-secondary) px-1.5 py-0.5 text-foreground">
          pnpm gen:zzz
        </code>
      </section>
    )
  }

  return (
    <section className="glass flex flex-col gap-4 rounded-xl border border-(--border) bg-surface p-5">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-base font-semibold text-foreground">绝区零静态图鉴</h2>
          <p className="text-xs text-muted">
            数据源：{bundle.source} · {bundle.counts.agents} 名代理人 / {bundle.counts.wengines}{" "}
            个音擎 / {bundle.counts.driveDiscSets} 套驱动盘
          </p>
        </div>
        <div className="flex flex-wrap items-center gap-2">
          {(
            [
              ["agents", `代理人 (${agents.length})`],
              ["wengines", `音擎 (${wengines.length})`],
              ["discs", `驱动盘 (${discs.length})`],
            ] as const
          ).map(([key, label]) => (
            <button
              key={key}
              type="button"
              onClick={() => setTab(key)}
              className={
                tab === key
                  ? "rounded-lg bg-(--accent) px-3 py-1.5 text-xs font-semibold text-(--on-accent)"
                  : "rounded-lg border border-(--border) bg-(--default) px-3 py-1.5 text-xs font-medium text-foreground"
              }
            >
              {label}
            </button>
          ))}
        </div>
      </div>

      <input
        type="search"
        value={query}
        onChange={e => setQuery(e.target.value)}
        placeholder="搜索中文名 / 英文名 / ID…"
        className="w-full max-w-sm rounded-lg border border-(--field-border) bg-(--field-background) px-3 py-2 text-sm text-foreground outline-none focus:border-(--focus)"
      />

      {tab === "agents" && (
        <div className="grid gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
          {agents.map(a => (
            <div
              key={a.id}
              className="flex items-center justify-between gap-3 rounded-lg border border-(--border) bg-(--surface-secondary) px-3 py-2.5"
            >
              <div className="min-w-0">
                <div className="truncate font-semibold text-foreground">{a.name}</div>
                <div className="truncate text-xs text-muted">
                  {ELEMENT_LABEL[a.element] ?? a.element} ·{" "}
                  {SPECIALTY_LABEL[a.specialty] ?? a.specialty} · #{a.id}
                </div>
              </div>
              <span className="shrink-0 rounded-full bg-(--accent-soft) px-2 py-0.5 text-xs font-semibold text-(--accent-soft-foreground)">
                {a.rarity}
              </span>
            </div>
          ))}
        </div>
      )}

      {tab === "wengines" && (
        <div className="grid gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
          {wengines.map(w => (
            <div
              key={w.id}
              className="flex items-center justify-between gap-3 rounded-lg border border-(--border) bg-(--surface-secondary) px-3 py-2.5"
            >
              <div className="min-w-0">
                <div className="truncate font-semibold text-foreground">{w.name}</div>
                <div className="truncate text-xs text-muted">
                  {SPECIALTY_LABEL[w.specialty] ?? w.specialty} · 基础攻击 {w.baseAtk}
                </div>
              </div>
              <span className="shrink-0 rounded-full bg-(--accent-soft) px-2 py-0.5 text-xs font-semibold text-(--accent-soft-foreground)">
                {w.rarity}
              </span>
            </div>
          ))}
        </div>
      )}

      {tab === "discs" && (
        <div className="grid gap-2.5 sm:grid-cols-2 lg:grid-cols-3">
          {discs.map(d => (
            <div
              key={d.id}
              className="rounded-lg border border-(--border) bg-(--surface-secondary) px-3 py-2.5"
            >
              <div className="truncate font-semibold text-foreground">{d.name}</div>
              <div className="truncate text-xs text-muted">
                {d.nameEn} · #{d.id}
              </div>
            </div>
          ))}
        </div>
      )}
    </section>
  )
}
