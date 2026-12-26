Change: QCK-306
Version: v0.1
Spec-Hash: d79aa898e3eef2ab18edeb86e099648d0b201eea2d5773997825e8385061e030

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-26T08:11:29+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo test --offline --workspace 全绿：563 passed＋12 passed（doc/other）0 failed 1 ignored（基线 562＋12，新增 chg020_事件多位数编号拆场 1 支）；反证：仅还原旧扫描块时新测试 FAILED（left 9 right 11，10./11. 未切）；cargo fmt --check --all 零漂移；修复块 novel_storyboard_dir.rs 扫描 while 循环多位数判定（d>m 吃满数字串再验 '.'）＋注释同步；附件：evidence/0001-V-001.txt；Spec：d79aa898e3eef2ab18edeb86e099648d0b201eea2d5773997825e8385061e030

- 2026-12-26T08:11:32+00:00 V-002 **passed** VERIFIED_CODE/local
  ./sdd validate QCK-306（IMPLEMENTING 现场）门禁通过：风险十项均排除、批准哈希 d79aa898…e030 与 approval.hash 一致、T-001/T-002 done 且 code_refs 绑定、V-001 已录；输出落 /tmp/qck306-validate.log；附件：evidence/0002-V-002.txt；Spec：d79aa898e3eef2ab18edeb86e099648d0b201eea2d5773997825e8385061e030
