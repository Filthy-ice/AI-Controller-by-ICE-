Change: QCK-309
Version: v0.1
Spec-Hash: 04a819dac9c39abc4b6daf50ea194707360f61ca038aa633db255b9bbb77f6eb

# QCK-309 · Design

## 实现方案
单仓 controller（本仓库），branch main。根因（主会话已直证）：index.html:7-38 内联 <style> 使 Tauri v2 codegen 向 CSP style-src 注入 nonce，nonce 存在时 'unsafe-inline' 失效，全部经 innerHTML 写入的 inline style 属性被拦。修复＝把该块内容逐字外移至 style.css 末尾、index.html 删除 <style> 元素（含标签）。改动业务文件仅 crates/saobing-app/app/index.html 与 crates/saobing-app/app/style.css；新增测试 crates/saobing-app/app/tests/csp-inline-style.test.mjs；既有 chg023-emotion-map.test.mjs 内联样式守卫一处最小同步（源改 cssSrc、断言外移块锚点）。不碰 app.js/dialog.js/任何 crates/*.rs/tauri.conf.json（CHG-024 后端派正在改 crates/*，本单零交集）。

## REQ-001 实现与验证
index.html 删除原 7-38 行（<style>…</style> 含标签）；块内 8-37 行共 30 行逐字节移至 style.css 末尾（追加前空一行）。验证：diff <(git show HEAD:index.html | sed -n '8,37p') <(tail -30 style.css) 零差异（VERBATIM-OK）；node 守卫断言 index.html 不含 `<style`。

## REQ-002 实现与验证
style.css 末尾外移块保留全部 30 条规则（#em-graph .em-* 卡片/轴/锁标、#em-table .em-seq/.em-rowbtns/.em-state、#em-graph 容器 var(--panel) 底色、#em-table th.col-fixed），选择器与声明一字未动。验证：守卫断言 style.css 含 CHG-023 注释锚点、#em-graph 与 #em-table 规则各至少一条、首尾锚点规则存在。

## REQ-003 实现与验证
新增 app/tests/csp-inline-style.test.mjs 三支源码守卫：G1 index.html 不含 `<style` 且无残留 `</style>`；G2 不含无 src 的 `<script>`（正则 `<script(?![^>]*src=)`，现文件仅 :652/:653 两带-src script）；G3 style.css 外移锚点选择器齐备。既有 chg023「内联样式」守卫同步为读 style.css 外移块（否则断言与 G1 矛盾）。跑法：cd crates/saobing-app/app && node --test tests/*.test.mjs。

## REQ-004 实现与验证
tauri.conf.json、app.js、dialog.js、crates/*.rs 零改动（本单 git diff 仅 index.html/style.css/tests/quick 账本）。机制恢复依赖：HTML 无内联 style → Tauri codegen 不再注入 style nonce → CSP style-src 'unsafe-inline' 重新生效 → 全部 inline style 属性放行。不做逐点 CSSOM 改写。整机装载复验（V-004）留待 CHG-024 后端派收口后的 rebuild 单，不在本票。

## 影响与回滚
仅影响前端静态资源组织：样式从 HTML 内联改外链，级联位置由 head 内联变为 style.css 末尾（原块选择器均带 #em-graph/#em-table 作用域前缀；实测唯一重叠为 `#em-table .em-rowbtns` 与 style.css:1046 逐字相同的重复规则，同特异度同声明，级联结果等价）。回滚：git revert 本票两文件改动即可，无数据/配置迁移。

## 验证层次
本地 node --test（基线 94＋本票 3＝97）；cargo 由 CHG-024 后端派统一跑（target 锁占用，本单禁跑）。无 Mock/跨仓/沙箱需求；真机 rebuild＋装载复验另开串行单。
