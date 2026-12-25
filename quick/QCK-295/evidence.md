Change: QCK-295
Version: v0.1
Spec-Hash: 45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-23T17:39:42+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0001-V-001.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-23T17:39:43+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0002-V-002.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-23T17:39:53+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate"] exit=0；附件：evidence/0003-V-003.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-23T17:40:45+00:00 V-004 **passed** VERIFIED_CODE/local
  真机冒烟：重启后 __ping__=pong、busy=false、novel_import_gate(不存在的书) 返回 ok+paused:false、8083/8089 模型 PID 前后一致(14324/9792)、GUI 窗口 0xe0002b IsViewable；附件：evidence/0004-V-004.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T12:55:20+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0005-V-002.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T12:55:23+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0006-V-001.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T12:55:28+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate"] exit=0；附件：evidence/0007-V-003.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T13:33:16+00:00 V-004 **passed** VERIFIED_CODE/local
  重启窗口真机冒烟：服务新 MainPID 107722 装载 QCK-297/298 构建；__ping__=pong；novel_job_status busy=false；novel_import_gate 不存在书名 ok+paused:false；8089 llama-server pid 11766 重启前后一致；8083 basalt 新起 pid 107854 health ok loaded；GUI qck298-gui pid 108361 窗口 0xe0002b IsViewable；附件：evidence/0008-V-004.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T18:16:52+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0009-V-001.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T18:16:53+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0010-V-002.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T18:16:56+00:00 V-003 **failed** VERIFIED_CODE/local
  argv=["./sdd", "validate"] exit=2；附件：evidence/0011-V-003.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T19:43:03+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0012-V-001.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T19:43:04+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0013-V-002.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T19:43:09+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate"] exit=0；附件：evidence/0014-V-003.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-24T19:44:45+00:00 V-004 **passed** VERIFIED_CODE/local
  收口单Z重启冒烟：controller 503016→802952、GUI 540996→803204（stop→退净→systemd-run z-close-gui）；__ping__=pong、busy=false、8083/8089 PID 187700/11766 不变、health ok+loaded、窗口 IsViewable、无 panic；附件：evidence/0015-V-004.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-25T18:51:37+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0016-V-001.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-25T18:51:37+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0017-V-002.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-25T18:51:38+00:00 V-003 **failed** VERIFIED_CODE/local
  argv=["./sdd", "validate"] exit=2；附件：evidence/0018-V-003.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-25T18:56:04+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate"] exit=0；附件：evidence/0019-V-003.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171

- 2026-12-25T18:56:41+00:00 V-004 **passed** VERIFIED_CODE/local
  账目回刷重录（非旧证据复用）：现树 HEAD 976c250 三段闸续跑链 grep 在位、本批回归 565/0 全绿；12-25 收口单Z真机冒烟历史结论按现树重绑，运行时装载验证并入 Z2b 重启窗口；附件：evidence/0020-V-004.txt；Spec：45988023acfd61c026d7cac5e935717c2735253380b13732e542f2a82a5a3171
