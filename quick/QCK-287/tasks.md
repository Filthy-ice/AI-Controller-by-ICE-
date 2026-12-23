Change: QCK-287
Version: v0.1
Spec-Hash: f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 lib.rs 新增 side_stats() 轻量 op 与 dispatch 分支；把 snapshot 的 cpu/gpu 两块构造抽成共用私有函数（纯重构，输出不变） | controller | REQ-001, REQ-002, REQ-005
  Code/Test: crates/saobing-app/src/lib.rs
- [x] T-002 app.js 新增 refreshSideStats() 守卫式绘制 + 顶层全局 setInterval(3000)（不进 timers 数组）+ 初始化立即调一次 | controller | REQ-003, REQ-004, REQ-005
  Code/Test: crates/saobing-app/app/app.js
- [x] T-003 验证与证据：cargo test / node --check / 静态断言 / cargo fmt 四条登记并跑通，输出落文件 | controller | REQ-006
  Code/Test: crates/saobing-app/src/lib.rs, crates/saobing-app/app/app.js
