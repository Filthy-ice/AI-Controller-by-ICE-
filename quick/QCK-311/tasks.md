Change: QCK-311
Version: v0.1
Spec-Hash: 918c0d035ede4a50c4a243a9656bf9a0cf642e30b6e3c52e6c0d1cf4854de727

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 tauri.conf.json app.windows 改为 []（去静态 main 窗，其余字段一字不动） | controller | REQ-001
  Code/Test: crates/saobing-app/tauri.conf.json
- [x] T-002 main.rs setup 顶部 SETUP_RAN 幂等闸＋exists 守卫动态建窗（参数逐项对齐旧 conf） | controller | REQ-002
  Code/Test: crates/saobing-app/src/main.rs
- [x] T-003 main.rs 底部 #[cfg(test)] 源码守卫＋cargo build/test/fmt 三件套 | controller | REQ-003
  Code/Test: crates/saobing-app/src/main.rs
- [ ] T-004 整机空闲门装载（controller 重启＋GUI 换装五项验证）＋二次 activate 竞态复现 | controller | REQ-004
  Code/Test: crates/saobing-app/tauri.conf.json, crates/saobing-app/src/main.rs
