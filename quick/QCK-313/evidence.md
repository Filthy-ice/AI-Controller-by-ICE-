Change: QCK-313
Version: v0.1
Spec-Hash: 514e01f51eb052af1cade88342c4009e7a3a9d70cb2a09eeb7a913d0d816ce0c

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T06:35:48+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo build --offline 过；cargo test --offline --workspace 全绿（core 615/0failed/1ignored＋app 12＋3，首轮 opencode fakebin Text-file-busy 偶发已复跑排除）；cargo fmt --all 后 --check 零漂移。日志 /tmp/qck313-build.log、/tmp/qck313-test.log、/tmp/qck313-fmt.log；附件：evidence/0001-V-001.txt；Spec：514e01f51eb052af1cade88342c4009e7a3a9d70cb2a09eeb7a913d0d816ce0c

- 2026-12-27T06:35:48+00:00 V-002 **passed** VERIFIED_CODE/local
  diff 仅 items.rs/items_guard.rs/cast_ui.rs/app.js＋node 守卫新文件＋账本；lib.rs 零改动；items_prune_dangling 零变更行；item_owner_validate 仅被 crosscheck 新增调用不改本体；会话前既有脏文件 main.rs/tauri.conf.json 未触碰；附件：evidence/0002-V-002.txt；Spec：514e01f51eb052af1cade88342c4009e7a3a9d70cb2a09eeb7a913d0d816ce0c

- 2026-12-27T06:35:49+00:00 V-003 **passed** VERIFIED_CODE/local
  Rust 新守卫 4 支全过（crosscheck 四情形／保存路一 cast_save_item_payload 端到端／保存路二 items_payload_save_only 端到端／view 对账只读不改盘）；node 新守卫 3 支全过（预检存在／请求前阻断／对账键与文案）；全量 node 157/157；附件：evidence/0003-V-003.txt；Spec：514e01f51eb052af1cade88342c4009e7a3a9d70cb2a09eeb7a913d0d816ce0c

- 2026-12-27T07:59:42+00:00 V-001 **passed** VERIFIED_CODE/local
  QCK-313 V-001 build/test 全量阶段二复跑证据（2026-12-27 15:55 → /tmp/phase2-cargo-test.log exit=0）；附件：evidence/0004-V-001.txt；Spec：514e01f51eb052af1cade88342c4009e7a3a9d70cb2a09eeb7a913d0d816ce0c

- 2026-12-27T07:59:42+00:00 V-002 **passed** VERIFIED_CODE/local
  QCK-313 V-002 范围核验证据（阶段二 HEAD 2eaca37）；附件：evidence/0005-V-002.txt；Spec：514e01f51eb052af1cade88342c4009e7a3a9d70cb2a09eeb7a913d0d816ce0c

- 2026-12-27T07:59:42+00:00 V-003 **passed** VERIFIED_CODE/local
  QCK-313 V-003 守卫支数阶段二复跑证据（2026-12-27 15:55）；附件：evidence/0006-V-003.txt；Spec：514e01f51eb052af1cade88342c4009e7a3a9d70cb2a09eeb7a913d0d816ce0c

- 2026-12-27T07:59:42+00:00 V-004 **passed** VERIFIED_CODE/local
  QCK-313 V-004 装载整机直证（阶段二补录，引 12-27 装载阶段一 /tmp/load1227-evidence.txt，只读 socket，测试专用书机械计数/键名；附件：evidence/0007-V-004.txt；Spec：514e01f51eb052af1cade88342c4009e7a3a9d70cb2a09eeb7a913d0d816ce0c
