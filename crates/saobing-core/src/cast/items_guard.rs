//! cast::items_guard —— 物品账守卫级联（CHG-012 T-005）
//!
//! 挂每一个会动物品账的入口：删人/删势力/并组归名后清物品行悬空引用（记警告）；
//! 前端带物品载荷但同一轮还动了势力表时，物品账单独落盘（不重写人物表，避免盖掉势力级联的归一）。
//! 铁律同 CHG-008/CHG-012：只做机械级联，不做语义判断；测试全脱敏（人物甲/势力甲/物品甲）。
use super::*;

/// 从人物表 JSON 提「标准名集合＋别称→标准名映射」。形状与 cast 文件同口径。
fn cast_name_index(cast: &Value) -> (Vec<String>, std::collections::BTreeMap<String, String>) {
    let mut std_names: Vec<String> = Vec::new();
    let mut alias: std::collections::BTreeMap<String, String> = Default::default();
    for p in arr(cast, "people") {
        let n = s(&p, "name").trim().to_string();
        if n.is_empty() || std_names.contains(&n) {
            continue;
        }
        std_names.push(n.clone());
        for a in str_arr(&p, "aliases") {
            let a = a.trim().to_string();
            if !a.is_empty() && a != n {
                alias.entry(a).or_insert_with(|| n.clone());
            }
        }
    }
    (std_names, alias)
}

/// 解析引用名：标准名直配 → 别称归一 → 配不上返回 None（视为已删/悬空）。
fn resolve_ref(
    x: &str,
    std_names: &[String],
    alias: &std::collections::BTreeMap<String, String>,
) -> Option<String> {
    let t = x.trim();
    if t.is_empty() {
        return None;
    }
    if std_names.iter().any(|n| n == t) {
        return Some(t.to_string());
    }
    alias.get(t).cloned()
}

