Change: QCK-250
Version: v0.1
Spec-Hash: 311bd2c85ef21315f0359258ae29c77209156a69dad91caab6b510338306506f

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 novel_import_cache.rs 新增 purge_book_total_in（空归属兜底直接四个 0）与公共入口 import_cache_purge_book_total | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/novel/n08/novel_import_cache.rs
- [x] T-002 n01.rs 新增 cast_trash_matches（还原说明原位置＋路径分量前缀）、cleanup_cast_trash、只读 novel_cast_trash_count | controller | REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/novel/n01.rs
- [x] T-003 novel_delete hard 分支改为 cleanup_book_trash → cleanup_cast_trash → import_cache_purge_book_total，新增 hard_delete_note 拼四笔账与后果；soft 分支逐字不动 | controller | REQ-005, REQ-006
  Code/Test: crates/saobing-core/src/novel/n01.rs
- [x] T-004 novel_ui.rs delete_residue 增报 cast_trash 计数并补文案（只回计数/字节/布尔） | controller | REQ-007
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-005 app.js 删前残留文案补未知归属旧缓存与人物表备份两项及彻底删除后果，不新增勾选框不重排按钮 | controller | REQ-008
  Code/Test: crates/saobing-app/app/app.js
- [x] T-006 新增单测（临时目录、脱敏、中文测试名）：彻底清两段与别本保留、空归属兜底、人物表前缀归属四类、hard 消息拼装三种边界 | controller | REQ-001, REQ-002, REQ-004, REQ-006, REQ-009, REQ-010
  Code/Test: crates/saobing-core/src/novel/n01.rs, crates/saobing-core/src/novel/n08/novel_import_cache.rs
- [x] T-007 写并跑静态自检 /tmp/qck250-assert.py：soft 未动、hard 调新入口、starts_with 分量前缀、文笔库根不可能命中、前端无新增勾选框、diff 只含预期文件 | controller | REQ-003, REQ-004, REQ-005, REQ-008, REQ-009, REQ-010
  Code/Test: crates/saobing-core/src/novel/n01.rs
