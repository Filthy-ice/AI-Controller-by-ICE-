Change: QCK-327
Version: v0.1
Spec-Hash: c39d997a0c56c8b52f762071b26deca14227c699868b1e684468894b9c1e2d21

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T19:11:29+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test tests/*.test.mjs（cwd crates/saobing-app/app）：tests 260 / pass 260 / fail 0（基线 254＋QCK-327 新增 qck327 6 条全绿）；本机 node v26.3.0；附件：evidence/0001-V-001.txt；Spec：c39d997a0c56c8b52f762071b26deca14227c699868b1e684468894b9c1e2d21

- 2026-12-27T19:11:29+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：660 passed / 0 failed / 1 ignored，与基线一致（Rust 零改动不回归）；附件：evidence/0002-V-002.txt；Spec：c39d997a0c56c8b52f762071b26deca14227c699868b1e684468894b9c1e2d21

- 2026-12-27T19:11:29+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check exit0 零输出；cargo build --offline exit0（saobing-app 重编译，bin mtime 03:11:02＞本票前端源改动，brotli 重嵌）；附件：evidence/0003-V-003.txt；Spec：c39d997a0c56c8b52f762071b26deca14227c699868b1e684468894b9c1e2d21

- 2026-12-27T19:18:56+00:00 V-004 **passed** VERIFIED_CODE/local
  装载收口：空闲门双槽busy:false；build --offline exit0＋touch main.rs强制重链（bin mtime 03:14:50，工作树净＝bin即HEAD代码）；嵌入直证改为brotli解压扫描（裸grep对压缩JS无效）：3流含data-pdim-del/2流含删除该行；controller restart MainPID 291079→406941 pong；GUI旧qck326 291318停净→saobing-gui-qck327 PID 407188，窗8388651 IsViewable _NET_WM_PID核对 lstart 03:18:14＞bin mtime；8083/8089未动；重启后双槽仍busy:false；journal panic/fatal=0；附件：evidence/0004-V-004.txt；Spec：c39d997a0c56c8b52f762071b26deca14227c699868b1e684468894b9c1e2d21
