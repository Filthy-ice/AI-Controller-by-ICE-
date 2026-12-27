Change: CHG-032
Version: v0.1
Spec-Hash: 318687a034f233055810e07311d1b67d488a82d39ca49bffa2f0807f0a68f6d9

# CHG-032 设计（实施镜像 .qwen-progress/chg032-power-emotion-map.md 方案 A/B）

实力线＋情感线共享地图渲染增强（溢出实测裁剪/固定名栏/滚轮双向/表高限幅/机械排序），实力维度确认弹窗加行＋每行针对范围＋ID 独立列，后端 targets 透传＋限定评定机械闸。改动面：app.js/style.css/index.html/dialog.js（前端）＋ n23.rs/power_extract.md（后端），无新 RPC、无 Cargo.toml 变化。行号以实施时工作树为准。

## REQ-001 实现与验证
app.js 新增全局 fitSvgText(textEl,maxW)（getComputedTextLength 实测，超宽逐字裁＋「…」直到 fits；方法缺失/异常原样保留不报错）。renderPowerGraph 与 renderEmotionGraph 在 box.innerHTML 赋值＋applyPwZoom/applyEmZoom 后对 .pw-card-head/.pw-card-sub/.pw-card-flow（.em-card-* 同款）逐元素 fitSvgText(el, L.cardW-20)。lane 名按 A2 移入 HTML 名栏，宽度裁剪由名栏 CSS ellipsis（white-space:nowrap;overflow:hidden;text-overflow:ellipsis;width:L.left-14）承担（设计句「lane-label 同法」在 A2 结构下的落点，见进度注记）。验证：V-002 源码守卫（helper 存在＋两图调用＋maxW=cardW-20）。

## REQ-002 实现与验证
renderPowerGraph：SVG 移除 <text class="pw-lane-label"> 行；box.innerHTML 的 stage 内 svg 前置 `<div class="pw-lane-rail" style="width:{L.left}px;height:{L.H}px">`，每名一个 `<div class="pw-lane-name" data-y="{y+cardH/2}" style="top:{..}px;width:{L.left-14}px">【势】名</div>`；rail position:sticky;left:0;top:0;z-index 高于 svg，background:var(--panel)。applyPwZoom 同步按 zoom 重设各名 top（data-y×z）。em 图同款（em-lane-rail/em-lane-name，label 文本＝l.label 或 pair×）。每行底横向分隔线：renderPowerGraph/renderEmotionGraph 泳道循环加 `<line class="pw-rowsep|em-rowsep" x1=left x2=W-10 y1=top+(ei+1)*rowGap-14 .../>`；style.css 加 rail/label/rowsep（stroke var(--line-soft)）样式。验证：V-002 结构＋样式源码守卫。

## REQ-003 实现与验证
app.js 新增纯函数（CHG032 标记块）wheelScroll(ev,overX,overY)→{dx,dy}：ctrl 由调用方先行拦截（缩放不变）；!overY&&overX→deltaY 左右（现状保持）；overY→deltaY 上下、Shift+deltaY 左右、原生 deltaX 左右；无对应溢出方向的位移归 0。em（initEmotionGraphPan 内 wheel）与 pw（initPowerGraphPan 内 wheel）两处调用替换原「仅横向」分支。验证：V-002 纯函数四态夹具断言＋两 handler 引用守卫。

## REQ-004 实现与验证
index.html：#pw-dim-table 外层 .table-wrap 加 class pw-cap；#em-table 外层 .table-wrap.tall 加 class em-cap。style.css 末尾加 `#nv-detail .table-wrap.pw-cap, #nv-detail .table-wrap.tall.em-cap { max-height:40vh; overflow:auto; }`（ID 特异性压过 #nv-detail .table-wrap.tall 旧上限）。验证：V-002 markup＋CSS 顺序守卫。

## REQ-005 实现与验证
CHG032 标记块纯函数：rankPerson(name,cast)（1 主角＝kinds/别名命中 LEAD_ROLE_WORDS，缺省人物表第一人；2 配偶（复用现成 spouse 正则含 儿媳|女婿 排除）/子女（儿女|儿子|女儿 或整词 子/女 或 X之子/X之女）/红颜知己恋人——与主角有边或 kinds 命中；3 朋友（朋友|挚友|兄弟|姐妹 或整词 友）；4 其他）；factionRank(f,cast)（经人物 affil 或势力 known/引用映射到归属人物所在组；无归属→末组）；pwSortEntities(entities,cast) 组序＝主角1＞主角势力2＞妻子红颜儿女3＞其势力4＞主角朋友5＞朋友势力6＞其他7，组内稳定原序；emSortLines(lines,cast) 按配对成员最优 rank（势力成员经归属映射）升序、同 rank 稳定。pwLayout/emLayout 加第 4 参 cast，入口重排。cast 缓存：mapCast{book,people,edges,factions}＋ensureMapCast()（经既有 cast_view RPC，nvDetail.cast_file；异步到位后 renderPowerTab/renderEmotionTab 重渲一次；未到＝原序零回归）。renderPowerGraph/renderEmotionGraph 取全局 mapCast（书匹配才用）。验证：V-002 脱敏夹具（主角/配偶/子女/红颜/朋友/其他＋势力甲归属）断言组序与稳定序、无 cast 原序。

