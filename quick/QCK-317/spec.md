# QCK-317 · 名栏遮罩改不透明语义色＋地图容器左右贴边消缝

## 背景
用户 2026-12-27 第三张截图报（QCK-316 装载后残留）：横滚时名栏遮罩半透明，节点文字透残影；地图左缘还有一条缝。
核清（主会话只读定位＋截图确认）：
1. QCK-316 遮罩与人名条底色用 var(--panel)，暗主题为 rgba(13, 21, 40, 0.72) 半透明（style.css:4），--panel-2 暗亦 0.85 半透明（:5），仓库内无现成不透明面板语义色可用 → 横滚滑入名栏槽的节点/章轴文字透过遮罩留下残影。
2. #pw-graph/#em-graph 容器 padding: 8px 10px（style.css:1364/1340），左内边距 10px 区在横滚时露出 svg 内容，形成名栏左侧一条缝。

## 需求
### REQ-001: 新不透明语义色 --map-rail（双主题）
style.css :root 块（1-18 行内）新增 `--map-rail: #0e1728;`（不透明暗面板实底）；浅色根 html[data-theme="light"] 块（695-702 行内）新增 `--map-rail: #ffffff;`。业务口径：名栏遮罩/人名条使用与主题自适应的不透明实底色，不再借用半透明 --panel。
### REQ-002: 遮罩与人名条改挂 --map-rail
style.css:1414 遮罩规则 `#pw-graph .pw-rail-mask, #em-graph .em-rail-mask` 的 background: var(--panel) → var(--map-rail)；style.css:1415 人名条规则 `#pw-graph .pw-lane-name, #em-graph .em-lane-name` 的 background: var(--panel) → var(--map-rail)（人名与遮罩同色无缝）。其余声明（position/width/字号/行高等）一律不动。业务口径：名栏整幅不透明实底，横滚零残影；人名条与遮罩同色无接缝。
### REQ-003: 地图容器左右贴边消缝
style.css:1340 #em-graph 与 style.css:1364 #pw-graph 规则的 padding: 8px 10px → padding: 8px 0（上下 8px 保留，左右内边距归零贴边）。其余声明（flex/height/min-height/overflow/margin/border/border-radius/background/cursor/user-select）不动。业务口径：横滚时左缘无露缝带；容器弹性链与 overflow 滚动口径不回归。
### REQ-004: 守卫更新＋新守卫＋全量回归
① 更新 tests/qck316-rail-mask.test.mjs 中遮罩 background 断言 var(--panel) → var(--map-rail)（口径演进，本票注明）。② 新增 tests/qck317-rail-solid.test.mjs（沿用 qck316 源码守卫口径，夹具零真实书名人名）：:root 含 --map-rail: #0e1728 且浅色根含 --map-rail: #ffffff；遮罩与人名条两规则 background: var(--map-rail)；#pw-graph/#em-graph 规则含 padding: 8px 0；不回归断言（app.js 两 rail 模板 height:0、名栏 sticky 规则无 top:、遮罩 inline height:${L.H}px 两模板＋两 zoom 同步 mask.style.height、表容器 flex: 0 0 auto＋max-height: 40vh）。回归：node --test 全绿＋cargo test --workspace --offline 全绿＋cargo fmt --check 零漂移＋cargo build --offline exit0（前端 brotli 重嵌）。

## 验收
V-001 node --test tests/*.test.mjs 全绿（含更新后 qck316 守卫与新守卫 qck317-rail-solid，老守卫零回归），输出落 /tmp/qck317-node.log。
V-002 cargo test --workspace --offline 全绿（记 passed/failed/ignored），输出落 /tmp/qck317-test.log；cargo build --offline exit0（brotli 重嵌，记二进制 mtime＞源文件 mtime），输出落 /tmp/qck317-build.log。
V-003 cargo fmt --check 零漂移，输出落 /tmp/qck317-fmt.log。
V-004 整机装载＋真机目视（横滚名栏不透节点/章轴残影、左缘无露缝、人名与遮罩同色无缝、浅色实底自适应；竖滚对齐/横滚钉住/表禁压缩不回归）——required:true：本单不装载（硬闸禁 restart/stop/kill，装载另单空闲门），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。

## 风险
risk_assessment: 全部 false（单仓前端一样式文件改两语义变量＋三处声明值＋守卫测试，纯可逆、无 RPC/后端/数据/权限/外部写触碰；V-004 装载不在本单执行）。
