Change: QCK-317
Version: v0.1
Spec-Hash: cc350b9d9c04507cf86733c342870863f2f891f273d4aa222ffe3d583d181e54

# QCK-317 · Design

## 实现方案
单仓 controller（本仓库），branch main，纯前端：style.css 一处文件四处改动（:root/浅色根新增 --map-rail；遮罩与人名条两规则换色；#pw-graph/#em-graph 两规则 padding 归零左右）＋守卫测试（更新 qck316 一处断言＋新增 qck317）。app.js 零改动。根因：--panel 暗主题半透明致横滚残影＋容器左右内边距露缝。后端 Rust、index.html、dialog.js 零触碰。

## REQ-001 实现与验证
style.css :root 块（1-18）内 --warn 行后加 `--map-rail: #0e1728;`；html[data-theme="light"] 块（695-702）内加 `--map-rail: #ffffff;`（沿用该块多变量同行书写风格亦可，独立声明更利守卫）。验证：node 守卫正则断言两根块内各含对应不透明 hex 声明。

## REQ-002 实现与验证
style.css:1414 遮罩规则、style.css:1415 人名条规则的 `background: var(--panel)` → `background: var(--map-rail)`，仅替换该声明值，其余声明字符不动。验证：node 守卫断言两规则体含 background: var(--map-rail) 且不含 var(--panel)。

## REQ-003 实现与验证
style.css:1340 #em-graph、1364 #pw-graph 规则内 `padding: 8px 10px` → `padding: 8px 0`，其余声明不动（flex/overflow/border/background 等）。验证：node 守卫断言两规则含 padding: 8px 0 且不含 padding: 8px 10px；同仓 #tl-graph 等其他容器 padding 不在本票范围不动。

## REQ-004 实现与验证
① tests/qck316-rail-mask.test.mjs REQ-002 断言 `background: var\(--panel\)` → `var\(--map-rail\)`（消息同步）。② 新增 tests/qck317-rail-solid.test.mjs：readFileSync style.css/app.js 源码机械断言四组（--map-rail 双主题、两规则换色、两容器贴边、QCK-315/316 不回归：rail height:0 两处、sticky 无 top:、遮罩 inline height:${L.H}px 两模板＋两 zoom mask.style.height 恰两处、表容器 flex: 0 0 auto＋max-height: 40vh）。全量回归：node --test tests/*.test.mjs（/tmp/qck317-node.log）、cargo test --workspace --offline（/tmp/qck317-test.log）、cargo fmt --check（/tmp/qck317-fmt.log）、cargo build --offline exit0（/tmp/qck317-build.log，brotli 重嵌记 mtime）。

## 影响与回滚
影响面＝实力/情感两地图名栏横滚观感与地图容器左右留白；数据、RPC、后端、app.js 零触碰；QCK-315 竖滚对齐/横滚钉住、QCK-316 遮罩结构、表容器限幅口径保留。回滚：git checkout style.css＋两守卫测试文件。

## 验证层次
本地 node/cargo/fmt/build 全量（V-001..003 check/record）；V-004 整机装载＋真机目视 required:true——本单不装载（硬闸禁 restart/stop/kill，装载另单空闲门），账本收口至 V-001..003，V-004 未录前 ledger 留 IMPLEMENTING 如实回报。
