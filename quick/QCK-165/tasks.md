Change: QCK-165
Version: v0.1
Spec-Hash: 9c7766e2da1a761756c89a1b67d18115ea5592577620f1fc23b22879c34458df

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 修复人物称呼全角括号截取崩溃 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/card_relations.rs
- [x] T-002 隔离测试活动日志并保留未完成导入标记 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/rt.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-003 失败阶段写入消息与界面回显 | controller | REQ-003
  Code/Test: crates/saobing-app/src/novel_ui.rs, crates/saobing-app/app/app.js
