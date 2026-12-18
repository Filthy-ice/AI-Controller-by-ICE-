Change: QCK-150
Version: v0.1
Spec-Hash: 6f1b99769c5f8af812d74c954b803d2640dab0bbf75dbaf6f3a6a664c412bb44

# QCK-150 Design

## 实现与验证
- `n06.rs::generate_plan_from_blueprint`：模型调用改两轮校验——拒绝 think/empty、`finish=length`、缺【全书计划】/【章节计划】、`novel_plan_clean` 无可解析逐章行；不合格带具体原因重试一次，仍失败返回明确错误；成功路径保留作者指定总章数覆盖。
- 验证：`cargo test --offline --workspace` 158 通过；OCR rule 通过；本轮不重启服务与界面。
