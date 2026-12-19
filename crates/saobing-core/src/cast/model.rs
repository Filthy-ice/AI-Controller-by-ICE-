//! cast::model
use super::*;

// ---------------------------------------------------------------- 人、别称、身份、关系

/// 旧版 `style_cast_people`
pub fn people(cast: &Value) -> Vec<&Value> {
    arr(cast, "people").iter().collect()
}

/// 旧版 `style_cast_aliases`：名字本身＋书里别的叫法（去空白、≥2 字、去重）。
/// 没标 `generic: true` 的默认滤掉通用称呼。
pub fn aliases(p: &Value) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut raw: Vec<String> = vec![s(p, "name")];
    raw.extend(str_arr(p, "aliases"));
    for a in raw {
        let a: String = a.chars().filter(|c| !c.is_whitespace()).collect();
        if a.chars().count() >= 2 && !out.contains(&a) {
            out.push(a);
        }
    }
    if p.get("generic").and_then(Value::as_bool).unwrap_or(false) {
        return out;
    }
    out.into_iter()
        .filter(|a| !generic().contains(a.as_str()))
        .collect()
}

/// 旧版 `style_cast_generic_skipped`
pub fn generic_skipped(cast: &Value) -> Vec<String> {
    let mut back: Vec<String> = Vec::new();
    for p in people(cast) {
        let mut raw: Vec<String> = vec![s(p, "name")];
        raw.extend(str_arr(p, "aliases"));
        for a in raw {
            let a: String = a.chars().filter(|c| !c.is_whitespace()).collect();
            if a.chars().count() >= 2 && generic().contains(a.as_str()) {
                let nm = s(p, "name");
                back.push(format!(
                    "{a}（属于 {}）",
                    if nm.is_empty() { "?" } else { &nm }
                ));
            }
        }
    }
    back.sort();
    back.dedup();
    back
}

/// 旧版 `style_cast_who`：这一段里出现了谁的称呼（纯字面匹配）。→ (人名, 匹配到的称呼)
pub fn who(text: &str, cast: &Value) -> (Vec<String>, Vec<String>) {
    let t = style::norm(text);
    let mut who_names: Vec<String> = Vec::new();
    let mut hit: Vec<String> = Vec::new();
    for p in people(cast) {
        for a in aliases(p) {
            if !a.is_empty() && t.contains(a.as_str()) {
                let nm = {
                    let n = s(p, "name");
                    if n.is_empty() { a.clone() } else { n }
                };
                if !who_names.contains(&nm) {
                    who_names.push(nm);
                }
                if !hit.contains(&a) {
                    hit.push(a.clone());
                }
                break;
            }
        }
    }
    (who_names, hit)
}

/// 旧版 `_cast_klist`：身份可以写好几个（按 、，,；;｜/／\n 拆，不含空白）。
pub fn klist(raw: &str) -> Vec<String> {
    let sep = Regex::new(r"[、，,；;｜/／\n]+").unwrap();
    let han = Regex::new(r"[\u{4e00}-\u{9fff}]").unwrap();
    let mut out: Vec<String> = Vec::new();
    for x in sep.split(raw) {
        let p: String = x
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
            .chars()
            .take(8)
            .collect();
        if !p.is_empty() && p != "不明" && han.is_match(&p) && !out.contains(&p) {
            out.push(p);
        }
    }
    out.truncate(5);
    out
}

/// 旧版 `_cast_groups`：并组那一步交回的是 [[标准名, [写法…]], …]。
pub fn groups(text: &str) -> Vec<Value> {
    let t = Regex::new(r"(?s)```(?:json)?|```")
        .unwrap()
        .replace_all(text, "")
        .trim()
        .to_string();
    let Some(i) = t.find('[') else {
        return Vec::new();
    };
    let Some(j) = t.rfind(']') else {
        return Vec::new();
    };
    if j <= i {
        return Vec::new();
    }
    match serde_json::from_str::<Value>(&t[i..=j]) {
        Ok(Value::Array(a)) => a,
        _ => Vec::new(),
    }
}

