Change: QCK-110
Version: v0.1
Spec-Hash: f452d3efe545574643919bdc560d51b7d9d5645ef7f44069bb5a582a19dee521

# QCK-110 Design

## 实现与验证
- `crates/saobing-app/app/index.html`：调整小说详情页 `.subtabs[data-subs="nv"]` 内按钮默认顺序为 大纲全文、记忆卡、人物表、章节计划、写作台、已写章节，保留写作台 `on` 激活类。
- 验证：OCR 已审；`cargo build --offline --workspace`、`cargo test --offline --workspace` 145 passed；重启界面加载新资源（新 PID 3983882），服务 active，模型 PID 1036589 保留。
