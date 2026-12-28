//! cast::merge
use super::*;

// ---------------------------------------------------------------- 并表、称呼方向兜底

/// 旧版 `cast_union`：同名的人合一行（别称/身份/依据取并集），关系按「关系词＋两头」去重。
/// 只增不减。旧边同对甲乙同对角色时继承 aa。
pub fn union(base: &Value, extra: &Value) -> Value {
    let mut people: HashMap<String, Value> = HashMap::new();
    let mut people_order: Vec<String> = Vec::new();
    for src in [base, extra] {
        for p in children_people(src) {
            let nm = cast_short(&s(&p, "name"), 12);
            if nm.is_empty() {
                continue;
            }
            if !people.contains_key(&nm) {
                people.insert(
                    nm.clone(),
                    json!({"name": nm, "sex": "", "aliases": [], "kinds": [], "age": "", "age_src": "", "cues": [], "n": 0}),
                );
                people_order.push(nm.clone());
            }
            let q = people.get_mut(&nm).unwrap();
            let n0 = q.get("n").and_then(Value::as_i64).unwrap_or(0);
            q["n"] = json!(n0 + i64_of(&p, "n"));
            for al in str_arr(&p, "aliases") {
                if !al.is_empty()
                    && !q["aliases"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|x| x.as_str() == Some(al.as_str()))
                {
                    q["aliases"].as_array_mut().unwrap().push(json!(al));
                }
            }
            let mut ks: Vec<String> = str_arr(&p, "kinds");
            if ks.is_empty() {
                let k = s(&p, "kind");
                if !k.is_empty() {
                    ks.push(k);
                }
            }
            for kd in ks {
                if !kd.is_empty()
                    && !q["kinds"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|x| x.as_str() == Some(kd.as_str()))
                {
                    q["kinds"].as_array_mut().unwrap().push(json!(kd));
                }
            }
            if !q["kinds"].as_array().unwrap().is_empty() {
                q["kind"] = q["kinds"][0].clone();
            }
            for c in str_arr(&p, "cues") {
                if !c.is_empty()
                    && !q["cues"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|x| x.as_str() == Some(c.as_str()))
                    && q["cues"].as_array().unwrap().len() < 3
                {
                    q["cues"].as_array_mut().unwrap().push(json!(c));
                }
            }
            let incoming_age = s(&p, "age");
            if !incoming_age.trim().is_empty() {
                cast_age_union(q, &incoming_age, &str_arr(&p, "cues"));
            }
            let sx = s(&p, "sex").trim().to_string();
            if (sx == "男" || sx == "女") && s(q, "sex").trim().is_empty() {
                q["sex"] = json!(sx);
            }
            // QCK-331：并表不丢叙事角色——词表内值先到先得，manual 旗一票置真
            {
                let nr = norm_nrole(&s(&p, "nrole"));
                if !nr.is_empty() && s(q, "nrole").is_empty() {
                    q["nrole"] = json!(nr);
                }
                if p.get("nrole_manual")
                    .and_then(Value::as_bool)
                    .unwrap_or(false)
                {
                    q["nrole_manual"] = json!(true);
                }
            }
            for k2 in [
                "kin",
                "hits",
                "generic",
                "at",
                "age_base",
                "age_anchor_day",
                "age_anchor_no",
            ] {
                if let Some(v) = p.get(k2) {
                    if !v.is_null() && q.get(k2).map(|q2| q2.is_null()).unwrap_or(true) {
                        q[k2] = v.clone();
                    }
                }
            }
        }
    }
    let mut edges_map: HashMap<String, Value> = HashMap::new();
    let mut edges_order: Vec<String> = Vec::new();
    for src in [base, extra] {
        for e in arr(src, "edges") {
            let a = cast_short(&s(e, "a"), 12);
            let b = cast_short(&s(e, "b"), 12);
            let rel = cast_short(&s(e, "rel"), 8);
            if a.is_empty() || b.is_empty() || rel.is_empty() || a == b {
                continue;
            }
            let pair = if a <= b {
                format!("{a}|{b}")
            } else {
                format!("{b}|{a}")
            };
            let k = format!("{rel}|{pair}");
            if !edges_map.contains_key(&k) {
                let ar = s(e, "ar");
                let br = s(e, "br");
                let mut carry_aa: Vec<Value> = Vec::new();
                let mut carry_ba: Vec<Value> = Vec::new();
                for qv in edges_map.values() {
                    if s(qv, "a") == a && s(qv, "b") == b && s(qv, "ar") == ar && s(qv, "br") == br
                    {
                        carry_aa = arr(qv, "aa").to_vec();
                        carry_ba = arr(qv, "ba").to_vec();
                        break;
                    }
                }
                let mut nv = json!({"a": a, "b": b, "rel": rel, "n": 0, "cues": [], "ar": ar, "br": br, "aa": carry_aa, "ba": carry_ba, "layer": norm_layer(e.get("layer"))});
                if let Some(at) = e.get("at") {
                    if !at.is_null() {
                        nv["at"] = at.clone();
                    }
                }
                edges_map.insert(k.clone(), nv);
                edges_order.push(k.clone());
            }
            let q = edges_map.get_mut(&k).unwrap();
            let n0 = q.get("n").and_then(Value::as_i64).unwrap_or(0);
            q["n"] = json!(n0 + i64_of(e, "n"));
            for k2 in ["ar", "br", "at"] {
                let ev = s(e, k2);
                if !ev.is_empty() && s(q, k2).is_empty() {
                    q[k2] = e[k2].clone();
                }
            }
            // 层级机械保留：合并同 rel|pair 时取已存在的 layer，缺的那头补齐，不被空值覆盖。
            if q.get("layer").and_then(Value::as_i64).is_none() {
                q["layer"] = json!(norm_layer(e.get("layer")));
            }
            for fld in ["aa", "ba"] {
                for t in str_arr(e, fld) {
                    let cur = q
                        .get(fld)
                        .and_then(Value::as_array)
                        .map(|a| a.len())
                        .unwrap_or(0);
                    let has = q
                        .get(fld)
                        .and_then(Value::as_array)
                        .map(|a| a.iter().any(|x| x.as_str() == Some(t.as_str())))
                        .unwrap_or(false);
                    if !t.is_empty() && !has && cur < 4 {
                        if q.get(fld).is_none() {
                            q[fld] = json!([]);
                        }
                        q[fld].as_array_mut().unwrap().push(json!(t));
                    }
                }
            }
            for c in str_arr(e, "cues") {
                let cur = q["cues"].as_array().map(|a| a.len()).unwrap_or(0);
                let has = q["cues"]
                    .as_array()
                    .map(|a| a.iter().any(|x| x.as_str() == Some(c.as_str())))
                    .unwrap_or(false);
                if !c.is_empty() && !has && cur < 3 {
                    q["cues"].as_array_mut().unwrap().push(json!(c));
                }
            }
        }
    }
    let mut out = base.as_object().cloned().unwrap_or_default();
    let mut ppl: Vec<Value> = people_order
        .iter()
        .filter_map(|k| people.remove(k))
        .collect();
    ppl.sort_by(|x, y| i64_of(y, "n").cmp(&i64_of(x, "n")));
    let mut eds: Vec<Value> = edges_order
        .iter()
        .filter_map(|k| edges_map.remove(k))
        .collect();
    eds.sort_by(|x, y| i64_of(y, "n").cmp(&i64_of(x, "n")));
    out.insert("people".into(), Value::Array(ppl));
    out.insert("edges".into(), Value::Array(eds));
    let mut sus: Vec<Value> = Vec::new();
    for src in [base, extra] {
        for it in arr(src, "未核") {
            if !sus.contains(it) {
                sus.push(it.clone());
            }
        }
    }
    if !sus.is_empty() || !arr(base, "未核").is_empty() {
        sus.truncate(60);
        out.insert("未核".into(), Value::Array(sus));
    }
    // QCK-296：并表出口整表守卫——carry/push 带进来的无背书叙述身份词在此摘掉（存量脏值合并自清）
    let mut cleaned = sanitize_relation_gender(&Value::Object(out)).1;
    let _ = guard_cast_role_calls(&mut cleaned);
    cleaned
}

fn flip_edge(e: &mut Value) {
    let a = e.get("a").cloned().unwrap_or(Value::Null);
    let b = e.get("b").cloned().unwrap_or(Value::Null);
    e["a"] = b;
    e["b"] = a;
    let ar = e.get("ar").cloned().unwrap_or(Value::Null);
    let br = e.get("br").cloned().unwrap_or(Value::Null);
    e["ar"] = br;
    e["br"] = ar;
    let aa = e.get("aa").cloned().unwrap_or(json!([]));
    let ba = e.get("ba").cloned().unwrap_or(json!([]));
    e["aa"] = ba;
    e["ba"] = aa;
}

