# CHG-032 实力体系与情感线地图增强＋维度自定义/针对范围

## 原始意图与来源
用户 2026-12-27 报「实力体系」子页一批缺陷（地图文字溢出卡片框、人名随横滚漂移、滚轮只横向、线路无优先级、维度表 ID 塞名称格撑高、表太高挤掉地图），AskUserQuestion 确认：确认弹窗补「手动加维度行」＋「每维度选针对人物/势力」；针对语义＝限定评定范围；留空＝默认全书生效（与现状兼容）。并要求情感线地图同款一起改。成稿设计见 `.qwen-progress/chg032-power-emotion-map.md`（方案 A/B）。

## 目标与非目标
目标：实力线＋情感线共享地图渲染增强（A1 溢出实测裁剪、A2 固定名栏＋行隔离、A3 滚轮双向、A4 表高限幅、A5 机械排序）；实力维度确认弹窗加行、每行针对范围选择器、ID 独立列（B1-B3）；后端 targets 透传＋限定评定机械闸＋材料/规则注入＋指纹（B4-B6）；前端保存预检（B7）。
非目标：不改语义评定归属（评定/对比仍交模型，代码只做机械裁剪/排序/范围过滤）；不改归档书写保护；不动提取 job 触发链；不做整机装载与真书实测（冻结，另录）。

## 事实与假设
| 标签 | 结论 | 来源 / commit / 环境 / 时间 |
|---|---|---|
| FACT | 实力地图 renderPowerGraph/pwLayout、情感地图 renderEmotionGraph/emLayout 结构同款；卡片文字按固定字数截断（head12/sub6/flow16）；lane 名是 SVG text x=8；滚轮仅横向溢出时 deltaY→scrollLeft；维度表名称格内塞 .pw-dim-id div；确认弹窗无加行无针对 | 工作树 app.js（e66ba0b＋未提交改动）2026-12-27 核对 |
| FACT | n23.rs power_normalize 维度结构 {id,name,kind,dual,scale,anchor_rule,expr}；clean_value 解析 dim；changes 段实体建档校验；power_plan_material/power_plan_rule/power_dims_fingerprint 就位；power_extract.md 经 include_str! 注册 | 工作树 n23.rs/prompts.rs 2026-12-27 核对 |
| FACT | 现成词表 LEAD_ROLE_WORDS=['主角','男主','女主','领衔']；配偶正则（夫妻|妻子|丈夫|老婆|老公|夫人|相公|妾|妻，排除 儿媳|女婿）；关系图以主角+配偶为中心 | app.js 2026-12-27 核对 |
| HYPOTHESIS | getComputedTextLength 在 Tauri webkitgtk 下对 SVG text 可用（WebKitGTK 实现 SVGTextContentElement） | 装载后目视兜底；不可用时 helper 降级不裁剪（行为不劣于现状） |

