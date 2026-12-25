Change: QCK-303
Version: v0.1
Spec-Hash: 339650cdbf536b7004aa14e59673c3829dca21c30d2734a34aa64747235123ab

# Evidence（由 evidence.json 生成，勿直接修改）

- 2026-12-25T18:02:03+00:00 V-001 **passed** VERIFIED_CODE/static
  node --check dialog.js/app.js 通过；cargo test --offline --workspace 全绿（主二进制 549 passed 0 failed 1 ignored，另 12 passed 0 failed 等，见日志）；实测现树：dialog.js:529-530 记录 old.scrollLeft/scrollTop，:543 mount() 后 :544-545 回写 ns.scrollLeft/scrollTop；聚焦/选中态由 mount 内 renderState 闭包变量恢复（源码核验）；人工核验点：大图滚动后点「显示第二关系/只看第一关系」视角不再跳左上角（等重启窗口）；附件：evidence/0001-V-001.txt；Spec：339650cdbf536b7004aa14e59673c3829dca21c30d2734a34aa64747235123ab
