# controller 代码地图 — Ai Controller BY ICE

- 仓库：`crates/saobing-core`（核心逻辑）＋ `crates/saobing-app`（Tauri 2 桌面壳与前端）＋ `crates/saobing-cli`（命令行）
- 分支 / 基线：`master`，`HEAD 6828c01` ＋ 2026-12-16 工作区未提交改动（含 `--service` 常驻服务 IPC）；以当前工作树源码为准
- 事实标签：`[VERIFIED_CODE]` 读代码确认；`[VERIFIED_RUNTIME]` 本机实跑确认；`[HYPOTHESIS]` 未确认
- 旧 Python 实现已于 2026-12-16 全部移除（源码、缓存、备份与相关 cron 均删除）；本仓库只保留 Rust 实现，不再依赖任何旧 Python 文件

## 1. 全景架构图

```mermaid
flowchart TB
  subgraph RT["运行时进程"]
    GUI["界面进程 saobing-app<br/>Tauri 2 + WebKitGTK + GTK HeaderBar"]
    SVC["常驻服务 saobing-app --service<br/>Unix socket: $XDG_RUNTIME_DIR/saobing-controller.sock"]
  end

  subgraph UI["前端静态资源 crates/saobing-app/app（无打包器）"]
    HTML["index.html：8 页骨架/侧栏/表格"]
    APPJS["app.js：PAGES/call()/modal()/页面渲染/1s 轮询"]
    DLG["dialog.html + dialog.js：独立无边框弹框/内置脚本"]
    CSS["style.css：暗/亮主题、布局、表格、弹框"]
  end

  subgraph SHELL["Tauri 壳 crates/saobing-app/src/main.rs"]
    CMD["cmd / cmd_bg → run_dispatch"]
    DIALOGCMD["dialog_cmd + DialogState"]
    TRAY["托盘环形 C/R/G + 状态线程 + 主题/桌面集成"]
    IPC["ipc::serve / ipc::request / is_desktop_local"]
  end

  subgraph DISP["调度层 crates/saobing-app/src/lib.rs"]
    DISPATCH["dispatch(name, p) 命令表"]
    JOBS["Job/Cancel/PendingAsk ask_ui"]
    NJ["novel_job 长任务线程"]
    NS["novel_sync 同步读写"]
    SC["style_* / cast_* 命令与 style_job"]
    SNAP["snapshot/cpu_stats/settings/prefs/autostart"]
  end

  subgraph CORE["核心 saobing-core/src"]
    BASE["paths / store / logs"]
    MODEL["scan / gguf / meta / gpu"]
    SRV["srv 四引擎启停 + bench ctx 实测"]
    SIDE["comfy / opencode / st / fetch / install"]
    STYLE["style.rs 文笔库"]
    CAST["cast.rs 人物表"]
    NOVEL["novel.rs + novel/rt.rs + n01–n19"]
  end

  subgraph EXT["外部进程 / 系统"]
    LLAMA["llama-server / KoboldCpp / Strata / Basalt"]
    EMB["bge-m3 编码器 :8089"]
    COMFY["ComfyUI Python"]
    STOC["opencode / SillyTavern node"]
    OS["xdg-open / systemd-user / 桌面自启"]
  end

  subgraph DATA["落盘数据"]
    CFG["~/.config/modelcontrollerrs<br/>prefs.json / settings.json"]
    DATA["~/.local/share/modelcontrollerrs<br/>state.json / ctx-profiles.json / logs/"]
    CACHE["~/.cache/modelcontrollerrs<br/>ctx-probe.status.json / 下载状态"]
    MODELS["~/llama.cpp/models<br/>~/ComfyUI/models/diffusion_models"]
    NOVELF["~/小说/<书>/<br/>卡片/大纲/章节/文笔格式/.写前/保存点/回收站"]
    STYLEF["~/文笔库/<br/>index.json/条目/向量/回收站/.队列.json"]
    CASTF["~/文笔库/.人物/<br/><书>.json + 历史/<hash>/"]
  end

  HTML --> APPJS
  DLG -->|invoke cmd(dialog_*)| CMD
  APPJS -->|call(): dialog_*/theme→cmd<br/>其余→cmd_bg| CMD
  CMD --> DIALOGCMD
  CMD -->|run_dispatch: ipc::request| IPC
  IPC -->|Unix socket| SVC
  SVC -->|saobing_app::dispatch| DISPATCH
  CMD -->|服务未起时本进程兜底| DISPATCH
  SVC -->|2s 后 autostart_run_sync| SNAP

  DISPATCH --> SNAP
  DISPATCH --> NJ
  DISPATCH --> NS
  DISPATCH --> SC
  NJ --> JOBS
  SC --> JOBS
  NJ -->|novel_write_chapter / import / 计划 / 分镜| NOVEL
  NJ -->|set_env / chat| NOVEL
  NJ -->|novel_cast_update| CAST
  NS -->|卡片/章节/大纲/保存点/回滚| NOVEL
  NS -->|删书前 novel_cast_on_delete| CAST
  SC -->|检索/粘贴/提取/复核/回填| STYLE
  SC -->|cast_view/save/scan/snap| CAST

  NOVEL -->|chat_auto / chat_prose_auto| LLAMA
  NOVEL -->|pick_for_chapter / fit| STYLE
  STYLE -->|cast 按在场人物筛| CAST
  STYLE -->|/v1/embeddings + chat| EMB
  STYLE -->|chat_auto| LLAMA
  CAST -->|cast_scan / cast_merge chat| LLAMA
  NOVEL --> NOVELF
  CAST --> CASTF
  STYLE --> STYLEF

  SNAP --> BASE
  SRV --> MODEL
  SRV --> BASE
  SRV --> LLAMA
  SNAP --> SRV
  DISPATCH --> SIDE
  SIDE --> COMFY
  SIDE --> STOC
  SIDE --> OS
  BASE --> CFG
  BASE --> DATA
  BASE --> CACHE
  MODELS --> MODEL
```

