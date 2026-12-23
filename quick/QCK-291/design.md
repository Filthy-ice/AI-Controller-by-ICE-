Change: QCK-291
Version: v0.1
Spec-Hash: fcaf2531231b80c04e29ab9618ac2d80d7e4b04c410773b515dc86ede0baeec7

# QCK-291 设计：人物/关系流水线白名单模型口开启本地思考

## 实现方案
仓库 controller（main@35b6d5f）。纯 ChatOpts 传参改动＋1 条守卫单测，不改提示词字面、不改 novel.rs 与 chat_payload。行号按内容锚点定位（简报行号基于 35b6d5f，实施后微漂）。

## REQ-001 实现与验证
prompt_graph.rs semantic_opts()（原 219）之后新增 semantic_opts_think()（think: Some(true), remote_think: Some(true), ..Default::default()）；chat_plain() 之后新增 chat_plain_think()（同参同链，仅 opts 换 semantic_opts_think()）。semantic_opts/chat_plain 本体逐字不动。cast.rs 已 pub use prompt_graph::*，update.rs（use super::*）直接可见。
验证：V-002 守卫断言 think/remote_think 值与基线 is_none。

## REQ-002 实现与验证
8 个落点（简报标题 7 口、条目实列 8 处，按条目全数实施）：
1. update.rs CAST_UPDATE_PROMPT 写章后人物表更新（原 454）：semantic_opts() → semantic_opts_think()。同文件年龄复核（原704）与 PROFILE_FILL_Q（原953）不动。
2. prompt_graph.rs RECONCILE_Q（原798）：chat_plain → chat_plain_think；307/411/1151 三处 chat_plain 不动。
3. refine.rs 原59（REL_REPAIR_Q 关系词修正）与原272（REL_REFINE_Q 关系完善）内联 opts think → Some(true)；原681 补空称呼保持 Some(false)。三口各自独立字面量，无共用辅助，拆辅助不必要（与简报预案不符处以此为准）。
4. relation_audit.rs 原256 逐边核对：think → Some(true)。
5. calls.rs 原702 REL_CLOSURE_Q 与原787 REL_VERIFY_Q：think → Some(true)；原99 fill_calls 不动。
6. relations.rs 原165 候选对补关系：think → Some(true)；原566 非白名单口不动。
7. card_relations.rs 原375 与 scan_core.rs 两口全部不动。
max_tokens 配套：白名单口全为固定值（16384/8192/4096）或本地线性公式（relations.rs (900+len×160).min(3600)，非 novel::budget），cast 生产段无 budget 调用，本单无 budget→budget_think 替换点；relations.rs 该口 3600 上限不含思考额度，截断风险记入未决观察，不改值。
验证：V-002 生产段字面计数静态核对；V-001 回归。

## REQ-003 实现与验证
merge.rs relation_gender_tests 末（「第二层种类互斥口径注入全部关系口」之后）新增 #[test] fn qck291_think_opts_guard()：
- semantic_opts_think().think == Some(true)、remote_think == Some(true)、semantic_opts().think.is_none()（经 super::super::prompt_graph 直调，pub(super) 在 cast 后代可见）。
- 生产段（本地 prod() 截 #[cfg(test)] 之前）字面计数：calls " think: Some(true)"=2 / " think: Some(false)"=1；refine 2/1；relations 1/1；card_relations false=1；update.rs semantic_opts_think()=1；prompt_graph.rs "chat_plain_think(port"=1；scan_core.rs "semantic_opts()"=2。
- 陷阱实录：裸 "think: Some(true)" 会误匹配 remote_think 行（首跑 left=5），断言一律带前导空格。
既有 QCK-279/290 守卫一字不动。测试内无书名人名，全脱敏。
验证：V-002。

## REQ-004 实现与验证
不动 novel.rs/THINK_DEFAULT/chat_payload/提示词字面/机械链。
验证：V-001 cargo test --offline --workspace 0 失败（日志 /tmp/qck291-tests.log，基线 core 417＋app 8，本单 +1 → core 418，flake 重试≤2）；V-003 cargo fmt --all --check 零漂移且 git diff 仅触 7 文件；V-004 cargo build --offline -p saobing-app -p saobing-core -p saobing-cli（服务重启载体 debug 二进制必须先重建）；V-005 cargo build --release --offline（record，附件 /tmp/qck291-build.log）。

## 交付动作（finalize，用户简报授权，非 Verification 闭环）
finalize 脚本 /tmp/qck291-finalize.sh（stepA-E，仿 qck290 结构），日志 /tmp/qck291-finalize.log、报告 /tmp/qck291-final-report.txt。stepB 暂存白名单：crates/saobing-core/src/cast*（7 文件）＋quick/QCK-291/＋tree_hash 漂移重录的历史 VERIFIED 单证据文件（不改旧单 spec/design）。stepC 先 socket novel_job_status busy=false（轮询≤30min，超时记 RESTART_DEFERRED 退出），ss -ltnp 记录 8083/8089 PID（绝不 kill），systemctl --user restart saobing-controller.service（KillMode=process）。stepD 冒烟：__ping__ pong、busy=false、两模型 PID 前后一致且 /proc 在、GUI 窗口（target/debug/saobing-app 非 --service）进程在且 xwininfo IsViewable。stepE 关键数字落报告，末行 FINALIZE_DONE/FAILED。
以 systemd-run --user --unit=qck291-run --collect 挂起执行，确认首行日志即返回。
验证：结果以 /tmp/qck291-finalize.log 与 /tmp/qck291-final-report.txt 落盘回传主会话，不在本单 Verification 内闭环。

## 影响与回滚
影响文件：cast/prompt_graph.rs、cast/update.rs、cast/refine.rs、cast/relation_audit.rs、cast/calls.rs、cast/relations.rs、cast/merge.rs 共 7 个。回滚：git revert 该 commit 即恢复（辅助函数与字面全还原）；运行期如需临时关思考由用户直接回退。

## 验证层次
本地静态守卫＋全量回归＋fmt＋debug/release build＋真机空闲重启冒烟（socket/进程/窗口级，不读业务数据）。开思考后的模型输出质量不在本单判定。
