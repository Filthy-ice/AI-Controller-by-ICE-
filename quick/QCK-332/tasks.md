Change: QCK-332
Version: v0.1
Spec-Hash: 7a1e9742397ec62fc9e1fbbb6234737495cf4016db06a7f7d756fc8a6041cc0d

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 core 词表与语义：cast.rs NROLE_WORDS 扩九词（norm_nrole 逻辑不动）＋merge.rs sanitize nrole 改 trim 非空即保留/空删键＋refine.rs ROLE_INFER_Q 九词各一句判定定义＋男主/女主优先规则句（parse/apply 零改动）＋prompt_graph.rs nrole_decl_line people 段改 trim 非空即拼、自定义词原词照拼 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/cast.rs, crates/saobing-core/src/cast/merge.rs, crates/saobing-core/src/cast/refine.rs, crates/saobing-core/src/cast/prompt_graph.rs
- [x] T-002 前端可编辑组合框与十类分级：app.js nrole 单元格 select 改 input[list=nrole-dl]（change+blur 提交、空串删字段、manual 置真、重渲染）＋NROLE_WORDS/SORT_ORDER/CLS 扩九词＋nrClass 词外落 nr-custom＋sortPeopleByRole 三块＋rankPerson 新五档＋图例/节点/徽标覆盖十类；index.html 全局 datalist 九项；style.css 五组新变量×双主题＋行/徽标/节点/图例规则 | controller | REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/app.js, crates/saobing-app/app/index.html, crates/saobing-app/app/style.css
- [x] T-003 守卫测试与回归：rust 四组（norm_nrole 九词/sanitize 自定义词/decl 原词照拼/parse 词外丢弃）＋node qck331-nrole 改组合框断言、chg013 新块序、chg032 新档（数量只增不减）＋回归四件套 cargo 680/0/1、node 274、fmt 零、build exit0，日志 /tmp/qck332-*.log | controller | REQ-004, REQ-005
  Code/Test: crates/saobing-app/app/tests/qck331-nrole.test.mjs, crates/saobing-app/app/tests/chg013-logic.test.mjs, crates/saobing-app/app/tests/chg032-map-enhance.test.mjs
