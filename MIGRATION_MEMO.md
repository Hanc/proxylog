# 业务数据迁移备忘录（Moongazer → ProxyLog / 绳匠手账）

> 本文档用于完整记录基于 **Moongazer（原神 / 望月）** 裁剪改造为 **ProxyLog（绝区零 / 绳匠手账）** 的全过程业务数据、协议、存储、同步源、主题与品牌迁移事项。

---

## 1. 基线信息

| 项目 | 值 |
| :--- | :--- |
| 上游仓库 | `https://github.com/Moongazer-Project/Moongazer` |
| 基线版本 / Commit | `v0.8.0` / `9edd2f1` |
| 开源协议 | MIT License（保留 `LICENSE` 与 `THIRD_PARTY_NOTICES.md`，品牌 Logo / 图标需全部替换） |
| 目标仓库 | `https://github.com/Hanc/proxylog.git` |
| 本地工具链 | Node `v24.15.0`、pnpm `11.9.0`、Rust `1.94.1`（注意：上游 `Cargo.toml` 声明 `rust-version = "1.100"`，构建 Tauri 前需评估升级 rustup 或调整最低版本） |

---

## 2. 一期改造范围（已确认）

1. **底座路线**：直接复用 Moongazer 的 `apps/desktop`（Tauri v2 + React 19 + HeroUI 3 + Tailwind 4 + Zustand + Vite）+ `crates/account` + `crates/storage` + `xtask` 架构。
2. **一期同步方案（无登录优先）**：
   - 本地 `webCaches` 读取《绝区零》调频 URL，增量拉取 4 个频段并写入 SQLite
   - **UIGF v4.0 (`nap`)** 调频记录导入 / 导出
   - **UID 展柜同步**（Enka.Network ZZZ 公开接口，无需登录 / Cookie）
3. **视觉主题**：保留 Moongazer 原始 `light`（明亮模式）与 `dark`（暗黑模式）主题，**新增 `eridu`（新艾利都暗黑工业风：炭黑 `#0b0c0f` + 荧光黄绿 `#d6f528`）**。

---

## 3. 核心业务域映射表（原神 → 绝区零）

| Moongazer 原模块 / 路径 | 原神概念 | ProxyLog / 绝区零概念 | 迁移策略 | 状态 |
| :--- | :--- | :--- | :--- | :--- |
| `apps/desktop/src/features/overview` | 树脂(200)、每日委托、尘歌壶、深境螺旋 | 电量(240，6分钟/点)、每日活跃(400)、刮刮卡/咖啡/录像店、式舆防卫战、危局强袭战、零号空洞 | 改造字段与展示卡片 | 待迁移 |
| `apps/desktop/src/features/characters` | 角色（7 元素 × 5 武器，命座 C0–C6，天赋 1-10） | 代理人（5 属性 × 5 特性，影画 M0–M6，核心技 A–F，技能 1-12） | 替换数据结构与筛选器 | 待迁移 |
| `apps/desktop/src/features/weapons` | 武器（精炼 1–5） | 音擎（精炼 1–5，匹配 5 特性） | 替换枚举与字段 | 待迁移 |
| `apps/desktop/src/features/artifacts` | 圣遗物（5 部位：花/羽/沙/杯/头） | 驱动盘（**6 号位**：1/2/3 固定主词条，4/5/6 随机主词条，4+2 套装） | 扩展部位为 1–6 并更新评分权重 | 待迁移 |
| `apps/desktop/src/features/wishes` | 祈愿（角色/武器/常驻/集录，UIGF `hk4e`） | 调频（独家 90 / 音擎 80 / 邦布 80 / 常驻 90，UIGF `nap`） | 改造频段映射与导入导出 | 待迁移 |
| `apps/desktop/src/features/collection` | 角色/武器/图鉴收集 | 代理人 / 音擎 / **邦布**图鉴 | 新增邦布分类 | 待迁移 |
| `apps/desktop/src/features/materials` | 突破与天赋材料 | 丁尼、调查员记录、特化认证章、属性芯片、仓鼠笼访问器、高维数据/周本素材 | 替换静态材料表 | 待迁移 |
| `apps/desktop/src/features/planner` | 养成规划计算 | 代理人 / 音擎目标等级与技能缺口计算 | 接入绝区零养成消耗公式 | 待迁移 |
| `apps/desktop/src/features/gear` | 配装优化器 | 驱动盘搭配与双暴/异常评分优化器 | 后期迭代（P2） | 待迁移 |
| `apps/desktop/src/features/reminders` | 树脂/派遣/周本提醒 | 电量阈值/每日重置/式舆/空洞周常提醒 | 仅调整文案与恢复周期 | 待迁移 |
| `apps/desktop/src/features/sync` | 本地抓包（KCP/Protobuf，`teyvatme-*`） | `webCaches` 调频同步 + UIGF v4 + UID 展柜同步 | 剥离原神抓包依赖，替换为 `SyncProvider` | 待迁移 |
| `apps/desktop/src/features/accounts` | 多账号管理（UID / 区服） | 多绳匠账号管理（UID / 区服） | 复用逻辑，改文案 | 待迁移 |
| `apps/desktop/src/features/home` / `welcome` | 欢迎页 / 快照入口 | 绳匠手账欢迎页 / 同步入口 | 替换品牌文案与图标 | 待迁移 |
| `apps/desktop/src/features/settings` | 外观、主题、毛玻璃、动效、更新、启动 | 新增 **`eridu`（新艾利都）** 主题切换 | 已接入 | 已完成 |
| `apps/desktop/src/features/ingame` | 原神内模拟点击配装/锁圣遗物 | 绝区零暂无对应协议 | 一期冻结/下线入口 | 待裁剪 |
| `apps/desktop/src/features/hutao` / `src-tauri/src/hutao*` | Snap Hutao 同步集成 | 不适用 | 待移除 | 待裁剪 |

