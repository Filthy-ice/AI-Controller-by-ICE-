Change: QCK-296
Version: v0.1
Spec-Hash: 082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-23T18:05:03+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0001-V-001.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

- 2026-12-23T18:05:04+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0002-V-002.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

- 2026-12-23T18:05:09+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate", "--offline"] exit=0；附件：evidence/0003-V-003.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

- 2026-12-23T18:05:09+00:00 V-004 **passed** VERIFIED_CODE/local
  cargo build --offline debug 产物成功；服务未重启（用户硬约束），运行时生效待用户重启窗口；附件：evidence/0004-V-004.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

- 2026-12-24T19:39:44+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0005-V-001.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

- 2026-12-24T19:39:45+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=1；附件：evidence/0006-V-002.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

- 2026-12-24T19:39:50+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate", "--offline"] exit=0；附件：evidence/0007-V-003.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

- 2026-12-24T19:41:10+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline"] exit=0；附件：evidence/0008-V-001.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

- 2026-12-24T19:41:11+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check"] exit=0；附件：evidence/0009-V-002.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

- 2026-12-24T19:41:16+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["./sdd", "validate", "--offline"] exit=0；附件：evidence/0010-V-003.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96

- 2026-12-24T19:41:16+00:00 V-004 **passed** VERIFIED_CODE/local
  收口重绑：按现树（fmt收口后）重核——cargo build --offline debug 产物成功（/tmp/z-build1.log）；服务当时未重启系用户硬约束，运行时生效并入本批次收口重启窗口；附件：evidence/0011-V-004.txt；Spec：082ba2357e50190d76e6d9d91e8b83c1adec9c34e98e41fbf18418710580da96
