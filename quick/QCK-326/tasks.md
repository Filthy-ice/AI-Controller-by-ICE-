Change: QCK-326
Version: v0.1
Spec-Hash: e84df978c7900a001e2a0c279cf13a65d3d55e5ca4f472bd666cf8cc7c02c4db

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 item_dedup.md 提示词＋prompts.rs 注册（placeholders name/material）＋n24.rs 反向守卫挂载（物品提取所属流程节点，现场核实节点名）——提示词终稿由主会话成稿逐字下发，脱敏通用口径适配所有书籍种类 | controller | REQ-001
  Code/Test: crates/saobing-core/src/prompt_defaults/item_dedup.md, crates/saobing-core/src/prompts.rs, crates/saobing-core/src/novel/n24.rs
- [x] T-002 去重壳＋行式解析：items_dedup.rs 新模块，item_dedup_call 复用 chat_opt 口径（temperature 0.1/ctx 钳制/think None），材料拼装（名字｜类别｜品级｜说明，ctx 硬限幅＋截断标注），parse_item_groups 机械校验（名字须在账/组不相交/不自并/坏行跳过），失败/空/不可认→零组降级 | controller | REQ-001, REQ-004
  Code/Test: crates/saobing-core/src/cast/items_dedup.rs, crates/saobing-core/src/cast.rs
- [x] T-003 机械自动并账：merge_item_groups 纯函数（被并行归名→同名并账与 build_items_table:797 同款口径：grade/desc/note 空补、rank 取正、owner 空补、holders 并集、events 拼接＋dedup_enroll_events 入册去重单点）＋snap_save 留底＋报告「物品去重：并了 N 组疑似异名同物」；零语义判定，同名合并语义优先提为两处共用 helper | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/items.rs, crates/saobing-core/src/cast/items_dedup.rs
- [x] T-004 挂点与闸不变：items_run 建账后（:752）落盘前（:754）执行去重并账（账行数≥2 才跑），guarded_cast_step 口径绝不阻断落闸；gate_items 暂停文案/断点/幂等跳过（:577-580）全不动；没起模型服务现状文案不变 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-005 测试与守卫：脱敏夹具单测（物品甲A/物品甲A变体词序变体判出并账、行式坏行跳过、组相交/自并拦截、失败降级零组、行数<2 跳过、留底存在、并账字段口径、幂等不重复去重）＋prompts 注册守卫＋node 254/cargo 651基线/fmt 零不回归 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/cast/items_dedup.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs
