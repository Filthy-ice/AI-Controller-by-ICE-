Change: CHG-016
Version: v0.1
Spec-Hash: 479757260400f9e4c6a84bb6fd1d1232802899dba0e53af82bbad5b773ffe244

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-25T18:30:03+00:00 V-001 **passed** VERIFIED_CODE/local
  REQ-001：node --test 势力级联四支全绿（单归属删行＋别称端点关系行/多归属只清事件不删行/owner 归一命中删行/默认不勾零级联）；fdel 级联先于删势力行与清映射；删行入口守卫见 /tmp/chg016-guard.txt（主体删除仅 fdel/pdel）；附件：evidence/0001-V-001.txt；Spec：479757260400f9e4c6a84bb6fd1d1232802899dba0e53af82bbad5b773ffe244

- 2026-12-25T18:30:03+00:00 V-002 **passed** VERIFIED_CODE/local
  REQ-002：node --test 人物级联四支全绿（端点含别称命中删关系行/唯一持有人删行/多持有人不动/默认不勾零删除）＋owner=人物命中；pdel 关系行删除由无条件改勾选驱动；附件：evidence/0002-V-002.txt；Spec：479757260400f9e4c6a84bb6fd1d1232802899dba0e53af82bbad5b773ffe244

- 2026-12-25T18:30:03+00:00 V-003 **passed** VERIFIED_CODE/local
  REQ-003：级联全机械归一全等不调模型；置脏走 CHG-014 自动保存＋删前 cast_snap 留底；回执 toast 汇总行数＋已自动留底；formBox check 类型现树已有，新增 boxOpts.hint（向后兼容）；node --check app.js dialog.js 通过；cargo test --offline --workspace 561 passed 0 failed；附件：evidence/0003-V-003.txt；Spec：479757260400f9e4c6a84bb6fd1d1232802899dba0e53af82bbad5b773ffe244

- 2026-12-25T18:55:21+00:00 V-001 **passed** VERIFIED_CODE/local
  账目回刷重录：现树 node --test chg016-logic 全绿＋cascadeFacDelete 接线在 fdel 主流程；附件：evidence/0004-V-001.txt；Spec：479757260400f9e4c6a84bb6fd1d1232802899dba0e53af82bbad5b773ffe244

- 2026-12-25T18:55:21+00:00 V-002 **passed** VERIFIED_CODE/local
  账目回刷重录：现树 chg016-logic 全绿＋cascadePersonDelete 接线＋del_edges/del_items 勾选驱动；附件：evidence/0005-V-002.txt；Spec：479757260400f9e4c6a84bb6fd1d1232802899dba0e53af82bbad5b773ffe244

- 2026-12-25T18:55:21+00:00 V-003 **passed** VERIFIED_CODE/local
  账目回刷重录：现树 CHG016-LOGIC 块内模型调用计数 0、留底 toast 已自动留底两处、boxOpts.hint 在位；附件：evidence/0006-V-003.txt；Spec：479757260400f9e4c6a84bb6fd1d1232802899dba0e53af82bbad5b773ffe244
