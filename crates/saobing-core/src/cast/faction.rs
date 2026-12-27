//! cast::faction —— 势力表存储与归属推导核心（CHG-008 T-001）
//!
//! 势力表是与人物表同 ckpt_key 配对的独立 JSON 文件，落在
//! `<人物表目录>/势力/<人物表文件名>`，文件内 `kind=="factions"` 作机械判别。
//! 归属不存"当前所属"派生字段，事件存人物行 `affil` 数组，展示/注入现场按故事日折叠推导。
use super::*;

// ---------------------------------------------------------------- 文件与骨架

/// 势力表文件路径：由人物表文件路径机械推导（同名、放"势力"子目录）。
pub fn faction_file(cast_fn: &Path) -> PathBuf {
    cast_fn
        .parent()
        .map(|p| p.join("势力").join(cast_fn.file_name().unwrap_or_default()))
        .unwrap_or_else(|| PathBuf::from("势力.json"))
}

/// 空表骨架（文件不存在时的回退值）。
pub fn faction_empty() -> Value {
    json!({
        "kind": "factions",
        "book": "",
        "key": "",
        "title": "",
        "ts": 0,
        "schema": 1,
        "factions": [],
        "fedges": [],
        "note": "",
    })
}

/// 读势力表：不存在→空表骨架；kind!="factions"（含人物表误传）→拒读，返回空表＋警告，
/// 绝不把人物表当势力表用。
pub fn faction_load(cast_fn: &Path) -> (Value, Vec<String>) {
    let fn_path = faction_file(cast_fn);
    let Some(v) = load_file(&fn_path) else {
        return (faction_empty(), Vec::new());
    };
    if s(&v, "kind") != "factions" {
        let w = format!(
            "势力表 {} 的 kind 不是 factions，已按空表拒读（不把人物表当势力表）",
            fn_path.display()
        );
        return (faction_empty(), vec![w]);
    }
    (v, Vec::new())
}

/// 写势力表：照 store.rs 惯例刷 book/key/title（能从对应人物表文件读到就同步）＋ts，
/// 补 kind/schema 后 pretty 落盘。
pub fn faction_save(cast_fn: &Path, facs: &Value) -> Result<PathBuf, String> {
    let mut m = facs.as_object().cloned().unwrap_or_default();
    if let Some(cast) = load_file(cast_fn) {
        for k in ["book", "key", "title"] {
            let v = s(&cast, k);
            if !v.is_empty() {
                m.insert(k.into(), json!(v));
            }
        }
    }
    m.insert("kind".into(), json!("factions"));
    if !m.contains_key("schema") {
        m.insert("schema".into(), json!(1));
    }
    m.insert("ts".into(), json!(now_ts()));
    let fn_path = faction_file(cast_fn);
    pretty_write(&fn_path, &Value::Object(m))?;
    Ok(fn_path)
}

// ---------------------------------------------------------------- 归一与链

/// 势力名归一表：标准名＋全部别称→标准名（照 `_cast_canon` 模式，先到先得）。
pub fn faction_canon(facs: &Value) -> HashMap<String, String> {
    let mut m: HashMap<String, String> = HashMap::new();
    for f in arr(facs, "factions") {
        let nm = s(f, "name");
        if nm.is_empty() {
            continue;
        }
        m.entry(nm.clone()).or_insert_with(|| nm.clone());
        for al in str_arr(f, "aliases") {
            if !al.is_empty() {
                m.entry(al).or_insert_with(|| nm.clone());
            }
        }
    }
    m
}

/// 沿 parent 上溯到顶，返回自下而上的标准名链（含自身）。
/// 成环或上级指向不存在的标准名→Err（调用方机械拒收，不改写数据）。
pub fn parent_chain(facs: &Value, name: &str) -> Result<Vec<String>, String> {
    let canon = faction_canon(facs);
    let std_name = canon
        .get(name)
        .cloned()
        .ok_or_else(|| format!("势力「{name}」不在势力表标准名/别称里，上级链无法推导"))?;
    let mut chain = vec![std_name.clone()];
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(std_name.clone());
    let mut cur = std_name;
    loop {
        let Some(row) = arr(facs, "factions").iter().find(|f| s(f, "name") == cur) else {
            return Err(format!("上级链中途找不到势力行「{cur}」"));
        };
        let parent_raw = s(row, "parent");
        if parent_raw.is_empty() {
            return Ok(chain);
        }
        let Some(parent) = canon.get(&parent_raw).cloned() else {
            return Err(format!(
                "势力「{cur}」的上级「{parent_raw}」不是表中标准名或别称，悬空拒收"
            ));
        };
        if !seen.insert(parent.clone()) {
            return Err(format!(
                "势力「{cur}」的上级「{parent}」已在链上，成环拒收：{}",
                chain.join("→")
            ));
        }
        chain.push(parent.clone());
        cur = parent;
    }
}

// ---------------------------------------------------------------- fedges 去重

/// fedges 判重：`rel＋无序{a,b}` 对照现有边；端点先过 canon 归一。
/// 返回既有边的下标（命中＝重复，调用方不重收）。
pub fn fedge_find(
    facs: &Value,
    canon: &HashMap<String, String>,
    a: &str,
    b: &str,
    rel: &str,
) -> Option<usize> {
    let na = canon.get(a).cloned().unwrap_or_else(|| a.to_string());
    let nb = canon.get(b).cloned().unwrap_or_else(|| b.to_string());
    for (i, e) in arr(facs, "fedges").iter().enumerate() {
        let ea = canon.get(&s(e, "a")).cloned().unwrap_or_else(|| s(e, "a"));
        let eb = canon.get(&s(e, "b")).cloned().unwrap_or_else(|| s(e, "b"));
        if s(e, "rel") == rel && ((ea == na && eb == nb) || (ea == nb && eb == na)) {
            return Some(i);
        }
    }
    None
}

// ---------------------------------------------------------------- cue 校验

/// 行级 cue 校验：src=="明写" 时逐条用 `_cast_cue_ok` 对原文核，
/// 任一对不上→src 降"推断"＋返回警告串；src=="手填"不校验；src 非"明写"原样通过。
pub fn check_row_cues(row: &mut Value, text: &str) -> Vec<String> {
    let mut warnings = Vec::new();
    if s(row, "src") != "明写" {
        return warnings;
    }
    let cues = str_arr(row, "cues");
    for c in cues {
        if c.is_empty() {
            continue;
        }
        if !_cast_cue_ok(text, &c) {
            warnings.push(format!(
                "依据「{}」在原文逐字找不到，来源由明写降为推断",
                cast_short(&c, 24)
            ));
        }
    }
    if !warnings.is_empty() {
        if let Some(o) = row.as_object_mut() {
            o.insert("src".into(), json!("推断"));
        }
    }
    warnings
}

// ---------------------------------------------------------------- 归属推导

/// 只读人物行 `affil` 事件数组（缺省→空）。
pub fn affil_events(rec: &Value) -> Vec<Value> {
    arr(rec, "affil").to_vec()
}

/// 事件排序键：day>0 优先按 (day,no)；day≤0 且有章号按 (章号) 排在有日事件之后；
/// 两者皆缺按数组原序垫底。
fn affil_sort_key(ev: &Value, idx: usize) -> (u8, i64, i64, usize) {
    let day = i64_of(ev, "day");
    let no = i64_of(ev, "no");
    if day > 0 {
        (0, day, no, idx)
    } else if no > 0 {
        (1, no, 0, idx)
    } else {
        (2, 0, 0, idx)
    }
}

/// 按 (day,no) 全序折叠归属事件到指定时点，返回所属标准名集合（插入序，可多个）。
pub fn affil_current(rec: &Value, day: i64, no: i64) -> Vec<String> {
    affil_current_with_warnings(rec, day, no).0
}

/// 同 [`affil_current`]，附带折叠警告（退出未匹配加入→忽略该事件＋记警告，不造归属）。
/// 只折叠排序键不晚于 (day,no) 前缀的事件（即"该时点及之前"）；时点本身缺日（day≤0）
/// 时按同一兜底口径比较：缺日有章号的看章号，全缺的看是否为垫底段。
pub fn affil_current_with_warnings(rec: &Value, day: i64, no: i64) -> (Vec<String>, Vec<String>) {
    let target = affil_sort_key(&json!({"day": day, "no": no}), 0);
    let mut evs: Vec<(u8, i64, i64, usize, Value)> = affil_events(rec)
        .into_iter()
        .enumerate()
        .map(|(i, ev)| {
            let (g, p, q, idx) = affil_sort_key(&ev, i);
            (g, p, q, idx, ev)
        })
        .collect();
    evs.sort_by_key(|(g, p, q, idx, _)| (*g, *p, *q, *idx));
    let mut member: Vec<String> = Vec::new();
    let mut warnings = Vec::new();
    for (g, p, q, _, ev) in evs {
        // 时点截断：排序键（不含原序位）晚于目标时点的事件不参与折叠
        if (g, p, q) > (target.0, target.1, target.2) {
            break;
        }
        let f = s(&ev, "f");
        if f.is_empty() {
            continue;
        }
        match s(&ev, "act").as_str() {
            "加入" => {
                if !member.contains(&f) {
                    member.push(f);
                }
            }
            "退出" => {
                if let Some(pos) = member.iter().position(|x| *x == f) {
                    member.remove(pos);
                } else {
                    warnings.push(format!("势力「{f}」的退出事件未匹配到加入，已忽略"));
                }
            }
            other => {
                if !other.is_empty() {
                    warnings.push(format!("归属事件动作「{other}」不是加入/退出，已忽略"));
                }
            }
        }
    }
    (member, warnings)
}

// ------------------------------------------ CHG-008 T-002：模型输出 → 势力表（纯函数）

/// 是否"已建过"：factions 非空或 note 非空（QCK-298 first-version-wins 语义；
/// 空表＋空 note＝没建过，删文件/重新提取才会重扫）。
pub fn faction_built(facs: &Value) -> bool {
    !arr(facs, "factions").is_empty() || !s(facs, "note").trim().is_empty()
}

/// 模型输出文本提单个 JSON 对象（照 cast 内部 `_first_json_obj` 容错口径）。
pub fn faction_model_json(text: &str) -> Option<Value> {
    super::update::_first_json_obj(text)
}

