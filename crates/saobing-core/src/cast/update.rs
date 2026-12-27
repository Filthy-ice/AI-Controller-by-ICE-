//! cast::update
use super::*;

pub(super) fn chapter_no_of(path: &Path) -> u64 {
    let name = path
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    Regex::new(r"第\s*(\d+)\s*章")
        .unwrap()
        .captures(&name)
        .and_then(|c| c[1].parse().ok())
        .unwrap_or(0)
}

pub(super) const CAST_UPDATE_PROMPT: &str = concat!(
    "你在维护小说《__FNAME__》的人物表。现在__WHY__，要在现有表上做**受控的增量更新**。\n\
必须遵守：\n\
1. 只根据【现有表】和【本次正文】更新；本章没出现、没写到的，一个字都不要改、不要输出。\n\
2. 已有的人一律用【现有人物】里的标准名。正文里用别称/称呼/头衔/代词指代已有的人时，认作同一个人（对照括号里的别称），绝不要新建人物；只有表里完全没有、本章第一次出现的人，才放「新增人物」。\n\
3. 年龄：本次正文明确写出年龄（如「她才 12 岁」「他今年 12 岁」）时，必须照抄那个精确值（写「12 岁」），不许写成区间或约数，「原文」要逐字抄出含该年龄数字的那句。原文没明说时按身份、辈分、亲属关系、学校/工作阶段、时间线等上下文推断，写约数或范围（如 约30岁、16-18岁），完全推不出才留空。已有的人：只有本次正文明确写出新的年龄数字（如「她今年 13 岁」），或明确写出时间过了多久且能据此算出新的精确年龄（例：原 21 岁、「一年后」→ 22 岁；「三年后孩子已经三岁」→ 相关人各 +3 岁）时，才在「更新人物」里输出新的「年龄」；禁止把【现有人物】里已有的精确年龄改成区间或约数（如把「12 岁」写成「12-15岁」「约12岁」）；本章一点时间线索都没有就保持原年龄不动，不许凭感觉改。带「（推断值…）」标注的年龄不是原文明写，本次正文一旦明写出精确年龄就照原文输出精确值。\n\
4. 身份：一般只增不减；但本章明确写了身份变化/升职/失去（例：部长→厅长），把旧身份放「身份删掉」、新身份放「身份新增」；同时并存的兼职不要删。\n\
5. 称呼：新出现/新改的叫法放「称呼新增」；明确不再用的旧称呼（例：张部长→张厅）放「称呼删掉」。",
    narration_call_rule!(),
    "旁白叙述里出现的身份词不算有人这么喊。「甲叫乙」栏同守这条。\n\
6. 性别：新增人物的性别优先照原文；原文没直说时按称呼/代词/身份/关系等上下文推断，必须尽量填「男」或「女」，完全无法判断才留空；不要只凭名字常见就猜。已有人的性别不要改，表里空着的可按本次上下文补。\n\
7. 关系：先看【现有关系】，对白里提到的亲属称谓先按说话人、听话人、被谈论的第三人解析指向：转述第三人的称谓不能当作说话人与听话人之间的关系，也不能把第三人身份安到说话人或听话人头上；每一层关系只要有原文/人物状态卡的依据就报，只删除原文无依据或原文明确否定的关系；原文后续揭示新身份/亲缘关系时可以更新或补齐；同一对人物最终保留哪几层按末尾的统一口径执行；已经有的关系一律不要重复输出（不管换什么说法）；只输出本章新出现、现有关系里没有的关系。关系词按「甲在左、乙在右」读（父女＝甲父亲男、乙女儿女；母子＝甲母亲女、乙儿子男；兄妹＝甲兄男、乙妹女；姐弟＝甲姐女、乙弟男），甲是/乙是和两端性别必须与关系词方向一致；对不上就不写这条关系，不能把同性写成父女/父子，也不能把女儿写前面、父亲写后面。同一对人物若有多层关系，给每条边标 layer：第一层＝血亲/明面关系（这一对最基础的亲缘或明面上的关系；没有血亲/明面关系时别的关系如情人等就作为第一层）=1，第二层＝别的关系（情人等，不限于配偶/情人，按原文能坐实才建）=2，第三层=3；玩笑昵称不算关系成立、不建第二层；只有一层写 1。\n\
8. 势力：只报本章新出现的势力变化。已有势力一律用【现有势力】里的标准名；正文里用别称/代称指代已有势力时，认作同一个势力（对照括号里的别称），绝不新建势力行；只有表里完全没有、本章第一次出现的势力，才放「新增势力」，其「上级」只能写【现有势力】里的标准名或本次「新增势力」里给出的名称。人物加入或退出某势力放「归属变更」，势力一律写标准名，「加入或退出」只写「加入」或「退出」，「章号」可省略（省略按本章算）。势力关系的「关系」用原文用词，甲乙两侧都用势力标准名；【现有势力关系】里同一对势力已有的同种关系一律不要重复输出。本章没有任何势力相关变化就不给这三类字段。\n\
9. 物品：只报本章新出现的物品与已有物品的变化。已有物品一律用【现有物品】里的标准名；正文里用别称/代称指代已有物品时，认作同一件（绝不重复新建）；已有物品的数量/状态/所在/持有者任何变化都必须走「物品事件」追加（动作只写：获得/消耗/补充/使用/停用/装备/卸下/磨损/修复/转移/封存/遗失/借取/归还/入册/除册/受损/痊愈，变化本身填在数量变化/状态至/所在至/持有者增加/持有者减少里），不得直接改写物品的历史；借取和归还只改持有者，不改归属人；表里完全没有、本章第一次出现的物品才放「新增物品」。归属人分两层：拿着用着的人是「持有者」，东西最终归谁（可以是人物或势力）是「归属人」，暂时持有不算归属。本章没有任何物品相关变化就不给这两类字段。\n\
10. 每条都要在「原文」里逐字抄【本次正文】里的一句依据；抄不出来就不要报。\n\
只输出 JSON，第一个字符就得是 {：\n\
{\"新增人物\":[{\"姓名\":\"\",\"性别\":\"\",\"年龄\":\"\",\"身份\":[\"\"],\"别称\":[\"\"],\"原文\":\"\"}],\"更新人物\":[{\"姓名\":\"标准名\",\"性别\":\"\",\"年龄\":\"\",\"身份新增\":[\"\"],\"身份删掉\":[\"\"],\"称呼新增\":[\"\"],\"称呼删掉\":[\"\"],\"原文\":\"\"}],\"新增关系\":[{\"甲\":\"\",\"甲是\":\"\",\"乙\":\"\",\"乙是\":\"\",\"关系\":\"\",\"layer\":1,\"甲叫乙\":[\"\"],\"原文\":\"\"}],\"归属变更\":[{\"姓名\":\"\",\"势力\":\"\",\"加入或退出\":\"\",\"章号\":\"\",\"原文\":\"\"}],\"新增势力\":[{\"名称\":\"\",\"类型\":\"\",\"上级\":\"\",\"别称\":[\"\"],\"原文\":\"\"}],\"新增势力关系\":[{\"甲\":\"\",\"乙\":\"\",\"关系\":\"\",\"原文\":\"\"}],\"新增物品\":[{\"名称\":\"\",\"类目\":\"\",\"品级\":\"\",\"数量\":0,\"状态\":\"\",\"所在\":\"\",\"持有者\":[\"\"],\"归属人\":\"\",\"归属人类型\":\"\",\"描述\":\"\",\"定位\":\"\",\"排名\":0,\"原文\":\"\"}],\"物品事件\":[{\"物品名称\":\"\",\"动作\":\"\",\"数量变化\":0,\"状态至\":\"\",\"所在至\":\"\",\"持有者增加\":[\"\"],\"持有者减少\":[\"\"],\"章号\":0,\"故事日\":0,\"原文\":\"\"}]}\n\
没有变化就每一类都给空数组 []。不要解释，不要输出 JSON 以外的字。\n\n\
【现有人物】\n__PEOPLE__\n\n【现有关系】\n__EDGES__\n\n__FACTIONS_BLOCK____ITEMS_BLOCK__【本次正文】\n__TEXT__"
);

