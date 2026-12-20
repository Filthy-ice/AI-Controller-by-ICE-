Change: QCK-248
Version: v0.1
Spec-Hash: c626d41649799a478156fe4699089ba1abcd39c0c1eb235a6d46449ec66cab7f

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 新增 cast/workshop.rs（store_root/resolve_anchor/ensure/try_ensure/file＋一次性复制迁移表与保存点与历史）与 cast 的 delete_file_in/snap_restore_in/snap_delete_in（原函数保留为暂存根＝自身 root 的包装） | controller | REQ-001, REQ-002, REQ-003, REQ-005
  Code/Test: crates/saobing-core/src/cast/workshop.rs, crates/saobing-core/src/cast/store.rs, crates/saobing-core/src/cast/snapshots.rs, crates/saobing-core/src/cast.rs
- [x] T-002 novel/rt.rs 人物表 shim 全量改接工坊根：path/anchor 型 shim 改接 name，scan/merge 按路径反查工坊归属，删表/保存点还原删除的暂存根传 novel_root() | controller | REQ-001, REQ-002, REQ-005
  Code/Test: crates/saobing-core/src/novel/rt.rs
- [x] T-003 写前快照三件（n06）＋删章回退（n07）＋时间线年龄推进（n18/memory_ckpt.rs:601）改接工坊存储根，三件仍指同一份工坊表 | controller | REQ-001, REQ-002
  Code/Test: crates/saobing-core/src/novel/n06/novel_snapshot_before_write.rs, crates/saobing-core/src/novel/n06/novel_refresh_prewrite.rs, crates/saobing-core/src/novel/n06/novel_restore_prewrite.rs, crates/saobing-core/src/novel/n07.rs, crates/saobing-core/src/novel/n18/memory_ckpt.rs
- [x] T-004 导入链 n08/with_cast_in_import.rs 全部 &style_root() 传参改工坊 store_root；ensure_import_cast_for_blueprint 加 no_cache 参并跳过旧表复核（调用点同传，进度说明「忽略缓存：跳过旧表复核，随后整本重建」） | controller | REQ-002, REQ-006
  Code/Test: crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-005 删书口径改「表随书走」：删除 cast_on_delete_action 与其 7 条判据单测，novel_cast_on_delete 改过渡实现（只回说明，不动任何表文件，签名保留让 novel_ui.rs:324 编译通过） | controller | REQ-004
  Code/Test: crates/saobing-core/src/novel/n01.rs
- [x] T-006 整本书保存点纳入 .人物/：n18/snap_root.rs 的 novel_snap_save 拷 `.人物` 整树并进清单与消息，novel_snap_restore 还原时现表先进书目录回收站留底 | controller | REQ-007
  Code/Test: crates/saobing-core/src/novel/n18/snap_root.rs
- [x] T-007 工坊隔离单测 ≥8 条（迁移复制＋文笔库字节不变、二次 ensure 幂等、隔离 A、隔离 B、表/保存点/历史路径前缀、软删与 hard 两条、delete_file_in 暂存根、老书兜底只扫工坊目录、书目列表不吞 .人物） | controller | REQ-001, REQ-002, REQ-003, REQ-004, REQ-005, REQ-007, REQ-008
  Code/Test: crates/saobing-core/src/cast/workshop.rs
- [x] T-008 前端改接工坊根（下一单）：novel_ui.rs 的 cast_file/delete_residue/cast_* 改接书目录、彻底摘掉 novel_cast_on_delete 调用与过渡实现、cast_ui.rs 按表文件路径判定暂存根、app.js 去掉 #dlg_drop_cast 与 delArgs.drop_cast、dialog.js 的 delete_confirm collect 去掉 drop_cast、删书清账文案改「人物表随书一起进回收站；文笔库自己那份不受影响」 | controller | REQ-010
  Code/Test: crates/saobing-app/src/novel_ui.rs, crates/saobing-app/src/cast_ui.rs, crates/saobing-app/app/app.js, crates/saobing-app/app/dialog.js, crates/saobing-core/src/cast/workshop.rs, crates/saobing-core/src/cast/store.rs, crates/saobing-core/src/novel/rt.rs, crates/saobing-core/src/novel/n08/with_cast_in_import.rs
- [x] T-009 交付与门禁（下一单收口）：确认文笔库与前端文件零 diff、跑齐离线回归与静态自检并记证据、提交推送与空闲重启只读冒烟 | controller | REQ-009, REQ-011
  Code/Test: crates/saobing-core/src/cast/workshop.rs, crates/saobing-app/src/cast_ui.rs, project/STATE.md
