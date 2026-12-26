Change: CHG-026
Version: v0.1
Spec-Hash: 0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-26T16:03:40+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0001-V-001.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T16:03:43+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg026-written-plan.test.mjs"] exit=0；附件：evidence/0002-V-002.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T16:03:43+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0003-V-003.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T16:03:49+00:00 V-004 **passed** VERIFIED_CODE/local
  整机装载#3第二轮：rebuild 重链+controller/GUI 换 unit（99607，五项验证全绿+e1 四调用 ok+e2 分支二+panic 0）；测试书 force=true 分批重建补4/替2/丢0（共3批，章号1..6全覆盖、行数不翻倍、含事件6/含钩6、未写章7..22零改动、备份记忆卡+2不rm）；force=false 再跑=跳过（幂等门修复直证）；情感随动 emotion_plan_sha 漂移 12457591→923c3e06、emotion_extract 重提 24线/73节点、anchor<=6=12、情感线备份+1；power_get ok（夹具无维度，提取随动属 CHG-024 同型门记偏差）；真机 UI 目视留用户；附件：evidence/0004-V-004.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T16:25:28+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0005-V-001.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T16:25:28+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg026-written-plan.test.mjs"] exit=0；附件：evidence/0006-V-002.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T16:25:29+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0007-V-003.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T16:25:29+00:00 V-004 **passed** VERIFIED_CODE/local
  引用装载#3 第二轮原始实跑证据（不重跑）：rebuild 重链→controller 99401→GUI chg026b-gui(99607) 五项验证全绿；e1 四调用 ok；V-004 测试书实跑分批重建 补4/替换2/丢弃0（3批）、已写章1..6全覆盖、force=false 幂等跳过；emotion_plan_sha 漂移随动重提 ok；power_get ok；journalctl panic=0。真机 UI 目视留用户；附件：evidence/0008-V-004.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be
