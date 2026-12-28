Change: QCK-331
Version: v0.1
Spec-Hash: a518288428e9791951bdc8dc6468b0b810e9454db8a5242c1922c47926da5b20

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-28T15:10:07+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：679 passed/0 failed/1 ignored（基线669只增不减，+10为本票Rust新增测试），exit 0；附件：evidence/0001-V-001.txt；Spec：a518288428e9791951bdc8dc6468b0b810e9454db8a5242c1922c47926da5b20

- 2026-12-28T15:10:07+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出 exit0；node --test tests/*.test.mjs：274 pass/0 fail（基线263只增不减，+11为本票新增断言），exit 0；附件：evidence/0002-V-002.txt；Spec：a518288428e9791951bdc8dc6468b0b810e9454db8a5242c1922c47926da5b20

- 2026-12-28T15:10:07+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo build --offline exit 0，Finished dev profile；附件：evidence/0003-V-003.txt；Spec：a518288428e9791951bdc8dc6468b0b810e9454db8a5242c1922c47926da5b20

- 2026-12-28T15:22:29+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：680 passed/0 failed/1 ignored（修正单后重跑，基线669只增不减），exit 0；附件：evidence/0004-V-001.txt；Spec：a518288428e9791951bdc8dc6468b0b810e9454db8a5242c1922c47926da5b20

- 2026-12-28T15:22:29+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出 exit0（/tmp/qck331-fmt.log 空）；node --test tests/*.test.mjs：274 pass/0 fail（修正单后重跑，基线263只增不减），exit 0；附件：evidence/0005-V-002.txt；Spec：a518288428e9791951bdc8dc6468b0b810e9454db8a5242c1922c47926da5b20

- 2026-12-28T15:22:29+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo build --offline exit 0，Finished dev profile（修正单后重跑）；附件：evidence/0006-V-003.txt；Spec：a518288428e9791951bdc8dc6468b0b810e9454db8a5242c1922c47926da5b20

- 2026-12-28T15:39:37+00:00 V-004 **passed** VERIFIED_CODE/local
  强制重建+brotli重嵌验证（app.js/style.css 源sha256一致，index.html 经代码生成注入nonce后含本票全部新串），后端串 cast_infer_roles=19/本书叙事角色=1，空闲门首轮双槽busy:false，GUI unit saobing-gui-qck331 pid415130 窗口Normal+_NET_WM_PID相符，lstart>二进制mtime，ping/pong ok，复查busy:false，journal panic=0；附件：evidence/0007-V-004.txt；Spec：a518288428e9791951bdc8dc6468b0b810e9454db8a5242c1922c47926da5b20