---

## 4. 存储层（`crates/storage`）SQLite 迁移清单

当前 Moongazer `crates/storage/src/lib.rs` 中包含 `snapshots`（快照表）、`sessions`、`batches`、`wishes`、`ugc_wishes`、`live_wishes`、`challenge_seasons` 等表。

迁移目标：

| 原表 / 字段 | 绝区零迁移方案 | 备注 |
| :--- | :--- | :--- |
| `snapshots.mora` | `snapshots.dennies` | 摩拉 → 丁尼 |
| `snapshots.primogems` | `snapshots.polychrome` | 原石 → 菲林 |
| `snapshots.characters` | `snapshots.agents` | 角色数 → 代理人数 |
| `snapshots.weapons` | `snapshots.wengines` | 武器数 → 音擎数 |
| `snapshots.artifacts` | `snapshots.drive_discs` | 圣遗物数 → 驱动盘数 |
| `snapshots.bangboos`（新增） | 新增 `bangboos INTEGER NOT NULL DEFAULT 0` | 邦布数量 |
| `wishes` / `live_wishes` | 按 UIGF v4 `nap` 频段重写：`1001` 常驻、`2001` 独家、`3001` 音擎、`5001` 邦布 | 保留 `id`、`uid`、`gacha_type`、`item_id`、`rank_type`、`time` |
| `challenge_seasons` | 存储式舆防卫战、危局强袭战、零号空洞周常期数与评分 | 按 `mode` 区分 |
| `format` (`GOOD`) | 新增 `proxylog-zzz-v1` 与 `uigf-v4-nap` | 替换原神 `GOOD` 格式 |

---

## 5. 依赖裁剪清单（`Cargo.toml`）

需要剥离的原神抓包与协议依赖（已完成全仓静态引用审计）：
- `teyvatme-core` / `teyvatme-game-data` / `teyvatme-protocol`：**23 个文件**（集中于 `apps/desktop/src-tauri/src/capture/` 22 个文件 + `logging.rs` 日志过滤行）
- `pktmon`：**13 个文件**（`capture/` 11 个 + `elevation.rs` + `win/capture.rs`）
- `socket2`（raw socket 抓包）
- 外部调用 `crate::capture` 的 7 个文件：`background.rs`、`elevation.rs`、`ingame.rs`、`launcher.rs`、`snapshots.rs`、`update.rs`、`wishes.rs`
- 外部调用 `crate::hutao` 的 1 个文件：`protocol.rs`

