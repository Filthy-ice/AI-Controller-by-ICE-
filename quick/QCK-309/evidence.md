Change: QCK-309
Version: v0.1
Spec-Hash: 04a819dac9c39abc4b6daf50ea194707360f61ca038aa633db255b9bbb77f6eb

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-26T14:07:24+00:00 V-001 **passed** VERIFIED_CODE/local
  git diff 路径限定 index.html/style.css：删块 32 行（含 <style>/</style> 标签与前置行号上下文）、style.css +31（空行＋30 行逐字）；diff <(git show HEAD:index.html|sed -n 8,37p) <(tail -30 style.css) 零差异 VERBATIM-OK；本票改动仅两文件＋tests/＋账本（工作树另有 CHG-024 后端派 crates/* 改动，非本票）；附件：evidence/0001-V-001.txt；Spec：04a819dac9c39abc4b6daf50ea194707360f61ca038aa633db255b9bbb77f6eb

- 2026-12-26T14:07:24+00:00 V-002 **passed** VERIFIED_CODE/local
  tests/csp-inline-style.test.mjs G1（index.html 无 <style 且无 </style>）/G2（无无-src <script>）/G3（style.css 含 #em-graph/#em-table 锚点与首尾规则）3/3 通过；chg023 内联样式守卫一处最小同步为读 style.css 外移块；附件：evidence/0002-V-002.txt；Spec：04a819dac9c39abc4b6daf50ea194707360f61ca038aa633db255b9bbb77f6eb

- 2026-12-26T14:07:24+00:00 V-003 **passed** VERIFIED_CODE/local
  cd crates/saobing-app/app && node --test tests/*.test.mjs：97 pass/0 fail（基线 94＋本票 3），全量 /tmp/qck309-node.txt；本单未跑 cargo（CHG-024 后端派占 target 锁）；附件：evidence/0003-V-003.txt；Spec：04a819dac9c39abc4b6daf50ea194707360f61ca038aa633db255b9bbb77f6eb

- 2026-12-26T14:18:00+00:00 V-001 **passed** VERIFIED_CODE/local
  git diff 路径限定 index.html/style.css：删块 32 行（含 <style>/</style> 标签与前置行号上下文）、style.css +31（空行＋30 行逐字）；diff <(git show HEAD:index.html|sed -n 8,37p) <(tail -30 style.css) 零差异 VERBATIM-OK；本票改动仅两文件＋tests/＋账本（工作树另有 CHG-024 后端派 crates/* 改动，非本票）（replan 后重录：内容与 0001 附件一致，绑定新 plan_hash）；附件：evidence/0004-V-001.txt；Spec：04a819dac9c39abc4b6daf50ea194707360f61ca038aa633db255b9bbb77f6eb

- 2026-12-26T14:18:01+00:00 V-002 **passed** VERIFIED_CODE/local
  tests/csp-inline-style.test.mjs G1（index.html 无 <style 且无 </style>）/G2（无无-src <script>）/G3（style.css 含 #em-graph/#em-table 锚点与首尾规则）3/3 通过；chg023 内联样式守卫一处最小同步为读 style.css 外移块（replan 后重录：内容与 0002 附件一致，绑定新 plan_hash）；附件：evidence/0005-V-002.txt；Spec：04a819dac9c39abc4b6daf50ea194707360f61ca038aa633db255b9bbb77f6eb

- 2026-12-26T14:18:01+00:00 V-003 **passed** VERIFIED_CODE/local
  cd crates/saobing-app/app && node --test tests/*.test.mjs：97 pass/0 fail（基线 94＋本票 3），全量 /tmp/qck309-node.txt；本单未跑 cargo（CHG-024 后端派占 target 锁）（replan 后重录：内容与 0003 附件一致，绑定新 plan_hash）；附件：evidence/0006-V-003.txt；Spec：04a819dac9c39abc4b6daf50ea194707360f61ca038aa633db255b9bbb77f6eb

- 2026-12-26T14:18:01+00:00 V-004 **passed** VERIFIED_CODE/local
  整机复验（收口改派口径：截屏直证改用户目视直证，主会话裁定）：用户原话「那个界面进度条显示了」＝models 页占用条填充恢复；只读测量：GUI unit=qck309-gui MainPID=1068163 lstart 22:11:13＞二进制 mtime 22:10:38（装载新二进制）；模型 8083 pid=9993 health ok（Qwen4-35B-A3B loaded）＋8089 pid=9783 health ok；controller __ping__=pong；qck309-gui journal panic=0；时间线/情感/提示词 pane 布局同依赖 unsafe-inline 恢复（同源机制，未逐屏截证）；附件：evidence/0007-V-004.txt；Spec：04a819dac9c39abc4b6daf50ea194707360f61ca038aa633db255b9bbb77f6eb
