// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

import { useState } from "react"
import { ZzzSyncPanel } from "@/features/sync/ZzzSyncPanel"
import { ZzzCatalogPanel } from "@/features/zzz/ZzzCatalogPanel"
import { type ThemeMode, useAppearanceStore } from "@/stores/appearanceStore"

type Tab = "home" | "catalog" | "settings"

const THEME_OPTIONS: Array<{ value: ThemeMode; label: string }> = [
  { value: "eridu", label: "新艾利都" },
  { value: "dark", label: "暗黑模式" },
  { value: "light", label: "明亮模式" },
  { value: "system", label: "跟随系统" },
]

/**
 * Runnable P0 desktop shell for ProxyLog (Zenless Zone Zero).
 * Avoids importing ungenerated Genshin Impact `@/generated/*.json` tables so
 * `pnpm -C apps/desktop build` and `tauri dev` launch cleanly right away.
 */
export function ZzzShell() {
  const [tab, setTab] = useState<Tab>("home")
  const theme = useAppearanceStore(s => s.theme)
  const glass = useAppearanceStore(s => s.glass)
  const motion = useAppearanceStore(s => s.motion)
  const store = useAppearanceStore.getState

  return (
    <div className="flex min-h-screen bg-background text-foreground">
      <aside className="glass sticky top-0 flex h-screen w-56 shrink-0 flex-col gap-4 border-r border-(--border) bg-surface p-4">
        <div className="flex items-center gap-3 px-2 py-1">
          <div className="grid size-9 place-items-center rounded-xl bg-(--accent) text-sm font-black tracking-tight text-(--on-accent)">
            PL
          </div>
          <div className="min-w-0">
            <div className="truncate text-sm font-bold text-foreground">绳匠手账</div>
            <div className="truncate text-[11px] text-muted">ProxyLog · ZZZ</div>
          </div>
        </div>

        <nav className="flex flex-1 flex-col gap-1" aria-label="主导航">
          {(
            [
              ["home", "同步与看板"],
              ["catalog", "绝区零图鉴"],
              ["settings", "外观与设置"],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              onClick={() => setTab(id)}
              className={
                tab === id
                  ? "rounded-lg border border-(--border) bg-(--accent-soft) px-3 py-2 text-left text-sm font-semibold text-(--accent-soft-foreground)"
                  : "rounded-lg px-3 py-2 text-left text-sm text-muted transition-colors hover:bg-(--surface-secondary) hover:text-foreground"
              }
            >
              {label}
            </button>
          ))}
        </nav>

        <div className="rounded-lg border border-(--border) bg-(--surface-secondary) p-3 text-xs text-muted">
          <div className="font-semibold text-foreground">无登录优先</div>
          <div className="mt-1">数据默认存储在本地 SQLite，无需登录米游社。</div>
        </div>
      </aside>

      <main className="mx-auto flex w-full max-w-6xl flex-1 flex-col gap-5 p-6">
        <header className="flex flex-wrap items-center justify-between gap-3 border-b border-(--separator) pb-4">
          <div>
            <h1 className="text-xl font-bold text-foreground">
              {tab === "home"
                ? "绳匠手账 · 无登录同步"
                : tab === "catalog"
                  ? "绝区零静态图鉴"
                  : "外观与设置"}
            </h1>
            <p className="text-xs text-muted">
              基于 Moongazer 底座裁剪改造 · 当前运行 P0 可启动桌面壳
            </p>
          </div>
          <div className="flex items-center gap-2">
            {THEME_OPTIONS.map(opt => (
              <button
                key={opt.value}
                type="button"
                onClick={e => store().setTheme(opt.value, e.currentTarget.getBoundingClientRect())}
                className={
                  theme === opt.value
                    ? "rounded-full bg-(--accent) px-3 py-1 text-xs font-semibold text-(--on-accent)"
                    : "rounded-full border border-(--border) bg-surface px-3 py-1 text-xs text-muted hover:text-foreground"
                }
              >
                {opt.label}
              </button>
            ))}
          </div>
        </header>

        {tab === "home" && (
          <div className="flex flex-col gap-5">
            <ZzzSyncPanel />
            <ZzzCatalogPanel />
          </div>
        )}

        {tab === "catalog" && <ZzzCatalogPanel />}

        {tab === "settings" && (
          <section className="glass flex flex-col gap-4 rounded-xl border border-(--border) bg-surface p-5">
            <h2 className="text-base font-semibold text-foreground">主题与视觉开关</h2>
            <div className="grid gap-3 md:grid-cols-2">
              <div className="flex items-center justify-between rounded-lg border border-(--border) bg-(--surface-secondary) p-3.5">
                <div>
                  <div className="text-sm font-semibold text-foreground">毛玻璃效果</div>
                  <div className="text-xs text-muted">同步控制 light / dark / eridu 面板通透度</div>
                </div>
                <button
                  type="button"
                  onClick={() => store().setGlass(!glass)}
                  className={
                    glass
                      ? "rounded-full bg-(--accent) px-3 py-1 text-xs font-semibold text-(--on-accent)"
                      : "rounded-full border border-(--border) bg-(--default) px-3 py-1 text-xs text-foreground"
                  }
                >
                  {glass ? "已开启" : "已关闭"}
                </button>
              </div>

              <div className="flex items-center justify-between rounded-lg border border-(--border) bg-(--surface-secondary) p-3.5">
                <div>
                  <div className="text-sm font-semibold text-foreground">界面动效</div>
                  <div className="text-xs text-muted">切换主题与交互时的过渡动画</div>
                </div>
                <button
                  type="button"
                  onClick={() => store().setMotion(!motion)}
                  className={
                    motion
                      ? "rounded-full bg-(--accent) px-3 py-1 text-xs font-semibold text-(--on-accent)"
                      : "rounded-full border border-(--border) bg-(--default) px-3 py-1 text-xs text-foreground"
                  }
                >
                  {motion ? "已开启" : "已关闭"}
                </button>
              </div>
            </div>

            <div className="rounded-lg border border-(--border) bg-(--surface-secondary) p-4 text-xs leading-6 text-muted">
              <div className="font-semibold text-foreground">迁移进度备忘</div>
              <div>• Rust 端已剥离 teyvatme-* / pktmon / socket2 / decorum / hutao / ingame</div>
              <div>• 已接入 EnkaNetwork ZZZ 实时静态包（pnpm gen:zzz）与 UIGF v4.0 (nap) 存储</div>
              <div>• 完整模块映射表见仓库根目录 MIGRATION_MEMO.md</div>
            </div>
          </section>
        )}
      </main>
    </div>
  )
}