/// 旧版 `style_person_kinds`：表里 kinds ＋ 他在各条关系里充当的角色。
pub fn person_kinds(cast: &Value, name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for p in people(cast) {
        if s(p, "name") != name {
            continue;
        }
        let mut ks: Vec<String> = str_arr(p, "kinds");
        if ks.is_empty() {
            let k = s(p, "kind");
            if !k.is_empty() {
                ks.push(k);
            }
        }
        for k in ks {
            let k: String = k.chars().filter(|c| !c.is_whitespace()).collect();
            if !k.is_empty() && k != "不明" && !out.contains(&k) {
                out.push(k);
            }
        }
    }
    for e in all_edges(cast) {
        if s(&e, "a") == name {
            let ar = cast_short(&s(&e, "ar"), 8);
            if !out.contains(&ar) {
                out.push(ar);
            }
        }
        if s(&e, "b") == name {
            let br = cast_short(&s(&e, "br"), 8);
            if !out.contains(&br) {
                out.push(br);
            }
        }
    }
    out.into_iter().filter(|x| !x.is_empty()).collect()
}

/// 旧版 `_cast_derive_roles`：中间人—两头两条边能不能推出一头关系。
pub fn derive_roles(mrx: &str, rx: &str, mry: &str, ry: &str) -> Option<(String, String, String)> {
    let is_child = |x: &str| x == "儿子" || x == "女儿";
    let is_parent = |x: &str| x == "父亲" || x == "母亲";
    if is_child(rx) && is_child(ry) && is_parent(mrx) && is_parent(mry) {
        if rx == "女儿" && ry == "女儿" {
            return Some(("姐妹".into(), "姐妹".into(), "姐妹".into()));
        }
        if rx == "儿子" && ry == "儿子" {
            return Some(("兄弟".into(), "兄弟".into(), "兄弟".into()));
        }
        return Some(("兄弟姐妹".into(), "兄弟姐妹".into(), "兄弟姐妹".into()));
    }
    if is_parent(rx) && is_child(mrx) && is_parent(mry) && is_child(ry) {
        let mat = mrx == "女儿";
        let x2 = match (rx, mat) {
            ("父亲", false) => "爷爷",
            ("母亲", false) => "奶奶",
            ("父亲", true) => "外公",
            ("母亲", true) => "外婆",
            _ => unreachable!(),
        };
        let y2 = match (ry, mat) {
            ("儿子", false) => "孙子",
            ("女儿", false) => "孙女",
            ("儿子", true) => "外孙",
            ("女儿", true) => "外孙女",
            _ => unreachable!(),
        };
        return Some(("祖孙".into(), x2.into(), y2.into()));
    }
    if is_parent(rx)
        && is_child(mrx)
        && (mry == "丈夫" || mry == "妻子")
        && (ry == "丈夫" || ry == "妻子")
    {
        if mry == "妻子" {
            return Some((
                "岳婿".into(),
                if rx == "父亲" {
                    "岳父".into()
                } else {
                    "岳母".into()
                },
                "女婿".into(),
            ));
        }
        return Some((
            "婆媳".into(),
            if rx == "父亲" {
                "公公".into()
            } else {
                "婆婆".into()
            },
            "儿媳".into(),
        ));
    }
    None
}

/// 旧版 `style_cast_derive`：两跳关系（A—M—B），只推角色组合说得死的那几类。
pub fn derive(cast: &Value) -> Vec<Value> {
    let people_names: Vec<String> = people(cast)
        .into_iter()
        .map(|p| s(p, "name"))
        .filter(|n| !n.is_empty())
        .collect();
    let names: HashSet<String> = people_names.iter().cloned().collect();
    let mut order: Vec<String> = Vec::new();
    let mut links: HashMap<String, Vec<(String, String, String)>> = HashMap::new();
    let push_link =
        |m: &str,
         t: (String, String, String),
         order: &mut Vec<String>,
         links: &mut HashMap<String, Vec<(String, String, String)>>| {
            if !links.contains_key(m) {
                order.push(m.to_string());
            }
            links.entry(m.to_string()).or_default().push(t);
        };
    for e in arr(cast, "edges") {
        let a = s(e, "a");
        let b = s(e, "b");
        if !names.contains(&a) || !names.contains(&b) || a == b {
            continue;
        }
        let ar = cast_short(&s(e, "ar"), 8);
        let br = cast_short(&s(e, "br"), 8);
        push_link(
            &b,
            (a.clone(), ar.clone(), br.clone()),
            &mut order,
            &mut links,
        );
        push_link(&a, (b.clone(), br, ar), &mut order, &mut links);
    }
    let mut out: Vec<Value> = Vec::new();
    let mut seen: HashSet<(String, String)> = HashSet::new();
    for m in &order {
        let Some(ls) = links.get(m) else { continue };
        for i in 0..ls.len() {
            let (a, ra, rm1) = (&ls[i].0, &ls[i].1, &ls[i].2);
            for j in i + 1..ls.len() {
                let (b, rb, rm2) = (&ls[j].0, &ls[j].1, &ls[j].2);
                if a == b {
                    continue;
                }
                let pair = if a <= b {
                    format!("{a}|{b}")
                } else {
                    format!("{b}|{a}")
                };
                let key = (m.clone(), pair);
                if seen.contains(&key) {
                    continue;
                }
                let got = derive_roles(rm1, ra, rm2, rb)
                    .map(|(r, x, y)| (r, x, y))
                    .or_else(|| derive_roles(rm2, rb, rm1, ra).map(|(r, x, y)| (r, y, x)));
                let Some((rel, ar2, br2)) = got else { continue };
                seen.insert(key);
                out.push(json!({"a": a, "ar": ar2, "b": b, "br": br2, "rel": rel, "via": m, "derived": 2}));
            }
        }
    }
    out
}

