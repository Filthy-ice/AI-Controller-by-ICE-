# QCK-237 · 弹窗初始位置改为主窗口中心

## 原始意图与来源
- 2026-12-20 用户纠正 QCK-236：弹窗要的不是「屏幕中间」，而是「软件主窗口的中心点」；所有 dialog-* 弹窗（含双击已写章节、写章问答/草稿/校验）初始位置必须落在主窗口几何中心，仍可拖动。
- 代码基线：commit 0761c08，`crates/saobing-app/src/main.rs`。

## 目标与非目标
- 目标：`dialog_open` 建的弹窗初始定位到主窗口几何中心（以 `main.outer_position()`+`main.outer_size()` 为基准）；主窗位置/尺寸不可得时回退主窗所在显示器中心，再退弹窗自身显示器中心，最后 `center()`；保留可拖动（`resizable(true)`）、`always_on_top`、图标、`present()`、`set_focus()` 与 `decorations(false)`+`parent(main)` transient 父窗结构。
- 非目标：不改弹窗内容、按钮、问答流程与前端 `dialog.html`/`dialog.js`/`app.js`；不改主窗口定位；不 kill 8083/8089 模型进程；`set_position` 成功后不再用屏幕 `center()` 覆盖主窗中心；不做真机弹窗位置验证（构建重启后由用户下次自然弹窗目视确认）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | QCK-236 后的 `place_dialog_on_screen(app,w,fallback)` 按主窗所在显示器算屏幕中心，`set_position` 后又调 `w.center()` 兜底，即当前落点是屏幕中心而非主窗中心。 | `crates/saobing-app/src/main.rs:37-72`，commit 0761c08，2026-12-20 |
| VERIFIED_CODE | `dialog_open` 分支 build 成功后 show 前/后各调一次定位函数（`fallback=(width,height)`），再 `set_icon`/gtk `present()`/`set_focus`；建窗参数含 `resizable(true).decorations(false).always_on_top(true).visible(false).parent(main)`。 | `crates/saobing-app/src/main.rs:155-171`，commit 0761c08，2026-12-20 |
| VERIFIED_CODE | 全仓仅此一处定位函数与两处调用，所有原生弹窗都经 `dialog_open` 这一条定位路径。 | `grep -rn "place_dialog" crates/`，2026-12-20 |
| VERIFIED_ENV | 会话环境 GUI 进程 `GDK_BACKEND=x11`（XWayland），绝对定位可用；上一版落角落的根因与 `main.outer_position()` 取值/clamp 有关，但用户现明确要求以主窗口中心为基准。 | QCK-236 环境核查，2026-12-20 |
| ASSUMPTION | XWayland 下 `main.outer_position()`/`outer_size()` 多数可得且非 0；不可得时按显示器中心回退仍能落在主窗所在屏的合理位置。 | 推断，2026-12-20 |

## 行为与验收
### REQ-001: 弹窗初始位置落在主窗口几何中心
WHEN 软件通过 `dialog_open` 打开任一 `dialog-*` 弹窗 THEN 软件 SHALL 把初始位置放到主窗口几何中心：`x = mpos.x + (msize.width − dsize.width)/2`、`y = mpos.y + (msize.height − dsize.height)/2`，其中 mpos/msize 来自 `main.outer_position()`/`main.outer_size()`（两者皆 Ok 且 msize 宽高 > 0），dsize 优先 `w.outer_size()`（>0）否则 fallback 逻辑尺寸 × scale 换算；SHALL 仅用主窗所在显示器的 position+size 做防出屏 clamp（下界=显示器原点，上界=显示器尺寸−弹窗尺寸，上界<下界时退化为原点），clamp 不改变「主窗中心」基准；`set_position` 成功后 SHALL NOT 再调 `center()` 覆盖；主窗几何不可得时 SHALL 回退主窗所在显示器中心（拿不到退弹窗自身显示器中心，再拿不到退 `w.center()`）；`get_webview_window("main")` 拿不到时 SHALL 回退 `w.center()`。弹窗 SHALL 保持可拖动（`resizable(true)`）与既有置顶/焦点/transient 行为不变。

正常路径：双击已写章节或写章问答/草稿/校验弹窗弹出时，窗口中心与主窗口中心重合（弹窗小于主窗时完全落在主窗内）。
异常路径：main 窗口拿不到 → `w.center()`；`outer_position()`/`outer_size()` 任一失败或为 0 → 按显示器中心回退；未 realize 时 `outer_size()` 为 0 → 用 `dialog_open` 的 width/height × `scale_factor()`（下限 1.0，依次取 main 显示器、弹窗显示器、1.0）兜底；`parent(main)` 建窗失败仍按既有逻辑退回无父窗建窗。
边界：fallback 换算最小取 1px，避免 0 尺寸与负坐标；clamp 上下界倒挂时退化为原点。
幂等：定位函数是纯几何写入，show 前（兜底尺寸）与 show 后（realize 精修）连续调用结果稳定，不产生累积位移。
并发：弹窗状态仍由 `DIALOG` 单锁管理，本改动不新增共享状态、不新增线程。
回归：`place_dialog_on_screen` 更名为 `place_dialog_over_main` 后调用点同步（全仓仅此两处调用）；`cargo test --offline --workspace` 既有 204 条用例不得回归；`cargo build --offline --workspace` 通过。本改动不引入新测试用例（纯窗口几何定位，离线无头环境不可测），不做真机弹窗位置验证。

## 未决问题
- 无。真机弹窗位置由用户下次自然弹窗目视确认（本次不做屏幕弹窗测试）。

## 允许动作与停止条件
- 本地修改、格式化、离线测试、构建、空闲重启控制器与界面、提交推送。
- 重启仅在 `novel_job_status` 报 busy:false 时执行，绝不 kill 8083/8089 模型进程；busy:true 时跳过并回报，交回主会话等待空闲。
- 若离线测试出现既有 204 条用例回归，停止提交并回报，不放宽断言。

## 时间估算
- 开发约 10 分钟；离线测试与构建约 5–8 分钟（增量编译）；空闲重启与 SDD 记录约 10 分钟。
