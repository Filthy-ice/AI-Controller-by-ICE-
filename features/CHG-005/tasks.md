Change: CHG-005
Version: v0.1
Spec-Hash: d1856c49d1ed0a834e3d75464ec522b2302e96b92a5c8c73bf07f51efc2a4ed9

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 n05 新增 outline split/read/write helper 与自动迁移 | controller | REQ-001, REQ-003
  Code/Test: crates/saobing-core/src/novel/n05.rs
- [x] T-002 替换各模块 大纲.md 读写为 helper + 新建/导入拆开落盘 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/novel/n02.rs, crates/saobing-core/src/novel/n03.rs, crates/saobing-core/src/novel/n04.rs, crates/saobing-core/src/novel/n05.rs, crates/saobing-core/src/novel/n06.rs, crates/saobing-core/src/novel/n09.rs, crates/saobing-app/src/lib.rs
- [x] T-003 周边能力覆盖两文件（快照/回滚/残留/账本） | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n06.rs, crates/saobing-core/src/novel/n07.rs, crates/saobing-core/src/novel/n08.rs, crates/saobing-core/src/novel/n18.rs
- [x] T-004 验证：工作区测试 + 本机/临时书拆分往返 | controller | REQ-001, REQ-002, REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/novel/n05.rs