pub(super) fn _patch_list(v: &Value) -> Vec<String> {
    match v {
        Value::Array(a) => a
            .iter()
            .map(|x| x.as_str().unwrap_or("").trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        Value::String(s) => s
            .split(['、', ',', '，', ';', '；', '/'])
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

pub(super) fn _first_json_obj(t: &str) -> Option<Value> {
    let a = t.find('{')?;
    let b = t.rfind('}')?;
    if b < a {
        return None;
    }
    serde_json::from_str::<Value>(&t[a..=b]).ok().or_else(|| {
        let v = parse_loose_json_obj(t);
        if v.is_object() { Some(v) } else { None }
    })
}

pub(super) fn _cast_canon(people: &[Value]) -> HashMap<String, String> {
    let mut m: HashMap<String, String> = HashMap::new();
    for p in people {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        m.entry(nm.clone()).or_insert_with(|| nm.clone());
        for al in str_arr(p, "aliases") {
            let a = cast_short(&al, 12);
            if !a.is_empty() {
                m.entry(a).or_insert_with(|| nm.clone());
            }
        }
    }
    m
}

pub(super) fn _apply_person_entries(
    people: &mut Vec<Value>,
    notes: &mut Vec<String>,
    text: &str,
    list: &[Value],
    is_new_list: bool,
) {
    for ent in list {
        if !ent.is_object() {
            continue;
        }
        let raw_name = cast_short(&s(ent, "姓名"), 12);
        if raw_name.is_empty() {
            continue;
        }
        let q = s(ent, "原文").trim().to_string();
        if !q.is_empty() && !_cast_cue_ok(text, &q) {
            notes.push(format!("跳过 {}（原文引句对不上本章）", raw_name));
            continue;
        }
        let map = _cast_canon(people);
        let canon = map.get(&raw_name).cloned();
        let idx_opt = canon.as_ref().and_then(|c| {
            people
                .iter()
                .position(|p| cast_short(&s(p, "name"), 12) == *c)
        });
        let mut touched: Vec<&str> = Vec::new();
        let idx = match idx_opt {
            Some(i) => {
                let cn0 = cast_short(&s(&people[i], "name"), 12);
                if raw_name != cn0
                    && raw_name.chars().count() >= 2
                    && !is_generic(&raw_name)
                    && text.contains(&raw_name)
                {
                    let mut als = str_arr(&people[i], "aliases");
                    if !als.iter().any(|x| cast_short(x, 12) == raw_name) {
                        als.push(raw_name.clone());
                        people[i]["aliases"] = json!(als);
                        notes.push(format!("{} 归到 {} 的别称（没新建人）", raw_name, cn0));
                    }
                }
                i
            }
            None => {
                if is_new_list {
                    let nm = raw_name.clone();
                    people.push(json!({
                        "name": nm, "sex": "", "aliases": [], "kinds": [], "kind": "", "age": "", "age_src": "",
                        "n": 1,
                        "cues": if q.is_empty() { Vec::<String>::new() } else { vec![q.clone()] }
                    }));
                    notes.push(format!("新增 {}", nm));
                    people.len() - 1
                } else {
                    notes.push(format!("跳过更新 {}（表里没这个人）", raw_name));
                    continue;
                }
            }
        };
        let cn = cast_short(&s(&people[idx], "name"), 12);
        let sx = norm_sex(&s(ent, "性别"));
        if !sx.is_empty() && s(&people[idx], "sex").trim().is_empty() {
            people[idx]["sex"] = json!(sx);
            touched.push("性别");
        }
        let ag = s(ent, "年龄").trim().to_string();
        if !ag.is_empty() && ag != s(&people[idx], "age").trim() {
            let ag = cast_short(&ag, 16);
            let qcues: Vec<String> = if q.is_empty() {
                Vec::new()
            } else {
                vec![q.clone()]
            };
            // 先过并表裁决：明写值不被推断区间/约数覆盖，来源也不被降级
            if cast_age_union(&mut people[idx], &ag, &qcues) {
                touched.push("年龄");
            } else {
                let raw_src = s(&people[idx], "age_src");
                let csrc = if raw_src.trim().is_empty() {
                    cast_age_src_of(
                        &s(&people[idx], "age").trim().to_string(),
                        &str_arr(&people[idx], "cues"),
                    )
                    .to_string()
                } else {
                    raw_src
                };
                // 表里本来就是推断值时保留写章推进能力（模型按时间线索给的新年龄照样落表）
                if csrc != AGE_SRC_EXPLICIT {
                    people[idx]["age"] = json!(ag);
                    people[idx]["age_src"] = json!(cast_age_src_of(&ag, &qcues));
                    touched.push("年龄");
                }
            }
        }
        let drop_k: Vec<String> = _patch_list(ent.get("身份删掉").unwrap_or(&Value::Null))
            .into_iter()
            .map(|x| cast_short(&x, 8))
            .filter(|x| x != "不明")
            .collect();
        let mut ks = str_arr(&people[idx], "kinds");
        if ks.is_empty() && !s(&people[idx], "kind").is_empty() {
            ks.push(s(&people[idx], "kind"));
        }
        if !drop_k.is_empty() {
            let before = ks.len();
            ks.retain(|k| !drop_k.contains(&cast_short(k, 8)));
            if ks.len() != before {
                touched.push("身份删掉");
            }
        }
        let mut add_k = _patch_list(ent.get("身份新增").unwrap_or(&Value::Null));
        add_k.extend(_patch_list(ent.get("身份").unwrap_or(&Value::Null)));
        for k in add_k {
            let k8 = cast_short(&k, 8);
            if !k8.is_empty() && k8 != "不明" && !ks.iter().any(|x| cast_short(x, 8) == k8) {
                ks.push(k8);
                touched.push("身份");
            }
        }
        people[idx]["kinds"] = json!(ks);
        people[idx]["kind"] = json!(ks.first().cloned().unwrap_or_default());
        let drop_a: Vec<String> = _patch_list(ent.get("称呼删掉").unwrap_or(&Value::Null))
            .into_iter()
            .map(|x| cast_short(&x, 12))
            .collect();
        let mut als = str_arr(&people[idx], "aliases");
        if !drop_a.is_empty() {
            let before = als.len();
            als.retain(|a| !drop_a.contains(&cast_short(a, 12)));
            if als.len() != before {
                touched.push("称呼删掉");
            }
        }
        let mut add_a = _patch_list(ent.get("称呼新增").unwrap_or(&Value::Null));
        add_a.extend(_patch_list(ent.get("别称").unwrap_or(&Value::Null)));
        for a in add_a {
            let a12 = cast_short(&a, 12);
            if a12.chars().count() < 2 || a12 == cn || is_generic(&a12) || is_kin(&a12) {
                continue;
            }
            if !text.contains(&a12) {
                continue;
            }
            if !als.iter().any(|x| cast_short(x, 12) == a12) {
                als.push(a12);
                touched.push("称呼");
            }
        }
        people[idx]["aliases"] = json!(als);
        if !touched.is_empty() {
            notes.push(format!("更新 {}（{}）", cn, touched.join("、")));
        }
    }
}

/// 把模型回的受控补丁合进人物表（别名归并、关系去重、原文校验都在程序里做）。
pub fn apply_cast_patch(base: &Value, patch: &Value, text: &str) -> (Value, Vec<String>) {
    let mut people: Vec<Value> = arr(base, "people").to_vec();
    let mut edges: Vec<Value> = arr(base, "edges").to_vec();
    let mut notes: Vec<String> = Vec::new();
    let upd: Vec<Value> = patch
        .get("更新人物")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    _apply_person_entries(&mut people, &mut notes, text, &upd, false);
    let addp: Vec<Value> = patch
        .get("新增人物")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    _apply_person_entries(&mut people, &mut notes, text, &addp, true);
    let map = _cast_canon(&people);
    let rels: Vec<Value> = patch
        .get("新增关系")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    for ent in rels {
        if !ent.is_object() {
            continue;
        }
        let q = s(&ent, "原文").trim().to_string();
        if !q.is_empty() && !_cast_cue_ok(text, &q) {
            notes.push("跳过一条关系（原文引句对不上本章）".to_string());
            continue;
        }
        let ra = cast_short(&s(&ent, "甲"), 12);
        let rb = cast_short(&s(&ent, "乙"), 12);
        let rel = cast_short(&s(&ent, "关系"), 8);
        let a = map.get(&ra).cloned().unwrap_or(ra);
        let b = map.get(&rb).cloned().unwrap_or(rb);
        if a.is_empty() || b.is_empty() || rel.is_empty() || a == b {
            continue;
        }
        if !map.contains_key(&a) || !map.contains_key(&b) {
            notes.push(format!("跳过关系 {}-{}-{}（两头有人不在表里）", a, rel, b));
            continue;
        }
        let pair = if a <= b {
            format!("{a}|{b}")
        } else {
            format!("{b}|{a}")
        };
        let dup = edges.iter().any(|e| {
            if s(e, "rel") != rel {
                return false;
            }
            let ea = cast_short(&s(e, "a"), 12);
            let eb = cast_short(&s(e, "b"), 12);
            let p2 = if ea <= eb {
                format!("{ea}|{eb}")
            } else {
                format!("{eb}|{ea}")
            };
            p2 == pair
        });
        if dup {
            notes.push(format!("关系 {}-{}-{} 已存在，跳过", a, rel, b));
            continue;
        }
        let ar = cast_short(&s(&ent, "甲是"), 8);
        let br = cast_short(&s(&ent, "乙是"), 8);
        let mut sex_of: HashMap<String, String> = HashMap::new();
        for p in &people {
            let nm = cast_short(&s(p, "name"), 12);
            let sx = s(p, "sex");
            if !nm.is_empty() && (sx == "男" || sx == "女") {
                sex_of.insert(nm, sx);
            }
        }
        if !relation_gender_ok(&a, &b, &ar, &br, &rel, &sex_of) {
            notes.push(format!("跳过关系 {}-{}-{}（性别或方向对不上）", a, rel, b));
            continue;
        }
        let gb2: Option<&'static str> = role_gender(&br).or_else(|| {
            people
                .iter()
                .find(|p| cast_short(&s(p, "name"), 12) == b)
                .and_then(|p| match s(p, "sex").trim() {
                    "男" => Some("男"),
                    "女" => Some("女"),
                    _ => None,
                })
        });
        let mut aa: Vec<String> = Vec::new();
        for t in _patch_list(ent.get("甲叫乙").unwrap_or(&Value::Null)) {
            let t = cast_short(&t, 8);
            if t.is_empty() || !text.contains(&t) || aa.len() >= 4 || aa.contains(&t) {
                continue;
            }
            if let (Some(gt), Some(gbv)) = (role_gender(&t), gb2) {
                if gt != gbv {
                    continue;
                }
            }
            aa.push(t);
        }
        edges.push(json!({
            "a": a, "b": b, "rel": rel, "ar": ar, "br": br, "aa": aa, "ba": [], "n": 1,
            "layer": norm_layer(ent.get("layer")),
            "cues": if q.is_empty() { Vec::<String>::new() } else { vec![q.clone()] }
        }));
        notes.push(format!("新增关系 {}-{}-{}", a, rel, b));
    }
    // QCK-296：章后更新入口守卫——新增关系「甲叫乙」与存量 aa/ba 里的无背书叙述身份词一并摘掉，说明进 notes
    for e in edges.iter_mut() {
        notes.extend(guard_edge_role_calls(e));
    }
    let mut out = base.as_object().cloned().unwrap_or_default();
    out.insert("people".into(), Value::Array(people));
    out.insert("edges".into(), Value::Array(edges));
    (Value::Object(out), notes)
}

pub(super) fn _cast_people_ctx(base: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    for p in arr(base, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        let sex = s(p, "sex").trim().to_string();
        let age = s(p, "age").trim().to_string();
        // 非明写或约数的年龄要标注来源，避免模型把推断值当原文事实抄回去
        let age_cell = if age.is_empty() {
            "（未填）".to_string()
        } else if s(p, "age_src") != AGE_SRC_EXPLICIT || cast_age_is_approx(&age) {
            format!("{age}（推断值，非原文明写，可被原文精确值纠正）")
        } else {
            age.clone()
        };
        let mut ks = str_arr(p, "kinds");
        if ks.is_empty() && !s(p, "kind").is_empty() {
            ks.push(s(p, "kind"));
        }
        let als = str_arr(p, "aliases");
        lines.push(format!(
            "- {}｜性别：{}｜年龄：{}｜身份：{}｜别称：{}",
            nm,
            if sex.is_empty() {
                "（未填）"
            } else {
                sex.as_str()
            },
            age_cell,
            if ks.is_empty() {
                "（未填）".to_string()
            } else {
                ks.join("、")
            },
            if als.is_empty() {
                "（无）".to_string()
            } else {
                als.join("、")
            }
        ));
    }
    if lines.is_empty() {
        "（空）".to_string()
    } else {
        lines.join("\n")
    }
}

pub(super) fn _cast_edges_ctx(base: &Value) -> String {
    let mut lines: Vec<String> = Vec::new();
    for e in arr(base, "edges") {
        let a = s(e, "a");
        let b = s(e, "b");
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let aa = str_arr(e, "aa");
        let ba = str_arr(e, "ba");
        let mut calls = String::new();
        if !aa.is_empty() {
            calls += &format!("｜{}叫{}：{}", a, b, aa.join("、"));
        }
        if !ba.is_empty() {
            calls += &format!("｜{}叫{}：{}", b, a, ba.join("、"));
        }
        lines.push(format!(
            "- {}({})-{}-{}({}){}",
            a,
            s(e, "ar"),
            s(e, "rel"),
            b,
            s(e, "br"),
            calls
        ));
    }
    if lines.is_empty() {
        "（空）".to_string()
    } else {
        lines.join("\n")
    }
}

/// CHG-008 T-003：势力表 → 提示词【现有势力】/【现有势力关系】两段（照 `_cast_edges_ctx` 口径）。
/// 势力行为空（没建表/空表）→ 整段返回空串，调用方据此省略这两段，提示词其余一字不变。
pub fn _faction_ctx(facs: &Value) -> String {
    let frows = arr(facs, "factions");
    if frows.is_empty() {
        return String::new();
    }
    let mut fl = Vec::new();
    for f in frows {
        let als = str_arr(f, "aliases");
        let ty = s(f, "type");
        let pa = s(f, "parent");
        fl.push(format!(
            "- {}｜{}｜{}｜{}",
            s(f, "name"),
            if ty.trim().is_empty() {
                "类型未标"
            } else {
                ty.trim()
            },
            if pa.trim().is_empty() {
                "无上级"
            } else {
                pa.trim()
            },
            if als.is_empty() {
                "无别称".to_string()
            } else {
                als.join("、")
            }
        ));
    }
    let mut el = Vec::new();
    for e in arr(facs, "fedges") {
        el.push(format!("- {}—{}—{}", s(e, "a"), s(e, "rel"), s(e, "b")));
    }
    let el = if el.is_empty() {
        "（空）".to_string()
    } else {
        el.join("\n")
    };
    format!(
        "【现有势力】\n{}\n\n【现有势力关系】\n{}\n\n",
        fl.join("\n"),
        el
    )
}

/// CHG-012 T-002：物品账 → 提示词【现有物品】段（照 `_faction_ctx` 口径）。
/// 行按 (no,day) 折叠出当前数量/状态/所在/持有者一并给出（模型按当前值判变化）；
/// 账为空（没建/空账）→ 整段返回空串，调用方据此省略，提示词其余一字不变。
pub fn _items_ctx(items: &Value, no: i64, day: i64) -> String {
    let rows = arr(items, "items");
    if rows.is_empty() {
        return String::new();
    }
    let mut lines = Vec::new();
    for row in rows.iter().take(300) {
        let (cur, _) = fold_item_current(row, day, no);
        let owner = match row.get("owner") {
            Some(o) if o.is_object() => format!(
                "归属：{}({})",
                s(o, "name"),
                if s(o, "type") == "faction" {
                    "势力"
                } else {
                    "人物"
                }
            ),
            _ => "归属未定".to_string(),
        };
        lines.push(format!(
            "- {}｜{}｜{}｜数量{}｜{}｜{}｜持有：{}｜{}",
            s(row, "name"),
            s(row, "cat"),
            s(row, "grade"),
            i64_of(&cur, "qty"),
            s(&cur, "state"),
            s(&cur, "where"),
            str_arr(&cur, "holders").join("、"),
            owner,
        ));
    }
    format!("【现有物品】\n{}\n\n", lines.join("\n"))
}

/// 单章增量更新：把现有表+本章正文给模型出受控补丁再合并。
/// CHG-008 T-003：附势力表（`facs`）与本章章号/故事日，模型补丁里的三类势力数据
/// 走 `apply_faction_patch` 同步并进人物表归属事件与势力表；本函数不落盘，
/// 势力表若被本补丁改过则以第四项 Some 回传（调用方决定何时 faction_save）。
/// CHG-012 T-002：同理物品账以第五项 Some 回传（调用方决定何时 items_save）。
#[allow(clippy::too_many_arguments)]
pub fn cast_update_from_text(
    name: &str,
    base: &Value,
    text: &str,
    port: u16,
    model: &str,
    why: &str,
    facs: &Value,
    no: i64,
    day: i64,
    items: &Value,
    cast_fn: &Path,
) -> (bool, String, Value, Option<Value>, Option<Value>) {
    // CHG-033 REQ-005：势力去重提案未决→整次拒收（闸在归属写入函数本体，任何调用方都过闸）。
    if pending_load(cast_fn).is_some() {
        return (
            false,
            "势力去重确认还没处理，本次人物表更新未做：先处理去重确认再读章".to_string(),
            base.clone(),
            None,
            None,
        );
    }
    let people_txt = _cast_people_ctx(base);
    let edges_txt = _cast_edges_ctx(base);
    let faction_block = _faction_ctx(facs);
    let items_block = _items_ctx(items, no, day);
    let body: String = text.chars().take(16000).collect();
    let mut prompt = CAST_UPDATE_PROMPT
        .replace("__FNAME__", name)
        .replace("__WHY__", why)
        .replace("__PEOPLE__", &people_txt)
        .replace("__EDGES__", &edges_txt)
        .replace("__FACTIONS_BLOCK__", &faction_block)
        .replace("__ITEMS_BLOCK__", &items_block)
        .replace("__TEXT__", &body);
    prompt.push_str(&format!("\n{REL_PRIMARY_RULES}"));
    let r = match novel::chat_opt(
        port,
        &prompt,
        CAST_SYS,
        16384,
        0.1,
        model,
        semantic_opts_think(),
    ) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("人物表更新模型调用失败：{e}"),
                base.clone(),
                None,
                None,
            );
        }
    };
    let t = r.text.trim();
    let Some(patch) = _first_json_obj(t) else {
        return (
            false,
            format!(
                "人物表更新没按 JSON 回：{}",
                t.chars().take(60).collect::<String>()
            ),
            base.clone(),
            None,
            None,
        );
    };
    let (mut out, mut notes) = apply_cast_patch(base, &patch, text);
    let mut facs_out = facs.clone();
    let mut items_out = items.clone();
    let touched = patch
        .get("归属变更")
        .or_else(|| patch.get("新增势力"))
        .or_else(|| patch.get("新增势力关系"))
        .is_some();
    let mut fpatched: Option<Value> = None;
    if touched {
        let fw = apply_faction_patch(&mut out, &mut facs_out, &patch, text, no, day);
        notes.extend(fw);
        // CHG-008 T-004 遗留小修：键存在≠表被改——模型按提示词原样回传空数组时
        // 势力表纹丝未动，绝不回传 Some（否则无势力书每写一章都落一个空势力表文件）。
        if facs_out != *facs {
            fpatched = Some(facs_out.clone());
        }
    }
    // CHG-012 T-002：物品受控补丁（新增物品整行＋入册事件、已有物品事件追加）；
    // 键存在≠账被改——空数组回传时账纹丝不动，绝不回传 Some（无物品书每写一章都落空账文件）。
    let ipatched = patch
        .get("新增物品")
        .or_else(|| patch.get("物品事件"))
        .is_some();
    let mut ipatched_out: Option<Value> = None;
    if ipatched {
        let iw = apply_items_patch(&mut items_out, base, &facs_out, &patch, text, no, day);
        notes.extend(iw);
        if items_out != *items {
            ipatched_out = Some(items_out);
        }
    }
    let msg = if notes.is_empty() {
        "人物表：本章没有需要更新的内容".to_string()
    } else {
        format!("人物表补丁：{}", notes.join("；"))
    };
    (true, msg, out, fpatched, ipatched_out)
}

