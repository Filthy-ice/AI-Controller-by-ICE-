Change: QCK-198
Version: v0.1
Spec-Hash: 66ddc0997445d42267630a116632e759042168934e6b41215387d359d8efe6c2

Change: QCK-198
Version: v0.1

# QCK-198 Design

## 实现与验证
- 新增 `novel/n08/novel_import_cache.rs`：基于 SHA-256 的缓存读写；split/style/material 三类缓存，提示词哈希作为提料缓存键，源文哈希+参数作为切章缓存键，样本+类型+书名作为文笔文风键；原子写临时文件后 rename。
- `with_cast_in_import.rs`：导入先查切章缓存，命中复用并提示“复用已切好的章节缓存”，未命中切分后保存。
- `novel_extract_material.rs`：提料 prompt 计算缓存键，命中直接返回已缓存原始素材，成功且可解析的新结果写缓存。
- `n10.rs`：文笔文风提案先查缓存，命中直接返回缓存数据（仍可进入确认编辑），生成成功后写缓存。
- 验证：`cargo test --offline --workspace` 184 通过、clippy 无阻断错误；构建并重启服务与界面。
