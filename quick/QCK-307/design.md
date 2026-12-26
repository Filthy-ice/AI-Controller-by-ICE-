Change: QCK-307
Version: v0.1
Spec-Hash: 409581ac8d07cef36d8e42e94d0ad9b4765da81e7eae9f571099314255932a2a

# QCK-307 · Design

## 实现方案
单仓 controller（本仓库），branch main，提交基线 336729f（CHG-022）。唯一改动业务文件：crates/saobing-app/app/dialog.js；新增测试 crates/saobing-app/app/tests/qck307-graph-grow.test.mjs。实施单 .qwen-progress/qck307-graph-grow.md A/B/C 节为成稿口径。无 Rust 改动。

## REQ-001 实现与验证
dialog.js 顶层 `// END-CHG021-LOGIC` 之后新增独立标记块 BEGIN/END-QCK307-LOGIC，内含纯函数 cgGrow(vx,vy,nw,nh,boxes,pad)：以当前画布矩形 [vx,vy,vx+nw,vy+nh] 为初值，对每个盒四边取 min/max 并加 pad，返回 {x,y,w,h}。构造上只扩不缩（初值即当前画布，四向只会外扩）。验证：测试文件首段 new Function 提取标记块断言不缩/四向扩/并集/pad=40/空盒列表。

## REQ-002 实现与验证
graph_view mount 内：(B1) `let nw/nh` 读宽高处旁解析 `vb0 = svg.getAttribute('viewBox')` split(/\s+/).map(Number)，`let vx/vy`（isFinite 兜底 0）。(B2) effBox/redrawEdges 定义之后、保存位置 for 循环之前定义 growToFit：boxes=[...base.keys()].map(effBox)，g=cgGrow(vx,vy,nw,nh,boxes,40)，与现画布全等则 return；否则 vx/vy/g.w/g.h（ceil）写回，setAttribute viewBox/width/height，setSize(zoom) 同步 CSS 尺寸（扩 stage 滚动范围，zoom/scroll 不动）。(B3) 旧 `if (offs.size) { …cgBounds 条件扩张… }` 改为 offs.size 时仅应用 transform＋redrawEdges，块外无条件 growToFit()。(B4) onNMM redrawEdges() 后加 growToFit()。onNMU/重置/glayer 不动（重 mount 重解析 viewBox 再 growToFit）。验证：源码守卫三支（onNMM 段含 growToFit；offs.size 块后无条件 growToFit＋vb0 解析＋旧 cgBounds 扩张块移除断言；growToFit 定义含 setSize(zoom)/viewBox/cgGrow(…,40)）。

## REQ-003 实现与验证
回归门禁：cd crates/saobing-app/app && node --test tests/*.test.mjs 全绿（基线 50＋本票 12＝62）；cargo test --offline --workspace 全绿（567+12/0 failed，基线持平，本票无 Rust 改动）；cargo fmt --check --all 零漂移；./sdd validate QCK-307 通过；./sdd check 逐项 environment=local。

## 影响与回滚
仅影响关系图弹窗（person/fac 两视图）拖动与载入时的画布尺寸：只扩不缩，未越界 no-op；缩放/fit/重置/glayer/位置存储行为不变。回滚：git revert 本票提交即可，无数据/配置迁移。

## 验证层次
本地：V-001 node 单测＋源码守卫全绿；V-002 cargo test --offline --workspace 全绿＋fmt 零漂移；V-003 ./sdd validate QCK-307 通过。真机拖动确认留给用户（另开装载重启窗口，非本票判定项）；不碰 8083/8089、不 restart。