/// 用人物状态卡把人物表里空着的性别补齐（只补空，不覆盖）。
pub fn fill_sex_from_card(cast: &Value, card_txt: &str) -> Value {
    let mut blocks: Vec<(String, String)> = Vec::new();
    for l in card_txt.lines() {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("## ") {
            blocks.push((rest.trim().to_string(), String::new()));
        } else if let Some(cur) = blocks.last_mut() {
            if let Some(g) = t.strip_prefix("- 性别：") {
                cur.1 = g.trim().to_string();
            }
        }
    }
    if blocks.is_empty() {
        return cast.clone();
    }
    let mut people: Vec<Value> = arr(cast, "people").to_vec();
    let mut changed = false;
    for p in people.iter_mut() {
        if !s(p, "sex").trim().is_empty() {
            continue;
        }
        let nm = cast_short(&s(p, "name"), 12);
        let mut names = vec![nm];
        for al in str_arr(p, "aliases") {
            names.push(cast_short(&al, 12));
        }
        if let Some((_, g)) = blocks
            .iter()
            .find(|(t, _)| names.iter().any(|x| cast_short(t, 12) == *x))
        {
            let g2 = norm_sex(g);
            if !g2.is_empty() {
                p["sex"] = json!(g2);
                changed = true;
            }
        }
    }
    if !changed {
        return cast.clone();
    }
    let mut out = cast.as_object().cloned().unwrap_or_default();
    out.insert("people".into(), Value::Array(people));
    Value::Object(out)
}

