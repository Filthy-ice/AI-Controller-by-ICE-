Change: CHG-014
Version: v0.1
Spec-Hash: 1f913484cdebeb7c588a79d43799a2c13c0fe410aae2af88a8043b0755022ec1

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-25T18:09:17+00:00 V-001 **passed** VERIFIED_CODE/local
  守卫自查 grep：Dirty=true 赋值点仅 4 setter＋2 note 脏旗（各自伴随 setter），四 setter 全部接 scheduleAutoSave()；node --check 通过；脱敏单测 tests/chg014-logic.test.mjs 置脏聚合＋调度决策＋续排 4 项全过（node --test 12 passed 0 failed）；nvTimelineDirty 属大纲时间线不在四表口径内；附件：evidence/0001-V-001.txt；Spec：1f913484cdebeb7c588a79d43799a2c13c0fe410aae2af88a8043b0755022ec1

- 2026-12-25T18:09:17+00:00 V-002 **passed** VERIFIED_CODE/local
  saveCast 入口/出口置 castAutoSaving＋castSaveInflight Promise 复用杜绝并发双写；保存中再改动置 again→收尾再排一轮；失败路径保留脏旗＋写 castAutoSaveFailMsg 不吞错不风暴重试；syncCastSaveStatus 状态文案（已自动保存 hh:mm:ss／改动将自动保存／失败文案）；cargo test --offline --workspace 561 passed 0 failed；附件：evidence/0002-V-002.txt；Spec：1f913484cdebeb7c588a79d43799a2c13c0fe410aae2af88a8043b0755022ec1

- 2026-12-25T18:09:17+00:00 V-003 **passed** VERIFIED_CODE/local
  index.html 五处 data-castsave 按钮全删（原位置换 data-caststatus span），app.js 监听删除、data-castsave 零残留；onCastAct save 分支保留兜底；revert=loadCastFile 从盘重载语义不变；snap/fsnap/isnap 保存点按钮与行为原样；附件：evidence/0003-V-003.txt；Spec：1f913484cdebeb7c588a79d43799a2c13c0fe410aae2af88a8043b0755022ec1

- 2026-12-25T18:55:21+00:00 V-001 **passed** VERIFIED_CODE/local
  账目回刷重录（非旧证据复用）：现树 HEAD 976c250 上 grep 核对四 setter 全接 scheduleAutoSave、node --check 与 chg014-logic 单测全绿；附件：evidence/0004-V-001.txt；Spec：1f913484cdebeb7c588a79d43799a2c13c0fe410aae2af88a8043b0755022ec1

- 2026-12-25T18:55:21+00:00 V-002 **passed** VERIFIED_CODE/local
  账目回刷重录：现树 castAutoSaving/castSaveInflight 入口出口在位、保存中改动 again 收尾再排一轮、失败路径保脏；附件：evidence/0005-V-002.txt；Spec：1f913484cdebeb7c588a79d43799a2c13c0fe410aae2af88a8043b0755022ec1

- 2026-12-25T18:55:21+00:00 V-003 **passed** VERIFIED_CODE/local
  账目回刷重录：现树 data-castsave 残留 app.js/index.html 均 0、data-caststatus 状态位 4 处、保存点/还原入口 cast:snap(snapback) 保留；附件：evidence/0006-V-003.txt；Spec：1f913484cdebeb7c588a79d43799a2c13c0fe410aae2af88a8043b0755022ec1
