Change: CHG-028
Version: v0.1
Spec-Hash: 1b6d87905f59f1cb4659f4b730ac948dc0c21c293cc78b2103875a1a73ed2b7b

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 E1-E3 三入口统一规则块 R1-R4 改写 | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n08/novel_extract_prompt.rs, crates/saobing-core/src/prompt_defaults/foreshadow_ledger.md, crates/saobing-core/src/novel/n09.rs
- [x] T-002 G1 埋章越界行落盘前丢弃＋计数回报 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n08/novel_ledger_cards.rs
- [x] T-003 G2 状态复核纯函数＋薄封装＋两处挂载 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n08/novel_ledger_cards.rs, crates/saobing-core/src/novel/n08/novel_model_reread_2.rs, crates/saobing-core/src/novel/n09.rs
- [x] T-004 prompts.rs 黄金 oracle 逐字节同步更新 | controller | REQ-004
  Code/Test: crates/saobing-core/src/prompts.rs
- [x] T-005 CHG-028 单测六支＋回归（cargo/fmt） | controller | REQ-005
  Code/Test: crates/saobing-core/src/novel/n08/novel_ledger_cards.rs
