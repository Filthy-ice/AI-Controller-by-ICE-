Change: QCK-301
Version: v0.1
Spec-Hash: f0b93553e0d1eca16affa053afbca5c230aeeda7b78ce8b44d0ad8a85fd1b9ed

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-24T18:07:17+00:00 V-001 **passed** VERIFIED_CODE/static
  node --check app.js 通过；明按钮改为 affilTxt||hasEv||facExist 条件渲染（app.js:4247）；index.html data-min=160（:333）；势力 fadd/fdel/feadd/fedel 四 handler 末尾已有 renderCastEditors()（实测 grep，未重复加）；cargo test --offline --workspace 退出码0，497 passed 0 failed（日志 quick/QCK-301/evidence/0001-V-001.txt）；附件：evidence/0001-V-001.txt；Spec：f0b93553e0d1eca16affa053afbca5c230aeeda7b78ce8b44d0ad8a85fd1b9ed
