Change: QCK-328
Version: v0.1
Spec-Hash: 00a7b889180ea0e03df76c00d80537268ca24cc6148155078f33df4272661ad3

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T20:24:07+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：665 passed/0 failed/1 ignored（基线660+新增5守卫测试全绿），exit0；附件：evidence/0001-V-001.txt；Spec：00a7b889180ea0e03df76c00d80537268ca24cc6148155078f33df4272661ad3

- 2026-12-27T20:24:07+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出 exit0；node --test tests/*.test.mjs（saobing-app/app）260 pass/0 fail 原样（/tmp/qck328-node.log，前端零改动）；附件：evidence/0002-V-002.txt；Spec：00a7b889180ea0e03df76c00d80537268ca24cc6148155078f33df4272661ad3

- 2026-12-27T20:24:07+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo build --offline exit0；附件：evidence/0003-V-003.txt；Spec：00a7b889180ea0e03df76c00d80537268ca24cc6148155078f33df4272661ad3

- 2026-12-27T20:27:25+00:00 V-004 **passed** VERIFIED_CODE/local
  空闲门双槽 busy:false 过门；build --offline exit0（bin mtime 04:24:01）；裸 grep debug 二进制「状态与活动物理常识硬规则」=1、「独占占用」=4（服务实跑 target/debug，非 release）；restart controller 406941→526228 pong；旧 GUI 407188 TERM 停净，新 unit saobing-gui-qck328 PID 526695，窗口 IsViewable＋pid 核对＋lstart＞bin mtime；8083/8089 未动；重启后双槽仍 false，journal panic=0；附件：evidence/0004-V-004.txt；Spec：00a7b889180ea0e03df76c00d80537268ca24cc6148155078f33df4272661ad3
