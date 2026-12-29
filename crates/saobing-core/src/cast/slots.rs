//! cast::slots —— 书级装备槽位定义表（QCK-334 B 票）
//!
//! 槽位表是与人物表同 ckpt_key 配对的独立 JSON 文件，落在
//! `<人物表目录>/槽位/<人物表文件名>`，文件内 `kind=="slots"` 作机械判别。
//! 三层数据：slots（书级槽位定义行）／exc（人物×槽位容量例外行）／
//! occ（占用快照行，纯机械从物品表重算，零模型调用）。
//! 老书零迁移：无文件→空骨架→注入跳过。
use super::*;

// ---------------------------------------------------------------- 文件与骨架

/// 槽位表文件路径：由人物表文件路径机械推导（同名、放"槽位"子目录）。
pub fn slots_file(cast_fn: &Path) -> PathBuf {
    cast_fn
        .parent()
        .map(|p| p.join("槽位").join(cast_fn.file_name().unwrap_or_default()))
        .unwrap_or_else(|| PathBuf::from("槽位.json"))
}

/// 空表骨架（文件不存在时的回退值）。
pub fn slots_empty() -> Value {
    json!({
        "kind": "slots",
        "book": "",
        "key": "",
        "title": "",
        "ts": 0,
        "schema": 1,
        "slots": [],
        "exc": [],
        "occ": [],
        "note": "",
    })
}

/// 读槽位表：不存在→空表骨架；kind!="slots"（含人物/势力/物品表误传）→拒读，
/// 返回空表＋警告，绝不把别的表当槽位表用。
pub fn slots_load(cast_fn: &Path) -> (Value, Vec<String>) {
    let fn_path = slots_file(cast_fn);
    let Some(v) = load_file(&fn_path) else {
        return (slots_empty(), Vec::new());
    };
    if s(&v, "kind") != "slots" {
        let w = format!(
            "槽位表 {} 的 kind 不是 slots，已按空表拒读（不把别的表当槽位表）",
            fn_path.display()
        );
        return (slots_empty(), vec![w]);
    }
    (v, Vec::new())
}

/// 写槽位表：照 faction_save 惯例刷 book/key/title＋ts，补 kind/schema 后 pretty 落盘。
pub fn slots_save(cast_fn: &Path, slots: &Value) -> Result<PathBuf, String> {
    let mut m = slots.as_object().cloned().unwrap_or_default();
    if let Some(cast) = load_file(cast_fn) {
        for k in ["book", "key", "title"] {
            let v = s(&cast, k);
            if !v.is_empty() {
                m.insert(k.into(), json!(v));
            }
        }
    }
    m.insert("kind".into(), json!("slots"));
    if !m.contains_key("schema") {
        m.insert("schema".into(), json!(1));
    }
    m.insert("ts".into(), json!(now_ts()));
    let fn_path = slots_file(cast_fn);
    pretty_write(&fn_path, &Value::Object(m))?;
    Ok(fn_path)
}

// ------------------------------------------------ QCK-335 重提预览通道（REQ-002 最小增量）

/// 重提预览文件路径：由槽位表路径机械推导（同目录，文件名追加 `.重提预览` 后缀）。
pub fn slots_preview_file(cast_fn: &Path) -> PathBuf {
    let sp = slots_file(cast_fn);
    let stem = sp
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_default();
    sp.with_file_name(format!("{stem}.重提预览.json"))
}

/// 纯内存生成提议合并表（预览语义，绝不落盘）：克隆现表后 slots 行按
/// apply_slot_rows 语义合并（新增行加、非 man 行更新、man 行不动），exc 按
/// (who,slot) 键同语义合并，occ 原样保留现表；文件头 kind 改 "slots_preview"。
fn slots_preview_merge(cur: &Value, got_rows: &[Value], got_exc: &[Value]) -> Value {
    let mut pv = cur.clone();
    apply_slot_rows(&mut pv, got_rows, got_exc);
    if let Some(o) = pv.as_object_mut() {
        o.insert("kind".into(), json!("slots_preview"));
        o.insert("ts".into(), json!(now_ts()));
    }
    pv
}

/// 写重提预览：照 slots_save 惯例从人物表刷 book/key/title＋ts，kind 固定
/// "slots_preview"，pretty 落盘到预览路径。
fn slots_preview_save(cast_fn: &Path, pv: &Value) -> Result<PathBuf, String> {
    let mut m = pv.as_object().cloned().unwrap_or_default();
    if let Some(cast) = load_file(cast_fn) {
        for k in ["book", "key", "title"] {
            let v = s(&cast, k);
            if !v.is_empty() {
                m.insert(k.into(), json!(v));
            }
        }
    }
    m.insert("kind".into(), json!("slots_preview"));
    m.insert("ts".into(), json!(now_ts()));
    let fp = slots_preview_file(cast_fn);
    pretty_write(&fp, &Value::Object(m))?;
    Ok(fp)
}

/// 读重提预览：文件不存在→None；kind!="slots_preview"（含正式槽位表误传）→拒读回 None。
pub fn slots_preview_load(cast_fn: &Path) -> Option<Value> {
    let v = load_file(&slots_preview_file(cast_fn))?;
    (s(&v, "kind") == "slots_preview").then_some(v)
}

/// 删重提预览：幂等——文件不存在也返回 true，仅真删失败回 false。
pub fn slots_preview_drop(cast_fn: &Path) -> bool {
    let fp = slots_preview_file(cast_fn);
    if !fp.is_file() {
        return true;
    }
    std::fs::remove_file(&fp).is_ok()
}

// ---------------------------------------------------------------- 校验

/// 容量机械读取：整数 ≥0（数字或纯数字字符串），缺省/非法→0（0＝不限）。
fn slot_cap_of(r: &Value, keys: &[&str]) -> i64 {
    for k in keys {
        match r.get(*k) {
            Some(Value::Number(n)) => return n.as_i64().unwrap_or(0).max(0),
            Some(Value::String(x)) => {
                if let Ok(v) = x.trim().parse::<i64>() {
                    return v.max(0);
                }
            }
            _ => {}
        }
    }
    0
}

