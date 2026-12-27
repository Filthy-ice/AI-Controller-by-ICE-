Change: QCK-316
Version: v0.1
Spec-Hash: 9d3f3d61fca22f89af0ca50f355a48f60f88550f44997979f3e57bf564d0db2f

# QCK-316 · Design

## 实现方案
单仓 controller（本仓库），branch main，纯前端两文件（crates/saobing-app/app/app.js、style.css）＋守卫测试。根因：QCK-315 后 rail 零高度无底色，仅人名条 16px 有 background，横滚 SVG 节点/章轴 tick 文字从人名条之间透明缝透出叠字。修法：rail 内插整幅高遮罩子层（实底 var(--panel)，DOM 序在人名前→人名画在上），zoom 函数同步遮罩 height。后端 Rust、index.html、dialog.js 零改动。

## REQ-001 实现与验证
app.js pw（约 5509）与 em（约 4903）stage 模板：`<div class="pw-lane-rail" style="width:${L.left}px;height:0">` 内、`${rail}` 之前插 `<div class="pw-rail-mask" style="height:${L.H}px"></div>`（em 同构 class="em-rail-mask"）。rail 零高度 sticky 口径不动。验证：node 守卫断言两模板含 rail-mask 子层且 inline height:${L.H}px。

## REQ-002 实现与验证
style.css 约 1413（.pw-lane-name 规则后）新增 `#pw-graph .pw-rail-mask, #em-graph .em-rail-mask { position: absolute; left: 0; top: 0; width: 100%; background: var(--panel); }`。position:absolute 相对 stage（.pw-graph-stage/.em-graph-stage 已 position:relative，1415 行既有规则）；不写 pointer-events → 继承 rail none；不写 z-index → 人名条 DOM 序在后自然盖上。验证：node 守卫断言规则含 position: absolute、background: var(--panel)、width: 100%。

## REQ-003 实现与验证
applyPwZoom（约 5450）/applyEmZoom（约 4832）的 `if (rail)` 块内、rail.style.width 之后加遮罩 height 同步：querySelector('.pw-rail-mask'/'.em-rail-mask') 非空时 `style.height = Math.round(h * z) + 'px'`（h=Number(svg.dataset.h||300) 现变量，与 stage.style.height 同式）。全仓 grep rail-mask 核验无别处重设。验证：node 守卫断言两 zoom 函数接线。

## REQ-004 实现与验证
新增 crates/saobing-app/app/tests/qck316-rail-mask.test.mjs（沿用 qck315-rail-zero-height.test.mjs readFileSync＋字符串/正则守卫口径，夹具全脱敏）。四组断言见 spec REQ-004①-④。全量回归：node --test（/tmp/qck316-node.log）、cargo test --workspace --offline（/tmp/qck316-test.log）、cargo fmt --check（/tmp/qck316-fmt.log）、cargo build --offline exit0（/tmp/qck316-build.log，前端 brotli 重嵌）。

## 影响与回滚
影响面＝实力/情感两地图名栏横滚观感与缩放接线；数据、RPC、后端零触碰；QCK-315 竖滚对齐/横滚钉住、chg032 名栏行距口径保留。回滚：git checkout app.js/style.css＋删守卫测试文件。

## 验证层次
本地 node/cargo/fmt/build 全量（V-001..003 check/record）；V-004 整机装载＋真机目视 required:true——本单不装载（硬闸禁 restart/stop/kill，装载另单空闲门），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。
