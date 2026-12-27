Change: QCK-314
Version: v0.1
Spec-Hash: f14f98304d8621d22de735910f30f4ec098262f31b1b897be8ee839118f3706a

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 index.html 工坊 data-cast 工具栏删 bwho/bwhoall/fitbackfill/review 四按钮；BTN_META 删 cast 侧四条；onCastAct 删对应四分支 | controller | REQ-001
  Code/Test: crates/saobing-app/app/app.js
- [x] T-002 index.html 文笔库页工具栏增 data-st=bwho/bwhoall 两按钮；BTN_META 增 st:bwho/st:bwhoall（复用图标文案）；onStyleAct 接两分支调同款 style_job backfill_who RPC，确认框文案逐字不变 | controller | REQ-002
  Code/Test: crates/saobing-app/app/app.js
- [x] T-003 node 脱敏守卫 qck314-cast-toolbar.test.mjs（工坊工具栏无文笔库钮／文笔库页钮齐／BTN_META 删增与 cast:scan→cast＋ICONS.cast 非空／applyIconButtons 覆盖 data-cast／onCastAct 无残留分支／onStyleAct 接 backfill_who） | controller | REQ-003
  Code/Test: crates/saobing-app/app/tests/qck314-cast-toolbar.test.mjs
- [x] T-004 回归：cargo build --offline＋cargo test --workspace＋cargo fmt --check＋node --test 全绿落 /tmp/qck314-*.log；diff 范围核验后端零改动 | controller | REQ-001, REQ-002, REQ-003
  Code/Test: crates/saobing-app/app/index.html
