Change: QCK-329
Version: v0.1
Spec-Hash: 38d7c7f5f3738dc644f6642183b3eb55d11a7ee79cca631fe1e0594abae7a72a

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 PLAN_STATE_COMPAT_RULE 常量按成稿 A 条四处文本修改：开头三类→四类、①子条句尾接续接触互动扩展句、③之后插入④设定槽位互斥子条全文、通则收尾句补「与设定原文」及「设定槽位」维度；QCK-328 既有三子条判定语义零改动，注入点四处零改动 | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n06/plan_audit.rs
- [x] T-002 n15.rs plan_common_sense_prompt 清单：第六条「却写成仍在用」扩接触互动句，第八条后新增第九条槽位占用冲突条（成稿 B-2 逐字，同风格），其余条目/JSON 段/拿不准口径零改动 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n15.rs
- [x] T-003 守卫测试同步：关键句测试三类→四类（追加设定槽位互斥/占用清单/不得当成空位/性别身份生理不相容/覆盖包裹或占用断言）、写前清单测试三条→四条、脱敏守卫开放收尾计数常量≥5 且新示意词与「不限于所列」同文；回归 cargo 665/0/1 只增不减、fmt 零、node 260 原样、build exit0，日志 /tmp/qck329-*.log | controller | REQ-003, REQ-004
  Code/Test: crates/saobing-core/src/novel/n06/plan_audit.rs
