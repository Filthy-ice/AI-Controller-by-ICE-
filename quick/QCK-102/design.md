Change: QCK-102
Version: v0.1
Spec-Hash: 18f59d3b14a9f627fa0dfb1ca23e7bc779c7eab85d3806f536e947350c7d1261

# QCK-102 Design

## 实现与验证
- `crates/saobing-core/src/novel/n01.rs`：`novel_cast_on_delete` 的删除条件纳入 `drop.is_none() && hard`，彻底删除默认彻底移除人物表并回收历史档，避免删书后还原成旧表造成重新导入“回档”。
- `crates/saobing-core/src/cast.rs`：`fill_profile_from_card` 使用 `norm_sex`；`novel_cast_reconcile_card` 增加档案补全并保存；新增 `novel_cast_fill_profiles`（状态卡 + 续写蓝图 → 模型补空年龄/性别，约数/不详过滤、姓名/别称匹配、只补空落盘）与单测。
- `crates/saobing-core/src/novel/n08.rs`：`_with_cast_in_import` 两条路径都执行档案补全；沿用已有表分支取消“只补称呼就结束”，补上状态卡对账、补关系、模型档案补全、2 轮完善、称呼核对与空称呼补全。
- 验证：`cargo test --offline --workspace` 141 passed；OCR 3 个改动文件已审；重新构建并重启服务/界面，模型 PID 1036589 保持存活。
