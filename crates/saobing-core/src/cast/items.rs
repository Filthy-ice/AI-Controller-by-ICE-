//! cast::items —— 物品账存储与当前值折叠（CHG-012 T-001）
//!
//! 物品账是与人物表同 ckpt_key 配对的独立 JSON 文件，落在
//! `<人物表目录>/物品/<人物表文件名>`，文件内 `kind=="items"` 作机械判别。
//! 当前数量/状态/所在/持有者不存死列，全部由基值＋行内 events 按（故事日,章）折叠推导。
//! 铁律同 CHG-008：本模块只组装/解析/机械守卫，语义判断全在提示词交模型；测试与提示词全脱敏。
use super::*;

// ---------------------------------------------------------------- 受控词表（REQ-002）

/// 类目受控词表；词表外→其他＋备注存原词。
pub const ITEM_CATS: [&str; 6] = ["器物", "装备", "消耗品", "名册", "身体部位", "其他"];
/// 所在受控词表；词表外→在外＋备注存原词。
pub const ITEM_WHERES: [&str; 4] = ["背包", "装备", "存放", "在外"];
/// 状态受控词表；词表外→原词照记＋警告（状态允许书内自造词）。
pub const ITEM_STATES: [&str; 7] = ["完好", "使用中", "磨损", "损坏", "耗尽", "封存", "遗失"];
/// 定位受控词表；词表外或缺失→普通。
pub const ITEM_POS: [&str; 4] = ["贯穿", "重要", "普通", "可有可无"];
/// 事件动作受控词表（REQ-004）；词表外→原词照记＋警告。
pub const ITEM_ACTS: [&str; 18] = [
    "获得", "消耗", "补充", "使用", "停用", "装备", "卸下", "磨损", "修复", "转移", "封存", "遗失",
    "借取", "归还", "入册", "除册", "受损", "痊愈",
];

fn in_list(list: &[&str], v: &str) -> bool {
    list.iter().any(|x| *x == v)
}

/// 类目落回：词表外→其他，返回 (类目, 原词备注)。
pub fn item_norm_cat(v: &str) -> (String, Option<String>) {
    let t = v.trim();
    if t.is_empty() {
        return ("其他".into(), None);
    }
    if in_list(&ITEM_CATS, t) {
        (t.to_string(), None)
    } else {
        ("其他".into(), Some(format!("类目词表外：{t}")))
    }
}

/// 所在落回：词表外→在外，返回 (所在, 原词备注)。
pub fn item_norm_where(v: &str) -> (String, Option<String>) {
    let t = v.trim();
    if t.is_empty() {
        return ("在外".into(), None);
    }
    if in_list(&ITEM_WHERES, t) {
        (t.to_string(), None)
    } else {
        ("在外".into(), Some(format!("所在词表外：{t}")))
    }
}

/// 定位落回：词表外或缺失→普通。
pub fn item_norm_pos(v: &str) -> String {
    let t = v.trim();
    if in_list(&ITEM_POS, t) {
        t.to_string()
    } else {
        "普通".to_string()
    }
}

/// 状态落回：词表内照记；词表外原词照记并回警告（状态允许书内自造词）；空→完好缺省。
pub fn item_norm_state(v: &str) -> (String, Option<String>) {
    let t = v.trim();
    if t.is_empty() {
        return ("完好".into(), None);
    }
    if in_list(&ITEM_STATES, t) {
        (t.to_string(), None)
    } else {
        (t.to_string(), Some(format!("状态词表外，原词照记：{t}")))
    }
}

/// 动作落回：词表内照记；词表外原词照记并回警告（事件不丢）。
pub fn item_norm_act(v: &str) -> (String, Option<String>) {
    let t = v.trim();
    if t.is_empty() {
        return (String::new(), None);
    }
    if in_list(&ITEM_ACTS, t) {
        (t.to_string(), None)
    } else {
        (t.to_string(), Some(format!("动作词表外，原词照记：{t}")))
    }
}

// ---------------------------------------------------------------- 文件与骨架

/// 物品账文件路径：由人物表文件路径机械推导（同名、放"物品"子目录）。
pub fn items_file(cast_fn: &Path) -> PathBuf {
    cast_fn
        .parent()
        .map(|p| p.join("物品").join(cast_fn.file_name().unwrap_or_default()))
        .unwrap_or_else(|| PathBuf::from("物品.json"))
}

/// 空账骨架（文件不存在时的回退值）。
pub fn items_empty() -> Value {
    json!({
        "kind": "items",
        "book": "",
        "key": "",
        "title": "",
        "ts": 0,
        "schema": 1,
        "note": "",
        "items": [],
    })
}

/// 读物品账：不存在→空账骨架；kind!="items"（含人物/势力表误传）→拒读，返回空账＋警告。
pub fn items_load(cast_fn: &Path) -> (Value, Vec<String>) {
    let fn_path = items_file(cast_fn);
    let Some(v) = load_file(&fn_path) else {
        return (items_empty(), Vec::new());
    };
    if s(&v, "kind") != "items" {
        let w = format!(
            "物品账 {} 的 kind 不是 items，已按空账拒读（不把别的表当物品账）",
            fn_path.display()
        );
        return (items_empty(), vec![w]);
    }
    (v, Vec::new())
}

/// 写物品账：照 faction_save 惯例刷 book/key/title＋ts，补 kind/schema 后 pretty 落盘。
pub fn items_save(cast_fn: &Path, items: &Value) -> Result<PathBuf, String> {
    let mut m = items.as_object().cloned().unwrap_or_default();
    if let Some(cast) = load_file(cast_fn) {
        for k in ["book", "key", "title"] {
            let v = s(&cast, k);
            if !v.is_empty() {
                m.insert(k.into(), json!(v));
            }
        }
    }
    m.insert("kind".into(), json!("items"));
    if !m.contains_key("schema") {
        m.insert("schema".into(), json!(1));
    }
    m.insert("ts".into(), json!(now_ts()));
    let fn_path = items_file(cast_fn);
    pretty_write(&fn_path, &Value::Object(m))?;
    Ok(fn_path)
}

/// 是否"已建过"：items 非空或 note 非空（QCK-298 first-version-wins 口径同势力表）。
pub fn items_built(items: &Value) -> bool {
    !arr(items, "items").is_empty() || !s(items, "note").trim().is_empty()
}

/// 模型输出文本提单个 JSON 对象（同 faction_model_json 容错口径）。
pub fn item_model_json(text: &str) -> Option<Value> {
    super::update::_first_json_obj(text)
}

// ---------------------------------------------------------------- 取数容错

