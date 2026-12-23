//! cast::calls
use super::*;

/// 从整本原文提取「甲怎么称呼乙」，并按关系表方向写进 aa；同时把人物别称里的纯亲属称呼摘掉。
/// 从整本原文提取「甲怎么称呼乙」，并按关系表方向写进 aa；同时把人物别称里的纯亲属称呼摘掉。
/// 根据已有关系链让模型判「还缺哪些直接关系」：程序只生成 2~3 跳的候选对，判不判、是什么关系全归模型；
/// 严格校验：两人都在表里、这对还没有边、角色性别对得上。
pub fn novel_cast_fill_calls(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (true, String::new());
    };
    let book_text = novel_body_text(novel_root, name);
    if book_text.trim().is_empty() {
        return (true, String::new());
    }
    let mut ppl = arr(&cast, "people").to_vec();
    if ppl.is_empty() {
        return (true, String::new());
    }
    let mut canon: HashMap<String, String> = HashMap::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut people_desc: Vec<String> = Vec::new();
    for p in &ppl {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        let als = str_arr(p, "aliases");
        let sx = s(p, "sex").trim().to_string();
        canon.entry(nm.clone()).or_insert_with(|| nm.clone());
        if sx == "男" || sx == "女" {
            sex_of.entry(nm.clone()).or_insert_with(|| sx.clone());
        }
        let mut all = vec![nm.clone()];
        for al in &als {
            let al = al.trim().to_string();
            if !al.is_empty() {
                canon.entry(al.clone()).or_insert_with(|| nm.clone());
                if sx == "男" || sx == "女" {
                    sex_of.entry(al.clone()).or_insert_with(|| sx.clone());
                }
                all.push(al);
            }
        }
        names_of.entry(nm.clone()).or_insert(all);
        let kinds = str_arr(p, "kinds").join("、");
        people_desc.push(format!(
            "{}（性别：{}；身份：{}；别称：{}）",
            nm,
            if sx.is_empty() { "？" } else { &sx },
            if kinds.is_empty() { "？" } else { &kinds },
            if als.is_empty() {
                "无".to_string()
            } else {
                als.join("、")
            }
        ));
    }
    let mut edges_v = arr(&cast, "edges").to_vec();
    let edge_desc: Vec<String> = edges_v
        .iter()
        .map(|e| {
            format!(
                "{}-{}-{}（aa={}）",
                s(e, "a"),
                s(e, "rel"),
                s(e, "b"),
                str_arr(e, "aa").join("、")
            )
        })
        .collect();
    let text = if book_text.chars().count() > 12000 {
        book_text.chars().take(12000).collect::<String>()
    } else {
        book_text.clone()
    };
    let q = CALL_FILL_Q
        .replace("__FNAME__", name)
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace(
            "__EDGES__",
            &if edge_desc.is_empty() {
                "（无）".to_string()
            } else {
                edge_desc.join("\n")
            },
        )
        .replace("__TEXT__", &text);
    let opts = novel::ChatOpts {
        think: Some(false),
        remote_think: Some(true),
        ..Default::default()
    };
    let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, 16384, 0.1, model, opts) else {
        return (false, "补称呼：模型调用失败".to_string());
    };
    if r.think_only || r.text.trim().is_empty() {
        return (false, "补称呼：模型空输出".to_string());
    }
    let mut added: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let jd = parse_loose_json_obj(r.text.trim());
    if !jd.is_object() {
        return (false, "补称呼：模型没吐出 JSON".to_string());
    }
    let lines: Vec<String> = jd
        .get("称呼")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|it| {
                    let ca = s(it, "称呼人");
                    let cb = s(it, "被称人");
                    if ca.is_empty() || cb.is_empty() {
                        return None;
                    }
                    let terms = _patch_list(it.get("叫法").unwrap_or(&Value::Null));
                    if terms.is_empty() {
                        return None;
                    }
                    Some(format!(
                        "{}|{}|{}|{}",
                        ca,
                        cb,
                        terms.join("、"),
                        s(it, "原文")
                    ))
                })
                .collect()
        })
        .unwrap_or_default();
    for raw in lines.iter() {
        let line = raw.trim().trim_matches('`').trim();
        if line.is_empty() || line == "无" || line.starts_with("```") || line.starts_with("称呼人|")
        {
            continue;
        }
        let cols: Vec<String> = line
            .splitn(4, |c| c == '|' || c == '｜')
            .map(|x| x.trim().to_string())
            .collect();
        if cols.len() < 4 {
            continue;
        }
        let ca_raw = cols[0]
            .trim_start_matches(|c: char| c.is_ascii_digit() || c == '.' || c == '、' || c == ' ')
            .trim()
            .to_string();
        let cb_raw = cols[1].trim().to_string();
        let mut ca = canon.get(&ca_raw).cloned().unwrap_or_default();
        let mut cb = canon.get(&cb_raw).cloned().unwrap_or_default();
        if ca.is_empty() || cb.is_empty() || ca == cb {
            skipped.push(format!("{ca_raw}→{cb_raw} 不在人物表里"));
            continue;
        }
        let quote = cols[3].trim().to_string();
        if quote.chars().count() < 4
            || (!_cast_cue_ok(&book_text, &quote) && !_cue_loose_ok(&book_text, &quote))
        {
            skipped.push(format!("{ca}→{cb} 原文依据不是逐字原话"));
            continue;
        }
        let mut terms: Vec<String> = Vec::new();
        for t in cols[2].split(['、', ',', '，', ';', '；', '/', '／']) {
            let t = cast_short(t.trim(), 12);
            if t.is_empty() || t.chars().count() > 8 {
                continue;
            }
            if !_cast_cue_ok(&quote, &t) && !quote.contains(&t) && !_cue_loose_ok(&quote, &t) {
                skipped.push(format!("{ca}→{cb} 称呼「{t}」不在依据句里"));
                continue;
            }
            if names_of.keys().any(|nm| nm == &t) {
                skipped.push(format!("{ca}→{cb}「{t}」是人名不是称呼，没挂"));
                continue;
            }
            if is_narration_role_word(&t) {
                skipped.push(format!("{ca}→{cb}「{t}」是叙述身份词不是称呼，没挂"));
                continue;
            }
            if !is_relation_call_word(&t) {
                let target_has = names_of
                    .get(&cb)
                    .map(|v| v.iter().any(|x| x == &t || x.contains(&t) || t.contains(x)))
                    .unwrap_or(false);
                let other_has = names_of.iter().any(|(nm, v)| {
                    nm != &cb && v.iter().any(|x| x == &t || x.contains(&t) || t.contains(x))
                });
                if other_has && !target_has {
                    skipped.push(format!("{ca}→{cb} 称呼「{t}」是别人的小名，没挂"));
                    continue;
                }
            }
            if !terms.contains(&t) {
                terms.push(t);
            }
            if terms.len() >= 2 {
                break;
            }
        }
        if terms.is_empty() {
            continue;
        }
        // 即使关系表里还没有这两人的边，昵称/称呼也先挂进被称人的别称（只挂非亲属称呼）
        for t in &terms {
            if t.is_empty() || is_relation_call_word(t) {
                continue;
            }
            let target_has = names_of
                .get(&cb)
                .map(|v| v.iter().any(|x| x == t || x.contains(t) || t.contains(x)))
                .unwrap_or(false);
            let other_has = names_of.iter().any(|(nm, v)| {
                nm != &cb && v.iter().any(|x| x == t || x.contains(t) || t.contains(x))
            });
            if target_has || other_has {
                continue;
            }
            if let Some(p) = ppl.iter_mut().find(|p| s(p, "name") == cb) {
                let mut als = str_arr(p, "aliases");
                if !als.iter().any(|x| x == t) {
                    als.push(t.clone());
                    p["aliases"] = json!(als);
                    names_of.entry(cb.clone()).or_default().push(t.clone());
                }
            }
        }
        let owned = |nm: &str, t: &str| -> bool {
            names_of
                .get(nm)
                .map(|v| v.iter().any(|x| x == t || x.contains(t) || t.contains(x)))
                .unwrap_or(false)
        };
        let ca_owns = terms.iter().any(|t| owned(&ca, t));
        let cb_owns = terms.iter().any(|t| owned(&cb, t));
        if ca_owns && !cb_owns {
            std::mem::swap(&mut ca, &mut cb);
        }
        let idx_fw = edges_v
            .iter()
            .position(|e| s(e, "a") == ca && s(e, "b") == cb);
        let idx_rv = edges_v
            .iter()
            .position(|e| s(e, "a") == cb && s(e, "b") == ca);
        let (idx, is_fwd) = if let Some(i) = idx_fw {
            (i, true)
        } else if let Some(i) = idx_rv {
            (i, false)
        } else {
            skipped.push(format!("{ca}→{cb} 关系表里没有这条关系"));
            continue;
        };
        let field = if is_fwd { "aa" } else { "ba" };
        let target_role = if is_fwd {
            s(&edges_v[idx], "br")
        } else {
            s(&edges_v[idx], "ar")
        };
        let target_extra: String = ppl
            .iter()
            .find(|p| s(p, "name") == cb)
            .map(|p| str_arr(p, "aliases").join("｜"))
            .unwrap_or_default();
        let mut cur = str_arr(&edges_v[idx], field);
        let mut newly: Vec<String> = Vec::new();
        for t in terms {
            if is_relation_call_word(&t) && !kin_call_fits(&t, &target_role, &target_extra) {
                skipped.push(format!("{ca}→{cb} 称呼「{t}」跟乙的角色对不上，没挂"));
                continue;
            }
            if !cur.iter().any(|x| x == &t) {
                cur.push(t.clone());
                newly.push(t.clone());
                added.push(format!("{ca}→{cb}「{t}」"));
            }
        }
        if cur.len() > 4 {
            cur.truncate(4);
        }
        if !newly.is_empty() {
            edges_v[idx][field] = json!(cur);
            for t in newly {
                if t.is_empty() || is_relation_call_word(&t) {
                    continue;
                }
                let already = names_of
                    .get(&cb)
                    .map(|v| v.iter().any(|x| *x == t))
                    .unwrap_or(false)
                    || t == cb
                    || t == ca;
                if !already {
                    if let Some(p) = ppl.iter_mut().find(|p| s(p, "name") == cb) {
                        let mut als = str_arr(p, "aliases");
                        if !als.iter().any(|x| *x == t) {
                            als.push(t);
                            p["aliases"] = json!(als);
                        }
                    }
                }
            }
        }
    }
    // 同一个称呼同时挂在两个人别称下：按它作为「甲称呼乙」落在谁头上的次数判归属，只留一个主人
    {
        let mut tc: HashMap<String, HashMap<String, usize>> = HashMap::new();
        for e in &edges_v {
            let b_nm = s(e, "b");
            let a_nm = s(e, "a");
            for t in str_arr(e, "aa") {
                *tc.entry(t).or_default().entry(b_nm.clone()).or_insert(0) += 1;
            }
            for t in str_arr(e, "ba") {
                *tc.entry(t).or_default().entry(a_nm.clone()).or_insert(0) += 1;
            }
        }
        let all_people: Vec<String> = ppl
            .iter()
            .map(|p| s(p, "name"))
            .filter(|x| !x.is_empty())
            .collect();
        let mut drop_pairs: Vec<(String, String)> = Vec::new();
        for t in tc.keys() {
            let owners: Vec<String> = all_people
                .iter()
                .filter(|nm| {
                    names_of
                        .get(*nm)
                        .map(|v| v.iter().any(|x| x == t))
                        .unwrap_or(false)
                })
                .cloned()
                .collect();
            if owners.len() > 1 {
                let best = owners
                    .iter()
                    .max_by_key(|nm| {
                        let c = tc.get(t).and_then(|m| m.get(*nm)).copied().unwrap_or(0);
                        (c, if **nm == *t { 1usize } else { 0 })
                    })
                    .cloned()
                    .unwrap_or_default();
                for o in owners {
                    if o != best {
                        drop_pairs.push((o, t.clone()));
                    }
                }
            }
        }
        for (o, t) in drop_pairs {
            if let Some(p) = ppl.iter_mut().find(|p| s(p, "name") == o) {
                let mut als = str_arr(p, "aliases");
                als.retain(|x| x != &t);
                p["aliases"] = json!(als);
            }
            if let Some(v) = names_of.get_mut(&o) {
                v.retain(|x| x != &t);
            }
        }
    }
    // 清掉挂在别的边上的错称呼：某词是别人（不是乙）的别称、又不在乙的别称里 → 摘掉
    let mut dropped_aa: Vec<String> = Vec::new();
    {
        let b_info: HashMap<String, Vec<String>> = ppl
            .iter()
            .map(|p| {
                (s(p, "name"), {
                    let mut v = str_arr(p, "aliases");
                    v.extend(str_arr(p, "kinds"));
                    v
                })
            })
            .collect();
        for e in edges_v.iter_mut() {
            let a_nm = s(e, "a");
            let b_nm = s(e, "b");
            for (field, caller, target, target_role) in [
                ("aa", a_nm.clone(), b_nm.clone(), s(e, "br")),
                ("ba", b_nm.clone(), a_nm.clone(), s(e, "ar")),
            ] {
                let mut arr_v = str_arr(e, field);
                if arr_v.is_empty() {
                    continue;
                }
                // QCK-296：补称呼入口的存量自清——叙述身份词且该边 cues/why 无逐字背书就摘掉
                let mut cueback: String = str_arr(e, "cues").join("\n");
                for k in ["why", "原文", "basis"] {
                    let v = s(e, k);
                    if !v.is_empty() {
                        cueback.push('\n');
                        cueback.push_str(&v);
                    }
                }
                let t_terms = b_info.get(&target).cloned().unwrap_or_default();
                let t_has = |t: &str| {
                    t == target
                        || t_terms
                            .iter()
                            .any(|x| x == t || x.contains(t) || t.contains(x))
                };
                let target_extra = b_info
                    .get(&target)
                    .map(|v| {
                        let als: Vec<String> = v
                            .iter()
                            .filter(|x| !x.starts_with("kind:"))
                            .cloned()
                            .collect();
                        let _ = als;
                        String::new()
                    })
                    .unwrap_or_default();
                let _ = target_extra;
                let target_extra: String = ppl
                    .iter()
                    .find(|p| s(p, "name") == target)
                    .map(|p| str_arr(p, "aliases").join("｜"))
                    .unwrap_or_default();
                arr_v.retain(|t| {
                    if is_narration_call_word(t) && !cueback.contains(t.as_str()) {
                        dropped_aa.push(format!("{caller}→{target}「{t}」(叙述身份词无对白背书)"));
                        return false;
                    }
                    if t == &caller {
                        return true;
                    }
                    if names_of.keys().any(|nm| nm == t) {
                        dropped_aa.push(format!("{caller}→{target}「{t}」(人名不是称呼)"));
                        return false;
                    }
                    if is_relation_call_word(t) {
                        if kin_call_fits(t, &target_role, &target_extra) {
                            return true;
                        }
                        dropped_aa.push(format!("{caller}→{target}「{t}」(角色不符)"));
                        return false;
                    }
                    if t_has(t) {
                        return true;
                    }
                    let belongs_other = names_of.iter().any(|(nm, terms)| {
                        nm != &target
                            && nm != &caller
                            && terms.iter().any(|x| x == t || x.contains(t.as_str()))
                    });
                    if belongs_other {
                        dropped_aa.push(format!("{caller}→{target}「{t}」"));
                        false
                    } else {
                        true
                    }
                });
                e[field] = json!(arr_v);
            }
        }
    }
    // 把人别称里纯亲属称呼摘掉；只摘已经成功记进某条关系 aa 的词，避免模型失败时丢信息
    let mut aa_all: HashSet<String> = HashSet::new();
    for e in &edges_v {
        for fld in ["aa", "ba"] {
            for t in str_arr(e, fld) {
                aa_all.insert(t);
            }
        }
    }
    let mut cleaned: Vec<Value> = Vec::new();
    let mut removed_aliases: Vec<String> = Vec::new();
    for p in ppl {
        let mut p = p;
        let nm = s(&p, "name");
        if let Some(als) = p.get("aliases").and_then(Value::as_array).cloned() {
            let keep: Vec<Value> = als
                .into_iter()
                .filter_map(|x| {
                    let t = x.as_str().map(|z| z.trim().to_string()).unwrap_or_default();
                    if t.is_empty() {
                        None
                    } else if is_relation_call_word(&t) && aa_all.contains(&t) {
                        removed_aliases.push(format!("{}「{}」", nm, t));
                        None
                    } else {
                        Some(json!(t))
                    }
                })
                .collect();
            p["aliases"] = Value::Array(keep);
        }
        cleaned.push(p);
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("people".into(), Value::Array(cleaned));
    res.insert("edges".into(), Value::Array(edges_v));
    cast = Value::Object(res);
    canon_edge_endpoints(&mut cast);
    let _ = save(style_root, &a, &cast);
    let mut say = String::new();
    if !added.is_empty() {
        say = format!(
            "按原文补关系称呼 {} 个（{}）",
            added.len(),
            added.join("；")
        );
    } else {
        say = "关系称呼：没有新增".to_string();
    }
    if !removed_aliases.is_empty() {
        say += &format!(
            "；别称里摘掉亲属称呼 {} 个（{}）",
            removed_aliases.len(),
            removed_aliases
                .iter()
                .take(8)
                .cloned()
                .collect::<Vec<_>>()
                .join("、")
        );
    }
    if !dropped_aa.is_empty() {
        say += &format!(
            "；摘掉挂错人的关系称呼 {} 个（{}）",
            dropped_aa.len(),
            dropped_aa
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("、")
        );
    }
    if !skipped.is_empty() {
        say += &format!(
            "；{} 条没落（{}）",
            skipped.len(),
            skipped
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        );
    }
    (true, say)
}

