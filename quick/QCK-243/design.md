Change: QCK-243
Version: v0.1
Spec-Hash: a2973b0ca749fbc85fc8925d4b21f9bd617222dd9cfda02176e13b7b61501c3a

# QCK-243 · Design

- 仓库与分支：controller（`/home/zhanghaobing/骚冰控制器-rs`，main），实现基线 commit 9955967（QCK-242）。
- 范围：只改 Rust —— `crates/saobing-core/src/cast/age.rs`、`cast/scan_core.rs`、`cast/update.rs`、`crates/saobing-app/src/novel_ui.rs`；不改前端 `app/` 下任何文件，不改 `with_cast_in_import.rs` 的早退策略。
- 总原则：语义判断（这句话写的是谁的年龄、原文有没有明写）继续交模型；程序只做机械字面处理（字符串算术、中文字面数字解析、逐字比对、定位原句、JSON 读写）。代码/测试/文档只用 人物甲/乙/丙、第N章、X岁 一类占位符。

## REQ-001 实现与验证
- `SCAN_PROMPT`（`scan_core.rs:78-95`）人物条目新增字段 `age_quote`：专放「这一块里写明这个人年龄的那句原话」（8～40 字，必须含年龄数字或生日/周岁/年纪/年方一类原话），没有明写就留空；`cue` 回归为只支撑身份/性别/关系。规则 3.1 补「『X的12岁生日』『年满十二』『年方二十』『才十二岁』都算明写，必须照抄精确值并把那句原话放进 age_quote」；3.2 末尾补「推断年龄时 age_quote 留空」；规则 8 补「age_quote 也必须是这个人自己的年龄原话」。其余规则一字不动。
- 新增私有机械定位 `fn _locate_age_sentence(piece:&str, who:&str, age:&str) -> Option<String>`：由 `cast_age_value_num(age)` 得 n，候选字面为 `{n}岁` 与 `cast_age_cn_render(n)+岁`，age 串自带中文数字时也作为候选；在 piece 里找候选出现位置，按 `。！？；\n` 切句取含该位置的整句；多句命中优先同时含 `who` 的那句；结果 trim 后按字符截 60。找不到返回 None。该函数不做任何语义裁决。
- cue 闸门（`:277-304`）改造：先单独校验 `age_quote0` —— `_cast_cue_ok` → 失败退 `_cue_loose_ok` → 仍失败且 `age` 非空则 `_locate_age_sentence`，三者任一成功即得 `age_cue`；身份 `cue` 的原有分支（清 `kind`、`name_kept`/`cue_bad` 计数、`suspect` 文案、continue）完全保留，但 `:298` 清空 `cue` 不再影响 `age_cue`；只在「身份 cue 被清空且 age_cue 非空」这一分支往 suspect 的「为什么」文案后追加「年龄依据已单独逐字核过，按明写保留」。
- 写表（`:411-418`）：`block_cues` 优先 `age_cue`，非空时用之，否则回退 `cue`，都空才空 Vec；随后照旧 `cast_age_union(&mut people[idx], &age, &block_cues)`。关系条目分支（`:305-389`）不动。
- 验证：`cast_age_src_of` 单测覆盖「依据是年龄句才 explicit」；并表单测覆盖「身份依据被清空的场景下明写仍赢推断区间」；提示词字段与规则文本为源码静态断言范围（不依赖真实书内容）。

## REQ-002 实现与验证
- `age.rs` 新增 pub 纯字面 helpers（放在 `cast_age_digit_before_sui` 附近）：
  - `cast_age_cn_parse(t:&str)->Option<i64>`：整串只由 `零一二三四五六七八九两十百` 构成时按中文字面解析（一..九、十、十一..十九、二十..九十九、一百..九百九十九；两=2），越界或含其它字符返回 None。
  - `cast_age_cn_render(n:i64)->Option<String>`：0..=999 的逆向字面渲染（供扫描定位原句）。
  - `cast_age_value_num(age:&str)->Option<i64>`：去空白全 ASCII 数字则 parse；否则 `cast_age_digit_before_sui`；否则 `cast_age_cn_parse`。
- `cast_age_digit_before_sui` 在 ASCII 扫描之外同样识别紧跟「岁」的中文数字串（允许数字与「岁」间有空白），签名与 ASCII 既有行为不变——使既有断言 `cast_age_src_of("12", &["才十二岁"]) == explicit` 由字面解析而非 `contains('岁')` 成立。
- `cast_age_src_of` 收紧：删除 `|| c.contains('岁')`；先 `cast_age_value_num(a)` 取目标数字（取不到 → inferred），再要求存在依据使 `cast_age_digit_before_sui(c) == Some(n)` 才 explicit；approx/空值/裸值短路逻辑不变。
- 不改 `cast_age_union`/`cast_age_pin`/`cast_age_shift`/`cast_age_advance`/`cast_age_repin_changed` 的既有语义。
- 验证：新增单测覆盖中文字面解析与往返（12/20/99/105/999）、不含「岁」的中文串返回 None、收紧后四类依据（相等→explicit、不相等→inferred、含岁无数字→inferred、空 cues→inferred）、并表双向（明写赢推断、推断不写明写）。

