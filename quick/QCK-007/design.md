Change: QCK-007
Version: v0.1
Spec-Hash: 470ca137f89f3def7af70db133889173d7750d52b449e6f214f25aa049274f83

# QCK-007 Design

## REQ-001 实现与验证
- `app/app.js`：新增全局 `let nvRootDir = '';`；`loadNovel()` 里 `nvRootDir = v.root || ''`；`act === 'root'` 的 formBox 初值改为 `nvRootDir`。
- 验证：`node --check` + 实机打开弹框看是否回显当前目录。
