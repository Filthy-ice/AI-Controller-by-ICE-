//! cast::refine
use super::*;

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

/// QCK-331 修正单：叙事角色材料截断（纯函数，对齐 relation_audit 的 60000 字口径）——
/// ≤60000 字全量；超 60000 字取首部 40000 字＋分隔行＋尾部 20000 字拼接（首尾都有＝视角人物
/// 出场与终局冲突都进得了材料，比纯头部截断更贴「叙事角色」判定需要全书视角的口径）。
pub(super) fn clip_roles_book_text(book_text: &str) -> String {
    const LIMIT: usize = 60_000;
    const HEAD: usize = 40_000;
    const TAIL: usize = 20_000;
    let chars: Vec<char> = book_text.chars().collect();
    if chars.len() <= LIMIT {
        return book_text.to_string();
    }
    let head: String = chars[..HEAD].iter().collect();
    let tail: String = chars[chars.len() - TAIL..].iter().collect();
    format!("{head}\n……【中间略】……\n{tail}")
}

// ---------------------------------------------------------------- QCK-331 叙事角色推理回填

/// QCK-333 推理挂点高内聚拆分的 mode：
/// Roles＝只推 nrole（强制视为无势力表，不回填 important、不 save 势力表）；
/// Facs＝只补主要势力 important 空缺（不跑 apply_role_lines、不 save 人物表；势力表空时早退不调模型）；
/// Both＝现状全量（手动按钮/开书探测/全跑路收尾）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum RoleInferMode {
    Roles,
    Facs,
    Both,
}

pub(super) const ROLE_INFER_Q: &str = concat!(
    "下面是一部小说的完整人物表、（可能还有）势力表和一份材料（全书正文节选；新书没有正文时是续写蓝图＋作者构想＋必须遵守）。\n",
    "任务：按叙事视角判定每个人物对「读者」而言的叙事角色，并（给了势力表时）标出主要势力。注意：这不是故事内身份（掌柜、修士那种），而是叙事地位。\n",
    "判定口径（九词，只许用这些词）：\n",
    "- 男主：男性核心主角（叙事视角主要跟随、或贯穿全书主线成长线的男性人物）；\n",
    "- 女主：女性核心主角（主线核心女性人物；多女主文可以有多人，男主同理可多人）；\n",
    "- 主角：性别化lead称谓不适用时的核心主角（中性视角/群像/双视角并列）；\n",
    "- 重要配角：主角阵营或主线重戏份配角；\n",
    "- 配角：有戏份但未到重要的辅线/中立配角；\n",
    "- 重要反派：主线对立面核心；\n",
    "- 反派：对立阵营戏份较多但非主线大反派；\n",
    "- 灰度：立场中立或两营摇摆、道德灰度但叙事重要（仲裁者/第三方头面/反英雄）；\n",
    "- 路人：有名有句但戏份可忽略。\n",
    "优先规则：核心主角性别明确时选男主/女主、不选主角；已判男主/女主的人不要再标主角。\n",
    "规则：人名必须逐字用人物表里的标准名；每人至多一行；只标你能按材料坐实的，拿不准或戏份少的人物不要输出这一行；不要解释、不要输出别的段落标题。\n",
    "输出格式（每行一条，竖线分隔，依据不超过30字）：\n",
    "人名|角色|依据\n",
    "__FAC_RULE__\n\n",
    "【人物表】\n__PEOPLE__\n__FACTS__\n【材料】\n__TEXT__"
);

pub(super) const FAC_RULE_TXT: &str = "判定完人物后另起一段输出势力判定：先单独一行写【势力】，然后每行「势力名|主要|不超过30字依据」。势力名必须逐字用势力表里的标准名；「主要」＝这本书的主舞台或核心冲突所在势力；不重要或拿不准的势力不要输出。";