/// 物品账悬空引用级联清理（删人/删势力/别称归名/并组共用，挂在 cast_save 成功后）：
/// 持有者、事件 people_delta、归属人（person 对照人物表、faction 对照势力表）逐个解析——
/// 配得上标准名保留；只被别称配上的归一成标准名并去重（记"归名"数）；配不上的视为已删，
/// 清掉并记警告。盘上没有物品账文件＝整函数空转（绝不建表）。改动前自动留底。
/// 返回给用户的提示清单（无改动＝空）。
pub fn items_prune_dangling(
    cast_fn: &Path,
    old_cast: &Value,
    new_cast: &Value,
    old_facs: &Value,
    new_facs: &Value,
) -> Vec<String> {
    let ifp = items_file(cast_fn);
    if !ifp.is_file() {
        return Vec::new();
    }
    let (mut its, warns) = items_load(cast_fn);
    if !warns.is_empty() || !items_built(&its) {
        return Vec::new();
    }
    let (p_std, p_alias) = cast_name_index(new_cast);
    let (old_p_std, _) = cast_name_index(old_cast);
    // 老标准名既不在新表标准名也不被新表别称兜住＝这一轮被删（或改名且没把旧名留进别称）。
    let deleted_people: Vec<String> = old_p_std
        .iter()
        .filter(|n| resolve_ref(n, &p_std, &p_alias).is_none())
        .cloned()
        .collect();
    let f_std = {
        let (v, _) = cast_name_index(&json!({"people": arr(new_facs, "factions")}));
        v
    };
    let f_alias = {
        let mut m: std::collections::BTreeMap<String, String> = Default::default();
        for f in arr(new_facs, "factions") {
            let n = s(&f, "name").trim().to_string();
            if n.is_empty() {
                continue;
            }
            for a in str_arr(&f, "aliases") {
                let a = a.trim().to_string();
                if !a.is_empty() && a != n {
                    m.entry(a).or_insert_with(|| n.clone());
                }
            }
        }
        m
    };
    let old_f_std: Vec<String> = arr(old_facs, "factions")
        .iter()
        .map(|f| s(f, "name").trim().to_string())
        .filter(|n| !n.is_empty())
        .collect();
    let deleted_facs: Vec<String> = old_f_std
        .iter()
        .filter(|n| resolve_ref(n, &f_std, &f_alias).is_none())
        .cloned()
        .collect();
    let mut hit_holders = 0usize;
    let mut hit_delta = 0usize;
    let mut hit_owner_p = 0usize;
    let mut hit_owner_f = 0usize;
    let mut hit_canon = 0usize;
    let rows = its
        .get("items")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut out_rows: Vec<Value> = Vec::with_capacity(rows.len());
    for row in rows {
        let mut r = row.as_object().cloned().unwrap_or_default();
        let nm = s(&Value::Object(r.clone()), "name");
        // holders：解析＋去重
        let hs: Vec<String> = match r.get("holders") {
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect(),
            _ => Vec::new(),
        };
        let mut new_hs: Vec<String> = Vec::new();
        for h in hs {
            match resolve_ref(&h, &p_std, &p_alias) {
                Some(std) => {
                    if std != h.trim() {
                        hit_canon += 1;
                    }
                    if !new_hs.contains(&std) {
                        new_hs.push(std);
                    } else {
                        hit_holders += 1; // 归名后撞重：去重带走
                    }
                }
                None => {
                    if deleted_people.iter().any(|d| d.trim() == h.trim()) {
                        hit_holders += 1;
                    } else {
                        // 老表里就没这个人（历史脏引用）：保持原样交 item_validate 口径，不动
                        let t = h.trim().to_string();
                        if !t.is_empty() && !new_hs.contains(&t) {
                            new_hs.push(t);
                        }
                    }
                }
            }
        }
        r.insert("holders".into(), json!(new_hs));
        // events.people_delta
        let evs: Vec<Value> = match r.get("events") {
            Some(Value::Array(a)) => a.clone(),
            _ => Vec::new(),
        };
        let mut new_evs: Vec<Value> = Vec::with_capacity(evs.len());
        for ev in evs {
            let mut e = ev.as_object().cloned().unwrap_or_default();
            let deltas: Vec<Value> = match e.get("people_delta") {
                Some(Value::Array(a)) => a.clone(),
                _ => Vec::new(),
            };
            let mut kept: Vec<Value> = Vec::new();
            for d in deltas {
                let dn = s(&d, "name").trim().to_string();
                if dn.is_empty() {
                    kept.push(d);
                    continue;
                }
                match resolve_ref(&dn, &p_std, &p_alias) {
                    Some(std) => {
                        if std != dn {
                            hit_canon += 1;
                            let mut dd = d.as_object().cloned().unwrap_or_default();
                            dd.insert("name".into(), json!(std));
                            kept.push(Value::Object(dd));
                        } else {
                            kept.push(d);
                        }
                    }
                    None => {
                        if deleted_people.iter().any(|x| x.trim() == dn.as_str()) {
                            hit_delta += 1;
                        } else {
                            kept.push(d);
                        }
                    }
                }
            }
            e.insert("people_delta".into(), json!(kept));
            new_evs.push(Value::Object(e));
        }
        r.insert("events".into(), json!(new_evs));
        // owner
        if let Some(o) = r.get("owner").cloned() {
            if o.is_object() {
                let t = s(&o, "type").trim().to_string();
                let on = s(&o, "name").trim().to_string();
                if !on.is_empty() {
                    if t == "person" {
                        match resolve_ref(&on, &p_std, &p_alias) {
                            Some(std) => {
                                if std != on {
                                    hit_canon += 1;
                                    r.insert(
                                        "owner".into(),
                                        json!({"type": "person", "name": std}),
                                    );
                                }
                            }
                            None => {
                                if deleted_people.iter().any(|d| d.trim() == on.as_str()) {
                                    hit_owner_p += 1;
                                    r.insert("owner".into(), Value::Null);
                                    let mut note = s(&Value::Object(r.clone()), "note");
                                    let bit = format!("归属人「{on}」已从人物表删除，归属人置空");
                                    if !note.split('；').any(|p| p.trim() == bit.as_str()) {
                                        note = if note.is_empty() {
                                            bit
                                        } else {
                                            format!("{note}；{bit}")
                                        };
                                        r.insert("note".into(), json!(note));
                                    }
                                }
                            }
                        }
                    } else if t == "faction" {
                        match resolve_ref(&on, &f_std, &f_alias) {
                            Some(std) => {
                                if std != on {
                                    hit_canon += 1;
                                    r.insert(
                                        "owner".into(),
                                        json!({"type": "faction", "name": std}),
                                    );
                                }
                            }
                            None => {
                                if deleted_facs.iter().any(|d| d.trim() == on.as_str()) {
                                    hit_owner_f += 1;
                                    r.insert("owner".into(), Value::Null);
                                    let mut note = s(&Value::Object(r.clone()), "note");
                                    let bit = format!("归属势力「{on}」已从势力表删除，归属人置空");
                                    if !note.split('；').any(|p| p.trim() == bit.as_str()) {
                                        note = if note.is_empty() {
                                            bit
                                        } else {
                                            format!("{note}；{bit}")
                                        };
                                        r.insert("note".into(), json!(note));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        let _ = nm;
        out_rows.push(Value::Object(r));
    }
    let changed = hit_holders + hit_delta + hit_owner_p + hit_owner_f + hit_canon;
    if changed == 0 {
        return Vec::new();
    }
    its.as_object_mut()
        .map(|o| o.insert("items".into(), json!(out_rows)));
    let (ok, m, _) = snap_save(&ifp, "物品账级联改动前自动留底");
    if !ok {
        return vec![format!("物品账级联改动前留底失败：{m}（级联未执行）")];
    }
    if let Err(e) = items_save(cast_fn, &its) {
        return vec![format!("物品账级联没存成：{e}")];
    }
    // QCK-334：物品写后机械跟调占用快照重算（零模型调用；无槽位定义表时空转）。
    let _ = slots_occ_sync(cast_fn);
    let mut notes: Vec<String> = Vec::new();
    let mut bits: Vec<String> = Vec::new();
    if hit_holders > 0 {
        bits.push(format!("持有者引用 {hit_holders} 处"));
    }
    if hit_delta > 0 {
        bits.push(format!("事件人物变化 {hit_delta} 条"));
    }
    if hit_owner_p + hit_owner_f > 0 {
        bits.push(format!("归属人 {} 处", hit_owner_p + hit_owner_f));
    }
    if hit_canon > 0 {
        bits.push(format!("别称归名 {hit_canon} 处"));
    }
    if !bits.is_empty() {
        notes.push(format!(
            "物品账级联：{} 已清理（改前自动留底）",
            bits.join("、")
        ));
    }
    notes
}

/// cast_save 三文件场景的第三笔（人物＋势力已由 [`cast_save_faction_payload`] 落盘后调用）：
/// 物品载荷单独走「校验→改前留底→落盘」，不重写人物表（避免盖掉势力级联的归一结果）。
/// 口径同 [`cast_save_item_payload`]：载荷没带 note 键＝沿用旧账说明；无物品文件＝首建不另留底。
pub fn items_payload_save_only(cast_fn: &Path, items_in: &Value) -> (bool, Vec<String>) {
    let mut notes: Vec<String> = Vec::new();
    let ifp = items_file(cast_fn);
    let had_items = ifp.is_file();
    let old_items = if had_items {
        items_load(cast_fn).0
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
    // QCK-313：落盘前交叉闸——三文件分支里人物/势力已先落盘，读盘上即当前新表。
    let cast_now = load_file(cast_fn).unwrap_or_else(|| json!({"people": [], "edges": []}));
    warns.extend(item_owner_crosscheck(
        &mut its,
        &cast_now,
        &faction_load(cast_fn).0,
    ));
    for w in warns.iter().take(6) {
        notes.push(format!("物品账机械修正：{w}"));
    }
    if warns.len() > 6 {
        notes.push(format!("物品账机械修正另有 {} 条", warns.len() - 6));
    }
    if had_items {
        let (ok, m, _) = snap_save(&ifp, "物品改动前自动留底");
        if !ok {
            return (false, vec![format!("物品账改动前留底失败：{m}")]);
        }
    }
    if let Err(e) = items_save(cast_fn, &its) {
        return (false, vec![format!("物品账没保存成：{e}")]);
    }
    // QCK-334：物品写后机械跟调占用快照重算（零模型调用；无槽位定义表时空转）。
    let _ = slots_occ_sync(cast_fn);
    (true, notes)
}

#[cfg(test)]
mod items_guard_tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let d =
            std::env::temp_dir().join(format!("chg012-guard-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn cast_with(people: &[(&str, &[&str])]) -> Value {
        json!({"people": people.iter().map(|(n, al)| json!({"name": n, "aliases": al})).collect::<Vec<_>>(), "edges": []})
    }

    fn seed_items(cast_fn: &Path) {
        let its = json!({
            "kind": "items",
            "items": [{
                "name": "物品甲", "cat": "器物", "grade": "", "qty0": 3, "state0": "完好", "where0": "背包",
                "holders": ["人物甲", "人物乙"],
                "owner": {"type": "person", "name": "人物甲"},
                "desc": "", "pos": "贯穿", "rank": 1, "note": "",
                "events": [
                    {"day": 1, "no": 1, "act": "获得", "dq": 0, "cue": "第1章"},
                    {"day": 2, "no": 2, "act": "转移", "dq": 0, "people_delta": [{"op": "+", "name": "人物乙"}], "cue": "第2章"}
                ]
            }, {
                "name": "物品乙", "cat": "装备", "qty0": 1, "holders": ["人物甲"],
                "owner": {"type": "faction", "name": "势力甲"}, "pos": "普通", "events": []
            }]
        });
        items_save(cast_fn, &its).unwrap();
    }

    #[test]
    fn 删人级联清持有者与事件引用并置空归属人() {
        let d = tmpdir("delpeople");
        let cast_fn = d.join("表甲.json");
        std::fs::write(
            &cast_fn,
            serde_json::to_vec(&cast_with(&[("人物甲", &[]), ("人物乙", &[])])).unwrap(),
        )
        .unwrap();
        seed_items(&cast_fn);
        // 删掉人物乙：物品甲 holders 与事件 people_delta 里的引用都应清掉
        let notes = items_prune_dangling(
            &cast_fn,
            &cast_with(&[("人物甲", &[]), ("人物乙", &[])]),
            &cast_with(&[("人物甲", &[])]),
            &json!({"factions": [{"name": "势力甲", "aliases": []}]}),
            &json!({"factions": [{"name": "势力甲", "aliases": []}]}),
        );
        assert!(!notes.is_empty(), "应有级联提示：{notes:?}");
        let (back, _) = items_load(&cast_fn);
        let rows = arr(&back, "items");
        assert_eq!(
            str_arr(&rows[0], "holders"),
            vec!["人物甲".to_string()],
            "holders 应清掉人物乙"
        );
        let evs = arr(&rows[0], "events");
        assert!(
            arr(&evs[1], "people_delta").is_empty(),
            "事件人物变化应清空：{evs:?}"
        );
        assert_eq!(
            rows[0]["owner"]["name"],
            json!("人物甲"),
            "没删的人归属人不动"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 删势力级联置空势力归属人并记备注() {
        let d = tmpdir("delfac");
        let cast_fn = d.join("表甲.json");
        std::fs::write(
            &cast_fn,
            serde_json::to_vec(&cast_with(&[("人物甲", &[]), ("人物乙", &[])])).unwrap(),
        )
        .unwrap();
        seed_items(&cast_fn);
        let notes = items_prune_dangling(
            &cast_fn,
            &cast_with(&[("人物甲", &[]), ("人物乙", &[])]),
            &cast_with(&[("人物甲", &[]), ("人物乙", &[])]),
            &json!({"factions": [{"name": "势力甲", "aliases": []}]}),
            &json!({"factions": []}),
        );
        assert!(
            notes.iter().any(|n| n.contains("归属人")),
            "应报归属人清理：{notes:?}"
        );
        let (back, _) = items_load(&cast_fn);
        let rows = arr(&back, "items");
        assert!(rows[1]["owner"].is_null(), "势力归属应置空：{}", rows[1]);
        assert!(
            s(&rows[1], "note").contains("势力甲"),
            "备注应记被删势力名：{}",
            rows[1]
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 别称归名holders归一并去重() {
        let d = tmpdir("canon");
        let cast_fn = d.join("表甲.json");
        std::fs::write(
            &cast_fn,
            serde_json::to_vec(&cast_with(&[("人物甲", &[]), ("人物乙", &[])])).unwrap(),
        )
        .unwrap();
        // 物品甲 holders 同时有旧名「旧名甲」与别称兜住的行
        let its = json!({
            "kind": "items",
            "items": [{
                "name": "物品甲", "cat": "器物", "qty0": 1, "holders": ["旧名甲", "人物乙", "人物甲"],
                "owner": {"type": "person", "name": "旧名甲"}, "pos": "贯穿", "rank": 1, "note": "",
                "events": [{"day": 0, "no": 1, "act": "转移", "people_delta": [{"op": "+", "name": "旧名甲"}], "cue": "第1章"}]
            }]
        });
        items_save(&cast_fn, &its).unwrap();
        // 人物甲改名：旧名「旧名甲」进别称
        let notes = items_prune_dangling(
            &cast_fn,
            &cast_with(&[("旧名甲", &[]), ("人物乙", &[])]),
            &cast_with(&[("人物甲", &["旧名甲"]), ("人物乙", &[])]),
            &json!({"factions": []}),
            &json!({"factions": []}),
        );
        assert!(
            notes.iter().any(|n| n.contains("归名")),
            "应报归名：{notes:?}"
        );
        let (back, _) = items_load(&cast_fn);
        let row = &arr(&back, "items")[0];
        assert_eq!(
            str_arr(row, "holders"),
            vec!["人物甲".to_string(), "人物乙".to_string()],
            "归名后去重：{row}"
        );
        assert_eq!(row["owner"]["name"], json!("人物甲"), "归属人归名：{row}");
        let ev0 = &arr(row, "events")[0];
        assert_eq!(
            arr(ev0, "people_delta")[0]["name"],
            json!("人物甲"),
            "事件人物归名：{ev0}"
        );
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 没建账空转且不建表() {
        let d = tmpdir("none");
        let cast_fn = d.join("表甲.json");
        std::fs::write(
            &cast_fn,
            serde_json::to_vec(&cast_with(&[("人物甲", &[])])).unwrap(),
        )
        .unwrap();
        let notes = items_prune_dangling(
            &cast_fn,
            &cast_with(&[("人物甲", &[])]),
            &json!({"people": [], "edges": []}),
            &json!({}),
            &json!({}),
        );
        assert!(notes.is_empty(), "没账不该有任何动静：{notes:?}");
        assert!(!items_file(&cast_fn).is_file(), "级联不该凭空建物品账文件");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 载荷单存不碰人物表且沿用旧note() {
        let d = tmpdir("payloadonly");
        let cast_fn = d.join("表甲.json");
        std::fs::write(
            &cast_fn,
            serde_json::to_vec(&cast_with(&[("人物甲", &[])])).unwrap(),
        )
        .unwrap();
        let old = json!({"kind": "items", "note": "旧的物品说明", "items": []});
        items_save(&cast_fn, &old).unwrap();
        let cast_before = std::fs::read_to_string(&cast_fn).unwrap();
        let payload = json!({"items": [{"name": "物品甲", "cat": "词表外甲类", "qty0": 2, "holders": ["人物甲"], "pos": "贯穿"}]});
        let (ok, notes) = items_payload_save_only(&cast_fn, &payload);
        assert!(ok, "单存应成功：{notes:?}");
        assert_eq!(
            std::fs::read_to_string(&cast_fn).unwrap(),
            cast_before,
            "人物表文件一个字节都不该动"
        );
        let (back, _) = items_load(&cast_fn);
        assert_eq!(
            s(&back, "note"),
            "旧的物品说明",
            "载荷没带 note＝沿用旧说明"
        );
        let row = &arr(&back, "items")[0];
        assert_eq!(s(row, "cat"), "其他", "词表外类目落回");
        assert!(s(row, "note").contains("词表外甲类"), "原词进备注：{row}");
        std::fs::remove_dir_all(&d).ok();
    }

    #[test]
    fn 硬编码守卫_物品账源不含具体作品专名() {
        // 具体作品专名（物品向）；脱敏夹具「人物甲/势力甲/物品甲/测试书甲」不在其列。
        // 字面量拆分书写，避免本测试文件自身含完整专名触发 include_str 自引用。
        const BANNED: &[&str] = &[
            concat!("金箍", "棒"),
            concat!("打神", "鞭"),
            concat!("玄重", "尺"),
            concat!("轩辕", "剑"),
            concat!("割鹿", "刀"),
            concat!("捆仙", "绳"),
        ];
        let sources: &[(&str, &str)] = &[
            ("items.rs", include_str!("items.rs")),
            ("items_guard.rs", include_str!("items_guard.rs")),
            ("update.rs", include_str!("update.rs")),
            ("reconcile.rs", include_str!("reconcile.rs")),
            ("prompt_graph.rs", include_str!("prompt_graph.rs")),
            (
                "with_cast_in_import.rs",
                include_str!("../novel/n08/with_cast_in_import.rs"),
            ),
        ];
        for (name, text) in sources {
            for w in BANNED {
                assert!(!text.contains(w), "{name} 源码含具体作品专名「{w}」");
            }
        }
        // 物品提示词常量确实存在（由上面的整文件断言推得不含禁用专名）
        assert!(
            sources[5].1.contains("ITEM")
                || sources[0].1.contains("ITEM_SYS")
                || sources[5].1.contains("item_scan_prompt"),
            "物品提取提示词常量应在导入源"
        );
        assert!(
            sources[0].1.contains("pub const ITEM_ACTS"),
            "事件动作受控词表应在物品模块"
        );
    }
}
