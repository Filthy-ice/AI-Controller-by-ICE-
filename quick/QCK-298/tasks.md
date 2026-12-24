Change: QCK-298
Version: v0.1
Spec-Hash: fe0e68245d5e5d22a2be54e53541cd052a60b2142c5759bb3da31d708809d9e7

# Tasks（由 tasks.json 生成，勿直接修改）
- [x] T-001 core：novel_storyboard_decompose_book 加 skip_existing 参数（已有分镜一律跳过不看指纹，todo 空收口文案按口径区分） | controller | REQ-001
  Code/Test: crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs
- [x] T-002 core+app：三处导入内调用改 skip_existing=true（补拆未拆章文案），手动 storyboard_book 入口传 skip_existing=false 语义不变 | controller | REQ-002
  Code/Test: crates/saobing-app/src/novel_ui.rs
- [x] T-003 测试：补漏不重拆已拆章＋手动态对照重拆，既有指纹测试 :1684 保持绿，全量回归/fmt/build/validate | controller | REQ-003
  Code/Test: crates/saobing-core/src/novel/n11/novel_storyboard_dir.rs
