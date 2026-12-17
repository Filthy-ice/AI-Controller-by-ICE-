Change: QCK-028
Version: v0.1
Spec-Hash: 309429a6e6fec514663b4187068f0e54827f212f515ef02e50679a0681b5d522

# QCK-028 Design

## REQ-001 实现与验证
- `cast.rs` 新增 `fn _cue_quote_norm(s:&str)->String`（“”「」『』→"、‘’→'）；`fn _cast_cue_ok(text,cue)->bool`：先 `style::verbatim_find`，失败再对两者做引号归一后比对；`cast_scan` 依据句判定与 `apply_cast_patch` 原文判定改用它。
- 单测：弯引号原文 vs 直引号引句判通过；改字仍不通过。

## REQ-002 实现与验证
- `cast.rs` 新增 `pub fn novel_cast_reconcile_card(novel_root, style_root, name, port, model) -> (bool,String)`：load→card_sync→card_reconcile→fix_aa_dir→fill_sex_from_card→save；返回合并说明。
- `n08.rs _with_cast_in_import`：scan 成功后（port!=0）调用它并把说明拼进 cmsg。
- 验证：重跑复杂关系导入测试，检查边数量与缺失关系补全。

## REQ-003 实现与验证
- `cargo test --offline --workspace`；单测覆盖引号归一通过与改字仍拒绝。
