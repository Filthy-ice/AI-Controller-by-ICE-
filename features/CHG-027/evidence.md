Change: CHG-027
Version: v0.1
Spec-Hash: a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-26T17:14:08+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0001-V-001.txt；Spec：a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1

- 2026-12-26T17:14:08+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg025-pipeline-view.test.mjs"] exit=0；附件：evidence/0002-V-002.txt；Spec：a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1

- 2026-12-26T17:14:09+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0003-V-003.txt；Spec：a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1

- 2026-12-26T17:17:33+00:00 V-004 **passed** VERIFIED_CODE/local
  整机装载#5五项验证全绿：rebuild重链mtime 01:03:54→01:16:35；controller 178859→278204、GUI qck310-gui 245371→chg027-gui 278376（lstart＞mtime、窗6291499 IsViewable、_NET_WM_PID核对）；模型8083=32614/8089=32437不动＋双health ok；pong；journalctl panic=0。e1五调用：novel_pipeline nodes=8/edges=7 id集start,cast,memory,outline,plan,write,review,finish；novel_detail(测试专用书)回包不含pipeline键；emotion_get/power_get ok:true；novel_prompt_preview written_plan_extract ok:true。e2分支二：旧标记ensureNvSbSum=0、前端新标记压缩不可见记偏差、后端novel_pipeline符号可见。真机UI目视（顶层切换/流程页同页双块/弹框双入口/布局记忆全局）留用户，ACCEPTED另转；附件：evidence/0004-V-004.txt；Spec：a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1

- 2026-12-26T17:49:09+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0005-V-001.txt；Spec：a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1

- 2026-12-26T17:49:09+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg025-pipeline-view.test.mjs"] exit=0；附件：evidence/0006-V-002.txt；Spec：a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1

- 2026-12-26T17:49:10+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0007-V-003.txt；Spec：a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1

- 2026-12-26T17:49:10+00:00 V-004 **passed** VERIFIED_CODE/local
  装载#6复验：本票五项验证口径复跑全绿（novel_pipeline 8/7、novel_detail 无 pipeline 键、emotion/power ok、pong、panic=0，/tmp/load6-evidence.txt）；原装载#5 现场（controller 278204/GUI 278376）已被装载#6 取代（340522/load6-gui 340640）；附件：evidence/0008-V-004.txt；Spec：a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1
