Change: QCK-279
Version: v0.1
Spec-Hash: 4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 REL_PRIMARY_RULES 全称开放口径改写＋REL_CLOSURE_Q 规则2＋六入口 schema layer 说明同步＋旧窄化/穷举字面清零 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast.rs, crates/saobing-core/src/cast/calls.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/card_relations.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-002 graph_render_with 每对最小层机械口径：pair_min/pair_layers 预扫描、默认图不整对消失、相对层序虚线标注、has_secondary 改最小层判定 | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-003 cast_prompt_block 同对合并行 g[1..] 标注改组内相对层序，主句永远显示 | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-004 关系表第一关系主行「＋补层」按钮：data-addlayer 渲染＋click handler 规范方向建更高层边＋展开聚焦＋样式 | controller | REQ-004
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/style.css
- [x] T-005 守卫测试同步：全称关键句断言＋旧窄化字面清零＋注入计数；新增无亲缘对图/写章块测试；回归全绿 | controller | REQ-005
  Code/Test: crates/saobing-core/src/cast/merge.rs
