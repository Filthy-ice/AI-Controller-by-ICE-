Change: QCK-321
Version: v0.1
Spec-Hash: e055117f7743fd0249477a4afcb809080cca130a7b9998d0c69c3a2948949e1c

# QCK-321 · Design

## 实现方案
单仓 controller（本仓库），branch main，基线 12c0ca4，纯前端展示层删除：index.html（:370 按钮）、app.js（BTN_META :225、状态 :546/:2729、renderNvPlanRows :2987-2994/:2997/:3020-3024/:3039-3040、onNvPlanAct :3830-3833、归档白名单 :2933）、新守卫 tests/qck321-plan-written-hidden.test.mjs＋老守卫 tests/chg026-written-plan.test.mjs:92 口径演进。后端 Rust、dialog.js、Cargo.toml、数据文件零触碰；written_fill 链路、已写行编辑守卫 toast、「查看」全文弹窗、CHG020 两级来源、行渲染 status 通用逻辑逐字不动。精确匹配防误伤：'nvplan:written'（闭引号）≠'nvplan:written_fill'；op === 'written'（闭引号）≠'written_fill'。

## REQ-001 实现与验证
删 index.html:370 `<button class="btn-ghost small" data-nvplan="written">查看已写</button>` 整行；删 app.js:225 `'nvplan:written': [...]` 整行；删 app.js:546 `let nvPlanShowWritten = false;` 与 :2729 `nvPlanShowWritten = false;`。验证：全仓 grep `nvPlanShowWritten` 0 命中；`data-nvplan="written"`（闭引号）0 命中；`'nvplan:written':` 0 命中；`'nvplan:written_fill'` 与 written_fill 按钮仍在。

## REQ-002 实现与验证
renderNvPlanRows：删 :2986-2994 wbtn 块（querySelector/toggle/dataset.tip/aria-label 整段）；:2997 `const prows = all.filter((r) => (nvPlanShowWritten ? !!r.written : !r.written));` → `const prows = all.filter((r) => !r.written);`；:3019-3024 空态三元 → 单串 `'章节计划还是空的（点「细化章节计划…」「写计划全文…」或「插一行」）'`；:3039 `const view = ...` 删除，:3040 note 行改 leader 定稿措辞（含嵌套模板串，逐字落盘）：
`$('nv-plan-note').textContent = \`${nvPlanNoteBase}${win} · ${prows.length} 行未写${hidden > 0 ? \`（另 ${hidden} 章已写，事件/钩子见已写章节表）\` : ''}\`;`
hidden 计算 :3038、win :3037、nvPlanNoteBase 拼接不动。验证：node 守卫钉 filter 精确式、note 含「行未写」「见已写章节表」、空态无「搬进【已写计划】」文案。

## REQ-003 实现与验证
onNvPlanAct :3830-3833 `if (op === 'written') { nvPlanShowWritten = !nvPlanShowWritten; return renderNvPlanRows(); }` 整块删除（首行 `if (!curBook) return;` 与后续 `op === 'volume'` 分支不动）；:2933 `'data-nvplan': ['health', 'view', 'written'],` → `'data-nvplan': ['health', 'view'],`。验证：`op === 'written'`（闭引号精确式）0 命中；`op === 'written_fill'` 分支与 force=true 确认链逐字仍在；白名单精确串 `'data-nvplan': ['health', 'view']` 命中恰 1。

## REQ-004 实现与验证
新增 tests/qck321-plan-written-hidden.test.mjs（照 qck320 先例：readFileSync 源码级机械断言，夹具脱敏：人物甲/乙/丙、测试书甲，零真实书名人名）六组：①index.html 无 `data-nvplan="written"`（闭引号精确，不误伤 written_fill）；②app.js 无 `'nvplan:written':`、无 nvPlanShowWritten 标识符、无 `op === 'written'`（闭引号精确）；③filter 钉 `all.filter((r) => !r.written)`＋note 含「行未写」「见已写章节表」＋空态只留未写文案；④白名单钉 `'data-nvplan': ['health', 'view']`；⑤回归：written_fill 按钮/BTN_META/确认链 force=true、CHG020 两级来源标记块、已写行编辑守卫 toast（「已在【已写计划】」口径）、`op === 'view'`/plan_all 弹窗分支均在；⑥chg026 白名单断言已演进（不含 'written' 钉死、仍含 health/view 断言）。老守卫例外唯一一处：tests/chg026-written-plan.test.mjs:92 `'written'` 断言删除、health/view 断言保留（QCK-317 先例，提交信息与票面注明）。全量回归：node --test tests/*.test.mjs（基线 242＋新守卫，/tmp/qck321-node.log）、cargo test --workspace --offline（/tmp/qck321-test.log）、cargo fmt --check（/tmp/qck321-fmt.log）、cargo build --offline exit0 brotli 重嵌记 mtime（/tmp/qck321-build.log）。

## 影响与回滚
影响面＝章节计划表视图（不再出现已写章、无切换按钮）＋note 文案＋归档锁白名单少一项（原 'written' 项随按钮消失自然失效）；数据、RPC、后端、判定逻辑、【已写计划】数据段零触碰；已写段原始行核对入口＝「查看」全文弹窗（plan_all 合并）＋已写章节表；手动改正文后计划行滞后是既有行为，本票不引入不解决。回滚：git revert 本提交。

## 验证层次
本地 node 守卫＋cargo 测试/fmt/build 即 V-001..003；V-004 真机目视留另单空闲门装载（本票硬闸禁装载/重启，无装载授权），账本收口至 V-001..003。
