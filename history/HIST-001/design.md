Change: HIST-001
Version: v1.0
Spec-Hash: c16fcb86a05306d39808bc161fb73d497b8832bf4a7a5bbfce67ef0d0ddc2e8f

# HIST-001 · Design

## 实现方案
- 仓库：`controller`，分支 `master`，基线 `6828c01` + 当前工作区（含 `--service` 常驻服务 IPC）。
- 记录方式：本 Feature 是存量功能基线（不改代码）；入口与依赖全景见 `codebase/controller/ARCHITECTURE.md`，详细源码锚点按需求分节如下。
- 复用约定：所有前端动作经 `app.js::call()` 进入 `main.rs::cmd/cmd_bg → run_dispatch → ipc 或 saobing_app::dispatch`；核心逻辑在 `saobing-core`，不反向依赖 UI。

## REQ-001 桌面壳、常驻服务与界面运行时
- 入口：`crates/saobing-app/src/main.rs:672 main()`；`--service` 分支 `main.rs:675` → `ipc::serve`；界面进程 `cmd` (`main.rs:350`) / `cmd_bg` (`main.rs:372`) / `run_dispatch` (`main.rs:222`) / `is_desktop_local` (`main.rs:209`)。
- 界面：`crates/saobing-app/app/index.html`、`app.js`（`call` 3、`PAGES` 36、`modal` 469）、`dialog.js`（`runBuiltin` 45）、`style.css`；`capabilities/default.json` 窗口 `main,dialog,dialog-*`。
- 状态/并发：弹框单 `DialogState` + `dialog-<id>` 独立窗口；`_modalActive` 防抢占；Linux `GDK_BACKEND=x11`、GTK HeaderBar、桌面集成 `ensure_desktop_integration` (`main.rs:568`)；托盘与 2s 状态线程，`settings.json` 控制主题/自启/关闭到托盘。

## REQ-002 文本模型服务与 ctx 实测
- 入口：`lib.rs::snapshot` (1150)、`service_start` (1430)、`model_feasible` (1400)、`model_lock_set` (839)、`model_engine_set` (393)、`model_autostart_set` (471)、`autostart_launch` (529)、`engines_view` (609)、`bench_start/status` (1467/1486)、`model_add` (330)。
- 核心：`srv.rs`（`engine_feasible` 692、`StartSpec` 939、`start` 1002、`stop` 1375、`server_status` 1438、`gpu_tenants` 1710）、`bench.rs::Bench::run_with` (125)、`scan.rs`、`gguf.rs`、`meta.rs`、`gpu.rs`、`store.rs`。
- 数据：`prefs.json`（model_locks/model_engine/autostart_models/kv_cache/quant_pref/ctx_default）、`state.json`、`ctx-profiles.json`；只操作本软件 state 中记录并核对 PID 的服务。
- 异常/恢复：`bench` 取消/探不到显卡不覆盖档案；`srv` stderr 并入服务日志；Strata 巡检回填 serve.server PID。

## REQ-003 小说工坊
- 入口：`lib.rs::novel_view` (1603)、`novel_detail` (1616)、`novel_sync` (1662)、`novel_job` (1778)；前端 `loadNovel` (1424)、`loadNovelDetail` (1529)、`writeFlow` (1644)、`handleNovelAsk` (1664)、`checkNovelJob` (1718)、`onNvButton` (1735)。
- 核心：`novel.rs` + `novel/rt.rs` + `n01–n19`；写章 `n12::novel_write_chapter` (1077) → `n14::_novel_write_chapter` (153)；验收 `n15/n16`；清理/改章 `n17`；记忆/保存点 `n18`；整理 `n19`；删除/回滚 `n06::novel_delete_chapter` (1440)、`novel_rollback_chapter` (1427)；导入 `n08::novel_import` (1063)；分镜 `n11`；文笔参考经 `style::pick_for_chapter` (3828)。
- 状态/数据：`~/小说/<书>/` 卡片/大纲/章节/文笔格式/分镜/.写前/保存点/回收站；任务互斥 `job_begin` (195)，`ask_ui` (289) 经前端轮询 `novel_job_answer`；取消 `cancel_job` (248) 设置标志并断开在飞模型连接。
- 已知边界：`hint` 内部重试通道不再承载界面提示词；验收失败注入硬缺口；常驻服务与界面兜底双路径均调用同一 dispatch。

