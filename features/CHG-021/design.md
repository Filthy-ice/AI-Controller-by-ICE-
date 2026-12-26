Change: CHG-021
Version: v0.1
Spec-Hash: 0c76d1c8865014c79126c8d5930d3a575ec27bb83c9348aa99340aa312f2a961

# CHG-021 设计

按主会话实施单 .qwen-progress/chg021-graph-drag.md 设计成稿 A-D 落地；行号以现树 grep 为准（基线 main HEAD=645e04f）；代码成稿逐字照实施单，与现树冲突时做最小机械调整语义不变，调整记入偏差。仓库=本仓（controller 登记指向同仓前端目录），分支 main。

## A. app.js（REQ-001/REQ-002）
- A1 castGraphSvg 标签拆行循环（现树 :5894-5901，`n.name = trunc(lines[0] || n.id, 12);` 在 :5896）：trunc 之前加 `n.full = lines[0] || n.id;`。
- A2 节点输出（现树 :6118）：`<g class="cg-node" data-id="${esc(n.id)}">` 改为追加 `data-name="${esc(n.full)}"`。
- A3 人物图视图（现树 :6418-6431）：graph-viewer div（:6418）加 data-book（curBook || castObj.title || ''，esc 包裹）；100% 按钮（:6424）后加 `[data-greset]`「重置布局」按钮；hint（:6427）末尾追加「 · 拖动人物框手动摆位（自动记住）」；stage div（:6431）加 data-gvariant="main"。
- A4 势力图视图（openFactionGraph，现树 :4660-4670）：同 A3 四项——graph-viewer（:4660）加 data-book；100% 按钮（:4666）后同款重置按钮；hint（:4667）末尾追加「 · 拖动势力框手动摆位（自动记住）」；stage（:4670）加 data-gvariant="main"。

## B. dialog.js graph_view（REQ-003）
- B1 mount() 内 nw/nh（现树 :335-336）const→let。
- B2 文件顶层加 BEGIN/END-CHG021-LOGIC 纯逻辑块：cgEdgeGeom（edgePoint/bow 逐式镜像 app.js castGraphSvg :6118 前边生成段；返回 {p1,p2,qx,qy,d,mid}，mid＝二次贝塞尔 t=0.5 点 (p1+2q+p2)/4）、cgPosKey、cgPosMerge（不可变、坐标四舍五入 0.1）、cgBounds（盒集并 0..nw/0..nh 再 ±pad）。
- B3 mount() 内 nodeEls/edgeEls/labelEls（现树 :403-405）之后：取 .graph-viewer dataset（book/facdrill→kind/center，center 兜底 svg.dataset.centerId——势力图 viewer 无 data-center，实测现树 :6134 svg 带 data-center-id）；posKey=cgPosKey(...)；base Map（.cg-box x/y/width/height＋data-name 兜底 data-id）；offs Map；localStorage 读 saved（JSON.parse 容错）；effBox；edgeModel/lblModel（按 data-a/data-b）；baseMid 预存；redrawEdges（逐边 setAttribute('d')＋标签 translate 中点位移）；应用保存位置 setAttribute transform＋redrawEdges；越界时 cgBounds(…,40) 扩 viewBox/width/height。
- B4 节点拖动（现树 stage 平移 mousedown :379-385 保持原样）：svg mousedown 捕 .cg-node（左键，记起点与既有偏移，preventDefault＋stopPropagation）；window mousemove 4px 阈值后拖动（除以 zoom），stage 加 dragging-node 类，实时更新 transform＋redrawEdges；window mouseup 收尾：拖动过则 suppressClick＝true 并 cgPosMerge 写 localStorage；svg capture click 抑制一次；detach（现树 :398-402）同步 removeEventListener onNMM/onNMU。
- B5 重置按钮（mount() 内 wiring）：现树 :331 克隆选择器加 [data-greset]；点击 removeItem(posKey)，按 stage.dataset.gvariant（缺省 main）选 .g-src[data-gsrc=mermaid|mermaid_all] 换回新鲜 SVG 后 mount()（旧监听随元素丢弃）。
- B6 glayer 切换（现树 :532-538）ns 创建后加 `ns.dataset.gvariant = showAll ? 'all' : 'main';`（mount 重跑自动重应用保存位置）。

## C. style.css（REQ-003）
- 现树 :1244 `.cg-node { cursor: pointer; … }` pointer→grab；:1241 `.graph-stage.dragging` 行后加 `.graph-stage.dragging-node, .graph-stage.dragging-node .cg-node { cursor: grabbing; }`。

## D. 测试（REQ-003/REQ-004）
- D1 node 单测 crates/saobing-app/app/tests/chg021-graph-drag.test.mjs：照 chg020 提取方式从 dialog.js 提取 BEGIN/END-CHG021-LOGIC（new Function 返回四函数）。断言（脱敏 人物甲/乙/势力甲）：cgEdgeGeom p1/p2 命中各自盒边界（容差 0.1）、b 平移 +200/+100 后 p2 随动仍在边界、aid<bid 与 aid>bid bow 方向相反、d 以 M 开头含 Q；cgPosMerge 不改 old/新键写入/一位小数；cgBounds 越界扩＋pad、无越界不小于原范围；cgPosKey 形式 `cg_pos_测试书甲_person_人物甲`。源码守卫：app.js 含 data-name；人物/势力两视图都含 data-greset 与 data-book；dialog.js 含 setItem(posKey 与 removeItem(posKey；stage 平移 mousedown 仍跳过 .cg-node。
- D2 运行 `cd crates/saobing-app/app && node --test tests/*.test.mjs`。
- D3 全仓 grep 既有测试对 cg-node/graph_view 断言最小同步（开工实测：tests/ 无命中，不动）。

## 影响与回滚
- 涉及文件：crates/saobing-app/app/app.js、dialog.js、style.css、tests/chg021-graph-drag.test.mjs（新增）、features/CHG-021 账本。Rust/core/提示词/伏笔链路零改动。
- 兼容：localStorage 新键 cg_pos_ 前缀，无旧数据迁移；未拖动过的图行为与现状一致。回滚＝git revert 本提交。
- 运行时装载需重启窗口才生效，本票不 restart（照约束）。

## 验证层次
- V-001：node 单测＋源码守卫绿（command，environment=local）。
- V-002：cargo test --offline --workspace 全绿（command，environment=local，日志 /tmp/chg021-test.log；本票无 Rust 改动，回归门禁照跑）。
- V-003：./sdd validate CHG-021（command，environment=local）。
- 无沙箱/生产/业务真机验收项（本地前端行为，重启窗口另行验证装载）。
