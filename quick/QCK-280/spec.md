# QCK-280 · 关系表补层入口改为展开区沉底提示行（主行只▶/▼、＋在提示行、收起全收、人名不挤）

## 原始意图与来源
- 2026-12-22 用户会话（QCK-279 VERIFIED 之后）：QCK-279 把「＋补层」按钮放在关系表第一关系主行，与展开箭头并排，导致两个前置按钮把人名输入框挤没（style.css has-lead input 只减一个 23px 前置）；且用户要求默认是下拉而非添加。用户原话（存 approve reference）：「不对，默认的应该是下拉而不是添加，下拉后才有添加，收起后+自动消失。而且现在两个都有时，人名没了。」
- 用户先否掉「加操作列」方案，再给最终提示行口径（存 approve reference）：「应该是下拉，然后下面的操作按钮是+号，默认有一行什么表格都没有的提示语：点击+号添加一行第二层？关系。点了之后原来的提示行自动往下走，收起时全部收起。」
- 本单取代 QCK-279 REQ-004 的「主行＋补层按钮」位置/标题：补层入口行为契约（规范方向建更高层边、展开、聚焦）不变，＋移到展开区沉底提示行。层级语义判断仍全交模型，代码只做机械层算术/分组/渲染，延续 QCK-275/277/279 边界。
- 全脱敏：只用「测试书甲／人物甲／人物乙」通用词，不含真实书名/人物名/剧情正文。

## 目标与非目标
- 目标（一，主行只展开箭头）：关系表真实对主行（含单层对）只渲染 ▶/▼ 展开按钮（data-exp），不在主行渲染＋补层按钮；solo 行（任一端名字空）无箭头无展开区；人名格 has-lead 只含一个前置元素（箭头或└），宽度 calc(100%-23px) 不被挤。
- 目标（二，展开区沉底提示行）：展开某对时先渲染已有第二/第三层子行（└ 缩进），再渲染一行无表格输入的提示行 `<tr class="cast-addrow"><td colspan="6">`，内含＋按钮（class cast-exp-btn cast-addlayer，data-addlayer=主行 i，title「添加一行第二层关系」）＋提示文案「点击＋号添加一行第二层关系」；提示行永远在展开区末尾；收起时子行与提示行都不渲染；表头保持 6 列，不新增「操作」列。
- 目标（三，＋点击建更高层边）：点提示行＋用主行底层规范方向 e.a/e.b 新建更高层边（layer=min(该对最大层+1,3)）、展开该对、置脏重渲染、聚焦新行关系词输入；新真实行插在提示行之上（提示行沉底）；提示行无 data-ei，不被行选中/删除/保存命中。
- 目标（四，CSS 与回归）：style.css 把 .cast-exp-btn 选择器泛化到 #cast-edges .cast-exp-btn（覆盖主行箭头＋提示行＋）含 hover 与浅色主题；新增 .cast-addrow td 与 .cast-addhint 样式；has-lead input calc(100%-23px) 保留；node --check app.js/dialog.js OK；cargo test --workspace 全绿（core 374/0、app 8/0）、build Finished、fmt 无输出；改动文件恰为 app.js＋style.css（前端，无 Rust 源码改动）。
- 非目标：不改 layer 字段存储/读取、不改 sanitize 机械边界、不新增语义闸门、不动关系图分层开关/写章人物块口径（QCK-279 已落）；不重启服务/GUI、不 kill 进程、不读写真实书稿/人物表数据、不读 API key/env 值；不手改存量书数据；本单只到 VERIFIED，真机业务验收待用户。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| VERIFIED_CODE | app.js:4198-4202 主行 lead 仅 ▶/▼（真实对含单层）或└（子行）或空（solo），addBtn 已删；:4208 人名格 has-lead 只据 lead。 | 本单工作树，2026-12-22 |
| VERIFIED_CODE | app.js:4224-4229 展开态先 arr.slice(1) 子行再 push 提示行（cast-addrow/colspan=6/data-addlayer/「点击＋号添加一行第二层关系」），收起均不渲染；:4265-4294 ＋handler 规范方向建更高层边、min(maxLayer+1,3)、展开、聚焦 rel 保留。 | rg -n 实测，2026-12-22 |
| VERIFIED_CODE | app.js 中 cast-addlayer 仅 1 处（提示行 4227），旧主行标题「给这一对补第二/第三关系」清零；index.html:342 cast-edges 表头 6 列无「操作」。 | rg/grep 实测，2026-12-22 |
| VERIFIED_CODE | style.css:1103-1109 .cast-exp-btn 泛化到 #cast-edges、新增 .cast-addrow td/.cast-addhint、has-lead calc(100%-23px) 保留、浅色主题同步。 | Read 实测，2026-12-22 |
| VERIFIED_CODE | 回归 core 374/0＋app 8/0、build Finished、fmt 无输出、node --check OK（上一刀 /tmp/qck280-workspace.log 等）。 | 2026-12-22 |
| ASSUMPTION | 真机展开→点＋→新子行插前、提示行沉底、收起全收、人名不挤——需用户业务验收。 | 假设，2026-12-22 |

