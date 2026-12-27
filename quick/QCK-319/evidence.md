Change: QCK-319
Version: v0.1
Spec-Hash: 5b074b444478f0e9496895e0d2916fb04c8ab2637c2a57ceae52c1c1c68260b7

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T09:49:21+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test tests/*.test.mjs（cwd app，显式 glob）：238 pass/0 fail（基线 232＋qck319 六守卫；老守卫零回归，例外四处口径演进见 REQ-006②）；附件：evidence/0001-V-001.txt；Spec：5b074b444478f0e9496895e0d2916fb04c8ab2637c2a57ceae52c1c1c68260b7

- 2026-12-27T09:49:21+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：648 passed/0 failed/1 ignored（14+3+631，基线同数）；build --offline exit0（/tmp/qck319-build.log），target/debug/saobing-app mtime 17:48:48＞app.js 17:47:38/style.css 17:47:02＝brotli 重嵌链；附件：evidence/0002-V-002.txt；Spec：5b074b444478f0e9496895e0d2916fb04c8ab2637c2a57ceae52c1c1c68260b7

- 2026-12-27T09:49:21+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check exit0 零输出（全 workspace 零漂移）；附件：evidence/0003-V-003.txt；Spec：5b074b444478f0e9496895e0d2916fb04c8ab2637c2a57ceae52c1c1c68260b7

- 2026-12-27T10:08:12+00:00 V-004 **passed** VERIFIED_CODE/local
  装载单收口：空闲门双槽 busy:false（重启前后）；build --offline exit0 二进制 mtime 17:48:48＞前端源；brotli 重嵌 EMBED_ALL_5_MATCH（app.js a4f9f536/style.css 224e0396 字节级＋dialog.js 52d23c2a＋两 HTML 归一口径）；controller 475053→545898 pong；GUI load318-gui(477374)→load319-gui(546197, KillMode=process 首起) IsViewable 1280x880 _NET_WM_PID 核对 lstart＞mtime；8083=11700/8089=11514 未动；真机目视待用户；附件：evidence/0004-V-004.txt；Spec：5b074b444478f0e9496895e0d2916fb04c8ab2637c2a57ceae52c1c1c68260b7