/// 关系边性别/方向兜底：按人物性别和关系词方向修正反向/关系词错配，修不好就摘掉。
pub fn sanitize_relation_gender(cast: &Value) -> (Vec<String>, Value) {
    let mut next = cast.clone();
    // QCK-331（QCK-332 语义变更）：叙事角色机械清洗——trim 后非空即保留原值（自定义词中性透传），空/全空白删键；manual 旗只认 true（其余形态删键）。
    if let Some(ps) = next.get_mut("people").and_then(Value::as_array_mut) {
        for p in ps.iter_mut() {
            let Some(o) = p.as_object_mut() else { continue };
            let keep = o
                .get("nrole")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("")
                .to_string();
            if keep.is_empty() {
                o.remove("nrole");
            } else {
                o.insert("nrole".into(), json!(keep));
            }
            if o.get("nrole_manual").and_then(Value::as_bool) != Some(true) {
                o.remove("nrole_manual");
            }
        }
    }
    let mut sex_of: HashMap<String, String> = HashMap::new();
    for p in arr(&next, "people") {
        let nm = s(p, "name");
        let sx = norm_sex(&s(p, "sex"));
        if !nm.is_empty() && !sx.is_empty() {
            sex_of.insert(nm.clone(), sx.to_string());
            for al in str_arr(p, "aliases") {
                if !al.is_empty() {
                    sex_of.entry(al).or_insert_with(|| sx.to_string());
                }
            }
        }
    }
    let mut notes: Vec<String> = Vec::new();
    let mut out: Vec<Value> = Vec::new();
    let mut seen_keys: HashSet<String> = HashSet::new();
    for mut e in arr(&next, "edges").to_vec() {
        if !e.is_object() {
            continue;
        }
        let a0 = s(&e, "a");
        let b0 = s(&e, "b");
        let rel0 = s(&e, "rel");
        if a0.is_empty() || b0.is_empty() || a0 == b0 || rel0.is_empty() {
            continue;
        }
        let ar0 = s(&e, "ar");
        let br0 = s(&e, "br");
        if relation_gender_ok(&a0, &b0, &ar0, &br0, &rel0, &sex_of) {
            let pair = if a0 <= b0 {
                format!("{a0}|{b0}")
            } else {
                format!("{b0}|{a0}")
            };
            if seen_keys.insert(format!("{rel0}|{pair}")) {
                out.push(e);
            } else {
                notes.push(format!("合并重复关系 {}-{}-{}", a0, rel0, b0));
            }
            continue;
        }
        let mut changed = false;
        let ap = role_parent_child(&ar0);
        let bp = role_parent_child(&br0);
        if let (Some((a_par, _a_sex)), Some((b_par, _b_sex))) = (ap, bp) {
            if !a_par && b_par {
                flip_edge(&mut e);
                let na = s(&e, "a");
                let nb = s(&e, "b");
                let psex = sex_of
                    .get(&na)
                    .cloned()
                    .or_else(|| role_parent_child(&s(&e, "ar")).map(|x| x.1.to_string()))
                    .unwrap_or_default();
                let csex = sex_of
                    .get(&nb)
                    .cloned()
                    .or_else(|| role_parent_child(&s(&e, "br")).map(|x| x.1.to_string()))
                    .unwrap_or_default();
                if let Some(nr) = rel_from_parent_child(&psex, &csex) {
                    e["rel"] = json!(nr);
                }
                changed = true;
            } else if a_par && !b_par {
                let psex = sex_of
                    .get(&a0)
                    .cloned()
                    .or_else(|| role_parent_child(&s(&e, "ar")).map(|x| x.1.to_string()))
                    .unwrap_or_default();
                let csex = sex_of
                    .get(&b0)
                    .cloned()
                    .or_else(|| role_parent_child(&s(&e, "br")).map(|x| x.1.to_string()))
                    .unwrap_or_default();
                if let Some(nr) = rel_from_parent_child(&psex, &csex) {
                    e["rel"] = json!(nr);
                    changed = true;
                }
            }
        }
        if !changed {
            if let Some((wa, wb)) = rel_expected_sexes(&rel0) {
                let ga = sex_of.get(&a0).map(String::as_str);
                let gb = sex_of.get(&b0).map(String::as_str);
                if ga == Some(wb) && gb == Some(wa) {
                    flip_edge(&mut e);
                    changed = true;
                }
            }
        }
        let na = s(&e, "a");
        let nb = s(&e, "b");
        let nar = s(&e, "ar");
        let nbr = s(&e, "br");
        let nrel = s(&e, "rel");
        if relation_gender_ok(&na, &nb, &nar, &nbr, &nrel, &sex_of) {
            let pair = if na <= nb {
                format!("{na}|{nb}")
            } else {
                format!("{nb}|{na}")
            };
            if !seen_keys.insert(format!("{nrel}|{pair}")) {
                notes.push(format!("关系修正后与已有关系重复：{}-{}-{}", na, nrel, nb));
                continue;
            }
            if changed {
                notes.push(format!(
                    "关系修正：{}-{}-{} → {}-{}-{}",
                    a0, rel0, b0, na, nrel, nb
                ));
            }
            out.push(e);
        } else {
            notes.push(format!(
                "摘掉关系 {}-{}-{}（性别/角色对不上）",
                a0, rel0, b0
            ));
        }
    }
    if let Some(o) = next.as_object_mut() {
        o.insert("edges".into(), Value::Array(out));
    }
    (notes, next)
}

pub(super) fn children_people(src: &Value) -> Vec<Value> {
    arr(src, "people").to_vec()
}

/// 旧版 `_cast_clean_aa`：称呼那一栏只收称呼（≤8 字、无数字/引号标点/说明词）。
pub fn clean_aa(vals: &[String]) -> Vec<String> {
    let bad = Regex::new(r"[「」『』。，；：、（）]").unwrap();
    let mut out: Vec<String> = Vec::new();
    for v in vals {
        let s0 = cast_short(v, 12);
        if s0.is_empty() || s0.chars().count() > 8 || s0.chars().any(|c| c.is_ascii_digit()) {
            continue;
        }
        if bad.is_match(&s0) || s0.contains("卡写") || s0.contains("卡上") {
            continue;
        }
        if !out.contains(&s0) {
            out.push(s0);
        }
    }
    out.truncate(2);
    out
}

/// 旧版 `cast_fix_rank_and_dup`：①排行按年龄摆正 ②同一种「人-角色」关系只留一条。
/// 规则收口：伯父/伯母对侄子的关系词统一成「伯侄」（叔父/婶婶→叔侄）；
/// 依据句明写「留下一个儿子/女儿 X」的边改成父子/父女（或母子/母女）。
pub fn fix_relation_words(edges: &mut Vec<Value>, sex_of: &HashMap<String, String>) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    for x in edges.iter_mut() {
        if !x.is_object() {
            continue;
        }
        let a_nm = s(x, "a");
        let b_nm = s(x, "b");
        let ar = s(x, "ar");
        let br = s(x, "br");
        let mut rel = s(x, "rel");
        let old_rel = rel.clone();
        let cues = str_arr(x, "cues");
        let mut fixed_child = false;
        // 找「留下一个儿子/女儿」前面的最后一个人名，确认主语就是 edge 的甲
        let subject_before = |cue: &str, pos: usize| -> Option<String> {
            let pre = &cue[..pos];
            let mut best: Option<(usize, String)> = None;
            for nm in sex_of.keys() {
                if let Some(k) = pre.rfind(nm.as_str()) {
                    let take = best.as_ref().map(|(bp, _)| k > *bp).unwrap_or(true);
                    if take {
                        best = Some((k, nm.clone()));
                    }
                }
            }
            best.map(|(_, n)| n)
        };
        for cue in &cues {
            if let Some(pos) = cue.find("留下一个儿子") {
                if subject_before(cue, pos).as_deref() != Some(a_nm.as_str()) {
                    continue;
                }
                let tail = &cue[pos..];
                if tail.contains(&b_nm) || sex_of.get(&b_nm).map(|x| x == "男").unwrap_or(false) {
                    if rel == "叔侄" || rel == "伯侄" || rel == "父子" || rel.is_empty() {
                        let a_male = sex_of.get(&a_nm).map(|x| x == "男").unwrap_or(true);
                        x["ar"] = json!(if a_male { "父亲" } else { "母亲" });
                        x["br"] = json!("儿子");
                        x["rel"] = json!(if a_male { "父子" } else { "母子" });
                        rel = s(x, "rel");
                        fixed_child = true;
                        break;
                    }
                }
            }
            if let Some(pos) = cue.find("留下一个女儿") {
                if subject_before(cue, pos).as_deref() != Some(a_nm.as_str()) {
                    continue;
                }
                let tail = &cue[pos..];
                if tail.contains(&b_nm) || sex_of.get(&b_nm).map(|x| x == "女").unwrap_or(false) {
                    if rel == "叔侄" || rel == "伯侄" || rel == "父女" || rel.is_empty() {
                        let a_male = sex_of.get(&a_nm).map(|x| x == "男").unwrap_or(true);
                        x["ar"] = json!(if a_male { "父亲" } else { "母亲" });
                        x["br"] = json!("女儿");
                        x["rel"] = json!(if a_male { "父女" } else { "母女" });
                        rel = s(x, "rel");
                        fixed_child = true;
                        break;
                    }
                }
            }
        }
        if fixed_child {
            notes.push(format!(
                "按依据改 {a_nm}-{}-{b_nm}（原 {old_rel}）",
                s(x, "rel")
            ));
            continue;
        }
        let lc2: Vec<char> = rel.chars().collect();
        let tail2: String = if lc2.len() >= 2 {
            lc2[lc2.len() - 2..].iter().collect()
        } else {
            String::new()
        };
        if matches!(tail2.as_str(), "兄妹" | "姐弟" | "兄弟" | "姐妹") {
            let pfx = if ar.starts_with('堂') || br.starts_with('堂') {
                Some("堂")
            } else if ar.starts_with('表') || br.starts_with('表') {
                Some("表")
            } else {
                None
            };
            if let Some(pf) = pfx {
                let want = format!("{pf}{tail2}");
                if rel != want && (rel.starts_with('堂') || rel.starts_with('表') || lc2.len() == 2)
                {
                    rel = want;
                }
            }
        }
        let has_bo =
            |w: &str| ar.contains(w) || br.contains(w) || w.contains(&ar) || w.contains(&br);
        if rel == "叔侄" && (has_bo("伯") || has_bo("大娘") || has_bo("大伯")) {
            rel = "伯侄".to_string();
        } else if rel == "伯侄" && (has_bo("叔") || has_bo("婶")) {
            rel = "叔侄".to_string();
        }
        if rel != old_rel {
            x["rel"] = json!(rel);
            notes.push(format!(
                "关系词对齐 {a_nm}-{}-{b_nm}（原 {old_rel}）",
                s(x, "rel")
            ));
        }
    }
    notes
}

