// SPDX-License-Identifier: MIT
// Copyright (c) 2026 ProxyLog contributors

import { ZzzShell } from "./ZzzShell"

/**
 * Boots the runnable P0 ProxyLog (Zenless Zone Zero) shell directly so the
 * frontend builds and Tauri window starts without Genshin generated JSON tables.
 * Legacy Moongazer feature pages remain under `src/features/` for incremental porting.
 */
export function App() {
  return <ZzzShell />
}
