Change: QCK-315
Version: v0.1
Spec-Hash: e632793843279386131c9e488c1c95fac79736e657b04ecf3944667444e7f776

# QCK-315 · Design

## 实现方案
单仓 controller（本仓库），branch main，纯前端两文件（crates/saobing-app/app/app.js、style.css）＋守卫测试。根因：CHG-032 名栏 rail 是在流 block 且 inline height=整幅 L.H，SVG display:block 被排到 rail 之下致人名与泳道错开一整幅；sticky top:0 竖滚钉顶加剧脱节；表容器规则无 flex-shrink 保护，小窗父级限高 flex 列把表压到半行。修法：rail 零高度化（脱离在流、人名 absolute 坐标直接对齐泳道）＋去 sticky top＋轴线 x1 归位＋表容器 flex:0 0 auto 禁压缩（压缩量全让给地图区）。后端 Rust、index.html、dialog.js 零改动。

## REQ-001 实现与验证
app.js 两处 stage 模板（pw 约 5509、em 约 4903）rail 的 `height:${L.H}px` 改 `height:0`（width:${L.left}px 保留）。style.css 约 1412 `#pw-graph .pw-lane-rail, #em-graph .em-lane-rail` 规则删 `top: 0;`，余下 position:sticky;left:0;z-index:2;pointer-events:none 不动。核验 applyPwZoom/applyEmZoom（约 5450/4832）只写 rail.style.width 与人名 top/width，无 rail.style.height 重设（全仓 grep `rail.style` 直证）。验证：node 守卫断言两处模板含 `pw-lane-rail" style="width:` 且 `height:0`、CSS 规则含 left:0 不含 top:0。

## REQ-002 实现与验证
app.js pw 轴线（约 5472）与 em 轴线（约 4870）`x1="${L.left - 10}"` 改 `x1="${L.left}"`，y1/y2/x2/class 不动；全文件 grep `L.left - 10` 应归零。验证：node 守卫断言无残留。

## REQ-003 实现与验证
style.css 约 1417 规则体改 `flex: 0 0 auto; min-height: 0; max-height: 40vh; overflow: auto;`。地图区吸收压缩链不动（.tl-split flex:1 1 auto min-height:0 → #pw-graph/#em-graph flex:1 1 auto min-height:0）。chg032 老守卫 REQ-004 正则（max-height: 40vh＋overflow: auto＋排序在旧 470px 上限后）对新规则仍命中，零回归。验证：node 守卫断言含 flex: 0 0 auto 与 max-height: 40vh。

## REQ-004 实现与验证
新增 crates/saobing-app/app/tests/qck315-rail-zero-height.test.mjs（沿用 chg032-map-enhance.test.mjs readFileSync＋正则守卫口径，夹具全脱敏）。四组断言见 spec REQ-004①-④。全量回归：node --test（/tmp/qck315-node.log）、cargo test --workspace --offline（/tmp/qck315-test.log）、cargo fmt --check（/tmp/qck315-fmt.log）、cargo build --offline exit0（/tmp/qck315-build.log，前端 brotli 重嵌）。

## 影响与回滚
影响面＝实力/情感两地图名栏与轴线渲染几何＋维度/情感表容器压缩行为；数据、RPC、后端零触碰。回滚：git checkout app.js/style.css＋删守卫测试文件。

## 验证层次
本地 node/cargo/fmt/build 全量（V-001..003 check/record）；V-004 整机装载＋真机目视 required:true——本单不装载（硬闸禁 restart/stop/kill，装载另单空闲门），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。