pub(super) fn tchar_take(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub(super) const PROFILE_FILL_Q: &str = "下面是一个小说人物表里缺少年龄或性别的角色，以及本书的人物状态卡和续写蓝图。\n\
任务：根据这些资料，推断每个角色在**原书出场时**的性别和年龄；只补缺的，不要改已有值的角色。\n\
规则：\n\
1. 性别写「男」或「女」；原文/资料没直说时按称呼、代词、身份、亲属关系推断，完全无依据写「不详」。\n\
2. 年龄：资料里明确写出某人几岁（如「她 12 岁」「年方二十」）时必须照抄那个精确值（写「12 岁」），不许改成区间或约数；没有明确数字时才按辈分、亲属关系、学校/工作阶段、时间跨度推断，写约数/范围（如「约30岁」「16-18岁」）；不要编造精确事实，完全无依据写「不详」。\n\
3. 优先参考人物状态卡和续写蓝图里写到的年龄、辈分、人物成长时间线；蓝图里的年龄可与原书出场年龄对应推回。\n\
4. 只输出 JSON 数组，第一个字符就是 [，不要解释，不要写 JSON 以外的字：\n\
[{\"姓名\":\"标准名\",\"性别\":\"男|女\",\"年龄\":\"约30岁/16-18岁/不详\"}]\n\n\
【缺档案角色】\n__PEOPLE__\n\n【人物状态卡】\n__CARD__\n\n【续写蓝图】\n__BP__";

pub(super) const PROFILE_RECHECK_Q: &str = "下面这些角色在人物表里的年龄是**推断值或约数**（不是原文明写）。\n\
任务：只在【人物状态卡】【续写蓝图】或【原书含年龄字面的原句】里**明确写出**该角色出场时的精确年龄时，才输出那个精确值；资料没明写就**不要输出这个角色**。\n\
规则：\n\
1. 年龄写成一个精确值（如「12 岁」）；禁止输出区间、范围、约数，禁止带「约」「左右」「上下」「十几」这类词。\n\
2. 表里已标原文明写的角色一律不要输出（下面的候选都是推断值）；不许改姓名/性别/身份，不许编造资料里没有的年龄。\n\
3. 每条必须给「依据」：从资料里**逐字抄**出含该年龄数字的那一句（8～60 字），程序会逐字比对，抄不出原话这条作废。\n\
4. 原句块里的年龄归属由你判断；只输出你能确定属于该角色的明写精确值，依据逐字抄自原句块或卡/蓝图。\n\
5. 只输出 JSON 数组，第一个字符就是 [，不要解释，不要写 JSON 以外的字：\n\
[{\"姓名\":\"标准名\",\"年龄\":\"12岁\",\"依据\":\"逐字原话\"}]\n\
没有可纠正的就输出 []。\n\n\
【待复核角色】\n__PEOPLE__\n\n【人物状态卡】\n__CARD__\n\n【续写蓝图】\n__BP__\n\n\
【原书含年龄字面的原句（程序机械定位，年龄属于谁由你判断）】\n__SRC__";

pub(super) fn clean_profile_age(raw: &str) -> String {
    let x = raw.trim();
    if x.is_empty() || matches!(x, "不详" | "未知" | "不明" | "?" | "？") {
        return String::new();
    }
    if let Some(inner) = x.strip_prefix("不详（").and_then(|z| z.strip_suffix('）')) {
        let head = inner.split(['，', ',']).next().unwrap_or("").trim();
        return if head.contains('岁') {
            cast_short(head, 16)
        } else {
            String::new()
        };
    }
    let y = x.split('（').next().unwrap_or(x).trim();
    if y.is_empty() || matches!(y, "不详" | "未知" | "不明") {
        return String::new();
    }
    cast_short(y, 16)
}

/// 用人物状态卡 + 续写蓝图补齐人物表档案：先按原「只补空」流程补空缺，再对表里的推断值/约数做复核。
/// 复核只在资料逐字写明精确年龄时才改，且不动已标原文明写的值；复核失败不影响已完成的补空结果。
pub fn novel_cast_fill_profiles(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let (ok, msg) = fill_blank_profiles(novel_root, style_root, name, port, model, progress);
    if !ok {
        return (false, msg);
    }
    let (rc_notes, rc_fail) =
        recheck_inferred_ages(novel_root, style_root, name, port, model, progress);
    if rc_notes.is_empty() && rc_fail.is_none() {
        return (true, msg);
    }
    let mut parts: Vec<String> = Vec::new();
    if !msg.is_empty() {
        parts.push(msg);
    }
    if !rc_notes.is_empty() {
        parts.push(format!(
            "年龄复核：{}",
            rc_notes
                .iter()
                .take(12)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        ));
    }
    if let Some(f) = rc_fail {
        parts.push(f);
    }
    (true, parts.join("；"))
}

/// 复核表里「来源非明写或本身是约数」的年龄：资料逐字写明精确值才改成精确值并重钉锚点。
/// 返回（改动人说明，失败原因）；没有候选或资料皆空时不发模型请求，没改动时不写盘。
fn recheck_inferred_ages(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (Vec<String>, Option<String>) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (Vec::new(), None);
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (Vec::new(), None);
    };
    let cands: Vec<Value> = arr(&cast, "people")
        .iter()
        .filter(|p| {
            let nm = s(p, "name").trim().to_string();
            let ag = s(p, "age").trim().to_string();
            !nm.is_empty()
                && !ag.is_empty()
                && (s(p, "age_src") != AGE_SRC_EXPLICIT || cast_age_is_approx(&ag))
        })
        .take(20)
        .cloned()
        .collect();
    let d = novel::book_dir(novel_root, name);
    let card_txt = novel::read(&d.join("人物状态.md"));
    let bp_txt = novel::read(&d.join("续写蓝图.md"));
    // 原书 txt：照 scan 的 ≤40M 字符上限口径读（超限截断，读不到当空），机械定位含年龄字面的原句。
    let src_txt = novel::read_text_file(&a, 40_000_000)
        .map(|x| x.0)
        .unwrap_or_default();
    let mut snames: Vec<String> = Vec::new();
    for p in &cands {
        let nm = s(p, "name").trim().to_string();
        if !nm.is_empty() {
            snames.push(nm);
        }
        snames.extend(
            str_arr(p, "aliases")
                .into_iter()
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty()),
        );
    }
    let src_ctx = locate_age_sentences(&src_txt, &snames, 4000).join("\n");
    if cands.is_empty()
        || (card_txt.trim().is_empty() && bp_txt.trim().is_empty() && src_ctx.trim().is_empty())
    {
        return (Vec::new(), None);
    }
    let people_ctx = cands
        .iter()
        .map(|p| {
            let al = str_arr(p, "aliases").join("、");
            format!(
                "{}｜表里现值：{}（推断值）｜别称：{}",
                s(p, "name"),
                s(p, "age").trim(),
                if al.is_empty() { "（无）" } else { &al }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let q = recheck_build_q(
        &people_ctx,
        &tchar_take(&card_txt, 7000),
        &tchar_take(&bp_txt, 7000),
        &src_ctx,
    );
    // 依据逐字校验用的原书归一化文本只算一次，避免每人一遍全量归一化。
    let src_norm = _cue_quote_norm(&src_txt);
    progress(
        "人物表：正在按人物状态卡、续写蓝图和原书定位句复核推断年龄…",
        0.7,
    );
    // 解析空或模型调用失败都算一轮不合格，最多重试到 3 次；3 次仍不行才放弃并汇报原因。
    let mut items: Vec<Value> = Vec::new();
    let mut last_reason = String::new();
    let mut last_snip = String::new();
    let mut parsed = false;
    for turn in 0..3 {
        let qq = if turn == 0 {
            q.clone()
        } else {
            format!(
                "{q}\n\n【上次输出不合格：{last_reason}。上次输出前200字：{}】请重新只输出 JSON 数组，第一个字符必须是 [",
                tchar_take(&last_snip, 200)
            )
        };
        let r = match novel::chat_opt(port, &qq, CAST_SYS, 16384, 0.1, model, semantic_opts()) {
            Ok(r) => r,
            Err(e) => {
                last_reason = "模型调用失败".to_string();
                last_snip = e.to_string();
                continue;
            }
        };
        last_snip = r.text.trim().to_string();
        match recheck_parse(&r.text) {
            Ok(v) => {
                items = v;
                parsed = true;
                break;
            }
            Err(reason) => last_reason = reason,
        }
    }
    if !parsed {
        return (
            Vec::new(),
            Some(format!(
                "年龄复核 3 次仍不合格（{last_reason}）：{}",
                tchar_take(&last_snip, 60)
            )),
        );
    }
    let before = cast.clone();
    let mut notes: Vec<String> = Vec::new();
    let Some(ppl) = cast.get_mut("people").and_then(Value::as_array_mut) else {
        return (Vec::new(), None);
    };
    for it in items {
        let nm0 = cast_short(&s(&it, "姓名"), 12);
        if nm0.is_empty() {
            continue;
        }
        let Some(p) = ppl.iter_mut().find(|p| {
            let pn = cast_short(&s(p, "name"), 12);
            pn == nm0
                || str_arr(p, "aliases")
                    .iter()
                    .any(|x| cast_short(x, 12) == nm0)
        }) else {
            continue;
        };
        let cur = s(p, "age").trim().to_string();
        if cur.is_empty() {
            continue;
        }
        // 已经是原文明写的精确值：一律不动，即使模型报了别的
        if s(p, "age_src") == AGE_SRC_EXPLICIT && !cast_age_is_approx(&cur) {
            continue;
        }
        let new_age = clean_profile_age(&s(&it, "年龄"));
        if new_age.is_empty() || cast_age_is_approx(&new_age) || new_age == cur {
            continue;
        }
        let why = s(&it, "依据").trim().to_string();
        let why_in_src = !src_norm.is_empty() && src_norm.contains(&_cue_quote_norm(&why));
        if why.is_empty()
            || (!_cast_cue_ok(&card_txt, &why) && !_cast_cue_ok(&bp_txt, &why) && !why_in_src)
        {
            continue;
        }
        let want = cast_age_value_num(&new_age);
        let said = cast_age_digit_before_sui(&why);
        if want.is_none() || said.is_none() || want != said {
            continue;
        }
        let cn = s(p, "name");
        p["age"] = json!(new_age);
        p["age_src"] = json!(AGE_SRC_EXPLICIT);
        p["age_base"] = json!(new_age);
        let mut cs = str_arr(p, "cues");
        if !cs.iter().any(|x| x == &why) && cs.len() < 5 {
            cs.push(why.clone());
            p["cues"] = json!(cs);
        }
        notes.push(format!("{cn} {cur}→{new_age}（资料明写）"));
    }
    if notes.is_empty() {
        return (Vec::new(), None);
    }
    if let Some((day, cno)) = cast_story_clock(novel_root, name) {
        cast_age_repin_changed(&before, &mut cast, day, cno);
        let _ = cast_age_advance(&mut cast, day, cno);
    }
    canon_edge_endpoints(&mut cast);
    if let Err(e) = save(style_root, &a, &cast) {
        return (notes, Some(format!("年龄复核写盘失败：{e}")));
    }
    (notes, None)
}

/// 年龄复核的对外入口：写章后对账链在年龄推进之后调用；返回（改动人说明，失败原因）。
pub fn novel_cast_recheck_ages(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (Vec<String>, Option<String>) {
    recheck_inferred_ages(novel_root, style_root, name, port, model, progress)
}

/// 复核提示词组装（纯函数）：把四块资料灌进 PROFILE_RECHECK_Q 的占位符。
pub(super) fn recheck_build_q(people: &str, card: &str, bp: &str, src: &str) -> String {
    PROFILE_RECHECK_Q
        .replace("__PEOPLE__", people)
        .replace("__CARD__", card)
        .replace("__BP__", bp)
        .replace("__SRC__", src)
}

/// 复核模型输出解析（纯函数）：剥围栏取 JSON 数组；一个对象都解析不出即不合格，固定原因「没按 JSON 回」。
pub(super) fn recheck_parse(out: &str) -> Result<Vec<Value>, String> {
    let items = json_objs(out);
    if items.is_empty() {
        return Err("没按 JSON 回".to_string());
    }
    Ok(items)
}

/// 原书 txt 机械定位年龄句（纯函数）：按 。！？…\\n 切句，留「逐字含 names 任一且含明写年龄数字」的句子；
/// 去重后按顺序取，总字数≤cap_chars。年龄归属谁由模型判断，这里只做机械筛选。
pub(super) fn locate_age_sentences(txt: &str, names: &[String], cap_chars: usize) -> Vec<String> {
    let names: Vec<&str> = names
        .iter()
        .map(|x| x.trim())
        .filter(|x| !x.is_empty())
        .collect();
    let mut out: Vec<String> = Vec::new();
    if names.is_empty() {
        return out;
    }
    let mut seen: HashSet<String> = HashSet::new();
    let mut total = 0usize;
    let mut seg = String::new();
    let mut flush = |seg: &mut String, out: &mut Vec<String>, total: &mut usize| {
        let t = seg.trim().to_string();
        seg.clear();
        if t.is_empty() || !names.iter().any(|n| t.contains(n)) {
            return;
        }
        if cast_age_digit_before_sui(&t).is_none() {
            return;
        }
        if !seen.insert(t.clone()) {
            return;
        }
        let len = t.chars().count();
        if *total + len > cap_chars {
            return;
        }
        *total += len;
        out.push(t);
    };
    for ch in txt.chars() {
        if matches!(ch, '。' | '！' | '？' | '…' | '\n') {
            flush(&mut seg, &mut out, &mut total);
        } else {
            seg.push(ch);
        }
    }
    flush(&mut seg, &mut out, &mut total);
    out
}

/// 用人物状态卡 + 续写蓝图让模型补齐人物表里空着的性别/年龄（只补空，不覆盖）。
fn fill_blank_profiles(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》这本书，人物表没处补档案"));
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (true, String::new());
    };
    // 收口：先用逐字依据里的明确「N 岁」校正区间，再按时间线给缺锚点的人打锚并推算（时间线空则不推）。
    let snap = cast.clone();
    let fix_notes = cast_age_correct_from_cues(&mut cast);
    if let Some((day, cno)) = cast_story_clock(novel_root, name) {
        let _ = cast_age_advance(&mut cast, day, cno);
    }
    canon_edge_endpoints(&mut cast);
    if cast != snap {
        let _ = save(style_root, &a, &cast);
    }
    let missing: Vec<Value> = arr(&cast, "people")
        .iter()
        .filter(|p| {
            let nm = s(p, "name");
            !nm.trim().is_empty()
                && (norm_sex(&s(p, "sex")).is_empty() || s(p, "age").trim().is_empty())
        })
        .cloned()
        .collect();
    if missing.is_empty() {
        return (
            true,
            if fix_notes.is_empty() {
                String::new()
            } else {
                format!(
                    "年龄校正：{}",
                    fix_notes
                        .iter()
                        .take(8)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("；")
                )
            },
        );
    }
    let d = novel::book_dir(novel_root, name);
    let card_txt = novel::read(&d.join("人物状态.md"));
    let bp_txt = novel::read(&d.join("续写蓝图.md"));
    if card_txt.trim().is_empty() && bp_txt.trim().is_empty() {
        return (true, String::new());
    }
    let people_ctx = missing
        .iter()
        .map(|p| {
            let sx = s(p, "sex").trim().to_string();
            let ag = s(p, "age").trim().to_string();
            format!(
                "{}｜现状性别：{}｜现状年龄：{}｜身份：{}｜别称：{}",
                s(p, "name"),
                if sx.is_empty() { "空".to_string() } else { sx },
                if ag.is_empty() { "空".to_string() } else { ag },
                s(p, "kind"),
                str_arr(p, "aliases").join("、")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let q = PROFILE_FILL_Q
        .replace("__PEOPLE__", &people_ctx)
        .replace("__CARD__", &tchar_take(&card_txt, 7000))
        .replace("__BP__", &tchar_take(&bp_txt, 7000));
    progress("人物表：正在按人物状态卡和续写蓝图补全年龄/性别…", 0.5);
    let r = match novel::chat_opt(port, &q, CAST_SYS, 16384, 0.1, model, semantic_opts()) {
        Ok(r) => r,
        Err(e) => return (false, format!("补全年龄/性别模型调用失败：{e}")),
    };
    let items = json_objs(&r.text);
    if items.is_empty() {
        return (
            false,
            format!(
                "补全年龄/性别没按 JSON 回：{}",
                r.text.trim().chars().take(60).collect::<String>()
            ),
        );
    }
    let mut notes: Vec<String> = Vec::new();
    let Some(ppl) = cast.get_mut("people").and_then(Value::as_array_mut) else {
        return (true, String::new());
    };
    for it in items {
        let raw_nm = s(&it, "姓名");
        let nm0 = cast_short(&raw_nm, 12);
        if nm0.is_empty() {
            continue;
        }
        let Some(p) = ppl.iter_mut().find(|p| {
            let pn = cast_short(&s(p, "name"), 12);
            pn == nm0
                || str_arr(p, "aliases")
                    .iter()
                    .any(|x| cast_short(x, 12) == nm0)
        }) else {
            continue;
        };
        let mut bits: Vec<String> = Vec::new();
        let sx = norm_sex(&s(&it, "性别"));
        if !sx.is_empty() && norm_sex(&s(p, "sex")).is_empty() {
            p["sex"] = json!(sx);
            bits.push(format!("性别={sx}"));
        }
        let age = clean_profile_age(&s(&it, "年龄"));
        if !age.is_empty() && s(p, "age").trim().is_empty() {
            let cues: Vec<String> = str_arr(p, "cues");
            p["age"] = json!(age);
            p["age_src"] = json!(cast_age_src_of(&age, &cues));
            if s(p, "age_base").trim().is_empty() {
                p["age_base"] = json!(age);
            }
            bits.push(format!("年龄={age}"));
        }
        if !bits.is_empty() {
            notes.push(format!("{}（{}）", s(p, "name"), bits.join("，")));
        }
    }
    if notes.is_empty() {
        return (
            true,
            if fix_notes.is_empty() {
                String::new()
            } else {
                format!(
                    "年龄校正：{}",
                    fix_notes
                        .iter()
                        .take(8)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("；")
                )
            },
        );
    }
    canon_edge_endpoints(&mut cast);
    if let Err(e) = save(style_root, &a, &cast) {
        return (false, format!("补全档案写盘失败：{e}"));
    }
    progress("人物表：年龄/性别档案已保存", 1.0);
    let msg = format!(
        "补全年龄/性别：{}{}{}",
        notes
            .iter()
            .take(16)
            .cloned()
            .collect::<Vec<_>>()
            .join("；"),
        if fix_notes.is_empty() { "" } else { "；" },
        fix_notes
            .iter()
            .take(8)
            .cloned()
            .collect::<Vec<_>>()
            .join("；")
    );
    (true, msg)
}

/// 新补进人物表的人从人物状态卡补全档案：性别 / 年龄 / 身份 / 缺的别称（只补空的，不覆盖已有）。
pub fn fill_profile_from_card(cast: &Value, card_txt: &str) -> (Vec<String>, Value) {
    let mut blocks: Vec<(String, String, String, String)> = Vec::new();
    for l in card_txt.lines() {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("## ") {
            blocks.push((
                rest.trim().to_string(),
                String::new(),
                String::new(),
                String::new(),
            ));
        } else if let Some(cur) = blocks.last_mut() {
            if let Some(v) = t.strip_prefix("- 性别：") {
                cur.1 = v.trim().to_string();
            } else if let Some(v) = t.strip_prefix("- 年龄：") {
                cur.2 = v.trim().to_string();
            } else if let Some(v) = t.strip_prefix("- 身份：") {
                cur.3 = v.trim().to_string();
            }
        }
    }
    if blocks.is_empty() {
        return (Vec::new(), cast.clone());
    }
    let clean_age = |raw: &str| -> String {
        let x = raw.trim();
        if x.is_empty() {
            return String::new();
        }
        if let Some(inner) = x.strip_prefix("不详（").and_then(|z| z.strip_suffix('）')) {
            let head = inner.split(['，', ',']).next().unwrap_or("").trim();
            return if head.contains('岁') {
                head.to_string()
            } else {
                "不详".to_string()
            };
        }
        if let Some(inner) = x.strip_prefix("约").and_then(|z| z.split('（').next()) {
            let v = format!("约{}", inner.trim());
            return cast_short(&v, 16);
        }
        cast_short(x.split('（').next().unwrap_or(x).trim(), 16)
    };
    let mut notes: Vec<String> = Vec::new();
    let mut out = cast.clone();
    let Some(ppl) = out.get_mut("people").and_then(Value::as_array_mut) else {
        return (notes, cast.clone());
    };
    for p in ppl.iter_mut() {
        if !p.is_object() {
            continue;
        }
        let nm = cast_short(&s(p, "name"), 12);
        let mut names = vec![nm.clone()];
        for al in str_arr(p, "aliases") {
            let a = cast_short(&al, 12);
            if !a.is_empty() {
                names.push(a);
            }
        }
        let Some((_ft, _, fage, fident)) = blocks
            .iter()
            .find(|(t, _, _, _)| names.iter().any(|x| cast_short(t, 12) == *x))
        else {
            continue;
        };
        let mut changed = false;
        if s(p, "sex").trim().is_empty() {
            if let Some((_, g, _, _)) = blocks.iter().find(|(t, g, _, _)| {
                names.iter().any(|x| cast_short(t, 12) == *x) && !norm_sex(g).is_empty()
            }) {
                p["sex"] = json!(norm_sex(g));
                changed = true;
            }
        }
        let age = clean_age(fage);
        if s(p, "age").trim().is_empty() && !age.is_empty() {
            let cues: Vec<String> = str_arr(p, "cues");
            p["age"] = json!(age);
            p["age_src"] = json!(cast_age_src_of(&age, &cues));
            if s(p, "age_base").trim().is_empty() {
                p["age_base"] = json!(age);
            }
            changed = true;
        }
        let kinds_now = str_arr(p, "kinds");
        if kinds_now.is_empty() && !fident.trim().is_empty() {
            let ks: Vec<String> = fident
                .split(['、', '，', ',', '；', ';', '/'])
                .map(|x| cast_short(x.trim(), 12))
                .filter(|x| !x.is_empty())
                .take(4)
                .collect();
            if !ks.is_empty() {
                p["kinds"] = json!(ks);
                p["kind"] = json!(ks[0]);
                changed = true;
            }
        }
        if changed {
            notes.push(format!("从人物状态卡补全 {} 的档案", nm));
        }
    }
    let _ = &mut out;
    (notes, out)
}

#[cfg(test)]
mod qck260_tests {
    use super::*;

    #[test]
    fn qck260_recheck_parse_ok_and_err() {
        let ok =
            recheck_parse("[{\"姓名\":\"人物甲\",\"年龄\":\"12岁\",\"依据\":\"人物甲今年12岁\"}]");
        assert!(ok.is_ok());
        assert_eq!(ok.unwrap().len(), 1);
        let e = recheck_parse("抱歉，我看不出这些人的年龄。");
        assert!(e.is_err() && e.unwrap_err().contains("没按 JSON"));
        assert!(recheck_parse("").is_err());
    }

    #[test]
    fn qck260_locate_age_sentences_filters_and_caps() {
        let txt = "人物甲今年12岁。今天天气好。人物乙年方二十。人物甲今年12岁。";
        let got = locate_age_sentences(txt, &["人物甲".to_string()], 4000);
        assert_eq!(got, vec!["人物甲今年12岁".to_string()]);
        let both = locate_age_sentences(txt, &["人物甲".to_string(), "人物乙".to_string()], 4000);
        assert_eq!(both.len(), 2);
        let capped = locate_age_sentences(txt, &["人物甲".to_string(), "人物乙".to_string()], 9);
        assert_eq!(capped.len(), 1);
        assert!(locate_age_sentences(txt, &[], 4000).is_empty());
    }

    #[test]
    fn qck260_recheck_q_src_placeholder_wired() {
        assert!(PROFILE_RECHECK_Q.contains("__SRC__"));
        assert!(PROFILE_RECHECK_Q.contains("原句块里的年龄归属由你判断"));
        let q = recheck_build_q("人", "卡", "图", "句");
        assert!(!q.contains("__SRC__") && !q.contains("__PEOPLE__") && q.contains("句"));
        let src = include_str!("update.rs");
        assert!(src.contains(".replace(\"__SRC__\""));
    }

    #[test]
    fn qck260_call_sites_wired() {
        assert!(include_str!("reconcile.rs").contains("novel_cast_recheck_ages("));
        assert!(
            include_str!("../novel/n08/with_cast_in_import.rs").contains("cast_age_sync_book(")
        );
        assert!(
            include_str!("../novel/n06/novel_archive_path.rs").contains("cast_chapter_story_day(")
        );
        assert!(include_str!("prompt_graph.rs").contains("cast_chapter_story_day("));
    }

    /// CHG-033 REQ-005：去重提案未决→cast_update_from_text 整次拒收（原样回传、
    /// 不碰模型）；提案清了→过闸（port=1 没服务只报模型调用失败＝闸不是死锁）。
    #[test]
    fn 势力去重pending增量拒收与放行() {
        let d = std::env::temp_dir().join(format!("chg033-upd-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let fp = d.join("表一.json");
        let base = json!({"kind": "people", "book": "测试书甲", "people": [{"name": "人物甲", "aliases": [], "kinds": []}], "edges": []});
        pretty_write(&fp, &base).unwrap();
        let g = [crate::cast::DedupGroup {
            std: "势力甲".into(),
            merged: vec!["势力乙".into()],
            why: "夹具".into(),
        }];
        crate::cast::pending_write(&fp, &g, None).unwrap();
        let (ok, msg, back, fpatch, ipatch) = cast_update_from_text(
            "测试书甲",
            &base,
            "正文一段。",
            1,
            "无服务",
            "测试",
            &json!({"factions": []}),
            1,
            0,
            &json!({}),
            &fp,
        );
        assert!(!ok, "pending 在时本该拒收");
        assert!(
            msg.contains("势力去重确认还没处理，本次人物表更新未做：先处理去重确认再读章"),
            "{msg}"
        );
        assert_eq!(back, base, "拒收必须原样回传");
        assert!(fpatch.is_none() && ipatch.is_none(), "拒收不带任何补丁");
        crate::cast::pending_clear(&fp).unwrap();
        let (ok2, msg2, _b2, _, _) = cast_update_from_text(
            "测试书甲",
            &base,
            "正文一段。",
            1,
            "无服务",
            "测试",
            &json!({"factions": []}),
            1,
            0,
            &json!({}),
            &fp,
        );
        assert!(!ok2);
        assert!(
            !msg2.contains("势力去重确认还没处理") && msg2.contains("模型调用失败"),
            "清提案后应过闸走到模型调用：{msg2}"
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}
