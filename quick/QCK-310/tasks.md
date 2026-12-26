Change: QCK-310
Version: v0.1
Spec-Hash: 6d7e93c1408553a19a80eda4c2e3ac0f45f57e76b87aa954274197ef21d09b71

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 style.css:1369 删 display 与 flex-direction 两声明，改为 #pw-split .tl-table-pane { gap: 4px; overflow: auto; }，恢复收起规则生效 | controller | REQ-001
  Code/Test: crates/saobing-app/app/style.css
- [x] T-002 chg024-power-system.test.mjs 追加 G-QCK310-收起特异性守卫（块内无 display/flex-direction＋收起规则存在＋基规则提供 flex/column） | controller | REQ-002
  Code/Test: crates/saobing-app/app/tests/chg024-power-system.test.mjs
- [x] T-003 范围核验（diff 仅两业务文件＋账本）＋node --test 回归全绿（149 基线＋1 新增）＋装载单（rebuild＋仅 GUI 重启五项验证） | controller | REQ-003
  Code/Test: crates/saobing-app/app/tests/chg024-power-system.test.mjs
