Change: QCK-307
Version: v0.1
Spec-Hash: 409581ac8d07cef36d8e42e94d0ad9b4765da81e7eae9f571099314255932a2a

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 dialog.js：新增 BEGIN/END-QCK307-LOGIC cgGrow 纯函数＋graph_view mount 接线（vb0 解析、growToFit、offs.size 块改无条件扩张、onNMM 实时跟随） | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-app/app/dialog.js
- [x] T-002 node 单测 tests/qck307-graph-grow.test.mjs（cgGrow 断言九支＋源码守卫三支） | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/tests/qck307-graph-grow.test.mjs
