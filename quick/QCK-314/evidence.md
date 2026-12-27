Change: QCK-314
Version: v0.1
Spec-Hash: f14f98304d8621d22de735910f30f4ec098262f31b1b897be8ee839118f3706a

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T07:21:27+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo build --offline exit0（2.05s Finished，前端编译期嵌入重链）；既有 3 条未使用 import 警告为 CHG-032 在制品遗留非本票引入。日志 /tmp/qck314-build.log；附件：evidence/0001-V-001.txt；Spec：f14f98304d8621d22de735910f30f4ec098262f31b1b897be8ee839118f3706a

- 2026-12-27T07:21:27+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --offline --workspace 全绿（core 620/0failed/1ignored＋app 14＋3，exit0）；cargo fmt --check 零漂移（0 行）。日志 /tmp/qck314-test.log、/tmp/qck314-fmt.log；附件：evidence/0002-V-002.txt；Spec：f14f98304d8621d22de735910f30f4ec098262f31b1b897be8ee839118f3706a

- 2026-12-27T07:21:27+00:00 V-003 **passed** VERIFIED_CODE/local
  node --test 188/188 全绿（含新守卫 qck314-cast-toolbar.test.mjs 12 支，全脱敏）；范围核验：本票仅触碰 app.js/index.html＋新测试，后端 Rust 与 dialog.js 零改动（mtime 早于建票直证）。日志 /tmp/qck314-node.log；附件：evidence/0003-V-003.txt；Spec：f14f98304d8621d22de735910f30f4ec098262f31b1b897be8ee839118f3706a

- 2026-12-27T07:59:57+00:00 V-001 **passed** VERIFIED_CODE/local
  QCK-314 V-001 cargo build 阶段二复验证据（2026-12-27）；附件：evidence/0004-V-001.txt；Spec：f14f98304d8621d22de735910f30f4ec098262f31b1b897be8ee839118f3706a

- 2026-12-27T07:59:57+00:00 V-002 **passed** VERIFIED_CODE/local
  QCK-314 V-002 cargo test + fmt 阶段二复跑证据（2026-12-27 15:55）；附件：evidence/0005-V-002.txt；Spec：f14f98304d8621d22de735910f30f4ec098262f31b1b897be8ee839118f3706a

- 2026-12-27T07:59:57+00:00 V-003 **passed** VERIFIED_CODE/local
  QCK-314 V-003 node 全量＋守卫阶段二复跑证据（2026-12-27 15:55）；附件：evidence/0006-V-003.txt；Spec：f14f98304d8621d22de735910f30f4ec098262f31b1b897be8ee839118f3706a

- 2026-12-27T07:59:57+00:00 V-004 **passed** VERIFIED_CODE/local
  QCK-314 V-004 装载机械验证证据（required:false，阶段二补录）；附件：evidence/0007-V-004.txt；Spec：f14f98304d8621d22de735910f30f4ec098262f31b1b897be8ee839118f3706a
