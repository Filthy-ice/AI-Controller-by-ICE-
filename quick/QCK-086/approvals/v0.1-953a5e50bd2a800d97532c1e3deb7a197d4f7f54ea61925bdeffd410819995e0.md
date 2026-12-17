# QCK-086 · 日志与模块页面固定在同一面板内不遮挡

## 原始意图与来源
- 2026-12-17 用户：日志页打开软件日志正常但整体向上偏了一点，把按钮覆盖了；文笔库正常；ComfyUI/opencode/SillyTavern（其他几个模块）点一下后差点把上面的按钮遮盖住、关还关不掉，质疑是否在同一个框里。

## 目标与非目标
- 目标：去掉 `.topbar` 的 sticky 定位（整页本来不滚动，避免 WebKit 下顶栏/内容错位）；将 opencode/SillyTavern/日志页的单一面板固定为 `flex:1 1 0; min-height:0; max-height:100%` 的同一框内布局，面板直接子项标题/按钮/状态卡不压缩；日志框改为 `flex:1 1 0; min-height:0; overflow:auto` 内部滚动；ComfyUI 两页同样收紧面板与表格滚动；保持文笔库正常布局不变。
- 非目标：不改各模块功能与按钮逻辑；不改文笔库布局；不调用模型。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `style.css`：`.topbar` 改为 `position: relative`；opencode/SillyTavern/logs 面板与直接子项、`.logbox` 收紧为单面板 flex 内部滚动；ComfyUI `.tabpane`/panel/table-wrap 同样收紧；服务页/文笔库等原有布局不变。 | style.css，2026-12-17 |
| VERIFIED_CODE | 无头 1280×880 与 1280×600 验证：日志页/opencode/SillyTavern 的按钮底部低于日志框顶部、无重叠、日志框可内部滚动（`scrollHeight > clientHeight`）；面板与页面边界一致；`node --check` 与 `cargo test --offline --workspace` 通过；服务/界面重启，模型 PID 1036589 未重启。 | 离屏页面验证、cargo test，2026-12-17 |

## 行为与验收
### REQ-001: 页面整体不偏移不压顶栏
WHEN 切换日志页或其他模块页 THEN 顶栏 SHALL 保持在正常布局流中而不与页面内容错位；页面内容 SHALL 不向上覆盖顶栏按钮。
### REQ-002: 单面板内固定布局
WHEN 打开 opencode/SillyTavern/日志页 THEN 标题、状态卡、按钮行与日志框 SHALL 位于同一面板内且不互相遮挡；日志框 SHALL 在面板剩余高度内滚动；ComfyUI 模型表格同样内部滚动。
### REQ-003: 回归
WHEN 验证 THEN `node --check`、`cargo test --offline --workspace`、离屏 880/600 高度布局测量 SHALL 通过；文笔库与顶层布局 SHALL 保持正常。

## 未决问题
- 无。

## 允许动作与停止条件
- 本地修改、验证、构建重启并推送；不调用模型。
## 时间估算
- 约 20 分钟。
