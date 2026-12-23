Change: QCK-277
Version: v0.2
Spec-Hash: bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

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

- 2026-12-21T15:40:15+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0007-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T15:40:20+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0008-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T15:40:21+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0009-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T15:40:21+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0010-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T15:40:21+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0011-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T15:40:22+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0012-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:07:30+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0013-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:07:33+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0014-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:07:34+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0015-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:07:34+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0016-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:07:34+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0017-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:07:34+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0018-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:30:25+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0019-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:30:28+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0020-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:30:28+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0021-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:30:28+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0022-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:30:29+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0023-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:30:29+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0024-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:58:51+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0025-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:58:54+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0026-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:58:55+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0027-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:58:55+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0028-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:58:55+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0029-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-21T16:58:55+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0030-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:25:35+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0031-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:25:38+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0032-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:25:38+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0033-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:25:38+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0034-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:25:38+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0035-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:25:39+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0036-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:59:07+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0037-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:59:10+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0038-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:59:10+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0039-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:59:10+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0040-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:59:11+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0041-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T12:59:11+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0042-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:43:31+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0043-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:43:34+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0044-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:43:35+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0045-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:43:35+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0046-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:43:35+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0047-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:43:35+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0048-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:50:32+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0049-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:50:35+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0050-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:50:35+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0051-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:50:35+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0052-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:50:36+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0053-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T14:50:36+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0054-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T15:28:04+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0055-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T15:28:07+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0056-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T15:28:07+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0057-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T15:28:07+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0058-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T15:28:07+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0059-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T15:28:08+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0060-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:48:39+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0061-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:48:42+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0062-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:48:43+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0063-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:48:43+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0064-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:48:43+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0065-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:48:43+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0066-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:54:42+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0067-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:54:44+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0068-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:54:45+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0069-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:54:45+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0070-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:54:45+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0071-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-22T16:54:45+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0072-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T13:06:16+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0073-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T13:06:19+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0074-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T13:06:19+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0075-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T13:06:19+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0076-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T13:06:19+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0077-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T13:06:20+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0078-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:20:08+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0079-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:20:11+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0080-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:20:12+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0081-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:20:12+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0082-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:20:12+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0083-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:20:12+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0084-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:58:58+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0085-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:59:01+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0086-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:59:01+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0087-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:59:01+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0088-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:59:02+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0089-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T14:59:02+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0090-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:09:55+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0091-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:09:58+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0092-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:09:58+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0093-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:09:58+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0094-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:09:58+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0095-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:09:58+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0096-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:27:00+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0097-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:27:03+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0098-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:27:03+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0099-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:27:03+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0100-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:27:03+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0101-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:27:04+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0102-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:54:30+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 2>&1 | tail -3; cargo test -p saobing-core --lib >/dev/null 2>&1"] exit=0；附件：evidence/0103-V-001.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:54:33+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app 2>&1 | grep 'test result'; cargo test -p saobing-app >/dev/null 2>&1"] exit=0；附件：evidence/0104-V-002.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:54:33+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -2; cargo build --workspace >/dev/null 2>&1; node --check crates/saobing-app/app/app.js && echo NODE_CHECK_OK"] exit=0；附件：evidence/0105-V-003.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:54:33+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rq '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src && echo OLD_WORDING_CLEARED"] exit=0；附件：evidence/0106-V-004.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:54:34+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 2>&1 | tail -3; cargo test -p saobing-core --lib sanitizer_is_mechanical 2>&1 | tail -3; cargo test -p saobing-core --lib 第一关系优先口径注入与旧并存字面清零 >/dev/null 2>&1 && cargo test -p saobing-core --lib sanitizer_is_mechanical >/dev/null 2>&1"] exit=0；附件：evidence/0107-V-005.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03

- 2026-12-23T16:54:34+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-app cast_save 2>&1 | tail -3; cargo test -p saobing-app cast_save >/dev/null 2>&1"] exit=0；附件：evidence/0108-V-006.txt；Spec：bc1021ed0b79d3b7c72b55d970d9cf0f905d01e0bd49d1fd29207a57da621e03