/// QCK-333 提示词组装纯函数（自 novel_cast_infer_roles 内联逻辑原样搬出，ROLE_INFER_Q 常量文本零改动）：
/// Roles 强制势力段置空（等价现有"无势力表"路径）；Facs/Both 按 fac_desc 实际空否。
pub(super) fn build_role_infer_q(
    people_desc: &[String],
    fac_desc: &[String],
    text: &str,
    mode: RoleInferMode,
) -> String {
    let has_facs = match mode {
        RoleInferMode::Roles => false,
        _ => !fac_desc.is_empty(),
    };
    ROLE_INFER_Q
        .replace("__FAC_RULE__", if has_facs { FAC_RULE_TXT } else { "" })
        .replace("__PEOPLE__", &people_desc.join("\n"))
        .replace(
            "__FACTS__",
            &if has_facs {
                format!("\n【势力表】\n{}", fac_desc.join("\n"))
            } else {
                String::new()
            },
        )
        .replace("__TEXT__", text)
}

/// 逐行竖线输出解析（纯函数）：返回（人物回填 [标准名,角色,依据]，人物段丢弃说明，主要势力标准名，势力段丢弃说明）。
/// 别称归一对不上→丢弃；角色越界→丢弃；人名单独出现多次→取第一条。
pub(super) fn parse_role_lines(
    out: &str,
    person_lookup: &HashMap<String, String>,
    fac_lookup: &HashMap<String, String>,
) -> (
    Vec<(String, String, String)>,
    Vec<String>,
    Vec<String>,
    Vec<String>,
) {
    let mut got: Vec<(String, String, String)> = Vec::new();
    let mut got_fac: Vec<String> = Vec::new();
    let mut rej: Vec<String> = Vec::new();
    let mut rej_fac: Vec<String> = Vec::new();
    let mut in_fac = false;
    let mut seen: HashSet<String> = HashSet::new();
    let mut seen_fac: HashSet<String> = HashSet::new();
    for raw in out.lines() {
        let line = raw
            .replace('｜', "|")
            .trim()
            .trim_start_matches(['-', '*', '·', '•'])
            .trim()
            .to_string();
        if line.is_empty() {
            continue;
        }
        // 去掉行首机械编号（1. 3、）
        let line = strip_line_no(&line);
        if line.contains("【势力】") {
            in_fac = true;
            continue;
        }
        let parts: Vec<&str> = line.split('|').map(|x| x.trim()).collect();
        if parts.len() < 2 || parts[0].is_empty() {
            continue; // 非数据行（标题/空谈）静默跳过，不算丢弃
        }
        let basis = parts.get(2).copied().unwrap_or("").to_string();
        if in_fac {
            let nm = cast_short(parts[0], 20);
            let Some(std) = fac_lookup.get(&nm).cloned().or_else(|| {
                parts[0]
                    .chars()
                    .next()
                    .and_then(|_| fac_lookup.get(parts[0]).cloned())
            }) else {
                rej_fac.push(format!("势力「{nm}」不在表内"));
                continue;
            };
            if parts[1] != "主要" {
                rej_fac.push(format!("势力「{nm}」判定词「{}」不是「主要」", parts[1]));
                continue;
            }
            if seen_fac.insert(std.clone()) {
                got_fac.push(std);
            }
            continue;
        }
        let nm = cast_short(parts[0], 12);
        let Some(std) = person_lookup
            .get(&nm)
            .cloned()
            .or_else(|| person_lookup.get(parts[0]).cloned())
        else {
            rej.push(format!("「{nm}」不在人物表（含别称归一）"));
            continue;
        };
        let role = norm_nrole(parts[1]);
        if role.is_empty() {
            rej.push(format!("「{nm}」角色「{}」越界词表", parts[1]));
            continue;
        }
        if !seen.insert(std.clone()) {
            rej.push(format!("「{std}」重复行，取第一条"));
            continue;
        }
        got.push((std, role.to_string(), basis));
    }
    (got, rej, got_fac, rej_fac)
}

fn strip_line_no(s: &str) -> String {
    // 只去行首「数字.」「数字、」「数字) 」机械编号，正文里没这种开头
    let mut it = s.char_indices();
    let mut digits = 0usize;
    for (i, c) in it.by_ref() {
        if c.is_ascii_digit() {
            digits += 1;
            let _ = i;
        } else {
            if digits > 0 && (c == '.' || c == '、' || c == ')') {
                return s[i + c.len_utf8()..].trim_start().to_string();
            }
            break;
        }
    }
    s.to_string()
}

