# controller ONBOARDING — 接入记录

## 授权与范围

- SDD 工作区：`/home/zhanghaobing/骚冰控制器-rs`（SDD 与业务代码同仓库根；`project/config.json` name=`Ai Controller BY ICE SDD`）
- 代码仓库登记：`codebase/repositories.json` → `controller`（branch `master`，role：Ai Controller BY ICE：Rust/Tauri 桌面控制器）；本机绝对路径：`.sdd/repos.local.json`（不入库）
- 约束（来自 `project/CONSTITUTION.md` 与迁移总纲）：
  - 旧 Python 实现（含备份与 `关机看门.py`）已于 2026-12-16 全部移除；不要重新引入或依赖旧 Python 文件
  - 不动别的程序起的模型/ComfyUI/ST/opencode；只停本软件 state 里记录且核对 PID 的进程
  - 不弹 sudo 密码框、不用 `pkill -f`；只 kill 数字 PID；不物理删用户数据（挪回收站/留底）
  - 显存/ctx/端口硬闸门不放开；修改需遵循当前用户授权；GUI 重启/关机按用户明确指令执行

## 接入时原始状态（2026-12-16）

- 分支：`master`；最近已提交：`6828c01`（按 OCR 审查修复一批迁移缺陷）
- 工作区未提交改动：
  - SDD 模板与配置：`AGENTS.md`、`README.md`（模板版）、`project/`、`codebase/`、`docs/`（含既有 `docs/qgraphflow`）、`features/`、`incidents/`、`quick/`、`sdd`、`skills/`、`templates/`、`tests/`、`tools/`、`.sdd/`
  - 原项目 README 保留在 `规格/README-项目原说明.md`
  - 代码：`crates/saobing-app/src/main.rs` / `lib.rs` 含常驻服务 `--service` + Unix socket IPC 改动，已编译通过并做过实机启停/自启验证（界面 pid 与 8083 自启模型加载成功）
- 全局技能：五个 `sdd-*` 技能已安装到 `~/.qoder-cn/skills`（模板 `tools/install_skills.py` 安装）

## 本机环境限制

- 系统：Ubuntu（GNOME Wayland + XWayland）；本软件通过 `GDK_BACKEND=x11` 运行，标题栏 GTK HeaderBar，弹框无边框自绘
- 构建：`cargo --offline`（依赖走本机 USTC sparse 镜像，`Cargo.lock` 固定）；CSP `script-src 'self'`，弹框脚本走内置 key，不能引入 `new Function`
- 外部服务：文本模型默认 `:8083`（Basalt Qwen4 自启，ctx 200000，ram-reserve 0），编码器 `:8089`（bge-m3）；ComfyUI venv、opencode、SillyTavern 在用户目录，仅读写其配置/进程
- 运行方式：界面 `target/debug/saobing-app`（systemd-run --user 或桌面入口）；后台 `saobing-app --service`（socket `$XDG_RUNTIME_DIR/saobing-controller.sock`）；模型生命周期由 `prefs.autostart_models` 控制
- 测试：`cargo test --offline --workspace`（core 101 + app 1）；改前端后必须重新 `cargo build` 让资源嵌入二进制

## 首次接管检查清单

1. 读 `codebase/controller/ARCHITECTURE.md` 全景图与第 8 节已知风险
2. 读 `project/STATE.md` / 当前 Feature（`features/`、`quick/`、`incidents/`）
3. 确认 `git status` 未提交改动（尤其常驻服务 IPC）是否属于当前任务，不覆盖用户现场
4. 改动后：`cargo build --offline`、`cargo test --offline --workspace`、需要时重启界面并核对 8083 自启模型
