Change: QCK-071
Version: v0.1
Spec-Hash: 3b68eb906abb79506099bca75197f8f68178c90ab7d4bc991b1f5cbd9bfbea59

# QCK-071 Design

## 实现与验证
- `crates/saobing-app/app/style.css`：末尾增加 `#remote-models-table` 表头/单元格居中、`.row-sel` 文字居中、`.key-cell` 居中、`.key-mask` 居中。
- 验证：`node --check app.js`；重建重启界面；模型 PID 1036589 未重启。