/// 槽位表载荷机械校验（保存前跑）：slots/exc/occ 缺键补空数组；
/// 槽位行 name 非空（无名丢行＋警告）＋重名并掉（先到先得）＋cap 整数≥0＋who 字符串数组化；
/// 例外行 who/slot 非空字符串＋(who,slot) 去重；占用行 who/slot 非空字符串＋
/// state ∈ occ|empty|unknown（非法→unknown）＋item 字符串（state=="occ" 且 item 空→unknown）。
/// **不做外键硬校验**（occ 的 who/slot 允许指向已删定义行，判断在 AI/人）。
/// 行内其余字段原样保留（保存点语义，不做内容发明）。返回（清洗后的表，警告）。
pub fn slots_validate(raw: &Value) -> (Value, Vec<String>) {
    let mut warnings = Vec::new();
    let mut m = raw.as_object().cloned().unwrap_or_default();
    for k in ["slots", "exc", "occ"] {
        if m.get(k).and_then(Value::as_array).is_none() {
            m.insert(k.into(), json!([]));
        }
    }
    // 一、槽位定义行
    let rows = m
        .get("slots")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut kept: Vec<Value> = Vec::new();
    let mut names: HashSet<String> = HashSet::new();
    for row in rows {
        let Some(mut r) = row.as_object().cloned() else {
            warnings.push("槽位行不是对象，已丢弃".to_string());
            continue;
        };
        let nm = s(&Value::Object(r.clone()), "name").trim().to_string();
        if nm.is_empty() {
            warnings.push("槽位行没给名称，已丢弃".to_string());
            continue;
        }
        if !names.insert(nm.clone()) {
            warnings.push(format!("槽位「{nm}」重名，重复行已并掉"));
            continue;
        }
        let cap_raw = r.get("cap").cloned().unwrap_or(Value::Null);
        let cap = slot_cap_of(&Value::Object(r.clone()), &["cap"]);
        if !cap_raw.is_null() && cap_raw != json!(cap) && !cap_raw.is_number() {
            warnings.push(format!("槽位「{nm}」容量不是非负整数，已按 0（不限）处理"));
        }
        r.insert("cap".into(), json!(cap));
        let who: Vec<String> = match r.get("who") {
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(|x| x.as_str())
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect(),
            _ => Vec::new(),
        };
        r.insert("who".into(), json!(who));
        for k in ["src", "note"] {
            let v = r
                .get(k)
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            r.insert(k.into(), json!(v));
        }
        kept.push(Value::Object(r));
    }
    m.insert("slots".into(), json!(kept));
    // 二、例外行
    let exc_rows = m
        .get("exc")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut kept_exc: Vec<Value> = Vec::new();
    let mut pairs: HashSet<(String, String)> = HashSet::new();
    for row in exc_rows {
        let Some(mut r) = row.as_object().cloned() else {
            warnings.push("例外行不是对象，已丢弃".to_string());
            continue;
        };
        let who = s(&Value::Object(r.clone()), "who").trim().to_string();
        let slot = s(&Value::Object(r.clone()), "slot").trim().to_string();
        if who.is_empty() || slot.is_empty() {
            warnings.push("例外行缺人物或槽位名，已丢弃".to_string());
            continue;
        }
        if !pairs.insert((who.clone(), slot.clone())) {
            warnings.push(format!("例外「{who}·{slot}」重复，后面的已并掉"));
            continue;
        }
        let cap = slot_cap_of(&Value::Object(r.clone()), &["cap"]);
        r.insert("cap".into(), json!(cap));
        kept_exc.push(Value::Object(r));
    }
    m.insert("exc".into(), json!(kept_exc));
    // 三、占用行（不做外键硬校验）
    let occ_rows = m
        .get("occ")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut kept_occ: Vec<Value> = Vec::new();
    for row in occ_rows {
        let Some(mut r) = row.as_object().cloned() else {
            warnings.push("占用行不是对象，已丢弃".to_string());
            continue;
        };
        let who = s(&Value::Object(r.clone()), "who").trim().to_string();
        let slot = s(&Value::Object(r.clone()), "slot").trim().to_string();
        if who.is_empty() || slot.is_empty() {
            warnings.push("占用行缺人物或槽位名，已丢弃".to_string());
            continue;
        }
        let mut state = s(&Value::Object(r.clone()), "state").trim().to_string();
        if !["occ", "empty", "unknown"].contains(&state.as_str()) {
            warnings.push(format!("占用「{who}·{slot}」状态不合法，已按未知处理"));
            state = "unknown".to_string();
        }
        let item = r
            .get("item")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if state == "occ" && item.is_empty() {
            warnings.push(format!(
                "占用「{who}·{slot}」标了占用却没给物品名，已按未知处理"
            ));
            state = "unknown".to_string();
        }
        r.insert("who".into(), json!(who));
        r.insert("slot".into(), json!(slot));
        r.insert("state".into(), json!(state));
        r.insert(
            "item".into(),
            json!(if state == "occ" { item } else { String::new() }),
        );
        kept_occ.push(Value::Object(r));
    }
    m.insert("occ".into(), json!(kept_occ));
    (Value::Object(m), warnings)
}

// ---------------------------------------------------------------- 视图

/// 容量展示文案：0→"不限"，1→"1（互斥）"，其余原数。
fn slot_cap_disp(cap: i64) -> String {
    match cap {
        0 => "不限".to_string(),
        1 => "1（互斥）".to_string(),
        n => n.to_string(),
    }
}

/// 占用状态展示文案：occ→"占用(物品名)"，empty→"空"，其余→"？"。
fn slot_occ_disp(row: &Value) -> String {
    match s(row, "state").as_str() {
        "occ" => format!("占用({})", s(row, "item")),
        "empty" => "空".to_string(),
        _ => "？".to_string(),
    }
}

/// 槽位表视图文本（小表＋例外行＋占用清单），给 cast_view 与注入共用。
pub fn slots_view_text(slots: &Value) -> String {
    let rows = arr(slots, "slots");
    if rows.is_empty() {
        return String::new();
    }
    let exc = arr(slots, "exc");
    let occ = arr(slots, "occ");
    let mut lines: Vec<String> = Vec::new();
    lines.push("【装备槽位】".to_string());
    for r in rows {
        let nm = s(r, "name");
        if nm.is_empty() {
            continue;
        }
        let who = str_arr(r, "who");
        let mut seg = format!(
            "- {nm}｜容量：{}｜适用：{}",
            slot_cap_disp(slot_cap_of(r, &["cap"])),
            if who.is_empty() {
                "（未标注）".to_string()
            } else {
                who.join("、")
            }
        );
        let note = s(r, "note").trim().to_string();
        if !note.is_empty() {
            seg.push_str(&format!("｜备注：{note}"));
        }
        let ex: Vec<String> = exc
            .iter()
            .filter(|e| s(e, "slot") == nm)
            .map(|e| {
                format!(
                    "{}＝{}",
                    s(e, "who"),
                    slot_cap_disp(slot_cap_of(e, &["cap"]))
                )
            })
            .collect();
        if !ex.is_empty() {
            seg.push_str(&format!("｜例外：{}", ex.join("、")));
        }
        lines.push(seg);
    }
    // 占用清单按人物分组
    let mut people: Vec<String> = Vec::new();
    for o in occ {
        let w = s(o, "who");
        if !w.is_empty() && !people.contains(&w) {
            people.push(w);
        }
    }
    if !people.is_empty() {
        lines.push("【槽位占用】".to_string());
        for w in &people {
            let bits: Vec<String> = occ
                .iter()
                .filter(|o| s(o, "who") == *w)
                .map(|o| format!("{}→{}", s(o, "slot"), slot_occ_disp(o)))
                .collect();
            lines.push(format!("- {w}：{}", bits.join("；")));
        }
    }
    lines.join("\n")
}

/// QCK-337：装备派生视图（纯机械零模型）：按人装备块＋【势力持有】块＋【未归属物品】节。
/// 输入三张已加载的表（人物表/槽位表/物品表），读盘归调用方（与 slots_view_text 同款口径）。
/// 规则：人物顺序照人物表；装备行＝occ state=occ 的"- 槽位：物品名"（空/?不列，man 行读盘即生效）；
/// 背包＝owner.type=person 归该人且不在其 occ item 集合的物品名"、"分隔（无则省略背包行）；
/// 人物行头＝"名字：身份摘要"（kinds 优先于 kind，空则只写名字）；无装备且无背包的人物跳过；
/// 势力持有＝owner.type=faction 按势力名分组"、"罗列，没货跳过；未归属＝owner=null 直接"、"罗列（不按章匹配）；
/// 物品行带非空 holders_now（QCK-337 章时点折叠注记）时，四处物品名输出处追加"（现持：X、Y）"，
/// 匹配逻辑仍用未注记原名；全空→返回空串（注入段整段跳过，老书零影响）。
pub fn equipment_block_text(cast: &Value, slots: &Value, items: &Value) -> String {
    let people = arr(cast, "people");
    let occ = arr(slots, "occ");
    let item_rows = arr(items, "items");
    let canon = _cast_canon(people);
    let norm = |x: &str| -> String {
        let t = x.trim().to_string();
        canon.get(&t).cloned().unwrap_or(t)
    };
    // QCK-337 裁决2：章时点折叠后挂过 holders_now 的行，输出物品名处机械追加"（现持：X、Y）"。
    // 注记只影响显示文本；一切匹配（背包排除 occ 集合等）一律用未注记原名。
    let now_map: HashMap<String, Vec<String>> = item_rows
        .iter()
        .filter_map(|r| {
            let hs = str_arr(r, "holders_now");
            if hs.is_empty() {
                return None;
            }
            let n = s(r, "name").trim().to_string();
            (!n.is_empty()).then(|| (n, hs))
        })
        .collect();
    let ann = |nm: &str| -> String {
        match now_map.get(nm) {
            Some(hs) => format!("{nm}（现持：{}）", hs.join("、")),
            None => nm.to_string(),
        }
    };
    // 一、按人装备块
    let mut person_secs: Vec<String> = Vec::new();
    for p in people {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        let key = norm(&nm);
        let occ_rows: Vec<&Value> = occ
            .iter()
            .filter(|o| s(o, "state") == "occ" && norm(&s(o, "who")) == key)
            .collect();
        let occ_items: Vec<String> = occ_rows
            .iter()
            .map(|o| s(o, "item").trim().to_string())
            .filter(|x| !x.is_empty())
            .collect();
        let mut equip: Vec<String> = Vec::new();
        for o in &occ_rows {
            let it = s(o, "item").trim().to_string();
            if it.is_empty() {
                continue;
            }
            equip.push(format!("- {}：{}", s(o, "slot").trim(), ann(&it)));
        }
        let bag: Vec<String> = item_rows
            .iter()
            .filter_map(|r| {
                let o = r.get("owner").filter(|o| o.is_object())?;
                if s(o, "type") != "person" || norm(&s(o, "name")) != key {
                    return None;
                }
                let inm = s(r, "name").trim().to_string();
                if inm.is_empty() || occ_items.contains(&inm) {
                    return None;
                }
                Some(inm)
            })
            .collect();
        if equip.is_empty() && bag.is_empty() {
            continue;
        }
        let mut ks: Vec<String> = str_arr(p, "kinds")
            .into_iter()
            .filter(|k| !k.is_empty() && *k != "不明")
            .collect();
        if ks.is_empty() {
            let k = s(p, "kind").trim().to_string();
            if !k.is_empty() && k != "不明" {
                ks.push(k);
            }
        }
        let mut lines: Vec<String> = Vec::new();
        lines.push(if ks.is_empty() {
            nm.clone()
        } else {
            format!("{nm}：{}", ks.join("、"))
        });
        if !equip.is_empty() {
            lines.push("装备：".to_string());
            lines.extend(equip);
        }
        if !bag.is_empty() {
            let bag_disp: Vec<String> = bag.iter().map(|x| ann(x)).collect();
            lines.push(format!("背包：{}", bag_disp.join("、")));
        }
        person_secs.push(lines.join("\n"));
    }
    // 二、势力持有块＋三、未归属节（一次遍历物品表）
    let mut fac_secs: Vec<(String, Vec<String>)> = Vec::new();
    let mut unowned: Vec<String> = Vec::new();
    for r in item_rows {
        let inm = s(r, "name").trim().to_string();
        if inm.is_empty() {
            continue;
        }
        match r.get("owner") {
            Some(o) if o.is_object() => {
                if s(o, "type") == "faction" {
                    let f = s(o, "name").trim().to_string();
                    if !f.is_empty() {
                        if let Some(e) = fac_secs.iter_mut().find(|(n, _)| *n == f) {
                            e.1.push(ann(&inm));
                        } else {
                            fac_secs.push((f, vec![ann(&inm)]));
                        }
                    }
                }
            }
            _ => unowned.push(ann(&inm)),
        }
    }
    let mut secs: Vec<String> = Vec::new();
    if !person_secs.is_empty() {
        secs.push(format!("【人物装备】\n{}", person_secs.join("\n\n")));
    }
    if !fac_secs.is_empty() {
        let lines: Vec<String> = fac_secs
            .iter()
            .map(|(f, xs)| format!("{f}：{}", xs.join("、")))
            .collect();
        secs.push(format!("【势力持有】\n{}", lines.join("\n")));
    }
    if !unowned.is_empty() {
        secs.push(format!("【未归属物品】\n{}", unowned.join("、")));
    }
    secs.join("\n\n")
}

