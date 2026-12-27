Change: QCK-329
Version: v0.1
Spec-Hash: 38d7c7f5f3738dc644f6642183b3eb55d11a7ee79cca631fe1e0594abae7a72a

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T21:00:20+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：665 passed/0 failed/1 ignored（基线持平只增不减），exit0，日志 /tmp/qck329-cargo.log；附件：evidence/0001-V-001.txt；Spec：38d7c7f5f3738dc644f6642183b3eb55d11a7ee79cca631fe1e0594abae7a72a

- 2026-12-27T21:00:20+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo fmt --check 输出零 exit0（/tmp/qck329-fmt.log）；node --test tests/*.test.mjs 260 pass/0 fail exit0（/tmp/qck329-node.log）；附件：evidence/0002-V-002.txt；Spec：38d7c7f5f3738dc644f6642183b3eb55d11a7ee79cca631fe1e0594abae7a72a

- 2026-12-27T21:00:20+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo build --offline exit0，Finished dev profile，日志 /tmp/qck329-build.log；附件：evidence/0003-V-003.txt；Spec：38d7c7f5f3738dc644f6642183b3eb55d11a7ee79cca631fe1e0594abae7a72a

- 2026-12-27T21:05:06+00:00 V-004 **passed** VERIFIED_CODE/local
  空闲门双槽 busy:false 过门；二进制裸grep 设定槽位互斥=3/覆盖、包裹或占用=3/占用冲突句=1；restart controller MainPID 589402 active；GUI 旧526695 deleted后缀TERM→systemd-run saobing-gui-qck329 PID589669，窗口4194347 IsViewable，_NET_WM_PID=589669，lstart 05:04:38>bin mtime 05:00:10；重启后双槽busy:false、ping pong、journal panic=0；8083/8089模型进程未动；附件：evidence/0004-V-004.txt；Spec：38d7c7f5f3738dc644f6642183b3eb55d11a7ee79cca631fe1e0594abae7a72a
