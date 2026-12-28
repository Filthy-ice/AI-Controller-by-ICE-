Change: QCK-330
Version: v0.1
Spec-Hash: ab9fcc9a316e9ef2f5543ce9ef61d7f317a07f9eedf8b011acec4cabeab8b131

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-28T13:15:38+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：669 passed / 0 failed / 1 ignored（基线665只增不减，+4为QCK-330新增Rust纯函数测试），exit 0；附件：evidence/0001-V-001.txt；Spec：ab9fcc9a316e9ef2f5543ce9ef61d7f317a07f9eedf8b011acec4cabeab8b131

- 2026-12-28T13:15:38+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出 exit0；node --test tests/*.test.mjs（cwd app）263 pass / 0 fail（基线260只增不减，+3为qck330守卫），日志另见 /tmp/qck330-node.log；附件：evidence/0002-V-002.txt；Spec：ab9fcc9a316e9ef2f5543ce9ef61d7f317a07f9eedf8b011acec4cabeab8b131

- 2026-12-28T13:15:38+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo build --offline exit 0，仅历史遗留 warning（saobing-core 27 + lib.rs:848 last_engine），无新增；附件：evidence/0003-V-003.txt；Spec：ab9fcc9a316e9ef2f5543ce9ef61d7f317a07f9eedf8b011acec4cabeab8b131

- 2026-12-28T13:23:13+00:00 V-004 **passed** VERIFIED_CODE/local
  强制重建+brotli重嵌核验：解包app.js与源sha256一致(a2a3be2e…482fc)，后端串grep达标(model_remove=3)，空闲门双槽busy:false，装载重启ping/pong且panic=0；证据 /tmp/qck330-v004.log；附件：evidence/0004-V-004.txt；Spec：ab9fcc9a316e9ef2f5543ce9ef61d7f317a07f9eedf8b011acec4cabeab8b131
