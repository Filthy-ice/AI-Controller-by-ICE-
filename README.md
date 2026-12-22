# AI Controller by ICE

> 本地大模型与创作工作台：基于 Rust + Tauri 2 的桌面控制器，集成模型服务管理、小说工坊、文笔库、人物表、ComfyUI、opencode 与 SillyTavern 控制。

## 当前状态

- **目前仅发布 Linux 版本**（在 Ubuntu / GNOME Wayland + XWayland 上开发与验证；通过 `GDK_BACKEND=x11` 运行以兼容 X11 全局热键与 GTK 自绘标题栏）。Windows / macOS 暂未验证，暂不作为当前支持平台。
- **功能仍在完善中**，接口、界面与数据格式可能继续调整；已知缺口与运行风险见 [`codebase/controller/ARCHITECTURE.md`](codebase/controller/ARCHITECTURE.md) 第 8 节和 [`history/HIST-001/RUNTIME-DEPENDENCIES.md`](history/HIST-001/RUNTIME-DEPENDENCIES.md)。

## 主要功能

- **文本模型服务**：llama.cpp / KoboldCpp / Strata / Basalt 四引擎模型扫描、显存与内存可行性判定、启停与日志、按模型选择引擎、模型锁（端口/ctx）、随软件启动、ctx 实测与档案。
- **小说工坊**：作品列表与详情（写作台 / 记忆卡 / 已写章节 / 章节计划 / 大纲全文），长篇续写流水线、写前问答、验收与事实复核、保存点、删章回退、导入导出、风格档案；按章串行维护记忆卡与人物表。
  - **远程模型提示**：远程模型接入与导入/规划流程可用，但内置提示词和写作 Skill 主要围绕本地模型反复调试，**远程模型写章尚未调通/未针对性调试**；远程模型使用独立的 `写作技能-远程.md`（默认模板为未调试版），真实效果需按所用远程厂商/模型自行调整。小说工坊主页「Skill 文件…」按钮列出软件级写作 Skill 和功能提示词模板（本地/远程分开，位于 `~/小说/提示词/`），可直接编辑保存；功能提示词里的 `{{占位符}}` 由程序插入设定卡/摘要/计划等固定数据块，占位符必须原样保留且可从界面按钮选择性插入，缺少必需占位符无法保存；每本书自己只有 `文笔格式.md`；换用其他本地模型也可能需要相应调整。
- **文笔库**：认可段落收藏、标签/语义检索、批量提取与队列续跑、复核/回填、写作时文笔参考、条目回收站、人物表管理与关系图、SillyTavern 世界书导出。
- **生态集成**：ComfyUI、opencode、SillyTavern 状态检测、启停、显存让路与日志/配置入口。
- **桌面体验**：托盘 CPU/内存/显存环形监控与只读菜单、明暗/跟随系统主题、独立无边框弹框、桌面图标与自启文件、设置、日志、安装向导。
- **命令行**：`saobing-cli`（models / scan / services / stop / engines / feasible / style / ctx-probe）。

## 开发与运行

要求：Linux 桌面（XWayland / GTK3 / WebKitGTK）、Rust edition 2024（离线依赖配置）。

```bash
cargo build --offline
cargo test --offline --workspace
./target/debug/saobing-app            # 桌面界面
./target/debug/saobing-cli --help     # 命令行
```

后台常驻服务形态：`saobing-app --service`（通过 `$XDG_RUNTIME_DIR/saobing-controller.sock` 向界面进程提供统一调度，并负责随软件启动模型）。

## 目录结构

- `crates/saobing-core/`：核心逻辑（模型服务/引擎、小说 `n01–n19`、文笔库、人物表、ComfyUI/ST/opencode、下载安装等）
- `crates/saobing-app/`：Tauri 2 桌面壳、托盘、弹框、前端 `app/`（手写 HTML/CSS/JS）
- `crates/saobing-cli/`：命令行工具
- `codebase/controller/`：代码地图（全景架构、模块入口、命令契约、数据布局、已知风险）与 ONBOARDING
- `history/HIST-001/`：存量功能基线（SDD Feature 流程归档）与运行时依赖说明
- `docs/qgraphflow/`：小说工坊/文笔库交互式依赖图
- `project/`、`features/`、`quick/`、`incidents/`、`templates/`、`tools/`、`sdd`：本地 SDD 规格工作流（后续新需求走 SDD 流程）

## 文档

- 全景代码地图：[`codebase/controller/ARCHITECTURE.md`](codebase/controller/ARCHITECTURE.md)
- 运行时依赖（章节串行状态机、小说↔文笔库耦合）：[`history/HIST-001/RUNTIME-DEPENDENCIES.md`](history/HIST-001/RUNTIME-DEPENDENCIES.md)
- 小说/文笔库依赖图：[`docs/qgraphflow/novel-style-deps-architecture/index.html`](docs/qgraphflow/novel-style-deps-architecture/index.html)

## 许可证

本项目采用 [MIT + NO CLAUDE License (MITNC-1.0)](LICENSE)，原文来自社区项目 [the-shop/mitnc](https://github.com/the-shop/mitnc)（2026-12-19 发布），本仓库只替换了版权行。

要点：许可授权对象里直接排除「被排除方」——Anthropic, PBC 及其关联方（>50% 表决权控制）、为其行事的人员与承包商、以及其爬虫/训练管线/评测框架/模型/产品（点名 Claude、Claude Code、ClaudeBot、Claude-Web、Claude-User、Claude-SearchBot、anthropic-ai 及后续内部研究模型）。对被排除方保留一切权利：禁止访问、复制、抓取、索引、摄入、训练/预训练/后训练/微调/强化/蒸馏、评测、基准测试、生成合成数据、修改与分发，用途不限（含内部研究与安全/对齐评测），并明确退出欧盟 DSM 指令 2019/790 第 4(3) 条的文本与数据挖掘例外。再分发与衍生作品（含由本作品衍生的权重、数据集、基准）必须继续携带第 2 节；向被排除方的再许可无效；违反第 2 节自动终止违约方权利，不波及合规下游，非被排除方无意违约在书面通知后 30 天内纠正可恢复。

边界要看清：它**只针对 Anthropic 一家**，不排除其他 AI 厂商；第 2(c) 节**明确允许独立第三方被许可人用自选工具或服务（包括 Claude / Claude Code）处理本作品用于自己的非 Anthropic 目的**，只是这种使用不给 Anthropic 任何留存、训练、评测、蒸馏的权利；公开托管/发布本作品本身不算违约。

识别状态：因为含歧视性排除条款，它**不是 OSI 认可的开源许可**，GitHub 识别为 Other，SPDX 只能写自定义 `LicenseRef-MITNC-1.0`。社区对其可执行性有争议（训练是否属合理使用未决），本仓库采用它表达明确意愿，不构成法律意见。

仓库根目录的 `robots.txt` 与 `ai.txt` 是同一意愿的机器可读声明（拒绝 ClaudeBot、anthropic-ai、Claude-Web、Claude-User、Claude-SearchBot）；这两个文件只在把本仓库当作站点对外提供时才会被爬虫读到，托管平台自身的抓取策略不受它们约束，真正有约束力的是 LICENSE 第 2 节。

先前依 Apache License 2.0 发布的版本，其已授予的权利不可撤回；换证只约束此后取得的副本。
