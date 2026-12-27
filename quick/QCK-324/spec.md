# QCK-324 · 清理编译器确认死代码与过期死分支（零行为改动）

## 原始意图与来源
用户 2026-12-27 原话：「哦对了完成后，优化代码，因为我们的代码修改太多次了，可能有冗余代码和逻辑。」＝三单串行第三单实施；前置只读审计证据 /tmp/cleanup-audit.md（A/B/C 分类＋file:line＋调用点计数），主会话成稿 `.qwen-progress/cleanup-deadcode.md`（删除清单为权威）。范围裁定：只清编译器确认零调用/never-read/unreachable 的 A 类＋过期死分支/注释 C 类；B 类重复逻辑 6 项、last_engine（saobing-app/src/lib.rs:847，疑似漏接线非冗余）、REL_CLOSURE_Q/REL_VERIFY_Q（merge.rs cfg(test) 直读）一律不动。

## 目标与非目标
目标：按清单删除死代码，零行为改动；清理后 cargo check 警告数较基线 112 下降；全量测试基线不回归。
非目标：不重构 B 类重复逻辑、不改任何活跃函数签名/行为、不动 last_engine/REL_CLOSURE_Q/REL_VERIFY_Q、不新增 RPC、不改 Cargo.toml、不装载不重启；书籍数据文件不读。
所有审计行号为快照，落盘前逐条现场 re-grep（全仓 .rs＋crates/saobing-app/app/tests/*.mjs＋include_str! 源级守卫）确认零引用；任一条被守卫钉住→停报，不静默破守卫。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 警告底账 112 条（core 109＋app 3），dead_code/unused 集合与 clippy 一致（/tmp/cleanup-check.log，审计快照 HEAD=e4249ae） | /tmp/cleanup-audit.md 2026-12-27 |
| FACT | A1 十组死链均全仓零调用（tests/mjs 零引用），明细见审计 A1 节；Rust 内联 cfg(test) 引用仅 merge.rs:1170/:1175 读 REL_CLOSURE_Q/REL_VERIFY_Q（保留项） | 同上＋现场 re-grep |
| FACT | 历史规格证据（features/CHG-019、quick/QCK-182 evidence/*.txt）提到过部分死名，属存档记录，不构成调用点，不触发停删 | 审计备注 |
| ASSUMPTION | 删除后编译器不再报对应警告、其余警告数下降且测试基线不变 | V-001..V-003 验证 |

## 行为与验收
### REQ-001: A1 死函数/常量/静态删除
WHEN 逐条现场 re-grep 确认零引用 THEN 系统 SHALL 删除以下定义（含仅其内部使用的私有常量/静态与随体注释）：
1. cast/calls.rs complete_relations_via_paths（REL_CLOSURE_Q/REL_VERIFY_Q 保留）；
2. cast/refine.rs repair_relations_from_text＋REL_REPAIR_Q（死链整组，模块头/:14 文档注释随删）；
3. cast/relations.rs infer_relation_for_call＋CALL_REL_Q（死链整组）；
4. cast/relations.rs EDGE_CALL_Q；
5. novel/n05.rs const PLAN_ROWS_MAX（n03.rs pub NOVEL_PLAN_ROWS_MAX 保留）；
6. novel/n06.rs drop_last_n；
7. novel/n15.rs re_split＋static RE_SPLIT（死链整组）；
8. novel/n20.rs dir_size＋count_files（活跃 n18.rs dir_size_bytes 保留）；
9. style/entries.rs style_md 旧薄包装（style_md_full 保留）；
10. style/harvest.rs chars_slice。
异常路径：任一目标被 .rs 调用/tests/*.mjs/include_str! 源级守卫钉住→停止该条并回报，不静默破守卫。

### REQ-002: A2 unused imports 删除
WHEN cargo check 报 unused import THEN 系统 SHALL 按警告逐行删除该 import 符号（约 32 行/45 符号：comfy.rs OpenOptions、opencode.rs Write、n03–n15/n18 各 cast_mod/style_mod/Path/PathBuf 样板等），不动仍被使用的符号。

### REQ-003: A3 unused 变量删除
WHEN 编译器报 variable never read THEN 系统 SHALL 删除从未被读的绑定/累加器（含其 += 赋值，保留有副作用的调用；解构 unused 改 `_` 前缀）：calls.rs say、n16/novel_req_hard.rs asecs、reconcile.rs ctx/fanc、scan_core.rs edges/canon_rw/canon_mg、update.rs ft、workshop.rs name、saobing-app novel_ui.rs okt（解构改 _okt，novel_task_ask 调用保留）。lib.rs last_engine 保留不动（疑似漏接线，另列）。

### REQ-004: A4 unnecessary mut 去除
WHEN 编译器报 unnecessary mutable THEN 系统 SHALL 去除以下 9 处 mut：prompt_graph.rs、relation_audit.rs、n06/plan_audit.rs、n11/novel_storyboard_dir.rs、n14.rs 两处、n17/novel_clean_then_append.rs、n23.rs、saobing-app lib.rs。

### REQ-005: C 类死分支/过期标记清理
WHEN 现场确认重复/不可达/过期 THEN 系统 SHALL 删除：
- C1 cast/relations.rs 与首现逐字重复的 unreachable match 臂（保留首现）；
- C2 prompt_graph.rs 性别字面表 7 个重复词第二处（哥哥/公公/孙子/外公/外孙/姨/岳父）；
- C3 n14/draft.rs matches! 中重复的第二遍 '、'；
- C4 app.js affilBtnShown 行尾过期 `// eslint-disable-line no-unused-vars` 豁免标记（该变量实际在用）；
- C6 n05.rs `pub use tools::*;` 空转 glob。
（C5/C7/C8 随 REQ-001 同删。）

## 未决问题
无阻塞问题。B 类重复逻辑 6 项与 last_engine 漏接线疑点由主会话报告用户拍板，不属本票。

## 允许动作与停止条件
批准仅允许本地删除实施与验证（V-004 装载目视另需授权）。停止条件：任一删除项被守卫/测试钉住、任一测试回归、警告未按预期收敛且原因不明→停下回报。编译器判定与本清单冲突时以编译器现场输出为准并在回报说明。

## 时间估算
开发与删除落盘约 1 小时；回归测试（cargo test workspace＋node 套件）约 20 分钟；票面收口与提交约 15 分钟。无外部等待。

## 验收
V-001 node --test tests/*.test.mjs 全绿（cwd crates/saobing-app/app，显式 glob，node v24；基线 254 pass），输出落 /tmp/cleanup-deadcode-node.log。
V-002 cargo test --workspace --offline 全绿（仓库根；基线 648 passed/0 failed/1 ignored），输出落 /tmp/cleanup-deadcode-test.log；同票附 cargo check 警告收敛计数（前 112→后）于同一 log 或 /tmp/cleanup-after-check.log。
V-003 cargo fmt --check 零输出＋cargo build --offline exit0，输出落 /tmp/cleanup-deadcode-fmt.log、/tmp/cleanup-deadcode-build.log。
V-004 真机装载目视（跑通人物表导入/关系/风格入口无回归）——required:true：本单无装载授权（硬闸禁 restart/stop/kill/装载），预期 V-004 未录前 transition VERIFIED 被拦、ledger 留 IMPLEMENTING 如实回报，装载收口留三单联合装载单。
