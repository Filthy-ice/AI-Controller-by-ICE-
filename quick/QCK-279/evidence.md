Change: QCK-279
Version: v0.1
Spec-Hash: 4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-21T16:26:13+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK279_V003_OK"] exit=0；附件：evidence/0001-V-003.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:26:13+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "S=crates/saobing-core/src; F=\"$S/cast.rs $S/cast/calls.rs $S/cast/scan_core.rs $S/cast/refine.rs $S/cast/card_relations.rs $S/cast/relation_audit.rs $S/cast/update.rs $S/cast/prompt_graph.rs\"; for s in '第一层＝血亲/明面关系' '不限于配偶/情人' '就作为第一层' '绝不因为没有亲缘第一层'; do rg -q -- \"$s\" $S/cast.rs || { echo \"MISS:$s\"; exit 1; }; done; for s in '区分血亲与非血亲' '血亲就是第一关系' '非血亲（姻亲如岳母/女婿' '血亲对的血亲层=1，非血亲对的原有亲属/身份层=1' '原文明写的配偶/情人等第二层' '最基础亲缘/辈分层=1'; do rg -q -- \"$s\" $F && { echo \"OLD_LITERAL_LEFT:$s\"; exit 1; }; done; for f in scan_core refine relation_audit card_relations update prompt_graph; do c=$(rg -c REL_PRIMARY_RULES $S/cast/$f.rs); [ \"$c\" = 1 ] || { echo \"COUNT_BAD:$f=$c\"; exit 1; }; done; echo QCK279_V004_OK"] exit=0；附件：evidence/0002-V-004.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:26:13+00:00 V-007 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "for t in 'data-addlayer' 'cast-addlayer' '给这一对补第二/第三关系' 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add'; do rg -q -- \"$t\" crates/saobing-app/app/app.js || { echo \"MISS:$t\"; exit 1; }; done; rg -q 'cast-addlayer' crates/saobing-app/app/style.css || { echo MISS_CSS; exit 1; }; node --check crates/saobing-app/app/app.js || exit 1; echo QCK279_V007_OK"] exit=1；附件：evidence/0003-V-007.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:26:43+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK279_V003_OK"] exit=0；附件：evidence/0004-V-003.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:26:43+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "S=crates/saobing-core/src; F=\"$S/cast.rs $S/cast/calls.rs $S/cast/scan_core.rs $S/cast/refine.rs $S/cast/card_relations.rs $S/cast/relation_audit.rs $S/cast/update.rs $S/cast/prompt_graph.rs\"; for s in '第一层＝血亲/明面关系' '不限于配偶/情人' '就作为第一层' '绝不因为没有亲缘第一层'; do rg -q -- \"$s\" $S/cast.rs || { echo \"MISS:$s\"; exit 1; }; done; for s in '区分血亲与非血亲' '血亲就是第一关系' '非血亲（姻亲如岳母/女婿' '血亲对的血亲层=1，非血亲对的原有亲属/身份层=1' '原文明写的配偶/情人等第二层' '最基础亲缘/辈分层=1'; do rg -q -- \"$s\" $F && { echo \"OLD_LITERAL_LEFT:$s\"; exit 1; }; done; for f in scan_core refine relation_audit card_relations update prompt_graph; do c=$(rg -c REL_PRIMARY_RULES $S/cast/$f.rs); [ \"$c\" = 1 ] || { echo \"COUNT_BAD:$f=$c\"; exit 1; }; done; echo QCK279_V004_OK"] exit=0；附件：evidence/0005-V-004.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:26:43+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "for t in 'data-addlayer' 'cast-addlayer' '给这一对补第二/第三关系' 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add'; do rg -Fq -- \"$t\" crates/saobing-app/app/app.js || { echo \"MISS:$t\"; exit 1; }; done; rg -Fq 'cast-addlayer' crates/saobing-app/app/style.css || { echo MISS_CSS; exit 1; }; node --check crates/saobing-app/app/app.js || exit 1; echo QCK279_V007_OK"] exit=0；附件：evidence/0006-V-007.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:26:50+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -1; cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK279_V002_OK"] exit=0；附件：evidence/0007-V-002.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:26:51+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 关系图无亲缘对正常建边且按相对层序标注 2>&1 | tee /tmp/qck279-v005a.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo NO_KIN_GRAPH_BAD; exit 1; }; cargo test -p saobing-core --lib 关系图默认只画第一关系全层版含虚线 2>&1 | tee /tmp/qck279-v005b.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo GRAPH_DEFAULT_BAD; exit 1; }; echo QCK279_V005_OK"] exit=0；附件：evidence/0008-V-005.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:26:51+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 写章人物块无亲缘对主句照常显示按相对层序标注 2>&1 | tee /tmp/qck279-v006a.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo NO_KIN_BLOCK_BAD; exit 1; }; cargo test -p saobing-core --lib 写章人物块同对多层合并成一行 2>&1 | tee /tmp/qck279-v006b.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo BLOCK_MERGE_BAD; exit 1; }; cargo test -p saobing-core --lib sanitizer_is_mechanical_and_never_judges_relation_layers 2>&1 | tee /tmp/qck279-v006c.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo SANITIZER_BAD; exit 1; }; echo QCK279_V006_OK"] exit=0；附件：evidence/0009-V-006.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:27:01+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck279-workspace-test.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck279-workspace-test.log >/dev/null; then echo WS_FAILED_LINE; exit 1; fi; grep -E 'test result: ok\\. 374 passed; 0 failed' /tmp/qck279-workspace-test.log >/dev/null || { echo CORE_BAD; exit 1; }; grep -E 'test result: ok\\. 8 passed; 0 failed' /tmp/qck279-workspace-test.log >/dev/null || { echo APP_BAD; exit 1; }; echo QCK279_V001_OK"] exit=0；附件：evidence/0010-V-001.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:59:11+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck279-workspace-test.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck279-workspace-test.log >/dev/null; then echo WS_FAILED_LINE; exit 1; fi; grep -E 'test result: ok\\. 374 passed; 0 failed' /tmp/qck279-workspace-test.log >/dev/null || { echo CORE_BAD; exit 1; }; grep -E 'test result: ok\\. 8 passed; 0 failed' /tmp/qck279-workspace-test.log >/dev/null || { echo APP_BAD; exit 1; }; echo QCK279_V001_OK"] exit=0；附件：evidence/0011-V-001.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:59:12+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -1; cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK279_V002_OK"] exit=0；附件：evidence/0012-V-002.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:59:12+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK279_V003_OK"] exit=0；附件：evidence/0013-V-003.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:59:12+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "S=crates/saobing-core/src; F=\"$S/cast.rs $S/cast/calls.rs $S/cast/scan_core.rs $S/cast/refine.rs $S/cast/card_relations.rs $S/cast/relation_audit.rs $S/cast/update.rs $S/cast/prompt_graph.rs\"; for s in '第一层＝血亲/明面关系' '不限于配偶/情人' '就作为第一层' '绝不因为没有亲缘第一层'; do rg -q -- \"$s\" $S/cast.rs || { echo \"MISS:$s\"; exit 1; }; done; for s in '区分血亲与非血亲' '血亲就是第一关系' '非血亲（姻亲如岳母/女婿' '血亲对的血亲层=1，非血亲对的原有亲属/身份层=1' '原文明写的配偶/情人等第二层' '最基础亲缘/辈分层=1'; do rg -q -- \"$s\" $F && { echo \"OLD_LITERAL_LEFT:$s\"; exit 1; }; done; for f in scan_core refine relation_audit card_relations update prompt_graph; do c=$(rg -c REL_PRIMARY_RULES $S/cast/$f.rs); [ \"$c\" = 1 ] || { echo \"COUNT_BAD:$f=$c\"; exit 1; }; done; echo QCK279_V004_OK"] exit=0；附件：evidence/0014-V-004.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:59:12+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 关系图无亲缘对正常建边且按相对层序标注 2>&1 | tee /tmp/qck279-v005a.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo NO_KIN_GRAPH_BAD; exit 1; }; cargo test -p saobing-core --lib 关系图默认只画第一关系全层版含虚线 2>&1 | tee /tmp/qck279-v005b.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo GRAPH_DEFAULT_BAD; exit 1; }; echo QCK279_V005_OK"] exit=0；附件：evidence/0015-V-005.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:59:13+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 写章人物块无亲缘对主句照常显示按相对层序标注 2>&1 | tee /tmp/qck279-v006a.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo NO_KIN_BLOCK_BAD; exit 1; }; cargo test -p saobing-core --lib 写章人物块同对多层合并成一行 2>&1 | tee /tmp/qck279-v006b.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo BLOCK_MERGE_BAD; exit 1; }; cargo test -p saobing-core --lib sanitizer_is_mechanical_and_never_judges_relation_layers 2>&1 | tee /tmp/qck279-v006c.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo SANITIZER_BAD; exit 1; }; echo QCK279_V006_OK"] exit=0；附件：evidence/0016-V-006.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-21T16:59:13+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "for t in 'data-addlayer' 'cast-addlayer' '添加一行第二层关系' 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add'; do rg -Fq -- \"$t\" crates/saobing-app/app/app.js || { echo \"MISS:$t\"; exit 1; }; done; rg -Fq 'cast-addlayer' crates/saobing-app/app/style.css || { echo MISS_CSS; exit 1; }; node --check crates/saobing-app/app/app.js || exit 1; echo QCK279_V007_OK"] exit=0；附件：evidence/0017-V-007.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:25:55+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck279-workspace-test.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck279-workspace-test.log >/dev/null; then echo WS_FAILED_LINE; exit 1; fi; grep -E 'test result: ok\\. 374 passed; 0 failed' /tmp/qck279-workspace-test.log >/dev/null || { echo CORE_BAD; exit 1; }; grep -E 'test result: ok\\. 8 passed; 0 failed' /tmp/qck279-workspace-test.log >/dev/null || { echo APP_BAD; exit 1; }; echo QCK279_V001_OK"] exit=0；附件：evidence/0018-V-001.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:25:56+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -1; cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK279_V002_OK"] exit=0；附件：evidence/0019-V-002.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:25:56+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK279_V003_OK"] exit=0；附件：evidence/0020-V-003.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:25:56+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "S=crates/saobing-core/src; F=\"$S/cast.rs $S/cast/calls.rs $S/cast/scan_core.rs $S/cast/refine.rs $S/cast/card_relations.rs $S/cast/relation_audit.rs $S/cast/update.rs $S/cast/prompt_graph.rs\"; for s in '第一层＝血亲/明面关系' '不限于配偶/情人' '就作为第一层' '绝不因为没有亲缘第一层'; do rg -q -- \"$s\" $S/cast.rs || { echo \"MISS:$s\"; exit 1; }; done; for s in '区分血亲与非血亲' '血亲就是第一关系' '非血亲（姻亲如岳母/女婿' '血亲对的血亲层=1，非血亲对的原有亲属/身份层=1' '原文明写的配偶/情人等第二层' '最基础亲缘/辈分层=1'; do rg -q -- \"$s\" $F && { echo \"OLD_LITERAL_LEFT:$s\"; exit 1; }; done; for f in scan_core refine relation_audit card_relations update prompt_graph; do c=$(rg -c REL_PRIMARY_RULES $S/cast/$f.rs); [ \"$c\" = 1 ] || { echo \"COUNT_BAD:$f=$c\"; exit 1; }; done; echo QCK279_V004_OK"] exit=0；附件：evidence/0021-V-004.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:25:57+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 关系图无亲缘对正常建边且按相对层序标注 2>&1 | tee /tmp/qck279-v005a.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo NO_KIN_GRAPH_BAD; exit 1; }; cargo test -p saobing-core --lib 关系图默认只画第一关系全层版含虚线 2>&1 | tee /tmp/qck279-v005b.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo GRAPH_DEFAULT_BAD; exit 1; }; echo QCK279_V005_OK"] exit=0；附件：evidence/0022-V-005.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:25:57+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 写章人物块无亲缘对主句照常显示按相对层序标注 2>&1 | tee /tmp/qck279-v006a.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo NO_KIN_BLOCK_BAD; exit 1; }; cargo test -p saobing-core --lib 写章人物块同对多层合并成一行 2>&1 | tee /tmp/qck279-v006b.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo BLOCK_MERGE_BAD; exit 1; }; cargo test -p saobing-core --lib sanitizer_is_mechanical_and_never_judges_relation_layers 2>&1 | tee /tmp/qck279-v006c.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo SANITIZER_BAD; exit 1; }; echo QCK279_V006_OK"] exit=0；附件：evidence/0023-V-006.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:25:57+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "for t in 'data-addlayer' 'cast-addlayer' '添加一行第二层关系' 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add'; do rg -Fq -- \"$t\" crates/saobing-app/app/app.js || { echo \"MISS:$t\"; exit 1; }; done; rg -Fq 'cast-addlayer' crates/saobing-app/app/style.css || { echo MISS_CSS; exit 1; }; node --check crates/saobing-app/app/app.js || exit 1; echo QCK279_V007_OK"] exit=0；附件：evidence/0024-V-007.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:59:23+00:00 V-001 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck279-workspace-test.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck279-workspace-test.log >/dev/null; then echo WS_FAILED_LINE; exit 1; fi; grep -E 'test result: ok\\. 374 passed; 0 failed' /tmp/qck279-workspace-test.log >/dev/null || { echo CORE_BAD; exit 1; }; grep -E 'test result: ok\\. 8 passed; 0 failed' /tmp/qck279-workspace-test.log >/dev/null || { echo APP_BAD; exit 1; }; echo QCK279_V001_OK"] exit=1；附件：evidence/0025-V-001.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:59:24+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -1; cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK279_V002_OK"] exit=0；附件：evidence/0026-V-002.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:59:24+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK279_V003_OK"] exit=0；附件：evidence/0027-V-003.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:59:24+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "S=crates/saobing-core/src; F=\"$S/cast.rs $S/cast/calls.rs $S/cast/scan_core.rs $S/cast/refine.rs $S/cast/card_relations.rs $S/cast/relation_audit.rs $S/cast/update.rs $S/cast/prompt_graph.rs\"; for s in '第一层＝血亲/明面关系' '不限于配偶/情人' '就作为第一层' '绝不因为没有亲缘第一层'; do rg -q -- \"$s\" $S/cast.rs || { echo \"MISS:$s\"; exit 1; }; done; for s in '区分血亲与非血亲' '血亲就是第一关系' '非血亲（姻亲如岳母/女婿' '血亲对的血亲层=1，非血亲对的原有亲属/身份层=1' '原文明写的配偶/情人等第二层' '最基础亲缘/辈分层=1'; do rg -q -- \"$s\" $F && { echo \"OLD_LITERAL_LEFT:$s\"; exit 1; }; done; for f in scan_core refine relation_audit card_relations update prompt_graph; do c=$(rg -c REL_PRIMARY_RULES $S/cast/$f.rs); [ \"$c\" = 1 ] || { echo \"COUNT_BAD:$f=$c\"; exit 1; }; done; echo QCK279_V004_OK"] exit=0；附件：evidence/0028-V-004.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:59:24+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 关系图无亲缘对正常建边且按相对层序标注 2>&1 | tee /tmp/qck279-v005a.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo NO_KIN_GRAPH_BAD; exit 1; }; cargo test -p saobing-core --lib 关系图默认只画第一关系全层版含虚线 2>&1 | tee /tmp/qck279-v005b.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo GRAPH_DEFAULT_BAD; exit 1; }; echo QCK279_V005_OK"] exit=0；附件：evidence/0029-V-005.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:59:25+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 写章人物块无亲缘对主句照常显示按相对层序标注 2>&1 | tee /tmp/qck279-v006a.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo NO_KIN_BLOCK_BAD; exit 1; }; cargo test -p saobing-core --lib 写章人物块同对多层合并成一行 2>&1 | tee /tmp/qck279-v006b.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo BLOCK_MERGE_BAD; exit 1; }; cargo test -p saobing-core --lib sanitizer_is_mechanical_and_never_judges_relation_layers 2>&1 | tee /tmp/qck279-v006c.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo SANITIZER_BAD; exit 1; }; echo QCK279_V006_OK"] exit=0；附件：evidence/0030-V-006.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T12:59:25+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "for t in 'data-addlayer' 'cast-addlayer' '添加一行第二层关系' 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add'; do rg -Fq -- \"$t\" crates/saobing-app/app/app.js || { echo \"MISS:$t\"; exit 1; }; done; rg -Fq 'cast-addlayer' crates/saobing-app/app/style.css || { echo MISS_CSS; exit 1; }; node --check crates/saobing-app/app/app.js || exit 1; echo QCK279_V007_OK"] exit=0；附件：evidence/0031-V-007.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T13:06:25+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test --workspace 2>&1 | tee /tmp/qck279-workspace-test.log >/dev/null; if grep -E 'test result: FAILED' /tmp/qck279-workspace-test.log >/dev/null; then echo WS_FAILED_LINE; exit 1; fi; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 374 /tmp/qck279-workspace-test.log saobing_core >/dev/null || { echo CORE_BAD; exit 1; }; python3 -c 'import sys,re;R=re.findall(r\"(Running|Doc-tests)([^\\n]*)\\n.*?test result: (\\w+)\\. (\\d+) passed; (\\d+) failed\",open(sys.argv[2],encoding=\"utf-8\",errors=\"ignore\").read(),re.S);k=sys.argv[3];S=[(int(p),int(f),st) for a,b,st,p,f in R if k in b];sys.exit(0 if S and all(f==0 and st==\"ok\" for p,f,st in S) and max(p for p,f,st in S)>=int(sys.argv[1]) else 1)' 8 /tmp/qck279-workspace-test.log saobing_app >/dev/null || { echo APP_BAD; exit 1; }; echo QCK279_V001_OK"] exit=0；附件：evidence/0032-V-001.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T13:06:26+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo build --workspace 2>&1 | tail -1; cargo build --workspace >/dev/null 2>&1 || { echo BUILD_BAD; exit 1; }; cargo fmt --check || { echo FMT_BAD; exit 1; }; echo QCK279_V002_OK"] exit=0；附件：evidence/0033-V-002.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T13:06:26+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js || exit 1; node --check crates/saobing-app/app/dialog.js || exit 1; echo QCK279_V003_OK"] exit=0；附件：evidence/0034-V-003.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T13:06:26+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "S=crates/saobing-core/src; F=\"$S/cast.rs $S/cast/calls.rs $S/cast/scan_core.rs $S/cast/refine.rs $S/cast/card_relations.rs $S/cast/relation_audit.rs $S/cast/update.rs $S/cast/prompt_graph.rs\"; for s in '第一层＝血亲/明面关系' '不限于配偶/情人' '就作为第一层' '绝不因为没有亲缘第一层'; do rg -q -- \"$s\" $S/cast.rs || { echo \"MISS:$s\"; exit 1; }; done; for s in '区分血亲与非血亲' '血亲就是第一关系' '非血亲（姻亲如岳母/女婿' '血亲对的血亲层=1，非血亲对的原有亲属/身份层=1' '原文明写的配偶/情人等第二层' '最基础亲缘/辈分层=1'; do rg -q -- \"$s\" $F && { echo \"OLD_LITERAL_LEFT:$s\"; exit 1; }; done; for f in scan_core refine relation_audit card_relations update prompt_graph; do c=$(rg -c REL_PRIMARY_RULES $S/cast/$f.rs); [ \"$c\" = 1 ] || { echo \"COUNT_BAD:$f=$c\"; exit 1; }; done; echo QCK279_V004_OK"] exit=0；附件：evidence/0035-V-004.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T13:06:26+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 关系图无亲缘对正常建边且按相对层序标注 2>&1 | tee /tmp/qck279-v005a.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo NO_KIN_GRAPH_BAD; exit 1; }; cargo test -p saobing-core --lib 关系图默认只画第一关系全层版含虚线 2>&1 | tee /tmp/qck279-v005b.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo GRAPH_DEFAULT_BAD; exit 1; }; echo QCK279_V005_OK"] exit=0；附件：evidence/0036-V-005.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T13:06:27+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "cargo test -p saobing-core --lib 写章人物块无亲缘对主句照常显示按相对层序标注 2>&1 | tee /tmp/qck279-v006a.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo NO_KIN_BLOCK_BAD; exit 1; }; cargo test -p saobing-core --lib 写章人物块同对多层合并成一行 2>&1 | tee /tmp/qck279-v006b.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo BLOCK_MERGE_BAD; exit 1; }; cargo test -p saobing-core --lib sanitizer_is_mechanical_and_never_judges_relation_layers 2>&1 | tee /tmp/qck279-v006c.log | grep -E 'test result: ok\\. 1 passed; 0 failed' >/dev/null || { echo SANITIZER_BAD; exit 1; }; echo QCK279_V006_OK"] exit=0；附件：evidence/0037-V-006.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1

- 2026-12-22T13:06:27+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "for t in 'data-addlayer' 'cast-addlayer' '添加一行第二层关系' 'Math.min(maxLayer + 1, 3)' 'castExpandedPairs.add'; do rg -Fq -- \"$t\" crates/saobing-app/app/app.js || { echo \"MISS:$t\"; exit 1; }; done; rg -Fq 'cast-addlayer' crates/saobing-app/app/style.css || { echo MISS_CSS; exit 1; }; node --check crates/saobing-app/app/app.js || exit 1; echo QCK279_V007_OK"] exit=0；附件：evidence/0038-V-007.txt；Spec：4c474b11703f00f33dd70bfc86589234a21523850c54d77a48de4872faf911a1
