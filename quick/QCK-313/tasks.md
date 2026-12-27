Change: QCK-313
Version: v0.1
Spec-Hash: 514e01f51eb052af1cade88342c4009e7a3a9d70cb2a09eeb7a913d0d816ce0c

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 items.rs 新纯函数 item_owner_crosscheck（复用 item_owner_validate，置空＋警告/归一替换）＋cast_save_item_payload 与 items_payload_save_only 两保存路 item_validate 后接闸（警告并「物品账机械修正：」take(6)） | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/items.rs, crates/saobing-core/src/cast/items_guard.rs
- [x] T-002 app.js saveCast 发请求前 owner 预检（person→castPeople name/aliases、faction→castFactions name/aliases，机械成员判定）；对不上 toast 指明行/名字/表并阻断本次保存 | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js
- [x] T-003 items_view_block 附只读对账键 items_owner_recheck（同 crosscheck 判据不改数据）＋cast_ui.rs cast_view 透出＋app.js 物品说明区「归属对账：N 处…」显示 | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/items.rs, crates/saobing-app/src/cast_ui.rs, crates/saobing-app/app/app.js
- [x] T-004 守卫测试（Rust：crosscheck 四情形＋两保存路端到端＋对账只读；node：前端预检源码断言）＋cargo build/test/fmt 与 node --test 全绿落 /tmp/qck313-*.log＋范围核验 | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/items.rs, crates/saobing-app/app/tests/qck313-owner-crosscheck.test.mjs
