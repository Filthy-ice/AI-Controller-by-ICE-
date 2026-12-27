Change: QCK-314
Version: v0.1
Spec-Hash: f14f98304d8621d22de735910f30f4ec098262f31b1b897be8ee839118f3706a

# QCK-314 · Design

## 实现方案
单仓 controller（本仓库），branch main。纯前端入口迁移＋守卫：工坊人物表工具栏（index.html data-cast 区）删 bwho/bwhoall/fitbackfill/review 四个文笔库按钮；BTN_META 删 cast 侧四条；onCastAct 删对应四分支。bwho/bwhoall 归位文笔库独立页（data-st 区，review/bfit 已在）：index.html 增两按钮（btn-ghost 静态渐进增强，applyIconButtons 启动图标化）、BTN_META 增 st:bwho/st:bwhoall（复用 bwho/bwhoall 图标与文案）、onStyleAct 接两分支调同款 style_job kind=backfill_who RPC（bwho 带 book＝castObj.book 原样迁移，未装载工坊表时为空串＝后端按全库处理，与原空串口径一致；确认框文案逐字搬移）。后端 RPC（saobing-app/src、saobing-core）与 dialog.js 零改动。cast:scan 图标经源码核验无缺陷（BTN_META['cast:scan']→ICONS.cast 有效 svg、applyIconButtons 已覆盖 data-cast），运行 GUI 为旧编译期嵌入，显现随下次装载；本票只加 node 守卫防回归。

## REQ-001 实现与验证
index.html 删 data-cast="bwho"/"bwhoall"/"fitbackfill"/"review" 四行；app.js BTN_META 删 'cast:bwho'/'cast:bwhoall'/'cast:fitbackfill'/'cast:review'；onCastAct 删四分支（bwhoall/fitbackfill 在 castFile 守卫前段、bwho/review 在后段，逐分支删除不动其余）。验证：node 守卫断言 html 无这四值 data-cast 钮、BTN_META 无四条、onCastAct 函数体无四分支字符串；工坊钮 scan/rescan/snap/snapback/revert/dir/kill 保留。

## REQ-002 实现与验证
index.html 文笔库工具栏（data-st="bfit" 之后）增 `<button class="btn-ghost" data-st="bwho">补在场人物（这本）</button>` 与 data-st="bwhoall"；BTN_META 在 'st:bfit' 后增 'st:bwho': ['bwho', ...]、'st:bwhoall': ['bwhoall', ...]（图标键与文案沿用原 cast 条目）；onStyleAct 在 bfit 分支后增 bwho/bwhoall 两分支，call 逻辑自原 onCastAct 逐字迁移（style_job backfill_who，bwho args {dry:false, book}、bwhoall {dry:false}，book＝castObj?.book || ''），成功后 toast＋checkStyleJob()。验证：node 守卫断言两钮在、BTN_META 两条图标键正确、onStyleAct 体内分支调 backfill_who、确认框文案含原文关键句；review/bfit 不重复加。

## REQ-003 实现与验证
新增 app/tests/qck314-cast-toolbar.test.mjs（全脱敏，夹具只用 人物甲/势力甲/测试书甲 类措辞）：六组断言（见 spec REQ-003①-⑥）。cast:scan 图标守卫：BTN_META['cast:scan'][0]==='cast'、ICONS.cast 含 <svg、applyIconButtons 选择器含 button[data-cast]、key 数组含 'cast'。全量回归：cargo build --offline、cargo test --offline --workspace、cargo fmt --check、node --test app/tests 全绿落 /tmp/qck314-{build,test,fmt,node}.log；git diff --name-only 核验后端 Rust 与 dialog.js 零触碰。

## 影响与回滚
影响面＝工坊人物表工具栏按钮集合＋文笔库工具栏按钮集合＋两处动作分发；后端 RPC 与业务行为零变化，功能不丢（bwho/bwhoall 迁入口）。回滚：git checkout 本票触碰两前端文件＋删守卫测试文件。

## 验证层次
本地 build/test/fmt/node 全量（V-001..V-003 record）；V-004 整机装载＋真机目视 **冻结** required:false——用户导入任务在跑，禁 restart/stop/kill；票收口留 IMPLEMENTING，装载待空闲门另录。
