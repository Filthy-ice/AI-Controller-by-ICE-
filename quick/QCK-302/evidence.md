Change: QCK-302
Version: v0.1
Spec-Hash: bddf216262abae309a7487d6bad6561398a42660b08d646b6ac95829802d71cb

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-25T18:01:08+00:00 V-001 **passed** VERIFIED_CODE/static
  node --check app.js/dialog.js 通过；node --test 8 passed 0 failed（含 qck302-logic.test.mjs 三断言：同书有表→false、异书→true、无表→true）；cargo test --offline --workspace 549 passed 0 failed 1 ignored；守卫挂全三入口（实测现树行号）：castBook 声明 :548、needCastReload 标记块 :550-555、fac/items 子标签守卫 :897-898、openBookDetail 三面板重载 :2489-2496、loadNovelCastTab 有表/清空分支 castBook 同步 :3524/:3528/:3531、kill 删表清空 :5507；人工核验点：装载后 A→B→A 切 fac/items 不再串书（等重启窗口）；附件：evidence/0001-V-001.txt；Spec：bddf216262abae309a7487d6bad6561398a42660b08d646b6ac95829802d71cb
