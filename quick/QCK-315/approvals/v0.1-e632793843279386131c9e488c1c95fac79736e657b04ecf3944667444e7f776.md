# QCK-315 地图名栏零高度sticky修脱节＋维度/情感表容器禁压缩

## 背景
用户 2026-12-27 截图报：小窗口下实力维度表只看到半行；实力/情感两张地图人名栏与图体垂直脱节。
核清（CHG-032 引入的体验债）：
1. 名栏 rail 是在流 block 且 inline height=整幅图高（app.js pw/em 两处 stage 模板 `height:${L.H}px`），SVG display:block 被排到 rail 整幅高度之下 → 人名与泳道垂直错开一整幅；style.css 名栏 sticky 规则 `top: 0` 又使名栏竖滚钉顶加剧脱节。
2. 维度表/情感线表容器（`#nv-detail .table-wrap.pw-cap, #nv-detail .table-wrap.tall.em-cap`）只有 max-height:40vh 无 flex-shrink 保护；父 `#nv-detail .tabpane > .panel` 是限高 flex 列 → 小窗下表容器被压缩到只露半行。

## 需求
### REQ-001: 名栏零高度化（rail 与泳道同原点）
app.js pw/em 两处 stage 模板中 rail 的 inline `height:${L.H}px` 改 `height:0`（width:${L.left}px 保留）。style.css 名栏 sticky 规则去掉 `top: 0`，保留 `position: sticky; left: 0; z-index: 2; pointer-events: none;`。人名 absolute 按 data-y 摆放口径不变；applyPwZoom/applyEmZoom 只同步 rail width 与人名 top/width、不重设 rail height（现场核验，若发现别处重设一并归零）。业务口径：名栏与泳道同原点，竖向随图滚动同步、横向滚动钉住不脱节。
### REQ-002: 章轴残线归位
pw/em 轴线 `<line x1="${L.left - 10}" …>` 改 `x1="${L.left}"`（rail 零高后轴头不左溢残线），只改轴线 x1，不动其他几何。
### REQ-003: 表容器禁压缩
style.css `#nv-detail .table-wrap.pw-cap, #nv-detail .table-wrap.tall.em-cap` 规则改 `flex: 0 0 auto; min-height: 0; max-height: 40vh; overflow: auto;`。业务口径：小窗下表容器不被父级 flex 压缩、保完整可读，行多在 40vh 内自身滚动；压缩量全让给地图区（.tl-split flex:1 1 auto min-height:0 → #pw-graph/#em-graph flex:1 1 auto min-height:0，不动）。
### REQ-004: node 守卫＋全量回归
新增 node 脱敏守卫 qck315-rail-zero-height.test.mjs（沿用 chg032-map-enhance.test.mjs 源码守卫口径）：①app.js 两处 rail 模板含 height:0；②style.css 名栏 sticky 规则含 left:0 且不含 top:0；③表容器限幅规则含 flex: 0 0 auto 与 max-height: 40vh；④app.js 无 `L.left - 10` 残留。回归：node --test 全绿＋cargo test --workspace --offline 全绿＋cargo fmt --check 零漂移＋cargo build --offline exit0（前端 brotli 重嵌）。

## 验收
V-001 node --test 全绿（含新守卫 qck315-rail-zero-height.test.mjs，老守卫零回归），输出落 /tmp/qck315-node.log。
V-002 cargo test --workspace --offline 全绿（记 passed/failed/ignored），输出落 /tmp/qck315-test.log；cargo build --offline exit0，输出落 /tmp/qck315-build.log。
V-003 cargo fmt --check 零漂移，输出落 /tmp/qck315-fmt.log。
V-004 整机装载＋真机目视（名栏与泳道对齐、小窗表完整可读）——required:true：本单不装载（装载另单空闲门），留后续装载单补录；账本收口至 V-001..003 后按证据口径如实回报，VERIFIED 待 V-004。

## 风险
risk_assessment: 全部 false（单仓前端两文件样式/模板改动＋守卫测试，纯可逆、无 RPC/后端/数据/权限/外部写触碰；V-004 装载不在本单执行）。