/// cast_view 用的槽位扩展块：盘上原表三层＋存在标记＋警告＋渲染文本。
pub fn slots_view_block(cast_fn: &Path) -> Value {
    let (sl, warns) = slots_load(cast_fn);
    json!({
        "slots": sl.get("slots").cloned().unwrap_or_else(|| json!([])),
        "slot_exc": sl.get("exc").cloned().unwrap_or_else(|| json!([])),
        "slot_occ": sl.get("occ").cloned().unwrap_or_else(|| json!([])),
        "slots_exists": slots_file(cast_fn).is_file(),
        "slots_note": s(&sl, "note"),
        "slots_warnings": warns,
        "slots_view_text": slots_view_text(&sl),
    })
}

// ---------------------------------------------------------------- 保存入口

/// cast_save 带槽位载荷的 core 侧一次落两文件（照 cast_save_faction_payload 模式）：
/// 改前对人物表与槽位表**各** snap_save（独立树互不串；槽位文件不存在则跳过）；
/// 载荷过 slots_validate 机械校验；载荷没带 note 键＝沿用旧表说明。
/// 返回 (成功?, 给用户的提示清单)。无载荷路径不经过本函数（旧前端行为一致）。
pub fn cast_save_slot_payload(fp: &Path, cast: &Value, slots_in: &Value) -> (bool, Vec<String>) {
    let mut notes: Vec<String> = Vec::new();
    let sfp = slots_file(fp);
    let had_slots = sfp.is_file();
    let old_slots = if had_slots {
        slots_load(fp).0
    } else {
        slots_empty()
    };
    let mut payload = slots_in.as_object().cloned().unwrap_or_default();
    if !payload.contains_key("note") {
        let old_note = s(&old_slots, "note");
        if !old_note.is_empty() {
            payload.insert("note".into(), json!(old_note));
        }
    }
    let (slots, warns) = slots_validate(&Value::Object(payload));
    for w in warns.iter().take(6) {
        notes.push(format!("槽位表机械修正：{w}"));
    }
    if warns.len() > 6 {
        notes.push(format!("槽位表机械修正另有 {} 条", warns.len() - 6));
    }
    let (ok1, m1, _) = snap_save(fp, "槽位改动前自动留底");
    if !ok1 {
        return (false, vec![format!("人物表改动前留底失败：{m1}")]);
    }
    if had_slots {
        let (ok2, m2, _) = snap_save(&sfp, "槽位改动前自动留底");
        if !ok2 {
            return (false, vec![format!("槽位表改动前留底失败：{m2}")]);
        }
    }
    if let Err(e) = save_file(fp, cast) {
        return (false, vec![format!("人物表没保存成：{e}")]);
    }
    if let Err(e) = slots_save(fp, &slots) {
        return (false, vec![format!("槽位表没保存成：{e}")]);
    }
    (true, notes)
}

// ---------------------------------------------------------------- 占用快照机械重算

/// 占用快照机械重算（纯函数式落盘，零模型调用）：对每个 slot×who
/// （who∈slot.who 或有 exc 行）：物品行 slot==槽位名 且 holders/owner(人物) 含 who
/// → state="occ"＋item；否则保留现有 occ 行的 empty/unknown（item 清空）；
/// 旧 occ 行是"占用"但物品已不匹配→降级 unknown；无现有行→填 unknown。
/// **man:true 的 occ 行一律不动**；槽位定义表为空→整个跳过不写盘（老书零迁移零噪音）。
pub fn slots_occ_sync(cast_fn: &Path) -> Vec<String> {
    let (mut sl, _) = slots_load(cast_fn);
    let slot_rows: Vec<Value> = arr(&sl, "slots").to_vec();
    if slot_rows.is_empty() {
        return Vec::new();
    }
    let (its, _) = items_load(cast_fn);
    let item_rows: Vec<Value> = arr(&its, "items").to_vec();
    let cast = load_file(cast_fn).unwrap_or_else(|| json!({"people": []}));
    let canon = _cast_canon(arr(&cast, "people"));
    let norm = |x: &str| -> String {
        let t = x.trim().to_string();
        canon.get(&t).cloned().unwrap_or(t)
    };
    // 目标 (slot, who) 集合：定义行 who ∪ 例外行
    let mut targets: Vec<(String, String)> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for row in &slot_rows {
        let sn = s(row, "name").trim().to_string();
        if sn.is_empty() {
            continue;
        }
        for w in str_arr(row, "who") {
            let w = norm(&w);
            if !w.is_empty() && seen.insert((w.clone(), sn.clone())) {
                targets.push((sn.clone(), w));
            }
        }
    }
    for e in arr(&sl, "exc") {
        let sn = s(e, "slot").trim().to_string();
        let w = norm(&s(e, "who"));
        if !sn.is_empty() && !w.is_empty() && seen.insert((w.clone(), sn.clone())) {
            targets.push((sn, w));
        }
    }
    // 物品行是否把 slot 槽位占给 who（holders 或 owner=人物 命中，别称归名后比对）
    let occ_hit = |sn: &str, who: &str| -> Option<String> {
        for it in &item_rows {
            if s(it, "slot").trim() != sn {
                continue;
            }
            let mut owns = str_arr(it, "holders").iter().any(|h| norm(h) == who);
            if !owns {
                if let Some(o) = it.get("owner").filter(|o| o.is_object()) {
                    if s(o, "type") == "person" && norm(&s(o, "name")) == who {
                        owns = true;
                    }
                }
            }
            if owns {
                let nm = s(it, "name").trim().to_string();
                if !nm.is_empty() {
                    return Some(nm);
                }
            }
        }
        None
    };
    let old_occ: Vec<Value> = arr(&sl, "occ").to_vec();
    let key_of =
        |r: &Value| -> (String, String) { (norm(&s(r, "who")), s(r, "slot").trim().to_string()) };
    let mut new_occ: Vec<Value> = Vec::new();
    // 一、不在目标集内的旧行原样保留（含 man 行、含指向已删定义的残留行——不做外键硬删）
    for r in &old_occ {
        if !seen.contains(&key_of(r)) {
            new_occ.push(r.clone());
        }
    }
    let mut filled = 0usize;
    let mut changed = 0usize;
    for (sn, who) in &targets {
        let existing = old_occ
            .iter()
            .find(|r| key_of(r) == (who.clone(), sn.clone()));
        let is_man = existing
            .map(|r| r.get("man").and_then(Value::as_bool).unwrap_or(false))
            .unwrap_or(false);
        if is_man {
            if let Some(e) = existing {
                new_occ.push(e.clone());
            }
            continue;
        }
        if let Some(item) = occ_hit(sn, who) {
            let row = json!({"who": who, "slot": sn, "state": "occ", "item": item});
            if existing.map(|r| r != &row).unwrap_or(true) {
                changed += 1;
            }
            new_occ.push(row);
            filled += 1;
        } else {
            match existing.map(|r| s(r, "state")).as_deref() {
                Some("empty") | Some("unknown") => {
                    let mut row = existing.unwrap().clone();
                    if s(&row, "item").is_empty() {
                        row["item"] = json!("");
                    } else {
                        row["item"] = json!("");
                        changed += 1;
                    }
                    new_occ.push(row);
                }
                _ => {
                    // 旧行是 occ 但物品已不匹配（或没有旧行）→ unknown
                    if existing.is_some() {
                        changed += 1;
                    }
                    new_occ.push(json!({"who": who, "slot": sn, "state": "unknown", "item": ""}));
                }
            }
        }
    }
    if new_occ == old_occ {
        return Vec::new();
    }
    sl["occ"] = json!(new_occ);
    if let Err(e) = slots_save(cast_fn, &sl) {
        return vec![format!("槽位占用快照落盘失败：{e}")];
    }
    if filled > 0 || changed > 0 {
        vec![format!("槽位占用快照：占位 {filled} 处、变动 {changed} 行")]
    } else {
        Vec::new()
    }
}

