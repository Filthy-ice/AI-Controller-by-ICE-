Change: QCK-236
Version: v0.1
Spec-Hash: ccffd10db13c28193ac97c5b2652594770669bee1b50b8511c358438a886cdfd

# QCK-236 · Design

Change: QCK-236 · Version: v0.1 · Spec-Hash: ccffd10db13c28193ac97c5b2652594770669bee1b50b8511c358438a886cdfd

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，分支 main，提交基线 16f3342）。
- `crates/saobing-app/src/main.rs`：把 `place_dialog_over_main(app, w)` 重写并更名为 `place_dialog_on_screen(app, w, fallback:(f64,f64))`：
  1. `app.get_webview_window("main")` 仅用于取 `current_monitor()`；拿不到主窗或主窗显示器时退回 `w.current_monitor()`；都拿不到则 `w.center()` 返回。
  2. 不再使用 `main.outer_position()`/`main.outer_size()`（Wayland/XWayland 下全局坐标不可靠，错位后 clamp 到显示器边界就是用户看到的角落）。
  3. 弹窗尺寸优先 `w.outer_size()`；为 0 或查询失败时用 `dialog_open` 的 `width/height` 逻辑像素 × `monitor.scale_factor()`（下限 1.0）换算成 `PhysicalSize` 兜底（`decorations(false)` 下 outer≈inner）。
  4. 中心坐标 `x = mp.x + (ms.width - dw)/2`、`y = mp.y + (ms.height - dh)/2`，用 i64 中间量避免溢出，再按显示器原点与「显示器尺寸 − 弹窗尺寸」clamp（上界小于下界时退化为原点）；`set_position(PhysicalPosition)`。
  5. `set_position` 之后再调一次 `w.center()`：X11 下两者等价（center 也是相对当前显示器），Wayland 下绝对定位被合成器忽略时由 center + transient 父窗兜底。函数为纯几何写入，重复调用幂等。
- `dialog_cmd` 的 `dialog_open` 分支：建窗成功后 `place_dialog_on_screen(app,&w,(width,height))` → `w.show()` → 再 `place_dialog_on_screen(...)` 一次（show 前用兜底尺寸避免闪现角落，show 后窗口已 realize、`outer_size()` 更准，二次定位修正），随后保持既有 `set_icon` / gtk `present()` / `set_focus()` 顺序。建窗参数（`inner_size`、`min_inner_size`、`resizable`、`decorations(false)`、`always_on_top(true)`、`visible(false)`、`parent(main)`）与无父窗回退分支全部不动。
- 其他定位路径核查：全仓 `grep WebviewWindowBuilder` 仅此一处，`dialog_close`/双击已写章节均复用同一 `dialog_open`，无需额外改动。

## REQ-001 实现与验证
- 调用链：前端 `cmd("dialog_open", {width,height,...})` → `dialog_cmd` → `WebviewWindowBuilder` → `place_dialog_on_screen`（显示器居中）→ `show` → `place_dialog_on_screen` → `set_icon`/`present`/`set_focus`。
- 状态流：只改窗口几何，不落盘、不写书数据、不新增共享状态；两次调用幂等，不产生累积位移。
- 异常传播：所有窗口/显示器查询失败都走 `w.center()` 或 `unwrap_or_else` 兜底，不 panic、不影响建窗与问答结果回传。
- 复用点：沿用 tao/gtk 的 `current_monitor()` 与 `center()` 语义，不引入新依赖。
- 验证：`cargo fmt --all`、`cargo test --offline --workspace`（V-001，required；实测 204 passed / 0 failed，无回归）、`cargo build --offline --workspace`（通过）。真机窗口位置无头环境不可测，交由用户下次自然弹窗目视确认；本次不做屏幕弹窗验证。

## 影响与回滚
- 涉及文件：`crates/saobing-app/src/main.rs`（定位函数 + 调用点，约 35 增 22 删）。
- 兼容性：`place_dialog_*` 为 main.rs 私有函数，无跨仓/对外契约影响；前端 `dialog.html`/`dialog.js`/`app.js` 不动；命令协议 `dialog_open` 入参出参不变。
- 回滚：`git revert` 本次提交即可；无数据迁移、无状态残留；重启控制器与界面服务后回退生效。

## 验证层次
- 本地：格式化 + 离线全量单测 + 构建（V-001，required）。
- 业务验收：真实弹窗位置由作者在实际桌面（XWayland 会话）下次自然弹窗时目视确认，本次不代做屏幕验证。
- 外部授权：空闲重启 `saobing-controller.service`/`saobing-gui.service` 与提交推送，按本快线允许动作执行；不 kill 8083/8089 模型进程。
