Change: QCK-129
Version: v0.1
Spec-Hash: 4e6ad916c1bcf753ce5cf74e2b1b610dd369adfc1d6d00c77ebef5f93c3471aa

# QCK-129 Design

## 实现与验证
- `crates/saobing-core/src/novel/n11.rs`：分镜提示注入上一章结尾场景，要求第一场同场景直接接、换场景用简短时间跳转/过场句作接口；分镜解析后自动修正不符的第一场“直接接”为简短过渡要求。
- `crates/saobing-core/src/novel/n14.rs`：新增 `prev_chapter_end_scene`；写章主提示词、按场首场规则及单场提示注入上一章结尾场景、本场时间/地点/转场与跨章衔接规则。
- `crates/saobing-core/src/novel/n12.rs`：新增 `novel_cross_chapter_breaks` 检查第一场是否缺跨章转场接口，并入断裂报告。
- 验证：`cargo test --offline --workspace` 153 passed；OCR rule、构建通过；服务与界面已重启。