/// 角色跟年龄明显颠倒的祖孙/父母边：把「外婆/祖父」这类角色放回年长的一头。
pub fn fix_ancestor_roles_by_age(
    edges: &mut Vec<Value>,
    ages: &HashMap<String, f64>,
) -> Vec<String> {
    let ancestor_roles = [
        "父亲",
        "母亲",
        "爸爸",
        "妈妈",
        "爹",
        "娘",
        "祖父",
        "祖母",
        "爷爷",
        "奶奶",
        "外公",
        "外婆",
        "外祖父",
        "外祖母",
    ];
    let desc_roles = ["儿子", "女儿", "孙子", "孙女", "外孙", "外孙女"];
    let is_anc = |r: &str| ancestor_roles.iter().any(|x| r == *x || r.starts_with(x));
    let is_desc = |r: &str| desc_roles.iter().any(|x| r == *x || r.ends_with(x));
    let mut notes = Vec::new();
    for e in edges.iter_mut() {
        let a = s(e, "a");
        let b = s(e, "b");
        let ar = s(e, "ar");
        let br = s(e, "br");
        let (Some(&aa), Some(&bb)) = (ages.get(&a), ages.get(&b)) else {
            continue;
        };
        if (aa - bb).abs() < 1.0 {
            continue;
        }
        let a_anc = is_anc(&ar) && is_desc(&br);
        let b_anc = is_anc(&br) && is_desc(&ar);
        if (a_anc && aa < bb) || (b_anc && bb < aa) {
            e["ar"] = json!(br);
            e["br"] = json!(ar);
            notes.push(format!("角色按年龄摆正 {}-{}-{}", a, s(e, "rel"), b));
        }
    }
    notes
}

pub(super) fn cast_age_map(cast: &Value) -> HashMap<String, f64> {
    let mut ages: HashMap<String, f64> = HashMap::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name");
        let ag = s(p, "age");
        let digits: String = ag
            .chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if !nm.is_empty() {
            if let Ok(n) = digits.parse::<f64>() {
                ages.insert(nm, n);
            }
        }
    }
    ages
}

pub fn fix_rank_and_dup(out: &mut Vec<Value>, ages: &HashMap<String, f64>) -> Vec<String> {
    fix_rank_and_dup_sex(out, ages, &HashMap::new())
}

/// 带性别表的排行修正：排行角色必须跟本人真实性别和年龄一致（堂兄/堂妹 不能性别写反或大小写反）。
pub fn fix_rank_and_dup_sex(
    out: &mut Vec<Value>,
    ages: &HashMap<String, f64>,
    sexes: &HashMap<String, String>,
) -> Vec<String> {
    let rank_parts = |role: &str| -> Option<(String, bool, bool)> {
        let chars: Vec<char> = role.trim().chars().collect();
        let last = *chars.last()?;
        let (older, male) = match last {
            '兄' | '哥' => (true, true),
            '弟' => (false, true),
            '姐' => (true, false),
            '妹' => (false, false),
            _ => return None,
        };
        let prefix: String = chars[..chars.len() - 1].iter().collect();
        Some((prefix, older, male))
    };
    let mut fixed: Vec<String> = Vec::new();
    for x in out.iter_mut() {
        let a_nm = s(x, "a");
        let b_nm = s(x, "b");
        let ar = s(x, "ar");
        let br = s(x, "br");
        let (Some((pa, oa, ma_role)), Some((pb, ob, mb_role))) = (rank_parts(&ar), rank_parts(&br))
        else {
            continue;
        };
        let (Some(&aa), Some(&bb)) = (ages.get(&a_nm), ages.get(&b_nm)) else {
            continue;
        };
        if (aa - bb).abs() < 0.5 {
            continue;
        }
        let a_older = aa > bb;
        let sex_male = |nm: &str, role_male: bool| -> bool {
            sexes.get(nm).map(|x| x == "男").unwrap_or(role_male)
        };
        let a_male = sex_male(&a_nm, ma_role);
        let b_male = sex_male(&b_nm, mb_role);
        let elder_role = if oa {
            Some(ar.clone())
        } else if ob {
            Some(br.clone())
        } else {
            None
        };
        let young_role = if !oa {
            Some(ar.clone())
        } else if !ob {
            Some(br.clone())
        } else {
            None
        };
        let role_gender_matches = |role: &str, male: bool| -> bool {
            role.chars()
                .last()
                .map(|c| matches!(c, '兄' | '哥' | '弟') == male)
                .unwrap_or(false)
        };
        let mut want_a;
        let mut want_b;
        if a_older {
            want_a = elder_role
                .clone()
                .filter(|r| role_gender_matches(r, a_male))
                .unwrap_or_else(|| {
                    let suffix = if a_male {
                        if pa.contains('兄') { "兄" } else { "哥" }
                    } else {
                        "姐"
                    };
                    format!("{pa}{suffix}")
                });
            want_b = young_role
                .clone()
                .filter(|r| role_gender_matches(r, b_male))
                .unwrap_or_else(|| {
                    let suffix = if b_male { "弟" } else { "妹" };
                    format!("{pb}{suffix}")
                });
        } else {
            want_a = young_role
                .clone()
                .filter(|r| role_gender_matches(r, a_male))
                .unwrap_or_else(|| {
                    let suffix = if a_male { "弟" } else { "妹" };
                    format!("{pa}{suffix}")
                });
            want_b = elder_role
                .clone()
                .filter(|r| role_gender_matches(r, b_male))
                .unwrap_or_else(|| {
                    let suffix = if b_male {
                        if pb.contains('兄') { "兄" } else { "哥" }
                    } else {
                        "姐"
                    };
                    format!("{pb}{suffix}")
                });
        }
        let rel_old = s(x, "rel");
        let lc: Vec<char> = rel_old.chars().collect();
        let tail2: String = if lc.len() >= 2 {
            lc[lc.len() - 2..].iter().collect()
        } else {
            String::new()
        };
        let rel_new = if matches!(tail2.as_str(), "兄妹" | "姐弟" | "兄弟" | "姐妹") {
            let pfx: String = lc[..lc.len() - 2].iter().collect();
            let (om, ym) = if a_older {
                (a_male, b_male)
            } else {
                (b_male, a_male)
            };
            let tail = if om {
                if ym { "兄弟" } else { "兄妹" }
            } else if ym {
                "姐弟"
            } else {
                "姐妹"
            };
            format!("{pfx}{tail}")
        } else {
            rel_old.clone()
        };
        if want_a != ar || want_b != br || rel_new != rel_old {
            x["ar"] = json!(want_a);
            x["br"] = json!(want_b);
            x["rel"] = json!(rel_new);
            fixed.push(format!(
                "排行摆正 {}-{}-{}（{} {}岁，{} {}岁）",
                a_nm, rel_new, b_nm, a_nm, aa, b_nm, bb
            ));
        }
        let _ = (&mut want_a, &mut want_b);
    }
    let mut seen: HashSet<String> = HashSet::new();
    let mut ded: Vec<Value> = Vec::new();
    for x in out.iter() {
        let a = s(x, "a");
        let b = s(x, "b");
        let pair = if a <= b {
            format!("{a}|{b}")
        } else {
            format!("{b}|{a}")
        };
        let mut roles = vec![format!("{a}:{}", s(x, "ar")), format!("{b}:{}", s(x, "br"))];
        roles.sort();
        let key = format!("{pair}##{}", roles.join("|"));
        if seen.contains(&key) {
            continue;
        }
        seen.insert(key);
        ded.push(x.clone());
    }
    if ded.len() != out.len() {
        fixed.push(format!(
            "去掉同一种人-角色关系的重复 {} 条",
            out.len() - ded.len()
        ));
    }
    *out = ded;
    fixed
}

