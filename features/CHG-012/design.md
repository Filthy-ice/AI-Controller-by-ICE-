Change: CHG-012
Version: v0.1
Spec-Hash: a9f987a0825ae880affef9ba6b7f93a7d732032838c05409fd6f5916e1ec7732

# CHG-012 设计

## 存储（core）
- 文件：`<书目录>/.人物/物品/<book key>.json`，kind=items，与势力表同级同机制（刷 book/key/title/ts）。
- 结构：`{book,key,title,ts,note?,items:[{name,cat,grade,qty0,state0,where0,holders[],owner{type,name}|null,desc,pos,rank,note,events[{day,no,act,dq,state_to,where_to,people_delta[{op:+/-,name}],cue}]}]}`。
- 当前值折叠（纯函数 `fold_item_current`）：qty=qty0+Σdq（负夹 0 记警告）；state=末个 state_to 否则 state0；where=末个 where_to 否则 where0；holders=base＋people_delta 序贯应用；事件按（day,no）排序；缺字段＝不变。新模块 `crates/saobing-core/src/novel/n08/items.rs`：item_scan_prompt、fold_item_current、build_items_table、词表常量与落回规则（REQ-002）、owner 校验与身体部位推导（REQ-003）。脱敏单测同文件 tests。
- cast_view 返回 `items`（盘上原表）＋`items_current`（按当前故事日折叠后的展示行，口径同 affil_derived）；cast_save args 扩 `items` 载荷（整对象），与人物/势力同一次原子落盘＋三文件各自留底（snapshots.rs 路径表加物品文件）。

## 导入与写章后（core）
- with_cast_in_import.rs：faction_scan_run（:243）之后加 item_scan_run：逐批喂模型累积→收齐 build_items_table 落盘；失败/无服务只记说明不阻人物闸；闸名不新增（并进人物闸，同 CHG-008 Q-001 决议）。
- plan_state.rs：导入临时副本加物品临时副本（仅内存，收口自动清理，同临时人物表副本守卫位）。
- reconcile.rs 受控补丁扩物品类：新增物品（整行＋入册事件）、事件追加（带章号/故事日/依据）；合并校验走 items.rs 词表落回＋别称映射＋owner 校验；模型未报字段不改；无服务失败不误改盘。

## 注入与卡瘦身（core）
- prompt_graph.rs：势力注入段后加物品段，加权按 REQ-007（贯穿/重要整行、普通短行、可有可无不注入；空表整段省略）。
- n06 状态卡再生提示词：物品叙述瘦身为物品名引用；仅再生路径生效，盘上现存卡不批量改。

## UI（app）
- index.html：subtabs（:184 一带）势力后加 `<button class="subtab" data-sub="items">物品</button>`；新 pane data-val="items"：panel-head h2「重点器物」＋data-castsave="items" 保存按钮（QCK-300 同款）＋table#cast-items-key（排名/名字/类目/品级/数量/所在/状态/持有者/归属人/描述/定位/备注，名字格带「明」）；panel-head h2「物品」＋table#cast-items（同列无排名）；过滤条 span#items-filter（显示"持有者＝X"＋清除按钮）。
- 人物表名字格加背包按钮：renderCastEditors 名字 td 内 `<button data-itembag="${i}">包</button>`（title="跳物品页看 TA 持有/装备的东西"）。
- app.js：loadCast 读 r.items/items_current；itemsDirty＋setItemsDirty()（并入 QCK-300 setter 体系）；syncCastSaveBtns 加 items 按钮分支；renderItemsEditors 双表（上表＝pos=贯穿 按 rank 升序，rank 可编辑 input）；openItemModal(i)＝事件列表＋记一笔表单（动作受控词 select、dq/state_to/where_to/people_delta/cue）；背包按钮→切 items 子标签＋itemsBagFilter=该人物名＋渲染过滤；清除按钮还原。
- 列宽：两表 table-layout fixed 走既有 setupTableResize；描述列 data-min="120"。

## 守卫
- 删人物：清物品行 holders 与事件 people_delta 引用（记警告）；删势力：清 owner{type:faction} 引用（记警告）；删物品：事件随行删；重提人物表：物品账同轮重扫（旧表回收站）；并组/别称归名：holders/owner 归并去重；保存点/软删/删书同进退。
- grep 脱敏守卫用例扩物品词（提示词与代码不得含具体物品名/书名示例）。

## 回归
- cargo test --offline --workspace、node --check；装载后目检（双表、明弹框、背包过滤、保存按钮亮灭）。
