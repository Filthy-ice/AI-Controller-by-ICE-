# QCK-291 · 人物关系流水线模型口开启本地模型思考think

## 原始意图与来源
用户确认在人物/关系流水线的关键模型口开启本地模型思考（2026-12-23，脱敏简报）。用户授权原话：「可以按照这个来。先开启一次试试。」——即按白名单开思考、其余口保持关闭、先跑一轮观察。现状：cast 模块所有语义口的 ChatOpts 要么只带 remote_think: Some(true)（semantic_opts 基线，think 为 None→THINK_DEFAULT=false），要么显式 think: Some(false)；本地模型一律不思考（novel.rs chat_payload 按 on 才给 basalt reasoning_effort=high／qwen4 enable_thinking=true）。

## 目标与非目标
目标一：新增 semantic_opts_think()（think: Some(true) + remote_think: Some(true)）与 chat_plain_think() 两个辅助（prompt_graph.rs），semantic_opts() 与 chat_plain() 本体逐字不动。
目标二：仅白名单模型口开本地思考，共 8 个调用落点（简报标题写「7 口」，条目实际列举 8 处，按条目全数实施）：update.rs CAST_UPDATE_PROMPT 写章后人物表更新（经 semantic_opts_think）、prompt_graph.rs RECONCILE_Q 对账（经 chat_plain_think）、refine.rs 关系词修正与 REL_REFINE_Q 关系完善两口、relation_audit.rs 逐边核对、calls.rs REL_CLOSURE_Q 闭口与 REL_VERIFY_Q 核对提议两口、relations.rs 候选对补关系（max_tok 动态计算处）。
目标三：其余口一律保持关：update.rs 年龄复核与 PROFILE_FILL_Q、prompt_graph.rs chat_plain 其余三调用（307/411/1151 原行号）、refine.rs 补空称呼、calls.rs fill_calls 补空称呼、relations.rs 非白名单口、card_relations.rs CARD_REL_Q、scan_core.rs 两口。
目标四：merge.rs 新增守卫单测 qck291_think_opts_guard；既有 QCK-279/290 守卫一字不动。
非目标：不改 ChatOpts 结构与 THINK_DEFAULT；不改 chat_payload 引擎参数逻辑；不动任何 max_tokens 取值（白名单口无 novel::budget 计算，全为固定值或本地线性公式，budget_think 配套在本单实际为空操作）；不改任何提示词字面；不动 remote_think；不读任何小说正文/人物卡/关系数据；外部副作用（commit/push/服务重启）按用户本轮简报授权执行。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | ChatOpts.think/remote_think 均 Option<bool>（novel.rs:226-232），THINK_DEFAULT=false（novel.rs:44）；think=on 时 basalt 走 reasoning_effort=high、gguf qwen4 走 enable_thinking+reasoning_effort（novel.rs:1111-1140） | 本机源码 main@35b6d5f 2026-12-23 |
| FACT | semantic_opts()（prompt_graph.rs:219）只有 remote_think: Some(true)，think 落 None；使用方 scan_core.rs:569/1093、update.rs:454/704/953、prompt_graph.rs chat_plain 内部 | grep 本机源码 2026-12-23 |
| FACT | refine.rs 三处 opts、calls.rs 三处、relations.rs 两处、relation_audit.rs 一处、card_relations.rs 一处均为各自内联 ChatOpts 字面量，无共用辅助，拆辅助为不必要 | 本机源码 2026-12-23 |
| FACT | 白名单 8 口的 max_tokens 均为固定值（16384/8192/4096）或本地线性公式（relations.rs:164 (900+len×160).min(3600)），cast 模块生产段无 novel::budget 调用 | grep budget 本机源码 2026-12-23 |
| HYPOTHESIS | "think: Some(true)" 字面会误匹配 remote_think 行，守卫断言一律用带前导空格的 " think: Some(true)"/" think: Some(false)" | 本轮守卫首跑实测（left=5）已坐实 |