## 行为与验收
### REQ-001: 地图文字溢出实测裁剪
WHEN 实力线/情感线地图渲染完成 THEN 系统 SHALL 以共享 helper fitSvgText(textEl,maxW) 用 getComputedTextLength() 实测，超宽逐字裁＋「…」直到 fits；卡片 head/sub/flow 按 cardW-20、lane 名按名栏宽；两图共用，CJK/latin 通用；测量不可用时原样保留不报错。
### REQ-002: 固定名栏与行隔离
WHEN 两图横向滚动 THEN 系统 SHALL 把泳道名渲染为 #pw-graph/#em-graph 内左侧 HTML 名栏 position:sticky;left:0（高＝内容高、按行 y 定位、背景遮罩防穿透），SVG 绘图区从 x=left 起；每行底 SHALL 加横向分隔线（class pw-rowsep/em-rowsep，stroke var(--line-soft)）。
### REQ-003: 滚轮按溢出双向
WHEN 光标在地图区滚动 THEN 系统 SHALL：仅横向溢出→deltaY 左右（保持现状）；纵向也溢出→deltaY 上下、Shift+deltaY 左右、原生 deltaX 左右；ctrl+滚轮缩放不变；两图同改。
### REQ-004: 表高限幅
WHEN 实力维度表/情感线表渲染 THEN 其容器 SHALL max-height≈40vh＋overflow:auto，行多不把地图挤出视野。
### REQ-005: 两图线路机械排序
WHEN 布局入口 THEN 系统 SHALL 按机械优先级重排：人物 rank 组＝主角(1)＞妻子红颜儿女(2)＞朋友(3)＞其他(4)；势力按归属人物组；实力实体序＝主角＞主角势力＞妻子红颜儿女＞其势力＞主角朋友＞朋友势力＞其他；情感配对按成员最优 rank；组内稳定原序；cast 数据经现有 RPC 取 people/edges/factions 缓存供两图；不靠 AI 临场判断。
### REQ-006: 维度 ID 独立列
WHEN 渲染持久维度表与确认弹窗表 THEN 名称格 SHALL 只留 input、新增只读「ID」列展示 d.id；表头列数同步（colspan 与 thead）。
### REQ-007: 确认弹窗手动加行
WHEN 维度确认弹窗 THEN 表下 SHALL 有「＋加一行」按钮 append 空白行（新 id 自动 D{n}，其余字段空、dual 否、targets 空）；collectKind power_dims 收集含新增行（空名仍不回传）。
### REQ-008: 每维度针对范围选择
WHEN 确认弹窗每行与持久维度表每行 THEN SHALL 有「针对」格显示已选名（空＝全书）＋编辑按钮开人物/势力两区多选弹框（cast 标准名/别称机械成员判定）；选定写 dim.targets=[{kind:'char'|'faction',name}]；留空＝全书（零回归）。
### REQ-009: 后端 targets 透传与限定评定闸
WHEN power_normalize THEN SHALL 透传 targets（trim 归一/去重/空归缺省；老维度无 targets＝全局零回归）；power_plan_material 维度行 SHALL 追加「｜针对：名列表（只评定这些）」/空＝「｜针对：全书」；power_extract.md SHALL 增机械约束「列了针对只评这些，未列全书」；power_plan_rule 括注同步注明；归一输出闸 SHALL 在 value/change 的 dim 有非空 targets 且实体名（按 kind）不在 targets 时剔除并计 dropped_vals/dropped_changes；power_dims_fingerprint SHALL 纳入 targets（改针对范围触发重提）。
### REQ-010: 前端保存预检
WHEN 保存实力体系 THEN targets 名 SHALL 须在 cast 表内（标准名/别称机械成员判定），越界名剔除＋提示（口径同 QCK-313）；非针对维度行为不变。
### REQ-011: 守卫与回归
node 守卫（fitSvgText/名栏/滚轮/排序/ID 列/加行/针对/留空全书）＋Rust 守卫（targets 透传/限定闸/材料注入/指纹/零回归）；cargo build/test/fmt 全绿；情感线/实力线既有测试全绿；单票 validate 过。装载整机与真机目视冻结待空闲门（非必需项另录）。

## 未决问题
无阻塞问题。getComputedTextLength 可用性为 HYPOTHESIS，已有降级不报错兜底，不阻塞批准。

## 允许动作与停止条件
批准仅允许本地代码实施＋脱敏测试＋cargo/node 验证。不做整机装载/重启/停进程（用户导入任务在跑，硬冻结）；不读书稿内容；不 git commit/push。若实施发现现实与方案冲突（结构对不上、既有测试口径矛盾）即停手回报，不自行改设计。

## 时间估算
开发：前端两图渲染/排序/选择器＋后端 n23 闸与注入，约 2.5-4h；验证：cargo workspace＋node 全量＋fmt 约 0.5-1h（编译等待为主）。装载与真机目视不在本票内（冻结待空闲门）。
