//! cast::refine
use super::*;

pub(super) const REL_REPAIR_Q: &str = "下面是一个小说的人物关系表（每条：甲-关系-乙，甲是/乙是角色，依据）和小说原文。\n\
请逐条核对现有关系跟原文是否一致，只修**明显错的**：关系词或角色称谓跟原文事实不符的。常见例子：原文写「A的弟弟B早年去世，留下一个儿子C」——B 与 C 是父子，不是叔侄（A 与 C 才是叔侄）；原文写清谁大谁小/谁兄谁弟，表里写反的改对；原文写儿媳/侄媳，表里写侄女的改对；原文/表里双方角色都是同事的，关系要写同事不是朋友。\n\
规则：\n\
1. 甲乙两人的名字和方向不要改，只改「甲是」「乙是」「关系」。\n\
2. 与原文不冲突的一律不动；拿不准就不改；不要新增或删除行。\n\
3. 每条修正必须给原文依据：逐字抄原文 4～40 字；没有依据不要改。\n\
4. 关系词不超过6字；角色/关系要跟人物性别和方向一致（父女=甲父亲男、乙女儿女；母女=甲母亲女、乙女儿女；母子=甲母亲女、乙儿子男；兄妹=甲兄男、乙妹女；姐弟=甲姐女、乙弟男），两端同性或方向对不上就改对，改不对就判错不保留。\n\
只输出 JSON，第一个字符就得是 {：{\"修正\":[{\"号\":1,\"甲是\":\"\",\"乙是\":\"\",\"关系\":\"\",\"依据\":\"\"}]}；全对就 {\"修正\":[]}。不要解释，不要输出 JSON 以外的字。\n\n\
【关系表】\n__EDGES__\n\n【原文】\n__TEXT__";

/// 对照原文修正已有关系里明显写错的关系词/角色称谓（不改甲乙名字与方向）。
pub(super) fn repair_relations_from_text(
    cast: &Value,
    book_text: &str,
    port: u16,
    model: &str,
) -> (Vec<String>, Value) {
    let mut edges = arr(cast, "edges").to_vec();
    if edges.is_empty() || book_text.trim().is_empty() {
        return (Vec::new(), cast.clone());
    }
    let mut canon: HashMap<String, String> = HashMap::new();
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut canon_list: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        canon_list.push(nm.clone());
        let sx = s(p, "sex").trim().to_string();
        let als = str_arr(p, "aliases");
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
    }
    let text: String = if book_text.chars().count() > 12000 {
        book_text.chars().take(12000).collect()
    } else {
        book_text.to_string()
    };
    let opts = novel::ChatOpts {
        think: Some(true),
        remote_think: Some(true),
        ..Default::default()
    };
    let mut notes: Vec<String> = Vec::new();
    let idxs: Vec<usize> = (0..edges.len()).collect();
    for chunk in idxs.chunks(8) {
        let edge_lines: Vec<String> = chunk
            .iter()
            .map(|&i| {
                let e = &edges[i];
                let cues = str_arr(e, "cues");
                format!(
                    "{}. {}-{}-{}（甲是：{}；乙是：{}；依据：{}）",
                    i + 1,
                    s(e, "a"),
                    s(e, "rel"),
                    s(e, "b"),
                    s(e, "ar"),
                    s(e, "br"),
                    cues.first().cloned().unwrap_or_default()
                )
            })
            .collect();
        let q = REL_REPAIR_Q
            .replace("__EDGES__", &edge_lines.join("\n"))
            .replace("__TEXT__", &text);
        let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, 12288, 0.1, model, opts) else {
            continue;
        };
        if r.think_only || r.text.trim().is_empty() {
            continue;
        }
        let d = parse_loose_json_obj(r.text.trim());
        if !d.is_object() {
            continue;
        }
        for it in d
            .get("修正")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            if !it.is_object() {
                continue;
            }
            let k = it
                .get("号")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok()))
                })
                .unwrap_or(0);
            if k < 1 || k as usize > edges.len() {
                continue;
            }
            let idx = (k - 1) as usize;
            if !chunk.contains(&idx) {
                continue;
            }
            let a_nm = s(&edges[idx], "a");
            let b_nm = s(&edges[idx], "b");
            let old_rel = s(&edges[idx], "rel");
            let old_ar = s(&edges[idx], "ar");
            let old_br = s(&edges[idx], "br");
            let mut ar = norm_cast_role(&s(&it, "甲是"));
            let mut br = norm_cast_role(&s(&it, "乙是"));
            let mut rel: String = s(&it, "关系").trim().chars().take(6).collect();
            if ar == a_nm || ar == b_nm {
                ar.clear();
            }
            if br == a_nm || br == b_nm {
                br.clear();
            }
            if ar.is_empty() {
                ar = old_ar.clone();
            }
            if br.is_empty() {
                br = old_br.clone();
            }
            if rel.is_empty() {
                rel = old_rel.clone();
            }
            if rel == old_rel && ar == old_ar && br == old_br {
                continue;
            }
            let quote = s(&it, "依据").trim().to_string();
            if quote.chars().count() < 4 || !_cast_cue_ok(book_text, &quote) {
                continue;
            }
            if !name_hits(&quote, &a_nm, &names_of, &canon_list)
                && !name_hits(&quote, &b_nm, &names_of, &canon_list)
            {
                continue;
            }
            if (!ar.is_empty() && canon.contains_key(&ar))
                || (!br.is_empty() && canon.contains_key(&br))
            {
                continue;
            }
            if !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
                continue;
            }
            edges[idx]["rel"] = json!(rel);
            edges[idx]["ar"] = json!(ar);
            edges[idx]["br"] = json!(br);
            let mut cues = str_arr(&edges[idx], "cues");
            if !cues.iter().any(|x| x == &quote) && cues.len() < 3 {
                cues.push(quote);
            }
            edges[idx]["cues"] = json!(cues);
            notes.push(format!(
                "修第{}条 {a_nm}-{rel}-{b_nm}（原 {old_rel}）",
                idx + 1
            ));
        }
    }
    if notes.is_empty() {
        return (notes, cast.clone());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("edges".into(), Value::Array(edges));
    (notes, Value::Object(res))
}

