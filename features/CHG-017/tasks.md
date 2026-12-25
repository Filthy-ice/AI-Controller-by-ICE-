Change: CHG-017
Version: v0.1
Spec-Hash: 3c637180402fe6539937a331e9abfaf991950fb38b2ab991e2c59da397429013

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 三段核对闸：五个落闸入口去 extract＋resume 分流重排（gate_faction/gate_items）＋标签与进度分段 | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-002 旧断点兼容单测（旧 gate_cast 走满三闸不重扫＋gate_memory/gate_relations 不变＋port=1 全链） | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-003 物品初始入册事件：提示词首现章/日＋行构建 events 首条＋归并去重＋折叠不变性单测 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-004 回归（cargo test --offline --workspace＋fmt 本单文件）＋提交推送（trailer：CHANGE-ID CHG-017@版本＋Spec-SHA256） | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/cast/items.rs
