# QCK-314 工坊人物表工具栏清理：文笔库入口归位＋提取图标守卫

## 背景
用户 2026-12-27 报缺陷：「给这本书提取人物表按钮，好像丢失了原来的图标，无论是置灰还是亮起，里面都是空的」＋「这一块的按钮很混乱，怎么还有文笔库相关的？文笔库之前不是已经解耦了吗」。
核清：工坊人物表工具栏（index.html data-cast 区）混挂 bwho/bwhoall/fitbackfill/review 四个文笔库操作（BTN_META 说明均「动文笔库自己那份，不影响小说工坊这份」＝误挂）。文笔库独立页（data-st）已有 review/bfit 入口，但 bwho/bwhoall 无归位入口。cast:scan 图标：当前源码 BTN_META['cast:scan']→ICONS.cast（有效双人 svg）、applyIconButtons 选择器含 button[data-cast]、key 循环含 'cast'——源码看不出空图标缺陷；运行 GUI 为旧编译期嵌入，图标显现随下次装载生效（本票不装载）。

## 需求
### REQ-001: 工坊人物表工具栏删除文笔库按钮
index.html data-cast 工具栏删 data-cast="bwho"/"bwhoall"/"fitbackfill"/"review" 四按钮整行；工坊表只留 scan/rescan/snap/snapback/revert/dir/kill 等工坊操作。app.js BTN_META 删 'cast:bwho'/'cast:bwhoall'/'cast:fitbackfill'/'cast:review' 四条；onCastAct 删对应四分支。后端 RPC 一字不动。
### REQ-002: bwho/bwhoall 归位文笔库独立页
index.html 文笔库页工具栏（data-st，现有 review/bfit 处）增 data-st="bwho"＋data-st="bwhoall" 两按钮（btn-ghost 渐进增强，图标化由 applyIconButtons 启动时完成，守 data-tip+title+aria-label 约定由 BTN_META 提供）。app.js BTN_META 增 'st:bwho'/'st:bwhoall'（复用 bwho/bwhoall 图标与文案）。onStyleAct（文笔库页动作分发，data-st 接线处）接 bwho/bwhoall 两分支：调与原 onCastAct 完全相同的后端 RPC（style_job kind=backfill_who，bwho 带 book＝工坊当前表的书路径（castObj.book，未装载表时为空串＝全库，同原后端 filter 口径），bwhoall 不带 book），确认框文案逐字不变。
### REQ-003: cast:scan 图标守卫＋全量回归
新增 node 脱敏守卫（夹具只用 人物甲/势力甲/测试书甲，禁真实书名人名）：①index.html 工坊 data-cast 区无 bwho/bwhoall/fitbackfill/review，保留 scan/rescan/snap/snapback/revert/dir/kill；②文笔库页有 data-st="bwho"/"bwhoall"/"review"/"bfit"；③BTN_META 无 cast 侧四条残留、有 st:bwho/st:bwhoall 且图标键为 bwho/bwhoall；④BTN_META['cast:scan'] 首元素==='cast' 且 ICONS.cast 非空含 <svg；⑤applyIconButtons 选择器含 button[data-cast] 且 key 循环含 'cast'；⑥onCastAct 体内无 bwho/bwhoall/fitbackfill/review 分支、onStyleAct 体内 bwho/bwhoall 分支调 style_job backfill_who。回归：cargo build --offline exit0＋cargo test --workspace 全绿＋cargo fmt --check 零漂移＋node --test app/tests 全绿。

## 验收
V-001 cargo build --offline 通过（exit0），输出落 /tmp/qck314-build.log。
V-002 cargo test --workspace 全绿＋cargo fmt --check 零漂移，输出落 /tmp/qck314-test.log、/tmp/qck314-fmt.log。
V-003 node --test 全绿（含新守卫 qck314-cast-toolbar.test.mjs），且 git diff 范围仅 index.html/app.js＋守卫测试文件＋账本，后端 Rust（crates/saobing-core、crates/saobing-app/src）与 dialog.js 零改动（diff 直证），输出落 /tmp/qck314-node.log。
V-004 整机装载＋真机目视（scan 图标显现＋工具栏整洁）——**冻结**：用户导入任务在跑，禁 restart/stop/kill 任何进程；required:false，待空闲门另录，本票收口留 IMPLEMENTING。

## 风险
risk_assessment: 全部 false（单仓前端入口迁移、后端 RPC 零改动、可逆、无外部副作用；V-004 装载冻结不做）。