## 行为与验收
### REQ-001: 新增思考辅助
prompt_graph.rs SHALL 新增 pub(super) fn semantic_opts_think() -> novel::ChatOpts { think: Some(true), remote_think: Some(true), ..Default::default() } 与 pub(super) fn chat_plain_think(...)（与 chat_plain 同参同链，仅 opts 换 semantic_opts_think()）。semantic_opts()/chat_plain() 本体 SHALL 逐字不动。

### REQ-002: 白名单口开思考
update.rs 写章后人物表更新口 SHALL 改调 semantic_opts_think()；prompt_graph.rs RECONCILE_Q 口 SHALL 改调 chat_plain_think()；refine.rs 两口、relation_audit.rs 逐边核对、calls.rs REL_CLOSURE_Q/REL_VERIFY_Q、relations.rs 候选对补关系 SHALL 将内联 opts 的 think 改为 Some(true)，remote_think 保持 Some(true)。其余所有模型口 SHALL 保持现状（think 关：false 或 None）。

### REQ-003: 守卫单测
merge.rs relation_gender_tests 内 SHALL 新增 #[test] fn qck291_think_opts_guard()：断言 semantic_opts_think().think == Some(true) 且 remote_think == Some(true)、semantic_opts().think.is_none()；并按生产段字面分布静态核对开/关落点计数（calls 开2关1、refine 开2关1、relations 开1关1、card_relations 关1、update.rs semantic_opts_think() 恰好1、prompt_graph.rs chat_plain_think(port 恰好1、scan_core.rs semantic_opts() 恰好2）。既有 QCK-279/290 守卫 SHALL 一字不动。测试数据全脱敏。

### REQ-004: 回归与不变式
cargo fmt --all 后 git diff 无格式漂移（改动仅限 prompt_graph/update/refine/relation_audit/calls/relations/merge 七文件）；cargo test --offline --workspace SHALL 0 失败（基线 core 417＋app 8，本单新增 1 条守卫允许总数 +1；已知 flake opencode::tests::清会话 Text file busy 可重试≤2）；cargo build --offline（debug，服务重启载体）与 cargo build --release --offline 通过（release 日志 /tmp/qck291-build.log）。不动 novel.rs、不改运行时逻辑与提示词字面。

## 交付动作（用户简报授权，非行为需求）
finalize 脚本按 stepA-E：validate 绿→commit（trailer CHANGE-ID: QCK-291@v0.1 与 Spec-SHA256）+push origin main→socket 确认 busy=false（轮询≤30min）→记录 8083/8089 模型 PID→systemctl --user restart saobing-controller.service（KillMode=process 不杀模型）→冒烟（ping/pong、busy=false、模型 PID 前后一致、GUI 窗口 IsViewable）→报告落 /tmp/qck291-final-report.txt，末行 FINALIZE_DONE/FAILED。结果以 /tmp 落盘文件回传主会话，不在本单 Verification 内闭环。

## 未决问题
无。开思考后的实际净化效果与耗时/截断风险（relations.rs max_tok 上限 3600 不含思考额度）依赖真机后续观察，不在本单判定。

## 允许动作与停止条件
批准仅允许：上述 7 个源文件改动＋1 条守卫单测、跑 fmt/test/build、tree_hash 漂移的历史 VERIFIED 单证据按合规路径重录（不改旧单 spec/design 业务契约）、stepB commit/push、stepC 空闲重启、stepD 冒烟。发现某落点现状与本 Spec 不符（如行号漂移、共用辅助），以源码实际为准实施并在回报说明；绝不 kill 8083/8089 模型进程；busy=true 超 30 分钟则跳过重启并记 WAIT_IDLE；不读任何书稿正文/人物卡/关系数据、不打印 API key/env 值。

## 时间估算
开发：0.5 小时（2 辅助＋8 落点＋1 守卫）。验证：cargo test --workspace 约 3-6 分钟＋fmt＋debug/release build。外部等待：busy 轮询最多 30 分钟。
