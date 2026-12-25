Change: QCK-305
Version: v0.1
Spec-Hash: 26982f5fe3a9b673b470a20b8cb3c876147b3a5c64631d4e57d24eada236b089

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-25T18:47:08+00:00 V-001 **passed** VERIFIED_CODE/static
  node --check app.js 通过；node --test tests/*.test.mjs 30/30（新 qck305-labels 5 支：四 stage 兜底文案与 core import_gate_label 逐字比对、闸名四映射＋旧名/未知兜底、消费点无残留三元、index.html data-tip 四闸）；cargo test --offline --workspace 全绿（553＋12 passed 0 failed 1 ignored）；改动 app.js（QCK305 标记块＋checkImportGate＋:3288 gates 说明＋注释）/index.html（nv-resume data-tip）/novel_ui.rs src_guard 断言串同步（本票发现旧守卫锁死两分支三元，同步为 gateNameLabel 调用，属单测护栏非 core）；清单落 /tmp/qck305-guard.txt 零残留；人工核验点：进书 toast 势力闸/物品闸文案待重启窗口；附件：evidence/0001-V-001.txt；Spec：26982f5fe3a9b673b470a20b8cb3c876147b3a5c64631d4e57d24eada236b089