pub(super) const REL_CLOSURE_Q: &str = "下面是一个小说的人物表、已有关系，以及按已有关系能连到、但表里还没有直接关系的人物对（附最短关系链）。\n\
请逐对判断：这两个人之间是否存在明确、说得死的直接亲属/姻亲/师生/同事关系（例：外婆-外孙女、婆媳、伯婆-侄孙、堂姐弟）？\n\
规则：\n\
1. 甲、乙必须是候选对里的标准名；关系词不超过6字；甲是/乙是填角色称谓（外婆/外孙女/婆婆/儿媳/伯祖母/侄孙等），必须跟人物性别一致。\n\
2. 只能根据给定的关系链和人物表能 100% 确定的才补；拿不准、只是远亲或绕很多层的不补；同一层不要重复补；第一关系（血亲/明面关系——这一对最基础的亲缘或明面上的关系）优先；这一对没有血亲/明面关系时，它们之间别的关系（情人等）就作为第一关系；按原文能坐实的别的关系（情人等，不限于配偶/情人）作为第二层可补可留；玩笑、昵称式称呼不算关系成立，不补第二层。同一对人物已有第一层血亲/明面关系时，第二层只能补与之不同种类的关系（按原文能坐实的别的关系），不得把另一种血亲/明面关系补进第二层，已放进第二层的第一层种类关系边判删不留，也不得把与第一层同种的关系换方向重复补；按原文能坐实两者都真实存在的照旧并存保留，不受本句种类限制。同一对人物第一层只报一条：按原文最基础、最坐实的那条血亲/明面关系；另一种第一层种类关系与之常理互斥、按原文又坐实不了同时存在的，不建、已建的判删；按原文能坐实两者都真实存在的，照旧并存保留。两种关系能否同时成立按正常人的常识判断，常理上不能并存的关系，除非按原文能坐实多层都真实存在，否则不补；按原文能坐实的多层关系照旧可补可留并存。\n\
3. 已有关系里这一对已有的同层关系不要重复报。\n\
4. 「依据」写清推导链（例：赵姨是小陈母亲，小晴是小陈女儿→外婆/外孙女）或原文原话。\n\
只输出 JSON，第一个字符就得是 {：{\"补\":[{\"甲\":\"\",\"甲是\":\"\",\"乙\":\"\",\"乙是\":\"\",\"关系\":\"\",\"依据\":\"\"}]}；没有就 {\"补\":[]}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【已有关系】\n__EDGES__\n\n【候选人物对与关系链】\n__PAIRS__";