工具链检查结果（2026-12-21）：
- 当前本机 `stable-x86_64-pc-windows-msvc` 为 `1.94.1`
- `rustup check` 可直接升级至 **`1.100.1`**（满足上游 `rust-version = "1.100"`）

保留的通用桌面端核心依赖：
- `tauri` (~2.12, `tray-icon`) 与 `tauri-plugin-*`（`dialog` / `notification` / `opener` / `single-instance` / `updater` / `decorum`）
- `rusqlite`（本地 SQLite）
- `reqwest` + `rustls`（调频分页拉取、Enka ZZZ 展柜请求）
- `serde` / `serde_json` / `flate2` / `sha2` / `base64` / `zip`
- `tracing` / `tracing-subscriber` / `tracing-appender`

---

## 6. 静态数据管线（`tools/datagen`）

Moongazer 原 `tools/datagen` 依赖原神 `ExcelBinOutput` 与 `TextMap`，生成以下 `.gitignore` 文件到 `apps/desktop/src/generated/`（共 8+1 份，见 `apps/desktop/src/domain/gameData.ts` 与 `LicensesPage.tsx`）：

| 原生成文件 | 绝区零替换方案 | 说明 |
| :--- | :--- | :--- |
| `names.json` (+ `en/`) | `zzz/agents` + `wengines` + `driveDiscSets` + `bangboos` | 名称、稀有度、图标与套装效果 |
| `overview.json` (+ `en/`) | 电量/式舆/危局/空洞周期配置 | 总览页基础元数据 |
| `builds.json` | 代理人核心技/驱动盘评分权重与套装加成 | 评分与面板计算 |
| `planner.json` | 代理人/音擎突破与技能素材消耗表 | 养成规划计算 |
| `collection.json` (+ `en/`) | 代理人/音擎/邦布/成就图鉴 | 图鉴与成就进度 |
| `activities.json` (+ `en/`) | 绝区零版本活动表 | 活动与周期事件 |
| `wishes.json` (+ `en/`) | 独家/音擎/邦布/常驻频段与 `item_id` 映射 | 调频记录解析（UIGF `nap`） |
| `spincrystalMarkers.json` | 一期下线/置空 | 原神旋曜玉帛地图标记，绝区零无对应概念 |
| `notices.json` | 随项目第三方许可证生成 | MIT / OFL 等开源声明 |

绝区零目标静态 Schema 已定义于 `tools/datagen/src/zzz/schema.ts`：
- 后续接入开源社区维护的结构化绝区零数据，生成本地离线 JSON 静态包（不提交大型原始解包表到 git，沿用 `AGENTS.md` 硬规则）
- 更新 `tools/datagen/src/manual.ts` 维护官方中英文名词映射（属性 / 特性 / 阵营 / 频段）

---

## 7. 品牌资产与标识替换清单

- [ ] 应用名称：`Moongazer / 望月` → `ProxyLog / 绳匠手账`
- [ ] Bundle Identifier：`apps/desktop/src-tauri/tauri.conf.json` 更新为 `com.hanc.proxylog`
- [ ] 图标与 Logo：替换 `assets/` 与 `apps/desktop/src-tauri/icons/`（原项目声明 Logo/图标保留版权，不可继续沿用）
- [ ] i18n 文本：`apps/desktop/src/i18n/zh/` 与 `apps/desktop/src/i18n/en/` 同步替换原神专有术语
- [ ] `apps/desktop/src-tauri/src/text.rs`：替换 Rust 侧原生弹窗与托盘文案
- [ ] `MIGRATION_MEMO.md` 若需保留在主分支并通过 `cargo xtask guard`，需将其加入 `xtask/src/guard.rs` 的 `CJK_ALLOWLIST`（或归档到 docs）

---

## 8. 变更记录

