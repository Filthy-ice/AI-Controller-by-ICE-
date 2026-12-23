Change: QCK-292
Version: v0.1
Spec-Hash: 07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-23T16:22:36+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "qck292_think_budget_guard"] exit=0；附件：evidence/0001-V-002.txt；Spec：07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

- 2026-12-23T16:22:37+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--check"] exit=0；附件：evidence/0002-V-003.txt；Spec：07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

- 2026-12-23T16:22:37+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "--offline", "-p", "saobing-app", "-p", "saobing-core", "-p", "saobing-cli"] exit=0；附件：evidence/0003-V-004.txt；Spec：07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

- 2026-12-23T16:22:40+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0004-V-001.txt；Spec：07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

- 2026-12-23T16:22:42+00:00 V-005 **passed** VERIFIED_CODE/local
  cargo build --offline（debug 三crate）与 cargo build --release --offline 均 Finished，exit=0，日志 /tmp/qck292-build.log；附件：evidence/0005-V-005.txt；Spec：07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

- 2026-12-23T16:58:01+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0006-V-001.txt；Spec：07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

- 2026-12-23T16:58:01+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "qck292_think_budget_guard"] exit=0；附件：evidence/0007-V-002.txt；Spec：07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

- 2026-12-23T16:58:02+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--check"] exit=0；附件：evidence/0008-V-003.txt；Spec：07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

- 2026-12-23T16:58:02+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "--offline", "-p", "saobing-app", "-p", "saobing-core", "-p", "saobing-cli"] exit=0；附件：evidence/0009-V-004.txt；Spec：07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c

- 2026-12-23T16:58:02+00:00 V-005 **passed** VERIFIED_CODE/local
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0010-V-005.txt；Spec：07716e575782af0dc15d16546f7cd94e69343fe9f055bc125e4ac492ae109d6c
