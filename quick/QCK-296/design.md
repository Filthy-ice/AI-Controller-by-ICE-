Change: QCK-296
Version: v0.1
Spec-Hash: 082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

# QCK-296 · Design

## 实现方案
仓库 controller，main 分支，基线 2e56887。全部改动在 crates/saobing-core（守卫函数＋挂载点＋提示词）与对应单测；不碰 saobing-app 行为、不碰服务、不碰书目录。

1. 共用守卫（cast/relations.rs，紧挨 is_narration_role_word）：
   - `pub const NARRATION_CALL_WORDS: &[&str]`＝基线 24 词去掉 哥哥/姐姐/弟弟/妹妹/兄弟/姐妹 共 18 词（增减理由见 spec「词表增减」）；不改 is_narration_role_word 本体与其两个既有无条件调用点（calls.rs:187、refine.rs:794），新旧口径并存：解析口维持严拦截，合并/写盘口用带背书例外守卫。
   - `pub fn is_narration_call_word(t:&str)->bool`。
   - `pub fn guard_edge_role_calls(e:&mut Value)->Vec<String>`：背书文本＝该边 cues 数组∪why∪basis 逐字拼接；aa/ba 中命中词表且背书不含该词逐字出现→摘除并产出「甲→乙「词」是叙述身份词、原文对白无逐字背书，摘掉」；命中但背书含词→保留。
   - `pub fn guard_cast_role_calls(cast:&mut Value)->Vec<String>`：对 edges 全表跑 guard_edge_role_calls（存量自清通道）。
   - `pub const NARRATION_CALL_PROMPT_RULE: &str`：通用口径句常量，六个提示词复用。
2. 挂载点（REQ-002/003 清单，行号按函数名 grep 定位）：
   - merge.rs union：出口 sanitize_relation_gender 之后整表守卫（覆盖 carry/push 两路径；union 无 notes 通道，摘除静默生效，报告由各入口层承担）。
   - update.rs apply_cast_patch：「甲叫乙」入边循环加 is_narration_call_word 过滤（背书=该条 ent 的原文引句 q）；出口对全 edges 整表守卫，说明行 extend 进 notes。
   - scan_core.rs cast_scan：返回前（构造结果 Value 处）整表守卫，说明拼进返回消息。
   - prompt_graph.rs card_reconcile：判修正赋值与补边收集完成后、返回前整表守卫，说明进 skipped。
   - style/incremental.rs backfill_calls：写回 proposals 后、save_file 前整表守卫，说明拼进 body。
   - calls.rs novel_cast_fill_calls 保留环（for (field,…) 循环内 retain 前）：叙述身份词且无 cue 背书→dropped_aa.push 摘除。
   - refine.rs novel_cast_infer_calls：落盘前整表守卫；有摘除也算改动（触发 canon＋save），说明进 msg。
   - relation_audit.rs apply_audit_results：清洗后整表守卫，说明 extend 进 notes。
3. 提示词（REQ-004）：NARRATION_CALL_PROMPT_RULE 注入 CALL_INFER_Q（第 4 条改写）、CALL_FILL_Q、RECONCILE_Q（aa 规矩句）、CAST_UPDATE_PROMPT（新增关系处）、scan_core schema aa 字段、style backfill 提问句。措辞统一为："叙述身份词（描述关系身份、当面喊不出口的名词，例：妻子/丈夫/父亲/母亲/儿子/女儿/岳父/岳母/公公/婆婆/老伴）不进称呼栏，除非原文对白里逐字有人这么喊"。

## REQ-001 实现与验证
guard_edge_role_calls 纯函数无 IO，幂等（已摘词再跑无副作用）。单测（cast.rs 或 relations.rs 测试模块）：①aa=["妻子"]、cues 无「妻子」→ 摘除＋一行报告；②cues=["她丈夫逢人就说'妻子做得好'"] 含词→保留；③aa=["老爷","管家"] 非表词→不动；④ba 同理。验证：V-001 cargo test 相关用例绿。

## REQ-002 实现与验证
八处挂载（上表）。入口覆盖测试（merge.rs 测试模块，仿 QCK-291/292 include_str! 写法）：对 merge.rs/update.rs/scan_core.rs/prompt_graph.rs/style/incremental.rs/calls.rs/refine.rs/relation_audit.rs 断言源文件 contains("guard_edge_role_calls") 或 contains("guard_cast_role_calls")，且提示词文件 contains(NARRATION_CALL_PROMPT_RULE 注入后的通用句)。验证：V-001。

## REQ-003 实现与验证
union 出口整表守卫＋apply_cast_patch/card_reconcile/backfill/infer/audit 出口守卫即存量自清：任一入口下次跑动即摘。单测：base 边 aa=["妻子"]（cues 不含）、extra 同边 aa=[] → union 输出 aa=[]。验证：V-001。

## REQ-004 实现与验证
六处提示词注入同一常量句；CALL_INFER_Q 原「不要填"父亲/母亲…"这类叙述身份词」特例句改写为通用主句＋括号示例。断言测试复用 REQ-002 覆盖测试（每文件含通用句字面恰好≥1 次）。验证：V-001。

## REQ-005 实现与验证
cargo test --offline 全绿（报新数字，基线 core 431/app 9）；cargo fmt --check 零漂移；cargo build（debug）成功；./sdd validate 离线＋全量 green；commit＋push 后 HEAD==origin/main。不做运行时冒烟、不重启服务（用户硬约束）——运行时生效待用户重启窗口，票收 VERIFIED。输出落 /tmp/qck296-test.log。验证：V-001 check、V-002 check（fmt+build）、V-003 check（validate）。

## 影响与回滚
涉及文件：crates/saobing-core/src/cast/{relations.rs,merge.rs,update.rs,scan_core.rs,prompt_graph.rs,calls.rs,refine.rs,relation_audit.rs}、crates/saobing-core/src/style/incremental.rs、测试所在 cast.rs/merge.rs、quick/QCK-296/。行为变化仅限：aa/ba 中无背书叙述身份词在合并/写盘时被机械摘除；18 词表外的词（含哥哥姐姐等）在守卫路径不受影响，既有两处严拦截点行为不变。无数据迁移、无格式变化、不碰书目录。回滚：git revert 本票提交即恢复。

## 验证层次
本地静态与单测（V-001 cargo test --offline 全量绿＋新守卫用例）、fmt/build（V-002）、sdd validate（V-003）。明确不做：服务重启、socket 冒烟、真书任务、模型口调用——外部授权不适用；业务验收（脏值实际消失）由用户重启后跑补称呼自验，留 ACCEPTED。
