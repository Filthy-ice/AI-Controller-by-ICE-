Change: QCK-247
Version: v0.1
Spec-Hash: b4db1199f6d5aab7a639e51fb7be012d7562356db5cab02e495b61bd91c83b81

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 后端：人物表阶段贯通 no_cache（早退条件、resume/merge 分叉、重扫说明消息）＋删书纯判据 cast_on_delete_action 与 keep/trash/purge 三路分叉（删还原分支）＋6 条纯函数单测 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs, crates/saobing-core/src/novel/n01.rs
- [x] T-002 前端＋离线回归门禁：app.js 勾选文案与删书清账文案改新口径（条件传值保持不变）；node --check、cargo test/build --offline、cargo fmt --check、静态自检 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-app/app/app.js
