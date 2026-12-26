# QCK-307 · 关系图拖动画布跟随扩张修空气墙裁剪

## 原始意图与来源
用户 2026-12-26 附关系图截图报缺陷：节点拖动后右侧出现「空气墙」，继续向右移上方出现「遮罩」，覆盖对象框。主会话已核根因：CHG-021 的画布扩张只在 mount「应用保存位置」分支做一次，拖动过程中（onNMM）画布不跟随扩张；nw/nh 在 mount 从 svg width/height 读一次，svg 视口默认裁剪视口外内容——节点拖出原画布即被裁掉右半/下半，观感＝空气墙＋遮罩盖住对象框。修复＝拖动与 mount 都让画布跟随扩张（只扩不缩）。实施单：.qwen-progress/qck307-graph-grow.md。

## 目标与非目标
目标：新增纯函数 cgGrow（与当前画布取并集＋pad，构造上只扩不缩、四向都扩）；graph_view mount 解析 viewBox 原点并定义 growToFit（改 viewBox/width/height＋setSize 同步 CSS 尺寸）；保存位置应用后无条件 growToFit；onNMM 拖动 redrawEdges 后实时 growToFit，消除拖动裁剪。
非目标：不改 app.js/castGraphSvg 生成侧/Rust/提示词/伏笔链路；不改缩放、fit、重置布局、glayer 切换、位置存储（onNMU）逻辑——重 mount 会重解析 viewBox 并再 growToFit，自然衔接；不改 CHG-021 既有纯逻辑块。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 裁剪根因：旧 mount 仅在 `if (offs.size)` 分支内做条件扩张（cgBounds 直改 viewBox），onNMM 只 redrawEdges 不扩画布 | commit 336729f 现树 grep（dialog.js mount :492-503 区段、onNMM :515-524 区段），2026-12-26 |
| FACT | nw/nh 在 mount 从 svg width/height 读一次（let 声明），setSize 按 nw*zoom 写 CSS 尺寸 | 同文件现树 grep |
| ASSUMPTION | 重 mount 场景（重置按钮换新鲜 svg、glayer 切换）下 svg 自带出厂 viewBox，Rust 侧无需改动 | CHG-021 实施记录＋现树 dialog.js mount 结构 |

## 行为与验收
### REQ-001: cgGrow 只扩不缩并集
dialog.js 顶层 BEGIN-CHG021-LOGIC 块之后新增 BEGIN/END-QCK307-LOGIC 标记块，内含纯函数 `cgGrow(vx, vy, nw, nh, boxes, pad)`：与当前画布 [vx,vy,vx+nw,vy+nh] 取并集，每个盒四边各加 pad，返回 {x,y,w,h}；构造上四向只扩不缩。
- 判定口径：node 单测（脱敏夹具 人物甲/乙/测试书甲）断言：全内盒→与入参画布完全相同；右/下/左/上越界盒→对应方向扩到盒外＋pad 且另三边不缩；多盒混合→并集覆盖所有盒＋pad；pad=40 生效；空盒列表→原样返回。
### REQ-002: mount 接线 growToFit
B1 mount 内 nw/nh 旁解析 viewBox 原点：`vb0` split→ `let vx/vy`（isFinite 兜底 0）。B2 effBox/redrawEdges 定义之后、保存位置应用之前定义 `growToFit()`：对 base 全部 effBox 调 cgGrow(…,40)，无变化即返回；有变化则更新 vx/vy/nw/nh（宽高 Math.ceil）、重写 svg viewBox/width/height，并 setSize(zoom) 同步 CSS 尺寸（扩 stage 滚动范围；zoom 不变、scroll 不动）。B3 旧「if (offs.size){…cgBounds 条件扩张…}」改为：offs.size 时仅应用 transform＋redrawEdges，随后**无条件** growToFit()（越界→扩；未越界→no-op）。B4 onNMM 在 redrawEdges() 之后加 growToFit()（拖动实时跟随，空气墙消失）。B5 onNMU/重置/glayer 逻辑不动。
- 判定口径：源码守卫单测——onNMM 段含 growToFit()；mount 含无条件 growToFit() 接线与 vb0 解析；growToFit 内调用 setSize(zoom)；旧 cgBounds 条件扩张块已从 mount 移除。
### REQ-003: 回归门禁
node --test tests/*.test.mjs 全绿（既有 chg021 等守卫不回归）；cargo test --offline --workspace 全绿（本票无 Rust 改动，基线持平 567+12）；cargo fmt --check --all 零漂移；./sdd validate QCK-307 通过。

## 未决问题
无。

## 允许动作与停止条件
仅本地实现与验证（node --test、cargo test --offline、cargo fmt --check）；只动 dialog.js / 新测试文件 / 本票账本；不碰 8083/8089、不 restart 服务、不读真实书稿、不打印 key/env。真机拖动确认留给用户（另开装载重启窗口）。停止条件：现树结构与实施单快照冲突、或回归红→停下回报。

## 时间估算
开发 0.2h（一个纯函数块＋四处 mount 接线＋一支测试）；验证约 5min（node＋cargo 回归）；无外部等待。