## 行为与验收
### REQ-001: 主行只展开箭头、人名不挤
关系表真实对主行（含单层对）SHALL 只渲染 ▶/▼ 展开按钮（data-exp），SHALL NOT 在主行渲染＋补层按钮（app.js 中 cast-addlayer SHALL 只出现 1 处＝提示行）；solo 行 SHALL 无箭头无展开区；旧主行标题「给这一对补第二/第三关系」SHALL 清零；人名格 has-lead SHALL 只含一个前置元素。

### REQ-002: 展开区沉底提示行、6 列无操作列
展开某对 SHALL 先渲染已有子行再渲染提示行 `<tr class="cast-addrow"><td colspan="6">`（＋按钮 title「添加一行第二层关系」＋文案「点击＋号添加一行第二层关系」），提示行 SHALL 永远沉底；收起 SHALL 子行＋提示行都不渲染；cast-edges 表头 SHALL 恰 6 列且 SHALL NOT 含「操作」列；style.css SHALL 含 cast-addhint、cast-addrow、#cast-edges .cast-exp-btn。

### REQ-003: ＋点击建更高层边、提示行不被数据操作命中
点提示行＋ SHALL 用主行规范方向 e.a/e.b 新建更高层边（layer=min(该对最大层+1,3)）、展开该对、聚焦新行关系词输入（app.js SHALL 含 Math.min(maxLayer + 1, 3)、castExpandedPairs.add、data-addlayer）；提示行 SHALL NOT 有 data-ei。

### REQ-004: CSS 与回归全绿
node --check app.js/dialog.js SHALL OK；cargo test --workspace SHALL 全绿（core 374/0、app 8/0；flaky opencode 用例 Text file busy 失败允许单独重跑通过，不得改代码掩盖）；cargo build --workspace SHALL Finished；cargo fmt --check SHALL 无输出；改动文件 SHALL 恰为 app.js＋style.css。

## 未决问题
- 真机业务验收待用户：展开→点＋→新子行插前、提示行沉底、收起全收、人名不挤。本单只到 VERIFIED，不 accept。无阻塞 Q 项。

## 允许动作与停止条件
- 本地验证命令（cargo test/build/fmt、node --check、rg/grep 结构守卫）、SDD 记录、tree_hash 失效旧 Quick 证据刷新（replan→封存→重跑 check→VERIFIED）、按用户授权提交推送。
- 不改业务代码（已实现）；不重启服务/模型、不 kill 进程、不读写真实书稿/人物表数据、不读 API key/env 值；发现 grep/测试与源码不符即停并如实回报，不冒充通过。

## 时间估算
- 开发约 0.5 人时（已完成：app.js＋style.css 提示行交互）；验证约 0.3 人时；SDD 记录＋旧 Quick 刷新＋提交约 0.5 人时；真机业务验收不计入。