/// 旧版 `cast_fix_aa_dir`：称呼方向的机械兜底（称呼指向甲自己、却不是乙的叫法 → 挪到乙→甲那条边）。
pub fn fix_aa_dir(edges: &mut Vec<Value>, people_v: &Value) -> Vec<String> {
    let mut names: HashMap<String, HashSet<String>> = HashMap::new();
    for p in arr(people_v, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        let entry = names.entry(nm.clone()).or_default();
        entry.insert(nm);
        for al in str_arr(p, "aliases") {
            let al = cast_short(&al, 12);
            if !al.is_empty() {
                entry.insert(al);
            }
        }
    }
    let mut sex_of: HashMap<String, String> = HashMap::new();
    for p in arr(people_v, "people") {
        let sx = s(p, "sex").trim().to_string();
        if sx == "男" || sx == "女" {
            let nm = cast_short(&s(p, "name"), 12);
            if !nm.is_empty() {
                sex_of.entry(nm.clone()).or_insert_with(|| sx.clone());
            }
            for al in str_arr(p, "aliases") {
                let al = cast_short(&al, 12);
                if !al.is_empty() {
                    sex_of.entry(al).or_insert_with(|| sx.clone());
                }
            }
        }
    }
    let sex_as = |nm: &str| -> Option<&'static str> {
        match sex_of.get(nm).map(|x| x.as_str()) {
            Some("男") => Some("男"),
            Some("女") => Some("女"),
            _ => None,
        }
    };
    let mut notes: Vec<String> = Vec::new();
    for i in 0..edges.len() {
        let aa: Vec<String> = str_arr(&edges[i], "aa")
            .into_iter()
            .filter(|t| !t.is_empty())
            .collect();
        if aa.is_empty() {
            continue;
        }
        let a = s(&edges[i], "a");
        let b = s(&edges[i], "b");
        let (Some(a_set), Some(b_set)) = (names.get(&a), names.get(&b)) else {
            continue;
        };
        let ga: Option<&'static str> = role_gender(&s(&edges[i], "ar")).or_else(|| sex_as(&a));
        let gb: Option<&'static str> = role_gender(&s(&edges[i], "br")).or_else(|| sex_as(&b));
        let mut keep: Vec<String> = Vec::new();
        let mut back: Vec<String> = Vec::new();
        let mut bad_gender: Vec<String> = Vec::new();
        for t in aa {
            if a_set.contains(&t) && !b_set.contains(&t) {
                back.push(t);
                continue;
            }
            if let Some(gt) = role_gender(&t) {
                if let Some(gbv) = gb {
                    if gbv != gt {
                        let a_match = ga.map(|g| g == gt).unwrap_or(true);
                        if a_match {
                            back.push(t);
                        } else {
                            bad_gender.push(t);
                        }
                        continue;
                    }
                }
            }
            keep.push(t);
        }
        if !bad_gender.is_empty() {
            let rel = s(&edges[i], "rel");
            notes.push(format!(
                "{a}-{}-{b} 摘掉跟乙性别对不上的称呼「{}」",
                if rel.is_empty() { "?" } else { &rel },
                bad_gender.join("、")
            ));
        }
        if back.is_empty() && bad_gender.is_empty() {
            continue;
        }
        let keep4: Vec<String> = keep.iter().take(4).cloned().collect();
        edges[i]["aa"] = json!(keep4);
        if back.is_empty() {
            continue;
        }
        let mut rest: Vec<String> = Vec::new();
        for t in back {
            let mut tgt: Option<usize> = None;
            for j in 0..edges.len() {
                if j != i && s(&edges[j], "a") == b && s(&edges[j], "b") == a {
                    let has = str_arr(&edges[j], "aa").iter().any(|x| *x == t);
                    let cur = edges[j]
                        .get("aa")
                        .and_then(Value::as_array)
                        .map(|x| x.len())
                        .unwrap_or(0);
                    if !has && cur < 4 {
                        tgt = Some(j);
                        break;
                    }
                }
            }
            if let Some(j) = tgt {
                if edges[j].get("aa").is_none() {
                    edges[j]["aa"] = json!([]);
                }
                edges[j]["aa"].as_array_mut().unwrap().push(json!(t));
                notes.push(format!("{b}称{a}「{t}」挪到{}那条", {
                    let r = s(&edges[j], "rel");
                    if r.is_empty() { "?".to_string() } else { r }
                }));
            } else {
                rest.push(t);
            }
        }
        if !rest.is_empty() && keep.is_empty() {
            let rel_old = s(&edges[i], "rel");
            let ar_old = s(&edges[i], "ar");
            let br_old = s(&edges[i], "br");
            edges[i]["a"] = json!(b);
            edges[i]["b"] = json!(a);
            edges[i]["ar"] = json!(br_old);
            edges[i]["br"] = json!(ar_old);
            let r4: Vec<String> = rest.iter().take(4).cloned().collect();
            edges[i]["aa"] = json!(r4);
            notes.push(format!(
                "{b}称{a}「{}」（这条关系整条翻了过来）",
                rest.join("、")
            ));
            let _ = rel_old;
        } else if !rest.is_empty() {
            let rel = s(&edges[i], "rel");
            notes.push(format!(
                "{a}-{}-{b} 摘掉挂反的称呼「{}」",
                if rel.is_empty() { "?" } else { &rel },
                rest.join("、")
            ));
        }
    }
    notes
}

#[cfg(test)]
mod relation_gender_tests {
    use super::*;

    fn person(name: &str, sex: &str) -> Value {
        json!({"name": name, "sex": sex, "aliases": [], "kinds": []})
    }

    #[test]
    fn rejects_directional_relation_gender_mismatch() {
        let sex_of: HashMap<String, String> = HashMap::from([
            ("甲".to_string(), "女".to_string()),
            ("乙".to_string(), "男".to_string()),
            ("丙".to_string(), "女".to_string()),
        ]);
        assert!(!relation_gender_ok(
            "甲", "乙", "女儿", "父亲", "父女", &sex_of
        ));
        assert!(!relation_gender_ok(
            "丙", "甲", "女儿", "母亲", "父女", &sex_of
        ));
        assert!(relation_gender_ok(
            "乙", "甲", "父亲", "女儿", "父女", &sex_of
        ));
        assert!(relation_gender_ok(
            "甲", "丙", "母亲", "女儿", "母女", &sex_of
        ));
    }

