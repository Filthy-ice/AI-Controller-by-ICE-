Change: QCK-328
Version: v0.1
Spec-Hash: 00a7b889180ea0e03df76c00d80537268ca24cc6148155078f33df4272661ad3

# QCK-328 · Design

## 实现方案
纯提示词规则文本注入，零逻辑代码。仓库 controller，分支 main，基线 HEAD＝origin/main（8215f53）。权威设计＝.qwen-progress/item-activity-rule.md（规则文本成稿 A/B 条以该文件为准，逐字落盘）。新增共享常量 PLAN_STATE_COMPAT_RULE（三子条：物品使用状态×活动、身体姿态/体位×活动、同一时段同一部位互斥——互斥按部位是否被独占占用判定，可共存共享不算冲突）注入四处：novel_archive_path.rs:995 后、novel_extend_outline.rs:750 后、plan_audit.rs audit_plan_plausibility 第一道 base 组装处（:349-351 既有追加之后）、n15.rs plan_common_sense_prompt 清单第五条后（:948）。行号为快照，落盘前现场 re-grep。

## REQ-001 实现与验证
plan_audit.rs 在 PLAN_PLAUSIBILITY_RULE（:104）之后新增 pub const PLAN_STATE_COMPAT_RULE，文本＝成稿 A 条逐字。novel_archive_path.rs:995 与 novel_extend_outline.rs:750 的 format! 各追加一段 `format!("状态与活动物理常识硬规则：{}\n\n", PLAN_STATE_COMPAT_RULE),`（占位符 {} 数量同步 +1，import 路径照 PLAN_PLAUSIBILITY_RULE 现用同款）。验证：守卫测试断言两文件含「状态与活动物理常识硬规则」注入行；cargo 全绿。

## REQ-002 实现与验证
plan_audit.rs audit_plan_plausibility 第一道：在 `let base = format!("{}\n{}", base, CONTINUITY_RULES_PLAN);`（:351）之后照同款模式追加 `let base = format!("{}\n", PLAN_STATE_COMPAT_RULE);`。第二道 age_base 不加。run_fix_audit 调用与回写链路（normalize_plan_line/parse_fix_verdicts）零改动。验证：守卫测试断言函数体含该追加行且 age_base 组装段不含。

## REQ-003 实现与验证
n15.rs plan_common_sense_prompt 毛病清单第五条（:948「人物做了以他的身份、处境、知识做不出的事。」）之后追加第六/七/八条，文本＝成稿 B 三条逐字（同风格「- …；\n\」）。清单其余五条、JSON 输出段、拿不准口径零改动。验证：守卫测试断言 n15.rs 含三条关键句；既有写前闸测试（若有断言清单条数的）按需同步，不改测试意图。

## REQ-004 实现与验证
plan_audit.rs 测试模块新增守卫测试（脱敏，禁字拼接构造防自命中，照 common.rs:453-499 惯例）：常量三子条判定句（含「不限于所列」开放收尾）/两处生成注入/核查追加（age_base 不含）/写前第六七八条/禁字表＋具体物件例子字面禁止＋具体部位场景字面禁止＋活动姿态共享类示意须与「不限于所列」同文（防退化成穷举清单）五断言。回归四件套：cargo test --workspace --offline 660/0/1＋新增全绿；cargo fmt --check 零；node --test tests/*.test.mjs 260 原样；cargo build --offline exit0。日志 /tmp/qck328-*.log。

## 影响与回滚
涉及 controller 后端四文件（plan_audit.rs/n15.rs/novel_archive_path.rs/novel_extend_outline.rs），全部为提示词字符串常量与注入行；无数据结构、RPC、前端、持久化改动。老书计划文件不受影响（本票只影响此后新生成/新核查的计划）。不新增模板占位符，手改模板两套（本地＋远程）不受影响。回滚：revert 本票提交即恢复现状。

## 验证层次
本地：V-001 cargo、V-002 fmt+node、V-003 build。装载核验 V-004（空闲门授权后：裸 grep 二进制验新规则句——Rust 侧提示词非 brotli；重启 controller＋GUI 惯例流程）——required，另单。无沙箱/生产/跨仓契约，environment local。