/// 对现有书籍做一轮人物表清洗：修错关系 → 卡片补全 → 档案补齐 → 补缺关系 → 称呼提取/挂错清理。
pub(super) const REL_REFINE_Q: &str = "下面是一个小说的人物表、现有关系表（带编号和原文依据）、原文、人物状态卡。\n\
这是第 __ROUND__ 轮完善关系（包含关系边和关系里的称呼）。请做三件事：\n\
A. 新增：找出原文明确写到、但关系表里还没有的关系（甲乙都必须是人物表标准名；不要猜远亲）。每条给原文依据：逐字抄原文 4～40 字，引句里必须同时出现这两个人的名字或别称。\n\
B. 修正：逐条检查现有关系的「关系/甲是/乙是」是否跟原文写定的事实矛盾（例：伯父写成叔父、侄媳写成侄女、堂兄弟写成表兄弟、谁大谁小写反、父子写成叔侄）；只列确实错的，给出编号、新值、原文依据（引句里要能看出这两个人）；对的不要动。\n\
C. 删除：只有原文明确否定这条关系时才列，必须给原文依据（逐字4～40字）；拿不准不要列。\n\
规则：每一层关系只要有原文/人物状态卡的依据就保留，只删除原文无依据或原文明确否定的关系；原文后续揭示新身份/亲缘关系时可以改对、更新或补齐；同一对人物最终保留哪几层按末尾的统一口径执行；甲乙名字和方向不要改（修正只改关系/甲是/乙是）；同一层不要重复新增；关系词不超过6字；角色/称谓必须跟性别一致，关系词方向按甲左乙右（父女=甲父亲男、乙女儿女；母女=甲母亲女、乙女儿女；母子=甲母亲女、乙儿子男；兄妹=甲兄男、乙妹女；姐弟=甲姐女、乙弟男），冲突就改正，不能把两个女性写成父女/父子；没有变化就三项都空数组。\n\
只输出 JSON，第一个字符就得是 {：{\"新增\":[{\"甲\":\"\",\"甲是\":\"\",\"乙\":\"\",\"乙是\":\"\",\"关系\":\"\",\"layer\":1,\"原文\":\"\"}],\"修正\":[{\"号\":1,\"甲是\":\"\",\"乙是\":\"\",\"关系\":\"\",\"原文\":\"\"}],\"删除\":[{\"号\":1,\"原文\":\"\"}],\"说明\":\"\"}。同一对人物若有多层关系，给每条边标 layer：第一层＝血亲/明面关系（这一对最基础的亲缘或明面上的关系；没有血亲/明面关系时别的关系如情人等就作为第一层）=1，第二层＝别的关系（情人等，不限于配偶/情人，按原文能坐实才建）=2，第三层=3；玩笑昵称不算关系成立、不建第二层；只有一层写 1。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【现有关系】\n__EDGES__\n\n【原文】\n__TEXT__\n\n【人物状态卡】\n__CARD__";

