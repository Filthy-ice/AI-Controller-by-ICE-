# history — 历史基线档案

本目录保存已经验收的存量/历史记录，**只读归档，不参与新需求状态机**；新任务一律在 `features/`（或 `quick/`）下用 `./sdd new` 新建 CHANGE-ID 并按 SDD 流程走。

## HIST-001 · 存量功能基线（按现有实现）

- 状态：`ACCEPTED`（v1.0）
- 规格哈希：`c16fcb86a05306d39808bc161fb73d497b8832bf4a7a5bbfce67ef0d0ddc2e8f`
- 批准/验收出处：用户 2026-12-16 指令（把之前所有功能按现有实现写成类似 Feature 的开发流程放入 history，以后任务遵守 SDD）
- 内容：Spec（8 条既有功能域：桌面运行时 / 模型服务 / 小说工坊 / 文笔库 / 人物表 / ComfyUI·opencode·SillyTavern / 日志与安装向导 / CLI 与路径）、Design、Tasks、追踪计划、本地构建与测试证据（`cargo test --offline --workspace`、`cargo build --offline`）
- 代码基线：`master` @ `6828c01` + 2026-12-16 工作区改动；全景依赖见 `codebase/controller/ARCHITECTURE.md`
- 说明：本记录是“现有功能记忆”，不做历史修改流水；已知缺口见 `codebase/controller/ARCHITECTURE.md` 第 8 节，后续修复需单建新 Feature。
- 目录：`history/HIST-001/`（含 `approvals/` 与 `evidence/` 附件）
- 运行时依赖补充：[RUNTIME-DEPENDENCIES.md](HIST-001/RUNTIME-DEPENDENCIES.md)——按章串行状态机（第 N 章产出 → 第 N+1 章输入）、单书文件锁与全局任务槽、删章/保存点回退、小说↔文笔库通过 `.人物` 表与文笔参考的双向运行时耦合与部分失败窗口。
- 之后的新任务：先读 `codebase/controller/ARCHITECTURE.md` 与本运行时依赖说明，再在 `features/`/`quick/`/`incidents/` 下用 `./sdd new` 新建 CHANGE-ID 走 SDD 流程；不修改本历史基线记录。