## REQ-003 实现与验证
- `update.rs:144-155` 改为把 `ag = cast_short(&ag,16)` 与 `qcues` 交给 `if cast_age_union(&mut people[idx], &ag, &qcues) { touched.push("年龄"); }`，删除直接写 `age`/`age_src` 的两行；外层「新值非空且与现值不同」判断保留（同值仍不记 touched）。
- `CAST_UPDATE_PROMPT` 规则 3（`:20`）收紧：明写必须照抄精确值＋逐字原文；已有的人只有在本次正文明确写出新年龄数字、或明确写出时间过了多久且能据此算出新精确年龄时才输出新「年龄」；禁止把表里已有精确年龄改成区间或约数；本章无时间线索则保持原年龄。QCK-240 的时间推进能力与占位符例子（原 21 岁、「一年后」→22 岁；「三年后孩子已经三岁」→相关人各 +3）保留。其它规则一字不动。
- `_cast_people_ctx`（`:332-376`）：当 `age_src != "explicit"` 或 `cast_age_is_approx(age)` 时，注入行年龄后追加「（推断值，非原文明写，可被原文精确值纠正）」；explicit 且非约数时不加后缀；其余字段与分隔格式不变。
- 验证：单测直接构造 people 行并走 `cast_age_union`，断言「表里 12岁 explicit ＋ 模型报 16-18岁/依据像高中生」不变；「表里 15-18岁 inferred ＋ 模型报 12岁/依据含本人 12 岁」被覆盖且 `age_src=explicit`。

## REQ-004 实现与验证
- 「只补空」流程（`update.rs:558-682`）逻辑原样保留，只把其中的多处 `return` 改写成 Rust 标签块 `break 'fill (...)`，使函数在补空结束后仍能继续走复核；候选挑选、提示词、写入口径（只在 age 为空时写年龄）、失败文案、`fix_notes`（年龄校正）尾巴全部不变。写盘与返回消息合并到函数末尾统一处理：补空有改动或复核有改动才 `save`，`save` 失败仍返回「补全档案写盘失败」。
- 新增 `pub(super) const PROFILE_RECHECK_Q`（占位符 `__PEOPLE__ __CARD__ __BP__`）：要求只对资料里**明确写出**出场精确年龄的角色输出精确值；禁止输出区间/约数/「约」「左右」；禁止改已标原文明写的角色；禁止编造；每条必须给从资料逐字抄、含该年龄数字的 8～60 字依据；只输出 JSON 数组，第一个字符是 `[`，没有可纠正的就输出 `[]`。`__PEOPLE__` 行格式 `姓名｜表里现值：X（推断值）｜别称：…`。
- 复核候选：`name` 非空、`age` 非空、且（`age_src != "explicit"` 或 `cast_age_is_approx(age)`），按表内顺序最多 20 个；候选为空或【人物状态卡】与【续写蓝图】皆空 → 跳过整段（不发模型请求）。card/bp 复用已读到的文本并用现成 `tchar_take(_,7000)` 截断。
- 模型调用：`novel::chat_opt(port,&q,CAST_SYS,16384,0.1,model,semantic_opts())` + `json_objs`；调用失败或没按 JSON 回 → 只把原因写进说明并继续返回补空结果，不改变函数成功标志。
- 写入前逐条校验（全满足才写）：按 name/aliases 匹配到已有的人（复用 `:636-644` 写法）；`clean_profile_age` 后新值非空、`!cast_age_is_approx(新值)`、与现值不同；现值不是 explicit 非约数；依据非空且 `_cast_cue_ok(&card_txt,依据)` 或 `_cast_cue_ok(&bp_txt,依据)` 为真；`cast_age_digit_before_sui(依据) == cast_age_value_num(新值)` 且两边都 Some。
- 写入：`age`=新值、`age_src=explicit`、`age_base`=新值（覆盖旧推断 base）、依据并入 `cues`（去重、上限 5，照 `cast_age_union:194-203`）。随后取复核前快照 `before_recheck`，若 `cast_story_clock` 有值则 `cast_age_repin_changed(&before_recheck,&mut cast,day,no)` + `cast_age_advance(&mut cast,day,no)`；时间线空则不钉不推。
- notes 追加 `年龄复核：人物甲 约15~18岁→12岁（资料明写）` 形式；函数签名与既有调用方（`with_cast_in_import.rs:131`、`novel_ui.rs` 新 arm）不变。
- 验证：`clean_profile_age`/`cast_age_is_approx` 组合的纯字面单测（约数新值被拒、区间被拒）；复核写入校验链用 JSON 值直接构造行断言（不改已有 explicit、依据对不上不写）。真实资料召回留给用户真机点按钮观察。

