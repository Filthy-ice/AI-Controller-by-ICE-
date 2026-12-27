Change: CHG-033
Version: v0.1
Spec-Hash: 12ab7271905f555ce60b6988290ab0aecee2995773ec4b4240e1a044b0c5739c

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 faction_dedup 模块＋提示词外置注册＋解析校验 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/faction_dedup.rs, crates/saobing-core/src/cast.rs, crates/saobing-core/src/cast/faction.rs, crates/saobing-core/src/prompts.rs, crates/saobing-core/src/prompt_defaults/faction_dedup.md
- [x] T-002 导入顺序闸＋续跑拒收＋重跑幂等＋增量入口闸 | controller | REQ-002, REQ-005
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/reconcile.rs, crates/saobing-core/src/novel/n24.rs, crates/saobing-core/src/cast/items.rs
- [x] T-003 命令注册＋GUI 按钮/弹框/徽标＋合并应用与解绑 | controller | REQ-003, REQ-004
  Code/Test: crates/saobing-app/src/cast_ui.rs, crates/saobing-app/src/lib.rs, crates/saobing-app/src/novel_ui.rs, crates/saobing-app/app/app.js, crates/saobing-app/app/index.html, crates/saobing-app/app/dialog.js
- [x] T-004 Rust＋node 全入口守卫 | controller | REQ-006
  Code/Test: crates/saobing-app/app/tests/chg033-faction-dedup.test.mjs, crates/saobing-core/src/cast/faction_dedup.rs
- [x] T-005 验证链＋票面收口＋提交推送（不装载） | controller | REQ-006
  Code/Test: features/CHG-033/spec.md, features/CHG-033/design.md, features/CHG-033/tasks.json, features/CHG-033/traceability.json
