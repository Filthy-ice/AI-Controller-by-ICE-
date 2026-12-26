# CHG-021 · 关系图节点拖动与位置记忆

## 原始意图与来源
- 用户 2026-12-26 原话："关系图里的对象能拖动吗？也是自动保存位置，有时候的图需要手动拖动对象框。拖动图，线不能断"
- 主会话定稿（实施单 .qwen-progress/chg021-graph-drag.md 设计成稿 A-D）。

## 目标与非目标
- 目标：
  1. 关系图（人物图＋势力图）节点可用鼠标拖动手动摆位；拖动时被触节点的所有连线与边标签实时跟随重算，线不断；
  2. 位置按「书＋图种＋中心人物」自动存 localStorage（无保存按钮），重开同书同图自动恢复；glayer 切换/重置后位置不丢；
  3. 工具条新增「重置布局」按钮：清除本图手动位置并恢复自动排布；
  4. 节点存储键用稳定名（data-name＝标签首行全称），不依赖会随人物/势力增删重排的 mermaid 序号 id。
- 非目标：不改 castGraphSvg 的自动布局算法与节点/边的生成结构（仅加 data-name 属性）；不改单击选中/双击聚焦/双击空白恢复/空白平移/Ctrl 缩放既有交互；不碰 Rust 代码、提示词、伏笔链路；不加服务端持久化。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | graph_view 的 stage 平移 mousedown 已显式跳过 .cg-node（drag 分支不劫持节点按下） | 现树 dialog.js:381 |
| FACT | castGraphSvg 纯函数生成 SVG：节点 `<g class="cg-node" data-id>`（rect.cg-box 绝对坐标）、边 `<g class="cg-edge" data-a data-b>` 二次贝塞尔、标签 `<g class="cg-lbl-g" data-a data-b>`、svg 带 data-center-id | 现树 app.js:6118/6134 |
| FACT | 人物图视图（app.js:6418 graph-viewer data-center）与势力图视图（openFactionGraph app.js:4660 graph-viewer data-facdrill）共用 dialog.js graph_view script | 现树 |
| FACT | glayer 切换整体替换 #g_stage 后重跑 mount()（QCK-303） | 现树 dialog.js:524-546 |
| FACT | 列宽持久化走 localStorage 同机制（sb_colw_ 前缀） | 现树 app.js setupTableResize |
| ASSUMPTION | 拖动位移按 zoom 折算即可在缩放下保持 pointer-lock 手感；4px 阈值内视作单击不触发拖动 | 主会话定稿；实测以浏览器行为准 |

## 行为与验收
### REQ-001: castGraphSvg 节点输出稳定名 data-name
标签拆行循环中在 trunc 之前记录 `n.full = lines[0] || n.id`（首行全称）；节点 `<g class="cg-node">` 输出追加 `data-name="${esc(n.full)}"` 属性。不改其余生成逻辑。验收：源码守卫——app.js castGraphSvg 输出含 data-name；全量回归绿。

### REQ-002: 人物图/势力图视图标记与重置按钮
两视图 graph-viewer 加 `data-book="${esc(curBook || castObj.title || '')}"`；100% 按钮后各加同款 `[data-greset]`「重置布局」按钮（title＝清除本图手动拖动的位置，恢复自动布局）；hint 末尾分别追加「· 拖动人物框手动摆位（自动记住）」「· 拖动势力框手动摆位（自动记住）」；stage 加 `data-gvariant="main"`。glayer 切换新建 stage 时同步写 `ns.dataset.gvariant = showAll ? 'all' : 'main'`。验收：源码守卫——两处视图都含 data-greset 与 data-book。

### REQ-003: dialog.js 拖动＋连线跟随＋位置持久化
graph_view 顶层 BEGIN/END-CHG021-LOGIC 纯逻辑块四函数：cgEdgeGeom（与 app.js castGraphSvg 的 edgePoint/bow 逐式镜像，返回 d 与曲线中点 mid）、cgPosKey（`cg_pos_<book>_<kind>_<center>`）、cgPosMerge（不可变合入一位小数坐标）、cgBounds（越界盒扩画布＋pad）。mount() 内：从 .cg-box 建节点基坐标模型 base；读 localStorage 保存位置施加 transform translate 偏移并按需扩 viewBox；redrawEdges 按 cgEdgeGeom 实时重设受影响边 d 并按曲线中点位移跟随平移 cg-lbl-g；节点 mousedown（左键，4px 阈值）拖动实时更新 transform＋redrawEdges，mouseup 写 localStorage；拖动后抑制一次 click 防误选中；单击/双击/平移既有行为不动；detach 同步移除新监听；[data-greset] 点击 removeItem(posKey) 并从对应 g-src 换回新鲜 SVG 再 mount；克隆选择器加 [data-greset] 防重复绑定。style.css：.cg-node 光标 pointer→grab，新增 .graph-stage.dragging-node 及其中 .cg-node 光标 grabbing。验收：node 单测（cgEdgeGeom 边界命中/平移随动/bow 方向/d 形态；cgPosMerge 不改 old/新键/一位小数；cgBounds 扩与不缩；cgPosKey 形式）＋源码守卫（localStorage setItem/removeItem、stage 平移仍跳过 .cg-node）全绿。

### REQ-004: 既有测试同步与全量回归
全仓 grep 既有测试对 cg-node/graph_view 的硬断言并最小同步（无则不动）。cargo test --offline --workspace 全绿（本票无 Rust 改动，回归门禁照跑）、node --test 全绿、cargo fmt --check 零漂移。验收：回归命令实际输出落日志。

## 未决问题
无。

## 允许动作与停止条件
批准仅允许本地实现与验证（node 单测、cargo --offline、本仓账本）。不部署、不重启服务、不碰 8083/8089 模型进程、不读真实书稿、不打印 key/env。只动 app.js / dialog.js / style.css / 测试 / 本票账本；超出即停。设计成稿与现树冲突时做最小机械调整且语义不变，调整记入偏差回报；外部契约推翻前提时记录 SPEC_DEVIATION 退回评审。

## 时间估算
开发 1 小时（app.js 两处视图＋castGraphSvg 两行、dialog.js 逻辑块＋mount 改造、style.css 两行）；验证 0.5 小时（node 秒级＋cargo --offline 全量约数分钟）。
