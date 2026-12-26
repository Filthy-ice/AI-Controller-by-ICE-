Change: CHG-018
Version: v0.1
Spec-Hash: abed4d02ef8c279e957013fb5054ebd1041515758dbd5b302b4421cf442a1100

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-26T05:36:59+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "分段导入段1修补链先于停人物闸"] exit=0；附件：evidence/0001-V-001.txt；Spec：abed4d02ef8c279e957013fb5054ebd1041515758dbd5b302b4421cf442a1100

- 2026-12-26T05:36:59+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "chg018"] exit=0；附件：evidence/0002-V-002.txt；Spec：abed4d02ef8c279e957013fb5054ebd1041515758dbd5b302b4421cf442a1100

- 2026-12-26T05:37:04+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0003-V-003.txt；Spec：abed4d02ef8c279e957013fb5054ebd1041515758dbd5b302b4421cf442a1100

- 2026-12-26T05:37:11+00:00 V-004 **passed** VERIFIED_CODE/local
  ./sdd validate CHG-018 通过（IMPLEMENTING 态门禁），随后 transition VERIFIED 后终验见提交前记录；附件：evidence/0004-V-004.txt；Spec：abed4d02ef8c279e957013fb5054ebd1041515758dbd5b302b4421cf442a1100

- 2026-12-26T16:05:09+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "分段导入段1修补链先于停人物闸"] exit=0；附件：evidence/0005-V-001.txt；Spec：abed4d02ef8c279e957013fb5054ebd1041515758dbd5b302b4421cf442a1100

- 2026-12-26T16:05:09+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "chg018"] exit=0；附件：evidence/0006-V-002.txt；Spec：abed4d02ef8c279e957013fb5054ebd1041515758dbd5b302b4421cf442a1100

- 2026-12-26T16:05:12+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0007-V-003.txt；Spec：abed4d02ef8c279e957013fb5054ebd1041515758dbd5b302b4421cf442a1100

- 2026-12-26T16:05:17+00:00 V-004 **passed** VERIFIED_CODE/local
  CHG-026 致过期回刷重录：replan 重封存（spec/approve 哈希未动）后 V-001..003 check 全绿，单票门禁通过，environment=local；附件：evidence/0008-V-004.txt；Spec：abed4d02ef8c279e957013fb5054ebd1041515758dbd5b302b4421cf442a1100
