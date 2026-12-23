Change: QCK-293
Version: v0.1
Spec-Hash: 0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-23T16:45:51+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "分段导入"] exit=0；附件：evidence/0001-V-001.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:45:51+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--check"] exit=0；附件：evidence/0002-V-003.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:45:52+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0003-V-004.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:45:57+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0004-V-002.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:45:59+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "--offline"] exit=0；附件：evidence/0005-V-005.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:49:08+00:00 V-006 **passed** VERIFIED_CODE/local
  真机冒烟：重启后 __ping__=pong、busy=false、novel_import_gate(不存在的书) 返回 paused:false 不崩、8083/8089 模型 PID 前后一致、GUI 窗口 IsViewable；附件：evidence/0006-V-006.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:58:14+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "分段导入"] exit=0；附件：evidence/0007-V-001.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:58:17+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0008-V-002.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:58:18+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--check"] exit=0；附件：evidence/0009-V-003.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:58:18+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0010-V-004.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:58:18+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "--offline"] exit=0；附件：evidence/0011-V-005.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d

- 2026-12-23T16:58:18+00:00 V-006 **passed** VERIFIED_CODE/local
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0012-V-006.txt；Spec：0ab307055802fba75842870e520e1c5bb13b0fc8a5825ae209070e2475e5ae6d
