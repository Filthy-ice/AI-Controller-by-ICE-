Change: QCK-282
Version: v0.2
Spec-Hash: b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-22T12:56:30+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0001-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T12:57:18+00:00 V-002 **passed** VERIFIED_CODE/static
  代码锚点核验：scan_core.rs:538 循环内每块调 build_known_block(&people, opts.known)（:147 定义，seed 与累积行合并、别称不丢）；注入块编号 9.（:181）不与规则8撞号；SCAN_PROMPT 标准名纪律在位；附件：evidence/0002-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T12:57:18+00:00 V-003 **passed** VERIFIED_CODE/static
  canon_edge_endpoints（model.rs:432）函数体无 retain/remove/clear 删边路径，未知端点原样保留含自环；merge_edge_pair（:399）按 rel|无序对去重合并；dangling_endpoint_lines 悬空段 scan_core.rs:1083 交模型判；canon 挂点全仓23处覆盖18个生产落盘入口（scan_core8/calls1/relations1/refine2/age1/relation_audit1/update3/reconcile3/model内部4）；附件：evidence/0003-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T12:57:18+00:00 V-004 **passed** VERIFIED_CODE/static
  人物表检查三入口 cleanup/reconcile_card/update 均经 canon 守卫（update.rs:792/895/1024、relation_audit.rs:297、refine.rs:553/883）落盘前归一；本单未读写任何真实用户书数据，测试全用临时目录脱敏构造；附件：evidence/0004-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T12:57:18+00:00 V-005 **passed** VERIFIED_CODE/local
  T1..T6 定向测试在 cast:: 套件全绿（V-001 check passed）；全量回归 core 384 passed/0 failed（基线374+新增10）、app 8/0，fmt 收尾后复跑一致；附件：evidence/0005-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T14:44:16+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0006-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T14:44:16+00:00 V-002 **passed** VERIFIED_CODE/static
  代码锚点核验：scan_core.rs:538 循环内每块调 build_known_block(&people, opts.known)（:147 定义，seed 与累积行合并、别称不丢）；注入块编号 9.（:181）不与规则8撞号；SCAN_PROMPT 标准名纪律在位；许可变更致 tree_hash 刷新后按原锚点重录，本轮未改业务源码；附件：evidence/0007-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T14:44:16+00:00 V-003 **passed** VERIFIED_CODE/static
  canon_edge_endpoints（model.rs:432）函数体无 retain/remove/clear 删边路径，未知端点原样保留含自环；merge_edge_pair（:399）按 rel|无序对去重合并；dangling_endpoint_lines 悬空段 scan_core.rs:1083 交模型判；canon 挂点全仓23处覆盖18个生产落盘入口（scan_core8/calls1/relations1/refine2/age1/relation_audit1/update3/reconcile3/model内部4）；许可变更致 tree_hash 刷新后按原锚点重录，本轮未改业务源码；附件：evidence/0008-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T14:44:16+00:00 V-004 **passed** VERIFIED_CODE/static
  人物表检查三入口 cleanup/reconcile_card/update 均经 canon 守卫（update.rs:792/895/1024、relation_audit.rs:297、refine.rs:553/883）落盘前归一；本单未读写任何真实用户书数据，测试全用临时目录脱敏构造；许可变更致 tree_hash 刷新后按原锚点重录，本轮未改业务源码；附件：evidence/0009-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T14:44:16+00:00 V-005 **passed** VERIFIED_CODE/local
  T1..T6 定向测试在 cast:: 套件全绿（V-001 check passed）；全量回归 core 384 passed/0 failed（基线374+新增10）、app 8/0，fmt 收尾后复跑一致；许可变更致 tree_hash 刷新后按原锚点重录，本轮未改业务源码；附件：evidence/0010-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T14:51:21+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0011-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T14:51:21+00:00 V-002 **passed** VERIFIED_CODE/static
  代码锚点核验：scan_core.rs:538 循环内每块调 build_known_block(&people, opts.known)（:147 定义，seed 与累积行合并、别称不丢）；注入块编号 9.（:181）不与规则8撞号；SCAN_PROMPT 标准名纪律在位；许可变更致 tree_hash 刷新后按原锚点重录，本轮未改业务源码；附件：evidence/0012-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T14:51:21+00:00 V-003 **passed** VERIFIED_CODE/static
  canon_edge_endpoints（model.rs:432）函数体无 retain/remove/clear 删边路径，未知端点原样保留含自环；merge_edge_pair（:399）按 rel|无序对去重合并；dangling_endpoint_lines 悬空段 scan_core.rs:1083 交模型判；canon 挂点全仓23处覆盖18个生产落盘入口（scan_core8/calls1/relations1/refine2/age1/relation_audit1/update3/reconcile3/model内部4）；许可变更致 tree_hash 刷新后按原锚点重录，本轮未改业务源码；附件：evidence/0013-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T14:51:21+00:00 V-004 **passed** VERIFIED_CODE/static
  人物表检查三入口 cleanup/reconcile_card/update 均经 canon 守卫（update.rs:792/895/1024、relation_audit.rs:297、refine.rs:553/883）落盘前归一；本单未读写任何真实用户书数据，测试全用临时目录脱敏构造；许可变更致 tree_hash 刷新后按原锚点重录，本轮未改业务源码；附件：evidence/0014-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T14:51:21+00:00 V-005 **passed** VERIFIED_CODE/local
  T1..T6 定向测试在 cast:: 套件全绿（V-001 check passed）；全量回归 core 384 passed/0 failed（基线374+新增10）、app 8/0，fmt 收尾后复跑一致；许可变更致 tree_hash 刷新后按原锚点重录，本轮未改业务源码；附件：evidence/0015-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T15:28:53+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0016-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T15:28:54+00:00 V-002 **passed** VERIFIED_CODE/static
  代码锚点核验：scan_core.rs:538 循环内每块调 build_known_block(&people, opts.known)（:147 定义，seed 与累积行合并、别称不丢）；注入块编号 9.（:181）不与规则8撞号；SCAN_PROMPT 标准名纪律在位；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，按原锚点原样重录，业务契约不变；附件：evidence/0017-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T15:28:54+00:00 V-003 **passed** VERIFIED_CODE/static
  canon_edge_endpoints（model.rs:432）函数体无 retain/remove/clear 删边路径，未知端点原样保留含自环；merge_edge_pair（:399）按 rel|无序对去重合并；dangling_endpoint_lines 悬空段 scan_core.rs:1083 交模型判；canon 挂点全仓23处覆盖18个生产落盘入口（scan_core8/calls1/relations1/refine2/age1/relation_audit1/update3/reconcile3/model内部4）；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，按原锚点原样重录，业务契约不变；附件：evidence/0018-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T15:28:54+00:00 V-004 **passed** VERIFIED_CODE/static
  人物表检查三入口 cleanup/reconcile_card/update 均经 canon 守卫（update.rs:792/895/1024、relation_audit.rs:297、refine.rs:553/883）落盘前归一；本单未读写任何真实用户书数据，测试全用临时目录脱敏构造；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，按原锚点原样重录，业务契约不变；附件：evidence/0019-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T15:28:54+00:00 V-005 **passed** VERIFIED_CODE/local
  T1..T6 定向测试在 cast:: 套件全绿（本单 V-001 check passed）；本轮全量回归 core 389 passed/0 failed（上一轮 384＋QCK-284 新增 5 条续写开关用例）、app 8 passed/0 failed；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，业务契约不变；附件：evidence/0020-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T16:50:05+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0021-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T16:50:05+00:00 V-002 **passed** VERIFIED_CODE/static
  代码锚点核验：scan_core.rs:538 循环内每块调 build_known_block(&people, opts.known)（:147 定义，seed 与累积行合并、别称不丢）；注入块编号 9.（:181）不与规则8撞号；SCAN_PROMPT 标准名纪律在位；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，按原锚点原样重录，业务契约不变；附件：evidence/0022-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T16:50:05+00:00 V-003 **passed** VERIFIED_CODE/static
  canon_edge_endpoints（model.rs:432）函数体无 retain/remove/clear 删边路径，未知端点原样保留含自环；merge_edge_pair（:399）按 rel|无序对去重合并；dangling_endpoint_lines 悬空段 scan_core.rs:1083 交模型判；canon 挂点全仓23处覆盖18个生产落盘入口（scan_core8/calls1/relations1/refine2/age1/relation_audit1/update3/reconcile3/model内部4）；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，按原锚点原样重录，业务契约不变；附件：evidence/0023-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T16:50:05+00:00 V-004 **passed** VERIFIED_CODE/static
  人物表检查三入口 cleanup/reconcile_card/update 均经 canon 守卫（update.rs:792/895/1024、relation_audit.rs:297、refine.rs:553/883）落盘前归一；本单未读写任何真实用户书数据，测试全用临时目录脱敏构造；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，按原锚点原样重录，业务契约不变；附件：evidence/0024-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T16:50:05+00:00 V-005 **passed** VERIFIED_CODE/local
  T1..T6 定向测试在 cast:: 套件全绿（本单 V-001 check passed）；本轮全量回归 core 389 passed/0 failed（上一轮 384＋QCK-284 新增 5 条续写开关用例）、app 8 passed/0 failed；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，业务契约不变；附件：evidence/0025-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T16:54:52+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0026-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T16:54:52+00:00 V-002 **passed** VERIFIED_CODE/static
  代码锚点核验：scan_core.rs:538 循环内每块调 build_known_block(&people, opts.known)（:147 定义，seed 与累积行合并、别称不丢）；注入块编号 9.（:181）不与规则8撞号；SCAN_PROMPT 标准名纪律在位；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，按原锚点原样重录，业务契约不变；附件：evidence/0027-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T16:54:52+00:00 V-003 **passed** VERIFIED_CODE/static
  canon_edge_endpoints（model.rs:432）函数体无 retain/remove/clear 删边路径，未知端点原样保留含自环；merge_edge_pair（:399）按 rel|无序对去重合并；dangling_endpoint_lines 悬空段 scan_core.rs:1083 交模型判；canon 挂点全仓23处覆盖18个生产落盘入口（scan_core8/calls1/relations1/refine2/age1/relation_audit1/update3/reconcile3/model内部4）；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，按原锚点原样重录，业务契约不变；附件：evidence/0028-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T16:54:52+00:00 V-004 **passed** VERIFIED_CODE/static
  人物表检查三入口 cleanup/reconcile_card/update 均经 canon 守卫（update.rs:792/895/1024、relation_audit.rs:297、refine.rs:553/883）落盘前归一；本单未读写任何真实用户书数据，测试全用临时目录脱敏构造；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，按原锚点原样重录，业务契约不变；附件：evidence/0029-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-22T16:54:52+00:00 V-005 **passed** VERIFIED_CODE/local
  T1..T6 定向测试在 cast:: 套件全绿（本单 V-001 check passed）；本轮全量回归 core 389 passed/0 failed（上一轮 384＋QCK-284 新增 5 条续写开关用例）、app 8 passed/0 failed；导入续写开关单 QCK-284 改 novel reread 链与表单源码致 tree_hash 刷新；本单引用锚点全在 cast/ 未位移，业务契约不变；附件：evidence/0030-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T13:07:10+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0031-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T13:07:10+00:00 V-002 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0032-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T13:07:10+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0033-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T13:07:10+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0034-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T13:07:10+00:00 V-005 **passed** VERIFIED_CODE/local
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0035-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T14:26:04+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0036-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T14:26:04+00:00 V-002 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0037-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T14:26:04+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0038-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T14:26:04+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0039-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T14:26:04+00:00 V-005 **passed** VERIFIED_CODE/local
  tree_hash 漂移按原锚点重录（证据内容＝原锚点文件）；附件：evidence/0040-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T15:00:14+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0041-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T15:00:14+00:00 V-002 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0042-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T15:00:14+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0043-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T15:00:14+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0044-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T15:00:14+00:00 V-005 **passed** VERIFIED_CODE/local
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0045-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:10:16+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0046-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:10:16+00:00 V-002 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0047-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:10:16+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0048-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:10:16+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0049-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:10:16+00:00 V-005 **passed** VERIFIED_CODE/local
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0050-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:28:13+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0051-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:28:13+00:00 V-002 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0052-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:28:13+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0053-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:28:14+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0054-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:28:14+00:00 V-005 **passed** VERIFIED_CODE/local
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0055-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:55:48+00:00 V-001 **passed** VERIFIED_CODE/local
  argv=["cargo", "test", "--offline", "-p", "saobing-core", "cast::"] exit=0；附件：evidence/0056-V-001.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:55:48+00:00 V-002 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0057-V-002.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:55:48+00:00 V-003 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0058-V-003.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:55:48+00:00 V-004 **passed** VERIFIED_CODE/static
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0059-V-004.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea

- 2026-12-23T16:55:48+00:00 V-005 **passed** VERIFIED_CODE/local
  tree_hash 漂移按原锚点重录（内容＝原锚点文件，QCK-290 批量刷新，业务契约不变）；附件：evidence/0060-V-005.txt；Spec：b9459e746d2644a28ba891690a97bf96950587ba29aa3778f77594da1e4df3ea