## REQ-006 实现与验证
renderPowerDimsTable：名称格删 .pw-dim-id div 只留 input；新增只读 `<td class="pw-dim-id">d.id</td>` 第 2 列；B3 针对列第 8 列；空态 colspan 7→9；index.html #pw-dim-table thead 同步（维度名称/ID/类型/双值/刻度/锚点规则/注入表达措辞/针对/操作＝9 列）。确认弹窗表：prop 行加 `<td class="pdim-id">${d.id}</td>`＋针对格；thead 7→9 列。设计注记：成稿「colspan7→8」按 B3 叠加后实为 9 列（8 只计 ID），以最终列数一致为准。验证：V-002 源码守卫。

## REQ-007 实现与验证
app.js 确认弹窗 html：`<p><button type="button" class="btn-ghost small" id="pdim_add">＋加一行</button></p>`；dialog.js 新增 key==='power_dims' 脚本块：按钮 click append `<tr data-pdim-row data-pdid="D{next}" data-ptargets="[]">` 空白行（next＝现有 D{n} 最大＋1，冲突递增）；collectKind power_dims 改为读每行 data-ptargets（JSON）＋新增行同样收集（空名不回传规则不变，新行填名即入库）。验证：V-002 脚本存在守卫＋dialog.js collect 含 targets 断言。

## REQ-008 实现与验证
「针对」格＝已选名顿号连接（空＝「全书」）＋编辑钮（图标按钮守 data-tip+title+aria-label）。持久表：openPowerDimTargets(di) 弹 modal（script:'pw_dim_targets'，人物/势力两区 checkbox，列表来自 castPeople/castFactions 标准名，行内 data-sel 预勾；collectKind 'pdtargets' 回 {chars,factions}）→写 nvPower.dimensions[di].targets=[{kind:'char'|'faction',name}]＋置脏重渲。确认弹窗：行内按钮开同构弹框在 dialog 页不可行（modal 无法嵌套），落为行内展开面板（dialog.js power_dims 脚本：点「编辑」在该行下 details 区渲染 data-chars/data-factions JSON 岛的两区 checkbox，勾选回写 tr.dataset.ptargets＋更新格内文本；留空＝全书）。验证：V-002 选择器 markup＋写 targets＋留空全书守卫。

## REQ-009 实现与验证
n23.rs：新增 v_targets(d)->Vec<(String,String)>（kind∈{char,faction}（'人物'→char/'势力'→faction 机械映射），name trim 非空，按 (kind,name) 去重）；power_normalize dims 输出块仅在非空时加 "targets" 键（无 targets＝字段缺省，老维度序列化逐字节不变）；clean_ent 值闸（cv 的 dim 解析到维度后，该 kind targets 非空且不含实体名→*disc0+=1 continue）；changes 闸（dim 命中后 kind 定档，非空 targets 不含 entity→dropped_changes+=1 continue）；power_plan_material 维度行尾追加「｜针对：A、B（只评定这些）」/空「｜针对：全书」；power_plan_rule 括注维度枚举同步「（针对：…）」；power_extract.md 规则表加一条机械约束（列了针对只评这些实体，未列＝全书；维度行自带针对标注）——include_str! 注册零同步成本。power_dims_fingerprint 吃 normalize 后 dims，targets 键自然入哈希（无 targets 哈希不变）。验证：V-001 Rust 夹具（targets 透传/归一去重/老维度零回归/值与变化剔除/空不过滤/材料含针对行/指纹差异）。

## REQ-010 实现与验证
app.js savePowerTab（collect 后 power_save 前）：cast std 名＋别名集合对 dim.targets 越界名剔除＋toast 提示（口径同 QCK-313 owner 对账：机械集合判定，不猜语义；cast 缓存未到位时跳过预检不误杀）。验证：V-002 预检源码守卫。

## REQ-011 实现与验证
新增 tests/chg032-map-enhance.test.mjs（A1-A5 渲染/滚轮/排序/表高守卫，脱敏夹具 人物甲/乙/丙、势力甲）＋tests/chg032-power-dims.test.mjs（ID 列/加行/针对/留空全书/保存预检）；n23.rs tests 模块追加 targets/限定闸/材料/指纹测试；情感线/实力线既有测试（chg021/chg023/chg024/qck307）不改断言口径（pwLayout/emLayout 新增第 4 参向后兼容）。验证：V-001（cargo workspace）＋V-002（node chg032 两文件）＋V-003（fmt）＋V-004（record：cargo build＋node 全量＋既有回归全绿日志）＋V-005（required:false record：整机装载＋真机目视，冻结待空闲门另录）。
