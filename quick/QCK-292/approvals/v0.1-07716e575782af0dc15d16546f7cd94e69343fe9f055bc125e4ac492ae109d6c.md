# QCK-292 · 人物关系流水线开思考模型口补思考token额度防截断

## 原始意图与来源
QCK-291 已把人物/关系流水线 8 个白名单模型口开启本地思考（think=Some(true)），但其中多口的 max_tokens 未预留思考额度，本地思考 token 计入 max_tokens（novel.rs budget_think 口径：think 时加 THINK_TOKENS=4096，crates/saobing-core/src/novel.rs:30、399-412），正文输出会被思考挤占截断。本单为该口径的缺陷修复。用户授权沿用 QCK-291 原话：「可以按照这个来。先开启一次试试。」（2026-12-23 脱敏简报；本单即"开思考后须保证不截断"的配套修复）。

## 目标与非目标
目标一：calls.rs REL_CLOSURE_Q 闭口（现 8192）提至 12288（8192+4096 思考额度）；REL_VERIFY_Q 核对提议口（现 4096）提至 8192。
目标二：relations.rs 候选对补关系口（REL_FILL_Q）动态公式整体加思考额度：`(900 + chunk.len() as u64 * 160).min(3600)` → `(900 + chunk.len() as u64 * 160).min(3600) + novel::THINK_TOKENS`（THINK_TOKENS 为 pub const，直接引用常量不写字面量）。
目标三：refine.rs 关系修正与 REL_REFINE_Q 关系完善两口（现各 8192）提至 12288。
目标四：merge.rs 新增守卫单测 qck292_think_budget_guard；既有 QCK-279/290/291 守卫一字不动。
非目标：不动 relation_audit.rs（16384）、update.rs 写章更新口（16384）、prompt_graph.rs RECONCILE_Q（16384）——三口额度已含余量；不动任何 think 关闭的口（calls.rs fill_calls 16384、relations.rs 非白名单两口 1024、refine.rs 补空称呼 .min(8192)、card_relations.rs CARD_REL_Q、scan_core.rs 两口、update.rs 年龄复核/PROFILE_FILL_Q）；不改 think 开关本身；不改 novel.rs / THINK_TOKENS / budget 逻辑；不改任何提示词字面；不读任何小说正文/人物卡/关系数据；外部副作用（commit/push/服务重启）按用户本轮简报授权执行。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | novel.rs:30 `pub const THINK_TOKENS: u64 = 4096`；budget_think（399-412）think 时 base+THINK_TOKENS——本地思考 token 计入 max_tokens，额度不补则正文被截断 | 本机源码 main@493fcc7 2026-12-24 |
| FACT | calls.rs 生产段字面：REL_CLOSURE_Q 口 chat_opt 第4参 ` 8192,`（原707）、REL_VERIFY_Q 口 ` 4096,`（原793）、fill_calls ` 16384,`（原104），各恰 1 次 | grep 本机源码 2026-12-24 |
| FACT | relations.rs 生产段：max_tok 公式 `(900 + chunk.len() as u64 * 160).min(3600)`（原164）1 次；非白名单两口 ` 1024,`（原571/617）2 次 | grep 本机源码 2026-12-24 |
| FACT | refine.rs 生产段：` 8192,` 2 次（REL_REPAIR_Q 原87、REL_REFINE_Q 原277）、`.min(8192)` 1 次（补空称呼原731，不动） | grep 本机源码 2026-12-24 |
| HYPOTHESIS | 裸字面 "8192" 会同时匹配上下文与注释，守卫断言一律带前后界（" 8192," / ".min(8192)"）；"12288" 不含子串 "8192" 已由字典序坐实 | 本机 grep 实测 2026-12-24 |

## 行为与验收
### REQ-001: calls.rs 两口额度
calls.rs 生产段 REL_CLOSURE_Q 闭口 chat_opt 调用 max_tokens SHALL 由 ` 8192,` 改为 ` 12288,`；REL_VERIFY_Q 核对提议口 SHALL 由 ` 4096,` 改为 ` 8192,`。fill_calls ` 16384,` SHALL 不变。

