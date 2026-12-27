Change: QCK-329
Version: v0.1
Spec-Hash: 38d7c7f5f3738dc644f6642183b3eb55d11a7ee79cca631fe1e0594abae7a72a

# QCK-329 · Design

## 实现方案
纯提示词规则文本扩展，零逻辑代码、零数据结构、零 UI、零新增注入点。仓库 controller，分支 main，基线 HEAD＝origin/main（a92c1a1）。权威设计＝.qwen-progress/slot-rule.md（规则文本成稿 A/B 条以该文件为准，逐字落盘）。改动两个文件：plan_audit.rs 的 PLAN_STATE_COMPAT_RULE 常量文本四处修改（QCK-328 落于约 :107）；n15.rs plan_common_sense_prompt 清单第六条扩展＋第九条新增（QCK-328 三条落于约 :949-951）。守卫测试同步更新（plan_audit.rs 测试模块）。行号为快照，落盘前现场 re-grep。QCK-328 四处注入（novel_archive_path.rs:997、novel_extend_outline.rs:752、audit_plan_plausibility 第一道、写前闸）随文本扩展自动生效，注入代码零改动。

## REQ-001 实现与验证
plan_audit.rs PLAN_STATE_COMPAT_RULE 按成稿 A 条做四处文本修改：①开头「以下三类判定」→「以下四类判定」；②①子条句尾「或在活动段落不声称该物品在用；」后接续成稿追加句（接触类互动口径）；③③子条之后、通则收尾句之前插入成稿④子条全文（设定槽位互斥：容量以设定原文为准、判前列占用清单、三段式默认口径、未知≠空位、性别/身份/生理不相容拦截）；④通则收尾句改为「判定一律按物理常识与设定原文（物件性质、人体结构、姿态体位、独占占用、设定槽位、时间先后）进行」。QCK-328 既有三子条判定语义零改动。验证：守卫测试四类关键句断言＋cargo 全绿。

## REQ-002 实现与验证
n15.rs plan_common_sense_prompt：第六条「却写成仍在用」→「却写成仍在用，或接触类互动发生在被在用物品覆盖、包裹、占用的部位而没有移除或隔着物品成立的交代」；第八条之后追加第九条＝成稿 B-2 逐字（同风格「- …；\n\」）。其余条目、JSON 输出段、拿不准口径零改动。验证：守卫测试写前四条断言。

## REQ-003 实现与验证
plan_audit.rs 测试模块同步：「状态活动相容规则含三类判定关键句」更新为四类（测试名与断言同步，追加「设定槽位互斥」「列出该槽位的容量与当前占用清单」「不得当成「空位」」「与其性别、身份、生理不相容」「覆盖、包裹或占用」断言）；「写前常识核对清单新增状态活动三条」更新为四条（追加「设定规定的装备或资源位置出现占用冲突」）；脱敏守卫测试的开放收尾计数断言常量 ≥5、写前切片按新条数同步；新示意词（握手/装备栏位/容量、铭刻类位置）纳入「与不限于所列同文」检查。禁字表沿用拼接构造，不改测试意图。

## REQ-004 实现与验证
回归四件套：cargo test --workspace --offline 基线 665 passed/0 failed/1 ignored 之上只增不减；cargo fmt --check 零；node --test tests/*.test.mjs（cwd crates/saobing-app/app，显式 glob）260 原样；cargo build --offline exit0。日志 /tmp/qck329-*.log。

## 影响与回滚
仅两个 Rust 文件的提示词字符串与测试模块；无数据结构、RPC、前端、持久化、模板占位符改动，手改模板两套不受影响。老书计划文件不受影响（只影响此后新生成/新核查的计划）。回滚：revert 本票提交即恢复 QCK-328 状态。

## 验证层次
本地：V-001 cargo、V-002 fmt+node、V-003 build。装载核验 V-004（空闲门授权后：裸 grep 二进制验「设定槽位互斥」等新句——Rust 侧提示词非 brotli；重启 controller＋GUI 惯例流程）——required，另单。无沙箱/生产/跨仓契约，environment local。
