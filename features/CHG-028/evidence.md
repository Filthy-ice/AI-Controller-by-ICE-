Change: CHG-028
Version: v0.1
Spec-Hash: 1b6d87905f59f1cb4659f4b730ac948dc0c21c293cc78b2103875a1a73ed2b7b

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-26T17:39:10+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0001-V-001.txt；Spec：1b6d87905f59f1cb4659f4b730ac948dc0c21c293cc78b2103875a1a73ed2b7b

- 2026-12-26T17:39:13+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "chg028_rule_block"] exit=0；附件：evidence/0002-V-002.txt；Spec：1b6d87905f59f1cb4659f4b730ac948dc0c21c293cc78b2103875a1a73ed2b7b

- 2026-12-26T17:39:14+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0003-V-003.txt；Spec：1b6d87905f59f1cb4659f4b730ac948dc0c21c293cc78b2103875a1a73ed2b7b

- 2026-12-26T17:43:21+00:00 V-004 **passed** VERIFIED_CODE/local
  装载#6：rebuild重链mtime 01:16:35→01:40:43，controller 278204→340522、GUI换load6-gui 340640（lstart>mtime、窗IsViewable）；五项验证全绿；e1五调用ok（foreshadow_ledger嵌入默认四锚点词直证，磁盘旧遮蔽已还原；emotion/power经novel_sync op）；后端符号foreshadow_g1_filter/recheck直证；panic=0。真机目视与真书效果留用户，ACCEPTED另转；附件：evidence/0004-V-004.txt；Spec：1b6d87905f59f1cb4659f4b730ac948dc0c21c293cc78b2103875a1a73ed2b7b