/// 模型字段形状容错：数组取字符串项，字符串按常见分隔符机械拆（口径同 faction_str_list）。
fn item_str_list(row: &Value, key: &str) -> Vec<String> {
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

/// 数量容错：整数直接用；字符串滤数字位再 parse（支持负号）；取不到给 0。
fn item_qty_of(row: &Value, keys: &[&str]) -> i64 {
    for k in keys {
        if let Some(v) = row.get(*k) {
            if let Some(n) = v.as_i64() {
                return n;
            }
            if let Some(t) = v.as_str() {
                let cleaned: String = t
                    .chars()
                    .filter(|c| c.is_ascii_digit() || *c == '-')
                    .collect();
                if let Ok(n) = cleaned.parse::<i64>() {
                    return n;
                }
            }
        }
    }
    0
}

/// 章号机械取数（口径同 faction_no_of）。
fn item_no_of(row: &Value) -> i64 {
    let n = i64_of(row, "章号").max(i64_of(row, "no"));
    if n > 0 {
        return n;
    }
    let t: String = s(row, "章号")
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    t.parse::<i64>().unwrap_or(0)
}

/// 故事日机械取数。
fn item_day_of(row: &Value) -> i64 {
    let n = i64_of(row, "故事日").max(i64_of(row, "day"));
    if n > 0 {
        return n;
    }
    let t: String = s(row, "故事日")
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    t.parse::<i64>().unwrap_or(0)
}

// ---------------------------------------------------------------- 当前值折叠（REQ-004）

/// 事件排序键：day>0 优先按 (day,no)；day≤0 有章号按章号排在有日事件之后；
/// 两者皆缺按数组原序垫底（口径同 affil_sort_key）。
fn item_sort_key(ev: &Value, idx: usize) -> (u8, i64, i64, usize) {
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

/// 物品行 events 只读（缺省→空）。
pub fn item_events(row: &Value) -> Vec<Value> {
    arr(row, "events").to_vec()
}

/// CHG-017 REQ-003：「入册」事件机械去重单点——events 里 act=="入册" 的只保留
/// 按折叠排序键 (day,no) 最早一条（同键取先入数组者），其余入册剔除；
/// 非入册事件一律原样保序。归并（扫描同名并行）与写章事件追加两路共用。
pub fn dedup_enroll_events(events: &mut Vec<Value>) {
    let mut best: Option<(usize, (u8, i64, i64, usize))> = None;
    for (i, ev) in events.iter().enumerate() {
        if s(ev, "act") != "入册" {
            continue;
        }
        let key = item_sort_key(ev, i);
        match best {
            None => best = Some((i, key)),
            Some((_, bk)) if key < bk => best = Some((i, key)),
            _ => {}
        }
    }
    if let Some(bi) = best.map(|(i, _)| i) {
        let drop: Vec<usize> = events
            .iter()
            .enumerate()
            .filter(|(i, ev)| s(*ev, "act") == "入册" && *i != bi)
            .map(|(i, _)| i)
            .collect();
        for i in drop.into_iter().rev() {
            events.remove(i);
        }
    }
}

/// 基值＋事件按（day,no）前缀机械折叠出指定时点的当前数量/状态/所在/持有者。
/// qty=qty0+Σdq（将负→夹到 0＋警告）；state=末个 state_to 否则 state0；
/// where=末个 where_to 否则 where0；holders=基值＋people_delta 序贯应用（+/−）；
/// 缺字段＝不变；借取/归还天然只动持有者（折叠从不碰 owner）。
/// 返回 (当前值 {qty,state,where,holders}, 警告)。
pub fn fold_item_current(row: &Value, day: i64, no: i64) -> (Value, Vec<String>) {
    let mut warnings = Vec::new();
    let target = item_sort_key(&json!({"day": day, "no": no}), 0);
    let mut evs: Vec<(u8, i64, i64, usize, Value)> = item_events(row)
        .into_iter()
        .enumerate()
        .map(|(i, ev)| {
            let (g, p, q, idx) = item_sort_key(&ev, i);
            (g, p, q, idx, ev)
        })
        .collect();
    evs.sort_by_key(|(g, p, q, idx, _)| (*g, *p, *q, *idx));
    let mut qty = i64_of(row, "qty0");
    let mut state = s(row, "state0");
    let mut where_ = s(row, "where0");
    let mut holders: Vec<String> = str_arr(row, "holders");
    let mut clamped = false;
    for (g, p, q, _, ev) in evs {
        if (g, p, q) > (target.0, target.1, target.2) {
            break;
        }
        let dq = ev.get("dq").and_then(Value::as_i64).unwrap_or(0);
        if dq != 0 {
            qty += dq;
            if qty < 0 {
                qty = 0;
                clamped = true;
            }
        }
        let st = s(&ev, "state_to");
        if !st.trim().is_empty() {
            state = st;
        }
        let wh = s(&ev, "where_to");
        if !wh.trim().is_empty() {
            where_ = wh;
        }
        for d in arr(&ev, "people_delta") {
            let op = s(d, "op");
            let nm = s(d, "name").trim().to_string();
            if nm.is_empty() {
                continue;
            }
            match op.as_str() {
                "+" => {
                    if !holders.contains(&nm) {
                        holders.push(nm);
                    }
                }
                "-" => {
                    if let Some(pos) = holders.iter().position(|x| *x == nm) {
                        holders.remove(pos);
                    } else {
                        warnings.push(format!("持有者移除「{nm}」未匹配到现有持有者，已忽略"));
                    }
                }
                other => {
                    if !other.is_empty() {
                        warnings.push(format!("持有者变化操作「{other}」不是 +/-，已忽略"));
                    }
                }
            }
        }
    }
    if clamped {
        warnings.push(format!(
            "物品「{}」折叠后数量为负，已夹到 0",
            s(row, "name")
        ));
    }
    if qty < 0 {
        qty = 0;
    }
    (
        json!({"qty": qty, "state": state, "where": where_, "holders": holders}),
        warnings,
    )
}

// ---------------------------------------------------------------- 排名补序（REQ-001）

/// 排名机械补序：缺失（≤0）或重复的行按表内出现序补最小可用正整数，记警告；绝不丢行。
/// 返回警告清单。
pub fn item_fix_ranks(items: &mut Value) -> Vec<String> {
    let mut warnings = Vec::new();
    let mut used: Vec<i64> = Vec::new();
    let n = arr(items, "items").len();
    for i in 0..n {
        let r = i64_of(&items["items"][i], "rank");
        if r > 0 && !used.contains(&r) {
            used.push(r);
        }
    }
    for i in 0..n {
        let row = &items["items"][i];
        let r = i64_of(row, "rank");
        let nm = s(row, "name");
        let need = r <= 0 || {
            // 重复：非首次出现的同名排名要补
            let prior = (0..i).any(|j| i64_of(&items["items"][j], "rank") == r);
            prior
        };
        if need {
            let mut next = 1i64;
            while used.contains(&next) {
                next += 1;
            }
            used.push(next);
            items["items"][i]["rank"] = json!(next);
            let why = if r <= 0 { "缺排名" } else { "排名重复" };
            warnings.push(format!("物品「{nm}」{why}，已机械补为 {next}"));
        }
    }
    warnings
}

// ---------------------------------------------------------------- owner 校验与身体部位推导（REQ-003）

/// 归属人两层校验：type 只认 人物/faction 口径（person|faction|人物|势力 归一为 person|faction），
/// 名字过人物表 canon／势力表 canon 归标准名；查无→ (None, 警告)，行保留。
/// 返回 (Some({type,name}) 或 None, 警告)。
pub fn item_owner_validate(
    typ: &str,
    name: &str,
    cast: &Value,
    facs: &Value,
) -> (Option<Value>, Vec<String>) {
    let mut warnings = Vec::new();
    let nm = name.trim();
    if nm.is_empty() {
        return (None, warnings);
    }
    let t = match typ.trim() {
        "person" | "人物" => "person",
        "faction" | "势力" => "faction",
        other => {
            // 类型没报/报歪：先按名字在两张表里查（人物表优先），查得用查得的类型
            let pc = _cast_canon(arr(cast, "people"));
            let fc = faction_canon(facs);
            if pc.contains_key(nm) {
                "person"
            } else if fc.contains_key(nm) {
                "faction"
            } else {
                warnings.push(format!(
                    "归属人「{nm}」的类型「{other}」认不了且两张表都查无，已拒收"
                ));
                return (None, warnings);
            }
        }
    };
    let std = if t == "person" {
        let pc = _cast_canon(arr(cast, "people"));
        pc.get(nm).cloned()
    } else {
        let fc = faction_canon(facs);
        fc.get(nm).cloned()
    };
    match std {
        Some(std) => (Some(json!({"type": t, "name": std})), warnings),
        None => {
            let tab = if t == "person" {
                "人物表"
            } else {
                "势力表"
            };
            warnings.push(format!("归属人「{nm}」不在{tab}，已拒收该归属（行保留）"));
            (None, warnings)
        }
    }
}

/// QCK-313：手动保存路/装载对账的归属类型×名字交叉校验（与提取路 item_owner_validate 同口径）：
/// 遍历 items 行，owner 非 null 时过 item_owner_validate——查无→owner 置 null＋警告（行保留）；
/// 命中→用归一后的 {type,name} 替换（别称归标准名）。纯函数：只改传入的账对象，不碰盘。
/// 空名 owner 只置空不另报警（形状闸归 item_validate）。
pub fn item_owner_crosscheck(its: &mut Value, cast: &Value, facs: &Value) -> Vec<String> {
    let mut warnings = Vec::new();
    let rows = match its.get_mut("items").and_then(Value::as_array_mut) {
        Some(a) => a,
        None => return warnings,
    };
    for row in rows.iter_mut() {
        let Some(o) = row.get("owner").filter(|v| v.is_object()) else {
            continue;
        };
        let typ = s(o, "type");
        let onm = s(o, "name").trim().to_string();
        let iname = s(row, "name");
        let (fixed, _) = item_owner_validate(&typ, &onm, cast, facs);
        match fixed {
            Some(v) => {
                if row["owner"] != v {
                    row["owner"] = v;
                }
            }
            None => {
                row["owner"] = json!(null);
                if !onm.is_empty() {
                    let tab = match typ.trim() {
                        "person" | "人物" => "人物表",
                        "faction" | "势力" => "势力表",
                        _ => "人物表与势力表",
                    };
                    warnings.push(format!(
                        "物品「{iname}」的归属人「{onm}」不在{tab}，已置空（行保留）"
                    ));
                }
            }
        }
    }
    warnings
}

/// 身体部位归属推导：持有者的配偶优先、否则主人（从关系表边推：rel/角色词
/// 认通用称谓词表），再否则 None。配偶判定＝rel 为夫妻/夫妇 或角色词含丈夫/妻子/配偶。
/// 主人判定＝rel 为主仆 或该持有者角色为仆人/奴婢/仆从而对方角色为主人。
pub fn derive_body_part_owner(cast: &Value, holder: &str) -> Option<Value> {
    let pc = _cast_canon(arr(cast, "people"));
    let std = pc.get(holder).cloned()?;
    let mut spouse: Option<String> = None;
    let mut master: Option<String> = None;
    for e in arr(cast, "edges") {
        let a = pc.get(&s(e, "a")).cloned().unwrap_or_else(|| s(e, "a"));
        let b = pc.get(&s(e, "b")).cloned().unwrap_or_else(|| s(e, "b"));
        let rel = s(e, "rel");
        let ar = s(e, "ar");
        let br = s(e, "br");
        if a == std || b == std {
            let other = if a == std { &b } else { &a };
            // 配偶：关系词 夫妻/夫妇，或两端角色词都是配偶称谓
            let spousish = rel == "夫妻" || rel == "夫妇" || (sp_word(&ar) && sp_word(&br));
            if spousish && spouse.is_none() {
                spouse = Some(other.clone());
            }
            // 主人：关系词 主仆，或一端角色「主人」另一端仆从角色
            let this_role = if a == std { &ar } else { &br };
            let other_role = if a == std { &br } else { &ar };
            let masterish = rel == "主仆"
                || sp_master_roles(&ar, &br)
                || (other_role == "主人"
                    && ["仆人", "奴婢", "仆从", "婢女", "下人"].contains(&this_role.trim()));
            if masterish && master.is_none() {
                master = Some(other.clone());
            }
        }
    }
    let picked = spouse.or(master)?;
    Some(json!({"type": "person", "name": picked}))
}

/// 配偶角色词（通用称谓，不涉书名/人名）。
fn sp_word(w: &str) -> bool {
    ["丈夫", "妻子", "配偶", "夫君", "娘子", "老婆", "老公"].contains(&w.trim())
}

/// 角色词成对判主仆（通用称谓，不涉书名/人名）。
fn sp_master_roles(ar: &str, br: &str) -> bool {
    let master_words = ["主人", "老爷", "夫人"];
    let servant_words = ["仆人", "奴婢", "仆从", "婢女", "下人"];
    (master_words.contains(&ar.trim()) && servant_words.contains(&br.trim()))
        || (master_words.contains(&br.trim()) && servant_words.contains(&ar.trim()))
}

// ---------------------------------------------------------------- 行构建（导入/补丁共用）

/// 一行模型物品输出 → 规整物品行（词表落回＋持有者归名＋owner 校验＋身体部位推导）。
/// `text` 非空时逐字核「原文」依据，对不上记警告。返回 (行, 警告)。
fn item_row_from_model(
    r: &Value,
    cast: &Value,
    facs: &Value,
    text: &str,
) -> (Option<Value>, Vec<String>) {
    let mut warnings = Vec::new();
    if !r.is_object() {
        warnings.push("物品行不是对象，已跳过".to_string());
        return (None, warnings);
    }
    let nm = cast_short(s(r, "名称").trim(), 20);
    if nm.is_empty() {
        warnings.push("物品行没给名称，已跳过".to_string());
        return (None, warnings);
    }
    let (cat, cat_fb) = item_norm_cat(&s(r, "类目"));
    let (where0, where_fb) = item_norm_where(&s(r, "所在"));
    let (state0, state_w) = item_norm_state(&s(r, "状态"));
    let pos = item_norm_pos(&s(r, "定位"));
    let mut note_bits: Vec<String> = Vec::new();
    for fb in [cat_fb, where_fb, state_w] {
        if let Some(f) = fb {
            note_bits.push(f);
        }
    }
    let pc = _cast_canon(arr(cast, "people"));
    let mut holders: Vec<String> = Vec::new();
    for h in item_str_list(r, "持有者") {
        let std = pc.get(&h).cloned().unwrap_or_else(|| h.clone());
        if !pc.contains_key(&h) {
            warnings.push(format!("物品「{nm}」的持有者「{h}」不在人物表，按原词记录"));
        }
        if !holders.contains(&std) {
            holders.push(std);
        }
    }
    let (owner, ow) = item_owner_validate(&s(r, "归属人类型"), &s(r, "归属人"), cast, facs);
    warnings.extend(ow);
    // 身体部位没报归属人→从关系表推：配偶优先否则主人
    let owner = match owner {
        Some(o) => Some(o),
        None if cat == "身体部位" => {
            let derived = holders.iter().find_map(|h| derive_body_part_owner(cast, h));
            if derived.is_none() && !holders.is_empty() {
                warnings.push(format!(
                    "身体部位「{nm}」的归属人推不出（关系表里持有者没有配偶/主人），留空"
                ));
            }
            derived
        }
        None => None,
    };
    let cue = s(r, "原文").trim().to_string();
    if !cue.is_empty() && !text.is_empty() && !_cast_cue_ok(text, &cue) {
        warnings.push(format!(
            "物品「{nm}」的原文依据逐字对不上原文，已保留并记警告",
        ));
    }
    let mut note = note_bits.join("；");
    let rn_raw = s(r, "备注");
    let rn = rn_raw.trim();
    if !rn.is_empty() {
        note = if note.is_empty() {
            rn.to_string()
        } else {
            format!("{note}；{rn}")
        };
    }
    let rank = item_qty_of(r, &["排名", "rank"]);
    // CHG-017 REQ-003：初始提取为每件物品落一条「入册」事件——day/no＝模型判定的
    // 首现日/首现章（缺省/负数夹 0），dq=0、不改状态与所在、不动持有者，cue＝该行原文依据。
    // 折叠语义不变（fold_item_current 对 state_to/where_to 空与 dq=0 均为恒等）。
    let first_no = item_qty_of(r, &["首现章", "no"]).max(0);
    let first_day = item_qty_of(r, &["首现日", "day"]).max(0);
    let enroll = json!({
        "day": first_day,
        "no": first_no,
        "act": "入册",
        "dq": 0,
        "state_to": "",
        "where_to": "",
        "people_delta": [],
        "cue": cue,
    });
    let row = json!({
        "name": nm,
        "cat": cat,
        "grade": s(r, "品级").trim(),
        "qty0": item_qty_of(r, &["数量", "qty"]).max(0),
        "state0": state0,
        "where0": where0,
        // QCK-334：槽位注记（受控词表＝槽位名照抄；空串＝非槽位物品进背包区）。
        // 词表约束在提取提示词与 UI 下拉，不在数据层做硬校验。
        "slot": s(r, "槽位").trim(),
        "holders": holders,
        "owner": owner,
        "desc": s(r, "描述").trim(),
        "pos": pos,
        "rank": if rank > 0 { json!(rank) } else { json!(0) },
        "note": note,
        "events": [enroll],
    });
    (Some(row), warnings)
}

/// 一行模型事件输出 → 规整 event（动作落回＋持有者变化归名＋依据缺失警告）。
fn item_event_from_model(
    r: &Value,
    cast: &Value,
    no: i64,
    day: i64,
    text: &str,
    item_name: &str,
) -> (Option<Value>, Vec<String>) {
    let mut warnings = Vec::new();
    if !r.is_object() {
        warnings.push("物品事件行不是对象，已跳过".to_string());
        return (None, warnings);
    }
    let (act, act_w) = item_norm_act(&s(r, "动作"));
    if let Some(w) = act_w {
        warnings.push(format!("物品「{item_name}」事件{w}"));
    }
    if act.is_empty() {
        warnings.push(format!("物品「{item_name}」事件没给动作，已跳过"));
        return (None, warnings);
    }
    let pc = _cast_canon(arr(cast, "people"));
    let mut deltas: Vec<Value> = Vec::new();
    for h in item_str_list(r, "持有者增加") {
        let std = pc.get(&h).cloned().unwrap_or_else(|| h.clone());
        if !pc.contains_key(&h) {
            warnings.push(format!("事件里持有者「{h}」不在人物表，按原词记录"));
        }
        deltas.push(json!({"op": "+", "name": std}));
    }
    for h in item_str_list(r, "持有者减少") {
        let std = pc.get(&h).cloned().unwrap_or_else(|| h.clone());
        if !pc.contains_key(&h) {
            warnings.push(format!("事件里持有者「{h}」不在人物表，按原词记录"));
        }
        deltas.push(json!({"op": "-", "name": std}));
    }
    let (state_to, _) = item_norm_state(&s(r, "状态至"));
    let state_to = if s(r, "状态至").trim().is_empty() {
        String::new()
    } else {
        state_to
    };
    let (where_to, _) = item_norm_where(&s(r, "所在至"));
    let where_to = if s(r, "所在至").trim().is_empty() {
        String::new()
    } else {
        where_to
    };
    let cue = s(r, "原文").trim().to_string();
    if cue.is_empty() {
        warnings.push(format!(
            "物品「{item_name}」事件「{act}」缺原文依据（照口径记警告）"
        ));
    } else if !text.is_empty() && !_cast_cue_ok(text, &cue) {
        warnings.push(format!(
            "物品「{item_name}」事件「{act}」的原文依据逐字对不上，已保留并记警告"
        ));
    }
    let ev_no = item_no_of(r);
    let ev_no = if ev_no > 0 { ev_no } else { no };
    let ev_day = item_day_of(r).max(day);
    let ev = json!({
        "day": ev_day,
        "no": ev_no,
        "act": act,
        "dq": item_qty_of(r, &["数量变化", "dq"]),
        "state_to": state_to,
        "where_to": where_to,
        "people_delta": deltas,
        "cue": cue,
    });
    (Some(ev), warnings)
}

// ---------------------------------------------------------------- 导入：累积与建表（REQ-005）

/// 分批模型输出的整本累积合并（acc 键：有物品结构/物品清单/说明）；
/// "有"粘住不回落；说明按段去重拼接；非对象条目丢弃不炸（模式同 faction_merge_chunk）。
pub fn items_merge_chunk(acc: &mut Value, got: &Value) {
    if !got.is_object() {
        return;
    }
    if s(got, "有物品结构").trim() == "有" {
        if let Some(o) = acc.as_object_mut() {
            o.insert("有物品结构".into(), json!("有"));
        }
    }
    if let Some(dst) = acc.get_mut("物品清单").and_then(Value::as_array_mut) {
        for item in arr(got, "物品清单") {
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

/// QCK-326：同名物品行的机械并账单点（自 build_items_table 同名合并分支原样提出，
/// 行为逐字节不变）：grade/desc/note 空字段后补、rank 取正、owner 空补、holders
/// 并集去重、events 拼接后过 dedup_enroll_events 入册去重。零语义判定；
/// build_items_table 与物品去重（items_dedup::merge_item_groups）两处共用此口径。
pub(crate) fn item_row_merge_into(base: &mut Value, row: &Value) {
    // 同名并行：空字段后补，别的不覆盖（机械并账，绝不丢行）
    for k in ["grade", "desc", "note"] {
        if s(base, k).trim().is_empty() && !s(row, k).trim().is_empty() {
            base[k] = row[k].clone();
        }
    }
    if i64_of(base, "rank") <= 0 && i64_of(row, "rank") > 0 {
        base["rank"] = row["rank"].clone();
    }
    if base.get("owner").map(|v| v.is_null()).unwrap_or(true)
        && !row.get("owner").map(|v| v.is_null()).unwrap_or(true)
    {
        base["owner"] = row["owner"].clone();
    }
    let mut hs = str_arr(base, "holders");
    for h in str_arr(row, "holders") {
        if !hs.contains(&h) {
            hs.push(h);
        }
    }
    base["holders"] = json!(hs);
    // CHG-017：同名行 events 拼接后过入册去重单点（只留最早一条）。
    let mut evs = arr(base, "events").to_vec();
    evs.extend(arr(row, "events").iter().cloned());
    dedup_enroll_events(&mut evs);
    base["events"] = json!(evs);
}

/// 模型整本累积 JSON → 物品账（纯函数，不碰模型与文件系统）。
/// "无物品结构"（含缺字段/坏形状）→ 空账＋note"未检出物品结构…"，绝不硬造；
/// "有" → 建表：同名行先到先得并空字段；排名补序；词表落回与 owner 校验在行构建里做。
/// 返回（物品账，警告清单）。
pub fn build_items_table(
    model: &Value,
    cast: &Value,
    facs: &Value,
    text: &str,
) -> (Value, Vec<String>) {
    let mut warnings = Vec::new();
    let mut its = items_empty();
    if !model.is_object() || s(model, "有物品结构").trim() != "有" {
        let why = s(model, "说明").trim().to_string();
        let why = if why.is_empty() {
            "模型没给说明".to_string()
        } else {
            why
        };
        its["note"] = json!(format!("未检出物品结构：{why}"));
        return (its, warnings);
    }
    let mut rows: Vec<Value> = Vec::new();
    for r in arr(model, "物品清单") {
        let (row, w) = item_row_from_model(r, cast, facs, text);
        warnings.extend(w);
        let Some(mut row) = row else { continue };
        match rows.iter_mut().find(|x| s(x, "name") == s(&row, "name")) {
            Some(base) => {
                // QCK-326：并账语义提为单点 helper（行为与原分支逐字节一致）。
                item_row_merge_into(base, &row);
            }
            None => {
                row["name"] = json!(cast_short(&s(&row, "name"), 20));
                rows.push(row);
            }
        }
    }
    if rows.is_empty() {
        let why = s(model, "说明").trim().to_string();
        its["note"] = json!(if why.is_empty() {
            "检出物品结构但没提出物品行".to_string()
        } else {
            format!("检出物品结构但没提出物品行：{why}")
        });
        return (its, warnings);
    }
    its["items"] = json!(rows);
    warnings.extend(item_fix_ranks(&mut its));
    (its, warnings)
}

// ---------------------------------------------------------------- 写章后补丁（REQ-006）

/// 写章后物品受控补丁并进物品账（纯函数）：
/// - 「新增物品」：整行进账（词表落回＋owner 校验同导入）＋一条"入册"事件；
///   同名已有→不新建，只并空字段，重复入册事件不重收。
/// - 「物品事件」：按物品标准名（trim 全等）找行追加事件；查无→警告不丢事件对象？
///   ——查无该物品→记警告跳过该事件（无行可挂）；只追加不覆盖历史；
///   同 (day,no,act) 完全重复的事件不重收；借取/归还天然只改持有者，owner 一字不动。
/// 模型没报的字段一律不改。返回警告清单。
pub fn apply_items_patch(
    items: &mut Value,
    cast: &Value,
    facs: &Value,
    patch: &Value,
    text: &str,
    no: i64,
    day: i64,
) -> Vec<String> {
    let mut warnings = Vec::new();
    if !patch.is_object() {
        return warnings;
    }
    if items.get("items").and_then(Value::as_array).is_none() {
        items["items"] = json!([]);
    }
    // 一、新增物品
    for r in arr(patch, "新增物品") {
        let (row, w) = item_row_from_model(r, cast, facs, text);
        warnings.extend(w);
        let Some(row) = row else { continue };
        let nm = s(&row, "name");
        let Some(list) = items["items"].as_array_mut() else {
            continue;
        };
        if let Some(base) = list.iter_mut().find(|x| s(x, "name") == nm) {
            for k in ["grade", "desc", "note"] {
                if s(base, k).trim().is_empty() && !s(&row, k).trim().is_empty() {
                    base[k] = row[k].clone();
                }
            }
            continue;
        }
        let mut row = row;
        let (ev, ew) = item_event_from_model(
            &json!({"动作":"入册","原文": s(r, "原文"), "章号": no, "故事日": day}),
            cast,
            no,
            day,
            text,
            &nm,
        );
        warnings.extend(ew);
        if let Some(ev) = ev {
            row["events"] = json!([ev]);
        }
        list.push(row);
    }
    // 二、物品事件追加（只追加不覆盖历史）
    for r in arr(patch, "物品事件") {
        if !r.is_object() {
            warnings.push("物品事件行不是对象，已跳过".to_string());
            continue;
        }
        let nm0 = cast_short(s(r, "物品名称").trim(), 20);
        if nm0.is_empty() {
            warnings.push("物品事件没给物品名称，已跳过".to_string());
            continue;
        }
        let Some(list) = items["items"].as_array_mut() else {
            continue;
        };
        let idx = list.iter().position(|x| s(x, "name") == nm0);
        let Some(idx) = idx else {
            warnings.push(format!("物品「{nm0}」不在物品账，该条事件已跳过"));
            continue;
        };
        let (ev, ew) = item_event_from_model(r, cast, no, day, text, &nm0);
        warnings.extend(ew);
        let Some(ev) = ev else { continue };
        let (en, eno, eact) = (i64_of(&ev, "day"), i64_of(&ev, "no"), s(&ev, "act"));
        if arr(&list[idx], "events")
            .iter()
            .any(|x| i64_of(x, "day") == en && i64_of(x, "no") == eno && s(x, "act") == eact)
        {
            continue;
        }
        if let Some(evs) = list[idx]["events"].as_array_mut() {
            evs.push(ev);
            // CHG-017：写章追加若带"入册"，与扫描归并走同一个去重单点（只留最早一条）。
            dedup_enroll_events(evs);
        }
    }
    warnings
}

// ---------------------------------------------------------------- 保存入口机械守卫（REQ-010 保存侧）

/// 物品账载荷机械校验（每一个写账入口落盘前跑）：
/// items 缺键补空数组；行名 trim，无名丢行＋警告；类目/所在/定位/状态/动作落回；
/// qty 下限 0 夹取＋警告；events 形状归一（day/no/dq 取数、people_delta 剔非法项）；
/// owner 形状归一（type 只认 person|faction，缺→null＋警告）；排名缺失/重复机械补序。
/// 行内其余字段原样保留（保存点语义，不做内容发明）。返回（清洗后的账，警告）。
pub fn item_validate(raw: &Value) -> (Value, Vec<String>) {
    let mut warnings = Vec::new();
    let mut its = raw.as_object().cloned().unwrap_or_default();
    let rows = its
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut kept: Vec<Value> = Vec::new();
    for row in rows {
        if !row.is_object() {
            warnings.push("物品行不是对象，已丢弃".to_string());
            continue;
        }
        let nm = cast_short(s(&row, "name").trim(), 20);
        if nm.is_empty() {
            warnings.push("物品行没给名称，已丢弃".to_string());
            continue;
        }
        let mut r = row.as_object().cloned().unwrap_or_default();
        r.insert("name".into(), json!(nm));
        let (cat, cat_fb) = item_norm_cat(r.get("cat").and_then(Value::as_str).unwrap_or(""));
        let (where0, where_fb) =
            item_norm_where(r.get("where0").and_then(Value::as_str).unwrap_or(""));
        let state0 = r
            .get("state0")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let (state0, state_w) = item_norm_state(&state0);
        let pos = item_norm_pos(r.get("pos").and_then(Value::as_str).unwrap_or(""));
        let mut note_bits: Vec<String> = Vec::new();
        for fb in [cat_fb, where_fb, state_w] {
            if let Some(f) = fb {
                warnings.push(format!("物品「{nm}」{f}"));
                note_bits.push(f);
            }
        }
        let old_note = r
            .get("note")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let joined_fb = note_bits.join("；");
        let note = match (old_note.is_empty(), joined_fb.is_empty()) {
            (true, true) => String::new(),
            (false, true) => old_note.clone(),
            (true, false) => joined_fb,
            (false, false) => {
                if old_note.split('；').any(|p| p.trim() == joined_fb.as_str()) {
                    old_note.clone()
                } else {
                    format!("{old_note}；{joined_fb}")
                }
            }
        };
        r.insert("cat".into(), json!(cat));
        r.insert("where0".into(), json!(where0));
        r.insert("state0".into(), json!(state0));
        r.insert("pos".into(), json!(pos));
        r.insert("note".into(), json!(note));
        // QCK-334：slot 字段仅做字符串类型校验（词表约束在提示词与 UI，不在数据层）。
        let slot = match r.get("slot") {
            Some(Value::String(x)) => x.trim().to_string(),
            None | Some(Value::Null) => String::new(),
            Some(_) => {
                warnings.push(format!("物品「{nm}」槽位注记不是字符串，已清空"));
                String::new()
            }
        };
        r.insert("slot".into(), json!(slot));
        let qty0 = r.get("qty0").and_then(Value::as_i64).unwrap_or(0);
        if qty0 < 0 {
            warnings.push(format!("物品「{nm}」数量基值为负，已夹到 0"));
        }
        r.insert("qty0".into(), json!(qty0.max(0)));
        // holders：字符串数组化＋去重
        let hs: Vec<String> = match r.get("holders") {
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(|x| x.as_str())
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect(),
            _ => Vec::new(),
        };
        let mut hv: Vec<String> = Vec::new();
        for h in hs {
            if !hv.contains(&h) {
                hv.push(h);
            }
        }
        r.insert("holders".into(), json!(hv));
        // owner 形状：null 或 {type∈person|faction,name 非空}
        let owner = match r.get("owner") {
            Some(o) if o.is_object() => {
                let t = s(o, "type");
                let nm2 = s(o, "name").trim().to_string();
                let t2 = match t.trim() {
                    "person" | "人物" => Some("person"),
                    "faction" | "势力" => Some("faction"),
                    _ => None,
                };
                match (t2, nm2.is_empty()) {
                    (Some(t2), false) => Some(json!({"type": t2, "name": nm2})),
                    _ => {
                        warnings.push(format!("物品「{nm}」的归属人形状非法，已置空"));
                        None
                    }
                }
            }
            Some(v) if v.is_null() => None,
            Some(_) => {
                warnings.push(format!("物品「{nm}」的归属人不是对象，已置空"));
                None
            }
            None => None,
        };
        r.insert("owner".into(), owner.map_or(Value::Null, |v| v));
        r.insert(
            "rank".into(),
            json!(item_qty_of(&Value::Object(r.clone()), &["rank", "排名"]).max(0)),
        );
        // events 形状归一
        let evs: Vec<Value> = match r.get("events") {
            Some(Value::Array(a)) => a.clone(),
            _ => Vec::new(),
        };
        let mut kept_evs: Vec<Value> = Vec::new();
        for ev in evs {
            if !ev.is_object() {
                warnings.push(format!("物品「{nm}」的事件不是对象，已丢弃"));
                continue;
            }
            let (act, act_w) = item_norm_act(&s(&ev, "act"));
            if let Some(w) = act_w {
                warnings.push(format!("物品「{nm}」事件{w}"));
            }
            let mut e: serde_json::Map<String, Value> = ev.as_object().cloned().unwrap_or_default();
            e.insert("act".into(), json!(act));
            e.insert(
                "day".into(),
                json!(i64_of(&Value::Object(e.clone()), "day")),
            );
            e.insert("no".into(), json!(i64_of(&Value::Object(e.clone()), "no")));
            e.insert(
                "dq".into(),
                json!(e.get("dq").and_then(Value::as_i64).unwrap_or(0)),
            );
            let deltas: Vec<Value> = match e.get("people_delta") {
                Some(Value::Array(a)) => a
                    .iter()
                    .filter_map(|d| {
                        let op = s(d, "op");
                        let nm2 = s(d, "name").trim().to_string();
                        if !matches!(op.as_str(), "+" | "-") || nm2.is_empty() {
                            warnings.push(format!("物品「{nm}」事件的持有者变化项非法，已丢弃"));
                            return None;
                        }
                        Some(json!({"op": op, "name": nm2}))
                    })
                    .collect(),
                _ => Vec::new(),
            };
            e.insert("people_delta".into(), json!(deltas));
            kept_evs.push(Value::Object(e));
        }
        r.insert("events".into(), json!(kept_evs));
        kept.push(Value::Object(r));
    }
    its.insert("items".into(), json!(kept));
    let mut out = Value::Object(its);
    warnings.extend(item_fix_ranks(&mut out));
    (out, warnings)
}

// ---------------------------------------------------------------- cast_view 展示块（core 侧）

/// 每行附（day,no）折叠出的当前值（同 affil_derived 口径，展示不丢行）。
pub fn items_current_table(items: &Value, day: i64, no: i64) -> (Value, Vec<String>) {
    let mut warnings = Vec::new();
    let mut rows: Vec<Value> = Vec::new();
    for row in arr(items, "items") {
        let (cur, w) = fold_item_current(row, day, no);
        warnings.extend(w);
        let mut r = row.as_object().cloned().unwrap_or_default();
        for (k, v) in cur.as_object().map(|o| o.iter()).into_iter().flatten() {
            r.insert(k.clone(), v.clone());
        }
        rows.push(Value::Object(r));
    }
    (json!(rows), warnings)
}

/// cast_view 的物品扩展块（core 侧）：盘上原表＋按 (day,no) 折叠的展示行＋元信息。
/// 物品文件不存在→空账（items 空数组，items_exists=false），旧前端读不到新键也不炸。
pub fn items_view_block(cast_fn: &Path, day: i64, no: i64) -> Value {
    let (its, warns) = items_load(cast_fn);
    let (cur, cw) = items_current_table(&its, day, no);
    let mut all_warns = warns;
    all_warns.extend(cw);
    // QCK-313：装载只读对账——同 crosscheck 判据查 owner 类型×名字错配，只在 clone 上跑不改数据。
    let cast_now = load_file(cast_fn).unwrap_or_else(|| json!({"people": [], "edges": []}));
    let facs_now = faction_load(cast_fn).0;
    let mut probe = its.clone();
    let recheck = item_owner_crosscheck(&mut probe, &cast_now, &facs_now);
    json!({
        "items": its.get("items").cloned().unwrap_or_else(|| json!([])),
        "items_current": cur,
        "items_exists": items_file(cast_fn).is_file(),
        "items_note": s(&its, "note"),
        "items_warnings": all_warns,
        "items_owner_recheck": recheck,
    })
}

/// cast_save 带物品载荷的 core 侧一次落两文件（照 cast_save_faction_payload 模式）：
/// 改前对人物表与物品账各 snap_save（独立树互不串；物品文件不存在则跳过）；
/// 载荷过 item_validate 机械守卫；载荷没带 note 键＝沿用旧账说明。
/// 返回 (成功?, 给用户的提示清单)。
pub fn cast_save_item_payload(fp: &Path, cast: &Value, items_in: &Value) -> (bool, Vec<String>) {
    let mut notes: Vec<String> = Vec::new();
    let ifp = items_file(fp);
    let had_items = ifp.is_file();
    let old_items = if had_items {
        items_load(fp).0
    } else {
        items_empty()
    };
    let mut payload = items_in.as_object().cloned().unwrap_or_default();
    if !payload.contains_key("note") {
        let old_note = s(&old_items, "note");
        if !old_note.is_empty() {
            payload.insert("note".into(), json!(old_note));
        }
    }
    let (mut its, mut warns) = item_validate(&Value::Object(payload));
    // QCK-313：落盘前交叉闸——owner 类型×名字对照人物表/势力表（本分支无 fac 载荷，盘上势力表即当前）。
    warns.extend(item_owner_crosscheck(&mut its, cast, &faction_load(fp).0));
    for w in warns.iter().take(6) {
        notes.push(format!("物品账机械修正：{w}"));
    }
    if warns.len() > 6 {
        notes.push(format!("物品账机械修正另有 {} 条", warns.len() - 6));
    }
    let (ok1, m1, _) = snap_save(fp, "物品改动前自动留底");
    if !ok1 {
        return (false, vec![format!("人物表改动前留底失败：{m1}")]);
    }
    if had_items {
        let (ok2, m2, _) = snap_save(&ifp, "物品账改动前自动留底");
        if !ok2 {
            return (false, vec![format!("物品账改动前留底失败：{m2}")]);
        }
    }
    if let Err(e) = save_file(fp, cast) {
        return (false, vec![format!("人物表没保存成：{e}")]);
    }
    if let Err(e) = items_save(fp, &its) {
        return (false, vec![format!("物品账没保存成：{e}")]);
    }
    (true, notes)
}

/// QCK-274 同款守卫：导入/排程用的物品账内存临时副本——只 clone，绝不写盘。
pub fn novel_items_temp_copy(novel_root: &Path, style_root: &Path, name: &str) -> Option<Value> {
    let src = book_src(novel_root, style_root, name)?;
    let cast_fn = cast_file(style_root, &src);
    let fp = items_file(&cast_fn);
    if !fp.is_file() {
        return None;
    }
    let v = load_file(&fp)?;
    if s(&v, "kind") != "items" {
        return None;
    }
    Some(v)
}

// ---------------------------------------------------------------- 单测（全脱敏夹具）

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let d =
            std::env::temp_dir().join(format!("chg012-items-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn fixture_cast() -> Value {
        json!({
            "book": "/tmp/测试书甲.txt",
            "key": "表一",
            "title": "测试书甲.txt",
            "people": [
                {"name":"人物甲","aliases":["甲哥"],"sex":"男"},
                {"name":"人物乙","aliases":["乙"],"sex":"女"},
                {"name":"人物丙","aliases":[],"sex":"男"}
            ],
            "edges": [
                {"a":"人物甲","ar":"丈夫","b":"人物乙","br":"妻子","rel":"夫妻"},
                {"a":"人物丙","ar":"主人","b":"人物甲","br":"仆人","rel":"主仆"}
            ]
        })
    }

    fn fixture_items() -> Value {
        json!({
            "kind": "items",
            "book": "/tmp/测试书甲.txt",
            "key": "表一",
            "title": "测试书甲.txt",
            "ts": 0,
            "schema": 1,
            "note": "",
            "items": [
                {"name":"物品甲","cat":"器物","grade":"品级一","qty0":1,"state0":"完好","where0":"背包",
                 "holders":["人物甲"],"owner":{"type":"person","name":"人物甲"},"desc":"描述甲","pos":"贯穿","rank":1,"note":"","events":[]},
                {"name":"物品乙","cat":"消耗品","grade":"","qty0":5,"state0":"完好","where0":"背包",
                 "holders":["人物甲","人物乙"],"owner":null,"desc":"","pos":"普通","rank":0,"note":"","events":[]},
                {"name":"部位甲","cat":"身体部位","grade":"","qty0":1,"state0":"完好","where0":"装备",
                 "holders":["人物甲"],"owner":null,"desc":"","pos":"可有可无","rank":0,"note":"","events":[]}
            ]
        })
    }

    #[test]
    fn 建账存取往返与kind拒读() {
        let d = tmp_dir("rw");
        let cast_fn = d.join("表一.json");
        pretty_write(&cast_fn, &fixture_cast()).unwrap();
        // 不存在→空账骨架
        let (its, warns) = items_load(&cast_fn);
        assert!(warns.is_empty());
        assert_eq!(s(&its, "kind"), "items");
        assert!(its["items"].as_array().unwrap().is_empty());
        // 存盘后路径与往返
        let fac = fixture_items();
        let fn_path = items_save(&cast_fn, &fac).unwrap();
        assert_eq!(fn_path, items_file(&cast_fn));
        assert_eq!(fn_path.parent().unwrap().file_name().unwrap(), "物品");
        let (back, warns) = items_load(&cast_fn);
        assert!(warns.is_empty());
        assert_eq!(back["items"].as_array().unwrap().len(), 3);
        assert_eq!(s(&back, "book"), "/tmp/测试书甲.txt");
        // 物品路径上放一份势力表形状文件→拒读
        let wrong = json!({"kind":"factions","factions":[]});
        pretty_write(&items_file(&cast_fn), &wrong).unwrap();
        let (back2, warns2) = items_load(&cast_fn);
        assert_eq!(warns2.len(), 1, "应记拒读警告：{warns2:?}");
        assert!(back2["items"].as_array().unwrap().is_empty());
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 词表四类落回各一支() {
        // 类目外→其他＋备注原词
        let (cat, fb) = item_norm_cat("自造类目");
        assert_eq!(cat, "其他");
        assert_eq!(fb.unwrap(), "类目词表外：自造类目");
        // 所在外→在外＋备注
        let (wh, fb) = item_norm_where("自造所在");
        assert_eq!(wh, "在外");
        assert!(fb.unwrap().contains("自造所在"));
        // 定位外→普通
        assert_eq!(item_norm_pos("自造定位"), "普通");
        assert_eq!(item_norm_pos(""), "普通");
        assert_eq!(item_norm_pos("贯穿"), "贯穿");
        // 状态保原词＋警示
        let (st, w) = item_norm_state("自造状态");
        assert_eq!(st, "自造状态");
        assert!(w.unwrap().contains("原词照记"));
        // 动作外→原词照记＋警示
        let (act, w) = item_norm_act("自造动作");
        assert_eq!(act, "自造动作");
        assert!(w.is_some());
    }

    #[test]
    fn 折叠_消耗补充与负数夹取() {
        let row = json!({
            "name":"物品乙","qty0":5,"state0":"完好","where0":"背包","holders":["人物甲"],
            "events":[
                {"day":3,"no":30,"act":"消耗","dq":-2,"cue":"依据"},
                {"day":4,"no":40,"act":"补充","dq":1,"cue":"依据"},
                {"day":5,"no":50,"act":"消耗","dq":-9,"cue":"依据"}
            ]
        });
        let (cur, w) = fold_item_current(&row, 3, 30);
        assert_eq!(i64_of(&cur, "qty"), 3, "故事日3 消耗 2：{cur}");
        let (cur, w2) = fold_item_current(&row, 5, 50);
        assert_eq!(i64_of(&cur, "qty"), 0, "负数夹 0：{cur}");
        assert!(
            w2.iter().chain(w.iter()).any(|x| x.contains("夹到 0")),
            "应有夹取警告：{w2:?}"
        );
        // 只折到该时点及之前
        let (cur, _) = fold_item_current(&row, 2, 29);
        assert_eq!(i64_of(&cur, "qty"), 5);
    }

    #[test]
    fn 折叠_磨损修复状态转移与多持有者() {
        let row = json!({
            "name":"物品甲","qty0":1,"state0":"完好","where0":"背包","holders":["人物甲"],
            "events":[
                {"day":2,"no":20,"act":"装备","state_to":"使用中","where_to":"装备",
                 "people_delta":[{"op":"+","name":"人物乙"}],"cue":"依据"},
                {"day":3,"no":30,"act":"磨损","state_to":"磨损","cue":"依据"},
                {"day":4,"no":40,"act":"修复","state_to":"完好","cue":"依据"},
                {"day":4,"no":41,"act":"转移","where_to":"存放",
                 "people_delta":[{"op":"-","name":"人物甲"}],"cue":"依据"}
            ]
        });
        let (cur, w) = fold_item_current(&row, 4, 41);
        assert_eq!(s(&cur, "state"), "完好", "末个 state_to 生效：{cur}");
        assert_eq!(s(&cur, "where"), "存放");
        let hs: Vec<String> = cur["holders"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect();
        assert_eq!(hs, vec!["人物乙"]);
        assert!(w.is_empty(), "不该有警告：{w:?}");
        // 中途时点：故事日3 还是磨损
        let (cur3, _) = fold_item_current(&row, 3, 30);
        assert_eq!(s(&cur3, "state"), "磨损");
    }

    #[test]
    fn 折叠_借取归还只动持有者且owner不变() {
        let row = json!({
            "name":"物品甲","qty0":1,"state0":"完好","where0":"背包","holders":["人物甲"],
            "owner":{"type":"faction","name":"势力甲"},
            "events":[
                {"day":2,"no":20,"act":"借取","people_delta":[{"op":"+","name":"人物乙"}],"cue":"依据"},
                {"day":3,"no":30,"act":"归还","people_delta":[{"op":"-","name":"人物乙"},{"op":"+","name":"人物甲"}],"cue":"依据"}
            ]
        });
        let (cur, _) = fold_item_current(&row, 2, 20);
        let hs: Vec<String> = cur["holders"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect();
        assert_eq!(hs, vec!["人物甲", "人物乙"]);
        let (cur3, _) = fold_item_current(&row, 3, 30);
        let hs3: Vec<String> = cur3["holders"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_str().unwrap().to_string())
            .collect();
        assert_eq!(hs3, vec!["人物甲"]);
        // 折叠不碰 owner：原行 owner 原样
        assert_eq!(s(&row["owner"], "name"), "势力甲");
    }

    #[test]
    fn 身体部位归属推导配偶优先否则主人() {
        let cast = fixture_cast();
        // 人物甲：配偶 人物乙、主人 人物丙 → 配偶优先
        let o = derive_body_part_owner(&cast, "人物甲").expect("应推出配偶");
        assert_eq!(s(&o, "name"), "人物乙");
        assert_eq!(s(&o, "type"), "person");
        // 人物乙没有配偶以外的主人关系（其配偶即甲）
        let o2 = derive_body_part_owner(&cast, "人物乙").expect("配偶回推甲");
        assert_eq!(s(&o2, "name"), "人物甲");
    }

    #[test]
    fn owner校验_势力归属与查无警告() {
        let cast = fixture_cast();
        let facs = json!({"factions":[{"name":"势力甲","aliases":["甲门"]}], "fedges":[]});
        // 势力 owner（暂持场景）
        let (o, w) = item_owner_validate("势力", "甲门", &cast, &facs);
        assert!(w.is_empty());
        assert_eq!(s(o.as_ref().unwrap(), "type"), "faction");
        assert_eq!(s(o.as_ref().unwrap(), "name"), "势力甲");
        // 人物别称归标准名
        let (o2, _) = item_owner_validate("人物", "甲哥", &cast, &facs);
        assert_eq!(s(o2.as_ref().unwrap(), "name"), "人物甲");
        // 查无→警告不丢行（None＋警告）
        let (o3, w3) = item_owner_validate("人物", "不存在的人", &cast, &facs);
        assert!(o3.is_none());
        assert_eq!(w3.len(), 1);
    }

    // ------------------------------------------------ QCK-313 保存路交叉闸（全脱敏夹具）

    fn fixture_facs_mem() -> Value {
        json!({"factions":[{"name":"势力甲","aliases":["甲门"]}], "fedges":[]})
    }

    #[test]
    fn crosscheck_归属类型与名字交叉四情形() {
        let cast = fixture_cast();
        let facs = fixture_facs_mem();
        let mut its = json!({"items":[
            {"name":"物品甲","owner":{"type":"faction","name":"人物甲"}},
            {"name":"物品乙","owner":{"type":"person","name":"势力甲"}},
            {"name":"物品丙","owner":{"type":"faction","name":"甲门"}},
            {"name":"物品丁","owner":{"type":"person","name":"甲哥"}},
            {"name":"物品戊","owner":null},
            {"name":"物品己","owner":{"type":"person","name":""}},
        ]});
        let ws = item_owner_crosscheck(&mut its, &cast, &facs);
        let rows = arr(&its, "items");
        // faction＋人物名→置空＋警告
        assert!(
            rows[0]["owner"].is_null(),
            "错配应置空：{}",
            rows[0]["owner"]
        );
        assert!(
            ws.iter().any(|w| w.contains("物品甲")
                && w.contains("势力表")
                && w.contains("已置空（行保留）")),
            "警告文案不符：{ws:?}"
        );
        // person＋势力名→置空
        assert!(rows[1]["owner"].is_null());
        assert!(
            ws.iter()
                .any(|w| w.contains("物品乙") && w.contains("人物表"))
        );
        // 合法 faction（别称归标准名）与合法 person 通过
        assert_eq!(s(&rows[2]["owner"], "name"), "势力甲", "势力别称归标准名");
        assert_eq!(s(&rows[3]["owner"], "name"), "人物甲", "人物别称归标准名");
        // owner null 原样；空名 owner 静默置空不另报警（形状闸归 item_validate）
        assert!(rows[4]["owner"].is_null());
        assert!(rows[5]["owner"].is_null());
        assert_eq!(ws.len(), 2, "合法/null/空名不报警：{ws:?}");
    }

    #[test]
    fn 保存路一_错配owner经payload落盘置空带警告() {
        let d = tmp_dir("xcheck1");
        let cast_fn = d.join("表一.json");
        pretty_write(&cast_fn, &fixture_cast()).unwrap();
        faction_save(&cast_fn, &fixture_facs_mem()).unwrap();
        let payload = json!({"items":[
            {"name":"物品甲","cat":"器物","qty0":1,"owner":{"type":"faction","name":"人物甲"}},
            {"name":"物品乙","cat":"器物","qty0":1,"owner":{"type":"person","name":"人物乙"}},
        ]});
        let (ok, notes) = cast_save_item_payload(&cast_fn, &fixture_cast(), &payload);
        assert!(ok, "保存应成功：{notes:?}");
        let (saved, _) = items_load(&cast_fn);
        let rows = arr(&saved, "items");
        assert_eq!(rows.len(), 2, "行保留不丢：{rows:?}");
        assert!(
            rows[0]["owner"].is_null(),
            "错配落盘应置空：{}",
            rows[0]["owner"]
        );
        assert_eq!(s(&rows[1]["owner"], "name"), "人物乙", "合法归属不回退");
        assert!(
            notes.iter().any(|n| n.contains("物品账机械修正：")
                && n.contains("物品甲")
                && n.contains("已置空")),
            "notes 应含交叉警告：{notes:?}"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 保存路二_三文件分支读新表错配owner落盘置空() {
        let d = tmp_dir("xcheck2");
        let cast_fn = d.join("表一.json");
        pretty_write(&cast_fn, &fixture_cast()).unwrap();
        faction_save(&cast_fn, &fixture_facs_mem()).unwrap();
        let payload = json!({"items":[
            {"name":"物品甲","cat":"器物","qty0":1,"owner":{"type":"person","name":"势力甲"}},
            {"name":"物品乙","cat":"器物","qty0":1,"owner":{"type":"faction","name":"势力甲"}},
        ]});
        let (ok, notes) = super::super::items_guard::items_payload_save_only(&cast_fn, &payload);
        assert!(ok, "保存应成功：{notes:?}");
        let (saved, _) = items_load(&cast_fn);
        let rows = arr(&saved, "items");
        assert!(
            rows[0]["owner"].is_null(),
            "person＋势力名应置空：{}",
            rows[0]["owner"]
        );
        assert_eq!(
            s(&rows[1]["owner"], "name"),
            "势力甲",
            "合法 faction 不回退"
        );
        assert!(
            notes.iter().any(|n| n.contains("物品账机械修正：")
                && n.contains("物品甲")
                && n.contains("人物表")),
            "notes 应含交叉警告：{notes:?}"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 装载对账_items_view_block只读不改盘() {
        let d = tmp_dir("xcheck3");
        let cast_fn = d.join("表一.json");
        pretty_write(&cast_fn, &fixture_cast()).unwrap();
        faction_save(&cast_fn, &fixture_facs_mem()).unwrap();
        // 盘上直接种一条错配 owner（绕开保存闸，模拟存量脏账）
        let dirty = json!({"kind":"items","items":[
            {"name":"物品甲","cat":"器物","qty0":1,"owner":{"type":"faction","name":"人物甲"}},
        ]});
        pretty_write(&items_file(&cast_fn), &dirty).unwrap();
        let blk = items_view_block(&cast_fn, 0, 0);
        let rc = blk["items_owner_recheck"].as_array().unwrap();
        assert_eq!(rc.len(), 1, "应报一处对不上：{rc:?}");
        assert!(rc[0].as_str().unwrap().contains("物品甲"));
        // 只读：盘上账原样未动
        let (back, _) = items_load(&cast_fn);
        let rows = arr(&back, "items");
        assert_eq!(
            s(&rows[0]["owner"], "name"),
            "人物甲",
            "对账不得回写盘上数据"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 建表_有物品路含词表落回与排名补序() {
        let cast = fixture_cast();
        let facs = items_empty(); // 没建势力表：势力归属查无记警告
        let model = json!({
            "有物品结构": "有",
            "物品清单": [
                {"名称":"物品甲","类目":"器物","品级":"品级一","数量":1,"状态":"完好","所在":"背包",
                 "持有者":"甲哥","归属人":"人物甲","归属人类型":"人物","描述":"描述甲","定位":"贯穿","排名":1,"原文":"人物甲持着物品甲"},
                {"名称":"物品乙","类目":"自造类目","数量":"5","状态":"自造状态","所在":"自造所在","定位":"自造定位","原文":""},
                {"名称":"物品丙","类目":"器物","排名":1,"原文":""}
            ],
            "说明": ""
        });
        let (its, warns) =
            build_items_table(&model, &cast, &facs, "人物甲持着物品甲。人物乙拾起物品乙。");
        let rows = arr(&its, "items");
        assert_eq!(rows.len(), 3, "一条不丢：{rows:?}");
        let a = &rows[0];
        assert_eq!(str_arr(a, "holders"), vec!["人物甲"], "别称归标准名");
        assert_eq!(s(a, "pos"), "贯穿");
        assert_eq!(s(&a["owner"], "name"), "人物甲");
        let b = &rows[1];
        assert_eq!(s(b, "cat"), "其他");
        assert!(
            s(b, "note").contains("自造类目"),
            "落回原词进备注：{}",
            s(b, "note")
        );
        assert_eq!(s(b, "where0"), "在外");
        assert_eq!(s(b, "state0"), "自造状态", "状态保原词");
        assert_eq!(s(b, "pos"), "普通");
        assert_eq!(i64_of(b, "qty0"), 5, "字符串数量落数");
        // 排名补序：甲=1 占了，丙重复→补 2，乙缺失→补序
        let ranks: Vec<i64> = rows.iter().map(|r| i64_of(r, "rank")).collect();
        assert!(ranks.iter().all(|x| *x > 0), "排名全落正整数：{ranks:?}");
        assert_eq!(
            ranks.len(),
            ranks.iter().collect::<HashSet<_>>().len(),
            "排名不得重复：{ranks:?}"
        );
        assert!(
            warns.iter().any(|w| w.contains("排名")),
            "应有补序警告：{warns:?}"
        );
    }

    #[test]
    fn 建表_无物品结构留空账不硬造() {
        let cast = fixture_cast();
        let (its, warns) = build_items_table(
            &json!({"有物品结构":"无","说明":"全书只有日常物件，没成账的结构"}),
            &cast,
            &items_empty(),
            "",
        );
        assert!(arr(&its, "items").is_empty());
        assert!(s(&its, "note").contains("未检出物品结构"));
        assert!(warns.is_empty());
        assert!(items_built(&its), "note 非空即算建过（first-version-wins）");
    }

    #[test]
    fn 补丁_新物并入与事件追加不覆盖历史() {
        let cast = fixture_cast();
        let mut its = fixture_items();
        let patch = json!({
            "新增物品": [
                {"名称":"物品丙","类目":"名册","状态":"完好","持有者":"人物丙","原文":"人物丙翻开物品丙"}
            ],
            "物品事件": [
                {"物品名称":"物品乙","动作":"消耗","数量变化":-1,"故事日":6,"章号":60,"原文":"人物甲用掉一份物品乙"},
                {"物品名称":"物品乙","动作":"借取","持有者增加":"乙","故事日":6,"章号":61,"原文":""},
                {"物品名称":"不存在物品","动作":"消耗","数量变化":-1,"原文":""}
            ]
        });
        let warns = apply_items_patch(
            &mut its,
            &cast,
            &items_empty(),
            &patch,
            "人物甲用掉一份物品乙。人物丙翻开物品丙。",
            60,
            6,
        );
        let rows = arr(&its, "items");
        assert_eq!(rows.len(), 4, "新物并入：{rows:?}");
        let b = rows.iter().find(|r| s(r, "name") == "物品乙").unwrap();
        let evs = arr(b, "events");
        assert_eq!(evs.len(), 2, "两条事件追加：{evs:?}");
        assert_eq!(s(&evs[0], "act"), "消耗");
        assert_eq!(i64_of(&evs[0], "day"), 6);
        // 借取的持有者别称归标准名，且 owner 没被动过（乙原本无 owner）
        let deltas = arr(&evs[1], "people_delta");
        assert_eq!(s(&deltas[0], "name"), "人物乙");
        assert!(b.get("owner").map(|o| o.is_null()).unwrap_or(true));
        assert!(
            warns.iter().any(|w| w.contains("不在物品账")),
            "查无物品应有警告：{warns:?}"
        );
        assert!(warns.iter().any(|w| w.contains("缺原文依据")));
        // 再喂同一补丁：事件不重收
        let before = arr(&its["items"][1], "events").len();
        let _ = apply_items_patch(
            &mut its,
            &cast,
            &items_empty(),
            &patch,
            "人物甲用掉一份物品乙。",
            60,
            6,
        );
        assert_eq!(
            arr(&its["items"][1], "events").len(),
            before,
            "重复事件不重收"
        );
    }

    #[test]
    fn 校验守卫_保存入口各回退路() {
        let raw = json!({
            "kind": "items",
            "items": [
                {"name":"物品甲","cat":"自造类目","where0":"自造所在","pos":"自造定位","state0":"自造状态",
                 "qty0":-3,"rank":0,"owner":{"type":"乱","name":"x"},
                 "events":[{"act":"自造动作","dq":"两","people_delta":[{"op":"×","name":"人物甲"},{"op":"+","name":""}]}]},
                {"name":"   "},
                "不是对象"
            ]
        });
        let (its, warns) = item_validate(&raw);
        let rows = arr(&its, "items");
        assert_eq!(rows.len(), 1, "空名与非对象行丢弃：{rows:?}");
        let r = &rows[0];
        assert_eq!(s(r, "cat"), "其他");
        assert_eq!(s(r, "where0"), "在外");
        assert_eq!(s(r, "pos"), "普通");
        assert_eq!(s(r, "state0"), "自造状态");
        assert!(i64_of(r, "qty0") == 0, "负 qty 夹 0");
        assert!(
            r.get("owner").map(|o| o.is_null()).unwrap_or(false),
            "非法 owner 置空"
        );
        assert!(i64_of(r, "rank") > 0, "排名补序");
        let ev = &arr(r, "events")[0];
        assert_eq!(s(ev, "act"), "自造动作", "动作保原词");
        assert_eq!(i64_of(ev, "dq"), 0, "坏 dq 落 0");
        assert!(arr(ev, "people_delta").is_empty(), "非法 delta 剔除");
        assert!(warns.iter().any(|w| w.contains("没给名称")));
        assert!(warns.iter().any(|w| w.contains("归属人形状非法")));
    }

    #[test]
    fn 临时副本只读不写盘() {
        // 静态守卫：临时副本函数体里不得出现任何落盘调用
        let src = include_str!("items.rs");
        let body = src
            .split("pub fn novel_items_temp_copy")
            .nth(1)
            .expect("临时副本函数存在")
            .split("#[cfg(test)]")
            .next()
            .unwrap_or_default();
        for forbidden in ["items_save(", "save_file(", "pretty_write("] {
            assert!(
                !body.contains(forbidden),
                "novel_items_temp_copy 出现落盘调用「{forbidden}」：临时副本必须只存内存"
            );
        }
    }

    #[test]
    fn 累积合并_有字粘住说明去重非对象丢弃() {
        let mut acc = json!({"有物品结构":"无","物品清单":[],"说明":""});
        items_merge_chunk(
            &mut acc,
            &json!({"有物品结构":"有","物品清单":[{"名称":"物品甲"},"不是对象"],"说明":"依据一"}),
        );
        items_merge_chunk(
            &mut acc,
            &json!({"有物品结构":"无","物品清单":[{"名称":"物品乙"}],"说明":"依据一；依据二"}),
        );
        assert_eq!(s(&acc, "有物品结构"), "有", "「有」必须粘住不回落");
        assert_eq!(arr(&acc, "物品清单").len(), 2, "非对象条目丢弃不炸：{acc}");
        // 口径同 faction_merge_chunk：任一段已存在即整段不重复拼
        assert_eq!(
            s(&acc, "说明"),
            "依据一",
            "撞段说明不重复拼：{}",
            s(&acc, "说明")
        );
        items_merge_chunk(
            &mut acc,
            &json!({"有物品结构":"有","物品清单":[],"说明":"依据二"}),
        );
        assert_eq!(
            s(&acc, "说明"),
            "依据一；依据二",
            "新段应拼接：{}",
            s(&acc, "说明")
        );
        items_merge_chunk(&mut acc, &json!("不是对象"));
        assert_eq!(s(&acc, "有物品结构"), "有");
    }

    #[test]
    fn 模型文本提JSON容错() {
        let got =
            item_model_json("前缀废话 {\"有物品结构\":\"有\",\"物品清单\":[]} 后缀废话").unwrap();
        assert_eq!(s(&got, "有物品结构"), "有");
        assert!(item_model_json("根本没有大括号").is_none());
    }

    #[test]
    fn 保存点物品kind计数与还原() {
        let d = tmp_dir("snap");
        let cast_fn = d.join("表一.json");
        pretty_write(&cast_fn, &fixture_cast()).unwrap();
        let ifp = items_file(&cast_fn);
        pretty_write(&ifp, &fixture_items()).unwrap();
        let (ok, msg, ts) = snap_save(&ifp, "测试留底");
        assert!(ok, "物品账保存点应成功：{msg}");
        assert!(
            msg.contains("物品账保存点") && msg.contains("件物品"),
            "计数文案不符：{msg}"
        );
        let rows = snap_list(&ifp);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].people, 3, "行数计数：{rows:?}");
        // 改账后还原
        let mut changed = fixture_items();
        changed["items"].as_array_mut().unwrap().pop();
        pretty_write(&ifp, &changed).unwrap();
        let (ok, msg) = snap_restore_in(&ifp, &ts, &d);
        assert!(ok, "还原应成功：{msg}");
        assert!(msg.contains("物品账已回到保存点"), "还原文案不符：{msg}");
        let (back, _) = items_load(&cast_fn);
        assert_eq!(arr(&back, "items").len(), 3, "还原后行数不符");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 守卫挂齐导入落闸与写章入口() {
        // 每一个势力扫描落闸入口必须同样挂物品提取（守卫不只挂一处）
        let imp = include_str!("../novel/n08/with_cast_in_import.rs");
        // CHG-033：只比流程体（#[cfg(test)] 之后测试模块的直调用例不计入入口数）
        let imp = imp.split("#[cfg(test)]").next().unwrap_or("");
        // QCK-336 新序：势力提取两入口（无记忆路 gate_cast／记忆路 gate_memory 确认后），
        // 两条路都必须再经 gate_faction 落物品提取——物品入口唯一但闸序保证两路都过。
        let f_n = imp.matches("let fnote = extract_factions(").count();
        let i_n = imp.matches("let inote = extract_items(").count();
        assert!(
            f_n == 2 && i_n == 1 && imp.contains("\"gate_faction\" =>"),
            "势力提取入口数 {f_n} 应为 2（gate_cast/gate_memory），物品提取入口数 {i_n} 应为 1（gate_faction）"
        );
        // 写章后对账链：补丁提示词必须含物品两类键与注入占位
        let upd = include_str!("update.rs");
        for needle in ["新增物品", "物品事件", "__ITEMS_BLOCK__", "【现有物品】"] {
            assert!(upd.contains(needle), "写章补丁缺「{needle}」");
        }
        // 落盘前机械守卫：cast_save_item_payload 必须过 item_validate
        let body = src_of_items_file();
        assert!(
            body.contains("item_validate(&Value::Object(payload));"),
            "cast_save_item_payload 没挂 item_validate"
        );
    }

    fn src_of_items_file() -> &'static str {
        include_str!("items.rs")
    }

    #[test]
    fn first_version_wins_建过判据() {
        assert!(!items_built(&items_empty()));
        let mut t = items_empty();
        t["note"] = json!("未检出物品结构：全书无成账物件");
        assert!(items_built(&t), "note 非空＝建过");
        let mut t2 = items_empty();
        t2["items"] = json!([{"name":"物品甲"}]);
        assert!(items_built(&t2));
    }

    // ------------------------------------------------ CHG-017 物品初始入册事件

    #[test]
    fn 行构建_入册事件带与不带首现章日() {
        let cast = fixture_cast();
        let (row_opt, ws) = item_row_from_model(
            &json!({"名称":"物品丁","类目":"器物","数量":2,"状态":"完好","所在":"背包",
                    "原文":"人物甲持着物品丁","首现章":3,"首现日":5}),
            &cast,
            &items_empty(),
            "人物甲持着物品丁。",
        );
        let Some(row) = row_opt else {
            panic!("行应建成：{ws:?}");
        };
        let evs = arr(&row, "events");
        assert_eq!(evs.len(), 1, "初始提取落一条入册：{evs:?}");
        assert_eq!(s(&evs[0], "act"), "入册");
        assert_eq!(i64_of(&evs[0], "day"), 5);
        assert_eq!(i64_of(&evs[0], "no"), 3);
        assert_eq!(i64_of(&evs[0], "dq"), 0);
        assert_eq!(s(&evs[0], "state_to"), "");
        assert_eq!(s(&evs[0], "where_to"), "");
        assert!(arr(&evs[0], "people_delta").is_empty());
        assert_eq!(s(&evs[0], "cue"), "人物甲持着物品丁", "cue＝原文 trim");
        // 不带首现章日：缺省 0；负数夹 0。
        let (Some(row2), _) = item_row_from_model(
            &json!({"名称":"物品戊","类目":"器物","首现章":-2,"首现日":-1}),
            &cast,
            &items_empty(),
            "",
        ) else {
            panic!("行应建成");
        };
        let ev2 = &arr(&row2, "events")[0];
        assert_eq!(i64_of(ev2, "day"), 0, "负数首现日夹 0");
        assert_eq!(i64_of(ev2, "no"), 0, "负数首现章夹 0");
    }

    #[test]
    fn 归并_同名各带入册只留最早且非入册保序() {
        let cast = fixture_cast();
        let model = json!({
            "有物品结构": "有",
            "物品清单": [
                {"名称":"物品甲","类目":"器物","原文":"人物甲持着物品甲","首现章":9,"首现日":12},
                {"名称":"物品甲","类目":"器物","原文":"人物甲持着物品甲","首现章":2,"首现日":3}
            ],
            "说明": ""
        });
        let (its, _) = build_items_table(&model, &cast, &items_empty(), "人物甲持着物品甲。");
        let rows = arr(&its, "items");
        assert_eq!(rows.len(), 1, "同名并一行：{rows:?}");
        let evs = arr(&rows[0], "events");
        assert_eq!(evs.len(), 1, "入册只留最早一条：{evs:?}");
        assert_eq!(i64_of(&evs[0], "day"), 3, "留 (day,no) 最早：{evs:?}");
        assert_eq!(i64_of(&evs[0], "no"), 2);
        // 归并单点直测：非入册事件原样保序。
        let mut mixed = vec![
            json!({"act":"入册","day":8,"no":8}),
            json!({"act":"消耗","day":1,"no":1}),
            json!({"act":"入册","day":2,"no":2}),
        ];
        dedup_enroll_events(&mut mixed);
        assert_eq!(
            mixed.iter().map(|e| s(e, "act")).collect::<Vec<_>>(),
            vec!["消耗", "入册"],
            "非入册保序，入册留最早：{mixed:?}"
        );
        assert_eq!(i64_of(&mixed[1], "day"), 2);
    }

    #[test]
    fn 折叠_入册事件恒等不变() {
        let bare = json!({
            "name":"物品甲","cat":"器物","qty0":3,"state0":"完好","where0":"背包",
            "holders":["人物甲"],"owner":null,"desc":"","pos":"普通","rank":0,"note":"",
            "events": []
        });
        let mut with_enroll = bare.clone();
        with_enroll["events"] = json!([
            {"day":4,"no":40,"act":"入册","dq":0,"state_to":"","where_to":"","people_delta":[],"cue":"句子"}
        ]);
        for (day, no) in [(2i64, 20i64), (4i64, 40i64), (6i64, 60i64)] {
            let (a, wa) = fold_item_current(&bare, day, no);
            let (b, wb) = fold_item_current(&with_enroll, day, no);
            assert_eq!(a, b, "入册事件不许改折叠结果（day={day} no={no}）");
            assert_eq!(wa, wb, "警告也不许多出来");
        }
    }
}
