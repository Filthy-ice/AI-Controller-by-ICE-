Change: QCK-328
Version: v0.1
Spec-Hash: 00a7b889180ea0e03df76c00d80537268ca24cc6148155078f33df4272661ad3

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 plan_audit.rs 新增 pub const PLAN_STATE_COMPAT_RULE（成稿 A 条逐字：三子条规则驱动、活动/姿态示意带「不限于所列」开放收尾、零具体物件与部位场景字面），novel_archive_path.rs:995 后与 novel_extend_outline.rs:750 后各追加「状态与活动物理常识硬规则」注入行（format! 占位同步 +1） | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n06/plan_audit.rs, crates/saobing-core/src/novel/n06/novel_archive_path.rs, crates/saobing-core/src/novel/n06/novel_extend_outline.rs
- [x] T-002 audit_plan_plausibility 第一道 base 追加 PLAN_STATE_COMPAT_RULE（照 CONTINUITY_RULES_PLAN 同款模式，:351 之后），第二道 age_base 不加，run_fix_audit/回写链路零改动 | controller | REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/plan_audit.rs
- [x] T-003 n15.rs plan_common_sense_prompt 毛病清单第五条后追加第六/七/八条（成稿 B 三条逐字），其余清单/JSON 段/拿不准口径零改动 | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n15.rs
- [x] T-004 守卫测试：常量三子条判定句（含「独占占用」与「不限于所列」开放收尾）/两处生成注入/核查追加（age_base 不含）/写前第六七八条/禁字表＋具体物件例子字面禁止＋具体部位场景字面禁止＋活动姿态共享类示意须与「不限于所列」同文（防穷举，拼接构造防自命中）；回归 cargo 660/0/1＋新增、fmt 零、node 260 原样、build exit0，日志 /tmp/qck328-*.log | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n06/plan_audit.rs