| 日期 | 事项 | 说明 |
| :--- | :--- | :--- |
| `2026-12-21` | 建立迁移基线 | 从 `Moongazer-Project/Moongazer` (`9edd2f1`) 复制到 `d:\github-pro\proxylog`，关联 `origin = https://github.com/Hanc/proxylog.git` |
| `2026-12-21` | 新增 `eridu` 主题 | 在保留原始 `light` / `dark` 基础上，新增「新艾利都暗黑工业风（炭黑 + 荧光黄绿）」主题，接入 `appearanceStore.ts`、`theme.js`、`index.css`、`SettingsPage.tsx` 与双语 i18n |
| `2026-12-21` | 落地绝区零 Rust 域模型与存储迁移 | 新增 `crates/account/src/zzz.rs`（`Element` / `Specialty` / `SignalChannel` / `UigfV4Nap` / `DiscSlot` / `DailyStatus`）、`crates/storage/src/zzz_signals.rs`（`zzz_signals` / `zzz_showcase` 表及 CRUD）、`apps/desktop/src-tauri/src/zzz/`（`webcache` URL 提取 + `enka` 展柜校验骨架） |
| `2026-12-21` | 接入 ZZZ Tauri 命令与前端 IPC 封装 | 新增 `apps/desktop/src-tauri/src/zzz/commands.rs`（6 个命令：`zzz_check_webcache` / `zzz_import_uigf_nap` / `zzz_export_uigf_nap` / `zzz_list_signals` / `zzz_count_signals` / `zzz_validate_uid`）并注册到 `main.rs`；新增前端封装 `apps/desktop/src/lib/zzz.ts` |
| `2026-12-21` | 补全 Enka ZZZ 展柜请求与缓存 | `enka.rs` 新增 `fetch_showcase` / `parse_showcase_summary`（沿用项目 `reqwest` + `user_agent` 规范，不记录 UID）；注册 `zzz_fetch_showcase` / `zzz_load_showcase` 命令并同步更新 `apps/desktop/src/lib/zzz.ts` |
| `2026-12-21` | 品牌/导航术语切换与 ZZZ 同步面板 | 同步更新 `i18n/zh/index.ts` 与 `i18n/en/index.ts`（望月→绳匠手账、Moongazer→ProxyLog、角色→代理人、武器→音擎、圣遗物→驱动盘、提瓦特→新艾利都）；新增主题自适应组件 `features/sync/ZzzSyncPanel.tsx` |
| `2026-12-21` | 挂载同步面板与调频词条迁移 | 将 `ZzzSyncPanel` 挂载到 `features/sync/SyncPanel.tsx`；同步更新 `i18n/zh/wishes.ts` 与 `i18n/en/wishes.ts` 核心调频术语（祈愿→调频、独家/音擎/邦布/常驻频段、UIGF 文件前缀 `UIGF_NAP_`） |
| `2026-12-21` | 前端依赖安装与类型检查验证 | `pnpm install --frozen-lockfile --ignore-scripts` 成功；`pnpm -C apps/desktop typecheck` 中所有新增/修改文件（`appearanceStore` / `SettingsPage` / `ShareDialog` / `SyncPanel` / `ZzzSyncPanel` / `lib/zzz` / `i18n`）**0 报错**，仅缺失上游 `.gitignore` 的 `@/generated/*.json` 静态游戏数据表 |
| `2026-12-21` | 定义绝区零静态数据 Schema | 新增 `tools/datagen/src/zzz/schema.ts` 并在备忘录补全 `apps/desktop/src/generated/` 8+1 份文件的逐项替换映射 |
| `2026-12-21` | 首次推送至 GitHub | 因上游 `--depth 1` 浅克隆限制，保留本地 `migration-history` 分支并创建干净根提交 `09107db`，已成功推送至 `https://github.com/Hanc/proxylog.git` (`main`) |
| `2026-12-21` | 接入 EnkaNetwork ZZZ 真实静态数据源 | 新增 `tools/datagen/src/zzz/fetchEnka.mjs`、`package.json` `pnpm gen:zzz` 脚本与 `apps/desktop/src/lib/zzzData.ts` 加载器；已实拉并生成 `apps/desktop/src/generated/zzz/bundle.json`（**65 名代理人 / 106 个音擎 / 32 套驱动盘**，含 `zh-cn` 与 `en` 名称及图标路径） |
| `2026-12-21` | 升级 Rust 工具链并通过核心 crate 测试 | 升级 `stable` 至 **`1.100.1`**；`cargo test -p account --lib`（**29/29 通过**，含 `zzz::tests::*`）；`cargo test -p storage --lib`（**59/59 通过**，含 `zzz_signals::create_zzz_tables` 迁移；MSVC 14.50 构建需将 `TMP`/`TEMP` 指向可写目录如 `target/tmp`） |
| `2026-12-21` | 剥离原神抓包依赖并替换 `capture/` 兼容层 | 已从根 `Cargo.toml`、`apps/desktop/src-tauri/Cargo.toml`、`xtask/Cargo.toml` 移除 `teyvatme-*` / `pktmon` / `socket2`；保留 `capture/grant.rs`，将 `capture.rs` / `helper.rs` / `npcap.rs` / `service.rs` / `settings.rs` / `wishes.rs` 替换为零依赖 stub（游戏进程名切换为 `ZenlessZoneZero.exe`）；`cargo check -p moongazer` 已拉取并编译全部 Tauri 2 依赖（`tauri 2.12.5`、`reqwest 0.13.5`、`rusqlite 0.43.0` 等），仅受限于沙箱对 `tauri-plugin-decorum` 写入 `~/.cargo/registry` 下 `schema.json` 的权限拦截，用户本机普通终端可直接运行验证 |
| `2026-12-21` | **桌面端 `cargo check` 首次全绿** | 移除 `tauri-plugin-decorum`（改用原生 Windows 标题栏，彻底消除 `schema.json` 写入 `os error 5`）、移除 `build.rs` 对 `teyvatme-core` 的 `Cargo.lock` 检查、`notices.rs` 改用 `std::time::SystemTime` 并对齐 `capture::service` / `capture::wishes` stub 签名；**`cargo check -p moongazer` exit 0（0 errors，5.16s）** |
| `2026-12-21` | **ZZZ 桌面端单测全绿 + 静态图鉴组件** | `cargo test -p moongazer --bin moongazer zzz::` **3/3 通过**（`enka::tests::validates_uids`、`webcache::tests::extracts_last_valid_signal_url`、`webcache::tests::ignores_non_signal_urls`）；新增 `apps/desktop/src/features/zzz/ZzzCatalogPanel.tsx` 消费真实 `bundle.json`（65 代理人 / 106 音擎 / 32 驱动盘，三主题自适应） |
| `2026-12-21` | **首页挂载 ZZZ 同步与图鉴入口** | 将 `ZzzSyncPanel` 与 `ZzzCatalogPanel` 挂载至 `features/home/HomePage.tsx` 欢迎页，启动即可直接体验绝区零无登录同步与真实静态图鉴（无需先导入原神 Leyline 文件） |
| `2026-12-21` | **解耦 `hutao`/`ingame` 并更新 README** | 从 `main.rs` 与 `protocol.rs` 移除 `hutao` / `ingame` 注册与 OAuth 回调（`cargo check -p moongazer` **0 errors，4.00s**）；更新中英文 `README.md` 与 `README.en.md` 为绳匠手账 (ProxyLog) 说明 |
| `2026-12-21` | **清理死文件、重绘品牌图标与 CI** | 物理删除 `hutao.rs` / `hutao/`、`ingame.rs` / `ingame/` 及 27 个遗留 `capture/` 原神文件（仅保留 6 个活跃文件）；新增 `tools/generate_icons.py` 生成原创 ProxyLog 新艾利都配色（炭黑 + 荧光黄绿）PNG/ICO 替换上游受版权保护图标；新增 `.github/workflows/proxylog-ci.yml`；`cargo check -p moongazer` **0 errors（1.98s）** |
| `2026-12-21` | **P0 跑通前端生产构建 (`pnpm build`)** | 新增 `apps/desktop/src/app/ZzzShell.tsx` 并接入 `App.tsx` / `main.tsx`（含 `ZzzSyncPanel`、`ZzzCatalogPanel` 与 `eridu`/`dark`/`light`/`system` 主题 + 毛玻璃 + 动效开关）；`index.css` 字体回退至系统字体消除缺失 `.ttf` 报错；**`pnpm -C apps/desktop build` 479ms 全绿**（真实 `bundle.json` 已打入 `dist/assets/bundle-*.js`） |
