Change: QCK-302
Version: v0.1
Spec-Hash: bddf216262abae309a7487d6bad6561398a42660b08d646b6ac95829802d71cb

# QCK-302 · Design

## 实现方案
仓库 controller@main（基线 8a2f772）。只改 crates/saobing-app/app/app.js，新增 crates/saobing-app/app/tests/qck302-logic.test.mjs。不触碰 Rust 侧与 RPC。

## REQ-001 实现与验证
在「人物表编辑状态」声明区（app.js:547 castFile 旁）新增 `let castBook = '';`。loadNovelCastTab（app.js:3497）解析出 bk 后三支同步：同书保留改动分支与 await loadCastFile(cf) 成功后置 castBook=bk；无表清空分支置 castBook=''。验证：V-001 静态证据（node --check＋源码定位＋单测/回归日志）。

## REQ-002 实现与验证
app.js 新增 `// BEGIN-QCK302-LOGIC`/`// END-QCK302-LOGIC` 纯逻辑标记块：needCastReload(castFile, castBook, curBook) => !castFile || castBook !== curBook。nv 子标签 handler（app.js:887-889）：cast 维持直接 loadNovelCastTab()；fac/items 改为 castFile 非空且 !needCastReload(castFile, castBook, activeBook()) 才走 renderFactionEditors()/renderItemsEditors()，否则 loadNovelCastTab()。验证：V-001 含 node --test 真值表断言。

## REQ-003 实现与验证
openBookDetail 的 loadNovelDetail().then 回调（app.js:2479-2483）：改为对 [data-pane="nv"][data-val=cast|fac|items] 三个 pane querySelector，任一不含 hidden 即 pendingCastBook=name; loadNovelCastTab()。activeBook()（:2456）为 curBook/listSelBook 口径，不动。验证：V-001 静态证据。

## REQ-004 实现与验证
tests/qck302-logic.test.mjs 用 chg013-logic.test.mjs 同款标记块提取法加载 needCastReload，断言：同书有表→false；异书→true；无表→true。验证：node --test 通过并入 V-001 日志。

## 影响与回滚
影响文件：crates/saobing-app/app/app.js、crates/saobing-app/app/tests/qck302-logic.test.mjs。兼容性：纯前端行为收紧（多重载一次不劣化）；回滚＝git revert 本票 commit。无配置/数据影响。

## 验证层次
本地静态（node --check）、node:test 脱敏单测、cargo test --offline --workspace 全量回归；人工装载核验等重启窗口，不在本票必需证据内。无外部授权需求。