/// 回填应用（纯函数）：manual 行跳过不覆盖；返回（回填人数、跳过数、说明）。
pub(super) fn apply_role_lines(
    people: &mut [Value],
    manual: &HashSet<String>,
    got: &[(String, String, String)],
) -> (usize, usize, Vec<String>) {
    let mut filled = 0usize;
    let mut skipped = 0usize;
    let mut notes: Vec<String> = Vec::new();
    for (std, role, basis) in got {
        if manual.contains(std) {
            skipped += 1;
            continue;
        }
        let Some(p) = people.iter_mut().find(|x| {
            let n = s(x, "name").trim().to_string();
            &n == std || cast_short(&n, 12) == *std
        }) else {
            continue;
        };
        p["nrole"] = json!(role);
        filled += 1;
        notes.push(if basis.is_empty() {
            format!("{std}→{role}")
        } else {
            format!("{std}→{role}（{basis}）")
        });
    }
    (filled, skipped, notes)
}

/// QCK-333 important 补缺纯函数（自 novel_cast_infer_roles 内联逻辑原样搬出）：
/// 只填空缺——用户手动置过的 important（true 或显式 false）都不覆盖；got_fac 里表外名跳过。返回标上的个数。
pub(super) fn apply_fac_important(rows: &mut Vec<Value>, got_fac: &[String]) -> usize {
    let mut fac_filled = 0usize;
    for std in got_fac {
        let Some(f) = rows
            .iter_mut()
            .find(|x| s(x, "name").trim() == std.as_str())
        else {
            continue;
        };
        // 用户手动置过的 important（true 或显式 false）保留，模型只填空缺
        if f.get("important").map(Value::is_null).unwrap_or(true) {
            f["important"] = json!(true);
            fac_filled += 1;
        }
    }
    fac_filled
}

