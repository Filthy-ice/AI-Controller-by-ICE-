Change: QCK-273
Version: v0.1
Spec-Hash: 1fdab5ccb64f9c7908bb2f081ecb86bc8dbe430205e598eed62bd054623b88bc

# QCK-273 · Design

## 实现方案
- 仓库：controller（`/home/zhanghaobing/骚冰控制器-rs`，branch main，基线 commit 211fd87＋未提交工作树）。
- 性质：纯前端删除逻辑（`crates/saobing-app/app/app.js` `onCastRowAct` pdel 分支，约 :4652-4674）；不改后端 RPC、无磁盘 schema 变化、无 Rust 代码变化、无外部写。
- 数据面：内存态 `castPeople`/`castEdges`/`castSelP`/`castSelE`/`castRelPerson`/`castDirty`/`castFile`；持久化复用既有 `saveCast()` 与 `cast_snap` RPC。

## REQ-001 实现与验证
- 位置：app.js:4653-4658 收集 `gone` 行的人名与 `splitList(p.aliases)` 别称入 `names`；:4660 计算 `hit`（e.a/e.b trim 命中数）；:4669 `castEdges = castEdges.filter((e) => !names.has(...a) && !names.has(...b))`。
- 边界：仅 trim 全等匹配，不做模糊；空名边不误删。
- 验证：V-001 `node --check`；V-002 grep 断言过滤行存在。

## REQ-002 实现与验证
- 位置：app.js:4661 `await confirmBox('删除人物', \`将删除 N 个人物，并连带删除其中人物作为甲或乙的 M 条关系。\n删除前自动留一个保存点，可在「保存点」里恢复。继续？\`)`，取消 return。
- 验证：V-001 语法；V-002 grep `将删除 ${gone.length} 个人物`。

## REQ-003 实现与验证
- 位置：app.js:4662 `if (castDirty && !(await saveCast())) return;` 先落盘（s2 步补入，保证保存点内容是删除前已保存状态）；:4663-4667 `castFile` 存在时 `call('cast_snap', { op: 'save', file: castFile, title: '删人物前自动保存点' })`，`!sr.ok` 仅 toast。
- 边界：cast_snap 契约不变；保存点失败不阻断删除（删除后仍需手点「保存」落盘，toast 已提示）。
- 验证：V-001 语法；V-003 grep 顺序断言（saveCast 行号先于 cast_snap 行号）。

## REQ-004 实现与验证
- 位置：app.js:4670 `castRelPerson` 回退 `(castPeople[0] && (castPeople[0].name || '').trim()) || ''`；:4671-4672 清空 `castSelP`/`castSelE`；:4673-4674 `castDirty=true; renderCastEditors(); toast(...)`。
- 验证：V-001 语法；V-002 grep `castSelE = new Set();` 于 pdel 块内。

## 影响与回滚
- 涉及仓库：controller 仅 app.js 1 文件（+18 行）。无兼容性破坏：后端与文件 schema 未动。
- 回滚：`git checkout -- crates/saobing-app/app/app.js` 回基线。

## 验证层次
- 本地静态：`node --check crates/saobing-app/app/app.js`（V-001）、grep 守卫（V-002/V-003）；工作区回归与 QCK-272 同树共测（350 passed）。
- 运行态：真机 GUI 删除→保存点恢复往返——本单未做，停在 VERIFIED，不 accept。
- 记录：check 输出落 `quick/QCK-273/evidence/`；diff /tmp/qck273-s1-diff.patch、/tmp/qck273-s2-diff.patch。规格无真实书名/人物/剧情。
