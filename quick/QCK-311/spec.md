# QCK-311 GUI 重启竞态 panic 代码级修复

## 背景
历史 4 次 GUI 启动即 panic 101「a webview with label "main" already exists」（journal 在案）。根因（.qwen-progress/gui-panic-diag.md 诊断核定）：tauri.conf.json enableGTKAppId=true 下 tao-0.37.2 把每次 GTK activate 翻成一次 Init（event_loop.rs:237-239），tauri-2.12.5 run_return Ready 无 ran_setup 守卫重跑 setup（app.rs:1442-1444），conf 静态窗 label "main" 被重复注册→panic。同秒重启/二次启动即触发。用户 2026-12-27「接着做优化吧」批准优化批次，本票取代码级方案 A2（零新依赖）。

## 需求
### REQ-001: 去掉静态 main 窗
tauri.conf.json `app.windows` 改为 `[]`；其余字段（identifier/build/security/CSP/withGlobalTauri/enableGTKAppId/bundle）一字不动。capabilities/default.json 不动（windows 列表保留 "main"，动态建窗沿用该 label）。
### REQ-002: setup 幂等闸＋动态建窗守卫
main.rs setup 闭包最顶部：`static SETUP_RAN: AtomicBool`，`if SETUP_RAN.swap(true, SeqCst) { return Ok(()); }`——第二次 activate 重跑 setup 整体 no-op（托盘/线程/建窗不重复）。幂等闸之后、原 get_webview_window("main") 逻辑之前：仅当 main 窗不存在时用 WebviewWindowBuilder 动态创建，参数逐项对齐旧 conf：label "main"、WebviewUrl::App("index.html")、title "Ai Controller BY ICE"、inner_size 1280×880、min_inner_size 1100×700、resizable(true)。其余 setup 逻辑（图标/HeaderBar/主题/show/400ms 补 show/四托盘/状态线程/autostart 兜底）一字不动。
### REQ-003: 源码守卫测试
Rust 测试断言：conf 解析后 app.windows 为空；main.rs 源码含 SETUP_RAN 幂等闸与建窗 exists 守卫；建窗参数（title/尺寸/最小尺寸/resizable/label/url）与旧 conf 逐项一致。防守卫被后续编辑拆除。
### REQ-004: 改动范围
仅 tauri.conf.json＋main.rs＋守卫测试；不引新 crate、不改 Cargo.toml 依赖、不动 capabilities、不改前端。

## 验收
V-001 cargo build --offline -p saobing-app 通过；cargo test --offline -p saobing-app 全绿（含新守卫）；cargo fmt --all 后 --check 零漂移；全量落 /tmp/qck311-build.log、/tmp/qck311-test.log。
V-002 git diff 仅 conf＋main.rs＋守卫测试＋账本文件。
V-003（整机，空闲门装载）双槽 busy=false→记模型 PID 基线→build→systemctl --user restart saobing-controller→停旧 GUI（gnome-session 承载的进程，只杀 GUI 二进制 PID）→轮询退净→systemd-run --user --unit=qck311-gui --property=KillMode=process 起新 GUI→验证 pong、模型 PID 不变＋双 health、主窗 IsViewable、lstart＞二进制 mtime。
V-004（竞态复现）新 GUI 运行中直接再执行一次同二进制（二次 activate）：进程正常退出、journal 无 status=101/「already exists」、主窗仍 IsViewable、托盘正常。落 /tmp/qck311-race.log。

## 风险
risk_assessment: 全部 false（单仓、启动路径幂等化、可逆、无业务语义变化；窗口几何/标题/托盘/关闭到托盘行为不变）。
