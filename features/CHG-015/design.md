Change: CHG-015
Version: v0.1
Spec-Hash: e13c9b3995c957486d65384e2e2606730879b693507e71a743d86afd07349244

# CHG-015 设计

## 面板拆分与头部按钮全图标化
- index.html 势力 pane：现单个 panel-head（六个文字按钮＋状态 span）拆成两个 panel 区块——区块1 head＝`<h2>势力表</h2>`＋data-caststatus="fac" span＋ibtn 按钮组：加势力(data-castrow="fadd"，＋图标)/删选中势力(fdel，垃圾桶)/看势力图(fgraph，图形节点图标)/势力表保存点(fsnap，书签)；区块1 body＝cast-factions 表。区块2 head＝`<h2>势力关系</h2>`＋ibtn：加关系(feadd，＋)/删选中关系(fedel，垃圾桶)；区块2 body＝cast-fedges 表。
- 物品 pane：单 head＝`<h2>重点器物</h2>`＋data-caststatus="items"＋ibtn：加物品(iadd，＋)/删选中(idel，垃圾桶)/物品账保存点(isnap，书签)；下方两表（cast-items-key/cast-items）各带小标题行（h3 或 caption，无按钮）。
- 人物 pane 头：padd(＋)/pdel(垃圾桶)/eadd(＋关系)/edel(垃圾桶)/psort(排序图标)/snap(书签) 全部 btn-ghost small → ibtn ibtn-sm＋SVG＋data-tip（提示文案沿用现 title 原文）。
- SVG 图标沿用现树 24×24 stroke 风格（参考 nv-back/st-prev/nv-ch-sort 的 path 写法）：＋＝`M12 5v14M5 12h14`；垃圾桶＝`M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13`；书签＝`M6 3h12v18l-6-4-6 4z`；图形＝三节点两连线；排序＝沿用 CHG-013 psort 已画图标（若有）或上下箭头。
- 禁用/暗态逻辑不改：syncCastScanBtn、fgraph 0 势力暗态、过滤中禁增删（title 提示），只是载体从文字按钮换成 ibtn（disabled 属性与 .dim/.off 款式沿用）。

## 势力关系行结构对齐
- app.js renderFactionEditors 的 fedges 行模板（现四列 input）改为：首列前加展开格——`<button class="cast-exp-btn" data-fexp="${i}">▶/▼</button>`（复用 castExpandedPairs 同款机制，新集合 castFedgeExpanded:Set<行号>，换表/重载清空）；尾列加操作格——垃圾桶 ibtn `data-fedel="${i}"`（点击＝从 castFedges 删该行＋setFacDirty＋重渲，无需先选中）。
- 展开行：`<tr class="cast-subrow">` 单格 colspan，逐条列出 cues（按｜拆分）只读文本；空 cues 显示淡色「没有依据」。展开态切换只重渲 fedges 表。
- 点击行选中（castSelFE 高亮）与双击钻取（CHG-013 facdrill）事件保留，绑定口径不变；头部「删选中关系」批量删保留。
- 列宽：新增两格计入 setupTableResize 百分比自适应，不横滚。

## 归属/物品/背包明细按钮改造
- 归属格（人物行 affil td）：`<span class="affil-cell">`（style.css：display:inline-flex; align-items:center; gap:4px; flex-wrap:nowrap; max-width:100%）内＝明细 ibtn（清单/明细图标，title="查看/补记归属事件"）在前＋归属文字 span 在后（文字 overflow ellipsis）。按钮出现条件改为 `(affilTxt || hasEv)`，facExist 不再单独触发；无命中＝淡色「—」原样。
- 物品名字格（renderItemRow name td）：name-cell inline-flex 不换行＝账本 ibtn（data-itemmodal，title="查看事件明细／记一笔"）在前＋input 在后；常显。
- 人物名字格「包」按钮：data-itembag 换背包 SVG ibtn（title 沿用"跳到物品账按此人过滤"现文案），位置随名字格 inline-flex（input 前或后均可，以不换行为准，实施定一处并统一）。
- 三处弹框（openAffilModal/openItemModal）与跳转过滤行为零改动。
- 守卫：归属格条件收紧抽纯函数 affilBtnShown(affilTxt, hasEv, facExist) 进可测区，真值表八组合单测。

## 回归
- node --check app.js；脱敏单测 tests/chg015-logic.test.mjs（affilBtnShown 真值表＋fedge 展开集合切换＋行删除纯逻辑）；node --test tests/*.test.mjs；cargo test --offline --workspace；grep 三面板头无 `btn-ghost small` 残留清单落 /tmp/chg015-guard.txt；装载后目检（拆分两块、图标悬停、fedges 展开/行删、归属格图标前置不拐弯、无条件行只有「—」）。
