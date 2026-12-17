# HIST-001 · 存量功能基线（按现有实现）

## 原始意图与来源
- 来源：用户 2026-12-16 指令——现有软件此前没有 SDD，需要一份“现有功能记忆”：把之前所有功能按照现有实现（不记录逐次修改历史）写成类似 Feature 的开发流程并归入 `history`，以后新任务再按 SDD 流程走。
- 代码基线：仓库 `controller`（`master`，`HEAD 6828c01` + 当前工作区未提交改动），源码与既有实机验证记录；不包含旧 Python 文件（只读参考）。
- 相关导航：`codebase/controller/ARCHITECTURE.md`、`codebase/controller/ONBOARDING.md`、`docs/qgraphflow/novel-style-deps-architecture/`。

## 目标与非目标
- 目标：把当前软件已有功能、边界、数据文件与验证方式固化为一份历史基线 Feature（Spec/Design/Tasks/追踪/证据），作为后续 SDD 变更的事实起点。
- 非目标：不修改任何现有代码或行为；不记录历史逐次修改日志；不把已知缺口宣称为已修复（缺口保留记录于代码地图第 8 节与设计“已知边界”）；不新增功能。
- 仓库范围：`controller`（`crates/saobing-core`、`crates/saobing-app`、`crates/saobing-cli`）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | 桌面壳为 Tauri 2 + 手写 HTML/CSS/JS；`cmd` 主线程处理弹框/主题，`cmd_bg` 线程池处理其余命令 | `crates/saobing-app/src/main.rs:350-377`、`app/app.js:3`，2026-12-16 |
| VERIFIED_CODE | 当前工作区新增 `--service` 常驻进程与 Unix socket IPC，界面进程优先转发，服务不在时本进程兜底 | `main.rs:209-328`、`main.rs:675` |
| VERIFIED_CODE | 八页与全部 dispatch 命令已接线，统一返回 `{ok,msg,...}` | `crates/saobing-app/src/lib.rs:13-108`、`app/app.js:36-45` |
| VERIFIED_CODE | 小说 `n01–n19` 与 `style.rs`/`cast.rs` 直接读写文件系统数据目录，备份/回滚走回收站与快照 | `crates/saobing-core/src/novel/*`、`style.rs`、`cast.rs` |
| VERIFIED_RUNTIME | 2026-12-16 本机实跑：`cargo test --offline --workspace` 通过（core 101 + app 1）；重启后主窗口可见、随软件启动的 8083 Basalt 模型加载成功 | 本机环境，2026-12-16 |

## 行为与验收
### REQ-001: 桌面壳、常驻服务与界面运行时
WHEN 用户启动软件（或通过 `--service` 启动后台）THEN 系统 SHALL 显示主窗口与托盘 C/R/G 监控，支持主题切换、关闭到托盘、独立无边框弹框与桌面图标/自启文件；界面命令经 `cmd/cmd_bg` 路由，常驻服务在线时经 Unix socket 转发并在服务缺失时回退进程内执行。
验收：主窗口可见且标题/图标正确；弹框有自绘标题栏、可拖动/缩放/关闭；设置可切换主题与自启并生效。

### REQ-002: 文本模型服务与 ctx 实测
WHEN 用户在模型服务页操作 THEN 系统 SHALL 扫描本地模型与四引擎（llama.cpp/KoboldCpp/Strata/Basalt）、按显存/内存/ctx 判定可行性并阻止装不下的启动、支持启停/状态/日志/模型锁与引擎选择、随软件启动（扣减其他自启模型显存，Basalt 自启预留 0 MiB）、添加模型完整性检查，以及 ctx 阶梯实测并保存档案；停止只处理本软件记录的 PID。
验收：模型列表、启动/停止、显存判定、自启模型自动拉起（8083 loaded）、ctx 实测失败/取消/档案写入均符合既有口径。

### REQ-003: 小说工坊
WHEN 作者在小说工坊操作作品、卡片、大纲、章节计划、已写章节或写作台 THEN 系统 SHALL 支持作品列表/详情的写作台、记忆卡、已写章节、章节计划、大纲全文；写章流水线（写前核对/问答、按场或整章写、润色、查重、验收、事实复核、人物表同步）、连写多章、取消与异常收口；改章/清理/整理/重读/重压/导入/删章删书回退/保存点/风格档案/导出，并按既有口径写文件与回收站备份。
验收：能读写 `~/小说/<书>/` 全部数据文件，写章可取消且任务不永久卡忙，删章只能删最新一章并整张还原动笔前快照（人物表一起回退）。

### REQ-004: 文笔库
WHEN 用户在文笔库页操作 THEN 系统 SHALL 维护 `~/文笔库/index.json` 与条目/向量文件，支持列表分页（150/页）、标签/身份词/关系/按在场人物筛的搜索、粘贴入库、从 txt 批量提取与断点续队列、复核/回填、删除进回收站；写章时可挑选参考文笔，支持导出 SillyTavern 世界书。
验收：条目增删查改落盘一致；8089 编码器不可用时降级不崩溃；写前参考与查重不破坏已有索引。

### REQ-005: 人物表
WHEN 小说导入、写章/改章完成、删章或删书时 THEN 系统 SHALL 在 `~/文笔库/.人物/` 维护人物/关系表（扫描、并组合并、称呼方向、卡同步/核对、历史档），并支持文笔库页编辑/保存/删除/快照/回退与关系图；删章/删书按既有规则回退人物表。
验收：人物表与人物状态卡/章节同步规则既有行为不回归；写盘失败有明确错误而非误报成功。

### REQ-006: ComfyUI / opencode / SillyTavern 集成
WHEN 用户在这三个页面操作 THEN 系统 SHALL 探测/展示状态与模型列表，支持按既有脚本或直接进程方式启动/停止/打开，并在显存冲突时按既有规则提示 STOP/让路；不改动非本软件启动的外部服务。
验收：页面状态、启停、日志入口与显存提示可用。

### REQ-007: 日志与安装向导
WHEN 用户查看日志或使用安装向导 THEN 系统 SHALL 按来源尾读日志、展示组件/来源状态、执行受控下载/安装 llama.cpp 运行包并支持取消/进度；下载走续传与状态文件，安装只动本软件管理范围。
验收：日志可读且不整份载入；向导任务有状态与清理。

### REQ-008: 命令行与配置/数据路径
WHEN 用户运行 `saobing-cli` 或查看配置 THEN 系统 SHALL 提供 models/scan/services/stop/engines/feasible/style/ctx-probe 子命令，并使用固定路径布局：`~/.config/modelcontrollerrs`、`~/.local/share/modelcontrollerrs`、`~/.cache/modelcontrollerrs`、`~/小说`（可由 prefs.novel_root 覆盖）、`~/文笔库`；旧版 prefs/state/ctx 文件只读导入不写回。
验收：CLI 与 app 共用 core 行为；目录和配置文件读写符合既有实现。

## 未决问题
- 无阻塞问题（本记录为现有实现基线，不新增业务决策）。

## 允许动作与停止条件
- 本基线记录仅允许本地取证（`cargo build/test --offline`、源码阅读）；不部署、不改生产数据、不启动真实模型服务（已有运行态仅只读检查）。
- 若发现现有实现与记录矛盾，记录偏差并新建后续 Feature，不在本基线记录中私自改口。

## 时间估算
- 基线整理约 0.5 小时；本地验证约 2 分钟（离线构建与测试）；不含历史迁移工时。