// ---------------------------------------------------------------- 设定提取

/// 槽位提取提示词（全脱敏通用口径）：只喂设定文本＋人物摘要，绝不扫全书。
pub(super) const SLOTS_EXTRACT_Q: &str = "你是小说设定结构分析助手。下面给一本书的【设定文本】和【人物表摘要】。\n\
任务：从设定文本里提取这本书的**装备槽位定义表**（角色身上能挂装备的位置，如 右手、左手、背袋、头戴、足部、储物 等，\
以设定原文用词为准；设定里没写槽位体系就报空清单，绝不拿通用模板硬套、绝不编造书外设定）。\n\
规则：\n\
1. 只认【设定文本】里写得出依据的槽位，「设定出处」抄设定里的关键短句（4～30 字），判不出就留空；\n\
2. 「容量」填非负整数：设定明写能挂几件就填几；没写数量上限填 0（0＝不限）；1＝同槽位互斥（只能挂一件），由你按设定判定；\n\
3. 「备注」写特殊互斥/前置语义（如\"双手武器占左右手\"\"同槽位两件灵器互相排斥\"），没有就留空——写章判定会读这条；\n\
4. 「适用人物」只列设定/人物摘要事实（性别、年龄、身份、种族、身体条件）明确适用的人物（标准名），\
设定没提或不适用的人不要列；整本书没写适用差异就全列或不列（留空数组＝默认全员适用由软件按判定处理）；\n\
5. 「例外」只列设定/人物状态里明确写了某人物某槽位容量不同的行（人物×槽位×容量），没有就空数组；\n\
6. 没有槽位设定就三项全空，并在「说明」写一句依据。\n\
只输出一个 JSON 对象，第一个字符就得是 {：\n\
{{\"槽位清单\":[{{\"槽位名\":\"\",\"容量\":0,\"设定出处\":\"\",\"备注\":\"\",\"适用人物\":[\"\"]}}],\
\"例外\":[{{\"人物\":\"\",\"槽位\":\"\",\"容量\":0}}],\"说明\":\"\"}}\n\n\
【人物表摘要】\n__PEOPLE__\n\n【设定文本】\n__CARD__";

/// 设定卡超长截断口径（照 refine 轮材料 12000 字头部截断惯例）。
const SLOTS_CARD_MAX: usize = 12000;

/// 模型输出（中文键）→ 槽位定义行＋例外行（纯函数）：
/// 槽位名去空去重（先到先得）；容量非负整数夹取；适用人物/例外人物过人物表归名
/// （表外名按原词保留＋说明记录）；不做外键硬校验。返回（定义行，例外行，说明）。
pub(super) fn parse_slot_rows(
    got: &Value,
    canon: &HashMap<String, String>,
) -> (Vec<Value>, Vec<Value>, Vec<String>) {
    let mut notes: Vec<String> = Vec::new();
    let mut rows: Vec<Value> = Vec::new();
    let mut names: HashSet<String> = HashSet::new();
    for r in arr(got, "槽位清单") {
        let nm = s(r, "槽位名").trim().to_string();
        if nm.is_empty() {
            notes.push("有条槽位没给名字，已跳过".to_string());
            continue;
        }
        if !names.insert(nm.clone()) {
            notes.push(format!("槽位「{nm}」重复，后面的已并掉"));
            continue;
        }
        let cap = slot_cap_of(r, &["容量"]);
        let mut who: Vec<String> = Vec::new();
        for w in item_str_list_arr(r, "适用人物") {
            let std = canon.get(&w).cloned().unwrap_or_else(|| w.clone());
            if !canon.contains_key(&w) && !w.is_empty() {
                notes.push(format!(
                    "槽位「{nm}」的适用人物「{w}」不在人物表，按原词记录"
                ));
            }
            if !std.is_empty() && !who.contains(&std) {
                who.push(std);
            }
        }
        rows.push(json!({
            "name": nm,
            "cap": cap,
            "src": s(r, "设定出处").trim(),
            "note": s(r, "备注").trim(),
            "who": who,
        }));
    }
    let mut exc: Vec<Value> = Vec::new();
    let mut pairs: HashSet<(String, String)> = HashSet::new();
    for e in arr(got, "例外") {
        let who = s(e, "人物").trim().to_string();
        let slot = s(e, "槽位").trim().to_string();
        if who.is_empty() || slot.is_empty() {
            notes.push("有条例外缺人物或槽位名，已跳过".to_string());
            continue;
        }
        let who = canon.get(&who).cloned().unwrap_or(who.clone());
        if !pairs.insert((who.clone(), slot.clone())) {
            continue;
        }
        exc.push(json!({"who": who, "slot": slot, "cap": slot_cap_of(e, &["容量"])}));
    }
    let why = s(got, "说明").trim().to_string();
    if !why.is_empty() {
        notes.push(why);
    }
    (rows, exc, notes)
}

/// 从模型 JSON 里取字符串数组（兼容逗号/顿号分隔的单串），trim 去空。
fn item_str_list_arr(r: &Value, key: &str) -> Vec<String> {
    match r.get(key) {
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|x| x.as_str())
            .map(|x| x.trim().to_string())
            .filter(|x| !x.is_empty())
            .collect(),
        Some(Value::String(x)) => x
            .split(['，', '、', ',', '；', ';', ' ', '\n'])
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect(),
        _ => Vec::new(),
    }
}

/// 新提取行并回现有表（纯内存）：**man:true 的槽位行/例外行一律不覆盖**（手动铁律）；
/// 非 man 同名行按新值更新（cap/src/note/who，保留 man 键以外原字段），新名追加。
/// 返回（新增数, 更新数, 手动保留数）。
pub(super) fn apply_slot_rows(
    cur: &mut Value,
    got_rows: &[Value],
    got_exc: &[Value],
) -> (usize, usize, usize) {
    let mut rows: Vec<Value> = arr(cur, "slots").to_vec();
    let mut added = 0usize;
    let mut updated = 0usize;
    let mut skipped = 0usize;
    for g in got_rows {
        let nm = s(g, "name");
        let Some(idx) = rows.iter().position(|r| s(r, "name") == nm) else {
            let mut row = g.clone();
            if row.get("man").is_none() {
                row["man"] = json!(false);
            }
            rows.push(row);
            added += 1;
            continue;
        };
        if rows[idx]
            .get("man")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            skipped += 1;
            continue;
        }
        let mut row = rows[idx].clone();
        for k in ["cap", "src", "note", "who"] {
            if let Some(v) = g.get(k) {
                row[k] = v.clone();
            }
        }
        rows[idx] = row;
        updated += 1;
    }
    cur["slots"] = json!(rows);
    let mut excs: Vec<Value> = arr(cur, "exc").to_vec();
    for g in got_exc {
        let (w, sn) = (s(g, "who"), s(g, "slot"));
        let Some(idx) = excs
            .iter()
            .position(|e| s(e, "who") == w && s(e, "slot") == sn)
        else {
            let mut row = g.clone();
            if row.get("man").is_none() {
                row["man"] = json!(false);
            }
            excs.push(row);
            added += 1;
            continue;
        };
        if excs[idx]
            .get("man")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            skipped += 1;
            continue;
        }
        let mut row = excs[idx].clone();
        row["cap"] = g.get("cap").cloned().unwrap_or(json!(0));
        excs[idx] = row;
        updated += 1;
    }
    cur["exc"] = json!(excs);
    (added, updated, skipped)
}

