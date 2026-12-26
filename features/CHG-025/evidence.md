Change: CHG-025
Version: v0.1
Spec-Hash: 6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-26T16:19:51+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg025-pipeline-view.test.mjs"] exit=0；附件：evidence/0001-V-002.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T16:19:52+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0002-V-003.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T16:19:55+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0003-V-001.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T16:23:45+00:00 V-004 **passed** VERIFIED_CODE/local
  装载#4 整机五项：rebuild 重链 mtime 00:22:13→controller 99401→153237→GUI chg026b-gui(99607) 换 chg025-gui(153468，lstart 00:22:22＞mtime，窗 6291499 IsViewable、_NET_WM_PID 核对）；模型 8083=32614/8089=32437 与基线一致＋双 health ok；e1 既有链四调用 ok（storyboard_summaries/emotion_get/power_get 测试专用书只读＋novel_prompt_preview written_plan_extract）；pipeline RPC 夹具直证：temp 书目录根下脱敏最小夹具「测试书甲」novel_detail 回 nodes=8/edges=7、id 集 start,cast,memory,outline,plan,write,review,finish 与登记表一致，用毕删夹具＋还原 prefs novel_root=None；e2 分支二：ensureNvSbSum=0、pipeline_view=2（后端符号直证）、前端新标记压缩不可见记偏差；journalctl panic=0。真机 UI 目视（流程图渲染/拖动记忆/重置/弹框双入口）留用户，ACCEPTED 另转；附件：evidence/0004-V-004.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T17:19:45+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0005-V-001.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T17:19:46+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg025-pipeline-view.test.mjs"] exit=0；附件：evidence/0006-V-002.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T17:19:46+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0007-V-003.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T17:19:51+00:00 V-004 **passed** VERIFIED_CODE/local
  引用装载#4 原始证据重录（不重跑整机实跑）：rebuild 重链→controller 换 PID→GUI chg025-gui 换 unit 五项验证全绿＋pipeline RPC 直证 nodes=8/edges=7＋夹具书用毕已删。注：本票装载#4 已被 CHG-027 装载#5 取代，当前运行二进制含本票全部改动，机器可验口径不变；附件：evidence/0008-V-004.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T17:48:39+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0009-V-001.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T17:48:40+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg025-pipeline-view.test.mjs"] exit=0；附件：evidence/0010-V-002.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T17:48:40+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0011-V-003.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T17:48:40+00:00 V-004 **passed** VERIFIED_CODE/local
  引用装载#4原始证据重录（不重跑整机实跑）：pipeline RPC 直证 nodes=8/edges=7、novel_detail 无 pipeline 键；装载#6 e1 复验两项仍全绿（/tmp/load6-evidence.txt），本票前端文件被 CHG-029 触碰但结论未失效；附件：evidence/0012-V-004.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T18:51:54+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0013-V-001.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T18:51:54+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--test", "crates/saobing-app/app/tests/chg025-pipeline-view.test.mjs"] exit=0；附件：evidence/0014-V-002.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T18:51:55+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--check", "--all"] exit=0；附件：evidence/0015-V-003.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0

- 2026-12-26T18:52:00+00:00 V-004 **passed** VERIFIED_CODE/local
  CHG-030 装载#7 致过期回刷重录（引装载#4 原始实跑证据不重跑整机：/tmp/chg025-load-evidence.txt）：pipeline RPC 直证 nodes=8/edges=7 与 id 集、novel_detail 只读口径结论未失效；装载#7 e1 复验 novel_pipeline 8/7 仍全绿（/tmp/load7-evidence.txt），本票触碰文件仅 novel_ui.rs 且流程视图代码路径未改动；附件：evidence/0016-V-004.txt；Spec：6869218a8333ddb6bbb504d0d79dd7fe22e557682ef7e4e66e2609791d9ccbb0
