Change: QCK-286
Version: v0.1
Spec-Hash: df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-22T15:56:10+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && node --check crates/saobing-app/app/dialog.js && { cargo build --offline -p saobing-app 2>&1 | tail -n 2; exit ${PIPESTATUS[0]}; } && echo NODE_BUILD_OK"] exit=0；附件：evidence/0001-V-001.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T15:56:10+00:00 V-002 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'sw-track' crates/saobing-app/app/app.js && grep -qF 'data-dep' crates/saobing-app/app/app.js && grep -qF \"script: 'mf_deps'\" crates/saobing-app/app/app.js && grep -qF \"type: 'switch'\" crates/saobing-app/app/app.js && grep -qF \"key === 'mf_deps'\" crates/saobing-app/app/dialog.js && grep -qF dialog_fit crates/saobing-app/app/dialog.js && grep -qF '\"dialog_fit\"' crates/saobing-app/src/main.rs && grep -qF '.mf.switch' crates/saobing-app/app/style.css && grep -qF '.mf[hidden]' crates/saobing-app/app/style.css && grep -qF 'light\" .mf.switch' crates/saobing-app/app/style.css && grep -qF '上面的续写开关' crates/saobing-app/app/app.js && echo STATIC_MARKERS_OK"] exit=1；附件：evidence/0002-V-002.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T15:56:45+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && node --check crates/saobing-app/app/dialog.js && { cargo build --offline -p saobing-app 2>&1 | tail -n 2; exit ${PIPESTATUS[0]}; } && echo NODE_BUILD_OK"] exit=0；附件：evidence/0003-V-001.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T15:56:45+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'sw-track' crates/saobing-app/app/app.js && grep -qF 'data-dep' crates/saobing-app/app/app.js && grep -qF \"script: 'mf_deps'\" crates/saobing-app/app/app.js && grep -qF \"type: 'switch'\" crates/saobing-app/app/app.js && grep -qF \"key === 'mf_deps'\" crates/saobing-app/app/dialog.js && grep -qF dialog_fit crates/saobing-app/app/dialog.js && grep -qF '\"dialog_fit\"' crates/saobing-app/src/main.rs && grep -qF '.mf.switch' crates/saobing-app/app/style.css && grep -qF '.mf[hidden]' crates/saobing-app/app/style.css && grep -qF 'light\"] .mf.switch' crates/saobing-app/app/style.css && grep -qF '上面的续写开关' crates/saobing-app/app/app.js && echo STATIC_MARKERS_OK"] exit=0；附件：evidence/0004-V-002.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T15:56:45+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -A4 \"if (kind === 'mf')\" crates/saobing-app/app/dialog.js | grep -qF '[id^=\"mf_\"]' && grep -qF \"el.type === 'checkbox' ? el.checked : el.value\" crates/saobing-app/app/dialog.js && grep -qF 'reread: f.memory, cont: f.cont, allow_same_day: f.allow_same_day, styleprofile: f.styleprofile, nocache: f.nocache' crates/saobing-app/app/app.js && test \"$(grep -cF \"dep: 'cont'\" crates/saobing-app/app/app.js)\" -eq 5 && test -z \"$(grep \"key: 'requirements'\" crates/saobing-app/app/app.js | grep -F dep)\" && test \"$(git diff --numstat -- crates/saobing-app/src/main.rs | awk '{print $2}')\" -eq 0 && echo CONTRACT_OK"] exit=0；附件：evidence/0005-V-003.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T15:56:45+00:00 V-004 **passed** VERIFIED_CODE/static
  单据门禁静态记录：QCK-286 单卡 plan_valid 通过（approve→plan-stamp→seal-plan→IMPLEMENTING，tasks T-001..004 done）；V-001..003 命令全 passed；改动文件清单＝app.js/dialog.js/style.css/src/main.rs 四个（source 内含 git diff --name-only 快照与 collect/mapping 原文行）；全仓 ./sdd validate 因其它 VERIFIED 单 tree_hash 过期为红，属后续提交片既定动作，不在本单范围；真机弹框观感验收待用户；附件：evidence/0006-V-004.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T16:50:20+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && node --check crates/saobing-app/app/dialog.js && { cargo build --offline -p saobing-app 2>&1 | tail -n 2; exit ${PIPESTATUS[0]}; } && echo NODE_BUILD_OK"] exit=0；附件：evidence/0007-V-001.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T16:50:20+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'sw-track' crates/saobing-app/app/app.js && grep -qF 'data-dep' crates/saobing-app/app/app.js && grep -qF \"script: 'mf_deps'\" crates/saobing-app/app/app.js && grep -qF \"type: 'switch'\" crates/saobing-app/app/app.js && grep -qF \"key === 'mf_deps'\" crates/saobing-app/app/dialog.js && grep -qF dialog_fit crates/saobing-app/app/dialog.js && grep -qF '\"dialog_fit\"' crates/saobing-app/src/main.rs && grep -qF '.mf.switch' crates/saobing-app/app/style.css && grep -qF '.mf[hidden]' crates/saobing-app/app/style.css && grep -qF 'light\"] .mf.switch' crates/saobing-app/app/style.css && grep -qF '上面的续写开关' crates/saobing-app/app/app.js && echo STATIC_MARKERS_OK"] exit=0；附件：evidence/0008-V-002.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T16:50:21+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -A4 \"if (kind === 'mf')\" crates/saobing-app/app/dialog.js | grep -qF '[id^=\"mf_\"]' && grep -qF \"el.type === 'checkbox' ? el.checked : el.value\" crates/saobing-app/app/dialog.js && grep -qF 'reread: f.memory, cont: f.cont, allow_same_day: f.allow_same_day, styleprofile: f.styleprofile, nocache: f.nocache' crates/saobing-app/app/app.js && test \"$(grep -cF \"dep: 'cont'\" crates/saobing-app/app/app.js)\" -eq 5 && test -z \"$(grep \"key: 'requirements'\" crates/saobing-app/app/app.js | grep -F dep)\" && test \"$(git diff --numstat -- crates/saobing-app/src/main.rs | awk '{print $2}')\" -eq 0 && echo CONTRACT_OK"] exit=0；附件：evidence/0009-V-003.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T16:50:21+00:00 V-004 **passed** VERIFIED_CODE/static
  单据门禁静态记录：QCK-286 单卡 plan_valid 通过（approve→plan-stamp→seal-plan→IMPLEMENTING，tasks T-001..004 done）；V-001..003 命令全 passed；改动文件清单＝app.js/dialog.js/style.css/src/main.rs 四个（source 内含 git diff --name-only 快照与 collect/mapping 原文行）；全仓 ./sdd validate 因其它 VERIFIED 单 tree_hash 过期为红，属后续提交片既定动作，不在本单范围；真机弹框观感验收待用户；附件：evidence/0010-V-004.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T16:55:17+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && node --check crates/saobing-app/app/dialog.js && { cargo build --offline -p saobing-app 2>&1 | tail -n 2; exit ${PIPESTATUS[0]}; } && echo NODE_BUILD_OK"] exit=0；附件：evidence/0011-V-001.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T16:55:17+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'sw-track' crates/saobing-app/app/app.js && grep -qF 'data-dep' crates/saobing-app/app/app.js && grep -qF \"script: 'mf_deps'\" crates/saobing-app/app/app.js && grep -qF \"type: 'switch'\" crates/saobing-app/app/app.js && grep -qF \"key === 'mf_deps'\" crates/saobing-app/app/dialog.js && grep -qF dialog_fit crates/saobing-app/app/dialog.js && grep -qF '\"dialog_fit\"' crates/saobing-app/src/main.rs && grep -qF '.mf.switch' crates/saobing-app/app/style.css && grep -qF '.mf[hidden]' crates/saobing-app/app/style.css && grep -qF 'light\"] .mf.switch' crates/saobing-app/app/style.css && grep -qF '上面的续写开关' crates/saobing-app/app/app.js && echo STATIC_MARKERS_OK"] exit=0；附件：evidence/0012-V-002.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T16:55:17+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -A4 \"if (kind === 'mf')\" crates/saobing-app/app/dialog.js | grep -qF '[id^=\"mf_\"]' && grep -qF \"el.type === 'checkbox' ? el.checked : el.value\" crates/saobing-app/app/dialog.js && grep -qF 'reread: f.memory, cont: f.cont, allow_same_day: f.allow_same_day, styleprofile: f.styleprofile, nocache: f.nocache' crates/saobing-app/app/app.js && test \"$(grep -cF \"dep: 'cont'\" crates/saobing-app/app/app.js)\" -eq 5 && test -z \"$(grep \"key: 'requirements'\" crates/saobing-app/app/app.js | grep -F dep)\" && test \"$(git diff --numstat -- crates/saobing-app/src/main.rs | awk '{print $2}')\" -eq 0 && echo CONTRACT_OK"] exit=0；附件：evidence/0013-V-003.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-22T16:55:17+00:00 V-004 **passed** VERIFIED_CODE/static
  单据门禁静态记录：QCK-286 单卡 plan_valid 通过（approve→plan-stamp→seal-plan→IMPLEMENTING，tasks T-001..004 done）；V-001..003 命令全 passed；改动文件清单＝app.js/dialog.js/style.css/src/main.rs 四个（source 内含 git diff --name-only 快照与 collect/mapping 原文行）；全仓 ./sdd validate 因其它 VERIFIED 单 tree_hash 过期为红，属后续提交片既定动作，不在本单范围；真机弹框观感验收待用户；附件：evidence/0014-V-004.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T13:10:17+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && node --check crates/saobing-app/app/dialog.js && { cargo build --offline -p saobing-app 2>&1 | tail -n 2; exit ${PIPESTATUS[0]}; } && echo NODE_BUILD_OK"] exit=0；附件：evidence/0015-V-001.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T13:10:17+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'sw-track' crates/saobing-app/app/app.js && grep -qF 'data-dep' crates/saobing-app/app/app.js && grep -qF \"script: 'mf_deps'\" crates/saobing-app/app/app.js && grep -qF \"type: 'switch'\" crates/saobing-app/app/app.js && grep -qF \"key === 'mf_deps'\" crates/saobing-app/app/dialog.js && grep -qF dialog_fit crates/saobing-app/app/dialog.js && grep -qF '\"dialog_fit\"' crates/saobing-app/src/main.rs && grep -qF '.mf.switch' crates/saobing-app/app/style.css && grep -qF '.mf[hidden]' crates/saobing-app/app/style.css && grep -qF 'light\"] .mf.switch' crates/saobing-app/app/style.css && grep -qF '上面的续写开关' crates/saobing-app/app/app.js && echo STATIC_MARKERS_OK"] exit=0；附件：evidence/0016-V-002.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T13:10:17+00:00 V-003 **failed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -A4 \"if (kind === 'mf')\" crates/saobing-app/app/dialog.js | grep -qF '[id^=\"mf_\"]' && grep -qF \"el.type === 'checkbox' ? el.checked : el.value\" crates/saobing-app/app/dialog.js && grep -qF 'reread: f.memory, cont: f.cont, allow_same_day: f.allow_same_day, styleprofile: f.styleprofile, nocache: f.nocache' crates/saobing-app/app/app.js && test \"$(grep -cF \"dep: 'cont'\" crates/saobing-app/app/app.js)\" -eq 5 && test -z \"$(grep \"key: 'requirements'\" crates/saobing-app/app/app.js | grep -F dep)\" && test \"$(git diff --numstat -- crates/saobing-app/src/main.rs | awk '{print $2}')\" -eq 0 && echo CONTRACT_OK"] exit=2；附件：evidence/0017-V-003.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T13:12:20+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && node --check crates/saobing-app/app/dialog.js && { cargo build --offline -p saobing-app 2>&1 | tail -n 2; exit ${PIPESTATUS[0]}; } && echo NODE_BUILD_OK"] exit=0；附件：evidence/0018-V-001.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T13:12:23+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'sw-track' crates/saobing-app/app/app.js && grep -qF 'data-dep' crates/saobing-app/app/app.js && grep -qF \"script: 'mf_deps'\" crates/saobing-app/app/app.js && grep -qF \"type: 'switch'\" crates/saobing-app/app/app.js && grep -qF \"key === 'mf_deps'\" crates/saobing-app/app/dialog.js && grep -qF dialog_fit crates/saobing-app/app/dialog.js && grep -qF '\"dialog_fit\"' crates/saobing-app/src/main.rs && grep -qF '.mf.switch' crates/saobing-app/app/style.css && grep -qF '.mf[hidden]' crates/saobing-app/app/style.css && grep -qF 'light\"] .mf.switch' crates/saobing-app/app/style.css && grep -qF '上面的续写开关' crates/saobing-app/app/app.js && echo STATIC_MARKERS_OK"] exit=0；附件：evidence/0019-V-002.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T13:12:24+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -A4 \"if (kind === 'mf')\" crates/saobing-app/app/dialog.js | grep -qF '[id^=\"mf_\"]' && grep -qF \"el.type === 'checkbox' ? el.checked : el.value\" crates/saobing-app/app/dialog.js && grep -qF 'reread: f.memory, cont: f.cont, allow_same_day: f.allow_same_day, styleprofile: f.styleprofile, nocache: f.nocache' crates/saobing-app/app/app.js && test \"$(grep -cF \"dep: 'cont'\" crates/saobing-app/app/app.js)\" -eq 5 && test -z \"$(grep \"key: 'requirements'\" crates/saobing-app/app/app.js | grep -F dep)\" && h=$(git log --format=%H --grep='CHANGE-ID: QCK-286' -1); [ -n \"$h\" ] || { echo NO_COMMIT; exit 1; }; d=$(git diff --numstat \"$h^\" \"$h\" -- crates/saobing-app/src/main.rs | awk '{print $2}'); test \"${d:-0}\" -eq 0 && echo CONTRACT_OK"] exit=0；附件：evidence/0020-V-003.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T13:12:34+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0021-V-004.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T14:26:32+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && node --check crates/saobing-app/app/dialog.js && { cargo build --offline -p saobing-app 2>&1 | tail -n 2; exit ${PIPESTATUS[0]}; } && echo NODE_BUILD_OK"] exit=0；附件：evidence/0022-V-001.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T14:26:32+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'sw-track' crates/saobing-app/app/app.js && grep -qF 'data-dep' crates/saobing-app/app/app.js && grep -qF \"script: 'mf_deps'\" crates/saobing-app/app/app.js && grep -qF \"type: 'switch'\" crates/saobing-app/app/app.js && grep -qF \"key === 'mf_deps'\" crates/saobing-app/app/dialog.js && grep -qF dialog_fit crates/saobing-app/app/dialog.js && grep -qF '\"dialog_fit\"' crates/saobing-app/src/main.rs && grep -qF '.mf.switch' crates/saobing-app/app/style.css && grep -qF '.mf[hidden]' crates/saobing-app/app/style.css && grep -qF 'light\"] .mf.switch' crates/saobing-app/app/style.css && grep -qF '上面的续写开关' crates/saobing-app/app/app.js && echo STATIC_MARKERS_OK"] exit=0；附件：evidence/0023-V-002.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T14:26:32+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -A4 \"if (kind === 'mf')\" crates/saobing-app/app/dialog.js | grep -qF '[id^=\"mf_\"]' && grep -qF \"el.type === 'checkbox' ? el.checked : el.value\" crates/saobing-app/app/dialog.js && grep -qF 'reread: f.memory, cont: f.cont, allow_same_day: f.allow_same_day, styleprofile: f.styleprofile, nocache: f.nocache' crates/saobing-app/app/app.js && test \"$(grep -cF \"dep: 'cont'\" crates/saobing-app/app/app.js)\" -eq 5 && test -z \"$(grep \"key: 'requirements'\" crates/saobing-app/app/app.js | grep -F dep)\" && h=$(git log --format=%H --grep='CHANGE-ID: QCK-286' -1); [ -n \"$h\" ] || { echo NO_COMMIT; exit 1; }; d=$(git diff --numstat \"$h^\" \"$h\" -- crates/saobing-app/src/main.rs | awk '{print $2}'); test \"${d:-0}\" -eq 0 && echo CONTRACT_OK"] exit=0；附件：evidence/0024-V-003.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T14:26:32+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0025-V-004.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T15:00:53+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "node --check crates/saobing-app/app/app.js && node --check crates/saobing-app/app/dialog.js && { cargo build --offline -p saobing-app 2>&1 | tail -n 2; exit ${PIPESTATUS[0]}; } && echo NODE_BUILD_OK"] exit=0；附件：evidence/0026-V-001.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T15:00:53+00:00 V-002 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -qF 'sw-track' crates/saobing-app/app/app.js && grep -qF 'data-dep' crates/saobing-app/app/app.js && grep -qF \"script: 'mf_deps'\" crates/saobing-app/app/app.js && grep -qF \"type: 'switch'\" crates/saobing-app/app/app.js && grep -qF \"key === 'mf_deps'\" crates/saobing-app/app/dialog.js && grep -qF dialog_fit crates/saobing-app/app/dialog.js && grep -qF '\"dialog_fit\"' crates/saobing-app/src/main.rs && grep -qF '.mf.switch' crates/saobing-app/app/style.css && grep -qF '.mf[hidden]' crates/saobing-app/app/style.css && grep -qF 'light\"] .mf.switch' crates/saobing-app/app/style.css && grep -qF '上面的续写开关' crates/saobing-app/app/app.js && echo STATIC_MARKERS_OK"] exit=0；附件：evidence/0027-V-002.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T15:00:53+00:00 V-003 **passed** VERIFIED_CODE/local
  argv=["bash", "-c", "grep -A4 \"if (kind === 'mf')\" crates/saobing-app/app/dialog.js | grep -qF '[id^=\"mf_\"]' && grep -qF \"el.type === 'checkbox' ? el.checked : el.value\" crates/saobing-app/app/dialog.js && grep -qF 'reread: f.memory, cont: f.cont, allow_same_day: f.allow_same_day, styleprofile: f.styleprofile, nocache: f.nocache' crates/saobing-app/app/app.js && test \"$(grep -cF \"dep: 'cont'\" crates/saobing-app/app/app.js)\" -eq 5 && test -z \"$(grep \"key: 'requirements'\" crates/saobing-app/app/app.js | grep -F dep)\" && h=$(git log --format=%H --grep='CHANGE-ID: QCK-286' -1); [ -n \"$h\" ] || { echo NO_COMMIT; exit 1; }; d=$(git diff --numstat \"$h^\" \"$h\" -- crates/saobing-app/src/main.rs | awk '{print $2}'); test \"${d:-0}\" -eq 0 && echo CONTRACT_OK"] exit=0；附件：evidence/0028-V-003.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1

- 2026-12-23T15:00:53+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0029-V-004.txt；Spec：df85e07119d130367c11be5c3fc7c6e97b2c37fde2c43caf6ee10c82f1a2ddd1