/// 模型字段形状容错：数组取字符串项，字符串按常见分隔符机械拆，其它形状给空。
fn faction_str_list(row: &Value, key: &str) -> Vec<String> {
    match row.get(key) {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(Value::as_str)
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        Some(Value::String(t)) => t
            .split(['、', '，', ',', '；', ';', '｜', '/', '／', '\n'])
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

/// 出现次数机械落数：模型报了正数用报的，没报按本行 cue 数。
fn faction_n_of(row: &Value, cue_n: i64) -> i64 {
    let m = i64_of(row, "出现次数").max(i64_of(row, "n"));
    if m > 0 { m } else { cue_n }
}

/// 章号机械取数：整数直接用，字符串滤出数字位再 parse，取不到给 0。
fn faction_no_of(row: &Value) -> i64 {
    let n = i64_of(row, "章号");
    if n > 0 {
        return n;
    }
    let t: String = s(row, "章号")
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    t.parse::<i64>().unwrap_or(0)
}

/// 同名/同标准名势力行合并：先到先得为主行，别称、cue、计数并集，任一明写则明写。
pub(crate) fn merge_faction_row(base: &mut Value, add: &Value) {
    base["n"] = json!(i64_of(base, "n") + i64_of(add, "n"));
    let mut als = str_arr(base, "aliases");
    for a in str_arr(add, "aliases") {
        if !als.contains(&a) && als.len() < 8 {
            als.push(a);
        }
    }
    base["aliases"] = json!(als);
    let mut cs = str_arr(base, "cues");
    for c in str_arr(add, "cues") {
        if !cs.contains(&c) && cs.len() < 3 {
            cs.push(c);
        }
    }
    base["cues"] = json!(cs);
    if s(add, "src") == "明写" {
        base["src"] = json!("明写");
    }
    for k in ["type", "parent", "desc"] {
        if s(base, k).trim().is_empty() && !s(add, k).trim().is_empty() {
            base[k] = add[k].clone();
        }
    }
}

/// 分批模型输出的整本累积合并（acc 键：有势力结构/势力/初始归属/势力关系/说明）。
/// "有"粘住不回落；说明按段去重拼接；非对象条目丢弃不炸。
pub fn faction_merge_chunk(acc: &mut Value, got: &Value) {
    if !got.is_object() {
        return;
    }
    if s(got, "有势力结构").trim() == "有" {
        if let Some(o) = acc.as_object_mut() {
            o.insert("有势力结构".into(), json!("有"));
        }
    }
    for k in ["势力", "初始归属", "势力关系"] {
        let Some(dst) = acc.get_mut(k).and_then(Value::as_array_mut) else {
            continue;
        };
        for item in arr(got, k) {
            if item.is_object() {
                dst.push(item.clone());
            }
        }
    }
    let why = s(got, "说明").trim().to_string();
    if !why.is_empty() {
        let cur = s(acc, "说明");
        let hit = why
            .split('；')
            .any(|p| !p.trim().is_empty() && cur.split('；').any(|q| q.trim() == p.trim()));
        if !hit {
            if let Some(o) = acc.as_object_mut() {
                let merged = if cur.is_empty() {
                    why
                } else {
                    format!("{cur}；{why}")
                };
                o.insert("说明".into(), json!(merged));
            }
        }
    }
}

/// 模型整本累积 JSON → 势力表（纯函数，不碰模型与文件系统）。
/// "无势力结构"（含缺字段/坏形状）→ 空表＋note；"有" → 建表：
/// 势力名过 faction_canon 归一合行；上级过 parent_chain，环/悬空机械拒收（parent 置空＋警告）；
/// fedges 端点归一＋rel 无序对判重；cue 过 check_row_cues 对原文核，对不上降推断。
/// 返回（势力表，警告清单）；任何行级问题只记警告跳过，绝不 panic。
pub fn faction_table_from_model(model: &Value, text: &str) -> (Value, Vec<String>) {
    let mut warnings = Vec::new();
    let mut facs = faction_empty();
    if !model.is_object() || s(model, "有势力结构").trim() != "有" {
        let why = s(model, "说明").trim().to_string();
        let why = if why.is_empty() {
            "模型没给说明".to_string()
        } else {
            why
        };
        facs["note"] = json!(format!("未检出势力结构：{why}"));
        return (facs, warnings);
    }
    // 一、势力行收集（同名先并）
    let mut rows: Vec<Value> = Vec::new();
    for r in arr(model, "势力") {
        if !r.is_object() {
            warnings.push("势力行不是对象，已跳过".to_string());
            continue;
        }
        let nm = cast_short(s(r, "名称").trim(), 20);
        if nm.is_empty() {
            warnings.push("势力行没给名称，已跳过".to_string());
            continue;
        }
        let cue = s(r, "原文").trim().to_string();
        let mut row = json!({
            "name": nm,
            "aliases": faction_str_list(r, "别称"),
            "type": cast_short(s(r, "类型").trim(), 12),
            "parent": s(r, "上级").trim(),
            "desc": s(r, "描述").trim(),
            "n": faction_n_of(r, if cue.is_empty() { 0 } else { 1 }),
            "cues": if cue.is_empty() { json!([]) } else { json!([cue]) },
            "src": if cue.is_empty() { "推断" } else { "明写" },
        });
        warnings.extend(check_row_cues(&mut row, text));
        match rows.iter_mut().find(|x| s(x, "name") == nm) {
            Some(base) => merge_faction_row(base, &row),
            None => rows.push(row),
        }
    }
    // 二、别称→标准名机械并行的行（A 是 B 的别称则并成一行）
    let canon0 = faction_canon(&json!({ "factions": rows.clone() }));
    let mut merged: Vec<Value> = Vec::new();
    for row in rows {
        let nm = s(&row, "name");
        let std = canon0.get(&nm).cloned().unwrap_or(nm);
        match merged.iter_mut().find(|x| s(x, "name") == std) {
            Some(base) => merge_faction_row(base, &row),
            None => {
                let mut r2 = row;
                r2["name"] = json!(std);
                merged.push(r2);
            }
        }
    }
    facs["factions"] = json!(merged);
    // 三、上级链机械拒收：环/悬空→parent 置空＋警告，循环到稳定（一次拒收破一环）
    loop {
        let mut changed = false;
        let n = arr(&facs, "factions").len();
        for i in 0..n {
            let row = &facs["factions"][i];
            let nm = s(row, "name");
            if s(row, "parent").trim().is_empty() {
                continue;
            }
            if let Err(e) = parent_chain(&facs, &nm) {
                facs["factions"][i]["parent"] = json!("");
                warnings.push(format!("势力「{nm}」的上级已拒收：{e}"));
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    // 三·五、上级回填标准名（chain 校验容许别称入链，存储按 schema 机械归一）
    let canon_p = faction_canon(&facs);
    let fn_ = arr(&facs, "factions").len();
    for i in 0..fn_ {
        let p = s(&facs["factions"][i], "parent");
        if let Some(std) = canon_p.get(&p) {
            if !p.is_empty() {
                facs["factions"][i]["parent"] = json!(std);
            }
        }
    }
    // 四、势力关系 → fedges：端点归一（不在表里拒收）＋rel 无序对判重＋cue 降档
    let canon = faction_canon(&facs);
    for r in arr(model, "势力关系") {
        if !r.is_object() {
            continue;
        }
        let a0 = s(r, "甲").trim().to_string();
        let b0 = s(r, "乙").trim().to_string();
        let rel = cast_short(s(r, "关系").trim(), 12);
        if a0.is_empty() || b0.is_empty() || rel.is_empty() {
            warnings.push("势力关系行缺甲/乙/关系，已跳过".to_string());
            continue;
        }
        let (Some(a), Some(b)) = (canon.get(&a0), canon.get(&b0)) else {
            warnings.push(format!("势力关系「{a0}—{b0}」端点不在势力表，已跳过"));
            continue;
        };
        if a == b {
            warnings.push(format!("势力关系「{a}」两端是同一个势力，已跳过"));
            continue;
        }
        if fedge_find(&facs, &canon, a, b, &rel).is_some() {
            continue;
        }
        let cue = s(r, "原文").trim().to_string();
        let mut edge = json!({
            "a": a,
            "b": b,
            "rel": rel,
            "n": faction_n_of(r, if cue.is_empty() { 0 } else { 1 }),
            "cues": if cue.is_empty() { json!([]) } else { json!([cue]) },
            "src": if cue.is_empty() { "推断" } else { "明写" },
        });
        warnings.extend(check_row_cues(&mut edge, text));
        if let Some(list) = facs["fedges"].as_array_mut() {
            list.push(edge);
        }
    }
    (facs, warnings)
}

/// 模型"初始归属" → 人物行 affil 事件追加（纯函数）。
/// 人名过 `_cast_canon` 归一、势力名过 `faction_canon` 归一，对不上记警告跳过；
/// 事件 {f,act,no,cue,src}（day 缺省，导入收口再补）；同 f+act+no 的重复事件不重收。
/// 返回（打过补丁的人物行，警告清单）。
pub fn faction_affil_people(
    model: &Value,
    people: &[Value],
    facs: &Value,
    text: &str,
) -> (Vec<Value>, Vec<String>) {
    let mut out = people.to_vec();
    let mut warnings = Vec::new();
    let pc = _cast_canon(people);
    let fc = faction_canon(facs);
    for r in arr(model, "初始归属") {
        if !r.is_object() {
            warnings.push("归属行不是对象，已跳过".to_string());
            continue;
        }
        let who = s(r, "人物").trim().to_string();
        let f0 = s(r, "势力").trim().to_string();
        let act0 = s(r, "加入或退出").trim().to_string();
        if who.is_empty() {
            warnings.push("归属行没给人物，已跳过".to_string());
            continue;
        }
        let act = if act0.contains("加入") {
            "加入"
        } else if act0.contains("退出") {
            "退出"
        } else {
            warnings.push(format!("归属行「{who}」的动作不是加入/退出，已跳过"));
            continue;
        };
        let Some(std) = pc.get(&who).cloned() else {
            warnings.push(format!("人物「{who}」不在人物表，该条归属已跳过"));
            continue;
        };
        let Some(f) = fc.get(&f0).cloned() else {
            warnings.push(format!("势力「{f0}」不在势力表，该条归属已跳过"));
            continue;
        };
        let Some(idx) = out
            .iter()
            .position(|p| cast_short(s(p, "name").trim(), 12) == std)
        else {
            continue;
        };
        let no = faction_no_of(r);
        let cue = s(r, "原文").trim().to_string();
        let src = if !cue.is_empty() && _cast_cue_ok(text, &cue) {
            "明写"
        } else {
            if !cue.is_empty() {
                warnings.push(format!(
                    "人物「{std}」归属「{f}」的原文依据逐字对不上，来源记推断"
                ));
            }
            "推断"
        };
        let ev = json!({"f": f, "act": act, "no": no, "cue": cue, "src": src});
        let Some(o) = out[idx].as_object_mut() else {
            continue;
        };
        let list = o.entry("affil").or_insert_with(|| json!([]));
        let Some(evs) = list.as_array_mut() else {
            *list = json!([]);
            let Some(evs) = list.as_array_mut() else {
                continue;
            };
            evs.push(ev);
            continue;
        };
        let dup = evs.iter().any(|x| {
            s(x, "f") == f
                && s(x, "act") == act
                && x.get("no").and_then(Value::as_i64).unwrap_or(-1) == no
        });
        if !dup {
            evs.push(ev);
        }
    }
    (out, warnings)
}

// ------------------------------------------ CHG-008 T-003：写章后单章势力补丁（纯函数）

/// 写章后补丁里的三类势力数据并进人物表与势力表（纯函数，不碰模型与文件系统）。
/// - 「归属变更」：姓名过 `_cast_canon`、势力过 `faction_canon`（对不上记警告跳过）；
///   人物行 `affil` **只追加不覆盖历史**，事件 {f,act,no,day,cue,src}；cue 命中→明写，
///   否则降推断＋警告；同 f+act+no+day 的既有事件不重收；「章号」没报按 `no` 落。
/// - 「新增势力」：已是标准名/别称→不新建，只并别称、补空字段；新行别称与既有撞名并账合行；
///   上级过 `parent_chain`，环/悬空拒收（parent 置空＋警告）；cue 过 `check_row_cues`。
/// - 「新增势力关系」：端点归一（不在表→警告跳过）、`fedge_find` 判重、cue 过 `check_row_cues`。
/// 模型没报的类别/字段一律不动。返回警告清单。
pub fn apply_faction_patch(
    cast: &mut Value,
    facs: &mut Value,
    patch: &Value,
    text: &str,
    no: i64,
    day: i64,
) -> Vec<String> {
    let mut warnings: Vec<String> = Vec::new();
    if !patch.is_object() {
        return warnings;
    }
    if facs.get("factions").and_then(Value::as_array).is_none() {
        facs["factions"] = json!([]);
    }
    if facs.get("fedges").and_then(Value::as_array).is_none() {
        facs["fedges"] = json!([]);
    }
    // 一、新增势力（先建势力，归属/关系才能引用本补丁新建的行）
    let add_rows: Vec<Value> = patch
        .get("新增势力")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for r in add_rows.iter() {
        if !r.is_object() {
            warnings.push("新增势力行不是对象，已跳过".to_string());
            continue;
        }
        let nm = cast_short(s(r, "名称").trim(), 20);
        if nm.is_empty() {
            warnings.push("新增势力行没给名称，已跳过".to_string());
            continue;
        }
        let cue = s(r, "原文").trim().to_string();
        let canon = faction_canon(facs);
        if let Some(std) = canon.get(&nm).cloned() {
            // 标准名/别称已有→不新建，只机械并别称、补空字段
            if let Some(list) = facs["factions"].as_array_mut() {
                if let Some(base) = list.iter_mut().find(|x| s(x, "name") == std) {
                    let mut als = str_arr(base, "aliases");
                    for a in faction_str_list(&r, "别称") {
                        let a = cast_short(&a, 20);
                        if !a.is_empty() && a != std && !als.contains(&a) && als.len() < 8 {
                            als.push(a);
                        }
                    }
                    base["aliases"] = json!(als);
                    if !cue.is_empty() {
                        let mut cs = str_arr(base, "cues");
                        if !cs.contains(&cue) && cs.len() < 3 {
                            cs.push(cue);
                        }
                        base["cues"] = json!(cs);
                    }
                    for (k, key) in [("类型", "type"), ("上级", "parent"), ("描述", "desc")] {
                        let v = s(&r, k).trim().to_string();
                        if !v.is_empty() && s(base, key).trim().is_empty() {
                            base[key] = json!(v);
                        }
                    }
                }
            }
            continue;
        }
        let mut row = json!({
            "name": nm,
            "aliases": faction_str_list(&r, "别称"),
            "type": cast_short(s(&r, "类型").trim(), 12),
            "parent": s(&r, "上级").trim(),
            "desc": s(&r, "描述").trim(),
            "n": faction_n_of(&r, if cue.is_empty() { 0 } else { 1 }),
            "cues": if cue.is_empty() { json!([]) } else { json!([cue]) },
            "src": if cue.is_empty() { "推断" } else { "明写" },
        });
        warnings.extend(check_row_cues(&mut row, text));
        // 别称撞既有标准名/别称→机械并账合行，不新建
        let canon2 = faction_canon(facs);
        let clash = str_arr(&row, "aliases")
            .into_iter()
            .find_map(|a| canon2.get(&a).cloned());
        if let Some(std) = clash {
            let mut merged = false;
            if let Some(list) = facs["factions"].as_array_mut() {
                for base in list.iter_mut() {
                    if s(base, "name") == std {
                        merge_faction_row(base, &row);
                        merged = true;
                        warnings.push(format!(
                            "新增势力「{nm}」与既有势力「{std}」别称撞名，已并账"
                        ));
                        break;
                    }
                }
            }
            if merged {
                continue;
            }
        }
        if let Some(list) = facs["factions"].as_array_mut() {
            list.push(row);
        }
        // 上级链机械拒收：新行的 parent 成环/悬空→置空＋警告；通过则归一到标准名
        let last = arr(facs, "factions").len().saturating_sub(1);
        if !s(&facs["factions"][last], "parent").trim().is_empty() {
            if let Err(e) = parent_chain(facs, &nm) {
                warnings.push(format!("势力「{nm}」的上级已拒收：{e}"));
                facs["factions"][last]["parent"] = json!("");
            } else {
                let canon_p = faction_canon(facs);
                let p = s(&facs["factions"][last], "parent");
                if let Some(stdp) = canon_p.get(&p) {
                    facs["factions"][last]["parent"] = json!(stdp);
                }
            }
        }
    }
    // 二、归属变更 → 人物行 affil 追加事件（只追加不覆盖历史）
    if let Some(rows) = patch.get("归属变更").and_then(Value::as_array) {
        if !rows.is_empty() {
            let people: Vec<Value> = cast
                .get("people")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let pc = _cast_canon(&people);
            let fc = faction_canon(facs);
            for r in rows {
                if !r.is_object() {
                    warnings.push("归属变更行不是对象，已跳过".to_string());
                    continue;
                }
                let who = s(r, "姓名").trim().to_string();
                let f0 = s(r, "势力").trim().to_string();
                let act0 = s(r, "加入或退出").trim().to_string();
                if who.is_empty() || f0.is_empty() {
                    warnings.push("归属变更行缺姓名/势力，已跳过".to_string());
                    continue;
                }
                let act = if act0.contains("加入") {
                    "加入"
                } else if act0.contains("退出") {
                    "退出"
                } else {
                    warnings.push(format!("归属变更「{who}」的动作不是加入/退出，已跳过"));
                    continue;
                };
                let Some(std) = pc.get(&who).cloned() else {
                    warnings.push(format!("人物「{who}」不在人物表，该条归属已跳过"));
                    continue;
                };
                let Some(f) = fc.get(&f0).cloned() else {
                    warnings.push(format!("势力「{f0}」不在势力表，该条归属已跳过"));
                    continue;
                };
                let Some(idx) = people
                    .iter()
                    .position(|p| cast_short(s(p, "name").trim(), 12) == std)
                else {
                    continue;
                };
                let rn = faction_no_of(r);
                let eno = if rn > 0 { rn } else { no };
                let cue = s(r, "原文").trim().to_string();
                let src = if !cue.is_empty() && _cast_cue_ok(text, &cue) {
                    "明写"
                } else {
                    if !cue.is_empty() {
                        warnings.push(format!(
                            "人物「{std}」归属「{f}」的原文依据逐字对不上，来源记推断"
                        ));
                    }
                    "推断"
                };
                let Some(p) = cast.get_mut("people").and_then(|v| v.get_mut(idx)) else {
                    continue;
                };
                let Some(o) = p.as_object_mut() else { continue };
                let list = o.entry("affil").or_insert_with(|| json!([]));
                if !list.is_array() {
                    *list = json!([]);
                }
                let Some(evs) = list.as_array_mut() else {
                    continue;
                };
                let dup = evs.iter().any(|x| {
                    s(x, "f") == f
                        && s(x, "act") == act
                        && x.get("no").and_then(Value::as_i64).unwrap_or(-1) == eno
                        && x.get("day").and_then(Value::as_i64).unwrap_or(-1) == day
                });
                if !dup {
                    evs.push(
                        json!({"f": f, "act": act, "no": eno, "day": day, "cue": cue, "src": src}),
                    );
                }
            }
        }
    }
    // 三、新增势力关系 → fedges：端点归一（不在表→警告跳过）＋判重＋cue 降档
    if let Some(rows) = patch.get("新增势力关系").and_then(Value::as_array) {
        if !rows.is_empty() {
            let canon = faction_canon(facs);
            for r in rows {
                if !r.is_object() {
                    warnings.push("新增势力关系行不是对象，已跳过".to_string());
                    continue;
                }
                let a0 = s(r, "甲").trim().to_string();
                let b0 = s(r, "乙").trim().to_string();
                let rel = cast_short(s(r, "关系").trim(), 12);
                if a0.is_empty() || b0.is_empty() || rel.is_empty() {
                    warnings.push("新增势力关系行缺甲/乙/关系，已跳过".to_string());
                    continue;
                }
                let (Some(a), Some(b)) = (canon.get(&a0), canon.get(&b0)) else {
                    warnings.push(format!("势力关系「{a0}—{b0}」端点不在势力表，已跳过"));
                    continue;
                };
                if a == b {
                    warnings.push(format!("势力关系「{a}」两端是同一个势力，已跳过"));
                    continue;
                }
                if fedge_find(facs, &canon, a, b, &rel).is_some() {
                    continue;
                }
                let cue = s(r, "原文").trim().to_string();
                let mut edge = json!({
                    "a": a,
                    "b": b,
                    "rel": rel,
                    "n": faction_n_of(r, if cue.is_empty() { 0 } else { 1 }),
                    "cues": if cue.is_empty() { json!([]) } else { json!([cue]) },
                    "src": if cue.is_empty() { "推断" } else { "明写" },
                });
                warnings.extend(check_row_cues(&mut edge, text));
                if let Some(list) = facs["fedges"].as_array_mut() {
                    list.push(edge);
                }
            }
        }
    }
    warnings
}

// ------------------------------------------ CHG-008 T-005：cast_view/cast_save 势力扩展（core 侧）

/// 每个人物按指定时点折叠的归属映射＋原事件数组（键＝人物表里的 name 原值）。
/// 同一名字重复出现时先到先得（人物表按标准名唯一，重名行合并展开）。
pub fn affil_maps(cast: &Value, day: i64, no: i64) -> (Value, Value) {
    let mut derived = serde_json::Map::new();
    let mut events = serde_json::Map::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name");
        if nm.is_empty() || derived.contains_key(&nm) {
            continue;
        }
        let evs = affil_events(p);
        let (cur, _) = affil_current_with_warnings(&json!({"affil": evs.clone()}), day, no);
        derived.insert(nm.clone(), json!(cur));
        events.insert(nm, json!(evs));
    }
    (Value::Object(derived), Value::Object(events))
}

/// cast_view 的势力扩展块：势力表全文＋fedges＋按 (day,no) 折叠的归属＋每人的 affil 原数组。
/// 势力文件不存在→空表（factions/fedges 空数组，faction_exists=false），旧前端读不到新键也不炸。
pub fn faction_view_block(cast_fn: &Path, cast: &Value, day: i64, no: i64) -> Value {
    let (facs, warns) = faction_load(cast_fn);
    let (derived, events) = affil_maps(cast, day, no);
    json!({
        "factions": facs.get("factions").cloned().unwrap_or_else(|| json!([])),
        "fedges": facs.get("fedges").cloned().unwrap_or_else(|| json!([])),
        "affil_derived": derived,
        "affil_events": events,
        "faction_exists": faction_file(cast_fn).is_file(),
        "faction_note": s(&facs, "note"),
        "faction_warnings": warns,
    })
}

/// 势力表载荷机械校验（保存前跑，任何入口逃不掉）：
/// - factions/fedges 缺键补空数组；
/// - parent：别称归标准名；环/悬空（parent_chain 报错）机械拒收置空＋警告，循环到稳定；
/// - fedges：端点过 faction_canon 归一；端点不在表里/两端同势力→拒收该行＋警告；
///   fedge_find 判重（rel＋无序对）重复行并掉。
/// 行内其余字段原样保留（保存点语义，不做内容发明）。返回（清洗后的表，警告）。
pub fn faction_validate(raw: &Value) -> (Value, Vec<String>) {
    let mut warnings = Vec::new();
    let mut facs = raw.as_object().cloned().unwrap_or_default();
    if facs.get("factions").and_then(Value::as_array).is_none() {
        facs.insert("factions".into(), json!([]));
    }
    if facs.get("fedges").and_then(Value::as_array).is_none() {
        facs.insert("fedges".into(), json!([]));
    }
    let mut facs = Value::Object(facs);
    // 一、parent 归一＋环/悬空拒收，循环到稳定（一次拒收破一环）
    loop {
        let mut changed = false;
        let n = arr(&facs, "factions").len();
        for i in 0..n {
            let row = &facs["factions"][i];
            let p = s(row, "parent").trim().to_string();
            if p.is_empty() {
                continue;
            }
            let nm = s(row, "name");
            // 先别称归标准名，再核链
            let canon = faction_canon(&facs);
            if let Some(std) = canon.get(&p) {
                if facs["factions"][i]["parent"] != json!(std) {
                    facs["factions"][i]["parent"] = json!(std);
                    changed = true;
                }
            }
            if !nm.is_empty() {
                if let Err(e) = parent_chain(&facs, &nm) {
                    facs["factions"][i]["parent"] = json!("");
                    warnings.push(format!("势力「{nm}」的上级已拒收：{e}"));
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    // 二、fedges：端点归一＋表外/自环拒收＋rel 无序对判重
    let canon = faction_canon(&facs);
    let old_edges: Vec<Value> = arr(&facs, "fedges").to_vec();
    let mut kept: Vec<Value> = Vec::new();
    for e in old_edges {
        let a0 = s(&e, "a").trim().to_string();
        let b0 = s(&e, "b").trim().to_string();
        let rel = s(&e, "rel").trim().to_string();
        if a0.is_empty() || b0.is_empty() || rel.is_empty() {
            warnings.push("势力关系行缺甲/乙/关系，已丢弃".to_string());
            continue;
        }
        let (Some(a), Some(b)) = (canon.get(&a0), canon.get(&b0)) else {
            warnings.push(format!("势力关系「{a0}—{b0}」端点不在势力表，已丢弃"));
            continue;
        };
        if a == b {
            warnings.push(format!("势力关系「{a}」两端是同一个势力，已丢弃"));
            continue;
        }
        let mut row = e.clone();
        if let Some(o) = row.as_object_mut() {
            o.insert("a".into(), json!(a));
            o.insert("b".into(), json!(b));
        }
        let provisional = json!({"factions": facs["factions"].clone(), "fedges": kept.clone()});
        if fedge_find(&provisional, &canon, a, b, &rel).is_some() {
            continue;
        }
        kept.push(row);
    }
    facs["fedges"] = json!(kept);
    (facs, warnings)
}

/// 删势力行的连带级联（core 落盘前机械执行）：对照旧表找出**被删的标准名**
/// （旧行的标准名在新表 canon 里已不存在），级联三处——
/// 人物 affil 里归一后指向被删名的全部事件、新表 fedges 里归一后端点是被删名的行、
/// 其余势力行 parent 归一后是被删名的置空。返回 (清掉的事件数, fedges 行数, parent 置空数)。
pub fn faction_prune_cascade(
    cast: &mut Value,
    facs: &mut Value,
    old_facs: &Value,
) -> (usize, usize, usize) {
    let old_canon = faction_canon(old_facs);
    let new_canon = faction_canon(facs);
    let mut removed: HashSet<String> = HashSet::new();
    for row in arr(old_facs, "factions") {
        let nm = s(row, "name");
        if nm.is_empty() {
            continue;
        }
        let std = old_canon.get(&nm).cloned().unwrap_or_else(|| nm.clone());
        if !new_canon.contains_key(&std) {
            removed.insert(std);
        }
    }
    if removed.is_empty() {
        return (0, 0, 0);
    }
    // 一、人物 affil 事件
    let mut ev_n = 0usize;
    if let Some(rows) = cast.get_mut("people").and_then(Value::as_array_mut) {
        for p in rows.iter_mut() {
            let Some(evs) = p.get_mut("affil").and_then(Value::as_array_mut) else {
                continue;
            };
            let before = evs.len();
            evs.retain(|x| {
                let std = old_canon
                    .get(&s(x, "f"))
                    .cloned()
                    .unwrap_or_else(|| s(x, "f"));
                !removed.contains(&std)
            });
            ev_n += before - evs.len();
        }
    }
    // 二、fedges 端点
    let mut edge_n = 0usize;
    if let Some(edges) = facs.get_mut("fedges").and_then(Value::as_array_mut) {
        let before = edges.len();
        edges.retain(|e| {
            let ea = old_canon
                .get(&s(e, "a"))
                .cloned()
                .unwrap_or_else(|| s(e, "a"));
            let eb = old_canon
                .get(&s(e, "b"))
                .cloned()
                .unwrap_or_else(|| s(e, "b"));
            !removed.contains(&ea) && !removed.contains(&eb)
        });
        edge_n = before - edges.len();
    }
    // 三、其余势力 parent 指向被删名→置空
    let mut par_n = 0usize;
    if let Some(rows) = facs.get_mut("factions").and_then(Value::as_array_mut) {
        for row in rows.iter_mut() {
            let p = s(row, "parent");
            if p.is_empty() {
                continue;
            }
            let std = old_canon.get(&p).cloned().unwrap_or_else(|| p.clone());
            if removed.contains(&std) {
                row["parent"] = json!("");
                par_n += 1;
            }
        }
    }
    (ev_n, edge_n, par_n)
}

/// 势力表定稿后同步归一人物 affil 事件的 `f`（别称→标准名）。返回改动条数。
pub fn faction_sync_affil_canon(cast: &mut Value, facs: &Value) -> usize {
    let canon = faction_canon(facs);
    let mut n = 0usize;
    if let Some(rows) = cast.get_mut("people").and_then(Value::as_array_mut) {
        for p in rows.iter_mut() {
            let Some(evs) = p.get_mut("affil").and_then(Value::as_array_mut) else {
                continue;
            };
            for x in evs.iter_mut() {
                let f = s(x, "f");
                if let Some(std) = canon.get(&f) {
                    if *std != f {
                        x["f"] = json!(std);
                        n += 1;
                    }
                }
            }
        }
    }
    n
}

/// 并组用的 affil 事件拼接去重：多条人物行的 affil 合成一份，
/// `f+act+day+no` 全等去重（先到先得保 cue/src），按 affil 排序键 (day,no) 归序。
pub fn affil_union(rows: &[Value]) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let mut keys: Vec<(String, String, i64, i64)> = Vec::new();
    let mut order: Vec<(u8, i64, i64, usize)> = Vec::new();
    for p in rows {
        for ev in affil_events(p) {
            let k = (
                s(&ev, "f"),
                s(&ev, "act"),
                ev.get("day").and_then(Value::as_i64).unwrap_or(0),
                ev.get("no").and_then(Value::as_i64).unwrap_or(0),
            );
            if keys.contains(&k) {
                continue;
            }
            let idx = out.len();
            let (g, a, b, _) = affil_sort_key(&ev, idx);
            keys.push(k);
            order.push((g, a, b, idx));
            out.push(ev);
        }
    }
    let mut pairs: Vec<((u8, i64, i64, usize), Value)> = order.into_iter().zip(out).collect();
    pairs.sort_by_key(|(k, _)| *k);
    pairs.into_iter().map(|(_, ev)| ev).collect()
}

/// cast_save 带势力载荷的 core 侧一次落两文件（CHG-008 T-005）：
/// 改前对人物表与势力表**各** snap_save（两文件各自独立保存点树，互不串；势力文件不存在则跳过）；
/// 势力载荷过 faction_validate 机械校验；对照旧势力表执行删势力级联（faction_prune_cascade）；
/// 定稿后同步归一人物 affil[].f。人物表照旧走 save_file（含 sanitize）。
/// 返回 (成功?, 给用户的提示清单)。无载荷路径不经过本函数（行为与现状一致）。
pub fn cast_save_faction_payload(fp: &Path, cast: &Value, facs_in: &Value) -> (bool, Vec<String>) {
    let mut notes: Vec<String> = Vec::new();
    let ffp = faction_file(fp);
    let had_faction = ffp.is_file();
    let old_facs = if had_faction {
        faction_load(fp).0
    } else {
        faction_empty()
    };
    let mut payload = facs_in.as_object().cloned().unwrap_or_default();
    // 载荷没带 note 键＝前端没碰说明字段，沿用旧表状态说明；空串是有意清空。
    if !payload.contains_key("note") {
        let old_note = s(&old_facs, "note");
        if !old_note.is_empty() {
            payload.insert("note".into(), json!(old_note));
        }
    }
    let (mut facs, warns) = faction_validate(&Value::Object(payload));
    for w in warns.iter().take(6) {
        notes.push(format!("势力表机械修正：{w}"));
    }
    if warns.len() > 6 {
        notes.push(format!("势力表机械修正另有 {} 条", warns.len() - 6));
    }
    let mut cast2 = cast.clone();
    let (ev_n, edge_n, par_n) = faction_prune_cascade(&mut cast2, &mut facs, &old_facs);
    if ev_n + edge_n + par_n > 0 {
        notes.push(format!(
            "删势力级联：归属事件 {ev_n} 条、势力关系 {edge_n} 条、上级指向 {par_n} 处已连带清理"
        ));
    }
    let cn = faction_sync_affil_canon(&mut cast2, &facs);
    if cn > 0 {
        notes.push(format!("归属势力名归一 {cn} 处"));
    }
    // 改前双保存点（独立树互不串）
    let (ok1, m1, _) = snap_save(fp, "势力改动前自动留底");
    if !ok1 {
        return (false, vec![format!("人物表改动前留底失败：{m1}")]);
    }
    if had_faction {
        let (ok2, m2, _) = snap_save(&ffp, "势力改动前自动留底");
        if !ok2 {
            return (false, vec![format!("势力表改动前留底失败：{m2}")]);
        }
    }
    if let Err(e) = save_file(fp, &cast2) {
        return (false, vec![format!("人物表没保存成：{e}")]);
    }
    if let Err(e) = faction_save(fp, &facs) {
        return (false, vec![format!("势力表没保存成：{e}")]);
    }
    (true, notes)
}

// ---------------------------------------------------------------- 单测

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let d =
            std::env::temp_dir().join(format!("chg008-fac-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn fixture() -> Value {
        json!({
            "kind": "factions",
            "book": "/tmp/测试书甲.txt",
            "key": "测试书甲",
            "title": "测试书甲.txt",
            "ts": 0,
            "schema": 1,
            "factions": [
                {"name":"势力甲","aliases":["甲门"],"type":"门派","parent":"","desc":"","n":0,"cues":[],"src":"明写"},
                {"name":"势力乙","aliases":[],"type":"宗门","parent":"势力甲","desc":"","n":0,"cues":[],"src":"推断"},
                {"name":"势力丙","aliases":[],"type":"分舵","parent":"势力乙","desc":"","n":0,"cues":[],"src":"明写"}
            ],
            "fedges": [
                {"a":"势力甲","b":"势力乙","rel":"统属","n":0,"cues":[],"src":"推断"}
            ],
            "note": "",
        })
    }

    #[test]
    fn 建表存取往返() {
        let d = tmp_dir("rw");
        let cast_fn = d.join("表一.json");
        // 先放一个人物表文件供 save 刷 book/key/title
        let cast =
            json!({"book":"/tmp/测试书甲.txt","key":"表一","title":"测试书甲.txt","people":[]});
        pretty_write(&cast_fn, &cast).unwrap();
        // 不存在→空表骨架
        let (fac, warns) = faction_load(&cast_fn);
        assert!(warns.is_empty());
        assert_eq!(s(&fac, "kind"), "factions");
        assert!(fac["factions"].as_array().unwrap().is_empty());
        // 存盘后路径与往返
        let mut facs = fixture();
        let fn_path = faction_save(&cast_fn, &mut facs).unwrap();
        assert_eq!(fn_path, faction_file(&cast_fn));
        assert_eq!(fn_path.parent().unwrap().file_name().unwrap(), "势力");
        let (back, warns) = faction_load(&cast_fn);
        assert!(warns.is_empty());
        assert_eq!(back["factions"].as_array().unwrap().len(), 3);
        assert_eq!(s(&back, "book"), "/tmp/测试书甲.txt");
        assert!(i64_of(&back, "ts") > 0);
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn kind判别拒读人物表() {
        let d = tmp_dir("kind");
        let cast_fn = d.join("表二.json");
        let cast = json!({"book":"x","key":"k","title":"t","people":[{"name":"人物甲"}]});
        pretty_write(&cast_fn, &cast).unwrap();
        // 势力路径上放了一份人物表形状的文件（无 kind）
        let fac_fn = faction_file(&cast_fn);
        pretty_write(&fac_fn, &cast).unwrap();
        let (fac, warns) = faction_load(&cast_fn);
        assert_eq!(warns.len(), 1, "应记拒读警告：{warns:?}");
        assert!(fac["factions"].as_array().unwrap().is_empty());
        assert!(fac["people"].is_null(), "绝不把人物表当势力表");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 多级链上溯到顶() {
        let facs = fixture();
        let chain = parent_chain(&facs, "势力丙").unwrap();
        assert_eq!(chain, vec!["势力丙", "势力乙", "势力甲"]);
        // 别称入口同样出链
        let chain = parent_chain(&facs, "甲门").unwrap();
        assert_eq!(chain, vec!["势力甲"]);
    }

    #[test]
    fn 环拒收() {
        let mut facs = fixture();
        // 让甲的上级指到丙，形成 甲→丙→乙→甲
        facs["factions"][0]["parent"] = json!("势力丙");
        let err = parent_chain(&facs, "势力丙").unwrap_err();
        assert!(err.contains("成环"), "实际：{err}");
    }

    #[test]
    fn 悬空上级拒收() {
        let mut facs = fixture();
        facs["factions"][1]["parent"] = json!("不存在的势力");
        let err = parent_chain(&facs, "势力乙").unwrap_err();
        assert!(err.contains("悬空"), "实际：{err}");
    }

    #[test]
    fn 别称归标准名() {
        let facs = fixture();
        let canon = faction_canon(&facs);
        assert_eq!(canon.get("甲门").map(String::as_str), Some("势力甲"));
        assert_eq!(canon.get("势力甲").map(String::as_str), Some("势力甲"));
        assert!(!canon.contains_key("不存在的势力"));
    }

    #[test]
    fn fedges去重同对换序不重收() {
        let facs = fixture();
        let canon = faction_canon(&facs);
        // 同 rel 同对（换序、走别称入口）命中既有边
        assert!(fedge_find(&facs, &canon, "势力乙", "势力甲", "统属").is_some());
        assert!(fedge_find(&facs, &canon, "甲门", "势力乙", "统属").is_some());
        // 不同 rel 不命中
        assert!(fedge_find(&facs, &canon, "势力甲", "势力乙", "敌对").is_none());
        // 不同对不命中
        assert!(fedge_find(&facs, &canon, "势力乙", "势力丙", "统属").is_none());
    }

    #[test]
    fn cue对不上降档() {
        let text = "第N章里人物甲说了一句原文依据。";
        let mut row = json!({"name":"势力丁","src":"明写","cues":["原文依据"]});
        let warns = check_row_cues(&mut row, text);
        assert!(warns.is_empty());
        assert_eq!(s(&row, "src"), "明写");

        let mut row2 = json!({"name":"势力丁","src":"明写","cues":["查无此句的假依据"]});
        let warns2 = check_row_cues(&mut row2, text);
        assert_eq!(warns2.len(), 1);
        assert_eq!(s(&row2, "src"), "推断");
    }

    #[test]
    fn 手填不校验() {
        let text = "与手填依据完全无关的原文。";
        let mut row = json!({"name":"势力丁","src":"手填","cues":["随便写的"]});
        let warns = check_row_cues(&mut row, text);
        assert!(warns.is_empty());
        assert_eq!(s(&row, "src"), "手填");
    }

    #[test]
    fn 换势力折叠各时点正确() {
        let rec = json!({"name":"人物甲","affil":[
            {"f":"势力甲","act":"加入","day":3,"no":1},
            {"f":"势力甲","act":"退出","day":7,"no":2},
            {"f":"势力乙","act":"加入","day":9,"no":3}
        ]});
        // 各时点截断：加入甲后、退出甲前、换乙后
        assert_eq!(affil_current(&rec, 3, 1), vec!["势力甲".to_string()]);
        assert_eq!(affil_current(&rec, 5, 1), vec!["势力甲".to_string()]);
        assert_eq!(affil_current(&rec, 7, 2), Vec::<String>::new());
        // 全量折叠到末尾：只剩乙
        let (cur, warns) = affil_current_with_warnings(&rec, 10, 4);
        assert_eq!(cur, vec!["势力乙".to_string()]);
        assert!(warns.is_empty());
    }

    #[test]
    fn 同时多属() {
        let rec = json!({"name":"人物甲","affil":[
            {"f":"势力甲","act":"加入","day":2,"no":1},
            {"f":"势力乙","act":"加入","day":2,"no":2}
        ]});
        let (cur, warns) = affil_current_with_warnings(&rec, 5, 5);
        assert_eq!(cur, vec!["势力甲".to_string(), "势力乙".to_string()]);
        assert!(warns.is_empty());
    }

    #[test]
    fn 事件缺day排序兜底() {
        // 有日的在前，缺日有章号的按章号排后，全缺的按原序垫底
        let rec = json!({"name":"人物甲","affil":[
            {"f":"势力丙","act":"加入"},
            {"f":"势力乙","act":"加入","no":5},
            {"f":"势力甲","act":"加入","day":1,"no":9}
        ]});
        // 目标时点亦缺日缺章号＝垫底，三段事件全收并按兜底序折叠
        let (cur, _) = affil_current_with_warnings(&rec, 0, 0);
        assert_eq!(
            cur,
            vec![
                "势力甲".to_string(),
                "势力乙".to_string(),
                "势力丙".to_string()
            ]
        );
        // 时点只到首个有日事件：缺日/缺章号的事件按兜底序被截断在外
        assert_eq!(affil_current(&rec, 1, 9), vec!["势力甲".to_string()]);
    }

    #[test]
    fn 空affil与缺省() {
        let rec = json!({"name":"人物甲"});
        assert!(affil_events(&rec).is_empty());
        assert!(affil_current(&rec, 3, 1).is_empty());
    }

    #[test]
    fn 退出无加入记警告() {
        let rec = json!({"name":"人物甲","affil":[
            {"f":"势力甲","act":"退出","day":2,"no":1}
        ]});
        let (cur, warns) = affil_current_with_warnings(&rec, 5, 5);
        assert!(cur.is_empty());
        assert_eq!(warns.len(), 1);
        assert!(warns[0].contains("未匹配到加入"));
    }

    #[test]
    fn affil_events只读数组() {
        let rec = json!({"name":"人物甲","affil":"坏形状"});
        assert!(affil_events(&rec).is_empty());
    }

    // ------------------------------------------------ CHG-008 T-002 建表纯函数

    const T002_TEXT: &str = "第1章：人物甲入了势力甲。人物乙是势力乙的大弟子，势力乙归附于势力甲。";

    #[test]
    fn 模型有势力建表归一环拒收去重降档() {
        // 归一（别称作上级 → 标准名）＋同名并＋cue 降档＋n 机械落
        let model = json!({
            "有势力结构":"有",
            "势力":[
                {"名称":"势力甲","别称":"甲门","类型":"门派","上级":"","描述":"老大门派","原文":"人物甲入了势力甲。","出现次数":3},
                {"名称":"势力乙","别称":[],"类型":"宗门","上级":"甲门","描述":"","原文":"查无此句的假引子"},
                {"名称":"势力甲","别称":"甲派","类型":"","上级":"","描述":"","原文":""}
            ],
            "初始归属":[
                {"人物":"甲哥","势力":"甲门","加入或退出":"加入","章号":"3","原文":"人物甲入了势力甲。"},
                {"人物":"查无此人","势力":"势力甲","加入或退出":"加入","章号":4,"原文":""}
            ],
            "势力关系":[
                {"甲":"势力乙","乙":"势力甲","关系":"统属","原文":"势力乙归附于势力甲。"},
                {"甲":"势力甲","乙":"势力乙","关系":"统属","原文":""}
            ],
            "说明":""
        });
        let people = vec![
            json!({"name":"人物甲","aliases":["甲哥"]}),
            json!({"name":"人物乙"}),
        ];
        let (facs, warns) = faction_table_from_model(&model, T002_TEXT);
        let f = arr(&facs, "factions");
        assert_eq!(f.len(), 2, "同名行应并成一行：{f:?}");
        let jia = f.iter().find(|x| s(x, "name") == "势力甲").unwrap();
        assert_eq!(i64_of(jia, "n"), 3, "出现次数机械落数");
        assert!(str_arr(jia, "aliases").contains(&"甲派".to_string()));
        let yi = f.iter().find(|x| s(x, "name") == "势力乙").unwrap();
        assert_eq!(s(yi, "parent"), "势力甲", "上级别称归标准名");
        assert_eq!(s(yi, "src"), "推断", "cue 对不上应降档");
        assert!(
            warns.iter().any(|w| w.contains("降为推断")),
            "应记降档警告：{warns:?}"
        );
        // fedges：rel＋无序对判重，两行只落一条
        assert_eq!(arr(&facs, "fedges").len(), 1, "换序同 rel 不重收");
        // affil：人名/势力名归一落事件，找不到的记警告跳过
        let (np, aw) = faction_affil_people(&model, &people, &facs, T002_TEXT);
        assert!(
            aw.iter().any(|w| w.contains("查无此人")),
            "找不到的人应记警告：{aw:?}"
        );
        let evs = arr(&np[0], "affil");
        assert_eq!(evs.len(), 1);
        assert_eq!(s(&evs[0], "f"), "势力甲");
        assert_eq!(s(&evs[0], "act"), "加入");
        assert_eq!(i64_of(&evs[0], "no"), 3, "章号字符串也机械取数");
        assert_eq!(s(&evs[0], "src"), "明写");
        assert!(evs[0].get("day").is_none(), "导入初扫 day 缺省，收口再补");
        assert!(np[1].get("affil").is_none() || arr(&np[1], "affil").is_empty());
    }

    #[test]
    fn 模型上级成环机械拒收() {
        let model = json!({
            "有势力结构":"有",
            "势力":[
                {"名称":"势力甲","别称":"","类型":"","上级":"势力乙","描述":"","原文":""},
                {"名称":"势力乙","别称":"","类型":"","上级":"势力甲","描述":"","原文":""},
                {"名称":"势力丙","别称":"","类型":"","上级":"表外势力","描述":"","原文":""}
            ],
            "势力关系":[],
            "说明":""
        });
        let (facs, warns) = faction_table_from_model(&model, T002_TEXT);
        let f = arr(&facs, "factions");
        let parents: Vec<String> = f.iter().map(|x| s(x, "parent")).collect();
        // 环上一端被拒（恰好留一个非空上级），悬空那行必被清空
        assert_eq!(
            parents.iter().filter(|p| !p.is_empty()).count(),
            1,
            "成环应只拒收一端：{parents:?}"
        );
        let bing = f.iter().find(|x| s(x, "name") == "势力丙").unwrap();
        assert_eq!(s(bing, "parent"), "", "悬空上级必须拒收");
        assert!(
            warns.iter().any(|w| w.contains("成环")) && warns.iter().any(|w| w.contains("悬空")),
            "环与悬空都要记警告：{warns:?}"
        );
    }

    #[test]
    fn 模型无势力落note() {
        let model = json!({"有势力结构":"无","说明":"通篇单人视角，没出现任何组织"});
        let (facs, warns) = faction_table_from_model(&model, T002_TEXT);
        assert!(arr(&facs, "factions").is_empty());
        assert!(arr(&facs, "fedges").is_empty());
        assert_eq!(
            s(&facs, "note"),
            "未检出势力结构：通篇单人视角，没出现任何组织"
        );
        assert!(warns.is_empty());
        assert!(faction_built(&facs), "note 非空＝已建过，续跑不再重扫");
    }

    #[test]
    fn 模型坏形状容错不炸() {
        // 势力给字符串、行不是对象、说明给数字——全部机械跳过，不 panic、不落假数据
        let model = json!({"有势力结构":"有","势力":"坏形状","初始归属":[{"人物":123}],"势力关系":[1,2],"说明":7});
        let (facs, warns) = faction_table_from_model(&model, T002_TEXT);
        assert!(arr(&facs, "factions").is_empty());
        assert!(arr(&facs, "fedges").is_empty());
        assert!(warns.is_empty(), "坏行按数组空自然滤过");
        let people = vec![json!({"name":"人物甲"})];
        let (np, aw) = faction_affil_people(&model, &people, &facs, T002_TEXT);
        assert_eq!(np.len(), 1);
        assert!(np[0].get("affil").is_none());
        assert!(!aw.is_empty(), "坏归属行应记警告：{aw:?}");
        // 整个 model 不是对象也不炸
        let (facs2, _) = faction_table_from_model(&json!("整串坏"), T002_TEXT);
        assert!(s(&facs2, "note").starts_with("未检出势力结构"));
    }

    #[test]
    fn 分批合并与续跑跳过() {
        let mut acc = json!({"有势力结构":"无","势力":[],"初始归属":[],"势力关系":[],"说明":""});
        faction_merge_chunk(
            &mut acc,
            &json!({"有势力结构":"无","势力":[],"说明":"前两批没势力"}),
        );
        faction_merge_chunk(
            &mut acc,
            &json!({
                "有势力结构":"有",
                "势力":[{"名称":"势力甲","别称":"","类型":"","上级":"","描述":"","原文":"人物甲入了势力甲。"}],
                "说明":"前两批没势力"
            }),
        );
        faction_merge_chunk(&mut acc, &json!("坏批不炸"));
        assert_eq!(s(&acc, "有势力结构"), "有", "任一批报有即粘住");
        assert_eq!(arr(&acc, "势力").len(), 1);
        assert_eq!(s(&acc, "说明"), "前两批没势力", "重复说明不重复拼");
        let (facs, _) = faction_table_from_model(&acc, T002_TEXT);
        assert!(faction_built(&facs));
        // 没建过：空表＋空 note → 可重扫
        assert!(!faction_built(&faction_empty()));
    }

    #[test]
    fn 模型文本提JSON容错() {
        assert!(faction_model_json("没有大括号的回答").is_none());
        let got = faction_model_json("废话{\"有势力结构\":\"无\",\"说明\":\"没势力\"}尾话");
        assert_eq!(s(&got.unwrap(), "有势力结构"), "无");
    }

    // ---------- CHG-008 T-003：写章后单章势力补丁 ----------

    fn cast_fixture() -> Value {
        json!({
            "people": [
                {"name":"人物甲","aliases":["别称甲"],"sex":"男","age":"20岁",
                 "affil":[{"f":"势力甲","act":"加入","no":3,"day":30,"cue":"人物甲出自势力甲","src":"明写"}]},
                {"name":"人物乙","aliases":[],"sex":"女","age":""}
            ],
            "edges": []
        })
    }

    #[test]
    fn 归属变更事件追加不覆盖历史() {
        let mut cast = cast_fixture();
        let mut facs = fixture();
        let text = "人物甲退出势力甲，转投势力丙。";
        let patch = json!({"归属变更":[
            {"姓名":"别称甲","势力":"势力甲","加入或退出":"退出","原文":"人物甲退出势力甲"},
            {"姓名":"人物甲","势力":"势力丙","加入或退出":"加入","章号":"","原文":"转投势力丙"}
        ]});
        let w = apply_faction_patch(&mut cast, &mut facs, &patch, text, 7, 70);
        assert!(w.is_empty(), "不该有警告：{w:?}");
        let evs = affil_events(&cast["people"][0]);
        assert_eq!(evs.len(), 3, "历史事件保留，新事件追加：{evs:?}");
        assert_eq!(s(&evs[0], "f"), "势力甲");
        assert_eq!(i64_of(&evs[0], "day"), 30, "旧事件不许被改写");
        assert_eq!(s(&evs[1], "f"), "势力甲");
        assert_eq!(s(&evs[1], "act"), "退出");
        assert_eq!(s(&evs[2], "f"), "势力丙");
        assert_eq!(i64_of(&evs[2], "no"), 7, "章号没报按本章落");
        assert_eq!(i64_of(&evs[2], "day"), 70);
        assert_eq!(s(&evs[2], "src"), "明写");
        // 同 f+act+no+day 再打一遍不重收
        let w2 = apply_faction_patch(&mut cast, &mut facs, &patch, text, 7, 70);
        assert_eq!(affil_events(&cast["people"][0]).len(), 3, "重复补丁不重收");
        assert!(w2.is_empty());
    }

    #[test]
    fn 归属变更cue对不上降推断() {
        let mut cast = cast_fixture();
        let mut facs = fixture();
        let text = "人物乙来到山门前，本章没有提到任何门派归属。";
        let patch = json!({"归属变更":[
            {"姓名":"人物乙","势力":"势力乙","加入或退出":"加入","原文":"人物乙拜入势力乙"}
        ]});
        let w = apply_faction_patch(&mut cast, &mut facs, &patch, text, 9, 90);
        assert!(w.iter().any(|x| x.contains("推断")), "应记降档警告：{w:?}");
        let evs = affil_events(&cast["people"][1]);
        assert_eq!(evs.len(), 1);
        assert_eq!(s(&evs[0], "src"), "推断");
        assert_eq!(s(&evs[0], "cue"), "人物乙拜入势力乙", "cue 仍留存备查");
    }

    #[test]
    fn 归属变更对不上表只警告跳过() {
        let mut cast = cast_fixture();
        let mut facs = fixture();
        let text = "有人来有人走，本章什么都没写清。";
        let patch = json!({"归属变更":[
            {"姓名":"查无此人","势力":"势力甲","加入或退出":"加入","原文":""},
            {"姓名":"人物甲","势力":"查无此派","加入或退出":"加入","原文":""},
            {"姓名":"人物甲","势力":"势力甲","加入或退出":"倒戈","原文":""}
        ]});
        let w = apply_faction_patch(&mut cast, &mut facs, &patch, text, 5, 50);
        assert_eq!(w.len(), 3, "三条各记一条警告：{w:?}");
        assert_eq!(affil_events(&cast["people"][0]).len(), 1, "没有一条被收下");
    }

    #[test]
    fn 新势力标准名与别称命中只并账不新建() {
        let mut cast = Value::Null;
        let mut facs = fixture();
        let text = "甲门的新叫法在江湖上传开了。";
        let patch = json!({"新增势力":[
            {"名称":"势力甲","类型":"","上级":"","别称":["新别称甲"],"原文":""},
            {"名称":"甲门","类型":"","上级":"","别称":["旧称甲"],"原文":""}
        ]});
        let w = apply_faction_patch(&mut cast, &mut facs, &patch, text, 6, 60);
        assert!(
            w.iter().all(|x| !x.contains("拒收")),
            "并账不该出拒收警告：{w:?}"
        );
        let rows = arr(&facs, "factions");
        assert_eq!(rows.len(), 3, "命中既有行不新建：{rows:?}");
        let als = str_arr(&rows[0], "aliases");
        assert!(als.contains(&"新别称甲".to_string()) && als.contains(&"旧称甲".to_string()));
        assert_eq!(s(&rows[0], "type"), "门派", "已有字段不被空值覆盖");
    }

    #[test]
    fn 新势力自环与悬空上级拒收() {
        let mut cast = Value::Null;
        let mut facs = fixture();
        let text = "势力丁与势力戊同日立派，各自宣称归属不明。";
        let patch = json!({"新增势力":[
            {"名称":"势力丁","类型":"教派","上级":"势力丁","别称":[],"原文":"势力丁同日立派"},
            {"名称":"势力戊","类型":"帮会","上级":"查无此派","别称":[],"原文":"各自宣称归属不明"}
        ]});
        let w = apply_faction_patch(&mut cast, &mut facs, &patch, text, 4, 40);
        let rows = arr(&facs, "factions");
        assert_eq!(rows.len(), 5);
        let d = rows.iter().find(|x| s(x, "name") == "势力丁").unwrap();
        assert_eq!(s(d, "parent"), "", "成环上级应置空");
        let e = rows.iter().find(|x| s(x, "name") == "势力戊").unwrap();
        assert_eq!(s(e, "parent"), "", "悬空上级应置空");
        assert!(w.iter().any(|x| x.contains("成环")), "应记成环警告：{w:?}");
        assert!(w.iter().any(|x| x.contains("悬空")), "应记悬空警告：{w:?}");
    }

    #[test]
    fn 新关系换序判重与cue降档() {
        let mut cast = Value::Null;
        let mut facs = fixture();
        let text = "势力乙接到势力甲的统属文书，又与势力丙公开决裂。";
        let patch = json!({"新增势力关系":[
            {"甲":"势力乙","乙":"势力甲","关系":"统属","原文":"势力乙接到势力甲的统属文书"},
            {"甲":"势力甲","乙":"势力丙","关系":"决裂","原文":"这句原文逐字找不到"}
        ]});
        let w = apply_faction_patch(&mut cast, &mut facs, &patch, text, 2, 20);
        let edges = arr(&facs, "fedges");
        assert_eq!(
            edges.len(),
            2,
            "换序同关系判重不重收，只落一条新边：{edges:?}"
        );
        let new = edges.iter().find(|x| s(x, "rel") == "决裂").unwrap();
        assert_eq!(s(new, "src"), "推断", "cue 对不上应降推断");
        assert!(
            w.iter().any(|x| x.contains("降为推断")),
            "应记降档警告：{w:?}"
        );
    }

    #[test]
    fn patch没报的类别与字段不动() {
        let mut cast = cast_fixture();
        let mut facs = fixture();
        let cast0 = cast.clone();
        let facs0 = facs.clone();
        let text = "势力乙与势力丙公开决裂。";
        let patch = json!({"新增势力关系":[{"甲":"势力乙","乙":"势力丙","关系":"决裂","原文":"势力乙与势力丙公开决裂"}]});
        let w = apply_faction_patch(&mut cast, &mut facs, &patch, text, 1, 10);
        assert!(w.is_empty(), "干净补丁不该有警告：{w:?}");
        assert_eq!(cast, cast0, "没报归属就不碰人物表");
        assert_eq!(
            arr(&facs, "factions"),
            arr(&facs0, "factions"),
            "没报势力就不碰势力行"
        );
        assert_eq!(arr(&facs, "fedges").len(), arr(&facs0, "fedges").len() + 1);
        // 空补丁什么都不动
        let mut cast2 = cast.clone();
        let mut facs2 = facs.clone();
        assert!(apply_faction_patch(&mut cast2, &mut facs2, &json!({}), text, 1, 10).is_empty());
        assert_eq!(cast2, cast);
        assert_eq!(facs2, facs);
    }

    #[test]
    fn 表空时提示词势力段省略() {
        // 空表 → 段整体为空串，替换后提示词不含输入段标题也不剩占位符
        // （规则条文里允许泛指"【现有势力】"字样，输入段以标题+换行为准）
        let ctx = _faction_ctx(&faction_empty());
        assert!(ctx.is_empty());
        let p = CAST_UPDATE_PROMPT.replace("__FACTIONS_BLOCK__", &ctx);
        assert!(!p.contains("__FACTIONS_BLOCK__"));
        assert!(!p.contains("【现有势力】\n"));
        assert!(!p.contains("【现有势力关系】\n"));
        // 非空表 → 两段齐全，行形状照口径
        let ctx2 = _faction_ctx(&fixture());
        assert!(ctx2.contains("【现有势力】") && ctx2.contains("【现有势力关系】"));
        assert!(ctx2.contains("- 势力甲｜门派｜无上级｜甲门"));
        assert!(ctx2.contains("- 势力丙｜分舵｜势力乙｜无别称"));
        assert!(ctx2.contains("- 势力甲—统属—势力乙"));
    }

    #[test]
    fn 空数组补丁不碰势力表_更新守卫据此回传None() {
        // CHG-008 T-004 遗留小修口径：cast_update_from_text 里补丁三类键只要存在就回传
        // Some(facs_out)，模型按提示词原样回传空数组时每章白落一个空势力表文件。
        // 守卫改成 facs_out != facs 才回传——本测试断言前提：空数组补丁下
        // apply_faction_patch 必须纹丝不动地保持势力表原样。
        let base = fixture();
        let mut facs = base.clone();
        let mut cast = json!({"people": [{"name": "人物甲", "affil": []}]});
        let patch = json!({"归属变更": [], "新增势力": [], "新增势力关系": []});
        let _w = apply_faction_patch(&mut cast, &mut facs, &patch, "", 3, 9);
        assert_eq!(
            facs, base,
            "空数组补丁不得改动势力表（守卫据此不回传，不落盘）"
        );
        // 反证：真有新势力时表确实变了，守卫应放行 Some
        let mut facs2 = fixture();
        let mut cast2 = cast.clone();
        let patch2 = json!({"新增势力": [{"名称": "势力丁", "类型": "帮会"}]});
        apply_faction_patch(&mut cast2, &mut facs2, &patch2, "", 3, 9);
        assert_ne!(facs2, base, "有实改时表应变——否则守卫会把真补丁也吞掉");
    }

    // ---------- CHG-008 T-005：cast_view/cast_save 势力扩展 ----------

    fn t005_files(tag: &str) -> (PathBuf, PathBuf) {
        let d = tmp_dir(tag);
        let cast_fn = d.join("表甲.json");
        let cast = json!({
            "book": "/tmp/测试书甲.txt",
            "key": "表甲",
            "title": "测试书甲.txt",
            "people": [
                {"name":"人物甲","aliases":[],"affil":[
                    {"f":"势力甲","act":"加入","day":3,"no":1,"cue":"","src":"明写"},
                    {"f":"甲门","act":"加入","day":5,"no":1,"cue":"","src":"推断"}
                ]},
                {"name":"人物乙","aliases":[],"affil":[
                    {"f":"势力乙","act":"加入","day":1,"no":1,"cue":"","src":"明写"},
                    {"f":"势力乙","act":"退出","day":9,"no":2,"cue":"","src":"明写"}
                ]}
            ],
            "edges": []
        });
        pretty_write(&cast_fn, &cast).unwrap();
        (d, cast_fn)
    }

    #[test]
    fn view扩展三块与归属折叠() {
        let (_d, cast_fn) = t005_files("view");
        let mut facs = fixture();
        faction_save(&cast_fn, &mut facs).unwrap();
        let cast = load_file(&cast_fn).unwrap();
        let blk = faction_view_block(&cast_fn, &cast, 4, 9);
        assert_eq!(arr(&blk, "factions").len(), 3, "势力表全文要给");
        assert_eq!(arr(&blk, "fedges").len(), 1, "fedges 要给");
        assert_eq!(blk["faction_exists"], json!(true));
        let dv = blk["affil_derived"].as_object().unwrap();
        // 故事日 4：甲只有势力甲（day5 的甲门加入未到）；乙在势力乙（day9 退出未到）
        assert_eq!(dv.get("人物甲").unwrap(), &json!(["势力甲"]));
        assert_eq!(dv.get("人物乙").unwrap(), &json!(["势力乙"]));
        let ev = blk["affil_events"].as_object().unwrap();
        assert_eq!(
            ev.get("人物甲").unwrap().as_array().unwrap().len(),
            2,
            "原事件数组要给明细弹框"
        );
        // 时点取不到（0/0）＝全量折叠：甲门按原样折（view 不替前端做归一）
        let blk0 = faction_view_block(&cast_fn, &cast, 0, 0);
        assert_eq!(
            blk0["affil_derived"]["人物甲"],
            json!(["势力甲", "甲门"]),
            "全量折叠按事件原序"
        );
        std::fs::remove_dir_all(_d).ok();
    }

    #[test]
    fn view无势力文件给空表兼容() {
        let (d, cast_fn) = t005_files("view-empty");
        let cast = load_file(&cast_fn).unwrap();
        let blk = faction_view_block(&cast_fn, &cast, 0, 0);
        assert_eq!(blk["faction_exists"], json!(false));
        assert!(arr(&blk, "factions").is_empty());
        assert!(arr(&blk, "fedges").is_empty());
        assert_eq!(
            blk["affil_derived"]["人物乙"],
            json!([]),
            "没表也要能折叠（全量折叠含退出）"
        );
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn save带势力载荷双落盘双保存点() {
        let (d, cast_fn) = t005_files("save-payload");
        // 先建一张旧势力表，让势力表也有改前保存点
        let mut old = fixture();
        faction_save(&cast_fn, &mut old).unwrap();
        let payload = json!({
            "kind": "factions",
            "factions": [
                {"name":"势力甲","aliases":["甲门"],"type":"门派","parent":"","desc":"","n":1,"cues":[],"src":"明写"},
                {"name":"势力丁","aliases":[],"type":"帮会","parent":"甲门","desc":"","n":0,"cues":[],"src":"推断"}
            ],
            "fedges": [{"a":"势力甲","b":"势力丁","rel":"敌对","n":0,"cues":[],"src":"推断"}],
            "note": ""
        });
        let mut cast = load_file(&cast_fn).unwrap();
        // 载荷之外人物表照旧要落：这里模拟前端改动（乙换别称归一入口）
        cast["people"][1]["aliases"] = json!(["乙姐"]);
        let (ok, notes) = cast_save_faction_payload(&cast_fn, &cast, &payload);
        assert!(ok, "应保存成功：{notes:?}");
        let (back, _) = faction_load(&cast_fn);
        assert_eq!(arr(&back, "factions").len(), 2);
        assert_eq!(
            s(&arr(&back, "factions")[1], "parent"),
            "势力甲",
            "上级别称应归标准名"
        );
        let cast_back = load_file(&cast_fn).unwrap();
        assert_eq!(s(&cast_back["people"][1], "name"), "人物乙");
        assert_eq!(
            arr(&cast_back["people"][1], "aliases"),
            vec![json!("乙姐")],
            "人物表改动要照落"
        );
        // 两文件各自独立保存点树（fn_path 哈希），互不串
        let snap_cast = snap_root(&cast_fn);
        let snap_fac = snap_root(&faction_file(&cast_fn));
        assert_ne!(snap_cast, snap_fac, "保存点树必须分开");
        assert!(
            snap_cast.join("势力改动前自动留底").exists()
                || std::fs::read_dir(&snap_cast).unwrap().count() > 0
        );
        let fac_snaps = std::fs::read_dir(&snap_fac).unwrap().count();
        assert!(fac_snaps >= 1, "势力表也要有改前保存点：{snap_fac:?}");
        // 级联：势力乙/势力丙已不在载荷里 → 归属事件与 fedges 应被连带清掉
        assert!(
            notes.iter().any(|x| x.contains("级联")),
            "应报级联数量：{notes:?}"
        );
        let ev0 = arr(&cast_back["people"][0], "affil");
        assert!(
            ev0.iter()
                .all(|x| !matches!(s(x, "f").as_str(), "势力乙" | "势力丙"))
        );
        assert_eq!(
            arr(&back, "fedges").len(),
            1,
            "指向被删势力的旧边已清，新载荷边保留"
        );
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn 删势力级联三处都清() {
        let mut facs = fixture();
        let mut cast = json!({"people":[
            {"name":"人物甲","affil":[
                {"f":"势力乙","act":"加入","day":2,"no":1},
                {"f":"势力甲","act":"加入","day":3,"no":1}
            ]},
            {"name":"人物乙","affil":[{"f":"查无此派","act":"加入","day":4,"no":1}]}
        ]});
        // 旧表＝fixture 三行；新表只留势力甲（势力乙整行删除，丙未列也视为删）
        let new_facs = json!({"factions":[{"name":"势力甲","aliases":["甲门"]}],"fedges":[
            {"a":"势力甲","b":"势力乙","rel":"统属"},
            {"a":"势力甲","b":"势力甲2","rel":"无关"}
        ]});
        let old = facs.clone();
        let mut target = new_facs.clone();
        let (ev_n, edge_n, par_n) = faction_prune_cascade(&mut cast, &mut target, &old);
        assert_eq!(ev_n, 1, "人物甲对势力乙的事件应清：{ev_n}");
        // 势力丙作为势力乙的上级行也被删：其余行里 parent 指乙/丙的置空——甲无上级，置空 0
        assert_eq!(par_n, 0);
        // fedges：端点归一后含被删势力（势力乙）的边清掉；表外端点「势力甲2」不在旧表口径、不归删
        assert_eq!(
            edge_n,
            1,
            "旧统属边应随势力乙删除清掉：{edges:?}",
            edges = target["fedges"]
        );
        assert_eq!(arr(&target, "fedges").len(), 1);
        let left = arr(&cast["people"][0], "affil");
        assert_eq!(left.len(), 1);
        assert_eq!(s(&left[0], "f"), "势力甲");
        // 别称入口也算被删名：旧表乙有别名也删；人物挂「表外」f 不动
        assert_eq!(
            arr(&cast["people"][1], "affil").len(),
            1,
            "不在旧表口径的 f 不误伤"
        );
        let _ = facs;
    }

    #[test]
    fn validate环悬空拒收与fedges去重() {
        let raw = json!({"factions":[
            {"name":"势力甲","aliases":["甲门"],"parent":""},
            {"name":"势力乙","aliases":[],"parent":"甲门"},
            {"name":"势力丙","aliases":[],"parent":"查无此派"}
        ],"fedges":[
            {"a":"势力甲","b":"势力乙","rel":"统属"},
            {"a":"势力乙","b":"势力甲","rel":"统属"},
            {"a":"势力甲","b":"表外势力","rel":"敌对"},
            {"a":"势力甲","b":"势力甲","rel":"自环"},
            {"a":"势力甲","b":"势力丙","rel":"敌对"}
        ]});
        let (out, warns) = faction_validate(&raw);
        assert!(
            warns.iter().any(|w| w.contains("悬空")),
            "悬空上级要警告：{warns:?}"
        );
        let parents: Vec<String> = arr(&out, "factions")
            .iter()
            .map(|x| s(x, "parent"))
            .collect();
        assert_eq!(
            parents,
            vec!["".to_string(), "势力甲".to_string(), "".to_string()],
            "别称归标准名，悬空置空：{parents:?}"
        );
        let edges = arr(&out, "fedges");
        assert_eq!(edges.len(), 2, "换序判重、表外与自环全拒：{edges:?}");
        assert!(
            edges.iter().any(|e| s(e, "rel") == "统属")
                && edges.iter().any(|e| s(e, "rel") == "敌对")
        );
        // 成环互指：甲↔乙，循环到稳定后恰好留一条干净链
        let raw2 = json!({"factions":[
            {"name":"势力甲","aliases":[],"parent":"势力乙"},
            {"name":"势力乙","aliases":[],"parent":"势力甲"}
        ],"fedges":[]});
        let (out2, warns2) = faction_validate(&raw2);
        let ps: Vec<String> = arr(&out2, "factions")
            .iter()
            .map(|x| s(x, "parent"))
            .collect();
        assert_eq!(
            ps.iter().filter(|p| !p.is_empty()).count(),
            1,
            "成环只拒一端：{ps:?}"
        );
        assert!(
            warns2.iter().any(|w| w.contains("成环")),
            "成环要警告：{warns2:?}"
        );
    }

    #[test]
    fn 势力归一同步affil与fedges() {
        let mut facs = fixture();
        let mut cast = json!({"people":[{"name":"人物甲","affil":[{"f":"甲门","act":"加入","day":1,"no":1}]}]});
        let n = faction_sync_affil_canon(&mut cast, &facs);
        assert_eq!(n, 1);
        assert_eq!(s(&arr(&arr(&cast, "people")[0], "affil")[0], "f"), "势力甲");
        // fedges 端点归一走 validate
        facs["fedges"] = json!([{"a":"甲门","b":"势力乙","rel":"统属"}]);
        let (out, warns) = faction_validate(&facs);
        assert!(warns.is_empty(), "干净归一不该警告：{warns:?}");
        assert_eq!(s(&arr(&out, "fedges")[0], "a"), "势力甲");
    }

    #[test]
    fn affil_union拼接去重按序() {
        let rows = vec![
            json!({"name":"人物甲","affil":[
                {"f":"势力乙","act":"加入","day":9,"no":3},
                {"f":"势力甲","act":"加入","day":3,"no":1,"cue":"旧"}
            ]}),
            json!({"name":"别称甲","affil":[
                {"f":"势力甲","act":"加入","day":3,"no":1,"cue":"重复但同键"},
                {"f":"势力丙","act":"加入"}
            ]}),
        ];
        let out = affil_union(&rows);
        assert_eq!(out.len(), 3, "f+act+day+no 全等去重：{out:?}");
        assert_eq!(s(&out[0], "f"), "势力甲", "有日事件按 (day,no) 在前");
        assert_eq!(s(&out[0], "cue"), "旧", "重复键先到先得保留");
        assert_eq!(s(&out[1], "f"), "势力乙");
        assert_eq!(s(&out[2], "f"), "势力丙", "全缺的按兜底序垫底");
        // 无 affil 行也给空，不炸
        assert!(affil_union(&[json!({"name":"人物丁"})]).is_empty());
    }

    #[test]
    fn 保存点还原互不串() {
        let (d, cast_fn) = t005_files("snap-isolate");
        let mut facs = fixture();
        let ffp = faction_save(&cast_fn, &mut facs).unwrap();
        // 两表各存一个保存点（独立树按 fn_path 哈希）
        let (o1, m1, ts1) = snap_save(&cast_fn, "人物改前");
        assert!(o1, "{m1}");
        let (o2, m2, ts2) = snap_save(&ffp, "势力改前");
        assert!(o2, "{m2}");
        assert_ne!(snap_root(&cast_fn), snap_root(&ffp), "两棵保存点树必须分开");
        // 各自改一版
        let mut cast2 = load_file(&cast_fn).unwrap();
        cast2["people"] = json!([{"name":"人物丙"}]);
        save_file(&cast_fn, &cast2).unwrap();
        let mut facs2 = facs.clone();
        facs2["factions"] = json!([]);
        faction_save(&cast_fn, &facs2).unwrap();
        // 还原势力表只还原势力表：人物表保持新改动
        let (ro, rmsg) = snap_restore_in(&ffp, &ts2, &d);
        assert!(ro, "{rmsg}");
        assert!(rmsg.contains("势力表"), "还原文案要按 kind 分流：{rmsg}");
        let fac_back = faction_load(&cast_fn).0;
        assert_eq!(arr(&fac_back, "factions").len(), 3, "势力表回到了改前");
        let cast_back = load_file(&cast_fn).unwrap();
        assert_eq!(
            arr(&cast_back, "people").len(),
            1,
            "人物表不许被势力还原串动"
        );
        // 还原人物表只还原人物表
        let (ro2, rmsg2) = snap_restore_in(&cast_fn, &ts1, &d);
        assert!(ro2, "{rmsg2}");
        let cast_back2 = load_file(&cast_fn).unwrap();
        assert_eq!(arr(&cast_back2, "people").len(), 2, "人物表回到位");
        let fac_back2 = faction_load(&cast_fn).0;
        assert_eq!(
            arr(&fac_back2, "factions").len(),
            3,
            "势力表停留在自己还原后的状态，不许被人物还原串动"
        );
        // 清单计数按 kind 分流：势力保存点行数给的是势力/势力关系数
        let rows = snap_list(&ffp);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].people, 3);
        assert_eq!(rows[0].edges, 1);
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn 删人随行天然带走affil_势力表不受扰() {
        let (d, cast_fn) = t005_files("del-people");
        let mut facs = fixture();
        faction_save(&cast_fn, &mut facs).unwrap();
        let mut cast2 = load_file(&cast_fn).unwrap();
        // UI 删人＝载荷里那行整个没了，affil 随行消失
        cast2["people"] = json!([{"name":"人物甲","aliases":[],"affil":[
            {"f":"势力甲","act":"加入","day":3,"no":1}
        ]}]);
        let payload =
            json!({"factions": facs["factions"].clone(), "fedges": facs["fedges"].clone()});
        let (ok, notes) = cast_save_faction_payload(&cast_fn, &cast2, &payload);
        assert!(ok, "应保存成功：{notes:?}");
        let back = load_file(&cast_fn).unwrap();
        assert_eq!(arr(&back, "people").len(), 1, "人物乙已删");
        assert_eq!(
            arr(&back["people"][0], "affil").len(),
            1,
            "留下的行只带自己的事件，被删行的 affil 随行消失"
        );
        assert_eq!(s(&arr(&back["people"][0], "affil")[0], "f"), "势力甲");
        let fac_back = faction_load(&cast_fn).0;
        assert_eq!(arr(&fac_back, "factions").len(), 3, "删人不碰势力表");
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn 载荷没带note键沿用旧说明_带空串是有意清空() {
        let (d, cast_fn) = t005_files("note-carry");
        let mut facs = fixture();
        facs["note"] = json!("旧的状态说明");
        faction_save(&cast_fn, &mut facs).unwrap();
        let cast2 = load_file(&cast_fn).unwrap();
        // 载荷不含 note 键 → 沿用旧说明
        let payload =
            json!({"factions": facs["factions"].clone(), "fedges": facs["fedges"].clone()});
        let (ok, _n) = cast_save_faction_payload(&cast_fn, &cast2, &payload);
        assert!(ok);
        assert_eq!(s(&faction_load(&cast_fn).0, "note"), "旧的状态说明");
        // 载荷含空串 → 有意清空
        let payload2 = json!({"factions": facs["factions"].clone(), "fedges": [], "note": ""});
        let (ok2, _) = cast_save_faction_payload(&cast_fn, &cast2, &payload2);
        assert!(ok2);
        assert_eq!(s(&faction_load(&cast_fn).0, "note"), "");
        std::fs::remove_dir_all(d).ok();
    }

    #[test]
    fn 硬编码守卫_四源文件与提示词常量不含具体作品专名() {
        // 具体作品专有名词（不可能作为通用词出现）；脱敏夹具「人物甲/势力甲/测试书甲/第N章/小夏」不在其列
        // 字面量拆分书写，避免本测试文件自身包含完整专名触发 include_str 自引用
        const BANNED: &[&str] = &[
            concat!("郭", "靖"),
            concat!("黄", "蓉"),
            concat!("萧", "炎"),
            concat!("唐", "三"),
            concat!("令狐", "冲"),
            concat!("青云", "门"),
            concat!("丐", "帮"),
            concat!("武当", "派"),
            concat!("小龙", "女"),
            concat!("王语", "嫣"),
        ];
        let sources: &[(&str, &str)] = &[
            ("faction.rs", include_str!("faction.rs")),
            ("update.rs", include_str!("update.rs")),
            (
                "with_cast_in_import.rs",
                include_str!("../novel/n08/with_cast_in_import.rs"),
            ),
            ("prompt_graph.rs", include_str!("prompt_graph.rs")),
        ];
        for (name, text) in sources {
            for w in BANNED {
                assert!(!text.contains(w), "{} 源码含具体作品专名「{}」", name, w);
            }
        }
        // 提示词常量在对应文件中存在，且（由上面的整文件断言）不含任何禁用专名
        assert!(sources[2].1.contains("const FACTION_SYS"));
        assert!(sources[1].1.contains("const CAST_UPDATE_PROMPT"));
    }
}
