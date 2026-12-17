Change: CHG-001
Version: v0.1
Spec-Hash: c5c4ad45f900e0c62df2debf0fd3329eeabde15d770bf48676e44b422b436abd

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 核心：修订循环（问题汇合/候选口径/hint/递归）与 revise 回调参数 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/novel/n14.rs, crates/saobing-core/src/novel/n16.rs, crates/saobing-core/src/novel/n12.rs
- [x] T-002 界面接线：lib.rs revise 回调 + app.js revise 问答弹框 | controller | REQ-001, REQ-004
  Code/Test: crates/saobing-app/src/lib.rs, crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js
- [x] T-003 单元测试：问题汇合/hint 拼装/取消不落盘/仅软缺口不循环 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/novel/n16.rs
- [ ] T-004 实机一章联调：问答→整章重写→再验→通过/中途取消 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/src/lib.rs, crates/saobing-core/src/novel/n14.rs