pub(super) fn refine_relations_round(
    cast: &Value,
    book_text: &str,
    card_txt: &str,
    round: usize,
    port: u16,
    model: &str,
) -> (String, bool, Value) {
    let mut edges = arr(cast, "edges").to_vec();
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut canon_list: Vec<String> = Vec::new();
    let mut people_desc: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        canon_list.push(nm.clone());
        let sx = s(p, "sex").trim().to_string();
        let als = str_arr(p, "aliases");
        if sx == "男" || sx == "女" {
            sex_of.insert(nm.clone(), sx.clone());
        }
        let mut all = vec![nm.clone()];
        for al in &als {
            let al = al.trim().to_string();
            if !al.is_empty() {
                if sx == "男" || sx == "女" {
                    sex_of.entry(al.clone()).or_insert_with(|| sx.clone());
                }
                all.push(al);
            }
        }
        names_of.insert(nm.clone(), all);
        people_desc.push(format!(
            "{}（性别：{}；年龄：{}；身份：{}；别称：{}）",
            nm,
            if sx.is_empty() { "？" } else { &sx },
            s(p, "age"),
            str_arr(p, "kinds").join("、"),
            als.join("、")
        ));
    }
    let edge_lines: Vec<String> = edges
        .iter()
        .enumerate()
        .map(|(i, e)| {
            format!(
                "{}. {}({})-{}-{}({})｜依据：{}",
                i + 1,
                s(e, "a"),
                s(e, "ar"),
                s(e, "rel"),
                s(e, "b"),
                s(e, "br"),
                str_arr(e, "cues").first().cloned().unwrap_or_default()
            )
        })
        .collect();
    let text: String = if book_text.chars().count() > 12000 {
        book_text.chars().take(12000).collect()
    } else {
        book_text.to_string()
    };
    let card_cut: String = if card_txt.chars().count() > 4000 {
        card_txt.chars().take(4000).collect()
    } else {
        card_txt.to_string()
    };
    let mut q = REL_REFINE_Q
        .replace("__ROUND__", &round.to_string())
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace("__EDGES__", &edge_lines.join("\n"))
        .replace("__TEXT__", &text)
        .replace("__CARD__", &card_cut);
    q.push_str(&format!("\n{REL_PRIMARY_RULES}"));
    let opts = novel::ChatOpts {
        think: Some(true),
        remote_think: Some(true),
        ..Default::default()
    };
    let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, 12288, 0.1, model, opts) else {
        return (
            format!("第{round}轮完善：模型调用失败"),
            false,
            cast.clone(),
        );
    };
    if r.think_only || r.text.trim().is_empty() {
        return (format!("第{round}轮完善：模型空输出"), false, cast.clone());
    }
    let d = parse_loose_json_obj(r.text.trim());
    if !d.is_object() {
        return (
            format!("第{round}轮完善：模型没吐出 JSON"),
            false,
            cast.clone(),
        );
    }
    let mut pairs: HashSet<String> = HashSet::new();
    for e in &edges {
        let a = s(e, "a");
        let b = s(e, "b");
        if !a.is_empty() && !b.is_empty() {
            pairs.insert(if a <= b {
                format!("{a}|{b}")
            } else {
                format!("{b}|{a}")
            });
        }
    }
    let mut added: Vec<String> = Vec::new();
    let mut fixed: Vec<String> = Vec::new();
    let mut delete_held: Vec<String> = Vec::new();
    for it in d
        .get("新增")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let a_nm = s(&it, "甲").trim().to_string();
        let b_nm = s(&it, "乙").trim().to_string();
        if a_nm == b_nm || !names_of.contains_key(&a_nm) || !names_of.contains_key(&b_nm) {
            continue;
        }
        let pair = if a_nm <= b_nm {
            format!("{a_nm}|{b_nm}")
        } else {
            format!("{b_nm}|{a_nm}")
        };
        if pairs.contains(&pair) {
            continue;
        }
        let rel: String = s(&it, "关系").trim().chars().take(6).collect();
        let ar = clean_role_label(&s(&it, "甲是"), &a_nm);
        let br = clean_role_label(&s(&it, "乙是"), &b_nm);
        if rel.is_empty() || !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
            continue;
        }
        let quote = s(&it, "原文").trim().to_string();
        if quote.chars().count() < 4
            || (!_cast_cue_ok(book_text, &quote) && !_cue_loose_ok(book_text, &quote))
        {
            continue;
        }
        if !name_hits(&quote, &a_nm, &names_of, &canon_list)
            || !name_hits(&quote, &b_nm, &names_of, &canon_list)
        {
            continue;
        }
        edges.push(json!({
            "a": a_nm, "ar": ar, "rel": rel, "b": b_nm, "br": br,
            "aa": [], "ba": [], "n": 1, "cues": [quote],
            "layer": norm_layer(it.get("layer"))
        }));
        pairs.insert(pair);
        added.push(format!("{a_nm}-{rel}-{b_nm}"));
    }
    for it in d
        .get("修正")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let k = it
            .get("号")
            .and_then(|v| {
                v.as_i64()
                    .or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok()))
            })
            .unwrap_or(0);
        if k < 1 || k as usize > edges.len() {
            continue;
        }
        let idx = (k - 1) as usize;
        let a_nm = s(&edges[idx], "a");
        let b_nm = s(&edges[idx], "b");
        let old = (
            s(&edges[idx], "rel"),
            s(&edges[idx], "ar"),
            s(&edges[idx], "br"),
        );
        let mut rel: String = s(&it, "关系").trim().chars().take(6).collect();
        let mut ar = clean_role_label(&s(&it, "甲是"), &a_nm);
        let mut br = clean_role_label(&s(&it, "乙是"), &b_nm);
        if rel.is_empty() {
            rel = old.0.clone();
        }
        if ar.is_empty() {
            ar = old.1.clone();
        }
        if br.is_empty() {
            br = old.2.clone();
        }
        if rel == old.0 && ar == old.1 && br == old.2 {
            continue;
        }
        let quote = s(&it, "原文").trim().to_string();
        if quote.chars().count() < 4
            || (!_cast_cue_ok(book_text, &quote) && !_cue_loose_ok(book_text, &quote))
        {
            continue;
        }
        if !name_hits(&quote, &a_nm, &names_of, &canon_list)
            || !name_hits(&quote, &b_nm, &names_of, &canon_list)
        {
            continue;
        }
        if !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
            continue;
        }
        edges[idx]["rel"] = json!(rel);
        edges[idx]["ar"] = json!(ar);
        edges[idx]["br"] = json!(br);
        let mut cues = str_arr(&edges[idx], "cues");
        if !cues.iter().any(|x| x == &quote) && cues.len() < 3 {
            cues.push(quote);
        }
        edges[idx]["cues"] = json!(cues);
        fixed.push(format!("{a_nm}-{rel}-{b_nm}"));
    }
    for it in d
        .get("删除")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default()
    {
        let k = it
            .get("号")
            .and_then(|v| {
                v.as_i64()
                    .or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok()))
            })
            .unwrap_or(0);
        if k >= 1 && k as usize <= edges.len() {
            let eq = &edges[(k - 1) as usize];
            delete_held.push(format!(
                "第{}条 {}-{}-{}",
                k,
                s(eq, "a"),
                s(eq, "rel"),
                s(eq, "b")
            ));
        }
    }
    let changed = !added.is_empty() || !fixed.is_empty();
    let mut note = format!(
        "第{round}轮完善关系：新增 {} 条，修正 {} 条",
        added.len(),
        fixed.len()
    );
    if !added.is_empty() {
        note += &format!("（新增：{}）", added.join("；"));
    }
    if !fixed.is_empty() {
        note += &format!("（修正：{}）", fixed.join("；"));
    }
    if !delete_held.is_empty() {
        note += &format!(
            "；候选删除 {} 条保留未动（需人工确认）：{}",
            delete_held.len(),
            delete_held
                .iter()
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
                .join("、")
        );
    }
    if !changed {
        return (note, false, cast.clone());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("edges".into(), Value::Array(edges));
    (note, true, Value::Object(res))
}

