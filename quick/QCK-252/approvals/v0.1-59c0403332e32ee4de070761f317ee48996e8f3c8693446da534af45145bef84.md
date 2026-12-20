# QCK-252 · 人物表状态行与两颗工具按钮并排加竖分隔线

## 原始意图与来源
- 用户 2026-12-20 本会话要求：人物表页顶部那行状态文字（《测试书甲》 N 人 / M 条关系 · 扫到 X 字 · 原书：路径 一类的摘要行）目前单独占一排，下面又单独一排两颗工具按钮（按蓝图核对年龄 / 重新提取人物表），浪费一行；原话「排版有问题，直接和上面文字放在一排用一个|隔开就行」。
- 现状（HEAD `22ba532` 实测）：`crates/saobing-app/app/index.html:318` 是 `<div id="cast-state" class="hint mono">`，`:319-322` 是紧跟着的 `<div class="btn-row" id="cast-table-tools">` 两行块，两者上下堆叠。
- 已有可复用竖分隔线样式：`crates/saobing-app/app/style.css:769-770` 的 `.tb-sep`（1px 宽、`var(--line)` 底色、含亮色主题覆盖），本单直接复用，不新造分隔线样式。
- 基线＝HEAD `22ba532`（QCK-250 已 ACCEPTED 并推送，开工前工作树干净），仓库 controller：`/home/zhanghaobing/骚冰控制器-rs`，main。
- 本规格、设计、任务与证据全部使用「测试书甲」「人物甲」「X岁」一类占位，不含任何真实书名、人物名、年龄、书稿内容；证据只含结构断言、测试数字与构建输出，不含表格内容。

## 目标与非目标
- 目标一：状态文字容器 `#cast-state` 与工具按钮容器 `#cast-table-tools` 同一行显示，中间用一条 `.tb-sep` 竖线分隔；窄窗口时状态文字自然换行，两颗按钮保持同排且垂直居中。
- 目标二：按钮绝对不放进 `#cast-state` 内部——`app.js:3367` 与 `app.js:4070` 用 `$('cast-state').textContent = …` 刷新状态文字，放进去会被每次刷新清掉。
- 目标三：`id="cast-table-tools"`、class `btn-row` 与两颗按钮的 class（`btn-ghost small`）、`data-castrow` 属性（recheck、reextract）、顺序、文案一字不改，仍然作为该容器的直接子元素——`app.js:838/861/886-889` 的按钮拖动排序按「`id-<容器id>` 分组 + 容器直接子元素」匹配已保存的用户顺序，结构挪走会失效。
- 目标四：不改任何 `.js`/`.rs` 文件——图标化走全局选择器（`app.js:264-285 applyIconButtons`），点击绑定走全局 `[data-castrow]`（`app.js:5121`），按钮仍在初始 HTML 里即不受影响。
- 非目标：不改其它页面的按钮排/状态行；不改按钮顺序、图标、提示文案；不给状态文字加 `white-space: nowrap` 或省略号截断（原书路径必须完整可见）；不碰 QCK-251（关窗后点 dock 图标退出的 bug，未获用户确认）；不新增持久化字段、不新增 RPC、不动后端。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | `index.html:318-322`：`#cast-state`（hint mono 空 div）与 `.btn-row#cast-table-tools`（含两颗按钮）为上下并列的两个 div，同属 `data-pane="nv" data-val="cast"` 面板。 | HEAD 22ba532，2026-12-20 |
| VERIFIED_CODE | `style.css:615` 现为 `#cast-state { margin: 2px 0 6px; }` 独立行距；`style.css:754` 与 `:976` 有 `.btn-row{margin-top:12px/6px}` 两条泛规则。 | 同上 |
| VERIFIED_CODE | `style.css:769-770`：`.tb-sep { width: 1px; height: 20px; background: var(--line); margin: 0 2px; flex: none; }` ＋亮色主题覆盖，已存在可直接复用。 | 同上 |
| VERIFIED_CODE | `app.js:3367` 与 `app.js:4070` 对 `#cast-state` 整体赋 `textContent`；`app.js:838/861/886-889` 拖动排序分组 key 对带 id 容器取 `id-<容器id>` 且只认直接子元素；`app.js:5121` 全局 `[data-castrow]` 绑点击。 | 同上 |
| ASSUMPTION | 状态行与按钮同排后，`.cast-state-row > #cast-table-tools`（id 选择器）特异性高于 `.btn-row`（class 选择器），`margin-top: 0` 生效，不需 `!important`。 | 2026-12-20，静态判断，由 V-001 断言规则存在性、视觉由用户复核 |

