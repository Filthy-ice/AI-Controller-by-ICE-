Change: QCK-199
Version: v0.1
Spec-Hash: 658090fbcf8cc99c31fc6f8937ea2e9871f8892feb3bb7602314671956983bfb

Change: QCK-199
Version: v0.1

# QCK-199 Design

## 实现与验证
- `plan_volume.rs`：新增 `parse_blueprint_stage_volumes`，解析蓝图关键阶段里的第A-B章范围并生成分卷；`ensure_volumes_in_block` 在显式分卷为空时先尝试阶段范围直拆，覆盖续写区间才采用，否则回退模型整理分卷；`blueprint_branch_text` 已支持 `-`/`～` 等范围写法并只保留与当前卷重叠的阶段。
- 新增脱敏单测覆盖 `关键阶段：1. 第16-25章/…` 格式拆卷与分支切片。
- 验证：`cargo test --offline --workspace` 185 通过、clippy 无阻断错误；构建重启服务与界面。