## 2. 框架与运行形态

- **技术栈** `[VERIFIED_CODE]`
  - Rust edition 2024 workspace：`saobing-core`（纯逻辑，无 UI）、`saobing-app`（Tauri 2 壳）、`saobing-cli`（命令行）。依赖见 `Cargo.toml` 与各 crate `Cargo.toml`。
  - `saobing-app` 依赖 `tauri 2`（`tray-icon`、`unstable`）、`tauri-runtime 2`、`tauri-plugin-dialog 2`、Linux 下 `gtk 0.18`、`saobing-core`；`saobing-cli` 只依赖 `saobing-core` 与 serde。
  - 前端是手写静态 HTML/CSS/JS，无 npm/打包器；`tauri.conf.json` 的 `build.frontendDist = app`，CSP `default-src 'self'; style-src 'self' 'unsafe-inline'; script-src 'self'`，`withGlobalTauri: true`，`enableGTKAppId: true`。
- **窗口与 Linux 集成** `[VERIFIED_CODE]`
  - 主窗口标题 `Ai Controller BY ICE`，1280×880；`main.rs:672` `main()` 启动；Linux 强制 `GDK_BACKEND=x11`（`main.rs:688`）以兼容 X11 全局热键（IceTranslator F1）；GTK HeaderBar 自绘标题栏随主题变色（`main.rs:705-725` 一带）。
  - 弹框是独立无边框窗口 `dialog-<id>`（`main.rs:34 dialog_cmd`），自绘标题栏/拖动/八向缩放；内置脚本按 key `settings` / `novel_snaps` / `cast_snaps` 分发（`dialog.js:45 runBuiltin`），不使用 `new Function`（CSP 下失效）。
  - `ensure_desktop_integration()`（`main.rs:568`）写入 hicolor 图标 24–256、desktop entry 与自启文件路径；`close_to_tray` 控制关闭到托盘。
- **双进程分工（当前工作树新增，未提交）** `[VERIFIED_CODE]`
  - `main.rs:222 run_dispatch`：桌面本地命令（`open_url`、`open_path`、`style_dir_open`、`cast_dir_open`、`comfy_act open`、`opencode_act web-open/terminal/trash-open`、`st_act open`，见 `main.rs:209 is_desktop_local`）留在界面进程；其余命令先尝试 `ipc::request` 发给常驻服务。
  - `main.rs:235 mod ipc`：Unix socket 路径 `$XDG_RUNTIME_DIR/saobing-controller.sock`（无则 `/tmp/saobing-controller-<uid>.sock`，权限 0600）；`saobing-app --service` 进入 `ipc::serve()`（`main.rs:675`），启动 2 秒后调 `autostart_run_sync` 拉起随软件启动模型，之后逐连接 `handle()` 调 `saobing_app::dispatch`。
  - 服务未启（手动单开界面）时 `run_dispatch` 回退到界面进程内直接 `saobing_app::dispatch`；界面启动的自启线程在 `ipc::alive()` 为真时不再兜底拉起（`main.rs:827` 一带）。
- **命令通道** `[VERIFIED_CODE]`
  - 前端 `call()`（`app.js:3`）：`name` 以 `dialog_` 开头或为 `window_theme_set` 走同步 `cmd`（主线程，建窗/主题），其余走 `async cmd_bg`（`main.rs:372`，`spawn_blocking` 调 `run_dispatch`），避免阻塞 GTK 主线程。
  - 统一返回 `{ok, msg, ...}`；调度层辅助 `ok/fail/from_pair/from_res`（`lib.rs:110-124`）。

## 3. 模块与源码入口

### 3.1 `crates/saobing-app`

