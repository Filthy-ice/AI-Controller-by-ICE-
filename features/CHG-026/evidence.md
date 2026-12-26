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

- 2026-12-26T17:20:09+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0009-V-001.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T17:20:10+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg026-written-plan.test.mjs"] exit=0；附件：evidence/0010-V-002.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T17:20:10+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0011-V-003.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T17:20:15+00:00 V-004 **passed** VERIFIED_CODE/local
  引用装载#3 第二轮原始实跑证据重录（不重跑）：分批重建补4/替换2/丢弃0（3批）、幂等门跳过分批修复直证、情感随动与实力同型门全过。注：运行现场已被 CHG-027 装载#5 取代，当前二进制含本票全部改动；装载#5 e1 既有链回归 novel_prompt_preview written_plan_extract ok:true 通过；附件：evidence/0012-V-004.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T17:48:54+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0013-V-001.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T17:48:54+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg026-written-plan.test.mjs"] exit=0；附件：evidence/0014-V-002.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T17:48:55+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0015-V-003.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T17:48:55+00:00 V-004 **passed** VERIFIED_CODE/local
  引用装载#3第二轮原始实跑证据重录（不重跑）：分批重建补4/替换2/丢弃0、幂等门跳过直证；装载#6 e1 回归 novel_prompt_preview/emotion/power ok，既有链结论未失效（/tmp/load6-evidence.txt）；附件：evidence/0016-V-004.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T18:52:14+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0017-V-001.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T18:52:14+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg026-written-plan.test.mjs"] exit=0；附件：evidence/0018-V-002.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T18:52:15+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0019-V-003.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be

- 2026-12-26T18:52:19+00:00 V-004 **passed** VERIFIED_CODE/local
  CHG-030 装载#7 致过期回刷重录（引装载#3 第二轮原始实跑证据不重跑：/tmp/chg026-v004-r2.txt）：分批重建补4/替换2/丢弃0、幂等门跳过、已写章任务单反推结论未失效——CHG-030 实力块追加在任务单块之后未改其逻辑，装载#7 e1 novel_prompt_preview power_extract ok 与 pipeline 8/7 回归全绿（/tmp/load7-evidence.txt）；附件：evidence/0020-V-004.txt；Spec：0d4087729f19359f64678a9eaeb4c32629d075620ff2f17c73fd202469ad58be