/// 提取关系后的多轮完善：每轮「关系边 + 关系里的称呼」一起完善，新增/修正必须带原文依据；删除只记录不自动执行。
pub fn novel_cast_refine(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    rounds: usize,
) -> (bool, String) {
    novel_cast_refine_p(
        novel_root,
        style_root,
        name,
        port,
        model,
        rounds,
        &mut |_, _| {},
    )
}

/// 带进度回调的多轮完善（pc 0..1 表示这整个 refine 阶段的进度）。
pub fn novel_cast_refine_p(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    rounds: usize,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let book_text = novel_body_text(novel_root, name);
    let card_txt = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    let mut notes: Vec<String> = Vec::new();
    for r in 1..=rounds {
        let Some(cast) = load(style_root, &a) else {
            break;
        };
        let base_pc = if rounds > 0 {
            (r - 1) as f64 / rounds as f64
        } else {
            0.0
        };
        progress(&format!("第 {}/{} 轮：正在完善关系边…", r, rounds), base_pc);
        let calls_before = serde_json::to_string(
            &arr(&cast, "edges")
                .iter()
                .map(|e| (str_arr(e, "aa"), str_arr(e, "ba")))
                .collect::<Vec<_>>(),
        )
        .unwrap_or_default();
        let (note, changed, mut c2) =
            refine_relations_round(&cast, &book_text, &card_txt, r, port, model);
        let mut rnote = note;
        if changed {
            // 多轮修正后再过一遍关系词/排行收口，避免把已经对齐的伯侄又改回叔侄
            let mut ef = arr(&c2, "edges").to_vec();
            let mut sexmap: HashMap<String, String> = HashMap::new();
            for p in arr(&c2, "people") {
                let nm = s(p, "name");
                let sx = s(p, "sex");
                if !nm.is_empty() && (sx == "男" || sx == "女") {
                    sexmap.insert(nm, sx);
                }
            }
            let fw = fix_relation_words(&mut ef, &sexmap);
            let ages = cast_age_map(&c2);
            let fr = fix_rank_and_dup_sex(&mut ef, &ages, &sexmap);
            let fanc = fix_ancestor_roles_by_age(&mut ef, &ages);
            c2["edges"] = json!(ef);
            if !fw.is_empty() || !fr.is_empty() || !fanc.is_empty() {
                rnote += &format!("；收口：{}", [fw, fr, fanc].concat().join("；"));
            }
            let (sg, cleaned) = sanitize_relation_gender(&c2);
            c2 = cleaned;
            if !sg.is_empty() {
                rnote += &format!("；关系性别/方向修正：{}", sg.join("；"));
            }
            canon_edge_endpoints(&mut c2);
            let _ = save(style_root, &a, &c2);
        }
        // 同一轮里把「关系里的称呼」也完善（模型看原文补，带依据/角色/归属校验）
        progress(
            &format!("第 {}/{} 轮：正在完善关系里的称呼…", r, rounds),
            base_pc + 0.55 / rounds.max(1) as f64,
        );
        let (_, cmsg) = novel_cast_fill_calls(novel_root, style_root, name, port, model);
        let calls_after = load(style_root, &a)
            .map(|c| {
                serde_json::to_string(
                    &arr(&c, "edges")
                        .iter()
                        .map(|e| (str_arr(e, "aa"), str_arr(e, "ba")))
                        .collect::<Vec<_>>(),
                )
                .unwrap_or_default()
            })
            .unwrap_or_default();
        let calls_changed = calls_after != calls_before;
        if calls_changed && !cmsg.is_empty() {
            rnote += &format!("；称呼：{cmsg}");
        }
        notes.push(rnote);
        progress(
            &format!("第 {}/{} 轮完善完成", r, rounds),
            (r as f64 / rounds.max(1) as f64).min(1.0),
        );
        if !changed && !calls_changed {
            break;
        }
    }
    (true, notes.join("；"))
}