| 文件 / 符号 | 职责 | 关键位置 |
|---|---|---|
| `src/main.rs` `DialogState` / `dialog_cmd` | 弹框协议 dialog_open/get/answer/emit/result/drag/resize/close；`dialog-<id>` 唯一窗口 + 内置脚本 key | `main.rs:12`, `main.rs:34` |
| `src/main.rs` `cmd` / `cmd_bg` / `run_dispatch` / `ipc` | Tauri 命令入口、同步/异步分流、IPC 转发、常驻服务 | `main.rs:209-374` |
| `src/main.rs` `tray_*` / `ring_icon` / `ensure_desktop_integration` / `apply_window_theme` / `handle_tray_menu` | 三个环形托盘（CPU/内存/显存）、主托盘菜单、状态线程、桌面图标与主题 | `main.rs:380-660`, `main.rs:554` |
| `src/lib.rs` `dispatch` | 全部命令路由（约 60+ 个命令名）；禁止 panic 外泄 | `lib.rs:13-108` |
| `src/lib.rs` `job_*` / `ask_ui` / `cancel_job` | 单全局 Job 状态、进度、`JOB_CANCEL`、`Condvar` 等界面回话 | `lib.rs:180-327` |
| `src/lib.rs` `snapshot` / `cpu_stats` / `cpu_topology` / `settings_*` | 前端 3s 轮询快照、CPU/内存/显存、设置、模型锁/引擎/自启 | `lib.rs:885-1358` |
| `src/lib.rs` `service_start` / `model_feasible` / `engines_*` / `bench_*` / `model_add` | 模型服务启停、显存判定、引擎发现/安装/删除、ctx 实测、添加模型 | `lib.rs:330-1495` |
| `src/lib.rs` `comfy_*` / `opencode_*` / `st_*` | ComfyUI/opencode/SillyTavern 控制 | `lib.rs:1497-1602` |
| `src/lib.rs` `novel_view/detail/sync/job` / `style_*` / `cast_*` | 小说/文笔库/人物表调度 | `lib.rs:1603-2469` |
| `src/lib.rs` `logs_*` / `wizard_*` / `open_*` / `novel_root_set` / `cast_save` | 日志、安装向导、打开路径/URL、根目录切换、人物表保存 | `lib.rs:2470-2740` |
| `app/index.html` | 8 页骨架、左侧栏/页内子标签、各页表格与按钮 | `app/index.html:1` |
| `app/app.js` | `PAGES`、`call()`、`ICONS/BTN_META` 图标按钮、`modal/formBox/confirmBox`、8 页渲染与动作、1s/2s/3s 轮询 | `app.js:3`, `app.js:36`, `app.js:469` |
| `app/dialog.html` + `dialog.js` | 无边框弹框 DOM/标题栏/缩放手柄/键处理与三个内置脚本 | `dialog.js:45 runBuiltin` |
| `app/style.css` | 深/浅主题、布局、表格列宽百分比拖拽、弹框与托盘样式 | `app/style.css:1` |
| `tauri.conf.json` / `capabilities/default.json` | 窗口配置、CSP、权限窗口 `main,dialog,dialog-*` | `tauri.conf.json:21`, `capabilities/default.json:4` |

### 3.2 `crates/saobing-cli/src/main.rs`

- 入口 `fn main()`（`saobing-cli/src/main.rs:20`），子命令：`models`、`scan`、`services`、`stop`、`engines`、`feasible`、`style`、`ctx-probe`（`main.rs:24-45`）。
- 直接用 `saobing-core`，与 app 共用 `Paths/rt::Env`；`set_env_for()` 从 `prefs.novel_root` 读作品根（`main.rs:120` 一带）。

### 3.3 `crates/saobing-core`