### REQ-002: relations.rs 公式
relations.rs 生产段 REL_FILL_Q max_tok SHALL 改为 `(900 + chunk.len() as u64 * 160).min(3600) + novel::THINK_TOKENS`（动态部分封顶后再整体加思考额度）。两处 ` 1024,` 口 SHALL 不变。

### REQ-003: refine.rs 两口额度
refine.rs 生产段 REL_REPAIR_Q 与 REL_REFINE_Q 两口 chat_opt max_tokens SHALL 由 ` 8192,` 改为 ` 12288,`（共 2 处）；补空称呼 `.min(8192)` SHALL 不变。

### REQ-004: 守卫单测与回归
merge.rs relation_gender_tests 内 SHALL 新增 #[test] fn qck292_think_budget_guard()：用 include_str! 只检生产段（#[cfg(test)] 之前）字面计数——calls.rs " 12288,"=1、" 8192,"=1、" 4096,"=0、" 16384,"=1；relations.rs ".min(3600) + novel::THINK_TOKENS"=1、" 1024,"=2；refine.rs " 12288,"=2、" 8192,"=0、".min(8192)"=1；relation_audit.rs " 16384," 计数与 QCK-291 后基线一致（不动口）。断言风格照抄 qck291 守卫（带前导空格防误匹配）。既有 QCK-279/290/291 守卫 SHALL 一字不动。测试数据全脱敏。
回归：cargo fmt --all 零漂移（改动仅限 calls/relations/refine/merge 四文件）；cargo test --offline --workspace SHALL 0 失败（基线 core 418＋app 8，本单新增 1 条守卫允许总数 +1；已知 flake opencode::tests::清会话 Text file busy 可重试≤2）；cargo build --offline（debug，服务重启载体）与 cargo build --release --offline 通过（日志 /tmp/qck292-build.log）。

## 交付动作（用户简报授权，非行为需求）
finalize 脚本 /tmp/qck292-finalize.sh（stepA0-E，仿 qck291b 结构），日志 /tmp/qck292-finalize.log、报告 /tmp/qck292-final-report.txt。stepA0：本单代码改动使历史 VERIFIED 单 tree_hash 再漂移，用 /tmp/qck290_refresh.py 批量重录全部过期证据（不改旧单 spec/design；PATH 须含 cargo/rg/node）。stepA：fmt 零漂移 + ./sdd validate --offline 全绿。stepB：git add（代码四文件＋quick/QCK-292＋重录证据），commit trailer CHANGE-ID: QCK-292@v0.1 与 Spec-SHA256，push origin main。stepC：socket novel_job_status busy=false（轮询≤30min）→ ss -ltnp 记 8083/8089 模型 PID（绝不 kill）→ 确认 debug 产物新于 HEAD 代码 → systemctl --user restart saobing-controller.service → 起 GUI → 服务活、模型 PID 不变。stepD：冒烟 __ping__=pong、busy=false、模型 PID 前后一致、GUI 窗口 IsViewable。stepE：报告末行 FINALIZE_DONE/FAILED。以 systemd-run --user --unit=qck292-run --collect 挂起执行（PATH 含 $HOME/.cargo/bin、/usr/bin、node bin），确认首行日志即返回。结果以 /tmp 落盘文件回传主会话，不在本单 Verification 内闭环。

## 未决问题
无。加额度后思考+正文是否仍够、以及耗时上升，依赖真机后续观察，不在本单判定。

## 允许动作与停止条件
批准仅允许：上述 3 个源文件 token 字面改动＋1 条守卫单测、跑 fmt/test/build、tree_hash 漂移的历史 VERIFIED 单证据按合规路径重录（不改旧单 spec/design 业务契约）、stepB commit/push、stepC 空闲重启、stepD 冒烟。发现某落点现状与本 Spec 不符（行号漂移、字面不同）以源码实际为准实施并在回报说明；绝不 kill 8083/8089 模型进程；busy=true 超 30 分钟则跳过重启并记 WAIT_IDLE；不读任何书稿正文/人物卡/关系数据、不打印 API key/env 值。

## 时间估算
开发：0.3 小时（5 处字面＋1 守卫）。验证：cargo test --workspace 约 3-6 分钟＋fmt＋debug/release build。外部等待：busy 轮询最多 30 分钟。
