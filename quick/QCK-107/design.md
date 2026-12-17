Change: QCK-107
Version: v0.1
Spec-Hash: 06c4021777300fd8a86736388274b4860ef73a186f45e6baa97a1bc7ed3a26f8

# QCK-107 Design

## 实现与验证
- `crates/saobing-core/src/cast.rs`：`cast_prompt_block` 选人 docs 去掉整张人物状态卡，主看本章要求/计划/上一章结尾（末尾 3000 字）/要改章节；状态卡只在无命中时兜底；选中人物身份只用自身 kinds/kind；边继续只取两头都在选中集合的边；新增单测覆盖“未选中人物及边不注入”。
- 验证：`cargo test --offline --workspace` 144 passed；OCR 已审；重新构建并重启服务（PID 3894357），前端未改未重启，模型 PID 1036589 保留。
