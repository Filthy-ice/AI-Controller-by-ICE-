Change: QCK-253
Version: v0.1
Spec-Hash: 88ca0099143222c1a0c1371a357b0201c783fd21ca9ed7a3f6f1aabd9edc1653

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 workshop.rs：ensure_report 砍掉开册迁移（纯读＋引导文案），删除 migrate/copy_dir_tree/copy_file_atomic | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/rt.rs
- [x] T-002 workshop.rs：新增 stash_for_rebuild（主表 json 与保存点整树 rename 进历史＋还原说明.txt，只挪不删） | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/workshop.rs
- [x] T-003 with_cast_in_import.rs：no_cache 改用 stash_for_rebuild 留底并把说明接进消息；(resume,merge) 恒定 (true,true)；预扫 src 不在给显式提示 | controller | REQ-002, REQ-003
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-004 novel_ui.rs：抽出 src_txt_guard 供建表/重扫两处拒绝；novel_detail 用 ensure_report 带回 cast_guide | controller | REQ-003, REQ-004
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-005 app.js：忽略缓存勾选项 label 补挪表说明；空表状态行改口径并优先显示后端引导文案 | controller | REQ-004
  Code/Test: crates/saobing-app/app/app.js
- [x] T-006 测试：迁移断言改写为不迁移断言（含文笔库 mtime/sha 不变），新增 stash 与 no_cache 导入与 src 缺失用例；回归 fmt/test/build | controller | REQ-001, REQ-002, REQ-003, REQ-005
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-007 补口A：novel_import 里「已经有 N 章拒绝重导」之后、读原文之前，no_cache 即调 stash_for_rebuild 挪旧表＋保存点进历史并给进度说明；人物表步内调用保留作兜底 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-008 补口B：_with_cast_in_import no_cache 分支 novel_cast_scan 返回后（成功/失败两出口共用）检测主表 0 人 0 关系即删本轮空档并在消息追加历史还原指引；!no_cache 路径不动 | controller | REQ-002, REQ-004
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