/// 一次模型调用产槽位定义＋适用子集＋例外（②＋③ 一步）：
/// 输入＝书目录 设定卡.md（超长截头部断并记录）＋人物表摘要；失败只出说明不动盘上表。
/// 返回（定义行, 例外行, 说明, 截断警告）；调用方决定是否落盘。
fn slots_extract_model(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (Vec<Value>, Vec<Value>, Vec<String>, Vec<String>) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (
            Vec::new(),
            Vec::new(),
            vec![format!("找不到《{name}》的人物表路径")],
            Vec::new(),
        );
    };
    let Some(cast) = load(style_root, &a) else {
        return (
            Vec::new(),
            Vec::new(),
            vec![format!("《{name}》还没有人物表")],
            Vec::new(),
        );
    };
    let people = arr(&cast, "people").to_vec();
    if people.is_empty() {
        return (
            Vec::new(),
            Vec::new(),
            vec!["人物表没人物，槽位提取没做".to_string()],
            Vec::new(),
        );
    }
    let canon = _cast_canon(&people);
    let mut people_desc: Vec<String> = Vec::new();
    for p in &people {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        let sex = s(p, "sex");
        let age = s(p, "age");
        let kinds = str_arr(p, "kinds").join("、");
        people_desc.push(format!(
            "{nm}｜性别：{}｜年龄：{}｜身份：{}",
            if sex.is_empty() { "?" } else { &sex },
            if age.is_empty() { "?" } else { &age },
            if kinds.is_empty() { "?" } else { &kinds },
        ));
    }
    if people_desc.is_empty() {
        return (
            Vec::new(),
            Vec::new(),
            vec!["人物表没有效人物行，槽位提取没做".to_string()],
            Vec::new(),
        );
    }
    let book = novel::book_dir(novel_root, name);
    let card_raw = novel::read(&book.join("设定卡.md"));
    if card_raw.trim().is_empty() {
        return (
            Vec::new(),
            Vec::new(),
            vec!["这本书没有设定卡内容，装备槽位提取跳过".to_string()],
            Vec::new(),
        );
    }
    let mut trunc: Vec<String> = Vec::new();
    let card: String = if card_raw.chars().count() > SLOTS_CARD_MAX {
        let cut: String = card_raw.chars().take(SLOTS_CARD_MAX).collect();
        trunc.push(format!(
            "设定卡超 {SLOTS_CARD_MAX} 字已截头部送入，槽位判定只看截断内内容"
        ));
        cut
    } else {
        card_raw
    };
    progress("槽位表：模型正在按设定判定装备槽位…", 0.2);
    let q = SLOTS_EXTRACT_Q
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace("__CARD__", &card);
    let opts = novel::ChatOpts {
        think: Some(false),
        remote_think: Some(true),
        ..Default::default()
    };
    let max_tok = (1000 + people_desc.len() as u64 * 40).min(8192);
    let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, max_tok, 0.1, model, opts) else {
        return (
            Vec::new(),
            Vec::new(),
            vec!["槽位提取：模型调用失败，槽位表未动".to_string()],
            trunc,
        );
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            Vec::new(),
            Vec::new(),
            vec!["槽位提取：模型没吐出可解析的内容，槽位表未动".to_string()],
            trunc,
        );
    }
    let d = parse_loose_json_obj(r.text.trim());
    if !d.is_object() {
        return (
            Vec::new(),
            Vec::new(),
            vec!["槽位提取：模型没吐出 JSON，槽位表未动".to_string()],
            trunc,
        );
    }
    let (rows, exc, mut notes) = parse_slot_rows(&d, &canon);
    notes.extend(trunc.clone());
    (rows, exc, notes, trunc)
}

/// 导入链②＋③ 挂点体：一次模型调用产槽位定义＋适用子集，man 行不覆盖，落盘槽位表。
/// 绝不阻断导入：无设定卡/无服务/模型失败只出说明。
pub fn novel_cast_extract_slots(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let (rows, exc, notes, _trunc) =
        slots_extract_model(novel_root, style_root, name, port, model, progress);
    if rows.is_empty() && exc.is_empty() {
        let why = if notes.is_empty() {
            "设定里没有槽位".to_string()
        } else {
            notes.join("；")
        };
        return (true, format!("槽位表：{why}"));
    }
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let cast_fn = cast_file(style_root, &a);
    let (mut cur, _) = slots_load(&cast_fn);
    let (added, updated, skipped) = apply_slot_rows(&mut cur, &rows, &exc);
    if added + updated == 0 {
        return (
            true,
            format!(
                "槽位表：提取 {added}+{updated} 行全被手动行挡住（手动保留 {skipped} 行），盘上未动"
            ),
        );
    }
    let why = notes.iter().take(4).cloned().collect::<Vec<_>>();
    if !why.is_empty() {
        let old_note = s(&cur, "note");
        let joined = why.join("；");
        cur["note"] = json!(if old_note.is_empty() {
            joined
        } else {
            format!("{old_note}；{joined}")
        });
    }
    let total = cur
        .get("slots")
        .and_then(Value::as_array)
        .map(|a| a.len())
        .unwrap_or(0);
    let exc_total = cur
        .get("exc")
        .and_then(Value::as_array)
        .map(|a| a.len())
        .unwrap_or(0);
    if let Err(e) = slots_save(&cast_fn, &cur) {
        return (false, format!("槽位表落盘失败：{e}"));
    }
    progress("槽位表：已保存", 1.0);
    let mut msg =
        format!("槽位表：定义共 {total} 个（新增 {added}、更新 {updated}），例外共 {exc_total} 条");
    if skipped > 0 {
        msg.push_str(&format!("；手动改过的 {skipped} 行未覆盖"));
    }
    (true, msg)
}

