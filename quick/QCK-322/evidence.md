Change: QCK-322
Version: v0.1
Spec-Hash: 937b4807df5e63a240938f5e3fb205de688c4a5794262c531229df950a762c55

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T12:50:15+00:00 V-001 **passed** VERIFIED_CODE/local
  node --test tests/*.test.mjs（cwd app，显式 glob，node v24）：254 pass/0 fail（基线 248＋qck-affil-residual 六守卫；老守卫零回归零例外）；附件：evidence/0001-V-001.txt；Spec：937b4807df5e63a240938f5e3fb205de688c4a5794262c531229df950a762c55

- 2026-12-27T12:50:15+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：648 passed/0 failed/1 ignored（14+3+0+631+0，与基线一致）；附件：evidence/0002-V-002.txt；Spec：937b4807df5e63a240938f5e3fb205de688c4a5794262c531229df950a762c55

- 2026-12-27T12:50:15+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出（exit0）；cargo build --offline exit0（/tmp/affil-residual-build.log），二进制 mtime 20:50:03＞前端源 app.js 20:47:46＝重嵌；附件：evidence/0003-V-003.txt；Spec：937b4807df5e63a240938f5e3fb205de688c4a5794262c531229df950a762c55