## REQ-004 文笔库
- 入口：`lib.rs::style_view` (2137)、`style_search` (2188)、`style_paste` (2200)、`style_delete` (2240)、`style_job` (2247)、`style_st_export` (2461)；前端 `loadStyleTab` (2072)、`onStyleAct` (2210)、`paintStyleRows`。
- 核心：`style.rs`（`index` 257、`save_index` 268、`add_ex` 558、`delete` 776、`embed` 952、`tag_passage` 1049、`harvest` 1775、`search_filtered` 2737、`review_who` 2975、`backfill_who` 3339、`backfill_fit` 3463、`pick_for_chapter` 3828）。
- 数据：`~/文笔库/index.json`、`条目/*.md`、`向量/*.f32`、`回收站/`、`.队列.json`；8089 编码器 `embed_alive` 15s 缓存；模型文本调用 `chat_auto`。
- 已知边界：ST 导出按 tag 字面包含（与全文/向量搜索结果集口径不同，界面已提示）；`harvest` 的 who/pos/judge 元数据补全仍是后续 Feature。

## REQ-005 人物表
- 入口：`lib.rs::cast_view` (2424)、`cast_delete` (2437)、`cast_snap` (2445)、`cast_save` (2724)；`style_job` 中 `cast_scan`、`backfill_calls`；小说侧 `novel_sync` 删书 `novel_cast_on_delete`。
- 核心：`cast.rs`（`cast_file` 163、`save_file` 197、`restore_snap` 615、`rollback_chapter` 696、`anchor` 1079、`drop_folded` 2269、`cast_scan` 2826、`cast_merge` 3175、`novel_cast_update` 3365）、`n01::novel_cast_on_delete` (105)。
- 数据：`~/文笔库/.人物/<书名>.json`、`历史/<hash>/<label>.<ts>.json`、回收站/人物表回退剔除。
- 边界：取消透传至 `novel_cast_update`；写盘失败返回错误；人物表与人物状态卡进行 `card_sync`/`card_reconcile`。

## REQ-006 ComfyUI / opencode / SillyTavern 集成
- 入口：`lib.rs::comfy_view/comfy_act` (1497/1506)、`opencode_act` (1541)、`st_view/st_act` (1569/1583)。
- 核心：`comfy.rs`（`state` 39、`pid_of` 74、`start` 127、`free` 223、`close` 232、`catalog` 376）、`opencode.rs`、`st.rs`；桌面本地动作（open/terminal/web-open）留在界面进程执行。
- 边界：只停本软件管理的服务；启动前显存让路/提示；不改非本软件进程。

## REQ-007 日志与安装向导
- 入口：`lib.rs::logs_sources/logs_view/app_log` (2481/2494)、`wizard_view/wizard_job/wizard_progress` (2516/2529/2597)。
- 核心：`logs.rs`（`tail` 7、`append_line` 32）、`fetch.rs`（`fetch` 209、`cancel` 342）、`install.rs`（`status` 134、`sources` 170、`install_llama` 497）。
- 数据：`~/.local/share/modelcontrollerrs/logs/`、cache 下载/安装状态、下载目录；失败/取消有状态与清理。

## REQ-008 命令行与配置/数据路径
- 入口：`crates/saobing-cli/src/main.rs:20 main()`；`lib.rs::novel_root_set` (2655)。
- 核心：`paths.rs`（`Paths::detect` 31、`legacy` 79）、`store.rs`（`load_prefs` 42、`profile_set` 159）；CLI `set_env_for` 读取 prefs.novel_root。
- 数据：config/data/cache/logs/download 路径；旧版文件只读导入；`settings_get/settings_set` 持久化界面设置。

## 已知边界（既有实现保留）
- `style::harvest` 未补 who/pos/judge 元数据；`n17/n18/n19` 部分 `let _ = _write(...)` 仍吞写盘错误；`gguf_integrity` 未做张量对齐截断校验；`n18` 记忆更新后三步缺独立错误隔离；`n19` 整理章节串行但文案写并行；`rt::style_mode_text` 仍返回空串。
- `novel_job` 的 `ask_ui` 依赖前端全局轮询与单弹框，离开页面/弹框被占会挂起任务。
- `--service`/Unix socket IPC 属于当前工作区新增实现，需后续单独 Feature 固化部署与回归。

## 影响与回滚
- 本基线 Feature 只新增 SDD 记录与移动/归档文档，不修改业务源码；业务代码当前工作区改动（常驻服务 IPC）为既有现场，不回滚、不覆盖。
- 回滚：删除 `history/HIST-001`（归档后）即可移除基线记录；不影响程序运行。

## 验证层次
- 本地代码验证：`cargo build --offline`、`cargo test --offline --workspace`（core 101 + app 1）。
- 真实运行证据：2026-12-16 实机重启验证主窗口 Normal/Focused、8083 随软件启动模型加载 loaded（记录于 `codebase/controller/ONBOARDING.md` 与本次基线说明）。
- 不做外部写入/部署/生产验证。
