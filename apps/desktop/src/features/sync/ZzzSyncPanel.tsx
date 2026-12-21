// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

import { useRef, useState } from "react"
import {
  zzzCheckWebCache,
  zzzCountSignals,
  zzzExportUigfNap,
  zzzFetchShowcase,
  zzzImportUigfNap,
  zzzValidateUid,
} from "@/lib/zzz"

/**
 * Phase 1 Zenless Zone Zero login-free sync panel.
 * Uses only theme tokens so light, dark and eridu themes all render cleanly.
 */
export function ZzzSyncPanel() {
  const [gameDir, setGameDir] = useState("")
  const [uid, setUid] = useState("")
  const [status, setStatus] = useState<string | null>(null)
  const [busy, setBusy] = useState(false)
  const [signalCount, setSignalCount] = useState<number | null>(null)
  const fileRef = useRef<HTMLInputElement | null>(null)

  const run = async (task: () => Promise<void>) => {
    setBusy(true)
    setStatus(null)
    try {
      await task()
    } catch (err) {
      setStatus(err instanceof Error ? err.message : String(err))
    } finally {
      setBusy(false)
    }
  }

  const handleCheckCache = () =>
    run(async () => {
      if (!gameDir.trim()) {
        setStatus("请先填写《绝区零》安装目录")
        return
      }
      const res = await zzzCheckWebCache(gameDir.trim())
      if (!res.cacheFound) {
        setStatus("未找到 ZenlessZoneZero_Data/webCaches 缓存文件")
      } else if (!res.signalUrlFound) {
        setStatus("已找到缓存文件，但未检测到调频记录链接，请先在游戏内打开调频历史")
      } else {
        setStatus("已检测到有效的调频记录链接（已隐藏敏感参数）")
      }
    })

  const handleImportFile = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0]
    e.target.value = ""
    if (!file) return
    await run(async () => {
      const json = await file.text()
      const outcome = await zzzImportUigfNap(json)
      setSignalCount(outcome.totalSignals)
      setStatus(`导入完成：新增 ${outcome.insertedSignals} 条，累计 ${outcome.totalSignals} 条`)
    })
  }

  const handleExport = () =>
    run(async () => {
      const valid = await zzzValidateUid(uid.trim())
      if (!valid) {
        setStatus("请输入 9–10 位纯数字绝区零 UID")
        return
      }
      const json = await zzzExportUigfNap(uid.trim())
      const blob = new Blob([json], { type: "application/json;charset=utf-8" })
      const url = URL.createObjectURL(blob)
      const a = document.createElement("a")
      a.href = url
      a.download = `proxylog-uigf4-nap-${uid.trim()}.json`
      a.click()
      URL.revokeObjectURL(url)
      setStatus("已导出 UIGF v4.0 (nap) JSON 文件")
    })

  const handleFetchShowcase = () =>
    run(async () => {
      const cleanUid = uid.trim()
      const valid = await zzzValidateUid(cleanUid)
      if (!valid) {
        setStatus("请输入 9–10 位纯数字绝区零 UID")
        return
      }
      const [cached, count] = await Promise.all([
        zzzFetchShowcase(cleanUid),
        zzzCountSignals(cleanUid),
      ])
      setSignalCount(count)
      setStatus(
        `已缓存 Enka ZZZ 展柜：${cached.summary.showcaseCount} 名代理人（TTL ${cached.summary.ttlSeconds}s），本地调频 ${count} 条`,
      )
    })

  return (
    <section className="glass flex flex-col gap-4 rounded-xl border border-(--border) bg-surface p-5">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h2 className="text-base font-semibold text-foreground">绝区零无登录同步（一期）</h2>
          <p className="text-xs text-muted">
            本地 WebCache 调频检测 · UIGF v4.0 (nap) 导入导出 · Enka ZZZ UID 展柜缓存
          </p>
        </div>
        {signalCount !== null && (
          <span className="rounded-full bg-(--accent-soft) px-3 py-1 text-xs font-medium text-(--accent-soft-foreground)">
            已存 {signalCount} 条调频
          </span>
        )}
      </div>

      <div className="grid gap-3 md:grid-cols-2">
        <label className="flex flex-col gap-1.5 text-xs text-muted">
          《绝区零》安装目录（用于检测 webCaches）
          <div className="flex gap-2">
            <input
              type="text"
              value={gameDir}
              onChange={e => setGameDir(e.target.value)}
              placeholder="例如 D:\ZenlessZoneZero Game"
              className="min-w-0 flex-1 rounded-lg border border-(--field-border) bg-(--field-background) px-3 py-2 text-sm text-foreground outline-none focus:border-(--focus)"
            />
            <button
              type="button"
              disabled={busy}
              onClick={() => void handleCheckCache()}
              className="rounded-lg border border-(--border) bg-(--default) px-3 py-2 text-xs font-medium text-foreground disabled:opacity-50"
            >
              检测缓存
            </button>
          </div>
        </label>

        <label className="flex flex-col gap-1.5 text-xs text-muted">
          绳匠 UID（9–10 位纯数字，用于展柜与导出）
          <div className="flex gap-2">
            <input
              type="text"
              value={uid}
              onChange={e => setUid(e.target.value)}
              placeholder="输入 UID（无需登录）"
              className="min-w-0 flex-1 rounded-lg border border-(--field-border) bg-(--field-background) px-3 py-2 text-sm text-foreground outline-none focus:border-(--focus)"
            />
            <button
              type="button"
              disabled={busy}
              onClick={() => void handleFetchShowcase()}
              className="rounded-lg bg-(--accent) px-3 py-2 text-xs font-semibold text-(--on-accent) disabled:opacity-50"
            >
              同步展柜
            </button>
          </div>
        </label>
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <input
          ref={fileRef}
          type="file"
          accept=".json,application/json"
          className="hidden"
          onChange={e => void handleImportFile(e)}
        />
        <button
          type="button"
          disabled={busy}
          onClick={() => fileRef.current?.click()}
          className="rounded-lg border border-(--border) bg-(--default) px-3 py-1.5 text-xs font-medium text-foreground disabled:opacity-50"
        >
          导入 UIGF v4 (nap)
        </button>
        <button
          type="button"
          disabled={busy}
          onClick={() => void handleExport()}
          className="rounded-lg border border-(--border) bg-(--default) px-3 py-1.5 text-xs font-medium text-foreground disabled:opacity-50"
        >
          导出 UIGF v4 (nap)
        </button>
      </div>

      {status && (
        <p role="status" className="rounded-lg bg-(--surface-secondary) px-3 py-2 text-xs text-foreground">
          {status}
        </p>
      )}
    </section>
  )
}