| 模块 | 职责与关键入口 | 依赖 / 数据 |
|---|---|---|
| `paths.rs` | 本软件 config/data/cache/download/logs 路径（`Paths::detect` `paths.rs:31`），旧版路径只读（`legacy` `paths.rs:79`） | 目录 `paths.rs:49-66` |
| `store.rs` | 原子写 JSON、prefs/state/ctx-profiles 档案、端口探测（`load_prefs` 42、`profile_set` 159、`State` 267） | 无 |
| `logs.rs` | 日志尾读（UTF-8 边界、1MiB）与追加 | 无 |
| `gguf.rs` | 有界 GGUF 头解析（`GgufHeader::parse` 122）、完整性检查（`gguf_integrity` 410） | 模型文件 |
| `meta.rs` | 量化/量化排序、KV/显存预测（`predict` 108、`vram_estimate` 152、`model_quant` 184） | GGUF 头 |
| `scan.rs` | 模型目录扫描与家族合并（`model_dirs` 19、`scan_models` 107、`model_list` 342、`scan_home` 452） | `~/llama.cpp/models`, `~/ComfyUI/models/diffusion_models` |
| `gpu.rs` | NVIDIA/系统显卡探测与 2s 缓存（`probe` 61、`probe_quick` 97） | 外部驱动 |
| `srv.rs` | 四引擎发现/可行性/启动/停止/状态（`Engine` 33、`engine_feasible` 692、`StartSpec` 939、`start` 1002、`stop` 1375、`server_status` 1438、`gpu_tenants` 1710） | 模型文件、外部进程、state |
| `bench.rs` | ctx 阶梯实测（`Bench::run_with` 125），逐档启动探活、写 ctx 档案、测后恢复 | `srv.rs`、`meta.rs`、`store.rs` |
| `comfy.rs` | ComfyUI 状态/pid/启停/空闲释放/目录清单（`state` 39、`start` 127、`free` 223、`close` 232、`catalog` 376） | ComfyUI venv/日志/pid |
| `opencode.rs` | opencode 发现/版本/web serve/attach/改配置/日志清理 | opencode 配置与进程 |
| `st.rs` | SillyTavern 配置/pid/启停/attach 模型服务 | ST 配置/进程 |
| `fetch.rs` | 带续传/状态/取消的下载器（`fetch` 209、`cancel` 342） | 网络、cache 状态 |
| `install.rs` | llama.cpp 运行包来源/版本/下载安装（`status` 134、`install_llama` 497） | 网络、fetcher、二进制 |
| `style.rs` | 文笔库：条目增删/索引/向量/搜索/提取/复核/回填/写作参考（`index` 257、`add_ex` 558、`delete` 776、`embed` 952、`tag_passage` 1049、`harvest` 1775、`search_filtered` 2737、`review_who` 2975、`backfill_*` 3339/3463、`pick_for_chapter` 3828） | `~/文笔库`, 8089 编码器, cast/cast::who, 文本模型 |
| `cast.rs` | 人物表存取/合并/称呼方向/核卡/历史档/扫描/并组/删章删书回退（`anchor` 1079、`save_file` 197、`restore_snap` 615、`rollback_chapter` 696、`drop_folded` 2269、`cast_scan` 2826、`cast_merge` 3175、`novel_cast_update` 3365） | `~/文笔库/.人物`, 文本模型 |
| `novel.rs` + `novel/rt.rs` | 小说底座：常量/预算/读网络文本/`book_dir` 209、章节枚举、`chat_opt`/`chat_payload`/`sampling`（967 发 `/v1/chat/completions`）、`rt::Env/set_env` 50、`chat_auto/chat_prose_auto` 142/169、`act_log` 126 | 小说文件、文本模型 |
| `novel/n01–n19` | 历史由旧 Python 逐段迁移（旧文件已移除）：n01 删书/人名池/人物表删除；n02 计划解析/任务单切分；n03 任务单补齐/拆分/校准；n04 分卷/校准；n05 细化本卷/体检/大纲重排；n06 创建/记忆/分章/回滚；n07 残章审计/章名/摘要补全；n08 导入/记忆提取；n09 上下文/检索；n10 技能块/风格档案/校验清单；n11 场景账/分镜；n12 章节锁/场景定位/断裂扫描；n13 结尾锚点/续写切分；n14 写章主流水线；n15 验收解析；n16 验收硬缺口/得分/卡片项；n17 清理/追加/改章/润色；n18 记忆更新/伏笔/线索合并/保存点；n19 段落整理/重排 | 小说文件、rt、style、cast、文本模型 |

### 3.4 依赖规则

- `saobing-core` **不依赖** `saobing-app`/`tauri`/`gtk`；所有 UI、托盘、IPC 只在 `saobing-app`。`saobing-cli` → `saobing-core`。
- `saobing-app` → `saobing-core`（单向）；前端 `app/*` → `app.js` → `main.rs` 命令 → `lib.rs::dispatch` → `saobing-core::*`。
- 跨核心模块：`novel::*` 调 `style::*`（写章取文笔参考/查重）与 `cast::*`（人物表块/更新/回退）；`style::*` 调 `cast::*`（按在场人物筛、读人物表）；`cast::*` 依赖 `novel::*` 读取章节/卡片与 `style` 的 `ckpt_key`；`novel::rt` 是所有 novel nXX 到 `novel.rs`/`style`/`cast`/`act_log` 的适配层。
- 外部依赖：模型/编码器/ComfyUI/ST/opencode 均为外部进程，`saobing-core` 通过本地 HTTP/TCP 或 cmdline 核对管理；不在本仓库构建。

## 4. 前端页面 → 命令 → 核心模块映射

