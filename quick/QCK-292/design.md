Change: QCK-292
Version: v0.1
Spec-Hash: 07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

# QCK-292 设计：开思考模型口补思考 token 额度

## 实现方案
仓库 controller（main@493fcc7）。纯 max_tokens 字面/公式改动＋1 条守卫单测，不动 novel.rs、不改 think 开关、不改提示词字面。行号按内容锚点定位（简报行号基于 493fcc7，relations.rs 实为原164非169，微漂以内容为准）。截断机理：本地思考 token 计入 max_tokens（novel.rs:30 pub const THINK_TOKENS: u64 = 4096，budget_think 405-412 在 think 时加 4096 额度），QCK-291 开口而未加额度的口正文会被挤掉。

## REQ-001 实现与验证
calls.rs 两处 chat_opt 第4参：REL_CLOSURE_Q 口（原707）` 8192,` → ` 12288,`；REL_VERIFY_Q 口（原793）` 4096,` → ` 8192,`。fill_calls（原104）` 16384,` 不动。
验证：V-002 守卫生产段字面计数；V-001 回归。

## REQ-002 实现与验证
relations.rs（原164）`let max_tok = (900 + chunk.len() as u64 * 160).min(3600);` → `let max_tok = (900 + chunk.len() as u64 * 160).min(3600) + novel::THINK_TOKENS;`。THINK_TOKENS 是 pub const（novel.rs:30），直接引用常量；relations.rs 已 `use super::novel` 路径可达（同文件调用 novel::chat_opt），类型 u64 与既有表达式一致。非白名单两口 ` 1024,` 不动。
验证：V-002。

## REQ-003 实现与验证
refine.rs 两处 chat_opt 第4参：REL_REPAIR_Q（原87）与 REL_REFINE_Q（原277）` 8192,` → ` 12288,`；补空称呼 `.min(8192)`（原731）不动。
验证：V-002。

## REQ-004 实现与验证
merge.rs relation_gender_tests 末（qck291_think_opts_guard 之后）新增 #[test] fn qck292_think_budget_guard()，复用本地 prod() 截断风格：
- calls.rs：` 12288,`=1、` 8192,`=1（核对提议口）、` 4096,`=0、` 16384,`=1（fill_calls 未动）。
- relations.rs：`.min(3600) + novel::THINK_TOKENS`=1、` 1024,`=2（未动口）。
- refine.rs：` 12288,`=2、` 8192,`=0（.min(8192) 不含 " 8192," 界）、`.min(8192)`=1。
- relation_audit.rs：` 16384,`=1（不动口基线）。
陷阱：裸 "8192" 会匹配 12288 之外上下文与注释，断言一律带前导空格与尾逗号界。既有 QCK-279/290/291 守卫一字不动。测试数据全脱敏。
验证：V-002。

## 回归与环境验证
V-001 cargo test --offline --workspace 0 失败（日志 /tmp/qck292-tests.log，基线 core 418＋app 8，本单 +1 → core 419，flake 重试≤2）；V-003 cargo fmt --all --check 零漂移且 git diff 仅触 calls/relations/refine/merge 四文件；V-004 cargo build --offline -p saobing-app -p saobing-core -p saobing-cli（debug，服务重启载体必须先重建）；V-005 cargo build --release --offline（record，日志 /tmp/qck292-build.log）。

## 交付动作（finalize，用户简报授权，非 Verification 闭环）
脚本 /tmp/qck292-finalize.sh（stepA0-E，仿 /tmp/qck291b-run.sh 与 /tmp/qck290-finalize.log 结构），日志 /tmp/qck292-finalize.log、报告 /tmp/qck292-final-report.txt。stepA0：tree_hash 漂移的历史 VERIFIED 单证据用 /tmp/qck290_refresh.py 批量重录（不改旧单 spec/design）——PATH 必须含 cargo（$HOME/.cargo/bin）、rg（/usr/bin）、node（nvm bin），qck291b 一轮因缺 rg/node 假失败。stepA：fmt 零漂移＋./sdd validate --offline 全绿。stepB：git add 代码四文件＋quick/QCK-292/＋重录证据，commit trailer CHANGE-ID: QCK-292@v0.1 与 Spec-SHA256（spec.md 实际 sha256），push origin main。stepC：socket /run/user/1000/saobing-controller.sock 发 {"cmd":"novel_job_status"} 确认 busy=false（轮询≤30min，超时记 WAIT_IDLE 跳过重启）；ss -ltnp 记 8083/8089 模型 PID（绝不 kill）；确认 debug 产物 mtime 新于 HEAD 源码；systemctl --user restart saobing-controller.service（KillMode=process）；起 GUI（参照 qck291b：target/debug/saobing-app 非 --service）；确认服务活、模型 PID 不变。stepD：冒烟 __ping__=pong、busy=false、模型 PID 前后一致、GUI 窗口 xwininfo IsViewable。stepE：报告关键数字（refreshed 数、validate、commit、push_exit、模型 PID 前后、busy、窗口），末行 FINALIZE_DONE <时间戳> / FINALIZE_FAILED <原因>。以 systemd-run --user --unit=qck292-run --collect 挂起，确认首行日志即返回，不轮询。

## 影响与回滚
影响文件：cast/calls.rs、cast/relations.rs、cast/refine.rs、cast/merge.rs 共 4 个。回滚：git revert 该 commit 即恢复（纯字面/公式改动）。

## 验证层次
本地静态守卫＋全量回归＋fmt＋debug/release build＋真机空闲重启冒烟（socket/进程/窗口级，不读业务数据）。加额度后的实际出文质量与耗时不在本单判定。
