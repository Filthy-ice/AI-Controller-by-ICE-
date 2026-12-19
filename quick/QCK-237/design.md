Change: QCK-237
Version: v0.1
Spec-Hash: d1617d19218bac6878cd56c6a306de1d1af7a87469bf350edf26acd19ed692af

# QCK-237 · Design

Change: QCK-237 · Version: v0.1 · Spec-Hash: d1617d19218bac6878cd56c6a306de1d1af7a87469bf350edf26acd19ed692af

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，分支 main，提交基线 0761c08）。
- `crates/saobing-app/src/main.rs`：把 `place_dialog_on_screen(app, w, fallback)` 重写并更名为 `place_dialog_over_main(app, w, fallback)`，语义恢复为「主窗口几何中心」：
  1. `app.get_webview_window("main")` 拿不到 → `w.center()` 返回。
  2. 弹窗物理尺寸 dsize：优先 `w.outer_size()`（宽高 > 0）；否则 fallback 逻辑尺寸 × scale 换算成 `PhysicalSize`，scale 依次取 `main.current_monitor().scale_factor()`、`w.current_monitor()`、1.0（下限 1.0）。
  3. `main.outer_position()` 与 `main.outer_size()` 都 Ok 且 msize 宽高 > 0 时：`x = mpos.x + (msize.width as i32 − dsize.width as i32)/2`、`y = mpos.y + (msize.height as i32 − dsize.height as i32)/2`；若 `main.current_monitor()` 可得，用该显示器 position+size 做防出屏 clamp（min=mp，max=mp+ms−dsize，max<min 时退化为 min）；`set_position(PhysicalPosition::new(x,y))` 后**直接 return，不再调 `w.center()`**（那会覆盖成屏幕中心，正是用户不要的）。
  4. 主窗几何不可得 → 回退显示器中心：`main.current_monitor()`，拿不到用 `w.current_monitor()`，按显示器 position+size 与 dsize 算中心 `set_position`；都拿不到 → `w.center()`。所有成功分支都不追加 `center()` 覆盖。
  5. doc 注释更新为「基准=主窗口中心，回退=显示器中心/center」。
- `dialog_cmd` 的 `dialog_open` 分支：仅同步两处调用名为 `place_dialog_over_main(app,&w,(width,height))`，保持 show 前按 fallback 定位一次（避免闪现角落）、show 后 realize 再精确定位一次的幂等顺序；`set_icon`/gtk `present()`/`set_focus()` 与建窗参数（`inner_size`、`min_inner_size`、`resizable(true)`、`decorations(false)`、`always_on_top(true)`、`visible(false)`、`parent(main)`）全部不动。
- 其他定位路径核查：全仓 `grep place_dialog` 仅此一处定义两处调用，`dialog_close`/双击已写章节均复用同一 `dialog_open`，无需额外改动。

## REQ-001 实现与验证
- 调用链：前端 `cmd("dialog_open", {width,height,...})` → `dialog_cmd` → `WebviewWindowBuilder` → `place_dialog_over_main`（主窗中心）→ `show` → `place_dialog_over_main` → `set_icon`/`present`/`set_focus`。
- 状态流：只改窗口几何，不落盘、不写书数据、不新增共享状态；两次调用幂等，不产生累积位移。
- 异常传播：所有窗口/显示器查询失败都走显示器中心或 `w.center()` 兜底，不 panic、不影响建窗与问答结果回传。
- 复用点：沿用 tao/gtk 的 `outer_position()`/`outer_size()`/`current_monitor()` 与 `center()` 语义，不引入新依赖；环境 GDK_BACKEND=x11（XWayland），绝对定位可用。
- 验证：`cargo fmt --all`、`cargo test --offline --workspace`（V-001，required；实测 204 passed / 0 failed，无回归）、`cargo build --offline --workspace`（通过）。真机窗口位置无头环境不可测，交由用户下次自然弹窗目视确认；本次不做屏幕弹窗验证。

## 影响与回滚
- 涉及文件：`crates/saobing-app/src/main.rs`（定位函数 + 两处调用点，约 45 增 25 删）。
- 兼容性：`place_dialog_*` 为 main.rs 私有函数，无跨仓/对外契约影响；前端 `dialog.html`/`dialog.js`/`app.js` 不动；命令协议 `dialog_open` 入参出参不变。
- 回滚：`git revert` 本次提交即可；无数据迁移、无状态残留；重启控制器与界面服务后回退生效。

## 验证层次
- 本地：格式化 + 离线全量单测 + 构建（V-001，required）。
- 业务验收：真实弹窗位置由作者在实际桌面（XWayland 会话）下次自然弹窗时目视确认，本次不代做屏幕验证。
- 外部授权：空闲重启 `saobing-controller.service`/`saobing-gui.service` 与提交推送，按本快线允许动作执行；不 kill 8083/8089 模型进程。
