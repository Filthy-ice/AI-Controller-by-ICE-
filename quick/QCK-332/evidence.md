Change: QCK-332
Version: v0.1
Spec-Hash: 7a1e9742397ec62fc9e1fbbb6234737495cf4016db06a7f7d756fc8a6041cc0d

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-28T16:10:35+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo test --workspace --offline：683 passed/0 failed/1 ignored（基线680只增不减，QCK-332 新增 rust 3 条）；附件：evidence/0001-V-001.txt；Spec：7a1e9742397ec62fc9e1fbbb6234737495cf4016db06a7f7d756fc8a6041cc0d

- 2026-12-28T16:10:47+00:00 V-002 **passed** VERIFIED_CODE/local
  cargo fmt --check 零输出 exit0；node --test：276 pass/0 fail（基线274只增不减，+2）；附件：evidence/0002-V-002.txt；Spec：7a1e9742397ec62fc9e1fbbb6234737495cf4016db06a7f7d756fc8a6041cc0d

- 2026-12-28T16:10:47+00:00 V-003 **passed** VERIFIED_CODE/local
  cargo build --offline exit0；附件：evidence/0003-V-003.txt；Spec：7a1e9742397ec62fc9e1fbbb6234737495cf4016db06a7f7d756fc8a6041cc0d

- 2026-12-28T16:25:25+00:00 V-004 **passed** VERIFIED_CODE/local
  真机装载核验：clean重建exit0；brotli解包app.js/style.css与源sha256双MATCH（39 asset）；index走特征验证（叙事角色/nrole-dl/灰度needle全true，源658有效行614逐字命中，余44为codegen属性差异）；裸二进制grep灰度=2、nrole-dl=0（前端串已压缩属假阴性，解包app.js内nrole-dl=1）；空闲门第1次双槽busy:false；restart controller(506016)+新GUI unit saobing-gui-qck332(506267)，窗口IsViewable/_NET_WM_PID相符/lstart>mtime/ping-pong/双槽复查false/journal panic=0；附件：evidence/0004-V-004.txt；Spec：7a1e9742397ec62fc9e1fbbb6234737495cf4016db06a7f7d756fc8a6041cc0d
