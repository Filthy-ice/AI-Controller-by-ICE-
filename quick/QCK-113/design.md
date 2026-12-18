Change: QCK-113
Version: v0.1
Spec-Hash: c4b70243370d388edc6f62f6a89ea5d7d7fe260654366a25310ec8e90eac230c

# QCK-113 Design

## 实现与验证
- `crates/saobing-core/src/novel/n14.rs`：`check_chapter_draft` 返回 `{src,text,why,opts}` 问题对象；新增 `draft_issue_objects` 调模型给每条问题列 2–3 个候选修改口径并加兜底选项；`draft_issue_prompt` 按作者单选/自写口径拼修改要求；第二遍复查无问题时前端只显示草稿。
- `crates/saobing-app/app/app.js`、`dialog.js`、`style.css`：弹窗左右分栏，左侧可编辑草稿，右侧问题单选+自写；`draft_revise` 回传 `{action,draft,answers}`；无问题隐藏右栏和轻微修改按钮，保留草稿编辑和确认写正文。
- 验证：`cargo test --offline --workspace` 147 passed；构建、JS 语法检查、OCR rule 通过；服务与界面重启完成。
