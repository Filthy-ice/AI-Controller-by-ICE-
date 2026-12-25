# QCK-302 · 换书后势力/物品表串书守卫

## 原始意图与来源
用户 2026-12-26 会话报告：打开 A 书看了势力/物品后切到 B 书，再点「势力」「物品」子标签，画面上仍是 A 书（或 B 书内存残留错位）的表。主会话确诊根因并给出修法，用户同日原话授权："开始吧，我睡觉去了。和昨天一样完成后跑回归，最后全部完成后，执行一次性关机。你设计好再派活。"

## 目标与非目标
目标：切书后势力/物品子标签绝不显示另一本书的内存数据。
非目标：不改 cast↔fac 互切的保留改动逻辑、不改保存链、不改 loadCastFile 数据装载本身。

## 事实与假设
| 标签 | 结论 | 来源 |
|---|---|---|
| FACT | app.js:888-889 切 fac/items 子标签时只要 castFile 非空就用内存直接 renderFactionEditors()/renderItemsEditors()，不核对内存属于哪本书 | 当前源码 |
| FACT | app.js:2479-2483 openBookDetail 的 loadNovelDetail().then 只在 [data-pane="nv"][data-val="cast"] 面板可见时才 pendingCastBook=name; loadNovelCastTab()；fac/items 面板可见时不重载 | 当前源码 |
| FACT | loadNovelCastTab（app.js:3497）解析 bk 后分三支：同书保留改动（:3510）、异书 await loadCastFile(cf)、无表清空分支（:3515 else） | 当前源码 |
| FACT | activeBook() 定义在 app.js:2456-2458 | 当前源码 |
| ASSUMPTION | castFile 全局唯一（:547 声明），内存表归属可由新增 castBook 变量显式标记 | 设计推断，回归覆盖 |

## 行为与验收
### REQ-001: 内存归属标记 castBook
新增全局 `let castBook = '';`（人物表内存所属书）。WHEN loadNovelCastTab 解析出 bk THEN 有表分支（含同书保留改动分支与 loadCastFile 成功分支）SHALL 置 castBook=bk；WHEN 无表清空分支 THEN SHALL 置 castBook=''。
### REQ-002: 子标签入口守卫
WHEN 切到 fac/items 子标签 THEN 仅当 castFile 非空且 castBook===activeBook()（由纯函数 needCastReload 判定）才走内存渲染（fac→renderFactionEditors、items→renderItemsEditors），否则 SHALL 调 loadNovelCastTab() 重载；cast 子标签维持现状每次 loadNovelCastTab()。
### REQ-003: 开书入口守卫
openBookDetail 的 loadNovelDetail().then 完成回调：cast/fac/items 任一面板可见（querySelector 三个 pane 任一不含 hidden）SHALL pendingCastBook=name; loadNovelCastTab()（现仅 cast 可见才重载）。
### REQ-004: 守卫纯函数脱敏单测
needCastReload(castFile, castBook, curBook) 放 BEGIN/END 可提取标记块，node:test 断言：同书有表→false；异书→true；无表→true。
- 回归：A→B→A 往复切书后 fac/items 画面必须等于当前书；cast↔fac 互切未保存改动仍保留（同书）。

## 未决问题
无。

## 允许动作与停止条件
仅本地实现与验证（node --check、node --test、cargo test --offline）；不重启服务、不装载。停止条件：回归红→停下回报。

## 时间估算
开发 0.3h；验证约 10min。
