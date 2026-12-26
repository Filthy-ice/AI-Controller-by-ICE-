Change: CHG-027
Version: v0.1
Spec-Hash: a5e3b8652d925d66c69c7ed6a7f2ea55a2c6b035b0f4a309528953e39745fad1

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 后端 novel_pipeline 独立只读 RPC＋novel_detail 去 pipeline 字段（n24 零改动） | controller | REQ-003
  Code/Test: crates/saobing-app/src/lib.rs
- [x] T-002 前端顶层「作品｜流程」切换＋#nv-flow-view（上图下 Skill 面板）＋删书内 flow 子页签/工具栏 skills 按钮 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-app/app/style.css
- [x] T-003 布局全局单键＋节点弹框双入口书依赖（dialog.js disabled 三件套）＋Skill 面板内嵌化 | controller | REQ-004, REQ-005
  Code/Test: crates/saobing-app/app/dialog.js
- [x] T-004 守卫改挂新结构＋样式外置语义块＋三套回归 | controller | REQ-006
  Code/Test: crates/saobing-app/app/tests/chg022-prompt-selfservice.test.mjs