## REQ-005 实现与验证
- `novel_ui.rs` 在 `cast_calls_fill` arm（`:781-788`）之后插入两个 arm，风格照 `cast_clean`，不动任何既有 arm、不动 `novel_sync` 的 `blueprint_save`。
- `"cast_age_recheck"`：`port == 0` → `(false,"没有可用的文本模型服务：先在模型服务页起一个".into())`；否则 `cast::novel_cast_fill_profiles(&novel_root_of(&paths),&style_root_of(&paths),&name,port,&model,&mut prog)` 原样返回。
- `"cast_reextract"`：`nr=novel_root_of(&paths)`、`sr=style_root_of(&paths)`；先判 `port == 0` 直接失败（在软删之前，避免白删表）；`cast::anchor` 为 None → 提示先导入或建表；`novel::novel_meta(&name)` 的 `src` trim 后为空或不是文件 → 提示原书 txt 不在；读旧表统计人数/关系数（缺表按 0）并取 `genre`；`cast::delete_file(&sr,&a,false)` 的 `dst` 为 None → 返回失败（只软删，绝不 `hard=true`）；`prog("人物表：旧表已挪进回收站，正在整本重扫…",0.05)`，子进度映射到 0.05～0.80 调 `novel::style_cast_scan(Path::new(&src),&mut sp,&stop,false,false,None,genre)`，失败返回「重扫失败：…（旧表在回收站，可还原）」；0.85 → `cast::novel_cast_audit_relations`；0.90 → 子进度 0.90～1.00 调 `novel_cast_fill_profiles`；成功消息把四段用「；」拼接，空段不留多余分隔符。
- 验证：arm 走 `novel_job` 单槽互斥与既有进度通道，无需新测试基座；离线侧由 `cargo build --offline` 保证编译，行为在下一单前端挂按钮后真机验证。

## REQ-006 实现与验证
- `cargo fmt --all` 后 `cargo fmt --all -- --check` 无改动。
- `cargo test --offline --workspace` 全绿：QCK-242 后基线 250 条，本单在 `age.rs` 的 `mod tests` 内新增中文测试名用例，条数增加；既有断言一条不改、不放宽。
- `cargo build --offline` 成功。两份全量日志落 `/tmp/qck243-test.log`、`/tmp/qck243-build.log`，diff 落 `/tmp/qck243-backend.diff`。
- 测试只用 `std::env::temp_dir()` + 占位书名的临时目录（照 `age.rs:605-616 book_with_timeline`），结束清理；不读取 `/home/zhanghaobing/小说` 或 `/home/zhanghaobing/文笔库` 任何内容。

## 影响与回滚
- 影响面：人物表扫描的年龄来源判定、写章后年龄更新、补档案收口、`novel_job` 新增两种 kind。关系/称呼/性别/身份逻辑与既有并表裁决规则不改。
- 数据兼容：不改建表 schema（`SCHEMA` 仍 2），`age_quote` 只存在于模型返回条目里，不落表；新增 `age_base` 覆盖只发生在复核纠正明写值时，旧表可读可写。
- 回滚：`git revert` 本次提交即可；`cast_age_src_of` 收紧若导致真实书扫描 explicit 率过低，可回退到 `contains('岁')` 兜底（一行），但 REQ-002 的中文字面解析应保留。
- 风险：`cast_reextract` 会先把旧表挪进回收站再重扫，重扫失败时旧表不在原位（可回收站还原），故 port 缺失与 txt 缺失都在软删之前拦截。

## 验证层次
- 本地静态：`cargo fmt --all -- --check`、源码 grep（提示词字段与规则文本、无真实人名/书名）。
- 本地离线：`cargo test --offline --workspace`（V-001）、`cargo build --offline`。
- 无 Mock／沙箱／生产写入；不做真机测试、不重启服务（本单边界）。
- 业务验收：本单口径为代码级验收——`cargo test --offline --workspace` 全绿，且 `cast_age_recheck` / `cast_reextract` 两个作业入口按 REQ-005 在后端实现并挂上 `novel_job`。本单 spec 非目标已声明不改前端，真机点按钮的用户验收在下一单 QCK-244 记录。
