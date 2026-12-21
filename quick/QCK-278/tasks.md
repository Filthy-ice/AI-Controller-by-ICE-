Change: QCK-278
Version: v0.1
Spec-Hash: 1fd7e043e89bbb3ad3b66a65de49bc9500298698fa3b0eb96444a06c83168184

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 cast.rs REL_PRIMARY_RULES 血亲明写第二层也保存口径细化＋norm_layer＋六入口注入与 calls.rs 闭包同步＋旧字面清零 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast.rs, crates/saobing-core/src/cast/calls.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/cast/card_relations.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-002 layer 全链路机械保留：merge 建边/carry、sanitize/flip、relations/scan_core/refine/card_relations/update/relation_audit/prompt_graph 建边与回填＋六入口提示词要求输出 layer | controller | REQ-002
  Code/Test: crates/saobing-core/src/cast.rs, crates/saobing-core/src/cast/merge.rs, crates/saobing-core/src/cast/relations.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/card_relations.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast/relation_audit.rs, crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-003 cast_prompt_block 同对多层合并单行（第一关系主句＋第二/第三关系行内标注） | controller | REQ-003
  Code/Test: crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-004 graph_render 默认仅第一层＋graph_render_all 全层虚线与 has_secondary＋cast_view 返回 mermaid_all/dot_all/has_secondary | controller | REQ-004
  Code/Test: crates/saobing-core/src/cast/prompt_graph.rs, crates/saobing-app/src/cast_ui.rs
- [x] T-005 前端：关系表分组折叠＋layer 下拉＋buildCastOut/saveCast/eadd 保留 layer＋关系图「显示第二关系」开关与虚线 SVG 渲染与样式 | controller | REQ-005
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js, crates/saobing-app/app/style.css
- [x] T-006 守卫测试与回归收尾：core 新增 5 项守卫＋sanitize 机械守护改向＋core/app 回归与 build/fmt/node check 全绿 | controller | REQ-006
  Code/Test: crates/saobing-core/src/cast/merge.rs
