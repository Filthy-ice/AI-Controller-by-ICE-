Change: QCK-299
Version: v0.1
Spec-Hash: 62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-24T16:53:17+00:00 V-001 **passed** VERIFIED_CODE/static
  静态核验：node --check app.js/dialog.js 通过；index.html 新增 data-sub=fac 页签(:184)与 data-val=fac pane(:352)，势力表移入新 pane(:364)；app.js 有 applySub(:840)/showSub 包装(:864)/jumpFactionTab(:4535)/归属td双击(:4264)；附件：evidence/0001-V-001.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd

- 2026-12-24T16:53:22+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0002-V-002.txt；Spec：62ade61e48b88352892862afbcd7ceea3e80a54ee8cb2119eea5f411e74b18cd