    /// QCK-278 口径：第一关系优先是提示词语义规则，机械 sanitize 不按关系词组合摘边、不判层——
    /// 亲缘＋配偶/情人两条边（含血亲对的明写第二层）同时进 sanitize 时都保留，
    /// layer 字段随边原样留着，删不删、算第几层由模型按 REL_PRIMARY_RULES 判断。
    #[test]
    fn sanitizer_is_mechanical_and_never_judges_relation_layers() {
        let cast = json!({
            "people": [person("人物甲", "男"), person("人物乙", "女")],
            "edges": [
                {"a": "人物甲", "ar": "丈夫", "rel": "夫妻", "b": "人物乙", "br": "妻子", "n": 2, "layer": 1, "cues": ["人物甲娶了人物乙", "二人成婚"]},
                {"a": "人物甲", "ar": "父亲", "rel": "父女", "b": "人物乙", "br": "女儿", "n": 1, "layer": 1, "cues": ["人物甲看向人物乙"]},
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "n": 1, "layer": 2, "cues": ["人物甲把人物乙当心尖上的人"]}
            ]
        });
        let (notes, clean) = sanitize_relation_gender(&cast);
        let es = arr(&clean, "edges");
        assert_eq!(es.len(), 3, "sanitize 只做机械校验，不按关系词组合语义摘边");
        assert!(es.iter().any(|e| s(e, "rel") == "夫妻"));
        assert!(es.iter().any(|e| s(e, "rel") == "父女"));
        // 血亲对（父女）的明写第二层边机械上也保留，代码不删
        let qr = es
            .iter()
            .find(|e| s(e, "rel") == "情人")
            .expect("血亲对第二层边被机械摘掉");
        assert_eq!(norm_layer(qr.get("layer")), 2);
        assert!(notes.is_empty(), "机械层不应产生任何摘边记录：{notes:?}");
    }

    #[test]
    fn sanitizer_flips_and_renames_relations_then_drops_unfixable() {
        let cast = json!({
            "people": [person("甲", "女"), person("乙", "男"), person("丙", "女")],
            "edges": [
                {"a": "甲", "ar": "女儿", "rel": "父女", "b": "乙", "br": "父亲"},
                {"a": "丙", "ar": "女儿", "rel": "父女", "b": "甲", "br": "母亲"},
                {"a": "甲", "ar": "母亲", "rel": "母女", "b": "丙", "br": "女儿"},
                {"a": "甲", "ar": "", "rel": "父女", "b": "丙", "br": ""}
            ]
        });
        let (notes, clean) = sanitize_relation_gender(&cast);
        let es = arr(&clean, "edges");
        assert_eq!(
            es.len(),
            2,
            "unfixable same-sex father-daughter edge should be dropped"
        );
        assert!(es.iter().any(|e| s(e, "a") == "乙"
            && s(e, "rel") == "父女"
            && s(e, "b") == "甲"
            && s(e, "ar") == "父亲"
            && s(e, "br") == "女儿"));
        assert!(es.iter().any(|e| s(e, "a") == "甲"
            && s(e, "rel") == "母女"
            && s(e, "b") == "丙"
            && s(e, "ar") == "母亲"
            && s(e, "br") == "女儿"));
        assert!(!notes.is_empty());
    }

    #[test]
    fn 并表保留年龄锚点与来源字段() {
        let base = json!({"people": [], "edges": []});
        let extra = json!({"people": [{
            "name": "人物甲", "age": "12岁", "cues": ["人物甲今年12岁"],
            "age_base": "12岁", "age_anchor_day": 400, "age_anchor_no": 9
        }], "edges": []});
        let out = union(&base, &extra);
        let p0 = &out["people"][0];
        assert_eq!(s(p0, "age"), "12岁");
        assert_eq!(s(p0, "age_src"), AGE_SRC_EXPLICIT);
        assert_eq!(i64_of(p0, "age_anchor_day"), 400);
        assert_eq!(i64_of(p0, "age_anchor_no"), 9);
        assert_eq!(s(p0, "age_base"), "12岁");
    }

    #[test]
    fn 并表年龄不被后来的推断区间压掉明确值() {
        let base = json!({"people": [{"name": "人物甲", "age": "12岁", "age_src": AGE_SRC_EXPLICIT, "cues": ["人物甲今年12岁"]}], "edges": []});
        let extra = json!({"people": [{"name": "人物甲", "age": "15-18岁", "cues": ["看着像高中生"]}], "edges": []});
        let out = union(&base, &extra);
        assert_eq!(s(&out["people"][0], "age"), "12岁");
        assert_eq!(s(&out["people"][0], "age_src"), AGE_SRC_EXPLICIT);
        // 推断区间那条依据仍然留在表里，供后续复核
        assert!(
            str_arr(&out["people"][0], "cues")
                .iter()
                .any(|x| x.contains("高中生"))
        );
    }

    /// QCK-279 措辞守卫：第一关系优先统一口径为全称开放版（第一层＝血亲/明面关系、第二层＝别的
    /// 关系不限于配偶/情人、没有血亲/明面关系时别的关系就作为第一层），六处关系提示词入口各注入
    /// 一次，schema layer 口径同步全称版；旧的穷举窄口径与旧「多层共存」字面在全部相关源文件清零
    /// （禁字面用拼接构造，避免守卫自身命中检查）。
    #[test]
    fn 第一关系优先口径注入与旧并存字面清零() {
        let old_key = ["不得用现实常识、伦理或亲属逻辑", "去否定原文明写的关系层"].concat();
        let old_coexist = ["同一对人物之间可以同时成立", "多层关系"].concat();
        let old_multi_edge = ["同一对人物可以有多层", "关系边"].concat();
        let old_closure = ["同一对可多层", "并存"].concat();
        // QCK-278 前的旧「血亲一律摘第二层」字面
        let old_drop = ["不另留配偶/", "情人边"].concat();
        let old_keep_only = ["只保留血亲这条第一关", "系"].concat();
        // QCK-279 推翻的穷举窄口径字面（禁字面拼接构造）
        let old_qu = ["区分血亲与", "非血亲"].concat();
        let old_blood_first = ["血亲成立时血亲就是", "第一关系"].concat();
        let old_fei = ["非血亲（姻亲如岳母/女婿", "、姐夫/小姨子、叔嫂"].concat();
        let old_coexist2 = ["原文明写的配偶/情人作为", "第二关系并存保留"].concat();
        let old_pair_layer = ["血亲对的血亲层=1", "，非血亲对的原有亲属/身份层=1"].concat();
        let old_schema = ["最基础亲缘/辈分层=", "1"].concat();
        let old_schema2 = ["原文明写的配偶/情人等", "第二层=2"].concat();
        let old_kin_only = ["最基础的亲缘/", "辈分层"].concat();
        let old_blood_rule = ["以血亲这条第一", "关系为准"].concat();
        let old_keep2 = ["也保存为第二关系、", "不再删除"].concat();
        assert!(
            include_str!("../cast.rs").contains("pub const REL_PRIMARY_RULES"),
            "cast.rs 缺 REL_PRIMARY_RULES 定义"
        );
        // 全称开放口径关键句
        assert!(REL_PRIMARY_RULES.contains("第一关系优先，必须报、必须留"));
        assert!(REL_PRIMARY_RULES.contains("第一层＝血亲/明面关系"));
        assert!(
            REL_PRIMARY_RULES.contains(
                "别的关系（情人等，凡你按原文能理解坐实的其它关系都算，不限于配偶/情人）"
            ),
            "缺第二层全称开放条款"
        );
        assert!(REL_PRIMARY_RULES.contains("这一对若没有血亲/明面关系"));
        assert!(REL_PRIMARY_RULES.contains("就作为第一层"));
        assert!(REL_PRIMARY_RULES.contains("绝不因为没有亲缘第一层就不报、不显示或丢掉"));
        assert!(REL_PRIMARY_RULES.contains("玩笑、昵称、打趣式称呼不算关系成立"));
        assert!(REL_PRIMARY_RULES.contains("全由你按原文判断"));
        assert!(REL_PRIMARY_RULES.contains("用 layer 标层级"));
        assert!(!REL_PRIMARY_RULES.contains(&old_drop), "残留血亲摘边旧字面");
        assert!(
            !REL_PRIMARY_RULES.contains(&old_keep_only),
            "残留旧「只保留血亲」字面"
        );
        // calls.rs 闭包规则2 同步全称口径
        assert!(
            include_str!("calls.rs")
                .contains("这一对没有血亲/明面关系时，它们之间别的关系（情人等）就作为第一关系"),
            "calls.rs 闭包规则2 未同步无亲缘时别的关系作第一关系"
        );
        assert!(
            include_str!("calls.rs").contains("不限于配偶/情人"),
            "calls.rs 闭包规则2 缺开放枚举"
        );
        let six: [(&str, &str); 6] = [
            ("scan_core.rs", include_str!("scan_core.rs")),
            ("refine.rs", include_str!("refine.rs")),
            ("update.rs", include_str!("update.rs")),
            ("relation_audit.rs", include_str!("relation_audit.rs")),
            ("card_relations.rs", include_str!("card_relations.rs")),
            ("prompt_graph.rs", include_str!("prompt_graph.rs")),
        ];
        for (name, src) in &six {
            assert_eq!(
                src.matches("REL_PRIMARY_RULES").count(),
                1,
                "{name} 的 REL_PRIMARY_RULES 注入应恰好一次"
            );
            // schema layer 口径已同步全称开放版
            assert!(
                src.contains("第一层＝血亲/明面关系"),
                "{name} 的 layer 口径未同步全称版"
            );
            assert!(
                src.contains("没有血亲/明面关系时别的关系如情人等就作为第一层"),
                "{name} 缺无亲缘时别的关系作第一层条款"
            );
            assert!(
                src.contains("不限于配偶/情人"),
                "{name} layer 口径缺开放枚举"
            );
        }
        let mut all: Vec<(&str, &str)> = six.to_vec();
        all.push(("calls.rs", include_str!("calls.rs")));
        all.push(("merge.rs", include_str!("merge.rs")));
        all.push(("cast.rs", include_str!("../cast.rs")));
        let forbidden: Vec<String> = vec![
            old_key.clone(),
            old_coexist.clone(),
            old_multi_edge.clone(),
            old_closure.clone(),
            old_drop.clone(),
            old_keep_only.clone(),
            old_qu,
            old_blood_first,
            old_fei,
            old_coexist2,
            old_pair_layer,
            old_schema,
            old_schema2,
            old_kin_only,
            old_blood_rule,
            old_keep2,
        ];
        for (name, src) in &all {
            for lit in &forbidden {
                assert!(
                    !src.contains(lit.as_str()),
                    "{name} 残留旧窄口径字面「{lit}」"
                );
            }
        }
        assert!(
            include_str!("calls.rs").contains("第一关系"),
            "calls.rs 缺第一关系优先口径"
        );
    }

    /// QCK-289 措辞守卫：第二层「种类互斥＋常识相容判断归模型」新规则注入统一口径本体
    /// （六个 runtime 注入口随注入链自动带上，各文件 REL_PRIMARY_RULES 字面仍恰好一次）
    /// 与 calls.rs REL_CLOSURE_Q/REL_VERIFY_Q 两处内联同步；QCK-279 全称开放字句整体保留；
    /// QCK-288 证据规则字句已回退清零；具体关系组合禁字面只在新规则切片内核验，
    /// 不触碰 279 既有「不限于配偶/情人」措辞。只数生产代码（#\[cfg(test)\] 之前）。
    #[test]
    fn 第二层种类互斥口径注入全部关系口() {
        fn prod(src: &str) -> &str {
            src.split("#[cfg(test)]").next().unwrap_or(src)
        }
        // QCK-279 既有关键短语仍在全称开放口径里（v0.2 起第二层成立判据为「能坐实」口径）
        for lit in [
            "第一关系优先，必须报、必须留",
            "第一层＝血亲/明面关系",
            "玩笑、昵称、打趣式称呼不算关系成立",
            "全由你按原文判断",
        ] {
            assert!(
                REL_PRIMARY_RULES.contains(lit),
                "REL_PRIMARY_RULES 丢了 QCK-279 字句「{lit}」"
            );
        }
        // QCK-289 新规则进统一口径本体（v0.2：放宽成立口径＋第二层第一层种类边判删）
        for lit in [
            "不同种类",
            "换方向",
            "正常人的常识",
            "常理上不能并存",
            "按原文能坐实的多层关系照旧并存保留",
            "判删",
            "按原文能坐实",
            "不必原文逐字写明",
        ] {
            assert!(
                REL_PRIMARY_RULES.contains(lit),
                "REL_PRIMARY_RULES 缺 QCK-289 新字句「{lit}」"
            );
        }
        // QCK-290：第一层只报一条（S1）＋种类互斥坐实豁免（S2）进常量本体与内联口
        let s1 = "同一对人物第一层只报一条：按原文最基础、最坐实的那条血亲/明面关系；另一种第一层种类关系与之常理互斥、按原文又坐实不了同时存在的，不建、已建的判删；按原文能坐实两者都真实存在的，照旧并存保留。";
        let s2 = "按原文能坐实两者都真实存在的照旧并存保留，不受本句种类限制。";
        assert!(
            REL_PRIMARY_RULES.contains(s1),
            "REL_PRIMARY_RULES 缺 QCK-290 第一层只报一条句"
        );
        assert!(
            REL_PRIMARY_RULES.contains(s2),
            "REL_PRIMARY_RULES 缺 QCK-290 种类互斥坐实豁免句"
        );
        assert!(
            crate::cast::calls::REL_CLOSURE_Q.contains(s1)
                && crate::cast::calls::REL_CLOSURE_Q.contains(s2),
            "calls.rs REL_CLOSURE_Q 缺 QCK-290 同步句（S1＋S2）"
        );
        assert!(
            crate::cast::calls::REL_VERIFY_Q.contains(s1),
            "calls.rs REL_VERIFY_Q 缺 QCK-290 第一层只报一条句"
        );
        assert!(
            crate::cast::card_relations::CARD_REL_Q.contains(s1),
            "card_relations.rs CARD_REL_Q 缺 QCK-290 第一层只报一条句"
        );
        assert!(
            crate::cast::card_relations::REL_FILL_Q.contains(s1),
            "card_relations.rs REL_FILL_Q 缺 QCK-290 第一层只报一条句"
        );
        // 新规则句本体不含具体关系组合字面与旧「明写」判据（只查从起始句到常量末尾的切片）
        let idx = REL_PRIMARY_RULES
            .find("同一对人物已有第一层血亲/明面关系时")
            .expect("REL_PRIMARY_RULES 缺 QCK-289 新规则起始句");
        let new_rule = &REL_PRIMARY_RULES[idx..];
        for lit in ["夫妻", "父女", "姐弟", "兄妹", "原文明写"] {
            assert!(!new_rule.contains(lit), "新规则句写入了禁字面「{lit}」");
        }
        // 六个关系提示词入口仍各注入统一口径恰好一次（新规则随注入链自动带上）
        let six: [(&str, &str); 6] = [
            ("scan_core.rs", include_str!("scan_core.rs")),
            ("update.rs", include_str!("update.rs")),
            ("refine.rs", include_str!("refine.rs")),
            ("card_relations.rs", include_str!("card_relations.rs")),
            ("relation_audit.rs", include_str!("relation_audit.rs")),
            ("prompt_graph.rs", include_str!("prompt_graph.rs")),
        ];
        for (name, src) in &six {
            assert_eq!(
                src.matches("REL_PRIMARY_RULES").count(),
                1,
                "{name} 的 REL_PRIMARY_RULES 注入应恰好一次"
            );
            // v0.2：各口内联 layer 口径句同步「能坐实」判据（含 card_relations CARD_REL_Q）
            let body = prod(src);
            assert!(
                body.contains("按原文能坐实才建"),
                "{name} layer 口径句未同步能坐实判据"
            );
            assert!(
                body.contains("不算关系成立、不建第二层"),
                "{name} layer 口径句残留旧不算明写判据"
            );
        }
        // calls.rs 闭包/核对两常量内联同步：闭包含种类互斥句，两常量各含常理判断句
        let calls = prod(include_str!("calls.rs"));
        assert!(
            calls.contains("不同种类"),
            "calls.rs 闭包缺第二层种类互斥口径"
        );
        assert!(
            calls.matches("常理").count() >= 2,
            "calls.rs 闭包/核对两处常理判断口径缺其一"
        );
        for lit in ["判删", "按原文能坐实", "换方向"] {
            assert!(calls.contains(lit), "calls.rs 缺 v0.2 同步字面「{lit}」");
        }
        // QCK-288 证据规则字句在全部生产段回退清零
        let mut sites: Vec<(&str, &str)> = six.to_vec();
        sites.push(("calls.rs", include_str!("calls.rs")));
        sites.push(("cast.rs", include_str!("../cast.rs")));
        for (name, src) in &sites {
            let body = prod(src);
            for lit in ["未具名", "不得仅凭对白里的称谓词"] {
                assert!(
                    !body.contains(lit),
                    "{name} 生产段残留 QCK-288 字面「{lit}」"
                );
            }
            // v0.2 旧「明写」成立判据字面在各关系口生产段清零（无关语义明写不在清单内）
            for lit in [
                "原文明写才建",
                "不算明写",
                "凡原文明写",
                "是否明写",
                "原文没有明写",
                "并未明写",
                "明确写出这两个人的关系",
            ] {
                assert!(
                    !body.contains(lit),
                    "{name} 生产段残留旧成立判据字面「{lit}」"
                );
            }
        }
    }

    /// QCK-291：思考口守卫——semantic_opts_think 本地思考开、semantic_opts 基线不动（think 为 None）；
    /// 白名单外口（fill_calls 补空称呼/PROFILE_FILL_Q 年龄性别/年龄复核/CARD_REL_Q/scan_core）保持关。
    /// QCK-324 口径演进：calls 闭包/核对两口与 refine 修正口、relations 非白名单口系死函数
    /// （complete_relations_via_paths/repair_relations_from_text/infer_relation_for_call）内永不执行的
    /// chat_opt 调用点，随编译器确认死代码整组删除；本守卫计数同步（calls 开2→0、refine 开2→1、relations 关1→0），
    /// 活跃口分布口径不变。
    #[test]
    fn qck291_think_opts_guard() {
        use super::super::prompt_graph;
        assert_eq!(prompt_graph::semantic_opts_think().think, Some(true));
        assert_eq!(prompt_graph::semantic_opts_think().remote_think, Some(true));
        assert!(
            prompt_graph::semantic_opts().think.is_none(),
            "semantic_opts 基线被改动：think 应为 None（THINK_DEFAULT 关）"
        );
        // 生产段（剔除 #[cfg(test)] 之后）think 字面分布与 spec 落点一致
        fn prod(src: &str) -> &str {
            src.split("#[cfg(test)]").next().unwrap_or(src)
        }
        let calls = prod(include_str!("calls.rs"));
        let refine = prod(include_str!("refine.rs"));
        let relations = prod(include_str!("relations.rs"));
        // 开（QCK-324 后）：calls 两口随死函数删净、refine 完善一口、relations 候选对补关系一口
        assert_eq!(calls.matches(" think: Some(true)").count(), 0);
        assert_eq!(refine.matches(" think: Some(true)").count(), 1);
        assert_eq!(relations.matches(" think: Some(true)").count(), 1);
        // 关：calls fill_calls、refine 补空称呼＋叙事角色推理（QCK-331 新增闭口）、relations 非白名单口已随死链删净、card_relations CARD_REL_Q
        assert_eq!(calls.matches(" think: Some(false)").count(), 1);
        assert_eq!(refine.matches(" think: Some(false)").count(), 2);
        assert_eq!(relations.matches(" think: Some(false)").count(), 0);
        assert_eq!(
            prod(include_str!("card_relations.rs"))
                .matches(" think: Some(false)")
                .count(),
            1
        );
        // 经辅助函数开口的两处调用点各恰好一次，且基线辅助未被顺手改
        assert_eq!(
            prod(include_str!("update.rs"))
                .matches("semantic_opts_think()")
                .count(),
            1
        );
        assert_eq!(
            prod(include_str!("prompt_graph.rs"))
                .matches("chat_plain_think(port")
                .count(),
            1
        );
        // scan_core 两口仍走 semantic_opts 基线
        assert_eq!(
            prod(include_str!("scan_core.rs"))
                .matches("semantic_opts()")
                .count(),
            2
        );
    }

    /// QCK-292：思考额度守卫——开思考的五口 max_tokens 已含 4096 思考余量
    /// （闭口 8192→12288、核对提议 4096→8192、补关系公式 +THINK_TOKENS、修正/完善 8192→12288）；
    /// 未动口字面（fill_calls 16384、非白名单 1024、补空称呼 .min(8192)、逐边核对 16384）计数不变。
    /// QCK-324 口径演进：calls 闭口/核对口与 refine 修正口的额度字面、relations 非白名单两口 1024 均系
    /// 死函数内永不执行的调用点，随死链删净；计数同步（calls 12288 1→0、8192 1→0、refine 12288 2→1、
    /// relations 1024 2→0），活跃口额度口径不变。
    #[test]
    fn qck292_think_budget_guard() {
        fn prod(src: &str) -> &str {
            src.split("#[cfg(test)]").next().unwrap_or(src)
        }
        let calls = prod(include_str!("calls.rs"));
        let relations = prod(include_str!("relations.rs"));
        let refine = prod(include_str!("refine.rs"));
        // calls：闭口/核对两口额度字面随死函数删净（QCK-324），旧 4096 清零、fill_calls 16384 不动
        assert_eq!(calls.matches(" 12288,").count(), 0);
        assert_eq!(calls.matches(" 8192,").count(), 0);
        assert_eq!(calls.matches(" 4096,").count(), 0);
        assert_eq!(calls.matches(" 16384,").count(), 1);
        // relations：公式整体加思考额度，1024 两口未动
        assert_eq!(
            relations
                .matches(".min(3600) + novel::THINK_TOKENS")
                .count(),
            1
        );
        assert_eq!(relations.matches(" 1024,").count(), 0); // QCK-324：两口随死链（infer/EDGE_CALL）删净
        // refine：完善一口 12288（修正口随死函数删净 QCK-324），旧 8192 字面清零；
        // .min(8192)＝补空称呼＋叙事角色推理（QCK-331 同口径闭口预算）两口
        assert_eq!(refine.matches(" 12288,").count(), 1);
        assert_eq!(refine.matches(" 8192,").count(), 0);
        assert_eq!(refine.matches(".min(8192)").count(), 2);
        // relation_audit 逐边核对口（16384 已含余量）不动
        assert_eq!(
            prod(include_str!("relation_audit.rs"))
                .matches(" 16384,")
                .count(),
            1
        );
    }

    /// QCK-331（QCK-332 语义）：落盘→读回 round-trip：nrole/nrole_manual 不丢；自定义词 trim 后原值保留、坏 manual 旗删键。
    #[test]
    fn 存盘读回叙事角色字段不丢() {
        let d = std::env::temp_dir().join(format!("qck331-rt-{}-{}", std::process::id(), line!()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let book = d.join("书.txt");
        std::fs::write(&book, "测试正文").unwrap();
        let cast = json!({"people": [
            {"name": "人物甲", "nrole": "男主", "nrole_manual": true, "n": 1},
            {"name": "人物乙", "nrole": "越界角色", "nrole_manual": "坏旗", "n": 1}
        ], "edges": []});
        let _fp = save(&d, &book, &cast).unwrap();
        let back = load(&d, &book).expect("存盘后应能读回");
        let ppl = arr(&back, "people");
        let jia = ppl.iter().find(|x| x["name"] == "人物甲").unwrap();
        assert_eq!(jia["nrole"], "男主");
        assert_eq!(jia["nrole_manual"], true);
        let yi = ppl.iter().find(|x| x["name"] == "人物乙").unwrap();
        assert_eq!(
            yi["nrole"], "越界角色",
            "QCK-332：词表外自定义词存盘即保留（中性透传）：{yi}"
        );
        assert!(yi.get("nrole_manual").is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    /// QCK-331：并表不丢叙事角色字段；词表外值与坏 manual 旗机械清洗。
    #[test]
    fn 并表保留叙事角色字段且清洗越界值() {
        let base = json!({
            "people": [
                {"name": "人物甲", "nrole": "男主", "nrole_manual": true, "n": 2},
                {"name": "人物乙", "n": 1}
            ],
            "edges": []
        });
        let extra = json!({
            "people": [
                {"name": "人物甲", "nrole": "女主", "n": 1},
                {"name": "人物乙", "nrole": "反派越界", "nrole_manual": "yes", "n": 1},
                {"name": "人物丙", "nrole": "重要配角", "n": 1}
            ],
            "edges": []
        });
        let out = union(&base, &extra);
        let ppl = arr(&out, "people");
        let jia = ppl.iter().find(|p| p["name"] == "人物甲").unwrap();
        assert_eq!(jia["nrole"], "男主", "先到先得，后到的女主不覆盖");
        assert_eq!(jia["nrole_manual"], true, "manual 旗一票置真");
        let yi = ppl.iter().find(|p| p["name"] == "人物乙").unwrap();
        assert!(
            yi.get("nrole").is_none() || yi["nrole"] == "",
            "越界词表值视为空：{yi}"
        );
        assert!(yi.get("nrole_manual").is_none(), "非 bool 的 manual 不认");
        let bing = ppl.iter().find(|p| p["name"] == "人物丙").unwrap();
        assert_eq!(bing["nrole"], "重要配角");
        // sanitize 全链口径（QCK-332）：trim 非空即保留、坏 manual 旗删除
        let dirty = json!({"people": [{"name": "人物甲", "nrole": "白月光", "nrole_manual": 1}], "edges": []});
        let (_, clean) = sanitize_relation_gender(&dirty);
        let q = &clean["people"][0];
        assert_eq!(q["nrole"], "白月光", "自定义词保留原值：{q}");
        assert!(q.get("nrole_manual").is_none(), "坏 manual 旗清洗掉：{q}");
        let good = json!({"people": [{"name": "人物甲", "nrole": " 男主 ", "nrole_manual": true}], "edges": []});
        let (_, clean2) = sanitize_relation_gender(&good);
        assert_eq!(clean2["people"][0]["nrole"], "男主");
        assert_eq!(clean2["people"][0]["nrole_manual"], true);
    }

    /// QCK-332：sanitize nrole 预清洗——trim 后非空即保留原值（含九词外自定义词），空/全空白删键。
    #[test]
    fn sanitize保留自定义角色词且空白值删键() {
        let d = json!({"people": [
            {"name": "甲", "nrole": " 白月光 "},
            {"name": "乙", "nrole": "   "},
            {"name": "丙", "nrole": ""},
            {"name": "丁", "nrole": "灰度"},
            {"name": "戊"}
        ], "edges": []});
        let (_, clean) = sanitize_relation_gender(&d);
        let ppl = arr(&clean, "people");
        assert_eq!(ppl[0]["nrole"], "白月光", "自定义词 trim 后保留");
        assert!(ppl[1].get("nrole").is_none(), "全空白删键：{}", ppl[1]);
        assert!(ppl[2].get("nrole").is_none(), "空串删键：{}", ppl[2]);
        assert_eq!(ppl[3]["nrole"], "灰度", "新九词照常保留");
        assert!(ppl[4].get("nrole").is_none(), "无键不造键");
    }

    /// QCK-278：并表机械保留关系层——同对不同 rel 的两条边（父女 layer1＋情人 layer2）都在，layer 不丢。
    #[test]
    fn 并表保留关系层layer() {
        let base = json!({
            "people": [person("人物甲", "男"), person("人物乙", "女")],
            "edges": [
                {"a": "人物甲", "ar": "父亲", "rel": "父女", "b": "人物乙", "br": "女儿", "n": 1, "layer": 1}
            ]
        });
        let extra = json!({
            "people": [],
            "edges": [
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "n": 1, "layer": 2}
            ]
        });
        let out = union(&base, &extra);
        let es = arr(&out, "edges");
        assert_eq!(es.len(), 2, "父女＋情人两条边都要并进来");
        let fu = es.iter().find(|e| s(e, "rel") == "父女").unwrap();
        let qr = es.iter().find(|e| s(e, "rel") == "情人").unwrap();
        assert_eq!(norm_layer(fu.get("layer")), 1);
        assert_eq!(norm_layer(qr.get("layer")), 2);
    }

    /// QCK-278：同 rel|pair 合并时取已存在的 layer，缺层的一边不会把已标的层覆盖掉；都缺时按 1。
    #[test]
    fn 并表合并同键边不覆盖已有层() {
        let base = json!({
            "people": [person("人物甲", "男"), person("人物乙", "女")],
            "edges": [
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "n": 1, "layer": 2}
            ]
        });
        let extra = json!({
            "people": [],
            "edges": [
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "n": 1}
            ]
        });
        let out = union(&base, &extra);
        let es = arr(&out, "edges");
        assert_eq!(es.len(), 1);
        assert_eq!(
            norm_layer(es[0].get("layer")),
            2,
            "空 layer 不得覆盖已存在的第二层"
        );
        assert_eq!(i64_of(&es[0], "n"), 2);
        // 两边都缺 layer → 读取按 1（不落字段也按缺省 1 处理）
        let out2 = union(&extra, &extra);
        assert_eq!(norm_layer(arr(&out2, "edges")[0].get("layer")), 1);
    }

    /// QCK-278：sanitize 的方向翻转与重建都保留 layer 字段不丢。
    #[test]
    fn sanitize与方向修正后层号仍在() {
        let cast = json!({
            "people": [person("人物甲", "男"), person("人物乙", "女")],
            "edges": [
                {"a": "人物乙", "ar": "女儿", "rel": "父女", "b": "人物甲", "br": "父亲", "layer": 2},
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "layer": 3}
            ]
        });
        let (_notes, clean) = sanitize_relation_gender(&cast);
        let es = arr(&clean, "edges");
        assert_eq!(es.len(), 2);
        let fu = es.iter().find(|e| s(e, "rel") == "父女").unwrap();
        assert_eq!(s(fu, "a"), "人物甲", "方向应被翻正");
        assert_eq!(norm_layer(fu.get("layer")), 2, "flip_edge 后 layer 不丢");
        let qr = es.iter().find(|e| s(e, "rel") == "情人").unwrap();
        assert_eq!(norm_layer(qr.get("layer")), 3);
    }

    /// QCK-278：关系图默认只画第一关系；全层版含第二关系、虚线、标签后缀，并报 has_secondary。
    #[test]
    fn 关系图默认只画第一关系全层版含虚线() {
        let cast = json!({
            "people": [person("人物甲", "男"), person("人物乙", "女"), person("人物丙", "女")],
            "edges": [
                {"a": "人物甲", "ar": "父亲", "rel": "父女", "b": "人物乙", "br": "女儿", "layer": 1},
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "layer": 2},
                {"a": "人物丙", "ar": "姐姐", "rel": "姐妹", "b": "人物乙", "br": "妹妹"}
            ]
        });
        let (mm, dot, _note) = graph_render(&cast);
        assert!(
            mm.contains("父女") && mm.contains("姐妹"),
            "第一关系与缺省层边都要画: {mm}"
        );
        assert!(
            !mm.contains("|\"情人\"|"),
            "默认图不得画第二关系边（节点身份词里出现不算）: {mm}"
        );
        assert!(!dot.contains("[label=\"情人"));
        assert!(!mm.contains("-.->"), "默认图无推导边不该有虚线: {mm}");
        let (mma, dta, _n2, has_secondary) = graph_render_all(&cast);
        assert!(
            mma.contains("情人（第二关系）"),
            "全层图缺第二关系标注: {mma}"
        );
        assert!(mma.contains("-.->|\"情人"), "第二关系边要虚线: {mma}");
        assert!(
            dta.contains("style=dashed"),
            "DOT 第二关系边要 dashed: {dta}"
        );
        assert!(has_secondary);
        // 全一层时 has_secondary=false
        let plain = json!({
            "people": [person("人物甲", "男"), person("人物乙", "女")],
            "edges": [
                {"a": "人物甲", "ar": "父亲", "rel": "父女", "b": "人物乙", "br": "女儿"}
            ]
        });
        let (_, _, _, hs2) = graph_render_all(&plain);
        assert!(!hs2);
    }

    /// QCK-279：无血亲/明面关系的对（只有 layer2 起步的边）默认图必须画出其第一关系（最小组内层），
    /// 不再整对消失；标注按相对层序（[2,3] 的第 3 层标「第二关系」而非「第三关系」）。
    #[test]
    fn 关系图无亲缘对正常建边且按相对层序标注() {
        let cast = json!({
            "people": [person("人物甲", "男"), person("人物乙", "女")],
            "edges": [
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "layer": 2},
                {"a": "人物甲", "ar": "恩人", "rel": "恩人", "b": "人物乙", "br": "恩人", "layer": 3}
            ]
        });
        let (mm, dot, _note) = graph_render(&cast);
        assert!(
            mm.contains("|\"情人\"|"),
            "无亲缘对的第一关系（最小层边）必须在默认图画出: {mm}"
        );
        assert!(
            !mm.contains("第二关系"),
            "默认图主边不得有第二关系后缀: {mm}"
        );
        assert!(!mm.contains("-.->"), "默认图主边应实线: {mm}");
        assert!(!dot.contains("style=dashed"), "DOT 默认图主边应实线: {dot}");
        assert!(
            !mm.contains("|\"恩人"),
            "默认图不画高于最小层的边（节点身份词里出现不算）: {mm}"
        );
        let (mma, dta, _, has_secondary) = graph_render_all(&cast);
        assert!(
            mma.contains("恩人（第二关系）"),
            "全层图按相对层序标注（[2,3] 的第3层是第2关系）: {mma}"
        );
        assert!(
            !mma.contains("（第三关系）"),
            "不得按绝对 layer 数字误标第三关系: {mma}"
        );
        assert!(mma.contains("-.->|\"恩人"), "高于最小层的边要虚线: {mma}");
        assert!(
            dta.contains("style=dashed"),
            "DOT 高于最小层的边要 dashed: {dta}"
        );
        assert!(has_secondary, "该对确有第二关系层");
        // 只有一条 layer2 边的对：默认图照画，且不算有第二关系
        let single = json!({
            "people": [person("人物甲", "男"), person("人物乙", "女")],
            "edges": [
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "layer": 2}
            ]
        });
        let (mms, _, _, hs3) = graph_render_all(&single);
        assert!(
            mms.contains("|\"情人\"|"),
            "独条 layer2 边也必须画出: {mms}"
        );
        assert!(!hs3, "单边对不构成第二关系");
    }

    /// QCK-278：写章人物块里同一对多层关系合并成一行，第一关系为主句、第二层行内标注，不再两条矛盾行。
    #[test]
    fn 写章人物块同对多层合并成一行() {
        let cast = json!({
            "people": [
                {"name": "人物甲", "sex": "男", "aliases": [], "kinds": [], "age": "40"},
                {"name": "人物乙", "sex": "女", "aliases": [], "kinds": [], "age": "18"}
            ],
            "edges": [
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "layer": 2, "aa": [], "ba": []},
                {"a": "人物甲", "ar": "父亲", "rel": "父女", "b": "人物乙", "br": "女儿", "layer": 1, "aa": ["闺女"], "ba": ["爸"]}
            ]
        });
        let (blk, info) = cast_prompt_block(
            &cast,
            "人物甲和人物乙见面",
            "",
            "人物甲 人物乙",
            "",
            "",
            10,
            14,
        );
        let lines: Vec<&str> = blk
            .lines()
            .filter(|l| l.starts_with("- ") && l.contains("人物甲") && l.contains("人物乙"))
            .collect();
        assert_eq!(lines.len(), 1, "同一对多层必须合并成一行:\n{blk}");
        assert!(
            lines[0].contains(" 是 人物乙 的父亲") && lines[0].contains(" 是 人物甲 的女儿"),
            "第一关系必须是主句: {}",
            lines[0]
        );
        assert!(
            lines[0].contains("第二关系：情人（原文明写并存）"),
            "缺第二层行内标注: {}",
            lines[0]
        );
        assert!(
            lines[0].contains("人物甲 称 人物乙「闺女」"),
            "称呼渲染要保持: {}",
            lines[0]
        );
        assert_eq!(info["edges"], 1);
    }

    /// QCK-279：写章人物块里无血亲/明面关系的对不消失——最小层边就是主句；[2,3] 对按组内
    /// 相对层序标注（第 3 层标「第二关系」），与关系图口径一致。
    #[test]
    fn 写章人物块无亲缘对主句照常显示按相对层序标注() {
        let cast = json!({
            "people": [
                {"name": "人物甲", "sex": "男", "aliases": [], "kinds": [], "age": "40"},
                {"name": "人物乙", "sex": "女", "aliases": [], "kinds": [], "age": "18"}
            ],
            "edges": [
                {"a": "人物甲", "ar": "恩人", "rel": "恩人", "b": "人物乙", "br": "恩人", "layer": 3, "aa": [], "ba": []},
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "layer": 2, "aa": [], "ba": []}
            ]
        });
        let (blk, _info) = cast_prompt_block(
            &cast,
            "人物甲和人物乙见面",
            "",
            "人物甲 人物乙",
            "",
            "",
            10,
            14,
        );
        let lines: Vec<&str> = blk
            .lines()
            .filter(|l| l.starts_with("- ") && l.contains("人物甲") && l.contains("人物乙"))
            .collect();
        assert_eq!(lines.len(), 1, "同一对必须合并成一行:\n{blk}");
        assert!(
            lines[0].contains(" 是 人物乙 的情人"),
            "无亲缘对的最小层边必须作主句显示: {}",
            lines[0]
        );
        assert!(
            lines[0].contains("第二关系：恩人（原文明写并存）"),
            "[2,3] 对的第 3 层按相对序标第二关系: {}",
            lines[0]
        );
        assert!(
            !lines[0].contains("第三关系"),
            "不得按绝对 layer 数字误标: {}",
            lines[0]
        );
        // 只有一条 layer2 边的对：主句照常显示，不因没有亲缘第一层而消失
        let single = json!({
            "people": [
                {"name": "人物甲", "sex": "男", "aliases": [], "kinds": [], "age": "40"},
                {"name": "人物乙", "sex": "女", "aliases": [], "kinds": [], "age": "18"}
            ],
            "edges": [
                {"a": "人物甲", "ar": "情人", "rel": "情人", "b": "人物乙", "br": "情人", "layer": 2, "aa": [], "ba": []}
            ]
        });
        let (blk2, _) = cast_prompt_block(
            &single,
            "人物甲和人物乙见面",
            "",
            "人物甲 人物乙",
            "",
            "",
            10,
            14,
        );
        assert!(
            blk2.lines()
                .any(|l| l.starts_with("- ") && l.contains(" 是 人物乙 的情人")),
            "单边 layer2 对不得从写章块消失:\n{blk2}"
        );
    }
}