| 页面（PAGES） | 前端入口 | 主要命令 | 核心实现 | 主要数据 |
|---|---|---|---|---|
| `service` 文本模型服务 | `refreshService` / `onServiceAct` / `loadEngines` / `pollBench` | `snapshot`, `pref_set`, `ctx_default_set`, `service_start/stop/stop_all`, `model_feasible`, `model_lock_set`, `model_engine_set`, `model_autostart_set`, `autostart_run`, `engines_view`, `engine_check`, `engine_remove`, `model_add`, `bench_start/status/cancel` | `srv.rs`, `bench.rs`, `scan.rs`, `gguf.rs`, `meta.rs`, `gpu.rs`, `store.rs`, `install.rs` | prefs/state/ctx-profiles、模型目录、引擎二进制 |
| `novel` 小说工坊 | `loadNovel`, `loadNovelDetail`, `writeFlow`, `startNovelJob`, `handleNovelAsk`, `checkNovelJob`, `onNvButton/onNvChAct/onNvCardAct/onNvPlanAct` | `novel_view`, `novel_detail`, `novel_job`（write/import/memory/rebuild/reread/plan_extend/plan_calibrate/detail_volume/task_expand/task_split/storyboard/storyboard_book/styleprofile/fsbackfill/tidy/revise_chapter/clean_junk/state_format/plan_ask/write_two/create）, `novel_job_status/cancel/answer`, `novel_sync`（set_genre/plan_health/plan_audit/save_plan/snap_*/delete_book/chapter_delete/chapter_read/export/storyboard_view/residue/card_write/chapter_write/style_profile_read/write/plan_put_line）, `novel_root_set`, `novel_dir_open` | `novel.rs` + `n01–n19` + `rt.rs`, `cast.rs`, `style.rs`, `llama` 文本模型 | `~/小说/<书>/` 全部文件、`~/文笔库/.人物` |
| `style` 文笔库 | `loadStyleTab`, `loadStyleList`, `paintStyleRows`, `viewStyleEntry`, `onStyleAct`, `loadCastList/File`, `onCastAct/Row` | `style_view/list/get/search/paste/delete/job/job_status/job_cancel/st_export/check/dir_open`, `cast_view/save/delete/snap/dir_open` | `style.rs`, `cast.rs`, 8089 编码器, 文本模型 | `~/文笔库/`（index.json、条目、向量、队列、回收站）、`.人物/` |
| `comfy` ComfyUI | `refreshComfy`, `onComfyAct`, catalog 过滤 | `comfy_view`, `comfy_act`（start/close/free/open） | `comfy.rs`, `srv.rs`（让路/显存） | ComfyUI 目录/日志/pid、显存 |
| `opencode` | `refreshOpencode`, `onOcAct` | `opencode_view`, `opencode_act` | `opencode.rs` | opencode 配置/日志/进程 |
| `sillytavern` | `refreshSt`, `onStAct` | `st_view`, `st_act` | `st.rs` | SillyTavern 配置/进程 |
| `logs` | `loadLogSources`, `loadLog` | `logs_sources`, `logs_view`, `app_log` | `logs.rs` | `~/.local/share/modelcontrollerrs/logs/` 等 |
| `wizard` 安装向导 | `loadWizard`, `onWizardAct`, `checkWizardJob` | `wizard_view`, `wizard_job`, `wizard_progress`, `open_url` | `install.rs`, `fetch.rs`, `scan.rs`, `gguf.rs` | 下载目录、cache 下载状态、日志 |

公共 UI 协议：
- 弹框：`modal()`（`app.js:469`）→ `dialog_open`，120ms 轮询 `dialog_result` 取 events/ready/closed，`dialog_answer` 写回结果；单 `DialogState`，新弹框替换旧弹框；`_modalActive` 统计防后台任务提问抢占正在编辑的弹框。
- 后台任务：`job_begin` 全局互斥 → 线程执行 → `job_progress`/`job_finish`；前端 1s 轮询 `novel_job_status` / `style_job_status`；`ask_ui`（`lib.rs:289`）通过 `PENDING`+`Condvar` 等 `novel_job_answer`，取消 `cancel_job` 置 `JOB_CANCEL` 并 `novel::cancel_all()` 断开在飞请求。
- 结果约定：所有命令 `{ok: bool, msg: string, ...}` 或直接数据对象（如 `snapshot` 无 ok）。

## 5. 数据、配置与状态

