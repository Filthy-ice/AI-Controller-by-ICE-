Change: QCK-313
Version: v0.1
Spec-Hash: 514e01f51eb052af1cade88342c4009e7a3a9d70cb2a09eeb7a913d0d816ce0c

# QCK-313 · Design

## 实现方案
单仓 controller（本仓库），branch main。缺口（主会话核定，成稿口径）：手动保存路 cast_save（crates/saobing-app/src/lib.rs）两分支——带 fac 载荷走 items_payload_save_only（crates/saobing-core/src/cast/items_guard.rs），不带 fac 走 cast_save_item_payload（crates/saobing-core/src/cast/items.rs）——两者只调 item_validate 的 owner 形状段（items.rs 内「owner 形状：null 或 {type∈person|faction,name 非空}」），不对照人物表/势力表；提取路 item_owner_validate 有交叉校验故不重现缺陷。修复＝新纯函数 item_owner_crosscheck（items.rs，复用 item_owner_validate：类型归一＋_cast_canon/faction_canon 别称归标准名，查无→None＋警告）接在两保存路 item_validate 之后；前端 saveCast 加同口径内存预检阻断；items_view_block 附只读对账键 items_owner_recheck 经 cast_ui.rs 透出、app.js 物品说明区显示。不改提取/导入/章更路与级联删除、不改 owner 之外字段语义。

## REQ-001 实现与验证
items.rs 新 `pub fn item_owner_crosscheck(its: &mut Value, cast: &Value, facs: &Value) -> Vec<String>`：遍历 its["items"] 行，owner 为对象时取 type/name 调 item_owner_validate：Some(v)→写回归一 {type,name}；None→owner 置 null；警告按行名组织（复用其「不在{人物表|势力表}」判据，措辞含「已置空（行保留）」）。cast_save_item_payload：item_validate 后 `let (facs,_) = faction_load(fp)` → crosscheck(&mut its, cast, &facs)，警告并入既有「物品账机械修正：」take(6) notes 流。items_payload_save_only：同样接闸，cast/facs 取盘上 load_file(cast_fn).unwrap_or(空表)＋faction_load(cast_fn).0。验证：cargo test 新守卫（crosscheck 四情形：faction＋人物名→置空＋警告；person＋势力名→置空；合法 person/faction 原样通过；别称归标准名）＋两保存路端到端各一支（临时目录写表→错配 owner 保存→重读盘上 owner=null 且返回 notes 含警告），全用脱敏夹具 人物甲/乙、势力甲、物品甲。

## REQ-002 实现与验证
app.js saveCast 内 buildItemsOut 之后、call('cast_save') 之前：新增预检（独立小函数便于守卫断言，如 itemOwnerPrecheck()）——遍历 castItems，ownerType 与 trim 后 ownerName 均非空的行，person→在 castPeople 的 name/aliases 集合内查（机械成员判定，含别称），faction→在 castFactions 的 name/aliases 集合内查；对不上→拼「第 N 行『物品名』的归属人『X』不在人物表/势力表」toast（指明行/名字/表）并 return false（不阻断走原请求）。后端仍是权威闸（前端内存表可能未含最新别称）。验证：node --test 源码守卫断言预检函数存在且在 saveCast 请求前调用、阻断 return 在。

## REQ-003 实现与验证
items.rs items_view_block：构造 all_warns 后，读盘上 cast（load_file(cast_fn) 缺表→空 people）与 facs（faction_load(cast_fn).0），对盘上 its 的 clone 跑 item_owner_crosscheck 只取警告（不改数据，不回写），以独立键 "items_owner_recheck": Vec<String> 返回（与 items_warnings 分开，避免与折叠提示混计）。cast_ui.rs cast_view 透传 it["items_owner_recheck"]。app.js applyItemsBlock 存新全局 castItemsOwnerRecheck；renderItemsEditors 说明区（cast-items-note）追加「归属对账：N 处类型与名字对不上（保存时会自动置空）」，N=0 不显示；明细进 title。验证：Rust 守卫一支（items_view_block 对含错配 owner 的盘上账返回非空 recheck 且盘上数据未被改动——只读断言）；整机目视装载冻结（V-004）。

## REQ-004 实现与验证
范围核验：git diff 仅 items.rs、items_guard.rs（如需）、cast_ui.rs、lib.rs（如需）、app.js、守卫测试文件（items.rs 单测模块内＋app/tests 新 mjs）＋账本；grep 直证提取/导入/章更路（item_owner_validate 既有调用点）与 items_prune_dangling 零改动。回归：cargo build --offline、cargo test --offline（workspace 全绿含新守卫）、cargo fmt --all 后 --check 零漂移、node --test app/tests/*.test.mjs 全绿；输出落 /tmp/qck313-build.log、/tmp/qck313-test.log、/tmp/qck313-node.log。

## 影响与回滚
影响面＝手动保存物品归属的错配行（被置空＋提示）与物品页说明区文案＋cast_view 响应新增键（旧前端读不到新键也不炸）。提取/导入/章更/级联删除行为零变化。回滚：git revert 本票触碰文件即可；磁盘已置空的行需用户重填归属（改动前自动留底可查）。

## 验证层次
本地 cargo build/test/fmt＋node --test 全量（V-001..V-003 以 record 引入日志证据）；V-004 整机装载（重链＋重启＋对账显示目视）**冻结**——用户导入任务在跑，禁 restart/stop/kill；票收口留 IMPLEMENTING，装载待空闲门另录。真机目视留用户。
