<div align="center">

[简体中文](README.md) · **English**

# ProxyLog (绳匠手账)

A local-first Windows desktop companion and Signal Search archive for **Zenless Zone Zero** players, adapted from [Moongazer](https://github.com/Moongazer-Project/Moongazer) (MIT License, `v0.8.0 / 9edd2f1`).

Windows 10/11 (x64) · Tauri 2 + Rust + React 19 + HeroUI 3 + Tailwind 4

</div>

> See **[MIGRATION_MEMO.md](MIGRATION_MEMO.md)** for the complete module and data migration log.

## Highlights

- **Login-free first (Phase 1)**
  - Local `webCaches` Signal Search URL check (raw `authkey` is never logged)
  - **UIGF v4.0 (`nap`)** JSON import / export backed by SQLite deduplication (`zzz_signals`)
  - **Enka.Network ZZZ** public showcase caching (`zzz_showcase`, UID only)
- **Three built-in themes**
  - Preserves original **Light (`light`)**, **Dark (`dark`)**, and **System** themes
  - Adds **New Eridu (`eridu`)**: charcoal `#0b0c0f` with electric volt lime `#d6f528`, compatible with glass mode
- **Live open-source static catalog**
  - `pnpm gen:zzz` fetches normalized data from `EnkaNetwork/API-docs/store/zzz/` (Agents, W-Engines, Drive Disc sets)
  - Mounted directly on the home screen via `ZzzSyncPanel` and `ZzzCatalogPanel`
- **Genshin-only deps removed**
  - Stripped `teyvatme-*`, `pktmon`, `socket2`, `tauri-plugin-decorum`, `hutao`, and `ingame`

## Local development

Requirements: Windows 10/11 x64, Rust **`1.100+`**, Node.js `24+`, `pnpm`

```powershell
pnpm install --frozen-lockfile --ignore-scripts
pnpm gen:zzz
cargo test -p account --lib
cargo test -p storage --lib
cargo test -p moongazer --bin moongazer zzz::
cargo check -p moongazer
```

## License & credits

- MIT License ([LICENSE](LICENSE), [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md))
- Upstream architecture: [Moongazer-Project/Moongazer](https://github.com/Moongazer-Project/Moongazer)
- Static data: [EnkaNetwork/API-docs](https://github.com/EnkaNetwork/API-docs)
- Unofficial fan-made open-source project; not affiliated with HoYoverse.