pub(super) const REL_VERIFY_Q: &str = "下面给小说人物表、已有关系，以及另一个人提议补的关系。\n\
请逐条核对：只有能从人物表和已有关系严格推出、关系词/角色/称谓都正确、不绕远亲的才判「对」；\n\
凡是角色写错（例：把堂嫂写成伯母）、关系推错、绕很多层/不明确、称谓跟性别不一致、或属于家长/同事/家委会这类通过别人认识的关系，都判「错」。\n\
规则：只依据给定的人物表和已有关系，不确定就判错；不要改关系，不要新增关系。同一对人物第一层只报一条：按原文最基础、最坐实的那条血亲/明面关系；另一种第一层种类关系与之常理互斥、按原文又坐实不了同时存在的，不建、已建的判删；按原文能坐实两者都真实存在的，照旧并存保留。提议的第二层与第一层同种（含换方向重复）、第二层里出现第一层种类（血亲/明面）的关系边、或按正常人的常识两种关系不能并存而按原文坐实不了的，判「错」（该边判删）；是否同种、是否常理互斥、是否成立，按原文与常理判断；按原文能坐实的多层关系并存不判错。\n\
只输出 JSON，第一个字符就得是 {：{\"结果\":[{\"号\":1,\"对\":true,\"原因\":\"\"}]}，每条都要列；不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【已有关系】\n__EDGES__\n\n【待核对关系】\n__PROPS__";

