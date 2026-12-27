Change: QCK-311
Version: v0.1
Spec-Hash: 918c0d035ede4a50c4a243a9656bf9a0cf642e30b6e3c52e6c0d1cf4854de727

# QCK-311 · Design

## 实现方案
单仓 controller（本仓库），branch main，基线 commit e66ba0b8。根因链（.qwen-progress/gui-panic-diag.md 诊断核定）：tauri.conf.json enableGTKAppId=true 下 tao-0.37.2 把每次 GTK activate 翻成一次 Init（event_loop.rs:237-239），tauri-2.12.5 run_return Ready 无 ran_setup 守卫重跑 setup（app.rs:1442-1444），conf 静态窗 label "main" 被重复注册 → panic 101「a webview with label "main" already exists」。方案 A2（零新依赖）：去静态窗＋setup 幂等闸＋动态建窗守卫。改动业务文件仅 crates/saobing-app/tauri.conf.json 与 crates/saobing-app/src/main.rs（含底部新增 #[cfg(test)] 守卫）；不引新 crate、不改 Cargo.toml、不动 capabilities/default.json、不改前端。

## REQ-001 实现与验证
tauri.conf.json `app.windows` 由含一个静态窗对象（title/1280×880/min 1100×700/resizable）改为 `[]`；其余字段（identifier/build/security CSP/withGlobalTauri/enableGTKAppId/bundle）一字不动。capabilities/default.json windows 列表保留 "main"（动态建窗沿用该 label，权限不变）。验证：源码守卫测试断言 conf 解析后 app.windows 为空；git diff 确认仅 windows 数组变化。

## REQ-002 实现与验证
main.rs：模块级 `static SETUP_RAN: AtomicBool = AtomicBool::new(false);`（std::sync::atomic，带注释说明幂等闸）。setup 闭包最顶部：
```rust
if SETUP_RAN.swap(true, std::sync::atomic::Ordering::SeqCst) {
    return Ok(());
}
```
第二次 activate 重跑 setup 整体 no-op（托盘/线程/建窗不重复）。幂等闸之后、原 `if let Some(w) = app.get_webview_window("main")` 逻辑之前：
```rust
if app.get_webview_window("main").is_none() {
    tauri::WebviewWindowBuilder::new(app, "main", tauri::WebviewUrl::App("index.html".into()))
        .title("Ai Controller BY ICE")
        .inner_size(1280.0, 880.0)
        .min_inner_size(1100.0, 700.0)
        .resizable(true)
        .build()?;
}
```
参数逐项对齐旧 conf 静态窗；label 必须 "main"（capabilities 与全代码 get_webview_window("main") 依赖）。其余 setup 逻辑（图标/HeaderBar/主题/show/400ms 补 show/四托盘/状态线程/autostart 兜底）一字不动，整体被幂等闸保护。验证：cargo build/test 通过；整机装载后单次启动窗口 IsViewable、托盘正常；二次 activate 无 panic。

## REQ-003 实现与验证
main.rs 底部新增 `#[cfg(test)] mod tests`，用 include_str! 读 tauri.conf.json 与 main.rs 自身源码断言：
1. conf serde_json 解析后 `app.windows` 为空数组；
2. main.rs 含 SETUP_RAN 幂等闸（`SETUP_RAN.swap(true` 与紧随的 `return Ok(())` 早返）；
3. 含建窗 exists 守卫（`get_webview_window("main").is_none()`）与 WebviewWindowBuilder "main"＋index.html；
4. 建窗参数逐项一致：title "Ai Controller BY ICE"、inner_size(1280.0, 880.0)、min_inner_size(1100.0, 700.0)、resizable(true)。
cargo test --offline -p saobing-app 全绿。

## REQ-004 实现与验证
git diff 仅 tauri.conf.json＋main.rs＋quick/QCK-311 账本；Cargo.toml/Cargo.lock/capabilities/前端零改动。cargo build --offline -p saobing-app、cargo test --offline -p saobing-app、cargo fmt --all 后 --check 全绿，落 /tmp/qck311-build.log、/tmp/qck311-test.log。

## 影响与回滚
仅影响 GUI 启动路径：静态窗→动态窗（同 label/同几何/同标题），行为面（窗口几何/标题/最小尺寸/resizable/主题切换/托盘菜单/关闭到托盘）与改前一致。回滚：git revert 本票两个业务文件即可。风险：动态建窗若参数遗漏会致窗口几何偏差——由守卫测试＋真机 IsViewable/尺寸核验兜底。

## 验证层次
本地：cargo build/test/fmt（V-001）。范围：git diff（V-002）。整机（空闲门装载协议）：双槽 busy=false→记 8083/8089 模型 PID 基线→build→systemctl --user restart saobing-controller→停旧 GUI（只杀 GUI 二进制 PID）→轮询退净→systemd-run --user --unit=qck311-gui --property=KillMode=process 起新 GUI→pong、模型 PID 不变＋双 health、主窗 IsViewable、lstart＞二进制 mtime、journal panic=0（V-003）。竞态复现：新 GUI 运行中前台再跑一次同二进制（timeout 15s），二次实例把 activate 转交主实例后自行退出，journal 无「already exists」/status=101，主窗仍 IsViewable，落 /tmp/qck311-race.log（V-004）。真机目视留用户，ACCEPTED 另转。