/// 手动按钮「重推叙事角色」/导入链自动轮：人物表＋正文（无正文退化蓝图＋作者构想＋必须遵守）
/// → 模型按叙事视角逐行输出「人名|角色|依据」＋势力段「势力名|主要|依据」，机械回填。
/// nrole_manual=true 的行与用户手动置过的 important 一律不覆盖（模型只填空缺）。
/// QCK-333 mode：Roles＝只回填 nrole；Facs＝只补 important 空缺（势力表空早退不调模型）；Both＝现状全量。
pub fn novel_cast_infer_roles(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
    mode: RoleInferMode,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (false, format!("《{name}》还没有人物表"));
    };
    let mut people_desc: Vec<String> = Vec::new();
    let mut person_lookup: HashMap<String, String> = HashMap::new();
    let mut manual: HashSet<String> = HashSet::new();
    for p in arr(&cast, "people") {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        let std = cast_short(&nm, 12);
        person_lookup.insert(std.clone(), std.clone());
        person_lookup
            .entry(nm.clone())
            .or_insert_with(|| std.clone());
        if p.get("nrole_manual")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            manual.insert(std.clone());
        }
        let als = str_arr(p, "aliases");
        for al in &als {
            let al = al.trim().to_string();
            if !al.is_empty() {
                person_lookup
                    .entry(al.clone())
                    .or_insert_with(|| std.clone());
                person_lookup
                    .entry(cast_short(&al, 12))
                    .or_insert_with(|| std.clone());
            }
        }
        people_desc.push(format!(
            "{}｜性别：{}｜年龄：{}｜身份：{}｜别称：{}",
            std,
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
    let cast_fn = cast_file(style_root, &a);
    // QCK-333：Roles 跳过势力表加载（fac_desc/fac_lookup 恒空＝强制视为现有"无势力表"路径）。
    let mut facs = if mode == RoleInferMode::Roles {
        json!({ "factions": [] })
    } else {
        faction_load(&cast_fn).0
    };
    let fac_rows = arr(&facs, "factions").to_vec();
    let mut fac_lookup: HashMap<String, String> = HashMap::new();
    let mut fac_desc: Vec<String> = Vec::new();
    for f in &fac_rows {
        let nm = s(f, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        fac_lookup.insert(nm.clone(), nm.clone());
        for al in str_arr(f, "aliases") {
            if !al.is_empty() {
                fac_lookup.entry(al.clone()).or_insert_with(|| nm.clone());
            }
        }
        fac_desc.push(format!(
            "{}（类型：{}；别称：{}）",
            nm,
            if s(f, "type").is_empty() {
                "？".to_string()
            } else {
                s(f, "type")
            },
            if str_arr(f, "aliases").is_empty() {
                "无".to_string()
            } else {
                str_arr(f, "aliases").join("、")
            }
        ));
    }
    // QCK-333：Facs 模式下势力表为空没有可补的对象——模型调用前早退（早退先于 chat，无服务端口亦可测）。
    if mode == RoleInferMode::Facs && fac_desc.is_empty() {
        return (true, "主要势力：没有势力表，跳过".into());
    }
    // 材料：有正文用正文；无正文退化 续写蓝图＋作者构想＋必须遵守；全空 fail。
    let mut book_text = novel_body_text(novel_root, name);
    if book_text.trim().is_empty() {
        let book = novel::book_dir(novel_root, name);
        let mut parts: Vec<String> = Vec::new();
        let bp = novel::read(&book.join("续写蓝图.md"));
        if !bp.trim().is_empty() {
            parts.push(format!("【续写蓝图】\n{}", bp.trim()));
        }
        let idea = novel::meta(novel_root, name)
            .get("idea")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if !idea.is_empty() {
            parts.push(format!("【作者构想】\n{idea}"));
        }
        let req = novel::read(&book.join(novel::NOVEL_REQUIREMENTS_FILE));
        if !req.trim().is_empty() {
            parts.push(format!("【必须遵守】\n{}", req.trim()));
        }
        book_text = parts.join("\n\n");
    }
    if book_text.trim().is_empty() {
        return (false, "没有可推理的材料".to_string());
    }
    let text = clip_roles_book_text(&book_text);
    let q = build_role_infer_q(&people_desc, &fac_desc, &text, mode);
    // QCK-333 文案分流：Roles「叙事角色：…」Facs「主要势力：…」Both 现状不动。
    match mode {
        RoleInferMode::Roles => progress("叙事角色：正在按叙事视角推理人物角色…", 0.2),
        RoleInferMode::Facs => progress("主要势力：正在推理…", 0.2),
        RoleInferMode::Both => progress("叙事角色：正在按叙事视角推理人物角色与主要势力…", 0.2),
    }
    let opts = novel::ChatOpts {
        think: Some(false),
        remote_think: Some(true),
        ..Default::default()
    };
    let max_tok = (1000 + people_desc.len() as u64 * 60).min(8192);
    let (fail_tag, fail_obj) = if mode == RoleInferMode::Facs {
        ("主要势力", "势力表")
    } else {
        ("叙事角色", "人物表")
    };
    let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, max_tok, 0.1, model, opts) else {
        return (
            false,
            format!("{fail_tag}推理：模型调用失败，{fail_obj}未动"),
        );
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!("{fail_tag}推理：模型没输出可解析的行，{fail_obj}未动"),
        );
    }
    let (got, rej, got_fac, rej_fac) = parse_role_lines(&r.text, &person_lookup, &fac_lookup);
    // QCK-333：Facs 不碰 nrole（不跑 apply_role_lines、不 save 人物表）；Roles 不回填 important。
    let (filled, skipped, notes, people_v) = if mode == RoleInferMode::Facs {
        (0usize, 0usize, Vec::new(), Vec::new())
    } else {
        let mut pv = arr(&cast, "people").to_vec();
        let (f, k, n) = apply_role_lines(&mut pv, &manual, &got);
        (f, k, n, pv)
    };
    let mut fac_filled = 0usize;
    if mode != RoleInferMode::Roles && !got_fac.is_empty() {
        let mut rows = fac_rows.clone();
        fac_filled = apply_fac_important(&mut rows, &got_fac);
        if fac_filled > 0 {
            facs["factions"] = json!(rows);
        }
    }
    if filled > 0 {
        cast["people"] = json!(people_v);
        let _ = save(style_root, &a, &cast);
    }
    if fac_filled > 0 {
        let _ = faction_save(&cast_fn, &facs);
    }
    if !rej.is_empty() || !rej_fac.is_empty() {
        let mut d: Vec<String> = rej.iter().take(5).cloned().collect();
        d.extend(rej_fac.iter().take(3).cloned());
        novel::act_log(
            "小说工坊",
            &format!(
                "《{name}》叙事角色推理：丢弃 {} 行（{}）",
                rej.len() + rej_fac.len(),
                d.join("；")
            ),
        );
    }
    let notes_txt = if notes.is_empty() {
        "无".to_string()
    } else {
        notes
            .iter()
            .take(10)
            .cloned()
            .collect::<Vec<_>>()
            .join("；")
    };
    match mode {
        RoleInferMode::Facs => progress("势力表：主要势力已保存", 1.0),
        _ => progress("人物表：叙事角色已保存", 1.0),
    }
    let mut msg = match mode {
        RoleInferMode::Roles => format!("叙事角色：标了 {filled} 人（{notes_txt}）"),
        RoleInferMode::Facs => format!("主要势力：标了 {fac_filled} 个"),
        RoleInferMode::Both => {
            format!("叙事角色：标了 {filled} 人；主要势力 {fac_filled} 个（{notes_txt}）")
        }
    };
    if skipped > 0 {
        msg += &format!("；手动改过的 {skipped} 行未覆盖");
    }
    if !rej.is_empty() || !rej_fac.is_empty() {
        msg += &format!(
            "；丢弃 {} 行（对不上表名或越界词表，详见操作日志）",
            rej.len() + rej_fac.len()
        );
    }
    let nothing = match mode {
        RoleInferMode::Roles => filled == 0 && skipped == 0,
        RoleInferMode::Facs => fac_filled == 0,
        RoleInferMode::Both => filled == 0 && fac_filled == 0 && skipped == 0,
    };
    if nothing {
        let tail = if mode == RoleInferMode::Facs {
            "模型没标出任何能坐实的主要势力"
        } else {
            "模型没判出任何能坐实的叙事角色"
        };
        return (false, format!("{msg}；{tail}"));
    }
    (true, msg)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn look() -> HashMap<String, String> {
        let mut m = HashMap::new();
        m.insert("人物甲".to_string(), "人物甲".to_string());
        m.insert("甲哥".to_string(), "人物甲".to_string());
        m.insert("人物乙".to_string(), "人物乙".to_string());
        m
    }

    fn flook() -> HashMap<String, String> {
        let mut m = HashMap::new();
        m.insert("势力甲".to_string(), "势力甲".to_string());
        m.insert("老甲门".to_string(), "势力甲".to_string());
        m
    }

    #[test]
    fn 竖线行解析_合法回填与别称归一与越界丢弃() {
        let out = "人物甲|男主|视角人物全程跟随\n甲哥|女主|误\n人物乙|大反派|主线对立面\n路人|男主|表外\n- 人物乙|主角|主线女性\n人物乙|女主|重复行\n\n【势力】\n老甲门|主要|主舞台\n势力乙|主要|表外";
        let (got, rej, fac, rejf) = parse_role_lines(out, &look(), &flook());
        assert_eq!(
            got,
            vec![
                (
                    "人物甲".to_string(),
                    "男主".to_string(),
                    "视角人物全程跟随".to_string()
                ),
                (
                    "人物乙".to_string(),
                    "主角".to_string(),
                    "主线女性".to_string()
                ),
            ]
        );
        assert!(rej.iter().any(|x| x.contains("越界")), "{rej:?}"); // 大反派不在九词表
        assert!(rej.iter().any(|x| x.contains("路人")), "{rej:?}"); // 表外名
        assert!(rej.iter().any(|x| x.contains("重复")), "{rej:?}"); // 越界行不占首行名额，第二条合法行判重复
        assert_eq!(fac, vec!["势力甲".to_string()]); // 别称归一
        assert!(rejf.iter().any(|x| x.contains("势力乙")), "{rejf:?}");
    }

    #[test]
    fn 全角竖线与编号行照常解析() {
        let out = "1. 人物甲｜男主｜全书视角\n2、人物乙｜重要配角｜戏份重";
        let (got, rej, _, _) = parse_role_lines(out, &look(), &flook());
        assert_eq!(got.len(), 2, "{got:?} rej={rej:?}");
        assert_eq!(
            got[0],
            (
                "人物甲".to_string(),
                "男主".to_string(),
                "全书视角".to_string()
            )
        );
        assert_eq!(got[1].1, "重要配角");
    }

    #[test]
    fn manual_行跳过不覆盖() {
        let mut people = vec![
            json!({"name": "人物甲", "nrole": "重要配角"}),
            json!({"name": "人物乙"}),
        ];
        let manual: HashSet<String> = ["人物甲".to_string()].into_iter().collect();
        let got = vec![
            ("人物甲".to_string(), "男主".to_string(), "视角".to_string()),
            ("人物乙".to_string(), "女主".to_string(), "主线".to_string()),
        ];
        let (filled, skipped, notes) = apply_role_lines(&mut people, &manual, &got);
        assert_eq!((filled, skipped), (1, 1));
        assert_eq!(people[0]["nrole"], "重要配角", "manual 行不得被覆盖");
        assert_eq!(people[1]["nrole"], "女主");
        assert_eq!(notes.len(), 1);
    }

    #[test]
    fn 叙事角色九词表内原样且词表外归空() {
        // QCK-332：词表扩九词，norm_nrole 口径不变（精确匹配否则空）
        assert_eq!(
            NROLE_WORDS,
            [
                "男主",
                "女主",
                "主角",
                "重要配角",
                "配角",
                "重要反派",
                "反派",
                "灰度",
                "路人"
            ]
        );
        for w in NROLE_WORDS {
            assert_eq!(norm_nrole(w), w, "九词原样：{w}");
        }
        assert_eq!(norm_nrole(" 反派 "), "反派");
        assert_eq!(norm_nrole(" 灰度"), "灰度");
        assert_eq!(norm_nrole("路人 "), "路人");
        assert_eq!(norm_nrole(""), "");
        assert_eq!(norm_nrole("男主角"), "");
        assert_eq!(norm_nrole("大反派"), "");
    }

    /// QCK-332：模型路径纪律不变——parse_role_lines 对九词外输出丢弃＋越界说明。
    #[test]
    fn 模型词外自定义词照旧丢弃() {
        let out = "人物甲|白月光|自定义词\n人物乙|路人|有名有句";
        let (got, rej, _, _) = parse_role_lines(out, &look(), &flook());
        assert_eq!(got.len(), 1, "词外行不进回填：{got:?}");
        assert_eq!(
            got[0],
            (
                "人物乙".to_string(),
                "路人".to_string(),
                "有名有句".to_string()
            )
        );
        assert!(
            rej.iter()
                .any(|x| x.contains("白月光") && x.contains("越界")),
            "{rej:?}"
        );
    }

    /// QCK-331 修正单：材料截断纯函数——≤60000 字全量；超限＝首 40000＋拼接行＋尾 20000。
    #[test]
    fn 叙事角色材料截断口径() {
        let short = "甲".repeat(60_000);
        assert_eq!(clip_roles_book_text(&short), short, "60000 字整该全量");
        let big = "甲".repeat(70_000);
        let cut = clip_roles_book_text(&big);
        let chars: Vec<char> = cut.chars().collect();
        let head: String = chars[..40_000].iter().collect();
        assert_eq!(head, "甲".repeat(40_000), "首部 40000 字必须是原文头部");
        assert!(
            cut.ends_with(&"甲".repeat(20_000)),
            "尾部 20000 字必须是原文尾部"
        );
        assert!(cut.contains("\n……【中间略】……\n"), "拼接行必须在");
        assert_eq!(
            chars.len(),
            40_000 + "……【中间略】……".chars().count() + 20_000 + 2,
            "拼接后总字数＝头+分隔行+尾"
        );
        // 边界：60001 字即触发拼接
        let over = "乙".repeat(60_001);
        assert!(
            clip_roles_book_text(&over).contains("【中间略】"),
            "超 60000 一字也要拼接"
        );
    }

    /// QCK-333：提示词组装纯函数三 mode 分流——Roles 不带势力段与 FAC_RULE 句，Facs/Both 带（有势力表时）。
    #[test]
    fn 角色推理提示词三模式势力段分流() {
        let people =
            vec!["人物甲｜性别：男｜年龄：（未填）｜身份：（未填）｜别称：（无）".to_string()];
        let facs = vec!["势力甲（类型：门派；别称：老甲门）".to_string()];
        let r = build_role_infer_q(&people, &facs, "正文材料", RoleInferMode::Roles);
        assert!(
            !r.contains("【势力表】") && !r.contains("【势力】"),
            "Roles 强制视为无势力表，不许带势力段与 FAC_RULE 句：{r}"
        );
        assert!(r.contains("人物甲"), "人物表段照常：{r}");
        let f = build_role_infer_q(&people, &facs, "正文材料", RoleInferMode::Facs);
        assert!(
            f.contains("【势力表】") && f.contains("势力甲"),
            "Facs 带实际势力表段：{f}"
        );
        let b = build_role_infer_q(&people, &facs, "正文材料", RoleInferMode::Both);
        assert!(
            b.contains("【势力表】") && b.contains(FAC_RULE_TXT),
            "Both 带势力段＋FAC_RULE 句（现状）：{b}"
        );
        // 空势力表：Facs/Both 也走"无势力表"路径（现状行为）
        let e = build_role_infer_q(&people, &[], "正文材料", RoleInferMode::Both);
        assert!(
            !e.contains("【势力表】") && !e.contains("【势力】"),
            "空 fac_desc 时 Both 不带势力段：{e}"
        );
    }

    /// QCK-333：important 补缺纯函数——只填空缺，手动 true/false 均不覆盖，表外名跳过。
    #[test]
    fn 势力重要度补缺只填空缺不覆盖手动() {
        let mut rows = vec![
            json!({"name": "势力甲"}),
            json!({"name": "势力乙", "important": Value::Null}),
            json!({"name": "势力丙", "important": false}),
            json!({"name": "势力丁", "important": true}),
        ];
        let got = vec![
            "势力甲".to_string(),
            "势力乙".to_string(),
            "势力丙".to_string(),
            "势力丁".to_string(),
            "表外势力".to_string(),
        ];
        let n = apply_fac_important(&mut rows, &got);
        assert_eq!(n, 2, "只填空缺（缺键与显式 null）：{rows:?}");
        assert_eq!(rows[0]["important"], true, "缺 important 键应补 true");
        assert_eq!(rows[1]["important"], true, "显式 null 视作空缺应补");
        assert_eq!(rows[2]["important"], false, "手动置 false 不许覆盖");
        assert_eq!(rows[3]["important"], true, "手动置 true 原样保留");
    }

    /// QCK-333：Facs 模式＋空势力表——模型调用前早退 (true, 跳过说明)；port=1 无服务亦不触网。
    #[test]
    fn facs模式空势力表早退不调模型() {
        let d =
            std::env::temp_dir().join(format!("qck333-early-{}-{}", std::process::id(), line!()));
        let _ = std::fs::remove_dir_all(&d);
        let novel_root = d.join("novels");
        let style_root = d.join("style");
        let book = novel::book_dir(&novel_root, "测试书丁");
        std::fs::create_dir_all(&book).unwrap();
        std::fs::write(book.join("测试书丁.txt"), "第一章 测试正文").unwrap();
        let a = anchor(&novel_root, &style_root, "测试书丁").expect("anchor 应命中书目录");
        let cast = json!({"people": [{"name": "人物甲", "n": 1}], "edges": []});
        save(&style_root, &a, &cast).unwrap();
        let (ok, msg) = novel_cast_infer_roles(
            &novel_root,
            &style_root,
            "测试书丁",
            1,
            "test-model",
            RoleInferMode::Facs,
            &mut |_, _| {},
        );
        assert!(ok, "早退应算成功：{msg}");
        assert_eq!(msg, "主要势力：没有势力表，跳过");
        // 人物表未被动的旁证：早退先于材料读取与 chat，表文件原样在盘
        let back = load(&style_root, &a).expect("表应仍在");
        assert!(
            arr(&back, "people")
                .iter()
                .all(|p| p.get("nrole").is_none())
        );
        let _ = std::fs::remove_dir_all(&d);
    }
}
