Change: QCK-165
Version: v0.1
Spec-Hash: 9c7766e2da1a761756c89a1b67d18115ea5592577620f1fc23b22879c34458df

# QCK-165 Design

## 实现与验证
- `cast/card_relations.rs`：`clean_role_label` 改为按 `char_indices()` 找到 `(`/`（` 并用 `len_utf8()` 截取；新增全角/半角括号单测。
- `novel/rt.rs`：`act_log` 在 `cfg(test)` 下直接返回，单测不再写入用户活动日志；已从 `act-novel.log` 清理 795 行《书甲》《书乙》测试记录。
- `novel/n08/with_cast_in_import.rs`：`.导入中` 标记保留到人物表与时间线阶段结束；中途失败时 `novel_cleanup_partial` 可将未完成导入移到回收站/未完成。
- `saobing-app/src/novel_ui.rs` / `app/app.js`：任务失败时把当前阶段前缀写入 `last.msg`；界面非运行态回显 `last.msg` 完整内容。
- 验证：`cargo test --offline --workspace` 167 通过且活动日志行数不再变化；`cargo clippy` 无阻断错误；`node --check app.js` 通过；服务重启后 8083/8089 模型进程保持运行。
