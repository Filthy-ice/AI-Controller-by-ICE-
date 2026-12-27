Change: QCK-312
Version: v0.1
Spec-Hash: 24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-27T06:45:40+00:00 V-001 **passed** VERIFIED_CODE/local
  cargo build --offline 过（0 error，/tmp/qck312-build.log）；cargo test --offline --workspace 全绿 core 616/0failed/1ignored＋app lib 13＋app main 3（/tmp/qck312-test.log）；cargo fmt --all 后 --check 零漂移 exit=0（/tmp/qck312-fmt.log；dry-run 漂移仅本票文件 /tmp/qck312-fmtdiff.log）；附件：evidence/0001-V-001.txt；Spec：24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

- 2026-12-27T06:45:40+00:00 V-002 **passed** VERIFIED_CODE/local
  守卫两支实跑 ok：core qck312_basalt可行性自适应 15 断言行（本机 nvidia-smi 实时空闲下 .basalt ok 恒 true、why 含自适应、上界 13800 保留、源码锁＋其余引擎闸门/lifecycle 符号回归）；app qck312_app层消费入口 9 断言行（launch 三口径豁免＋planned/reserved 排除＋非 basalt 公式回归）。/tmp/qck312-guardrun.log；附件：evidence/0002-V-002.txt；Spec：24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

- 2026-12-27T06:45:40+00:00 V-003 **passed** VERIFIED_CODE/local
  范围核验：本票触碰仅 feasibility.rs/srv.rs/models_ui.rs/lib.rs；lifecycle.rs 零改动（硬闸符号在位）；前端 index.html/style.css/dialog.js 零 diff、app.js 现有 diff 属 QCK-313 在案 WIP；Cargo.toml 零改动；静态硬闸比较 HEAD 5 处→工作树 4 处仅减 basalt 一处；附件：evidence/0003-V-003.txt；Spec：24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

- 2026-12-27T06:52:54+00:00 V-001 **passed** VERIFIED_CODE/local
  T-005 重录：cargo build --offline 0 error（/tmp/qck312b-build.log）；cargo test --offline --workspace 全绿 core 616/0failed/1ignored＋app lib 14（13＋函数级新守卫1）＋app main 3（/tmp/qck312b-test.log）；cargo fmt --all 后 --check exit=0 零漂移（/tmp/qck312b-fmt.log）；附件：evidence/0004-V-001.txt；Spec：24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

- 2026-12-27T06:52:54+00:00 V-002 **passed** VERIFIED_CODE/local
  T-005 重录：app 守卫 qck312_app层消费入口（含三入口切片断言 reserved_fit_ok 路由＋advisory＋禁直连比较＋非 basalt 回归）与函数级 qck312_reserved_fit_ok（reserved>0 时 basalt true、同条件非 basalt 按静态判定/边界300/301、fe.ok=false 透传）实跑通过（/tmp/qck312b-guardrun.log）；core 可行性守卫随全量绿；附件：evidence/0005-V-002.txt；Spec：24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

- 2026-12-27T06:52:54+00:00 V-003 **passed** VERIFIED_CODE/local
  T-005 重录：本票触碰仅 feasibility.rs/srv.rs（前轮）＋lib.rs/models_ui.rs（累计 diff 两文件＋248/−21）；三处对 basalt 目标直连比较仅剩共享判定非 basalt 分支与守卫断言串；app.js/index.html/dialog.js/Cargo.toml 零触碰；非 basalt fits/why/force 逐串回归断言锁死；附件：evidence/0006-V-003.txt；Spec：24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

- 2026-12-27T07:59:24+00:00 V-001 **passed** VERIFIED_CODE/local
  QCK-312 V-001 build/test/fmt 阶段二复跑证据（2026-12-27 15:55，HEAD 2eaca37 工作树干净）；附件：evidence/0007-V-001.txt；Spec：24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

- 2026-12-27T07:59:24+00:00 V-002 **passed** VERIFIED_CODE/local
  QCK-312 V-002 守卫支数阶段二复跑证据（2026-12-27 15:55 → /tmp/phase2-cargo-test.log）；附件：evidence/0008-V-002.txt；Spec：24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

- 2026-12-27T07:59:24+00:00 V-003 **passed** VERIFIED_CODE/local
  QCK-312 V-003 范围核验证据（阶段二 HEAD 2eaca37）；附件：evidence/0009-V-003.txt；Spec：24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca

- 2026-12-27T07:59:24+00:00 V-004 **passed** VERIFIED_CODE/local
  QCK-312 V-004 装载整机直证（阶段二补录，2026-12-27 15:55+，只读 socket RPC，未动任何进程/模型）；附件：evidence/0010-V-004.txt；Spec：24fd36867f489733d7a6770b2f9cc2e789f02f28815c9f4cf5dbf4d026d190ca
