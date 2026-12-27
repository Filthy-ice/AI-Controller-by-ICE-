Change: QCK-320
Version: v0.1
Spec-Hash: 0d6b140db068570961d5d9ce627d7d5eee780213def67d574d57156ecbc896a9

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T10:14:11+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test tests/*.test.mjs（cwd app，显式 glob）：242 pass/0 fail（基线 238＋qck320 四守卫；老守卫零回归零例外）；附件：evidence/0001-V-001.txt；Spec：0d6b140db068570961d5d9ce627d7d5eee780213def67d574d57156ecbc896a9

- 2026-12-27T10:14:11+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：648 passed/0 failed/1 ignored（基线持平）；cargo build --offline exit0，二进制 mtime 18:13:58＞源 18:13:17（brotli 重嵌链，见 /tmp/qck320-build.log）；附件：evidence/0002-V-002.txt；Spec：0d6b140db068570961d5d9ce627d7d5eee780213def67d574d57156ecbc896a9

- 2026-12-27T10:14:11+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出零漂移；附件：evidence/0003-V-003.txt；Spec：0d6b140db068570961d5d9ce627d7d5eee780213def67d574d57156ecbc896a9

- 2026-12-27T10:19:29+00:00 V-004 **passed** VERIFIED_CODE/local
  装载直证：双槽空闲门（重启前后 busy:false）；build --offline exit0（二进制 mtime 18:13:58＞源 18:13:17）；brotli 重嵌 EMBED_ALL_5_MATCH（539 bin，app.js 65a7922c/style.css 950e218c/dialog.js 52d23c2a 字节级，两 HTML 归一口径）；controller 545898→568803＋pong；GUI load319-gui(546197)退净→load320-gui(569114) 首起带 KillMode=process，lstart 18:18:42；IsViewable 1280x880 _NET_WM_PID 核对；模型 11700/11514 未动；真机目视待用户；附件：evidence/0004-V-004.txt；Spec：0d6b140db068570961d5d9ce627d7d5eee780213def67d574d57156ecbc896a9
