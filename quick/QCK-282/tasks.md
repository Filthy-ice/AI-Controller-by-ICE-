Change: QCK-282
Version: v0.2
Spec-Hash: b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 scan_core 逐块回喂：删循环外 known_line，新增 build_known_block（seed 与累积 people 合并、别称并集、roster_line 40、编号 9），while 内每块现算现注入 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/scan_core.rs
- [x] T-002 SCAN_PROMPT schema 标准名纪律强化（name/aliases/a/b），注入块补通用规则，零硬编码关系组合/人名，既有纪律不削弱 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/scan_core.rs
- [x] T-003 model.rs 新增 canon_edge_endpoints：命中才改写、未命中保留、绝不删边；rel|无序对去重合并（n 相加、cues≤3、aa≤4、ar/br 先非空、layer 取最小、at 先非空），返回(改写数,合并数) | controller | REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/cast/model.rs
- [x] T-004 18 个生产落盘入口 save 前挂 canon（scan_core 6、calls 1、relations 1、refine 2、age 1、relation_audit 1、update 3、reconcile 3）；cast_merge 三早退先归一再返回；:1177-1193 手工段替换为同函数 | controller | REQ-006
  Code/Test: crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/calls.rs, crates/saobing-core/src/cast/relations.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/age.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/reconcile.rs
- [x] T-005 cast_merge 悬空端点段：dangling_endpoints 列举（rel＋两端字面＋cues 首条≤30字），模型逐条判归，代码只应用确认项（加 aliases＋改端点＋canon 合并），判否/失败保留计数进 msg＋act_log | controller | REQ-005, REQ-007
  Code/Test: crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/model.rs
- [x] T-006 定向单测 T1..T6（临时目录、全脱敏）：逐块回喂编号9、未知端点不删、早退仍归一、同 rel 合并、cleanup 落盘已归一、别称边并一条；cargo test --offline -p saobing-core cast:: 全绿 | controller | REQ-008
  Code/Test: crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/model.rs, crates/saobing-core/src/cast/reconcile.rs
