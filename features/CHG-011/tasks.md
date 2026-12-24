Change: CHG-011
Version: v0.1
Spec-Hash: ed49a79ce03cf70442b92ab561090e995a979295624a628e52b94baaa03071a4

# Tasks（由 tasks.json 生成，勿直接修改）
- [ ] T-001 设置开关「写中补查文笔」（默认开）＋关闭态字节等同单测 | controller | REQ-004
  Code/Test: crates/saobing-app/app/index.html 写作台设置区, crates/saobing-core/src/novel/n14.rs:718
- [ ] T-002 one_scene 场景边界挂接：独立小请求意图＋复用 CHG-010 检索＋本场补充文笔块注入 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/novel/n14.rs:736, crates/saobing-core/src/style/pick.rs
- [ ] T-003 失败安静路径单测（解析失败/空/无服务/单场不阻断）＋全量回归＋提交推送（trailer：CHANGE-ID CHG-011@版本＋Spec-SHA256） | controller | REQ-003, REQ-005
- [ ] T-004 实机一章观测补查命中与时延，另按会话授权 | controller | REQ-001, REQ-003