/// 手动重提（cast_slots_reextract 用）：先对盘上槽位表 snap_save 留底（文件不存在则跳过），
/// 再跑一轮模型提取，与现有表逐行 **diff（man 行不参与比对与合并）**，
/// 只返回差异清单文本**绝不自动合并落盘**——过目后由前端走 cast_save 槽位载荷落盘。
pub fn novel_cast_slots_reextract(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let cast_fn = cast_file(style_root, &a);
    let sfp = slots_file(&cast_fn);
    if sfp.is_file() {
        let (ok, m, _) = snap_save(&sfp, "槽位手动重提前自动留底");
        if !ok {
            return (false, format!("槽位表改动前留底失败：{m}（重提未执行）"));
        }
    }
    let (rows, exc, notes, _trunc) =
        slots_extract_model(novel_root, style_root, name, port, model, progress);
    let (cur, _) = slots_load(&cast_fn);
    let mut diff: Vec<String> = Vec::new();
    let mut man_kept = 0usize;
    let old_rows = arr(&cur, "slots");
    for g in &rows {
        let nm = s(g, "name");
        match old_rows.iter().find(|r| s(r, "name") == nm) {
            None => diff.push(format!(
                "新增槽位：{nm}（容量 {}）",
                slot_cap_disp(slot_cap_of(g, &["cap"]))
            )),
            Some(o) if o.get("man").and_then(Value::as_bool).unwrap_or(false) => {
                man_kept += 1;
            }
            Some(o) => {
                let oc = slot_cap_of(o, &["cap"]);
                let gc = slot_cap_of(g, &["cap"]);
                if oc != gc {
                    diff.push(format!(
                        "容量变更：{nm} {}→{}",
                        slot_cap_disp(oc),
                        slot_cap_disp(gc)
                    ));
                }
                let ow = str_arr(o, "who");
                let gw = str_arr(g, "who");
                if ow != gw {
                    let owj = ow.join("、");
                    let gwj = gw.join("、");
                    diff.push(format!(
                        "适用变更：{nm} [{}]→[{}]",
                        if owj.is_empty() { "无" } else { &owj },
                        if gwj.is_empty() { "无" } else { &gwj }
                    ));
                }
                let on = s(o, "note").trim().to_string();
                let gn = s(g, "note").trim().to_string();
                if !gn.is_empty() && gn != on {
                    diff.push(format!("备注补充：{nm}→{gn}"));
                }
            }
        }
    }
    let old_exc = arr(&cur, "exc");
    for g in &exc {
        let (w, sn) = (s(g, "who"), s(g, "slot"));
        match old_exc
            .iter()
            .find(|e| s(e, "who") == w && s(e, "slot") == sn)
        {
            None => diff.push(format!(
                "新增例外：{w}·{sn}＝{}",
                slot_cap_disp(slot_cap_of(g, &["cap"]))
            )),
            Some(e) if e.get("man").and_then(Value::as_bool).unwrap_or(false) => man_kept += 1,
            Some(e) => {
                let ec = slot_cap_of(e, &["cap"]);
                let gc = slot_cap_of(g, &["cap"]);
                if ec != gc {
                    diff.push(format!(
                        "例外变更：{w}·{sn} {}→{}",
                        slot_cap_disp(ec),
                        slot_cap_disp(gc)
                    ));
                }
            }
        }
    }
    let why: Vec<String> = notes.iter().take(4).cloned().collect();
    let mut msg = if diff.is_empty() {
        "槽位重提：与盘上表无差异".to_string()
    } else {
        format!(
            "槽位重提差异 {} 处（未合并，过目后保存才生效）：{}",
            diff.len(),
            diff.join("；")
        )
    };
    if man_kept > 0 {
        msg.push_str(&format!("；手动行 {man_kept} 条未比对"));
    }
    if !why.is_empty() {
        msg.push_str(&format!("；模型说明：{}", why.join("；")));
    }
    // QCK-335 REQ-002：提议合并表落预览文件（正式表一个字不动），供前端 cast_view
    // 取 slots_preview 过目；确认保存或取消（drop）后即清。写失败不吞差异文本。
    let pv = slots_preview_merge(&cur, &rows, &exc);
    if let Err(e) = slots_preview_save(&cast_fn, &pv) {
        msg.push_str(&format!("；重提预览写入失败：{e}"));
    }
    progress("槽位表：重提差异已返回", 1.0);
    (true, msg)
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
            std::env::temp_dir().join(format!("qck334-slots-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn fixture_cast(dir: &Path) -> PathBuf {
        let fp = dir.join("测试书丁.json");
        std::fs::write(
            &fp,
            serde_json::to_string_pretty(&json!({
                "kind": "cast", "book": "", "key": "测试书丁", "title": "测试书丁",
                "people": [
                    {"name": "甲", "sex": "男", "age": "20", "kinds": ["剑客"], "aliases": ["大甲"]},
                    {"name": "乙", "sex": "女", "age": "18", "kinds": ["法师"], "aliases": []}
                ],
                "edges": []
            }))
            .unwrap(),
        )
        .unwrap();
        fp
    }

    #[test]
    fn slots_load拒读异kind文件() {
        let dir = tmp_dir("load");
        let cast_fn = fixture_cast(&dir);
        std::fs::create_dir_all(dir.join("槽位")).unwrap();
        std::fs::write(
            slots_file(&cast_fn),
            serde_json::to_string(&json!({"kind": "factions", "factions": []})).unwrap(),
        )
        .unwrap();
        let (v, w) = slots_load(&cast_fn);
        assert_eq!(s(&v, "kind"), "slots");
        assert!(arr(&v, "slots").is_empty());
        assert_eq!(w.len(), 1);
        assert!(w[0].contains("kind 不是 slots"));
        // 文件不存在→空骨架零警告
        std::fs::remove_file(slots_file(&cast_fn)).unwrap();
        let (v2, w2) = slots_load(&cast_fn);
        assert!(w2.is_empty());
        assert_eq!(i64_of(&v2, "schema"), 1);
    }

    #[test]
    fn slots_save刷元数据与kind() {
        let dir = tmp_dir("save");
        let cast_fn = fixture_cast(&dir);
        let mut body = slots_empty();
        body["slots"] = json!([{"name": "右手", "cap": 1, "src": "", "note": "", "who": ["甲"]}]);
        let p = slots_save(&cast_fn, &body).unwrap();
        assert_eq!(p, slots_file(&cast_fn));
        let (v, w) = slots_load(&cast_fn);
        assert!(w.is_empty());
        assert_eq!(s(&v, "kind"), "slots");
        assert_eq!(s(&v, "key"), "测试书丁");
        assert!(i64_of(&v, "ts") > 0);
        assert_eq!(arr(&v, "slots").len(), 1);
    }

    #[test]
    fn slots_validate各非法态() {
        let raw = json!({
            "slots": [
                {"name": "右手", "cap": 1},
                {"name": "", "cap": 2},
                {"name": "右手", "cap": 9},
                {"name": "背袋", "cap": "三", "who": ["甲", 5, ""]},
                {"name": "腰带", "cap": -4}
            ],
            "exc": [
                {"who": "甲", "slot": "背袋", "cap": 2},
                {"who": "", "slot": "背袋"},
                {"who": "甲", "slot": "背袋", "cap": 7},
                {"who": "乙", "slot": "不存在的槽"}
            ],
            "occ": [
                {"who": "甲", "slot": "右手", "state": "occ", "item": "刀"},
                {"who": "甲", "slot": "左手", "state": "怪"},
                {"who": "乙", "slot": "已删槽", "state": "empty", "item": "残留物"},
                {"who": "", "slot": "右手"}
            ]
        });
        let (out, warns) = slots_validate(&raw);
        let names: Vec<String> = arr(&out, "slots").iter().map(|r| s(r, "name")).collect();
        assert_eq!(names, vec!["右手", "背袋", "腰带"]);
        assert_eq!(slot_cap_of(&out["slots"][0], &["cap"]), 1);
        assert_eq!(slot_cap_of(&out["slots"][1], &["cap"]), 0);
        assert_eq!(slot_cap_of(&out["slots"][2], &["cap"]), 0);
        assert_eq!(str_arr(&out["slots"][1], "who"), vec!["甲".to_string()]);
        // 例外去重＋外键不拦
        assert_eq!(arr(&out, "exc").len(), 2);
        assert_eq!(s(&out["exc"][1], "slot"), "不存在的槽");
        // 占用：非法态→unknown；外键残留保留；empty 清 item
        assert_eq!(arr(&out, "occ").len(), 3);
        assert_eq!(s(&out["occ"][1], "state"), "unknown");
        assert_eq!(s(&out["occ"][2], "state"), "empty");
        assert!(s(&out["occ"][2], "item").is_empty());
        assert!(warns.iter().any(|w| w.contains("重名")));
        assert!(warns.iter().any(|w| w.contains("没给名称")));
        assert!(warns.iter().any(|w| w.contains("不合法")));
    }

    #[test]
    fn slots_occ_sync三态推导man保护与empty保留() {
        let dir = tmp_dir("sync");
        let cast_fn = fixture_cast(&dir);
        let mut sl = slots_empty();
        sl["slots"] = json!([
            {"name": "右手", "cap": 1, "who": ["甲", "乙"]},
            {"name": "背袋", "cap": 0, "who": ["甲"]},
            {"name": "腰带", "cap": 0, "who": []}
        ]);
        sl["exc"] = json!([{"who": "乙", "slot": "左手", "cap": 2}]);
        sl["occ"] = json!([
            {"who": "甲", "slot": "背袋", "state": "empty", "item": "旧物"},
            {"who": "乙", "slot": "腰带", "state": "occ", "item": "护符", "man": true},
            {"who": "甲", "slot": "已删槽", "state": "empty", "item": ""}
        ]);
        slots_save(&cast_fn, &sl).unwrap();
        let mut its = items_empty();
        its["items"] = json!([
            {"name": "铁剑", "slot": "右手", "holders": ["大甲"], "owner": null},
            {"name": "干粮", "cat": "消耗品", "holders": ["甲"], "owner": null},
            {"name": "戒指", "slot": "左手", "holders": [], "owner": {"type": "person", "name": "乙"}}
        ]);
        items_save(&cast_fn, &its).unwrap();
        let notes = slots_occ_sync(&cast_fn);
        assert!(notes.iter().any(|n| n.contains("占位")));
        let (after, _) = slots_load(&cast_fn);
        let occ = arr(&after, "occ");
        let find = |w: &str, sn: &str| -> Option<Value> {
            occ.iter()
                .find(|r| s(r, "who") == w && s(r, "slot") == sn)
                .cloned()
        };
        // holders 别称归名命中 → occ（甲＝大甲归名）
        let jrs = find("甲", "右手").expect("甲×右手 行在");
        assert_eq!(s(&jrs, "state"), "occ");
        assert_eq!(s(&jrs, "item"), "铁剑");
        // 无槽注记物品不产 occ，旧 empty 保留＋item 清空
        let jb = find("甲", "背袋").expect("甲×背袋 行在");
        assert_eq!(s(&jb, "state"), "empty");
        assert!(s(&jb, "item").is_empty());
        // 无旧行 → unknown
        assert_eq!(s(&find("乙", "右手").unwrap(), "state"), "unknown");
        // owner 人物命中（别名不要求）
        let yl = find("乙", "左手").expect("例外行 who 也进目标集");
        assert_eq!(s(&yl, "state"), "occ");
        assert_eq!(s(&yl, "item"), "戒指");
        // man:true 行原样不动
        let yd = find("乙", "腰带").expect("man 行在");
        assert_eq!(s(&yd, "state"), "occ");
        assert_eq!(s(&yd, "item"), "护符");
        // 外键残留行（已删槽）原样保留
        assert!(find("甲", "已删槽").is_some());
        // 空定义表→整个跳过不写盘
        let dir2 = tmp_dir("sync2");
        let cast_fn2 = fixture_cast(&dir2);
        let n2 = slots_occ_sync(&cast_fn2);
        assert!(n2.is_empty());
        assert!(!slots_file(&cast_fn2).exists());
    }

    #[test]
    fn parse_slot_rows中文键解析与归名() {
        let mut canon: HashMap<String, String> = HashMap::new();
        canon.insert("甲".into(), "甲".into());
        canon.insert("大甲".into(), "甲".into());
        let got = json!({
            "槽位清单": [
                {"槽位名": "右手", "容量": 1, "设定出处": "设定集卷一", "备注": "双手武器占左右手", "适用人物": ["大甲", "丁"]},
                {"槽位名": "背袋", "容量": "0", "适用人物": "甲、乙"},
                {"槽位名": "", "容量": 3},
                {"槽位名": "右手", "容量": 9}
            ],
            "例外": [{"人物": "甲", "槽位": "背袋", "容量": 2}, {"人物": "甲", "槽位": ""}],
            "说明": "按设定卡提取"
        });
        let (rows, exc, notes) = parse_slot_rows(&got, &canon);
        assert_eq!(rows.len(), 2);
        assert_eq!(s(&rows[0], "name"), "右手");
        assert_eq!(slot_cap_of(&rows[0], &["cap"]), 1);
        assert_eq!(
            str_arr(&rows[0], "who"),
            vec!["甲".to_string(), "丁".to_string()]
        );
        assert_eq!(slot_cap_of(&rows[1], &["cap"]), 0);
        assert_eq!(
            str_arr(&rows[1], "who"),
            vec!["甲".to_string(), "乙".to_string()]
        );
        assert_eq!(exc.len(), 1);
        assert_eq!(s(&exc[0], "who"), "甲");
        assert!(notes.iter().any(|n| n.contains("没给名字")));
        assert!(
            notes
                .iter()
                .any(|n| n.contains("重名") || n.contains("并掉"))
        );
        assert!(notes.iter().any(|n| n.contains("不在人物表")));
        assert!(notes.iter().any(|n| n == "按设定卡提取"));
    }

    #[test]
    fn apply_slot_rows手动行铁律() {
        let mut cur = slots_empty();
        cur["slots"] = json!([
            {"name": "右手", "cap": 9, "who": ["乙"], "man": true},
            {"name": "背袋", "cap": 3, "who": ["甲"], "man": false}
        ]);
        let got = vec![
            json!({"name": "右手", "cap": 1, "src": "", "note": "", "who": ["甲"]}),
            json!({"name": "背袋", "cap": 2, "src": "卷二", "note": "互斥", "who": []}),
            json!({"name": "头戴", "cap": 0, "src": "", "note": "", "who": ["甲"]}),
        ];
        let (added, updated, skipped) = apply_slot_rows(&mut cur, &got, &[]);
        assert_eq!((added, updated, skipped), (1, 1, 1));
        let rows = arr(&cur, "slots");
        assert_eq!(slot_cap_of(&rows[0], &["cap"]), 9);
        assert_eq!(slot_cap_of(&rows[1], &["cap"]), 2);
        assert_eq!(s(&rows[1], "note"), "互斥");
        assert_eq!(rows.len(), 3);
        assert_eq!(s(&rows[2], "name"), "头戴");
    }

    /// QCK-335 REQ-002：提议合并表＝克隆现表＋apply_slot_rows 语义＋exc 按 (who,slot)＋
    /// occ 原样保留＋kind 改 slots_preview（正式表语义不动占用行，与盘上表隔离）。
    #[test]
    fn 预览合并表新增更新man保护与occ保留() {
        let mut cur = slots_empty();
        cur["slots"] = json!([
            {"name": "右手", "cap": 9, "who": ["乙"], "man": true},
            {"name": "背袋", "cap": 3, "who": ["甲"], "man": false}
        ]);
        cur["exc"] = json!([
            {"who": "甲", "slot": "背袋", "cap": 5, "man": true},
            {"who": "乙", "slot": "背袋", "cap": 2, "man": false}
        ]);
        cur["occ"] = json!([{"who": "甲", "slot": "右手", "state": "occ", "item": "铁剑"}]);
        let got = vec![
            json!({"name": "右手", "cap": 1, "src": "", "note": "", "who": ["甲"]}),
            json!({"name": "头戴", "cap": 0, "src": "", "note": "", "who": ["甲"]}),
        ];
        let got_exc = vec![
            json!({"who": "甲", "slot": "背袋", "cap": 8}),
            json!({"who": "乙", "slot": "腰间", "cap": 1}),
        ];
        let pv = slots_preview_merge(&cur, &got, &got_exc);
        assert_eq!(s(&pv, "kind"), "slots_preview");
        let rows = arr(&pv, "slots");
        assert_eq!(rows.len(), 3, "新增行追加：{rows:?}");
        assert_eq!(slot_cap_of(&rows[0], &["cap"]), 9, "man 行不动");
        assert_eq!(slot_cap_of(&rows[1], &["cap"]), 3, "模型未给的旧行不动");
        assert_eq!(slot_cap_of(&rows[2], &["cap"]), 0);
        let excs = arr(&pv, "exc");
        assert_eq!(excs.len(), 3, "例外新增：{excs:?}");
        assert_eq!(slot_cap_of(&excs[0], &["cap"]), 5, "man 例外不动");
        assert_eq!(slot_cap_of(&excs[2], &["cap"]), 1, "新例外：乙·腰间");
        assert_eq!(
            arr(&pv, "occ"),
            arr(&cur, "occ"),
            "occ 原样保留（预览不猜占用）"
        );
        assert_eq!(arr(&cur, "slots").len(), 2, "merge 不得改动现表");
    }

    /// QCK-335 REQ-002：预览文件读写——落盘头（kind/book/key/title/ts）、异 kind 拒读、drop 幂等。
    #[test]
    fn 预览文件读写拒读与drop幂等() {
        let dir = tmp_dir("preview");
        let fp = fixture_cast(&dir);
        assert!(slots_preview_load(&fp).is_none(), "无预览文件回 None");
        assert!(slots_preview_drop(&fp), "不存在的预览 drop 幂等 true");
        let mut cur = slots_empty();
        cur["slots"] = json!([{"name": "右手", "cap": 1, "who": ["甲"], "man": false}]);
        let pv = slots_preview_merge(&cur, &[], &[]);
        let pfp = slots_preview_save(&fp, &pv).unwrap();
        assert_eq!(
            pfp,
            slots_file(&fp).with_file_name("测试书丁.重提预览.json"),
            "预览与正式表同目录"
        );
        let back = slots_preview_load(&fp).expect("刚写的预览应读回");
        assert_eq!(s(&back, "kind"), "slots_preview");
        assert_eq!(
            s(&back, "key"),
            "测试书丁",
            "元数据头照 slots_save 惯例刷新"
        );
        assert_eq!(arr(&back, "slots").len(), 1);
        // 异 kind 拒读：把正式表结构塞到预览路径，绝不回读
        std::fs::write(&pfp, serde_json::to_string(&slots_empty()).unwrap()).unwrap();
        assert!(
            slots_preview_load(&fp).is_none(),
            "kind!=slots_preview 必须拒读回 None"
        );
        assert!(slots_preview_drop(&fp), "有文件 drop 成功");
        assert!(!pfp.exists(), "drop 后文件不在");
        assert!(slots_preview_drop(&fp), "二次 drop 仍幂等 true");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn slots_view_text渲染三态与容量文案() {
        let sl = json!({
            "kind": "slots",
            "slots": [
                {"name": "右手", "cap": 1, "who": ["甲"], "note": "双手武器占左右手"},
                {"name": "背袋", "cap": 0, "who": []}
            ],
            "exc": [{"who": "甲", "slot": "背袋", "cap": 3}],
            "occ": [
                {"who": "甲", "slot": "右手", "state": "occ", "item": "铁剑"},
                {"who": "甲", "slot": "背袋", "state": "empty", "item": ""},
                {"who": "甲", "slot": "腰带", "state": "unknown", "item": ""}
            ],
            "note": ""
        });
        let txt = slots_view_text(&sl);
        assert!(txt.contains("【装备槽位】"));
        assert!(txt.contains("右手｜容量：1（互斥）"));
        assert!(txt.contains("背袋｜容量：不限"));
        assert!(txt.contains("例外：甲＝3"));
        assert!(txt.contains("【槽位占用】"));
        assert!(txt.contains("右手→占用(铁剑)"));
        assert!(txt.contains("背袋→空"));
        assert!(txt.contains("腰带→？"));
        // 空表→空文本
        assert!(slots_view_text(&slots_empty()).is_empty());
    }

    #[test]
    fn equipment_block_text三节齐备与跳过规则() {
        let cast = json!({
            "people": [
                {"name": "甲", "kinds": ["剑客"], "aliases": ["大甲"]},
                {"name": "乙", "kind": "法师", "aliases": []},
                {"name": "丙", "aliases": []},
                {"name": "丁", "kinds": [], "aliases": []}
            ]
        });
        let sl = json!({
            "slots": [],
            "exc": [],
            "occ": [
                {"who": "大甲", "slot": "颈环", "state": "occ", "item": "狗链"},
                {"who": "甲", "slot": "左手环", "state": "empty", "item": ""},
                {"who": "甲", "slot": "腰带", "state": "unknown", "item": ""},
                {"who": "乙", "slot": "鞋子", "state": "occ", "item": "猫爪鞋"}
            ]
        });
        let its = json!({
            "items": [
                {"name": "狗链", "owner": {"type": "person", "name": "甲"}},
                {"name": "戒指", "owner": {"type": "person", "name": "大甲"}},
                {"name": "药水", "owner": {"type": "person", "name": "丁"}},
                {"name": "铁剑", "owner": null},
                {"name": "古卷", "owner": null},
                {"name": "阵盘", "owner": {"type": "faction", "name": "某宗"}},
                {"name": "镇宗剑", "owner": {"type": "faction", "name": "某宗"}},
                {"name": "孤牌", "owner": {"type": "faction", "name": "另宗"}}
            ]
        });
        let txt = equipment_block_text(&cast, &sl, &its);
        // 按人块：别名 who 归一到甲；空/?槽不列；已穿戴（狗链在 occ item）不进背包；丁无货跳过
        assert!(txt.starts_with("【人物装备】\n甲：剑客\n装备：\n- 颈环：狗链\n背包：戒指\n\n乙：法师\n装备：\n- 鞋子：猫爪鞋"), "实际：{txt}");
        assert!(!txt.contains("丙"));
        assert!(!txt.contains("丁："));
        assert!(!txt.contains("左手环"));
        assert!(!txt.contains("腰带"));
        // 势力持有：按势力分组"、"罗列，势力首现序
        assert!(
            txt.contains("【势力持有】\n某宗：阵盘、镇宗剑\n另宗：孤牌"),
            "实际：{txt}"
        );
        // 未归属：owner=null 直接罗列，不按章匹配
        assert!(txt.contains("【未归属物品】\n铁剑、古卷"), "实际：{txt}");
        // 段落顺序：人物装备→势力持有→未归属
        let i1 = txt.find("【人物装备】").unwrap();
        let i2 = txt.find("【势力持有】").unwrap();
        let i3 = txt.find("【未归属物品】").unwrap();
        assert!(i1 < i2 && i2 < i3);
    }

    #[test]
    fn equipment_block_text空表空串与省略节() {
        // 三表全空→空串
        assert!(equipment_block_text(&json!({}), &slots_empty(), &items_empty()).is_empty());
        // 有无主物品→有未归属节；全无主→整节省略
        let cast = json!({"people": [{"name": "甲", "kinds": []}]});
        let sl = json!({"slots": [], "exc": [], "occ": []});
        let its_null = json!({"items": [{"name": "剑胚", "owner": null}]});
        let t1 = equipment_block_text(&cast, &sl, &its_null);
        assert_eq!(t1, "【未归属物品】\n剑胚");
        let its_own =
            json!({"items": [{"name": "剑", "owner": {"type": "faction", "name": "宗"}}]});
        let t2 = equipment_block_text(&cast, &sl, &its_own);
        assert_eq!(t2, "【势力持有】\n宗：剑");
        assert!(!t2.contains("【未归属物品】"));
        // 甲无装备无背包→无人物块
        assert!(!t2.contains("【人物装备】"));
    }

    #[test]
    fn equipment_block_text_man行读盘即生效() {
        let dir = tmp_dir("equip-man");
        let cast_fn = fixture_cast(&dir);
        std::fs::create_dir_all(dir.join("槽位")).unwrap();
        std::fs::write(
            slots_file(&cast_fn),
            serde_json::to_string(&json!({
                "kind": "slots", "slots": [{"name": "右手", "cap": 1, "who": ["甲"]}], "exc": [],
                "occ": [{"who": "甲", "slot": "右手", "state": "occ", "item": "手改剑", "src": "man"}],
                "note": ""
            }))
            .unwrap(),
        )
        .unwrap();
        let (sl, w) = slots_load(&cast_fn);
        assert!(w.is_empty());
        let cast = load_file(&cast_fn).unwrap();
        let txt = equipment_block_text(&cast, &sl, &items_empty());
        // man 手改行不经重算，读盘即进装备行
        assert_eq!(txt, "【人物装备】\n甲：剑客\n装备：\n- 右手：手改剑");
    }

    #[test]
    fn equipment_block_text_holders_now注记四处分列点() {
        let cast = json!({"people": [{"name": "甲", "kinds": []}]});
        let sl = json!({"slots": [], "exc": [], "occ": [
            {"who": "甲", "slot": "右手", "state": "occ", "item": "铁剑"}
        ]});
        let its = json!({"items": [
            {"name": "铁剑", "owner": {"type": "person", "name": "甲"}, "holders_now": ["乙"]},
            {"name": "玉佩", "owner": {"type": "person", "name": "甲"}, "holders_now": ["丙", "甲"]},
            {"name": "阵盘", "owner": {"type": "faction", "name": "宗"}, "holders_now": ["丁"]},
            {"name": "剑胚", "owner": null, "holders_now": ["戊"]},
            {"name": "无注", "owner": null}
        ]});
        let txt = equipment_block_text(&cast, &sl, &its);
        // 一、装备行（名字取自 occ 行，注记按原名挂）
        assert!(
            txt.contains("- 右手：铁剑（现持：乙）"),
            "装备行注记缺失：{txt}"
        );
        // 二、背包行（多持有人顿号连；无注记行原样）
        assert!(
            txt.contains("背包：玉佩（现持：丙、甲）"),
            "背包注记缺失：{txt}"
        );
        // 匹配逻辑用未注记原名：铁剑已在其 occ item 集合，注解后也不进背包
        let bag_line = txt.lines().find(|l| l.starts_with("背包：")).unwrap_or("");
        assert!(!bag_line.contains("铁剑"), "已穿戴物混进背包：{txt}");
        // 三、势力持有注记
        assert!(txt.contains("宗：阵盘（现持：丁）"), "势力注记缺失：{txt}");
        // 四、未归属注记（无 holders_now 的行不注）
        assert!(
            txt.contains("【未归属物品】\n剑胚（现持：戊）、无注"),
            "未归属注记缺失：{txt}"
        );
        // 无注记字段＝不注（装备行同款：手改剑无注）
        assert!(!txt.contains("（现持：）"), "空注记不应输出");
    }
}