pub(super) const CALL_INFER_Q: &str = concat!(
    "下面是一个小说的完整人物表、关系表（带编号）和原文。\n\
任务：根据人物表（名字、性别、年龄/辈分、身份、别称）和关系表、原文，给关系表里**空着的称呼栏**推理出合理称呼。\n\
规则：\n\
1. 只填标了「（空）」的那一栏；已经有称呼的不要动、不要重复输出；不要新增/删除人物或关系。\n\
2. 年龄用来判断辈分：长辈/晚辈/平辈的称呼必须符合年龄、性别和关系；不确定就留空，不要硬编。\n\
3. 只收真的当称呼用的词：可用原文里出现过的叫法，或按关系/辈分可确定的称呼（爸、妈、爷爷、奶奶、外公、外婆、大伯、大娘、叔叔、阿姨、哥哥、姐姐、弟弟、妹妹、老公、老婆、嫂子、闺女等），或人物表里已有的小名/别称（明仔、强子、丫头、浩浩、小雅等）。\n\
4. 不要填姓名全名本人；",
    narration_call_rule!(),
    "\n\
5. 严禁把职场/社会头衔当亲属间称呼：夫妻/父母子女/亲戚之间不要填「王老师/周厂长/陈医生/陈主任/赵总/林护士/周经理/周工」这类头衔，除非原文明确写出对方就是这么叫的；拿不准就留空。\n\
6. 晚辈对父母/祖辈必须用亲属称呼（爸/妈/爷爷/奶奶/外公/外婆等），不要让小孩/晚辈叫长辈外号或小名；长辈对晚辈可以用小名/别称。\n\
7. 每边最多2个，用、隔开；没有把握就写 []；每条给一句依据（原文或人物表推理）。\n\
只输出 JSON，第一个字符就得是 {：{\"补\":[{\"号\":1,\"甲叫乙\":[\"\"],\"乙叫甲\":[\"\"],\"依据\":\"\"}]}；没有空位就 {\"补\":[]}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【关系表】\n__EDGES__\n\n【原文】\n__TEXT__"
);

