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

// ---------------------------------------------------------------- 边端点机械归一兜底（QCK-282）

/// QCK-282 兜底合并：两条同 rel 同无序对的边并成一条——n 相加、cues 去重≤3、aa 去重≤4、
/// ar/br 取先非空、at 取先非空、layer 取 norm_layer 后最小。纯机械，不判任何语义。
fn merge_edge_pair(dst: &mut Value, src: &Value) {
    let n_sum = i64_of(dst, "n") + i64_of(src, "n");
    dst["n"] = json!(n_sum);
    for k in ["ar", "br"] {
        if s(dst, k).is_empty() && !s(src, k).is_empty() {
            dst[k] = json!(s(src, k));
        }
    }
    let dst_at_null = dst.get("at").map(|v| v.is_null()).unwrap_or(true);
    let src_at = src.get("at").cloned().unwrap_or(Value::Null);
    if dst_at_null && !src_at.is_null() {
        dst["at"] = src_at;
    }
    for (k, cap) in [("cues", 3usize), ("aa", 4usize)] {
        let mut cur: Vec<String> = str_arr(dst, k);
        for x in str_arr(src, k) {
            if !x.is_empty() && !cur.iter().any(|c| *c == x) && cur.len() < cap {
                cur.push(x);
            }
        }
        if !cur.is_empty() {
            dst[k] = json!(cur);
        }
    }
    let dl = norm_layer(dst.get("layer"));
    let sl = norm_layer(src.get("layer"));
    dst["layer"] = json!(dl.min(sl));
}

/// QCK-282 机械兜底：把关系边端点按人物册 name+aliases→标准名映射归一（口径与 `_cast_canon` 一致，
/// 首行优先），命中才改写；未命中（含空端点、归一后的自环）**一条不删**原样保留；
/// 改写后按 rel|无序对去重合并。语义（这个字面是不是同一个人）只在册子里已有映射时才算数。
/// 返回（改写端点数, 合并掉的重复边数）。
pub fn canon_edge_endpoints(cast: &mut Value) -> (usize, usize) {
    let mut map: HashMap<String, String> = HashMap::new();
    for p in people(cast) {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        map.entry(nm.clone()).or_insert_with(|| nm.clone());
        for al in str_arr(p, "aliases") {
            let a = cast_short(&al, 12);
            if !a.is_empty() {
                map.entry(a).or_insert_with(|| nm.clone());
            }
        }
    }
    let mut rewritten = 0usize;
    let mut merged = 0usize;
    let Some(es) = cast.get_mut("edges").and_then(Value::as_array_mut) else {
        return (0, 0);
    };
    for e in es.iter_mut() {
        for k in ["a", "b"] {
            let raw = s(e, k);
            let key = cast_short(&raw, 12);
            if let Some(std) = map.get(&key) {
                if *std != raw {
                    e[k] = json!(std);
                    rewritten += 1;
                }
            }
        }
    }
    let mut kept: Vec<Value> = Vec::with_capacity(es.len());
    let mut idx: HashMap<String, usize> = HashMap::new();
    for e in es.drain(..) {
        let a = cast_short(&s(&e, "a"), 12);
        let b = cast_short(&s(&e, "b"), 12);
        let rel = cast_short(&s(&e, "rel"), 8);
        if a.is_empty() || b.is_empty() || rel.is_empty() {
            kept.push(e);
            continue;
        }
        let pair = if a <= b {
            format!("{a}|{b}")
        } else {
            format!("{b}|{a}")
        };
        let key = format!("{rel}|{pair}");
        if let Some(&i) = idx.get(&key) {
            merged += 1;
            merge_edge_pair(&mut kept[i], &e);
        } else {
            idx.insert(key, kept.len());
            kept.push(e);
        }
    }
    *es = kept;
    (rewritten, merged)
}

/// QCK-282 悬空端点清单：边端点不在任何人 name/aliases 里（cast_short 12 口径）。
/// 返回（给模型看的行，字面集合）；行只含 rel＋两端字面＋cues 首条截断，不含任何硬编码语义判断。
pub fn dangling_endpoint_lines(cast: &Value, cap: usize) -> (Vec<String>, HashSet<String>) {
    let mut known: HashSet<String> = HashSet::new();
    for p in people(cast) {
        let nm = cast_short(&s(p, "name"), 12);
        if !nm.is_empty() {
            known.insert(nm);
        }
        for al in str_arr(p, "aliases") {
            let a = cast_short(&al, 12);
            if !a.is_empty() {
                known.insert(a);
            }
        }
    }
    let mut lines: Vec<String> = Vec::new();
    let mut lits: HashSet<String> = HashSet::new();
    for e in arr(cast, "edges") {
        let a = cast_short(&s(e, "a"), 12);
        let b = cast_short(&s(e, "b"), 12);
        let dang: Vec<&String> = [&a, &b]
            .into_iter()
            .filter(|x| !x.is_empty() && !known.contains(*x))
            .collect();
        if dang.is_empty() {
            continue;
        }
        for d in dang {
            lits.insert(d.clone());
        }
        if lines.len() >= cap {
            continue;
        }
        let rel = cast_short(&s(e, "rel"), 8);
        let cue: String = arr(e, "cues")
            .first()
            .and_then(Value::as_str)
            .unwrap_or("")
            .chars()
            .take(30)
            .collect();
        lines.push(format!(
            "- 关系「{rel}」：「{a}」—「{b}」，依据：{}",
            if cue.is_empty() {
                "（无）".to_string()
            } else {
                cue
            }
        ));
    }
    (lines, lits)
}

