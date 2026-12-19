Change: QCK-232
Version: v0.1
Spec-Hash: 97498911b091776740af60e79bc34ee01d90b0c51dba8a55f8e3476098a7daee

# QCK-232 · Design

## REQ-001 实现与验证
- `n15.rs`：`novel_fact_audit` 返回三元组 (有无非重复事实矛盾, 非重复矛盾 why 拼接, 重复 why 拼接)；prompt 要求模型同时输出「矛盾」「重复」两个数组并说明分类口径（同一件事/同一条信息/同一句对白写两遍、状态卡已写定的事重复发生 → 重复；其余事实矛盾 → 矛盾）；抽出纯函数 `fact_audit_split(d: &Value)` 做拆分与兼容（旧输出「矛盾」里 type=="duplicate" 的项按模型分类移入重复列表，代码不做重复语义判断）；早退/失败返回全空。
- `n16/novel_revise_problems.rs`：新增纯字符串函数 `novel_repeat_fix_hint(repeat_why)`：空白返回空串，否则给出"整章重写自动消除重复（不需要作者选择口径）"要求：删掉多余句段、合并重复叙述、换不重复表达、调整或重写相关句子，保留必要信息与已写场面、不引入新矛盾、改好的不得再重复报。
- `n14.rs`：调用点接三元组并新增 `_repeat_why`；非交互静默重写分支条件扩展为 `_fact_bad || !_repeat_why.is_empty()`，new_hint 拼接非重复冲突块（仅 _fact_bad）+ `novel_repeat_fix_hint`；交互分支外层条件 `!problems.is_empty() || !_repeat_why.is_empty()`：有非重复问题走原问答并把重复自动修复要求追加进 new_hint；只剩重复问题不弹窗，直接带 `novel_repeat_fix_hint` 递归整章重写（author_blk 原样传）。`novel_revise_problems` 签名不变，重复不进 problems。
- 单测（合成脱敏数据）：`fact_audit_split` 六例（只有重复/只有矛盾/混合/旧 type=duplicate 兼容/空对象/空白 why 兜底）；`novel_repeat_fix_hint` 两例（空白返回空、非空含最优解措辞且声明不需要作者选择口径）。
- 验证：`cargo fmt --all`、`cargo test --offline --workspace` 198 通过 0 失败、`cargo build --offline --workspace` 通过；空闲（novel_job_status busy:false）重启控制器与界面，不动 8083/8089 模型进程。

## 影响与回滚
- 仅仓库 controller（main）三个文件：n15.rs、n14.rs、n16/novel_revise_problems.rs；不改 UI、不改落盘格式、不改记忆卡。
- 回滚条件：误把非重复矛盾静默改掉问答、或重复漏报导致问答缺项；回滚方法 revert 本提交。

## 验证层次
- 本地静态：离线单测 + 构建；重复语义分类依赖复核模型输出，不在测试中调用真实模型。
