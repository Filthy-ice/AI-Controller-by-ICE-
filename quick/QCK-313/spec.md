# QCK-313 物品归属类型与名字交叉审查：手动保存路补闸

## 背景
用户 2026-12-27 报缺陷：「物品显示归属类型是势力，结果后面是个人物名。流程中是不是没有这方面的审查？」
核清：提取/导入/章更三路均过 cast/items.rs item_owner_validate（faction→faction_canon 查名，查无→拒收置空＋警告；type 歪→两表查、人物优先）——有审查。但手动保存路 cast_save（saobing-app/src/lib.rs）两分支（带 fac 载荷→items_payload_save_only；不带 fac→cast_save_item_payload）只调 item_validate 的 owner 形状段（type∈person|faction、name 非空），不对照人物表/势力表，「势力＋人物名」可落盘显示。前端 app.js 归属列 placeholder 自称「按类型对照表校验」但无实际预检。删人/删势力级联已清悬空归属，不管类型与名字错配。

## 需求
### REQ-001: 后端交叉校验纯函数＋两条保存路接闸
cast/items.rs 新纯函数 `item_owner_crosscheck(its: &mut Value, cast: &Value, facs: &Value) -> Vec<String>`：遍历 items 行，owner 非 null 时调 item_owner_validate(owner.type, owner.name, cast, facs)——返回 None→owner 置 null＋警告「物品「X」的归属人「Y」不在{人物表|势力表}，已置空（行保留）」；返回 Some→用归一后的 {type,name} 替换（别称归标准名，与提取路同口径）。两条手动保存路都在 item_validate 之后接上 crosscheck：cast_save_item_payload 用入参 cast＋faction_load(fp).0；items_payload_save_only 从盘上 load_file(cast_fn)＋faction_load(cast_fn).0 取（三文件分支里人物/势力已先落盘，读到的是新表）。警告沿用「物品账机械修正：」前缀与 take(6) 口径并入 notes。
### REQ-002: 前端保存前预检阻断
app.js saveCast 在 buildItemsOut 之后/发 cast_save 请求之前：对 ownerType+ownerName 非空的行，person→名字须在 castPeople 标准名/别称内，faction→须在 castFactions 标准名/别称内（内存表现有字段，机械成员判定）；对不上→toast 指明哪行哪个名字对不上哪张表，阻断本次保存（返回 false，脏旗保留）。后端仍是权威闸。
### REQ-003: cast_view 装载只读对账
items_view_block 返回物品部分时附 owner 一致性警告列表（键 items_owner_recheck，同 crosscheck 判据但只读不改数据；cast/facs 取自盘上 load_file＋faction_load，缺表按空表）。cast_ui.rs cast_view 透出该键；前端物品页说明区显示「归属对账：N 处类型与名字对不上（保存时会自动置空）」，让存量错行可见。
### REQ-004: 改动范围与回归边界
不改提取/导入/章更路（已有审查）、不改级联删除、不改 owner 之外的物品字段语义。守卫测试（全脱敏夹具 人物甲/乙、势力甲、物品甲）：crosscheck 四情形（faction＋人物名→置空＋警告；person＋势力名→置空；合法 faction/person 通过；别称归标准名）；两条保存路各一支端到端（错配 owner 保存后盘上 owner=null＋notes 有警告）；node 源码守卫断言前端预检存在且阻断逻辑在。cargo build/test/fmt 全绿、node --test 全绿。

## 验收
V-001 cargo build --offline 通过＋cargo test --offline 全绿（含新守卫）＋cargo fmt --all 后 --check 零漂移，输出落 /tmp/qck313-build.log、/tmp/qck313-test.log。
V-002 git diff 范围仅 items.rs/items_guard.rs/lib.rs/cast.rs(如需)/cast_ui.rs/app.js＋守卫测试文件＋账本；不改提取/导入/章更路与级联删除（diff 与 grep 直证）。
V-003 新 Rust 守卫各支通过（crosscheck 四情形＋两保存路端到端）＋node --test 全绿（含新前端预检守卫），输出落 /tmp/qck313-node.log。
V-004 整机装载验证（重链＋重启＋对账显示目视）——**冻结**：用户导入任务在跑，禁 restart/stop/kill 任何进程；待空闲门另录，本票收口时留 IMPLEMENTING。

## 风险
risk_assessment: 全部 false（单仓、机械校验补闸、行保留可逆、无外部副作用；V-004 装载冻结不做）。
