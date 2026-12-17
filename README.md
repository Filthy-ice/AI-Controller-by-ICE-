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

本项目采用 [Apache License 2.0](LICENSE) 协议。
