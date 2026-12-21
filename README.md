<div align="center">

**简体中文** · [English](README.en.md)

# 绳匠手账 (ProxyLog)

面向 **《绝区零》(Zenless Zone Zero)** 玩家的本地优先 Windows 桌面数据手账与调频管理工具。  
基于 [Moongazer (望月)](https://github.com/Moongazer-Project/Moongazer)（MIT License，`v0.8.0 / 9edd2f1`）进行绝区零改造。

Windows 10/11（64 位）· Tauri 2 + Rust + React 19 + HeroUI 3 + Tailwind 4

</div>

> 迁移过程与模块/数据表映射详见 **[MIGRATION_MEMO.md](MIGRATION_MEMO.md)**。

## 核心特性

- **无登录优先（一期已落地）**
  - 本地 `webCaches` 调频记录链接检测（不记录原始 `authkey`）
  - **UIGF v4.0 (`nap`)** JSON 导入 / 导出与 SQLite 去重持久化（`zzz_signals`）
  - **Enka.Network ZZZ** 公开展柜查询与本地缓存（`zzz_showcase`，仅需 UID）
- **三套主题可选**
  - 完整保留原始 **明亮模式 (`light`)**、**暗黑模式 (`dark`)**、跟随系统
  - 新增 **新艾利都暗黑工业风 (`eridu`)**：炭黑 `#0b0c0f` + 荧光黄绿 `#d6f528`，兼容毛玻璃开关
- **实时开源静态图鉴**
  - 通过 `pnpm gen:zzz` 从 `EnkaNetwork/API-docs/store/zzz/` 拉取最新绝区零静态数据（**65 名代理人 / 106 个音擎 / 32 套驱动盘**）
  - 首页已直接挂载 `ZzzSyncPanel` 与 `ZzzCatalogPanel`
- **已剥离原神专属协议与依赖**
  - 已移除 `teyvatme-*`、`pktmon`、`socket2`、`tauri-plugin-decorum` 及 `hutao` / `ingame` 模块

## 本地开发与验证

环境要求：Windows 10/11 x64、Rust **`1.100+`**、Node.js `24+`、`pnpm`

```powershell
# 1. 安装前端依赖
pnpm install --frozen-lockfile --ignore-scripts

# 2. 拉取绝区零最新静态数据包（写入 gitignored 的 apps/desktop/src/generated/zzz/）
pnpm gen:zzz

# 3. 验证 Rust 域模型、SQLite 迁移与桌面端 ZZZ 模块
cargo test -p account --lib
cargo test -p storage --lib
cargo test -p moongazer --bin moongazer zzz::
cargo check -p moongazer
```

> 提示：在 MSVC 14.50 环境下若编译 `libsqlite3-sys` 遇到 `D8050`，将 `TMP` / `TEMP` 临时指向可写目录（如 `D:\github-pro\proxylog\target\tmp`）即可。

## 开源协议与致谢

- 代码遵循 **MIT License**（见 [LICENSE](LICENSE) 与 [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md)）
- 上游架构致谢：[Moongazer-Project/Moongazer](https://github.com/Moongazer-Project/Moongazer)
- 静态数据源致谢：[EnkaNetwork/API-docs](https://github.com/EnkaNetwork/API-docs)
- 本项目为玩家自制开源工具，与米哈游 (HoYoverse) 无官方关联。
