Change: QCK-325
Version: v0.1
Spec-Hash: 21f873fd0799787a94c46829a6349e9841d6c50cc99f87bb6a9a5beef5c4a748

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T17:37:14+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test tests/*.test.mjs（cwd crates/saobing-app/app，显式 glob，node v24）：254 pass/0 fail（基线 254；老守卫零回归零例外）；附件：evidence/0001-V-001.txt；Spec：21f873fd0799787a94c46829a6349e9841d6c50cc99f87bb6a9a5beef5c4a748

- 2026-12-27T17:37:17+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：651 passed/0 failed/1 ignored（基线 648＋本票 faction_dedup 新增脱敏单测 3，只许多不许少口径）；n24 注册守卫按现场要求把 faction_keyperson 挂进 cast 流程节点后全绿；附件：evidence/0002-V-002.txt；Spec：21f873fd0799787a94c46829a6349e9841d6c50cc99f87bb6a9a5beef5c4a748

- 2026-12-27T17:37:17+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出 exit 0；cargo build --offline exit 0（日志另存 /tmp/qck325-build.log）；附件：evidence/0003-V-003.txt；Spec：21f873fd0799787a94c46829a6349e9841d6c50cc99f87bb6a9a5beef5c4a748
