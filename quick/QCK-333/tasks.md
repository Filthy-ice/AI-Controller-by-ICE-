Change: QCK-333
Version: v0.1
Spec-Hash: e2178b27aa7956fefb139de0eddc9c790fbffa9529ca7a47f5cdd55a404fdad4

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 refine.rs mode 拆分：RoleInferMode 枚举＋cast.rs re-export＋novel_cast_infer_roles 签名加 mode＋提示词组装抽 build_role_infer_q＋important 补缺抽 apply_fac_important＋函数体三 mode 分流（Roles 跳势力加载只回填 nrole／Facs 空表早退只补 important／Both 现状）＋进度消息文案分流＋既有测试调用点补实参 | controller | REQ-001
  Code/Test: crates/saobing-core/src/cast/refine.rs
- [x] T-002 三挂点与调用点同步：with_cast_in_import.rs 挂点 A（pre_gate_cast_repair 末尾第六步 Roles，0.58+0.06×pc，guarded，port=0 照尝试）＋挂点 B（gate_faction 分支旧轮改 Facs、label「推理主要势力」、act_log/注释同步、位置与 0.67+0.02×pc 不变）＋挂点 C（_with_cast_in_import_guarded Ok 臂 phase==All 跑 Both，0.96+0.03×pc，act_log only）；novel_create.rs 开书探测与 novel_ui.rs 手动 RPC 补 Both 实参 | controller | REQ-002
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-003 测试与回归：rust 新增（build_role_infer_q 三 mode 提示词断言／apply_fac_important 只填空缺不覆盖手动表外跳过／Facs 空表早退不调模型）＋源码守卫（wrapper Ok 臂 All 条件含 Both 轮、gate_faction 分支含 Facs、pre_gate_cast_repair 含 Roles、1 定义 4 调用计数不破）＋回归四件套 cargo 683/0/1、node 276 持平、fmt 零、build exit0，日志 /tmp/qck333-*.log | controller | REQ-003, REQ-004, REQ-005
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
