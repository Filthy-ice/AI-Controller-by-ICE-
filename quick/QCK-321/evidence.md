Change: QCK-321
Version: v0.1
Spec-Hash: e055117f7743fd0249477a4afcb809080cca130a7b9998d0c69c3a2948949e1c

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T11:06:48+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test tests/*.test.mjs（cwd app，显式 glob）：248 pass/0 fail（基线 242＋qck321 六守卫；老守卫零回归，例外仅 chg026:92 白名单断言删 'written' 保留 health/view，口径演进见票面）；附件：evidence/0001-V-001.txt；Spec：e055117f7743fd0249477a4afcb809080cca130a7b9998d0c69c3a2948949e1c

- 2026-12-27T11:06:48+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：648 passed/0 failed/1 ignored（基线持平）；cargo build --offline exit0，二进制 mtime 19:06:18＞前端源 19:05:13（brotli 重嵌链，见 /tmp/qck321-build.log）；附件：evidence/0002-V-002.txt；Spec：e055117f7743fd0249477a4afcb809080cca130a7b9998d0c69c3a2948949e1c

- 2026-12-27T11:06:48+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出零漂移；附件：evidence/0003-V-003.txt；Spec：e055117f7743fd0249477a4afcb809080cca130a7b9998d0c69c3a2948949e1c

- 2026-12-27T12:08:28+00:00 V-004 **passed** VERIFIED_CODE/local
  装载直证：双槽空闲门前过后检均busy:false；build exit0 二进制19:06:18＞源19:05:13；brotli重嵌EMBED_ALL_5_MATCH（543bin）；controller 568803→751703＋pong；load320-gui(569114)退净→load321-gui pid=753192 KillMode=process；IsViewable 1280x880 _NET_WM_PID核一致；8083=11700/8089=11514未动。真机目视待用户。；附件：evidence/0004-V-004.txt；Spec：e055117f7743fd0249477a4afcb809080cca130a7b9998d0c69c3a2948949e1c