## 行为与验收
### REQ-001: 状态文字与两颗工具按钮同排并以竖线分隔
WHEN 用户打开人物表页 THEN 界面 SHALL 用一个 `.cast-state-row` flex 容器把 `#cast-state`、`.tb-sep` 竖线、`#cast-table-tools` 三者在同一行排列（`align-items: center`），并且 SHALL NOT 新增任何专用分隔线样式（复用既有 `.tb-sep`）。WHEN 窗口变窄 THEN 状态文字 SHALL 允许自然换行（不加 nowrap/省略号），两颗按钮 SHALL 保持同排不缩放（`flex: none`）。验收＝V-001 结构断言 A1/A4 与 V-005 静态断言 A5 全部通过。

### REQ-002: 按钮不得进入状态文字容器且保持可排序结构
WHEN 前端刷新状态文字（`textContent` 赋值） THEN 两颗按钮 SHALL NOT 被清掉——按钮 SHALL 位于 `#cast-state` 之外；`#cast-table-tools` 仍是直接装着这两颗按钮的容器（保留 id 与 `btn-row` class），用户已保存的按钮拖动顺序 SHALL 继续生效。验收＝V-001 断言 A2（`#cast-state` 内部无 `<button`）与 A3（容器直接子按钮恰 2 颗）。

### REQ-003: 按钮属性顺序文案零改动且不改任何脚本代码
两颗按钮 SHALL 保持 class `btn-ghost small`、`data-castrow` 值（recheck 在前、reextract 在后）与文案不变；本单 SHALL NOT 修改任何 `.js` 或 `.rs` 文件；图标化与点击绑定继续走既有全局选择器。回归 `cargo test --workspace` 的 passed 数 SHALL 与基线 304 一致，`cargo fmt --all -- --check` SHALL 无 diff，`cargo build -p saobing-app` SHALL Finished。验收＝V-001 断言 A3 ＋ V-002/V-003/V-004。

### REQ-004: 样式改动仅限人物表状态行且不改其它排布
style.css 的改动 SHALL 只替换原 `#cast-state` 行距规则为 `.cast-state-row` 一组四条规则（含 `.cast-state-row > #cast-table-tools { margin-top: 0; flex: none; }` 压过 `.btn-row` 的 `margin-top` 泛规则），SHALL NOT 影响其它页面的 `.btn-row`/`.tb-sep` 表现；全仓改动 SHALL 仅限 `index.html` 与 `style.css` 两个前端文件（本 SDD 记录除外）。验收＝V-005 静态断言 A5/A6。

## 未决问题
- 无阻塞问题。视觉观感（间距 8px、竖线高 16px）由用户开界面复核；若不满意可后续微调，属同一行的样式参数，不改行为。

## 允许动作与停止条件
- 允许：编辑上述两个前端文件；跑 fmt/test/build；结构断言脚本；空闲重启控制器与界面加载新前端；提交并推送本仓。
- 停止：若发现按钮排序持久化依赖与事实表不符（容器 id 或直接子元素约束变化），停止并交回用户；若重启前发现工坊有在跑任务（job busy），不重启并汇报。

## 时间估算
- 实施 10 分钟；回归构建 5 分钟；SDD 记录与提交推送 15 分钟；合计约 0.5 小时。
