Change: CHG-002
Version: v0.2
Spec-Hash: fe76f660c1950dc53f7fa1eff10b2ff8be4970e039b8568ba09cab378783124f

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-16T14:55:48+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0001-V-001.txt；Spec：24c28bd5414ffd0bb5b740571905c5f9d948fdc7857f9ab2ca8d89fcd65dfc8b

- 2026-12-16T14:55:52+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0002-V-002.txt；Spec：24c28bd5414ffd0bb5b740571905c5f9d948fdc7857f9ab2ca8d89fcd65dfc8b

- 2026-12-16T14:56:06+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0003-V-001.txt；Spec：24c28bd5414ffd0bb5b740571905c5f9d948fdc7857f9ab2ca8d89fcd65dfc8b

- 2026-12-16T14:56:09+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0004-V-002.txt；Spec：24c28bd5414ffd0bb5b740571905c5f9d948fdc7857f9ab2ca8d89fcd65dfc8b

- 2026-12-16T15:04:44+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0005-V-001.txt；Spec：fe76f660c1950dc53f7fa1eff10b2ff8be4970e039b8568ba09cab378783124f

- 2026-12-16T15:04:50+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0006-V-002.txt；Spec：fe76f660c1950dc53f7fa1eff10b2ff8be4970e039b8568ba09cab378783124f

- 2026-12-16T16:40:30+00:00 V-003 **passed** VERIFIED_RUNTIME/production
  实机使用导入/人物表迁移/去重按钮，后续问题已由 QCK-002/003/004 修复确认；附件：evidence/0007-V-003.txt；Spec：fe76f660c1950dc53f7fa1eff10b2ff8be4970e039b8568ba09cab378783124f

- 2026-12-16T16:40:37+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0008-V-001.txt；Spec：fe76f660c1950dc53f7fa1eff10b2ff8be4970e039b8568ba09cab378783124f

- 2026-12-16T16:40:39+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=101；附件：evidence/0009-V-002.txt；Spec：fe76f660c1950dc53f7fa1eff10b2ff8be4970e039b8568ba09cab378783124f

- 2026-12-16T16:40:54+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0010-V-002.txt；Spec：fe76f660c1950dc53f7fa1eff10b2ff8be4970e039b8568ba09cab378783124f
