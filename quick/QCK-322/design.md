Change: QCK-322
Version: v0.1
Spec-Hash: 937b4807df5e63a240938f5e3fb205de688c4a5794262c531229df950a762c55

# QCK-322 · Design

## 实现方案
单仓 controller（本仓库），branch main，基线 b707172，纯前端单文件内存回填：app.js saveCast 成功路径（:7786-7805）中 :7800 `if (vr.ok) applyItemsBlock(vr, false);` 改为块状，新增 `if (args.fac)` 归属回填分支（castFacDerived/castFacEvents/castFacWarnings 三全局量＝vr.affil_derived/vr.affil_events/vr.faction_warnings，遍历 castPeople 按 trim 名从 vr.affil_events 重置 p.affil，renderCastEditors() 收尾）。后端 Rust、dialog.js、with_cast_in_import.rs、Cargo.toml、数据文件零触碰；不新增 RPC；castFactions/castFedges/castSelF/castSelFE/castObj/itemsBagFilter 保留逻辑原样。新守卫 tests/qck-affil-residual.test.mjs（源级断言）。

## REQ-001 实现与验证
app.js:7800 单点改动，逐字按 spec.md 块状形态落盘。验证：V-001 守卫①②③④⑤钉回填语句与次序；V-002 cargo 全量不触碰后端故无 Rust 变动预期；V-003 build 重嵌证明进运行体。

## REQ-002 实现与验证
新增 tests/qck-affil-residual.test.mjs：读源文件字符串断言（参考既有 tests/*.test.mjs 写法），夹具字面量全脱敏（人物甲/乙、势力甲/乙、测试书甲）。六组断言见 spec REQ-002。验证：V-001。

## REQ-003 实现与验证
全量 node --test 回归＋cargo test/fmt/build。预期无老守卫冲突（本改动为纯新增语句，不改既有行语义）；如有冲突按 QCK-317 先例如实报例外并改断言。验证：V-001/V-002/V-003。

## V-004 装载目视
required:true，本单不装载（硬闸），留联合装载单；未录前 ledger 留 IMPLEMENTING。