pub(super) fn complete_relations_via_paths(
    cast: &Value,
    port: u16,
    model: &str,
) -> (Vec<String>, Value) {
    let people: Vec<String> = arr(cast, "people")
        .iter()
        .map(|p| s(p, "name"))
        .filter(|x| !x.is_empty())
        .collect();
    if people.len() < 2 {
        return (Vec::new(), cast.clone());
    }
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut people_desc: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name");
        if nm.is_empty() {
            continue;
        }
        let sx = s(p, "sex");
        if sx == "男" || sx == "女" {
            sex_of.insert(nm.clone(), sx.clone());
        }
        let kinds = str_arr(p, "kinds").join("、");
        let age = s(p, "age");
        people_desc.push(format!(
            "{}（性别：{}；年龄：{}；身份：{}）",
            nm,
            if sx.is_empty() { "？" } else { &sx },
            if age.is_empty() { "？" } else { &age },
            if kinds.is_empty() { "？" } else { &kinds }
        ));
    }
    let mut edges = arr(cast, "edges").to_vec();
    let mut adj: HashMap<String, Vec<(String, String)>> = HashMap::new();
    let mut existing: HashSet<String> = HashSet::new();
    let mut edge_desc: Vec<String> = Vec::new();
    for e in &edges {
        let a = s(e, "a");
        let b = s(e, "b");
        if a.is_empty() || b.is_empty() {
            continue;
        }
        let pair = if a <= b {
            format!("{a}|{b}")
        } else {
            format!("{b}|{a}")
        };
        existing.insert(pair);
        edge_desc.push(format!("{}-{}-{}", a, s(e, "rel"), b));
        let lab = format!(
            "{}({})-{}->{}({})",
            a,
            s(e, "ar"),
            s(e, "rel"),
            b,
            s(e, "br")
        );
        adj.entry(a.clone())
            .or_default()
            .push((b.clone(), lab.clone()));
        adj.entry(b.clone()).or_default().push((a.clone(), lab));
    }
    // BFS 找 2~3 跳内还没直接连边的候选对
    let mut cands: Vec<(usize, String, String, Vec<String>)> = Vec::new();
    let mut best_dist: HashMap<String, usize> = HashMap::new();
    for src in &people {
        let mut q: Vec<(String, Vec<String>)> = vec![(src.clone(), Vec::new())];
        let mut seen: HashSet<String> = HashSet::new();
        seen.insert(src.clone());
        let mut qi = 0usize;
        while qi < q.len() {
            let (cur, path) = q[qi].clone();
            qi += 1;
            if path.len() >= 3 {
                continue;
            }
            for (nxt, lab) in adj.get(&cur).cloned().unwrap_or_default() {
                if seen.contains(&nxt) {
                    continue;
                }
                let mut np = path.clone();
                np.push(lab.clone());
                if nxt != *src {
                    let pair = if src < &nxt {
                        format!("{}|{}", src, nxt)
                    } else {
                        format!("{}|{}", nxt, src)
                    };
                    if !existing.contains(&pair) {
                        let d = np.len();
                        let key = format!("{pair}|{d}");
                        if !best_dist.contains_key(&key) {
                            best_dist.insert(key, d);
                            cands.push((d, src.clone(), nxt.clone(), np.clone()));
                        }
                    }
                }
                seen.insert(nxt.clone());
                q.push((nxt, np));
            }
        }
    }
    // 只保留每个无序对的最短路径
    let mut picked: HashMap<String, (usize, String, String, Vec<String>)> = HashMap::new();
    for c in cands {
        let pair = if c.1 < c.2 {
            format!("{}|{}", c.1, c.2)
        } else {
            format!("{}|{}", c.2, c.1)
        };
        if picked.get(&pair).map(|x| x.0 <= c.0).unwrap_or(false) {
            continue;
        }
        if c.0 <= 3 {
            picked.insert(pair, c);
        }
    }
    let mut list: Vec<(usize, String, String, Vec<String>)> = picked.into_values().collect();
    list.sort_by_key(|x| x.0);
    if list.is_empty() {
        return (Vec::new(), cast.clone());
    }
    if list.len() > 30 {
        list.truncate(30);
    }
    let pairs_txt: Vec<String> = list
        .iter()
        .enumerate()
        .map(|(i, (_, a, b, path))| {
            format!("{}. {} — {}｜关系链：{}", i + 1, a, b, path.join("；"))
        })
        .collect();
    let edge_txt = if edge_desc.is_empty() {
        "（无）".to_string()
    } else {
        edge_desc.join("\n")
    };
    let q = REL_CLOSURE_Q
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace("__EDGES__", &edge_txt)
        .replace("__PAIRS__", &pairs_txt.join("\n"));
    let opts = novel::ChatOpts {
        think: Some(true),
        remote_think: Some(true),
        ..Default::default()
    };
    let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, 12288, 0.1, model, opts) else {
        return (Vec::new(), cast.clone());
    };
    if r.think_only || r.text.trim().is_empty() {
        return (Vec::new(), cast.clone());
    }
    let d = parse_loose_json_obj(r.text.trim());
    if !d.is_object() {
        return (Vec::new(), cast.clone());
    }
    let mut props: Vec<(String, String, String, String, String, String)> = Vec::new();
    let mut seen_p: HashSet<String> = HashSet::new();
    for it in d
        .get("补")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        if !it.is_object() {
            continue;
        }
        let a_nm = s(&it, "甲").trim().to_string();
        let b_nm = s(&it, "乙").trim().to_string();
        if a_nm == b_nm || !people.contains(&a_nm) || !people.contains(&b_nm) {
            continue;
        }
        let pair = if a_nm <= b_nm {
            format!("{a_nm}|{b_nm}")
        } else {
            format!("{b_nm}|{a_nm}")
        };
        if existing.contains(&pair) || seen_p.contains(&pair) {
            continue;
        }
        if !list
            .iter()
            .any(|(_, x, y, _)| (x == &a_nm && y == &b_nm) || (x == &b_nm && y == &a_nm))
        {
            continue;
        }
        let rel: String = s(&it, "关系").trim().chars().take(6).collect();
        if rel.is_empty() {
            continue;
        }
        let ar = clean_role_label(&s(&it, "甲是"), &a_nm);
        let br = clean_role_label(&s(&it, "乙是"), &b_nm);
        if !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
            continue;
        }
        let basis = s(&it, "依据").trim().to_string();
        if basis.is_empty() {
            continue;
        }
        seen_p.insert(pair.clone());
        props.push((a_nm, ar, rel, b_nm, br, basis));
    }
    if props.is_empty() {
        return (Vec::new(), cast.clone());
    }
    // 二审：另一个审校提示词逐条复核，只留判「对」的
    let prop_lines: Vec<String> = props
        .iter()
        .enumerate()
        .map(|(i, (a, ar, rel, b, br, why))| {
            format!(
                "{}. {}({})-{}-{}({})｜依据：{}",
                i + 1,
                a,
                ar,
                rel,
                b,
                br,
                why
            )
        })
        .collect();
    let vq = REL_VERIFY_Q
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace("__EDGES__", &edge_txt)
        .replace("__PROPS__", &prop_lines.join("\n"));
    let opts2 = novel::ChatOpts {
        think: Some(true),
        remote_think: Some(true),
        ..Default::default()
    };
    let keep: HashSet<usize> =
        match novel::chat_opt(port, &vq, novel::SYS_PROMPT, 8192, 0.1, model, opts2) {
            Ok(vr) => {
                let vd = if vr.think_only {
                    json!({})
                } else {
                    parse_loose_json_obj(vr.text.trim())
                };
                let mut set = HashSet::new();
                for item in vd
                    .get("结果")
                    .and_then(Value::as_array)
                    .cloned()
                    .unwrap_or_default()
                {
                    let no = item
                        .get("号")
                        .and_then(|v| {
                            v.as_i64()
                                .or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok()))
                        })
                        .unwrap_or(0);
                    let ok = match item.get("对") {
                        Some(Value::Bool(b)) => *b,
                        Some(Value::String(x)) => matches!(x.trim(), "对" | "true" | "是" | "正确"),
                        _ => false,
                    };
                    if ok && no >= 1 && (no as usize) <= props.len() {
                        set.insert((no - 1) as usize);
                    }
                }
                set
            }
            Err(_) => HashSet::new(),
        };
    let mut added: Vec<String> = Vec::new();
    for (i, (a_nm, ar, rel, b_nm, br, basis)) in props.into_iter().enumerate() {
        if !keep.contains(&i) {
            continue;
        }
        let pair = if a_nm <= b_nm {
            format!("{a_nm}|{b_nm}")
        } else {
            format!("{b_nm}|{a_nm}")
        };
        if existing.contains(&pair) {
            continue;
        }
        edges.push(json!({
            "a": a_nm, "ar": ar, "rel": rel,
            "b": b_nm, "br": br, "aa": [], "ba": [],
            "n": 1, "cues": [],
            "why": basis,
        }));
        existing.insert(pair);
        added.push(format!("{a_nm}-{rel}-{b_nm}"));
    }
    if added.is_empty() {
        return (Vec::new(), cast.clone());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("edges".into(), Value::Array(edges));
    (
        vec![format!(
            "按关系链补关系 {} 条（{}）",
            added.len(),
            added.join("；")
        )],
        Value::Object(res),
    )
}