| 位置 | 内容 | 写入方 / 入口 |
|---|---|---|
| `~/.config/modelcontrollerrs/prefs.json` | kv_cache、quant_pref、ctx_default、model_locks、model_engine、autostart_models、novel_root 等 | `store::save_prefs` / `lib.rs::pref_set/model_*`、旧版只读导入 |
| `~/.config/modelcontrollerrs/settings.json` | theme、autostart、close_to_tray | `lib.rs::settings_set` |
| `~/.local/share/modelcontrollerrs/state.json` | 本软件启动的服务记录（端口/pid/path/ctx/engine/cache/alias 等） | `srv::start/stop`、`store` |
| `~/.local/share/modelcontrollerrs/ctx-profiles.json` | 各模型 ctx 实测档案（ok/fail/max/rec/note） | `bench.rs` / `store::profile_set` |
| `~/.local/share/modelcontrollerrs/logs/` | `srv-<port>.log`、`act-novel.log`、`act-style.log`、`ctx-probe.log` 等 | `srv.rs`、`rt::act_log`、`bench.rs` |
| `~/.cache/modelcontrollerrs/` | `ctx-probe.status.json`、下载/安装状态 | `bench.rs`、`fetch.rs`、`install.rs` |
| `~/小说/<书名>/`（可由 prefs 改） | `novel.json`、`大纲.md`、`设定卡.md`、`人物状态.md`、`前情摘要.md`、`故事线.md`、`其他.md`、`伏笔清单.md`、`文笔格式.md`、`写作技能.md`、`章节/第NNN章·名.md`、`分镜/`、`.写前/第NNN章/`、`保存点/<ts>/`、`回收站/`（含修改前/记忆卡、回退剔除等） | `n01–n19`、`lib.rs::novel_sync`、`novel_delete_chapter` |
| `~/文笔库/` | `index.json`（条目主索引）、`条目/<编号>·<标签>.md`、`向量/<编号>.f32`、`回收站/<ts>-<eid>/`、`.队列.json`、`.编号占用.json`、`.回填取消` | `style.rs` |
| `~/文笔库/.人物/` | `<书名>.json` 人物/关系表、`历史/<表哈希>/<label>.<ts>.json`、回收站/人物表回退剔除 | `cast.rs`、`n01::novel_cast_on_delete`、`n06/n07` 回退 |
| `~/llama.cpp/models`、`~/ComfyUI/models/diffusion_models` | 模型文件扫描来源（后者不进 llama-server） | `scan.rs::model_dirs` |
| `~/.local/share/applications/*.desktop`、`~/.config/autostart/saobing-model-controller-rs.desktop` | 软件桌面入口与自启路径（随可执行文件路径刷新） | `main.rs::ensure_desktop_integration` |
| 旧版 `~/llama-console.prefs.json`、`llama-ctx-profiles.json`、`llama-console.state.json` | 只读兼容导入，不写不改 | `paths::legacy`、`store::import_ctx_profiles` |

## 6. 关键流程链

1. **启动与随软件启动模型** `[VERIFIED_RUNTIME]`
   - 界面进程启动 → `setup` 中创建托盘/环形监控、启动状态线程 → 2s 后，如果 `ipc::alive()` 为假，界面进程调用 `autostart_run`（`main.rs:827` 一带）；常驻服务进程 `--service` 启动 2s 后自己调 `autostart_run_sync`（`main.rs:302`）。
   - `autostart_run_sync` → `autostart_launch`（`lib.rs:529`）：按 `prefs.autostart_models` 逐条算显存预算（扣掉已排队自启模型），查是否已运行，选端口/引擎，`srv::start`；Basalt 设 `basalt_ram_reserve_mib=Some(0)`（约 90% 内存目标）；失败项汇成 `ok:false`。
2. **模型服务启动/停止/显存闸门**
   - 前端 `service_start`/`service_stop` → `lib.rs` → `srv::start`（`srv.rs:1002`）先 `engine_feasible`（692）判显存/ctx/引擎，必要时让路 ComfyUI/壁纸，四引擎命令构造与就绪等待；`state.json` 记 pid/端口。`snapshot`（`lib.rs:1150`）每 3s 用 `server_status`（`srv.rs:1438`）探活 + `/v1/models` + `/slots` 算 busy/显存/ctx；停止走 `srv::stop`（1375）核对 PID 后 TERM/等待释放。
   - ctx 实测：`bench_start` → 线程 `Bench::run_with`（`bench.rs:125`）逐档 2048…262144 启动探活，过一档写 `ctx-profiles.json`，测前停旧服务、测后按原配置恢复。
3. **写章流水线**
   - `writeFlow`（`app.js:1644`）→ `novel_job(kind=write)`（`lib.rs:1778`）→ `novel_write_chapter`（`n12.rs:1077`）→ `_novel_write_chapter`（`n14.rs:153`）：写前任务单闸门/常识核对/事实核对/写前问答（有 `ask` 回调时）→ 定上下文（人物表/文笔库参考/技能/分镜/检索/前情）→ 按场或整章写（`chat_prose_auto`）→ 字数不够整章润色（`n13`）→ 英文/性别清理 → 查重定点重写 → 验收（`n15` `novel_req_audit` + `n16` 硬缺口/得分/卡片项）→ 事实复核 → 写章文件 + 分镜同步 + 记忆卡/人物状态/伏笔更新 → `lib.rs` 调 `cast::novel_cast_update` 并入人物表。
   - 待答交互：`ask_ui("note"/"ask"/"confirm")` 把问题放入 `PENDING`；前端 `checkNovelJob`（`app.js:1718`，全局 1s）发现 `js.ask` 且无弹框占用时走 `handleNovelAsk` 弹窗，结果 `novel_job_answer` 回传；`cancel_job` 置 `JOB_CANCEL` 并唤醒。
