Change: QCK-281
Version: v0.1
Spec-Hash: c3266b4a7a5026aed2c4a10f5ca1a66d30c9f1325bb510a62e7b4bbf0e6a420f

# QCK-281 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit f073580＋未提交工作树）。
- 改动文件恰两个（git diff --stat：app.js +5/−2、dialog.js +3/−6）：`crates/saobing-app/app/app.js`、`crates/saobing-app/app/dialog.js`。无 Rust 源码改动、无 core 测试改动、无 style.css 改动（`.hidden` 类复用 style.css:31）。
- 根因：关系图弹框是独立窗口（dialog.html 只加载 editor.js＋dialog.js），QCK-278 的「显示第二关系」切换在两处依赖主窗口才有的东西——dialog.js 原 525 行 `typeof castGraphSvg === 'function' ? ... : ''`（castGraphSvg 只定义在主窗口 app.js:4492，弹框窗口 typeof 恒非 function → innerHTML 置空整图消失）与 dialog.js 原 328 行 `window._castGraph || {}`（该全局只在主窗口 app.js:4081/4843 赋值，弹框窗口恒空对象）。两层坏叠加使按钮一点即清空整图。
- 修法：预渲染双图。主窗口在打开弹框前就把第一关系图与全层图各自转成 SVG，作为两个隐藏源图 div 随弹框 HTML 一起送进弹框窗口；弹框内切换只做「从嵌入源图取 innerHTML 替换 #g_stage」，零跨窗口函数/数据依赖；取不到源图时保持当前图，任何情况下不清空。
- 边界延续：不改关系图渲染口径（QCK-279 每对最小层默认、虚线＋相对层序标注不变，全在 Rust graph_render_with）；不改 layer 语义与 sanitize 机械边界；`window._castGraph` 在主窗口的两处赋值（app.js:4081/4843）本单不动（超出简报范围；主窗口自身仍可读，无跨窗口危害）。提交推送按用户授权。
- 全脱敏：设计与验证只用「测试书甲／人物甲／人物乙／人物丙」通用词。

## REQ-001 实现与验证
- app.js:4845 `const hasSecond = !!r.has_secondary && !!(r.mermaid_all || '');` 上移到 svg 之前；:4847 `const svgAll = hasSecond ? castGraphSvg(r.mermaid_all, centerName) : '';` 主窗口预渲染全层图；:4863-4864 `<div class="g-src hidden" data-gsrc="mermaid">${svg}</div>` 与条件渲染的 `data-gsrc="mermaid_all"` 源图 div 插在 graph-tools 之后、#g_stage 之前；:4865 #g_stage 初始仍 `${svg}`。窗口尺寸（:4848-4851 基于 svg 的 width/height）、graph-tools 按钮（含 glayer_btn 的 disabled/title 逻辑）、modal 调用逐字不变。
- 验证：V-004（app.js 含 `data-gsrc="mermaid_all"`、`data-gsrc="mermaid"`、`svgAll`、`g-src` 四字面）、V-003（node --check）。

## REQ-002 实现与验证
- dialog.js:325 graph_view 分支入口原 :326-328 三行（viewer/centerName/gsrc 死引用）整体删除；切换 handler（现 :518-523）以 `const srcEl = body.querySelector('.g-src[data-gsrc="' + (showAll ? 'mermaid_all' : 'mermaid') + '"]');` 取嵌入源图，`const nextHtml = srcEl && srcEl.innerHTML.trim() ? srcEl.innerHTML : old.innerHTML;` 缺源/空源回退当前 #g_stage 内容绝不清空，`ns.innerHTML = nextHtml` 后 `old.replaceWith(ns)`。按钮文案/aria-pressed/class/title 同步与 `mount()`（每次重取 #g_stage svg，天然兼容新节点）逐字不变；缩放/平移/聚焦逻辑不变。
- QCK-278 V-005 守卫字面 `glayer_btn`（:509）、`mermaid_all`（:521 选择器）、`aria-pressed`（setAttribute 行）设计保留未改名。
- 验证：V-005（dialog.js `castGraphSvg`/`window._castGraph` 计数 0；`data-gsrc`/`mermaid_all`/`g-src`/`glayer_btn`/`aria-pressed`/`old.innerHTML` 六字面在位）。

## REQ-003 实现与验证
- 回归（当场重跑取最终证据）：`cargo test --workspace`（core 374／0、app 8／0；flaky opencode 用例 Text file busy 时单独重跑，不改代码掩盖）、`cargo build --workspace` Finished、`cargo fmt --check` 无输出、`node --check app.js`/`dialog.js` OK；`git diff --name-only` 业务改动恰 app.js＋dialog.js。本单纯前端，不新增 core 测试。
- 验证：V-001（workspace 回归）、V-002（build＋fmt）、V-003（node --check）。

## 风险与回退
- 双图嵌入使弹框 HTML 体积约翻倍（有第二关系时）：图为机械渲染的 SVG 字符串，弹框一次性构建，尺寸上限受窗口 1200×860 约束，可接受；回退即 revert 本 commit，恢复 QCK-278 死引用行为（缺陷也随之回归）。
- 源图 div 依赖 app.js 与 dialog.js 的字面契约（`g-src`/`data-gsrc`）：两端同文件族内改动需同步；V-004/V-005 双端各锁字面，防单侧漂移。
- `window._castGraph` 主窗口赋值保留成死写：无害（主窗口无其它读取方时仅占内存）；本单按简报不动，如需清理由后续单处理。
- 风险位判断（全部 false，依据）：纯前端弹框渲染与 DOM 切换，不改 RPC 契约（rpc false，cast_view 返回键不变）；不落盘、无 schema、无迁移（database/config false）；无业务状态变化（business-state false）；不发消息、不涉 redis、无权限判定、无个人数据、无外部写、单仓 controller（其余 false）。
- 验证命令均为本地只读/测试类，无外部副作用；真机业务验收待用户，本单只到 VERIFIED；重启生效另派。
