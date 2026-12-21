Change: QCK-277
Version: v0.1
Spec-Hash: 2325b61b66bafdd3a775a2501a6d38566f4848b73800eb9b5c2a8d5d0c904fed

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-21T15:33:19+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0001-V-001.txt；Spec：2325b61b66bafdd3a775a2501a6d38566f4848b73800eb9b5c2a8d5d0c904fed

- 2026-12-21T15:33:22+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0002-V-002.txt；Spec：2325b61b66bafdd3a775a2501a6d38566f4848b73800eb9b5c2a8d5d0c904fed

- 2026-12-21T15:33:22+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0003-V-003.txt；Spec：2325b61b66bafdd3a775a2501a6d38566f4848b73800eb9b5c2a8d5d0c904fed

- 2026-12-21T15:33:22+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0004-V-004.txt；Spec：2325b61b66bafdd3a775a2501a6d38566f4848b73800eb9b5c2a8d5d0c904fed

- 2026-12-21T15:33:23+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0005-V-005.txt；Spec：2325b61b66bafdd3a775a2501a6d38566f4848b73800eb9b5c2a8d5d0c904fed

- 2026-12-21T15:33:23+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0006-V-006.txt；Spec：2325b61b66bafdd3a775a2501a6d38566f4848b73800eb9b5c2a8d5d0c904fed
