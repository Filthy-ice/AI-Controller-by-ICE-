Change: QCK-115
Version: v0.1
Spec-Hash: 498d306a689a4ab36ddb2ad0f2a37b0409d33d068fc821a9bfc3de5e2be0fe4c

# QCK-115 Design

## 实现与验证
- `crates/saobing-core/src/novel/n14.rs`：`draft_issue_objects` 改用纯文本逐行格式（每行「编号. 口径｜口径」），新增 `parse_issue_option_lines` 解析全半角竖线、引号、编号；首轮缺项带上格式原因与上次输出重试一次，仍缺才补兜底选项。
- 验证：`cargo test --offline --workspace` 148 passed；本地模型合成问题实测返回具体 2–3 个口径；构建、OCR rule 通过；服务与界面重启完成。