#[cfg(test)]
mod tests {
    use super::*;

    // QCK-282 T2：未知端点一条不删。
    #[test]
    fn 边端点归一未知端点一条不删() {
        let mut cast = json!({
            "people": [{"name": "人物甲", "aliases": ["昵称甲"], "n": 3},
                       {"name": "人物乙", "aliases": [], "n": 2}],
            "edges": [{"a": "人物甲", "b": "未知丙", "rel": "关系A", "n": 1, "cues": ["依据句一"], "layer": 1},
                      {"a": "未知丁", "b": "未知戊", "rel": "关系B", "n": 2, "cues": [], "layer": 1}]
        });
        let (rw, mg) = canon_edge_endpoints(&mut cast);
        assert_eq!((rw, mg), (0, 0));
        let es = arr(&cast, "edges");
        assert_eq!(es.len(), 2);
        assert_eq!(s(&es[0], "b"), "未知丙");
        assert_eq!(s(&es[1], "a"), "未知丁");
    }

    // QCK-282 T4：同 rel＋无序对合并——n 相加、cues/aa 去重封顶、layer 取最小、ar/br/at 先非空。
    #[test]
    fn 同关系同端点对去重合并() {
        let mut cast = json!({
            "people": [{"name": "人物甲", "aliases": []}],
            "edges": [
                {"a": "人物甲", "b": "人物乙", "rel": "关系A", "n": 2,
                 "cues": ["句一", "句二"], "ar": "", "br": "角色乙", "aa": ["称呼一"], "layer": 2, "at": 10},
                {"a": "人物甲", "b": "人物乙", "rel": "关系A", "n": 3,
                 "cues": ["句二", "句三", "句四", "句五"], "ar": "角色甲", "br": "",
                 "aa": ["称呼一", "称呼二", "称呼三", "称呼四", "称呼五"], "layer": 1, "at": 20}
            ]
        });
        let (rw, mg) = canon_edge_endpoints(&mut cast);
        assert_eq!((rw, mg), (0, 1));
        let es = arr(&cast, "edges");
        assert_eq!(es.len(), 1);
        assert_eq!(i64_of(&es[0], "n"), 5);
        assert_eq!(str_arr(&es[0], "cues").len(), 3);
        assert_eq!(str_arr(&es[0], "aa").len(), 4);
        assert_eq!(es[0]["layer"], json!(1));
        assert_eq!(s(&es[0], "ar"), "角色甲");
        assert_eq!(s(&es[0], "br"), "角色乙");
        assert_eq!(es[0]["at"], json!(10));
    }

    // QCK-282 T6：别称端点经映射后与标准名边并为一条（人物表一行、关系一条）。
    #[test]
    fn 别称端点归一后与标准名边并为一条() {
        let mut cast = json!({
            "people": [{"name": "人物甲", "aliases": ["昵称甲"], "n": 5},
                       {"name": "人物乙", "aliases": [], "n": 2}],
            "edges": [
                {"a": "人物甲", "b": "人物乙", "rel": "关系A", "n": 3, "cues": ["句一"], "layer": 1},
                {"a": "昵称甲", "b": "人物乙", "rel": "关系A", "n": 2, "cues": ["句二"], "layer": 2}
            ]
        });
        let (rw, mg) = canon_edge_endpoints(&mut cast);
        assert_eq!(rw, 1);
        assert_eq!(mg, 1);
        let es = arr(&cast, "edges");
        assert_eq!(es.len(), 1);
        assert_eq!(s(&es[0], "a"), "人物甲");
        assert_eq!(i64_of(&es[0], "n"), 5);
    }

    // QCK-282：归一成自环（同一个人的两个写法互为端点）也保留不删。
    #[test]
    fn 归一后自环边保留不删() {
        let mut cast = json!({
            "people": [{"name": "人物甲", "aliases": ["昵称甲"]}, {"name": "人物乙", "aliases": []}],
            "edges": [{"a": "人物甲", "b": "昵称甲", "rel": "关系A", "n": 1, "cues": [], "layer": 1}]
        });
        let (_rw, mg) = canon_edge_endpoints(&mut cast);
        let es = arr(&cast, "edges");
        assert_eq!(mg, 0);
        assert_eq!(es.len(), 1);
        assert_eq!(s(&es[0], "b"), "人物甲");
    }

    // QCK-282：悬空端点清单只列不在册的写法（供并组模型补判）。
    #[test]
    fn 悬空端点清单只列不在人物册的写法() {
        let cast = json!({
            "people": [{"name": "人物甲", "aliases": ["昵称甲"]}],
            "edges": [
                {"a": "人物甲", "b": "悬空乙", "rel": "关系A", "n": 1, "cues": ["能看出关系的依据句一二三四五六七八九十个字还继续长"]},
                {"a": "昵称甲", "b": "人物甲", "rel": "关系B", "n": 1, "cues": []}
            ]
        });
        let (lines, lits) = dangling_endpoint_lines(&cast, 20);
        assert_eq!(lits.len(), 1);
        assert!(lits.contains("悬空乙"));
        assert_eq!(lines.len(), 1);
        assert!(lines[0].contains("悬空乙") && lines[0].contains("关系A"));
        assert!(lines[0].chars().count() < 80, "依据截断≤30字");
    }
}
