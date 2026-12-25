Change: QCK-299
Version: v0.1
Spec-Hash: 62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-24T16:53:17+00:00 V-001 **passed** VERIFIED_CODE/static
  静态核验：node --check app.js/dialog.js 通过；index.html 新增 data-sub=fac 页签(:184)与 data-val=fac pane(:352)，势力表移入新 pane(:364)；app.js 有 applySub(:840)/showSub 包装(:864)/jumpFactionTab(:4535)/归属td双击(:4264)；附件：evidence/0001-V-001.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

- 2026-12-24T16:53:22+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0002-V-002.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

- 2026-12-24T17:39:52+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0003-V-002.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

- 2026-12-24T17:40:37+00:00 V-003 **passed** BUSINESS_CONFIRMED/business
  用户截图确认新列序与归属列宽已装载、目检通过（截图 a410bdd3-35cc-4760-9e5b-4639e3a7a31a--0c0677cb-9c74-44d5-8f12-9f90ea6f440e.png）；附件：evidence/0003-V-003.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

- 2026-12-24T18:14:41+00:00 V-001 **passed** VERIFIED_CODE/static
  重绑核验（行号按现树修正）：node --check app.js/dialog.js 通过；index.html data-sub=fac 页签(:184)、data-val=fac pane(:351)、势力表入新 pane(:356)；app.js applySub(:842)/showSub(:857)/jumpFactionTab(:4549)/归属td双击(:4277)；附件：evidence/0005-V-001.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

- 2026-12-24T18:15:33+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0006-V-002.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

- 2026-12-24T19:42:13+00:00 V-001 **passed** VERIFIED_CODE/static
  收口重录：按现树（HEAD 4bdf4cd+fmt）重跑 node --check 与 fac 页签/pane/表/入口静态核验，行号已更新，REQ-001~003 结构齐；附件：evidence/0007-V-001.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

- 2026-12-24T19:42:16+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0008-V-002.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

- 2026-12-25T18:55:22+00:00 V-001 **passed** VERIFIED_CODE/static
  收口重录：按现树 HEAD 976c250 重跑 node --check 与 fac 页签/pane/jumpFactionTab 静态核验，行号已更新；附件：evidence/0009-V-001.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

- 2026-12-25T18:56:24+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0010-V-002.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd
