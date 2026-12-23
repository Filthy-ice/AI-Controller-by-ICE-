Change: QCK-294
Version: v0.1
Spec-Hash: 6798ee25d887219e4802e6f699f292610279c4bbeb15be42d670990c98373c2e

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 sdd.py：ref_hashes 助手 + check/record 写 files 映射 + verified 过期判定改逐文件比对与历史豁免 | controller | REQ-001, REQ-002
  Code/Test: tools/sdd.py
- [x] T-002 测试：改写旧语义用例，新增引用文件过期/删除过期/历史豁免/files 落盘四用例 | controller | REQ-004
  Code/Test: tests/test_workflow.py
- [x] T-003 文档：五处现行口径同步新过期语义 | controller | REQ-003
  Code/Test: docs/workflow.md, docs/design-decisions.md, docs/verification.md, AGENTS.md, skills/sdd-feature-delivery/SKILL.md
- [x] T-004 验收：全量/离线 validate 零刷新 + /tmp 副本过期实验并留证 | controller | REQ-002, REQ-004
  Code/Test: tools/sdd.py, tests/test_workflow.py
