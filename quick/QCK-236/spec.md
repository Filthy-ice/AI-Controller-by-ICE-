# QCK-236 · 弹窗放到屏幕中间

## 原始意图与来源
- 2026-12-20 用户报告：小说控制器所有原生弹窗（`dialog_open` 建的 `dialog-*` 窗口，含双击已写章节弹出的预览窗、写章问答/草稿/校验弹窗）打开后总落在屏幕角落，要求把它们放到屏幕中间。
- 代码基线：commit 16f3342，`crates/saobing-app/src/main.rs`。

## 目标与非目标
- 目标：`dialog_open` 建的弹窗定位到主窗口所在显示器的屏幕中心，兼容 X11 与 Wayland/XWayland；拿不到显示器信息时回退窗口自身 `center()`；保留既有 `always_on_top`、`present()`、`set_focus()` 置顶抢焦点行为与 `decorations(false)` + `parent(main)` 的 transient 父窗结构。
- 非目标：不改弹窗内容、按钮、问答流程与前端 `dialog.html`/`dialog.js`/`app.js`；不改主窗口定位；不改其他 `cmd` 命令；不 kill 8083/8089 模型进程；不做真机弹窗位置验证（构建重启后由用户下次自然弹窗目视确认）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `place_dialog_over_main` 以 `main.outer_position()` 为基准算「主窗口中心」，再按 `main.current_monitor()` 的边界 clamp，最后 `set_position`；任一查询失败才回退 `w.center()`。 | `crates/saobing-app/src/main.rs:37-62`，commit 16f3342，2026-12-20 |
| VERIFIED_CODE | `dialog_cmd` 的 `dialog_open` 用 `inner_size(width,height).decorations(false).always_on_top(true).visible(false)` 建窗，有主窗时 `.parent(main)`；build 成功后先 `place_dialog_over_main(app,&w)` 再 `w.show()`，随后 `set_icon`/gtk `present()`/`set_focus`。 | `crates/saobing-app/src/main.rs:109-159`，commit 16f3342，2026-12-20 |
| VERIFIED_CODE | 全仓只有这一处 `WebviewWindowBuilder` 与一处 `place_dialog_over_main` 调用，所有原生弹窗（含双击已写章节）都经 `dialog_open` 这一条定位路径。 | `grep -rn "WebviewWindowBuilder\|place_dialog_over_main" crates/`，2026-12-20 |
| VERIFIED_CODE | 运行环境：GUI 进程 `saobing-app`（pid 408239）环境变量为 `XDG_SESSION_TYPE=wayland`、`WAYLAND_DISPLAY=wayland-0`、`GDK_BACKEND=x11`、`DISPLAY` 已设置，即 gtk 侧走 XWayland。 | `/proc/408235/environ`、`/proc/408239/environ`，2026-12-20 |
| ASSUMPTION | Wayland/XWayland 下客户端常拿不到全局窗口坐标，`main.outer_position()` 倾向返回 (0,0) 或多显示器下错位，clamp 后把弹窗顶到显示器边界（用户看到的「屏幕角落」）。 | `crates/saobing-app/src/main.rs:43-60` 推断，2026-12-20 |
| ASSUMPTION | 未 realize 窗口（`visible(false)` 且 show 之前）的 `outer_size()` 可能返回 0 或旧值，需要按 `dialog_open` 的入参尺寸兜底。 | `crates/saobing-app/src/main.rs:116-148` 推断，2026-12-20 |

## 行为与验收
### REQ-001: 弹窗打开后落在主窗口所在显示器的屏幕中心
WHEN 软件通过 `dialog_open` 打开任一 `dialog-*` 弹窗 THEN 软件 SHALL 以「主窗口所在显示器」（取不到主窗显示器时退回弹窗自身显示器）的 position+size 与弹窗尺寸为基准，把弹窗左上角设为该显示器的居中位置并按显示器边界 clamp；SHALL NOT 再以主窗口自身坐标为定位基准；拿不到任何显示器信息时 SHALL 回退到窗口 `center()`；X11 下绝对定位生效，Wayland 下绝对定位若被合成器忽略则 SHALL 继续用 `center()` 与 transient 父窗关系兜底。既有的 `always_on_top`、图标、`present()`、`set_focus()` 置顶抢焦点行为与 `decorations(false)`、`parent(main)` 结构 SHALL 保持不变。

正常路径：双击已写章节或写章问答/草稿/校验弹窗弹出时，窗口出现在主窗口所在显示器的正中；弹窗尺寸入参在 360–1600 × 220–1200 范围内换算后小于显示器可用区域，故居中坐标落在边界内。
异常路径：`get_webview_window("main")` 拿不到、`current_monitor()` 报错或返回 `None` → 走 `w.center()`；`outer_size()` 返回 0 或失败 → 用 `dialog_open` 的 `width/height`（逻辑像素）乘显示器 `scale_factor()` 换算成物理像素兜底；`parent(main)` 建窗失败仍按既有逻辑退回无父窗建窗。
边界：clamp 下界为显示器原点、上界为「显示器尺寸 − 弹窗尺寸」（小于 0 时退化为原点）；`fallback` 尺寸换算最小取 1px，避免除零与负坐标；`scale_factor()` 下限按 1.0 处理。
幂等：定位函数是纯几何写入，同一窗口连续调用两次（show 前兜底一次、show 后精确一次）结果稳定，不产生累积位移。
并发：弹窗状态仍由 `DIALOG` 单锁管理，本改动不新增共享状态、不新增线程。
回归：`place_dialog_over_main` 更名为 `place_dialog_on_screen` 后调用点同步（全仓仅此一处）；`cargo test --offline --workspace` 既有用例数与结果不得回归；`cargo build --offline --workspace` 通过。本改动不引入新测试用例（纯窗口几何定位，离线无头环境不可测），不做真机弹窗位置验证。

## 未决问题
- 无。真机弹窗位置由用户下次自然弹窗目视确认（本次不做屏幕弹窗测试）。

## 允许动作与停止条件
- 本地修改、格式化、离线测试、构建、空闲重启控制器与界面、提交推送。
- 重启仅在 `novel_job_status` 报 busy:false 时执行，绝不 kill 8083/8089 模型进程；busy:true 时跳过并回报，交回主会话等待空闲。
- 若离线测试出现既有 204 条用例回归，停止提交并回报，不放宽断言。

## 时间估算
- 开发约 15 分钟；离线测试与构建约 5–8 分钟（增量编译）；空闲重启与 SDD 记录约 10 分钟。