/// 旧版 `style_cast_all_edges`：直接边在前，推出来的在后。
pub fn all_edges(cast: &Value) -> Vec<Value> {
    let mut out: Vec<Value> = arr(cast, "edges").to_vec();
    out.extend(derive(cast));
    out
}

/// 旧版 `style_cast_rel_rows`：关系表里跟这个词有关的边 → [(A 的称呼组, B 的称呼组)]。
pub fn rel_rows(cast: &Value, rel: &str) -> Vec<(Vec<String>, Vec<String>)> {
    let w = style::norm(rel);
    let mut idx: HashMap<String, Vec<String>> = HashMap::new();
    for p in people(cast) {
        let nm = s(p, "name");
        if nm.is_empty() {
            continue;
        }
        let mut al = aliases(p);
        if al.is_empty() {
            al.push(nm.clone());
        }
        idx.insert(nm, al);
    }
    let mut rows = Vec::new();
    for e in all_edges(cast) {
        let r = style::norm(&s(&e, "rel"));
        if w.is_empty() || r.is_empty() || (!r.contains(w.as_str()) && !w.contains(r.as_str())) {
            continue;
        }
        let a = s(&e, "a");
        let b = s(&e, "b");
        if let (Some(x), Some(y)) = (idx.get(&a), idx.get(&b)) {
            rows.push((x.clone(), y.clone()));
        }
    }
    rows
}

/// 旧版 `style_cast_kinds`：身份（人妻／少女／母亲…）落到人名。
pub fn kinds(cast: &Value, kinds_want: &[String]) -> Vec<String> {
    let want: Vec<String> = kinds_want
        .iter()
        .map(|k| k.chars().filter(|c| !c.is_whitespace()).collect::<String>())
        .filter(|k| !k.is_empty())
        .collect();
    let mut out: Vec<String> = Vec::new();
    for p in people(cast) {
        let raw_name = s(p, "name");
        let nm = if !raw_name.is_empty() {
            raw_name.clone()
        } else {
            aliases(p).into_iter().next().unwrap_or_default()
        };
        if nm.is_empty() {
            continue;
        }
        let ks: Vec<String> = person_kinds(cast, &raw_name)
            .into_iter()
            .map(|x| style::norm(&x))
            .collect();
        let hit = want.iter().any(|w| {
            !w.is_empty()
                && ks
                    .iter()
                    .any(|k| !k.is_empty() && (k.contains(w.as_str()) || w.contains(k.as_str())))
        });
        if hit && !out.contains(&nm) {
            out.push(nm);
        }
    }
    out
}

/// 旧版 `_cast_roster_line`：把册子里已有的人名和别称拼成一句，喂给认人的模型。
pub fn roster_line(cast: &Value, limit: usize) -> String {
    let mut items: Vec<String> = Vec::new();
    for p in people(cast) {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        let mut als: Vec<String> = Vec::new();
        for a in str_arr(p, "aliases") {
            let a = cast_short(&a, 12);
            if !a.is_empty() && a != nm && !als.contains(&a) {
                als.push(a);
            }
        }
        if als.is_empty() {
            items.push(nm);
        } else {
            items.push(format!(
                "{nm}（{}）",
                als.into_iter().take(8).collect::<Vec<_>>().join("、")
            ));
        }
        if items.len() >= limit {
            break;
        }
    }
    if items.is_empty() {
        return String::new();
    }
    format!(
        "这本书的人物表里已经有这些人：{}。同一个人就算这一段里写法不一样，也照册子里的写法报，别当新的人再报一遍。",
        items.join("；")
    )
}
