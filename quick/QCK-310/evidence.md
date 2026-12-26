Change: QCK-310
Version: v0.1
Spec-Hash: 6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-26T17:04:43+00:00 V-001 **passed** VERIFIED_CODE/local
  git status/diff 限定：style.css 1 行改动（删 display 与 flex-direction 两声明）＋chg024 测试 +9 行一支守卫＋quick/QCK-310 账本；app.js/index.html/dialog.js/Rust/CSP 零改动，未跑 cargo；附件：evidence/0001-V-001.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:04:43+00:00 V-002 **passed** VERIFIED_CODE/local
  G-QCK310-收起特异性：正则取 #pw-split .tl-table-pane 规则块断言无 display/flex-direction，收起规则 display:none 与基规则 display:flex+flex-direction:column 均存在，测试通过；附件：evidence/0002-V-002.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:04:43+00:00 V-003 **passed** VERIFIED_CODE/local
  node --test tests/*.test.mjs 全绿 150/150（基线 149＋本票守卫 1），fail 0，全量落 /tmp/qck310-node.log；附件：evidence/0003-V-003.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:04:50+00:00 V-004 **passed** VERIFIED_CODE/local
  整机装载#5：cargo build --offline 重链（mtime 00:22:13→01:03:54，体积 290227352→290227672）→仅 GUI 重启（旧 179008 消失 2s，manual-gui inactive；新 unit qck310-gui MainPID 245371，lstart 01:04:14＞mtime）；controller 178859 与模型 8083=32614/8089=32437 全程不动＋双 health ok＋pong；窗 6291499 IsViewable＋_NET_WM_PID=245371；journalctl 自重启 panic/fatal=0；e2 压缩标记 strings 不可见＝先例分支二记偏差，以 mtime＋lstart 为装载证据；真机目视收起交互留用户；附件：evidence/0004-V-004.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:20:54+00:00 V-001 **passed** VERIFIED_CODE/local
  引用原始改动面证据重录：style.css 特异性修复（:1369 删 display/flex-direction 两声明）在 CHG-027 工作树中保持，未回退；当前 git diff 确认 #pw-split 规则块两声明仍缺席；附件：evidence/0005-V-001.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:20:54+00:00 V-002 **passed** VERIFIED_CODE/local
  G-QCK310-收起特异性守卫在 CHG-027 回归（chg027-node.log 152/152 全绿，含本支）中持续通过；附件：evidence/0006-V-002.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:20:54+00:00 V-003 **passed** VERIFIED_CODE/local
  node --test 全量回归以 CHG-027 装载前最新实跑重录：152/152 pass 0 fail（基线 150＋CHG-027 新增 2），含本票 G-QCK310 守卫支；附件：evidence/0007-V-003.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:20:54+00:00 V-004 **passed** VERIFIED_CODE/local
  引用装载#5 证据重录（本票原装载现场已被 CHG-027 取代）：style.css 修复随当前二进制装载（重链 mtime 01:16:35→GUI 278376），五项验证全绿＋panic=0；真机目视收起交互仍留用户；附件：evidence/0008-V-004.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:49:21+00:00 V-001 **passed** VERIFIED_CODE/local
  现场复验：style.css 当前值 '#pw-split .tl-table-pane { gap: 4px; overflow: auto; }'，display/flex-direction 两声明缺席，收起规则 display:none 存在（grep 直证）；附件：evidence/0009-V-001.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:49:21+00:00 V-002 **passed** VERIFIED_CODE/local
  G-QCK310-收起特异性守卫在本轮全量实跑通过（/tmp/chg029-node.log：pass 154 fail 0，含该 ✔ 行）；附件：evidence/0010-V-002.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:49:21+00:00 V-003 **passed** VERIFIED_CODE/local
  node --test 全量回归以装载#6 前最新实跑重录：154/154 pass 0 fail（/tmp/chg029-node.log）；附件：evidence/0011-V-003.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

- 2026-12-26T17:49:21+00:00 V-004 **passed** VERIFIED_CODE/local
  style.css 修复随当前二进制装载（装载#6 重链 mtime 01:16:35→01:40:43，GUI load6-gui 340640，五项验证全绿＋panic=0，/tmp/load6-evidence.txt）；真机目视收起交互仍留用户；附件：evidence/0012-V-004.txt；Spec：6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71
