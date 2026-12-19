Change: QCK-159
Version: v0.1
Spec-Hash: 07c58cf3c3ad37a1f9fec1150a83af256a021f833bde8065fcebfcbe5e5f9ebb

# QCK-159 Design

## 实现与验证
- `srv.rs` → `srv/{engines,process,feasibility,lifecycle}.rs`；`cast.rs` → `cast/{names,store,snapshots,history,model,book,merge,prompt_graph,scan_core,update,card_relations,relations,calls,refine,reconcile}.rs`；`style.rs` → `style/{base,normalize,entries,queue,vector,tags,search,harvest,incremental,pick}.rs`；`novel/n14.rs` 草稿工具 → `novel/n14/draft.rs`；`saobing-app/src/lib.rs` 抽出 `models_ui.rs`/`novel_ui.rs`。
- `novel/common.rs` 继续收敛 tail_n/split_after_chars/copy_tree/fs_move/move_path/ws_re/vi/vstrs 等重复工具。
- 验证：`cargo test --offline --workspace` 158 通过；构建重启后测试专用书回归全部 PASS。
