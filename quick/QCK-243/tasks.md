Change: QCK-243
Version: v0.1
Spec-Hash: a2973b0ca749fbc85fc8925d4b21f9bd617222dd9cfda02176e13b7b61501c3a

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 后端年龄修复：扫描年龄依据与身份依据分离、中文字面数字与收紧来源初判、写章更新走并表裁决、补档案增加按资料复核、新增 cast_age_recheck/cast_reextract 两个作业入口＋单元测试 | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-006
  Code/Test: crates/saobing-core/src/cast/age.rs, crates/saobing-core/src/cast/scan_core.rs, crates/saobing-core/src/cast/update.rs, crates/saobing-core/src/cast.rs, crates/saobing-app/src/novel_ui.rs
