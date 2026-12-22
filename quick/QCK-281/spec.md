# QCK-281 · 关系图弹框显示第二关系切换整图清空修复：预渲染双图、弹框内切换不依赖主窗口

## 原始意图与来源
- 2026-12-22 用户会话报告（QCK-280 VERIFIED 之后）：「我点显示第2层关系，然后所有的关系图都消失了」。关系图弹框是独立窗口（dialog.html 只加载 editor.js＋dialog.js，不加载 app.js），切换按钮存在两处跨窗口死引用：dialog.js 原 525 行调 `castGraphSvg()`（只定义在主窗口 app.js）→ typeof 非 function → `ns.innerHTML=''` 整图清空；dialog.js 原 328 行 `window._castGraph || {}` 读主窗口才有的数据 → 弹框里恒空。
- 用户确认修复方案（存 approve reference 原话）：「是，赶紧吧，赶紧执行。赶紧改完。」方案＝主窗口把第一关系图与全层图都预渲染成隐藏源图 div 嵌入弹框 HTML，弹框内切换只换显示、零跨窗口依赖，缺源图时保持当前图绝不清空。
- 该缺陷自 QCK-278 引入「显示第二关系」开关起即存在；测试书甲无第二关系时按钮置灰不可点，故此前真机未暴露。
- 全脱敏：只用「测试书甲／人物甲／人物乙／人物丙」通用词，不含真实书名/人物名/剧情正文。

## 目标与非目标
- 目标（一，主窗口预渲染双图）：app.js graph 分支在 hasSecond 时用 castGraphSvg(r.mermaid_all, centerName) 预渲染全层图 svgAll，与第一关系图 svg 一起以隐藏源图 div（class g-src hidden，data-gsrc="mermaid"/"mermaid_all"）嵌入弹框 HTML（graph-tools 之后、#g_stage 之前）；#g_stage 初始仍显示第一关系图；窗口尺寸计算、graph-tools 按钮、modal 调用契约全部不变。
- 目标（二，弹框切换零跨窗口依赖）：dialog.js graph_view 分支删除 window._castGraph、centerName/viewer 死引用；切换 handler 只从嵌入的 .g-src[data-gsrc=...] 源图 div 取 innerHTML 替换 #g_stage；源图缺失或为空时 SHALL 保持 old.innerHTML 绝不清空；其余（replaceWith、按钮文案/aria-pressed/class/title 同步、mount() 重取 #g_stage svg）不变；缩放/平移/聚焦逻辑不变。
- 目标（三，守卫字面保留）：dialog.js 仍含 `glayer_btn`、`mermaid_all`、`aria-pressed` 三个字面（QCK-278 V-005 守卫断言，设计如此保留，不得改名）。
- 目标（四，回归全绿）：node --check app.js/dialog.js OK；cargo test --workspace 全绿（core 374/0、app 8/0；flaky opencode 用例 Text file busy 失败允许单独重跑，不得改代码掩盖）；cargo build --workspace Finished；cargo fmt --check 无输出；改动文件恰为 app.js＋dialog.js。
- 非目标：不改任何 Rust 源码、不改关系图渲染口径/layer 语义/提示词；不重启服务/GUI（重启另派）、不 kill 进程；不读写真实书稿/人物表数据、不读 API key/env 值；本单只到 VERIFIED，真机业务验收待用户。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | app.js:4845 hasSecond 上移至 svg 之前；:4847 svgAll 预渲染；:4863-4864 两个隐藏源图 div（g-src hidden／data-gsrc="mermaid"/"mermaid_all"）插在 graph-tools 与 #g_stage 之间；:4865 #g_stage 初始仍 ${svg}。 | 本单工作树，2026-12-22 |
| VERIFIED_CODE | dialog.js:325 graph_view 分支入口起 window._castGraph／castGraphSvg／centerName／viewer 死引用全删（rg -F 计数 0）；:521-522 切换只按 `.g-src[data-gsrc=...]` 取源图 innerHTML，缺源回退 old.innerHTML 不清空。 | 本单工作树，2026-12-22 |
| VERIFIED_CODE | dialog.js 仍含 glayer_btn（:509）、mermaid_all（:521 选择器字面）、aria-pressed（setAttribute 行）；style.css:31 `.hidden { display: none !important; }` 在位（隐藏源图 div 用已有类，未加内联样式）。 | rg 实测，2026-12-22 |
| VERIFIED_CODE | 回归：node --check 两文件 OK；cargo test --workspace core 374 passed/0 failed、app 8 passed/0 failed（/tmp/qck281-ws.log）；build Finished；fmt 无输出；git diff --stat 恰 app.js＋dialog.js。 | 本单实测，2026-12-22 |
| ASSUMPTION | 真机打开测试书甲关系图→点「显示第二关系」↔「只看第一关系」来回切图不空、虚线第二层出现、缩放聚焦正常——需有第二关系的书做用户业务验收。 | 假设，2026-12-22 |

