# QCK-320 · 点亮改金黄全量（两图）＋已点亮节点间连线金黄

## 原始意图与来源
用户 2026-12-27 原话：「还有之前说的实力和感情线点亮，指的不是每个人物最后激活的，而是之前的全都成金黄色，前面的节点间的线条也是。」＝具体动作指令，免确认派单。设计已由主会话定稿（单一方案 A-D），见 `.qwen-progress/qck320-lit-gold.md`。

## 目标与非目标
目标：情感线/实力两图的「已点亮」观感由青色改为金黄全量（所有 lit 节点边框＋标题金黄），且已点亮节点之间的相邻连线段金黄；hint 文案同步。
非目标：lit/current/locked 判定逻辑（emDeriveStages/pwDeriveChanges）不改；.current 2.4 加粗、seq --warn、locked 暗虚线不动；不新增配色变量（复用 --warn）；不装载不重启。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 判定本就全量：emDeriveStages app.js:4746-4747 lit=anchor<=have、current=lit&&i===lastLit；pwDeriveChanges :5202-5205 同构；locked=!lit | 4957110 现场 re-grep 2026-12-27 |
| FACT | 根因＝配色：style.css:1325/:1356 `.lit rect` stroke var(--cyan)、:1329/:1360 `.lit .…-card-head` fill var(--cyan-2)；仅 :1326/:1357 `.current rect` var(--warn) 2.4 → 早期点亮节点青色、只末个金黄 | 同上 |
| FACT | 连线：renderEmotionGraph app.js:4913-4918／renderPowerGraph :5526-5531 每泳道单条 min→max 横线 class em-axis/pw-axis opacity .6（不分 lit/locked） | 同上（简报行号 :4904-4908/:5508-5512 为约值，现场为准） |
| FACT | 卡数据带 lit/locked/current：emLayout :4812、pwLayout :5286 机械透传 | 同上 |
| FACT | --warn 暗 #fbbf24／浅 #b45309（style.css:17/:702） | 同上 |
| DEVIATION-MINOR | hint：pw index.html:337 句尾「暗虚线带锁=未发生」，em :319 句尾为「暗虚线带锁=锁定」（简报称同句，实差一词）；处理＝只替换「实色=已点亮、高亮=当前、暗虚线带锁=」前段为定稿措辞，各留原句尾词 | 2026-12-27 现场 re-grep |

## 行为与验收
### REQ-001: lit 改金黄（A）
style.css:1325/:1356 `.em-card.lit rect`／`.pw-card.lit rect` stroke var(--cyan)→var(--warn) 并增 stroke-width:1.6；:1329/:1360 `.lit .em-card-head`／`.pw-card-head` fill var(--cyan-2)→var(--warn)。.current rect 保持 var(--warn) stroke-width 2.4 不动（当前节点靠加粗区分，不再靠色相）；seq/locked 规则不动；不新增变量。

### REQ-002: 连线分段金黄（B）
renderEmotionGraph／renderPowerGraph 泳道连线：单条 min→max 横线改为按 x 排序后相邻卡逐段（x1=a.x+a.w、x2=b.x、y=泳道中线 y+L.cardH/2）；双端均 (lit||current) → class em-litline/pw-litline；否则原 em-axis/pw-axis opacity .6；x2<=x1 跳过（重叠卡零长段）。style.css 新增 `#em-graph .em-litline, #pw-graph .pw-litline { stroke: var(--warn); stroke-width: 1.6; opacity: .9; }`。顶部 y=26 轴线（qck315/319 守卫钉死口径）不动。

### REQ-003: hint 文案同步（C）
index.html:319（em）与 :337（pw）「实色=已点亮、高亮=当前、暗虚线带锁=X」→「金黄=已点亮（当前节点加粗）、金黄横线=已点亮节点间连线、暗虚线带锁=X」（X 各留原文尾词），其余句不动。

### REQ-004: 新守卫（D）
新增 tests/qck320-lit-gold.test.mjs（源码级断言，夹具脱敏：人物甲/乙/丙）：①两图 `.lit rect` stroke var(--warn)＋stroke-width:1.6、`.lit …-card-head` fill var(--warn)；②`.current rect` var(--warn) 2.4 保留；③litline CSS 规则存在＋两 render 含逐段双端 lit 判定；④hint 新措辞两图齐全；⑤全量回归含老守卫零回归。老守卫若钉死 cyan lit/单条连线口径＝口径演进按 QCK-317 先例如实改断言（本票预判无此类例外，qck315/319 仅钉顶部轴线）。

## 验收
V-001 node --test tests/*.test.mjs 全绿（cwd crates/saobing-app/app，显式 glob；基线 238＋新守卫 qck320；老守卫零回归），输出落 /tmp/qck320-node.log。
V-002 cargo test --workspace --offline 全绿（基线 648 passed/0 failed/1 ignored），输出落 /tmp/qck320-test.log；cargo build --offline exit0（brotli 重嵌，二进制 mtime＞源文件 mtime），输出落 /tmp/qck320-build.log。
V-003 cargo fmt --check 零漂移，输出落 /tmp/qck320-fmt.log。
V-004 真机装载目视（两图所有已点亮节点金黄边框＋金黄标题、当前节点加粗、已点亮相邻节点间连线金黄、locked 暗虚线不回归、浅/暗主题观感）——required:true：本单不装载（硬闸禁 restart/stop/kill，装载另单空闲门），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。

## 风险
risk_assessment: 全部 false（单仓前端两文件 style.css/app.js 配色与连线改动＋index.html 文案＋守卫测试，纯可逆、无 RPC/后端/数据/权限/外部写触碰；判定逻辑不改；V-004 装载不在本票执行）。
