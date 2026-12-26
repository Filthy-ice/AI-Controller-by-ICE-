# QCK-308 · 小说工坊残留中文动作按钮图标化清扫

## 原始意图与来源
用户 2026-12-26 原话「哦对了，现在小说工坊界面下的模块中还有中文按钮，都换成图标的。」主会话已核现树：集中图标化机制 BTN_META（app.js:144-273）＋applyIconButtons（:274-296，仅 :7345 初始化调用一次）选择器不含 data-nvtl/data-nvem，时间线/情感线 btn-row 与多处动态行/弹窗/图工具条中文动作按钮运行时仍文字。实施单：.qwen-progress/qck308-nv-icon-buttons.md。

## 目标与非目标
目标：把小说工坊模块残留中文动作按钮统一换成图标＋悬停提示（中文名＋完整说明），沿用既定 GUI 图标化约定；扩 applyIconButtons 覆盖 data-nvtl/data-nvem＋补 BTN_META 八条；动态行/弹窗/图工具条按钮手写 ibtn＋ICONS；相邻图标互异；功能/顺序/位置/事件接线不变。
非目标：不改 Rust/提示词/数据/业务逻辑；不改 subtabs、为甲/为乙选择器标签、－/＋/100% 非中文符号、弹窗确认/取消、全局按钮；不动文笔库 st 模块（技法卡）与模型配置弹窗（测试连接）；不新增 ICONS SVG（所需图标均已存在）。

## 事实与假设
| 标签 | 结论 | 来源 |
|---|---|---|
| FACT | applyIconButtons 选择器/key 数组不含 nvtl/nvem；BTN_META 无 nvtl:/nvem: 条目 | 现树 app.js:275/278/144-273 grep |
| FACT | 动态行按钮先例＝手写 ibtn＋ICONS＋data-tip（books 行 :2301、fac 行删 :5509） | 现树 grep |
| FACT | fill/refresh/plan_calibrate 同一 SVG；target=bfit；所需图标 plus/save/rebuild/plan_extend/refresh/harvest/view/del/snapback/snap/target/graph 均存在 | 现树 ICONS :49-143 |
| ASSUMPTION | 静态 btn-row 文字保留、运行时由 applyIconButtons 转图标（渐进增强），既有 chg023 守卫（查 index.html data-nvem 属性）不回归 | 现树机制＋chg023 测试 |

## 行为与验收
### REQ-001: 静态时间线/情感线 btn-row 图标化
applyIconButtons 选择器与 key 数组追加 nvtl/nvem；BTN_META 新增 nvtl:add(plus)/save(save)/rebuild(rebuild)/plan(plan_extend)/refresh(refresh)、nvem:extract(harvest)/save(save)/refresh(refresh) 八条（中文名＋完整说明）。index.html 静态按钮文字与 data-nvtl/data-nvem 属性保留。
- 判定口径：node 守卫断言八条 BTN_META 存在、nvtl:plan=plan_extend、选择器/key 数组含 nvtl/nvem；相邻图标互异。
### REQ-002: 动态表格行 全/删 图标化
时间线行（data-tlrow/tldel）与情感线行（data-emrow/emdel＋emli/emsi）全→ibtn ibtn-sm＋ICONS.view、删→ibtn ibtn-sm ibtn-danger＋ICONS.del，补 data-tip/title/aria-label，保留全部 data-* 属性，去 tl-rowview/em-rowview class。style.css 删失效 #tl-table .tl-rowview 规则、增 #em-table .em-rowbtns flex 规则。
- 判定口径：node 守卫断言行模板用 ibtn＋ICONS.view/del、无 >全</>删< 文字行按钮、data-* 保留；CSS 守卫断言旧规则 removed、新规则存在。
### REQ-003: nv 弹窗动作按钮图标化
归档回档（data-arcrestore/arcname）→ICONS.snapback；势力保存点（data-cfnew）/物品保存点（data-cinew）→ICONS.snap；加一卷（id=of-add）→ICONS.plus。均 ibtn ibtn-sm＋提示，保留 data-*/id。
- 判定口径：node 守卫断言四处用对应 ICONS＋data-*/id 保留。
### REQ-004: 关系图工具条中文控件图标化（含 dialog.js 状态改写去文字化）
势力图/人物图 适应窗口（data-gzoom=fit）→ICONS.target、重置布局（data-greset=1）→ICONS.refresh；人物图 聚焦（id=gfocus_btn data-gfocus=toggle disabled）→ICONS.view、显示第二关系（id=glayer_btn data-glayer=toggle aria-pressed=false＋条件 title/disabled）→ICONS.graph。保留 id/data/disabled/aria-pressed/条件 title 逻辑；－/＋/100% 不动。
dialog.js graph_view 状态改写去文字化：updateFocusBtn 三态（取消聚焦/聚焦关系网/聚焦）与 glayerBtn click 两态（只看第一关系/显示第二关系）不再写 textContent/innerHTML，图标恒定（view/graph 由 app.js 初始 markup 设一次），只更新 title/aria-label/data-tip＋聚焦态 classList 'on'＋保留原 disabled/gmode/aria-pressed 逻辑。势力图无此二元素零回归。
- 判定口径：node 守卫断言 fit→target/reset→refresh/focus→view/layer→graph，gfocus_btn/glayer_btn id 与 data-gfocus/glayer、aria-pressed、disabled 保留；dialog.js updateFocusBtn/glayerBtn 块无 `textContent=` 中文赋值、含 data-tip/aria-label 更新与聚焦 .on 切换。
### REQ-005: 豁免与回归门禁
为甲/为乙（cast-rel-btn data-rel-pick）与 subtabs 仍文字；技法卡(st)/测试连接(模型配置)不改。node --test tests/*.test.mjs 全绿（既有 chg023 守卫不回归）；cargo test --offline --workspace 全绿（无 Rust 改动，基线持平 576＋12）；cargo fmt --check --all 零漂移；./sdd validate QCK-308 通过。
- 判定口径：node 豁免守卫＋三套回归命令实跑全绿＋validate 通过。

## 未决问题
无。

## 允许动作与停止条件
仅本地实现与验证（node --test、cargo test --offline、cargo fmt --check）；只动 app.js/index.html/style.css/dialog.js（仅 graph_view 内 updateFocusBtn/glayerBtn 两处状态改写）/新测试文件/本票账本；不碰 8083/8089、不 restart 服务、不读真实书稿、不打印 key/env。真机图标确认与装载重启留给用户（另开装载窗口）。停止条件：现树结构与实施单快照冲突、或回归红→停下回报。

## 时间估算
开发 0.3h（机制扩＋八条 BTN_META＋约十二处模板手写图标＋两条 CSS＋一支守卫测试）；验证约 5min（node＋cargo 回归）；无外部等待。