/// 手动按钮「补全空称呼」：完整人物表（含年龄/辈分）+ 现有关系 + 原文 → 本地模型推理空称呼，只填空白。
pub fn novel_cast_infer_calls(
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
    let Some(mut cast) = load(style_root, &a) else {
        return (false, format!("《{name}》还没有人物表"));
    };
    let book_text = novel_body_text(novel_root, name);
    if book_text.trim().is_empty() {
        return (false, format!("《{name}》还没有正文"));
    }
    let mut people_desc: Vec<String> = Vec::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut person_names: HashSet<String> = HashSet::new();
    for p in arr(&cast, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        person_names.insert(nm.clone());
        let als = str_arr(p, "aliases");
        let mut all = vec![nm.clone()];
        for al in &als {
            if !al.trim().is_empty() {
                all.push(al.trim().to_string());
            }
        }
        names_of.insert(nm.clone(), all);
        people_desc.push(format!(
            "{}｜性别：{}｜年龄：{}｜身份：{}｜别称：{}",
            nm,
            if s(p, "sex").is_empty() {
                "（未填）".to_string()
            } else {
                s(p, "sex")
            },
            if s(p, "age").is_empty() {
                "（未填）".to_string()
            } else {
                s(p, "age")
            },
            if str_arr(p, "kinds").is_empty() {
                "（未填）".to_string()
            } else {
                str_arr(p, "kinds").join("、")
            },
            if als.is_empty() {
                "（无）".to_string()
            } else {
                als.join("、")
            }
        ));
    }
    if people_desc.is_empty() {
        return (false, "人物表是空的".to_string());
    }
    let mut edges = arr(&cast, "edges").to_vec();
    // QCK-296：补全称呼入口守卫——存量的无背书叙述身份词先摘掉（摘除也算改动，要落盘）
    let mut gnotes: Vec<String> = Vec::new();
    for e in edges.iter_mut() {
        gnotes.extend(guard_edge_role_calls(e));
    }
    let todo: Vec<usize> = edges
        .iter()
        .enumerate()
        .filter(|(_, e)| str_arr(e, "aa").is_empty() || str_arr(e, "ba").is_empty())
        .map(|(i, _)| i)
        .collect();
    if todo.is_empty() {
        if !gnotes.is_empty() {
            cast["edges"] = json!(edges);
            canon_edge_endpoints(&mut cast);
            let _ = save(style_root, &a, &cast);
            return (
                true,
                format!(
                    "关系表里的称呼都已经填满了；顺手摘掉称呼栏叙述身份词 {} 个（{}）",
                    gnotes.len(),
                    gnotes
                        .iter()
                        .take(5)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("；")
                ),
            );
        }
        return (true, "关系表里的称呼都已经填满了，没有空位要补".to_string());
    }
    let text: String = if book_text.chars().count() > 12000 {
        book_text.chars().take(12000).collect()
    } else {
        book_text.clone()
    };
    let opts = novel::ChatOpts {
        think: Some(false),
        remote_think: Some(true),
        ..Default::default()
    };
    let mut filled = 0usize;
    let mut notes: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let chunks: Vec<&[usize]> = todo.chunks(8).collect();
    for (ci, chunk) in chunks.iter().enumerate() {
        progress(
            &format!(
                "正在推理空称呼：第 {}/{} 批（{} 条关系）…",
                ci + 1,
                chunks.len(),
                chunk.len()
            ),
            0.05 + 0.9 * ci as f64 / chunks.len().max(1) as f64,
        );
        let lines: Vec<String> = chunk
            .iter()
            .map(|&i| {
                let e = &edges[i];
                let aa = str_arr(e, "aa");
                let ba = str_arr(e, "ba");
                format!(
                    "{}. {}({})-{}-{}({})｜甲叫乙：{}｜乙叫甲：{}",
                    i + 1,
                    s(e, "a"),
                    s(e, "ar"),
                    s(e, "rel"),
                    s(e, "b"),
                    s(e, "br"),
                    if aa.is_empty() {
                        "（空）".to_string()
                    } else {
                        aa.join("、")
                    },
                    if ba.is_empty() {
                        "（空）".to_string()
                    } else {
                        ba.join("、")
                    }
                )
            })
            .collect();
        let q = CALL_INFER_Q
            .replace("__PEOPLE__", &people_desc.join("\n"))
            .replace("__EDGES__", &lines.join("\n"))
            .replace("__TEXT__", &text);
        let max_tok = (1000 + chunk.len() as u64 * 160).min(8192);
        let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, max_tok, 0.1, model, opts) else {
            skipped.push(format!("第{}批模型调用失败", ci + 1));
            continue;
        };
        if r.think_only || r.text.trim().is_empty() {
            skipped.push(format!("第{}批模型空输出", ci + 1));
            continue;
        }
        let d = parse_loose_json_obj(r.text.trim());
        if !d.is_object() {
            skipped.push(format!("第{}批模型没吐出 JSON", ci + 1));
            continue;
        }
        for it in d
            .get("补")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
        {
            let k = it
                .get("号")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok()))
                })
                .unwrap_or(0);
            if k < 1 || k as usize > edges.len() {
                continue;
            }
            let idx = (k - 1) as usize;
            if !chunk.contains(&idx) {
                continue;
            }
            let a_nm = s(&edges[idx], "a");
            let b_nm = s(&edges[idx], "b");
            let basis = s(&it, "依据").trim().to_string();
            for (key, field, target, target_role, caller_role) in [
                (
                    "甲叫乙",
                    "aa",
                    b_nm.clone(),
                    s(&edges[idx], "br"),
                    s(&edges[idx], "ar"),
                ),
                (
                    "乙叫甲",
                    "ba",
                    a_nm.clone(),
                    s(&edges[idx], "ar"),
                    s(&edges[idx], "br"),
                ),
            ] {
                if !str_arr(&edges[idx], field).is_empty() {
                    continue;
                }
                let target_aliases = names_of.get(&target).cloned().unwrap_or_default();
                let mut got: Vec<String> = Vec::new();
                for t in _patch_list(it.get(key).unwrap_or(&Value::Null)) {
                    let t = cast_short(&t, 12);
                    if t.is_empty() || t.chars().count() > 8 || t == "-" || t == "无" {
                        continue;
                    }
                    if person_names.contains(&t) || is_narration_role_word(&t) {
                        continue;
                    }
                    let is_title = t.contains("老师")
                        || t.contains("厂长")
                        || t.contains("经理")
                        || t.contains("医生")
                        || t.contains("主任")
                        || t.contains("护士")
                        || t.ends_with('总')
                        || t.ends_with('工');
                    if is_title {
                        continue;
                    }
                    let is_kin = is_relation_call_word(&t);
                    let target_is_anc = [
                        "父亲",
                        "母亲",
                        "爸爸",
                        "妈妈",
                        "祖父",
                        "祖母",
                        "爷爷",
                        "奶奶",
                        "外公",
                        "外婆",
                        "外祖父",
                        "外祖母",
                    ]
                    .iter()
                    .any(|x| target_role.contains(x));
                    let caller_is_child = [
                        "儿子",
                        "女儿",
                        "孙子",
                        "孙女",
                        "外孙",
                        "外孙女",
                        "侄子",
                        "侄女",
                    ]
                    .iter()
                    .any(|x| caller_role.contains(x));
                    if !is_kin && target_is_anc && caller_is_child {
                        continue;
                    }
                    if is_kin {
                        if !kin_call_fits(&t, &target_role, &target_aliases.join("｜")) {
                            continue;
                        }
                    } else {
                        let owns = target_aliases
                            .iter()
                            .any(|x| x == &t || x.contains(&t) || t.contains(x));
                        if !owns {
                            continue;
                        }
                    }
                    if !got.contains(&t) {
                        got.push(t);
                    }
                    if got.len() >= 2 {
                        break;
                    }
                }
                if !got.is_empty() {
                    edges[idx][field] = json!(got);
                    filled += 1;
                    notes.push(format!(
                        "{}→{}「{}」",
                        if field == "aa" {
                            a_nm.clone()
                        } else {
                            b_nm.clone()
                        },
                        if field == "aa" {
                            b_nm.clone()
                        } else {
                            a_nm.clone()
                        },
                        str_arr(&edges[idx], field).join("、")
                    ));
                }
            }
            let _ = basis;
        }
    }
    if filled > 0 || !gnotes.is_empty() {
        cast["edges"] = json!(edges);
        canon_edge_endpoints(&mut cast);
        let _ = save(style_root, &a, &cast);
    }
    let mut msg = if filled > 0 {
        format!(
            "补全空称呼：补了 {} 个空位（{}）",
            filled,
            notes
                .iter()
                .take(12)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        )
    } else {
        "补全空称呼：没有补出新的称呼".to_string()
    };
    if !skipped.is_empty() {
        msg += &format!(
            "；跳过 {} 批（{}）",
            skipped.len(),
            skipped
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        );
    }
    if !gnotes.is_empty() {
        msg += &format!(
            "；摘掉称呼栏叙述身份词 {} 个（{}）",
            gnotes.len(),
            gnotes
                .iter()
                .take(5)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        );
    }
    progress("人物表：称呼已保存", 1.0);
    (true, msg)
}
