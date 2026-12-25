Change: QCK-297
Version: v0.1
Spec-Hash: 7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-23T18:21:16+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0001-V-002.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-23T18:21:25+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0002-V-001.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-23T18:21:38+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate", "--offline"] exit=0；附件：evidence/0003-V-003.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-23T18:21:53+00:00 V-004 **passed** VERIFIED_CODE/local
  cargo build --offline debug 产物 Finished 成功；cargo test --offline 全绿 core 438/app 9（基线 436/9，+2 新用例：cards_only 停卡、记忆闸卡停续跑补完蓝图再收口），全量输出 /tmp/qck297-test.log；服务未重启（用户硬约束），运行时生效待下次开机；附件：evidence/0004-V-004.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-23T18:22:22+00:00 V-004 **passed** VERIFIED_CODE/local
  cargo test --offline 全绿 core 438/app 9（基线 436/9，+2 新用例：cards_only 停卡上交蓝图、记忆闸卡停续跑补完蓝图确认再收口）；cargo build --offline debug Finished；服务未重启（用户硬约束），运行时生效待下次开机；附件：evidence/0005-V-004.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T12:54:18+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0006-V-002.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T12:54:34+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0007-V-001.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T12:54:34+00:00 V-003 **failed** VERIFIED_CODE/local
  argv=["./sdd", "validate", "--offline"] exit=2；附件：evidence/0008-V-003.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T12:54:58+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate", "--offline"] exit=0；附件：evidence/0009-V-003.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T12:55:10+00:00 V-004 **passed** VERIFIED_CODE/local
  账目回刷重录（非旧证据复用）：当前树 HEAD 26cfc55 上 cargo build --offline Finished dev、cargo test --offline 全绿 core 439/app 9（较本票原录 438/9 多 1 例，来自 QCK-298 新增用例）；本票口径不含运行时冒烟，服务未重启（用户硬约束），运行时生效仍待用户下次开机实测；附件：evidence/0010-V-004.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T18:15:51+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0011-V-001.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T18:15:57+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0012-V-002.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T18:16:02+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate", "--offline"] exit=0；附件：evidence/0013-V-003.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T18:16:16+00:00 V-004 **passed** VERIFIED_CODE/local
  账目回刷重录（非旧证据复用）：HEAD ebb7451 上 cargo build --offline --workspace Finished、cargo test --offline 全绿 core 486/app 11（较本票原录 439/9 增长，来自后续票新增用例）；本票口径不含运行时冒烟，服务未重启（用户硬约束），运行时生效仍待用户下次开机实测；附件：evidence/0014-V-004.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T19:41:52+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0015-V-001.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T19:41:52+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0016-V-002.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T19:41:57+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate", "--offline"] exit=0；附件：evidence/0017-V-003.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-24T19:42:04+00:00 V-004 **passed** VERIFIED_CODE/local
  账目回刷重录：fmt收口后现树 cargo build Finished dev、cargo test --workspace 全绿 core 549/app 12/cli 0，0 failed；不含运行时冒烟，并入收口重启窗口；附件：evidence/0018-V-004.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-25T18:51:45+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0019-V-001.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-25T18:51:46+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0020-V-002.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-25T18:51:51+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate", "--offline"] exit=0；附件：evidence/0021-V-003.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5

- 2026-12-25T18:55:21+00:00 V-004 **passed** VERIFIED_CODE/local
  账目回刷重录（非旧证据复用）：现树 cargo build --offline Finished dev、cargo test --workspace 全绿 565/0；本票不含运行时冒烟，生效并入 Z2b 装载窗口；附件：evidence/0022-V-004.txt；Spec：7be068aaa64ecc0d94815fa79e5c46f6bcc1294e5996fa36ebd328b39c50b9e5