4. **删章/删书/保存点回退**
   - 删章：`chapter_delete` → `novel_delete_chapter`（`n06.rs:1440`）校验只能删最新章 → 正文挪 `回收站/`/硬删 → `novel_rollback_chapter`（`n06.rs:1427`）按 `.写前/第NNN章` 快照整张还原记忆/人物状态/设定卡，否则按章号从大纲/故事线/前情摘要/伏笔/人物表回退（`n07`、`cast::rollback_chapter`），分镜挪回收站，清理过期快照并核对残章。
   - 删书：`delete_book` 先 `novel_cast_on_delete`（`n01.rs:105`）处理人物表（导入书还原/选项移除），再 `novel_delete` 挪整本进回收站；`save_plan` 整份写 `大纲.md` 前后备份到 `回收站/修改前/记忆卡/`。
   - 保存点：`snap_save/list/restore/delete`（`n18.rs`）存 `保存点/<ts>/`，恢复时把比它晚的章挪 `回收站/回退剔除/`。
5. **文笔库提取/检索/写章参考**
   - 粘贴：`style_paste` → `style::tag_passage`（模型打标签）→ `style::add_ex`（查重、算 fit、可选向量、写条目 md + `index.json`）。
   - 提取：`style_job(kind=harvest/harvest_batch/resume_queue)` → `style::harvest`（分块读 txt → 模型摘录 → `verbatim_find` 逐字校验 → 写条目/向量 → 检查点 `.队列.json`）。
   - 搜索：`style_search` → `style::search_filtered`（标签/向量 RRF + 场景/人物筛）→ 前端分页 150 条；ST 导出 `style_st_export` 按标签字面包含（手写口径与全文搜索不同，见已知风险）。
   - 写章参考：`_novel_write_chapter` → `style_pick_for_chapter` → `style::pick_for_chapter`（模型拆类目词/标签兜底、首标签匹配、`cast::who` 场景筛、按种子抽样取参考块）；`style::embed_alive` 15s TTL 缓存，8089 编码器。
6. **人物表同步**
   - 导入：`novel_import` → `_with_cast_in_import` → `rt::style_cast_scan` → `cast::cast_scan`（分块抽人物/关系，带 genre、resume/merge）→ 失败时可回退。
   - 写章/改章后：`cast::novel_cast_update` 读正文增量抽人/关系 → `union` → `hist_save`（历史档）→ `cast_merge` 并组/别称 → `drop_folded` → `card_sync` 与人物状态卡对齐 → `card_reconcile` 核卡 → 保存表。

## 6.1 运行时依赖：跨章状态机与小说↔文笔库耦合

完整版本见 `history/HIST-001/RUNTIME-DEPENDENCIES.md`；这里列代码地图必须记住的运行时事实。

- **一本书是按章串行的状态机**：第 N 章输入 = 卡片（设定卡/人物状态/大纲/前情摘要/故事线/伏笔清单未回收）+ 第 N-1 章全文（头 4000+尾，最多 8000）+ 本章任务单/分镜（依赖任务单与上一章尾指纹，过期重算）+ 跨章检索 `.章节检索.json`（只召回 `<=N-2` 章，需 8089）+ 人物关系表（`.人物`）+ 文笔参考（`style::pick_for_chapter`，跳过存疑条目）+ 文笔格式/人名池/时间线/其他事实。
- **第 N 章输出立即成为第 N+1 章输入**：`章节/第NNN章·名.md`、`.写前/第NNN章/` 快照（卡片+novel.json+_人物表.json）、`novel_update_memory` 更新的记忆卡（人物状态/前情摘要/故事线/其他/伏笔清单/`.记忆进度.json`）、`cast::novel_cast_update` 写回的 `.人物` 表与 `chNNN` 历史档、`novel.json` 历史/完结标记、分镜同名同步。写章不能乱序/并行同一本书。
- **锁与全局任务槽**：单书 `novel_book_lock` 用 `.写.lock` 文件锁（同线程可重入，`n12.rs:1006-1058`）；写章非阻塞取锁，两本一起写走两个不同书线程。`novel_job`、`style_job`、`wizard_job` 共用全局 `job_begin`/`JOB_CANCEL`/`PENDING ask_ui`（`lib.rs:175-327`），所以写章与文笔库提取/复核不能同时跑；`ask_ui` 等前端轮询 `novel_job_answer`，弹框被占或离开页面会占住任务槽。
- **删章/改章/保存点的运行时依赖**：只能删最新章；有 `.写前/第NNN章` 时整张还原卡片+novel.json+人物表，否则按章号回退卡片并调 `cast::rollback_chapter`（历史档 `chNNN`），分镜挪回收站；保存点恢复会把晚于它的章节挪 `回收站/回退剔除/`。改章后同样跑 `novel_cast_update` 回写人物表。
- **小说↔文笔库强耦合点**：写章只读文笔库（参考/查重）；`novel_import`/写章/改章/删章/删书会写 `.人物` 表；文笔库 `cast_scan/cast_save/cast_delete/snap/backfill_calls` 也写同一目录；`style::search_filtered` 按人物筛时读 `.人物`（`cast::who`）；`pick_for_chapter` 跳过 `fit_state=="存疑"`，因此文笔库复核/回填会改变下一章参考池；`novel_cast_update` 读 `人物状态.md` 做 `card_sync/card_reconcile` 但只写回表。
- **部分失败窗口**：章节文件先落盘，随后才 `novel_update_memory` 和 `novel_cast_update`；记忆更新失败在报告里只是警告，下一章会读到旧卡；人物表/卡片/章节不是单一事务，中途取消或失败可能停在“章节已写、卡或表未更新”的中间态。

