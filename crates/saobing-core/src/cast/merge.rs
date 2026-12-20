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
                let mut nv = json!({"a": a, "b": b, "rel": rel, "n": 0, "cues": [], "ar": ar, "br": br, "aa": carry_aa, "ba": carry_ba});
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
    sanitize_relation_gender(&Value::Object(out)).1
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
    // 同一对人物之间的多个关系层必须彼此相容：按关系类别（配偶/父母子女/兄弟姐妹/祖孙/其他亲属）
    // 统一判断排斥关系，不针对单个关系词写特判。
    let layer_of = |e: &Value| -> &'static str {
        let rel = s(e, "rel");
        let ar = s(e, "ar");
        let br = s(e, "br");
        let any = |ks: &[&str]| {
            let r = rel.trim();
            ks.iter().any(|k| *k == r)
                || ks.iter().any(|k| ar.trim() == *k)
                || ks.iter().any(|k| br.trim() == *k)
        };
        if any(&["夫妻", "夫妇", "丈夫", "妻子", "老公", "老婆"]) {
            "spouse"
        } else if any(&[
            "父子", "父女", "母子", "母女", "父亲", "母亲", "爸爸", "妈妈", "儿子", "女儿",
        ]) {
            "parent_child"
        } else if any(&[
            "兄弟",
            "姐妹",
            "兄妹",
            "姐弟",
            "兄弟姐妹",
            "哥哥",
            "姐姐",
            "弟弟",
            "妹妹",
        ]) {
            "sibling"
        } else if any(&[
            "祖孙",
            "爷爷",
            "奶奶",
            "外公",
            "外婆",
            "祖父",
            "祖母",
            "外祖父",
            "外祖母",
            "孙子",
            "孙女",
            "外孙",
            "外孙女",
        ]) {
            "grand"
        } else if any(&[
            "伯侄",
            "叔侄",
            "姑侄",
            "舅甥",
            "堂兄弟",
            "表兄弟",
            "堂姐妹",
            "表姐妹",
            "岳婿",
            "婆媳",
            "公媳",
            "翁婿",
            "其他亲属",
            "伯父",
            "叔父",
            "姑姑",
            "舅舅",
            "姨妈",
            "侄子",
            "侄女",
            "外甥",
            "儿媳",
            "女婿",
            "岳父",
            "岳母",
            "公公",
            "婆婆",
        ]) {
            "kin"
        } else {
            "other"
        }
    };
    let layers_conflict = |a: &str, b: &str| -> bool {
        let pair = if a <= b { (a, b) } else { (b, a) };
        matches!(
            pair,
            ("parent_child", "spouse")
                | ("sibling", "spouse")
                | ("grand", "spouse")
                | ("kin", "spouse")
                | ("parent_child", "sibling")
                | ("grand", "sibling")
        )
    };
    let mut pairs: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, e) in out.iter().enumerate() {
        let a = s(e, "a");
        let b = s(e, "b");
        let pair = if a <= b {
            format!("{a}|{b}")
        } else {
            format!("{b}|{a}")
        };
        pairs.entry(pair).or_default().push(i);
    }
    let mut drop_conflict: HashSet<usize> = HashSet::new();
    for idxs in pairs.values() {
        if idxs.len() < 2 {
            continue;
        }
        let mut ordered = idxs.clone();
        ordered.sort_by_key(|&i| {
            (
                str_arr(&out[i], "cues").len(),
                i64_of(&out[i], "n"),
                std::cmp::Reverse(i),
            )
        });
        ordered.reverse();
        let mut kept_by_layer: HashMap<&'static str, usize> = HashMap::new();
        for i in &ordered {
            let ly = layer_of(&out[*i]);
            let mut conflict_with: Option<(usize, &'static str)> = None;
            for (other_ly, oi) in &kept_by_layer {
                if layers_conflict(ly, other_ly) {
                    conflict_with = Some((*oi, *other_ly));
                    break;
                }
            }
            if let Some((keep_i, _)) = conflict_with {
                if drop_conflict.insert(*i) {
                    let e = &out[*i];
                    let k = &out[keep_i];
                    notes.push(format!(
                        "摘掉与 {}-{}-{} 关系层互相排斥的 {}-{}-{}",
                        s(k, "a"),
                        s(k, "rel"),
                        s(k, "b"),
                        s(e, "a"),
                        s(e, "rel"),
                        s(e, "b")
                    ));
                }
            } else {
                kept_by_layer.entry(ly).or_insert(*i);
            }
        }
    }
    if !drop_conflict.is_empty() {
        out = out
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !drop_conflict.contains(i))
            .map(|(_, e)| e)
            .collect();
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

    #[test]
    fn sanitizer_drops_mutually_exclusive_relation_layers() {
        let cast = json!({
            "people": [person("甲", "男"), person("乙", "女")],
            "edges": [
                {"a": "甲", "ar": "丈夫", "rel": "夫妻", "b": "乙", "br": "妻子", "n": 2, "cues": ["甲娶了乙", "二人成婚"]},
                {"a": "甲", "ar": "父亲", "rel": "父女", "b": "乙", "br": "女儿", "n": 1, "cues": ["甲看向乙"]}
            ]
        });
        let (notes, clean) = sanitize_relation_gender(&cast);
        let es = arr(&clean, "edges");
        assert_eq!(es.len(), 1);
        assert_eq!(s(&es[0], "rel"), "夫妻");
        assert!(notes.iter().any(|x| x.contains("关系层互相排斥")));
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
}