## 行为与验收
### REQ-001: 主窗口预渲染双图嵌入弹框
app.js graph 分支 hasSecond 为真时 SHALL 用 `castGraphSvg(r.mermaid_all, centerName)` 预渲染全层图，并与第一关系图一起以隐藏源图 div（`class="g-src hidden"`，`data-gsrc="mermaid"`／`data-gsrc="mermaid_all"`）嵌入弹框 HTML；#g_stage 初始 SHALL 显示第一关系图；窗口尺寸计算、graph-tools 按钮、modal 调用 SHALL 不变。app.js SHALL 含 `data-gsrc="mermaid_all"`、`data-gsrc="mermaid"`、`svgAll`、`g-src`。

### REQ-002: 弹框切换零跨窗口依赖、缺源不清空
dialog.js 切换 SHALL 只从嵌入源图 div（`.g-src[data-gsrc=...]`）取 innerHTML；源图缺失或空白 SHALL 保持当前图（回退 `old.innerHTML`），SHALL NOT 清空；SHALL 删除 `window._castGraph` 与 `castGraphSvg` 死引用（dialog.js 中两字面计数为 0）；dialog.js SHALL 仍含 `glayer_btn`、`mermaid_all`、`aria-pressed`（QCK-278 守卫字面）；缩放/平移/聚焦 mount 逻辑 SHALL 不变。

### REQ-003: 回归全绿且改动面受限
`node --check crates/saobing-app/app/app.js` 与 `dialog.js` SHALL OK；`cargo test --workspace` SHALL 全绿（core 374/0、app 8/0）；`cargo build --workspace` SHALL Finished；`cargo fmt --check` SHALL 无输出；改动文件 SHALL 恰为 app.js＋dialog.js（另有 quick/ 与 project/STATE.md 为本单 SDD 记录与被刷新旧 Quick 证据，不算业务改动）。

## 未决问题
- 真机业务验收待用户：需一本含第二关系的书验证切换不空、双图内容正确、虚线标注不回归。本单只到 VERIFIED，不 accept。重启生效另派。无阻塞 Q 项。

## 允许动作与停止条件
- 本地验证命令（node --check、rg 结构守卫、cargo test/build/fmt）、SDD 记录、tree_hash 失效旧 Quick 证据刷新（replan→封存→重跑 check→VERIFIED）、按用户授权提交推送。
- 不再改业务代码（已实现）；不重启服务/模型、不 kill 进程、不读写真实书稿/人物表数据、不读 API key/env 值；发现守卫/测试与源码不符即停并如实回报，不冒充通过。

## 时间估算
- 开发约 0.4 人时（已完成：app.js＋dialog.js 双图预渲染与切换改写）；验证约 0.3 人时；SDD 记录＋旧 Quick 刷新＋提交约 0.6 人时；真机业务验收与重启不计入。
