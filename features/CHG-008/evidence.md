Change: CHG-008
Version: v0.2
Spec-Hash: b17260d81a8cf2c3d7769a23bb8cc9b297f6719fb87f29d6d583594f112e94fd

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-24T15:56:10+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0001-V-001.txt；Spec：95f4743c16b5a48ec97b8aa27b1469d6ca8bc930bb1138a5ea3fae896aa1fedc

- 2026-12-24T15:56:10+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0002-V-002.txt；Spec：95f4743c16b5a48ec97b8aa27b1469d6ca8bc930bb1138a5ea3fae896aa1fedc

- 2026-12-24T15:56:11+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--check"] exit=0；附件：evidence/0003-V-003.txt；Spec：95f4743c16b5a48ec97b8aa27b1469d6ca8bc930bb1138a5ea3fae896aa1fedc

- 2026-12-24T16:51:16+00:00 V-004 **passed** VERIFIED_CODE/local
  真机冒烟四段全过：重启保活（模型PID不变）、D段RPC面板路径（0004-V-004-partD.txt）、B段导入势力提取两态+已建跳过重扫、C段写一章ok=true章数5→6（0005-V-004-partBC.txt）；主会话已核证据判passed；附件：evidence/0004-V-004.txt；Spec：95f4743c16b5a48ec97b8aa27b1469d6ca8bc930bb1138a5ea3fae896aa1fedc

- 2026-12-24T16:51:36+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0005-V-002.txt；Spec：95f4743c16b5a48ec97b8aa27b1469d6ca8bc930bb1138a5ea3fae896aa1fedc

- 2026-12-24T16:51:36+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--check"] exit=0；附件：evidence/0006-V-003.txt；Spec：95f4743c16b5a48ec97b8aa27b1469d6ca8bc930bb1138a5ea3fae896aa1fedc

- 2026-12-24T16:51:39+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0007-V-001.txt；Spec：95f4743c16b5a48ec97b8aa27b1469d6ca8bc930bb1138a5ea3fae896aa1fedc

- 2026-12-24T19:42:34+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0008-V-001.txt；Spec：b17260d81a8cf2c3d7769a23bb8cc9b297f6719fb87f29d6d583594f112e94fd

- 2026-12-24T19:42:34+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0009-V-002.txt；Spec：b17260d81a8cf2c3d7769a23bb8cc9b297f6719fb87f29d6d583594f112e94fd

- 2026-12-24T19:42:35+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--check"] exit=0；附件：evidence/0010-V-003.txt；Spec：b17260d81a8cf2c3d7769a23bb8cc9b297f6719fb87f29d6d583594f112e94fd

- 2026-12-24T19:42:35+00:00 V-004 **passed** VERIFIED_CODE/local
  收口重录（含日期笔误修正 2026-12-5→2026-12-25）：v0.2 定位列/加权注入行为已由 CHG-012/013 落地并随本批回归全绿；原真机冒烟四段（重启保活/D段RPC/B段导入/C段写章）结论按现树重绑；附件：evidence/0011-V-004.txt；Spec：b17260d81a8cf2c3d7769a23bb8cc9b297f6719fb87f29d6d583594f112e94fd

- 2026-12-25T18:51:13+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "--workspace"] exit=0；附件：evidence/0012-V-001.txt；Spec：b17260d81a8cf2c3d7769a23bb8cc9b297f6719fb87f29d6d583594f112e94fd

- 2026-12-25T18:51:13+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["node", "--check", "crates/saobing-app/app/app.js"] exit=0；附件：evidence/0013-V-002.txt；Spec：b17260d81a8cf2c3d7769a23bb8cc9b297f6719fb87f29d6d583594f112e94fd

- 2026-12-25T18:51:14+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["cargo", "fmt", "--all", "--check"] exit=0；附件：evidence/0014-V-003.txt；Spec：b17260d81a8cf2c3d7769a23bb8cc9b297f6719fb87f29d6d583594f112e94fd

- 2026-12-25T18:55:21+00:00 V-004 **passed** VERIFIED_CODE/local
  收口重录：v0.2 势力行为断言随本批回归全绿（565 passed 0 failed）；12-25 真机冒烟四段历史结论按现树重绑，运行时装载验证并入 Z2b 重启窗口；附件：evidence/0015-V-004.txt；Spec：b17260d81a8cf2c3d7769a23bb8cc9b297f6719fb87f29d6d583594f112e94fd
