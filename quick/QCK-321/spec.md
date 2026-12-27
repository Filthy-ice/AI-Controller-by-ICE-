# QCK-321 · 章节计划表去掉查看已写视图，已写数据留后台

## 原始意图与来源
用户 2026-12-27 原话：「数据还不是一个？那就章节计划中那个不展示了，放后台。」＝具体动作指令，免确认派单。设计已由主会话定稿（单一方案 A-H），见 `.qwen-progress/qck321-plan-written-hidden.md`。语义：章节计划表不再展示已写章（删「查看已写」切换按钮与已写视图），【已写计划】数据段与全部后台链路原样保留；已写章节表仍是事件/情绪/钩子主入口，「查看」全文弹窗仍可核对已写段原始行。

## 目标与非目标
目标：删除章节计划表「查看已写」展示层——按钮（index.html）、BTN_META 'nvplan:written' 键、nvPlanShowWritten 状态、renderNvPlanRows 的 wbtn 块/视图三元/空态三元、onNvPlanAct op==='written' 分支、归档白名单 'written' 项；filter 恒 !r.written；note 改 leader 定稿措辞。
非目标：written_fill 全链路（按钮/BTN_META/确认 force=true 分支）不动；已写行编辑守卫 toast 不动；「查看」全文弹窗（op 'view'，plan_all 未写＋已写合并）不动；CHG020 两级来源块不动；行渲染通用 status/badge 逻辑不动；后端/RPC/数据文件/判定逻辑零改动；不新增 RPC；dialog.js 零扩面；不装载不重启。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 按钮 index.html:370 `data-nvplan="written"`（工具条末位，del 之后）；written_fill 按钮 :366 独立 | 12c0ca4 现场 re-grep 2026-12-27 |
| FACT | BTN_META app.js:225 `'nvplan:written'` 与 :221 `'nvplan:written_fill'` 是两键 | 同上 |
| FACT | 状态 app.js:546 声明、:2729 开书重置；wbtn 块 :2987-2994；filter :2997；空态三元 :3020-3024；view 变量 :3039＋note :3040；分支 :3830-3833；白名单 :2933 `['health','view','written']` | 同上 |
| FACT | 保留项现场在位：written_fill 分支 :3838-3843（force=true 确认链）、已写行编辑守卫 toast :3883-3884、「查看」op 'view' :3864-3868、行渲染 status 通用逻辑 :3002-3017 | 同上 |
| FACT | 老守卫仅 tests/chg026-written-plan.test.mjs:92 钉白名单含 'written'；其余 chg026 各条钉 written_fill/两级来源/自动提取守卫，qck308/chg025 只涉 written_fill，均不受影响 | 同上 |
| ASSUMPTION | 'nvplan:written' 与 'nvplan:written_fill'、op==='written' 与 'written_fill' 断言须用闭引号/精确式防误伤 | 简报口径，实施按此 |

## 行为与验收
### REQ-001: 删展示层入口与状态（A/B/C）
index.html:370 整行按钮删除；app.js:225 BTN_META `'nvplan:written'` 整行删除（written_fill 键不动）；app.js:546 声明与 :2729 重置行删除（nvPlanShowWritten 全仓清零）。

### REQ-002: renderNvPlanRows 恒未写视图（D）
删 :2987-2994 wbtn 块；filter 改 `all.filter((r) => !r.written)`；空态只留未写文案「章节计划还是空的（点「细化章节计划…」「写计划全文…」或「插一行」）」；删 :3039 view 变量（hidden 计算 :3038 保留）；note 改 leader 定稿措辞（机械落盘，含嵌套模板串）：
`$('nv-plan-note').textContent = \`${nvPlanNoteBase}${win} · ${prows.length} 行未写${hidden > 0 ? \`（另 ${hidden} 章已写，事件/钩子见已写章节表）\` : ''}\`;`

### REQ-003: 删切换分支＋归档白名单收窄（E/F）
onNvPlanAct :3830-3833 `op === 'written'` 分支删除；:2933 白名单改 `'data-nvplan': ['health', 'view']`。

### REQ-004: 新守卫＋老守卫口径演进（G/H）
新增 tests/qck321-plan-written-hidden.test.mjs（源码级断言，夹具全脱敏：人物甲/乙/丙、测试书甲）：①index.html 无 `data-nvplan="written"`（闭引号精确，不误伤 written_fill）；②app.js 无 `'nvplan:written':` 键、无 nvPlanShowWritten 标识符、无 `op === 'written'`（闭引号精确）；③filter 钉 `all.filter((r) => !r.written)`、note 含「行未写」与「见已写章节表」、空态只留未写文案；④白名单钉 `'data-nvplan': ['health', 'view']`；⑤回归保留项：written_fill 按钮/BTN_META/确认链 force=true、CHG020 两级来源块、已写行编辑守卫 toast、「查看」全文分支均在；⑥chg026:92 白名单断言已删 'written'（保留 health/view 断言）——口径演进按 QCK-317 先例如实报例外，提交信息与票面注明。后端/RPC/数据文件/判定逻辑零改动。

## 验收
V-001 node --test tests/*.test.mjs 全绿（cwd crates/saobing-app/app，显式 glob；基线 242＋新守卫 qck321；老守卫零回归，例外仅 chg026:92 白名单断言删 'written'），输出落 /tmp/qck321-node.log。
V-002 cargo test --workspace --offline 全绿（基线 648 passed/0 failed/1 ignored），输出落 /tmp/qck321-test.log；cargo build --offline exit0（brotli 重嵌，二进制 mtime＞前端源 mtime），输出落 /tmp/qck321-build.log。
V-003 cargo fmt --check 零漂移，输出落 /tmp/qck321-fmt.log。
V-004 真机装载目视（章节计划表无「查看已写」按钮、已写章不再出现在计划表、note 显示「N 行未写（另 N 章已写，事件/钩子见已写章节表）」、「补已写章…」与「查看」弹窗不回归）——required:true：本单不装载（硬闸禁 restart/stop/kill，无装载授权），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。

## 风险
risk_assessment: 全部 false（单仓前端两文件 index.html/app.js 删除展示层＋守卫测试，纯可逆、无 RPC/后端/数据/权限/外部写触碰；written_fill 链路与两级来源保留；V-004 装载不在本票执行）。
