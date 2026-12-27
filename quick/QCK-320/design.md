Change: QCK-320
Version: v0.1
Spec-Hash: 0d6b140db068570961d5d9ce627d7d5eee780213def67d574d57156ecbc896a9

# QCK-320 · Design

## 实现方案
单仓 controller（本仓库），branch main，基线 4957110，纯前端：style.css（两图 .lit rect/.lit head 改金黄＋新 litline 规则）、app.js（两 render 泳道连线逐段化）、index.html（两句 hint 文案）、新守卫 tests/qck320-lit-gold.test.mjs。后端 Rust、dialog.js、Cargo.toml 零触碰；lit/current/locked 判定（emDeriveStages/pwDeriveChanges）零改动。复用 --warn（暗 #fbbf24/浅 #b45309），不新增变量。

## REQ-001 实现与验证
style.css:1325 `#em-graph .em-card.lit rect { stroke: var(--cyan); }` → `{ stroke: var(--warn); stroke-width: 1.6; }`；:1356 pw 同构；:1329 `#em-graph .em-card.lit .em-card-head { fill: var(--cyan-2); }` → `fill: var(--warn)`；:1360 pw 同构。:1326/:1357 .current rect（var(--warn) 2.4）不动——current 卡片同带 .lit class，rect 由 .current 后声明的 2.4 加粗覆盖（同特异度后来者胜，需核实现有声明顺序：lit 在前 current 在后，改后 lit 1.6 < current 2.4 仍成立）；locked、seq、rail 规则不动。验证：node 守卫断言两 .lit rect 含 stroke: var(--warn) 与 stroke-width: 1.6、不含 var(--cyan)；两 .lit head 含 fill: var(--warn)；两 .current rect 含 stroke-width: 2.4。

## REQ-002 实现与验证
app.js renderEmotionGraph :4913-4918（`derived.forEach` 内 `const cs = L.cards.filter((c) => c.li === li); if (cs.length > 1) {…单条 min→max…}`）改为：`cs` 按 x 升序排序后相邻对逐段：`for (let k = 0; k < cs.length - 1; k++) { const a = cs[k], b = cs[k + 1]; const x1 = a.x + a.w, x2 = b.x; if (x2 <= x1) continue; const litPair = (a.lit || a.current) && (b.lit || b.current); svg += '<line x1=… x2=… y1/y2=y+L.cardH/2 class="' + (litPair ? 'em-litline' : 'em-axis') + '"' + (litPair ? '' : ' opacity="0.6"') + '/>'; }`。renderPowerGraph :5526-5531（`L.lanes.forEach` 内同构，`c.ei === ln.ei`）同改（pw-litline/pw-axis）。style.css 在 :1325 前（em 段）新增 `#em-graph .em-litline, #pw-graph .pw-litline { stroke: var(--warn); stroke-width: 1.6; opacity: .9; }`（一条合并规则置于两图规则之间）。顶部 y=26 轴线与 rowsep/frontier 不动（qck315/319 钉死口径零回归）。验证：node 守卫断言两函数体含 `x2 <= x1`、`(a.lit || a.current)` 双端判定、litline 类名与 CSS 规则存在；全仓 `em-axis`/`pw-axis` 类名仍出现（顶部轴＋非点亮段）。

## REQ-003 实现与验证
index.html:319 `实色=已点亮、高亮=当前、暗虚线带锁=锁定` → `金黄=已点亮（当前节点加粗）、金黄横线=已点亮节点间连线、暗虚线带锁=锁定`；:337 `实色=已点亮、高亮=当前、暗虚线带锁=未发生` → `金黄=已点亮（当前节点加粗）、金黄横线=已点亮节点间连线、暗虚线带锁=未发生`。各句其余部分与句尾原词逐字不动（简报称两句同文，现场 em 句尾为「锁定」，差异已记 spec 事实表）。验证：node 守卫断言两行均含「金黄=已点亮（当前节点加粗）」与「金黄横线=已点亮节点间连线」，且不含旧串「实色=已点亮」。

## REQ-004 实现与验证
新增 tests/qck320-lit-gold.test.mjs（照 qck319 先例：readFileSync 源码级机械断言，夹具脱敏零真实书/人名）四组：①REQ-001 配色断言（两 .lit rect/两 .lit head/两 .current 2.4 保留/无 var(--cyan) 残留于 lit 规则）；②REQ-002 litline CSS＋两 render 逐段表达式（含 sort/skip/双端判定）；③REQ-003 两 hint 新措辞；④回归护栏：顶部 y=26 轴线两串仍在（qck315/319 口径不回归）。老守卫预检（grep 无钉死 cyan lit/单条连线者）。全量回归：node --test tests/*.test.mjs（基线 238＋新守卫，/tmp/qck320-node.log）、cargo test --workspace --offline（/tmp/qck320-test.log）、cargo fmt --check（/tmp/qck320-fmt.log）、cargo build --offline exit0 brotli 重嵌记 mtime（/tmp/qck320-build.log）。

## 影响与回滚
影响面＝情感线/实力两地图观感（点亮金黄全量、点亮段连线金黄）＋两句 hint 文案；数据、RPC、后端、判定逻辑零触碰；QCK-315/316/317/319 名栏冻结观感与遮罩/计数/实底口径保留；CHG-032 竖虚线前沿仍 --warn（金黄语义与"前沿"同色但形状区分，票面权衡已明）。回滚：git revert 本提交。

## 验证层次
本地 node 守卫＋cargo 测试/fmt/build 即 V-001..003；V-004 真机目视留另单空闲门装载（本票硬闸禁装载/重启），账本收口至 V-001..003。
