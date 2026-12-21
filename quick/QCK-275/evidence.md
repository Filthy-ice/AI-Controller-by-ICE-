Change: QCK-275
Version: v0.1
Spec-Hash: c1b5cb9319eae5417c9631ca2d1ca846b9c926ef117abce7f9edc4895f3444db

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
