Change: CHG-005
Version: v0.1
Spec-Hash: d1856c49d1ed0a834e3d75464ec522b2302e96b92a5c8c73bf07f51efc2a4ed9

# CHG-005 Design

## REQ-001 实现与验证
- `n05.rs` 新增 helper：
  - `_outline_split(txt) -> (大纲正文, 计划三节)`：按 `(?m)^【...】` 切段；`章节计划/已写章节/原书目录` 进计划份，其余（含前言、全书计划）留大纲份。
  - `_outline_join(outline, plan) -> String`：拼回合并虚拟文本。
  - `novel_outline_read_at(d)/novel_outline_read(name)`：读 大纲.md + 章节计划.md（剥掉 `# 章节计划` 头）合并；若无 章节计划.md 但 大纲.md 含计划段 → 留底到 回收站/修改前/记忆卡/大纲.拆分前.<ts>.md 后拆分写盘。
  - `novel_outline_write_at(d, txt)/novel_outline_write(name, txt)`：拆分写 `大纲.md` 与 `章节计划.md`（`# 章节计划\n\n` + 计划三节）。
- 把 n02/n03/n04/n05/n06/n07/n08/n09/n18 与 lib.rs 中按合并文本读写 `大纲.md` 的地方换成 read/write helper（n02:251、n03:782/825/839/859、n04:295/766/771/785/826、n05:353/1272/1276/1293/1334/1775-1838、n08:787-820、n09:170、n07:202/304/521/605/714、lib.rs:1693 先触发迁移再读）。
- 验证：`cargo test --offline --workspace` + 在测试或临时副本上验证 split/join 往返。

## REQ-002 实现与验证
- `novel_create`（n06:574-585）写「大纲」卡时改调 `novel_outline_write`；`novel_outline_set`（导入记忆续写计划）本身经 helper 落盘；`_novel_write_ledger` 经 helper；导入初始说明写 大纲.md 只含前言。
- 验证：新建/导入代码路径都经 split store。

## REQ-003 实现与验证
- `novel_outline_read_at` 自动迁移并留底；`novel_detail` 读取前先 `novel_outline_read` 触发迁移，再读 `大纲.md` 给「大纲全文」，因此旧书打开即分离、文本域只剩大纲正文。
- 验证：旧书（如《某测试书》）第一次打开后检查两个文件与留底文件。

## REQ-004 实现与验证
- `SNAP_CARDS`（n06/n18）、n07/n18 卡文件列表加入 `章节计划.md`；`_residue_ever`/残留对账/删章回滚对「大纲」卡改用合并 read/write；`_novel_bak` 增加章节计划.md；快照恢复按文件拷贝自动覆盖。
- 验证：`cargo test --offline --workspace`。