## 7. 测试与环境基线

- 构建：`cargo build --offline`（USTC sparse 镜像 crates，`Cargo.lock` 固定）；测试：`cargo test --offline --workspace`（core 101 项 + app 1 项，2026-12-16 本轮通过） `[VERIFIED_RUNTIME]`。
- 前端无构建：改 `app/*` 后需 `cargo build` 重新嵌入（二进制 mtime 应晚于改动）。
- CLI 冒烟：`./target/debug/saobing-cli models|scan|services|engines|feasible`；`ctx-probe` 会真实启停 8099 端口模型，非必要不在用户机器上跑。
- 实机依赖：`~/llama.cpp/llama-b11840/llama-server`、`basalt-v0.7.2`、KoboldCpp、Strata、bge-m3 GGUF(8089)、ComfyUI venv、opencode、SillyTavern；Linux 桌面需 XWayland（DISPLAY/XAUTHORITY），`GDK_BACKEND=x11`。
- SDD 工作区自身：`./sdd validate --offline`、`./sdd status <ID>`；本仓库已登记为 SDD 仓库 `controller`（路径 `.`，分支 `master`）。

## 8. 已知风险与缺口（代码地图视角）

1. **任务提问回环**：`novel_job` 的 `ask_ui` 依赖前端全局轮询 `novel_job_status` + 单弹框 `modal()`；虽有 `_modalActive` 防抢占，离开小说页/弹框被占时任务仍会挂起并占全局 Job。
2. **双路径读写同一批文件**：写章经 `novel_job → novel_write → novel_memory`，改卡/计划/保存点经 `novel_sync → novel_memory`；备份/回收站/回退口径分在 `n06/n07/n18/cast/n17`，跨入口一致性风险高。
3. **文笔库搜索与导出口径不同**：`style::search_filtered`（模糊标签+向量+人物筛） vs `style_st_export` 的 `style::list(tag)` 字面包含；前端已改文案提示“按标签包含搜索词”，但仍可能与搜索结果条数不同。
4. **人物表跨页跨模块**：`cast_core` 被 `novel_job`、`novel_sync`、`style_cmd` 三处调用，目录 `~/文笔库/.人物` 同时属于小说和文笔库，UI 需从小说详情跳文笔库人物表标签。
5. **OCR 审查遗留项**（2026-12-16）：`style::harvest` 未补 who/pos/judge 元数据；`n17/n18/n19` 多处 `let _ = _write(...)` 仍吞写盘错误；`gguf_integrity` 未做张量表对齐截断校验；`n18` 记忆更新后三步缺独立错误隔离；`n19` 整理章节仍串行却文案写并行；`rt::style_mode_text` 仍返回空串。修复前属已知缺口。
6. **常驻服务 IPC 为工作区新增**：`--service`/Unix socket 分支及 `autostart_run_sync` 尚未提交、缺配套 unit/安装脚本校验；手工单开界面时走进程内 dispatch 回退，两条路径需分别回归。
7. **图标按钮可发现性**：用户明确要求全站图标按钮 + 工具提示；可发现性依赖 `BTN_META` 文案，新增按钮漏配 meta 会退回中文文字或错图标（`applyIconButtons` 回退 `check`）。

## 9. 相关文档

- 依赖图（小说工坊/文笔库详细交互图）：`docs/qgraphflow/novel-style-deps-architecture/index.html`（graph.json / diagram.svg 同目录）
- 迁移总纲与旧版口径：`规格/00-总纲.md`
- SDD 工作流：`README.md`、`AGENTS.md`、`docs/workflow.md`、`project/STATE.md`
- 上线/接入记录：`codebase/controller/ONBOARDING.md`
