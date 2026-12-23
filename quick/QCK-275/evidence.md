Change: QCK-275
Version: v0.2
Spec-Hash: 80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-20T18:18:24+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0001-V-004.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-20T18:18:24+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层", "crates/saobing-core/src/cast/scan_core.rs", "crates/saobing-core/src/cast/refine.rs", "crates/saobing-core/src/cast/update.rs", "crates/saobing-core/src/cast/relation_audit.rs", "crates/saobing-core/src/cast/card_relations.rs", "crates/saobing-core/src/cast/prompt_graph.rs"] exit=0；附件：evidence/0002-V-005.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-20T18:18:24+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0003-V-008.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-20T18:18:27+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "关系层并存措辞守卫与旧互斥字面清零"] exit=0；附件：evidence/0004-V-006.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-20T18:18:27+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "coexisting"] exit=0；附件：evidence/0005-V-007.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-20T18:18:28+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0006-V-002.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-20T18:18:28+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0007-V-003.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-20T18:18:30+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0008-V-001.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-21T14:36:45+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0009-V-001.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-21T14:36:45+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0010-V-002.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-21T14:36:45+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0011-V-003.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-21T14:36:45+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0012-V-004.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-21T14:36:45+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层", "crates/saobing-core/src/cast/scan_core.rs", "crates/saobing-core/src/cast/refine.rs", "crates/saobing-core/src/cast/update.rs", "crates/saobing-core/src/cast/relation_audit.rs", "crates/saobing-core/src/cast/card_relations.rs", "crates/saobing-core/src/cast/prompt_graph.rs"] exit=0；附件：evidence/0013-V-005.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-21T14:36:46+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "关系层并存措辞守卫与旧互斥字面清零"] exit=0；附件：evidence/0014-V-006.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-21T14:36:46+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "coexisting"] exit=0；附件：evidence/0015-V-007.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-21T14:36:46+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0016-V-008.txt；Spec：c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

- 2026-12-21T15:42:23+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0017-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:23+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0018-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:23+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0019-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:23+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0020-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:26+00:00 V-005 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=1；附件：evidence/0021-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:26+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0022-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:27+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0023-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:27+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0024-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:48+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0025-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:49+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0026-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:49+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0027-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:49+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0028-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:49+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0029-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:49+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0030-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:49+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0031-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T15:42:49+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0032-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:07:15+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0033-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:07:16+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0034-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:07:16+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0035-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:07:16+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0036-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:07:16+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0037-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:07:16+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0038-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:07:16+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0039-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:07:16+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0040-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:30:10+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0041-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:30:11+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0042-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:30:11+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0043-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:30:11+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0044-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:30:11+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0045-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:30:11+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0046-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:30:11+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0047-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:30:11+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0048-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:58:35+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0049-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:58:36+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0050-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:58:36+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0051-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:58:36+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0052-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:58:36+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0053-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:58:36+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0054-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:58:36+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0055-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-21T16:58:36+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0056-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:25:19+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0057-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:25:19+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0058-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:25:20+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0059-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:25:20+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0060-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:25:20+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0061-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:25:20+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0062-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:25:20+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0063-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:25:20+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0064-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:58:50+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0065-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:58:51+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0066-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:58:51+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0067-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:58:51+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0068-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:58:51+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0069-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:58:51+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0070-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:58:51+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0071-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T12:58:51+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0072-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:43:14+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0073-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:43:14+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0074-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:43:15+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0075-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:43:15+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0076-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:43:15+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0077-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:43:15+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0078-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:43:15+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0079-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:43:15+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0080-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:50:14+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0081-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:50:15+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0082-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:50:15+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0083-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:50:15+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0084-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:50:15+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0085-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:50:15+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0086-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:50:16+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0087-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T14:50:16+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0088-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T15:27:45+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0089-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T15:27:46+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0090-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T15:27:46+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0091-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T15:27:46+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0092-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T15:27:46+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0093-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T15:27:47+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0094-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T15:27:47+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0095-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T15:27:47+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0096-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:48:06+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0097-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:48:07+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=1；附件：evidence/0098-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:48:12+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=1；附件：evidence/0099-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:48:18+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=1；附件：evidence/0100-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:56:03+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0101-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:56:03+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0102-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:56:03+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0103-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:56:03+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0104-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:56:04+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0105-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:56:04+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0106-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:56:04+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0107-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-22T16:56:04+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0108-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T13:05:56+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0109-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T13:05:56+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0110-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T13:05:57+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0111-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T13:05:57+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0112-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T13:05:57+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0113-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T13:05:57+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0114-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T13:05:57+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0115-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T13:05:57+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0116-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:19:48+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0117-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:19:48+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0118-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:19:49+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0119-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:19:49+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0120-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:19:49+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0121-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:19:49+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0122-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:19:49+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0123-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:19:49+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0124-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:58:28+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0125-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:58:29+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0126-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:58:29+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0127-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:58:29+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0128-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:58:29+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0129-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:58:29+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0130-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:58:29+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0131-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T14:58:29+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0132-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:09:25+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0133-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:09:25+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0134-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:09:25+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0135-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:09:26+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0136-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:09:26+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0137-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:09:26+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0138-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:09:26+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0139-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:09:26+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0140-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:26:29+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0141-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:26:30+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0142-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:26:30+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0143-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:26:30+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0144-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:26:30+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0145-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:26:30+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0146-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:26:30+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0147-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:26:30+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0148-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:53:58+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--workspace"] exit=0；附件：evidence/0149-V-001.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:53:58+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--", "--check"] exit=0；附件：evidence/0150-V-002.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:53:58+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "build", "-p", "saobing-app"] exit=0；附件：evidence/0151-V-003.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:53:59+00:00 V-004 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -Eq 'layers_conflict|drop_conflict|layer_of' crates/saobing-core/src/cast/merge.rs && ! grep -Fq '关系层互相排斥' crates/saobing-core/src/cast/merge.rs && echo merge-mutex-hardware-removed"] exit=0；附件：evidence/0152-V-004.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:53:59+00:00 V-005 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "! grep -rqF '不得用现实常识、伦理或亲属逻辑去否定原文明写的关系层' crates/saobing-core/src/cast && for x in scan_core refine update relation_audit card_relations prompt_graph; do grep -qF '统一口径执行' crates/saobing-core/src/cast/$x.rs || exit 1; done && echo OLD_COEXIST_CLEARED_AND_POINTER_IN_PLACE"] exit=0；附件：evidence/0153-V-005.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:53:59+00:00 V-006 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "第一关系优先口径注入与旧并存字面清零"] exit=0；附件：evidence/0154-V-006.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:53:59+00:00 V-007 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "-p", "saobing-core", "--lib", "sanitizer_is_mechanical_and_never_judges_relation_layers"] exit=0；附件：evidence/0155-V-007.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906

- 2026-12-23T16:53:59+00:00 V-008 **passed** VERIFIED_CODE/local
  argv=["grep", "-Fc", "互相排斥", "crates/saobing-core/src/novel/n13.rs", "crates/saobing-core/src/novel/n14/draft.rs"] exit=0；附件：evidence/0156-V-008.txt；Spec：80e714a1914b8459234fdb2bb1af7b153c796cfcebe548201f7cf31d1a59e906
