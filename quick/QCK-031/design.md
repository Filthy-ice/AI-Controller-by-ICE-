Change: QCK-031
Version: v0.1
Spec-Hash: 0a8b450f6a1cdab34c968d55293f883832f161288687311f0fc88c19436e09f9

# QCK-031 · Design

## REQ 实现与验证
## REQ-001 实现与验证
- `n08.rs::novel_import` 切章/读文件进度改为 0.002–0.01；`novel_extract_material` 提料 0.01+0.06*dn/len、补问 0.06；`_novel_model_reread` 长期记忆 0.08、场景 0.42→0.54；`_with_cast_in_import` 建表/对账/补关系/2 轮完善/称呼/自动补全/入库分段；`n06.rs` 删除硬编码 0.95。

## REQ-002 实现与验证
- `lib.rs` write 分支人物表回调映射 `0.94+0.055*pc`，revise_chapter 映射 `0.95+0.045*pc`；`n18.rs::_novel_update_memory`、`n17.rs` 清理/改章收尾移除显式 `progress(...,1.0)`，`job_finish` 统一收尾。

## REQ-003 实现与验证
- `lib.rs::job_progress` 改为 `j.pct = j.pct.max(pct.clamp(0.0,0.995))`；`job_begin` 重置 0；`job_finish` 置 1.0。

## REQ-004 实现与验证
- `cargo test --offline --workspace`；2026-12-17 真实测试专用书导入 5 章/写第 6 章回归进度日志检查。

## 影响与回滚
- 涉及仓库：`controller`；改动集中在 `crates/saobing-core`、`crates/saobing-app` 与 SDD 记录。回滚方式：Git 回退本次提交即可；不改变外部服务配置与用户数据格式的向后兼容读取。
