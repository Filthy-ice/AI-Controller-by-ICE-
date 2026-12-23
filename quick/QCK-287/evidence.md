Change: QCK-287
Version: v0.1
Spec-Hash: f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-23T12:52:32+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "{ cargo test --offline -p saobing-app 2>&1 | tail -n 25; exit ${PIPESTATUS[0]}; }"] exit=0；附件：evidence/0001-V-001.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T12:52:32+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0002-V-002.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T12:52:32+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'side_stats' crates/saobing-app/src/lib.rs && grep -qF 'fn side_stats()' crates/saobing-app/src/lib.rs && grep -qF \"call('side_stats'\" crates/saobing-app/app/app.js && grep -qF 'setInterval(refreshSideStats, 3000)' crates/saobing-app/app/app.js && ! (grep -n 'timers.push' crates/saobing-app/app/app.js | grep -q 'refreshSideStats') && ! (grep -n 'refreshSideStats' crates/saobing-app/app/app.js | grep -q 'timers') && echo STATIC_ASSERT_OK"] exit=0；附件：evidence/0003-V-003.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T12:52:32+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo fmt -p saobing-app -- --check && echo FMT_OK"] exit=0；附件：evidence/0004-V-004.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T14:26:41+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "{ cargo test --offline -p saobing-app 2>&1 | tail -n 25; exit ${PIPESTATUS[0]}; }"] exit=0；附件：evidence/0005-V-001.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T14:26:41+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0006-V-002.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T14:26:41+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'side_stats' crates/saobing-app/src/lib.rs && grep -qF 'fn side_stats()' crates/saobing-app/src/lib.rs && grep -qF \"call('side_stats'\" crates/saobing-app/app/app.js && grep -qF 'setInterval(refreshSideStats, 3000)' crates/saobing-app/app/app.js && ! (grep -n 'timers.push' crates/saobing-app/app/app.js | grep -q 'refreshSideStats') && ! (grep -n 'refreshSideStats' crates/saobing-app/app/app.js | grep -q 'timers') && echo STATIC_ASSERT_OK"] exit=0；附件：evidence/0007-V-003.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T14:26:41+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo fmt -p saobing-app -- --check && echo FMT_OK"] exit=0；附件：evidence/0008-V-004.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T15:01:04+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "{ cargo test --offline -p saobing-app 2>&1 | tail -n 25; exit ${PIPESTATUS[0]}; }"] exit=0；附件：evidence/0009-V-001.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T15:01:04+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0010-V-002.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T15:01:04+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'side_stats' crates/saobing-app/src/lib.rs && grep -qF 'fn side_stats()' crates/saobing-app/src/lib.rs && grep -qF \"call('side_stats'\" crates/saobing-app/app/app.js && grep -qF 'setInterval(refreshSideStats, 3000)' crates/saobing-app/app/app.js && ! (grep -n 'timers.push' crates/saobing-app/app/app.js | grep -q 'refreshSideStats') && ! (grep -n 'refreshSideStats' crates/saobing-app/app/app.js | grep -q 'timers') && echo STATIC_ASSERT_OK"] exit=0；附件：evidence/0011-V-003.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T15:01:04+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo fmt -p saobing-app -- --check && echo FMT_OK"] exit=0；附件：evidence/0012-V-004.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:11:03+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "{ cargo test --offline -p saobing-app 2>&1 | tail -n 25; exit ${PIPESTATUS[0]}; }"] exit=0；附件：evidence/0013-V-001.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:11:03+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0014-V-002.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:11:03+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'side_stats' crates/saobing-app/src/lib.rs && grep -qF 'fn side_stats()' crates/saobing-app/src/lib.rs && grep -qF \"call('side_stats'\" crates/saobing-app/app/app.js && grep -qF 'setInterval(refreshSideStats, 3000)' crates/saobing-app/app/app.js && ! (grep -n 'timers.push' crates/saobing-app/app/app.js | grep -q 'refreshSideStats') && ! (grep -n 'refreshSideStats' crates/saobing-app/app/app.js | grep -q 'timers') && echo STATIC_ASSERT_OK"] exit=0；附件：evidence/0015-V-003.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:11:04+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo fmt -p saobing-app -- --check && echo FMT_OK"] exit=0；附件：evidence/0016-V-004.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:29:02+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "{ cargo test --offline -p saobing-app 2>&1 | tail -n 25; exit ${PIPESTATUS[0]}; }"] exit=0；附件：evidence/0017-V-001.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:29:02+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0018-V-002.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:29:03+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'side_stats' crates/saobing-app/src/lib.rs && grep -qF 'fn side_stats()' crates/saobing-app/src/lib.rs && grep -qF \"call('side_stats'\" crates/saobing-app/app/app.js && grep -qF 'setInterval(refreshSideStats, 3000)' crates/saobing-app/app/app.js && ! (grep -n 'timers.push' crates/saobing-app/app/app.js | grep -q 'refreshSideStats') && ! (grep -n 'refreshSideStats' crates/saobing-app/app/app.js | grep -q 'timers') && echo STATIC_ASSERT_OK"] exit=0；附件：evidence/0019-V-003.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:29:03+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo fmt -p saobing-app -- --check && echo FMT_OK"] exit=0；附件：evidence/0020-V-004.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:56:40+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "{ cargo test --offline -p saobing-app 2>&1 | tail -n 25; exit ${PIPESTATUS[0]}; }"] exit=0；附件：evidence/0021-V-001.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:56:40+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0022-V-002.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:56:40+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'side_stats' crates/saobing-app/src/lib.rs && grep -qF 'fn side_stats()' crates/saobing-app/src/lib.rs && grep -qF \"call('side_stats'\" crates/saobing-app/app/app.js && grep -qF 'setInterval(refreshSideStats, 3000)' crates/saobing-app/app/app.js && ! (grep -n 'timers.push' crates/saobing-app/app/app.js | grep -q 'refreshSideStats') && ! (grep -n 'refreshSideStats' crates/saobing-app/app/app.js | grep -q 'timers') && echo STATIC_ASSERT_OK"] exit=0；附件：evidence/0023-V-003.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e

- 2026-12-23T16:56:40+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo fmt -p saobing-app -- --check && echo FMT_OK"] exit=0；附件：evidence/0024-V-004.txt；Spec：f383ee2b32a247f0eb0e92e031d0a6986fae41a87f6035be2e24160ea8ce554e
