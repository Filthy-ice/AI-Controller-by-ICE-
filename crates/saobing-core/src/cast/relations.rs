//! cast::relations
use super::*;

/// 按原文做「缺关系核对」：程序只挑出同一段里同时出现的候选人物对，是否有直接关系/是什么关系全交给模型判；
/// 结果必须有原文逐字依据、两人名都在依据句里、性别角色对得上，才并进人物表。
/// 按原文做「缺关系核对」：程序只挑出同一段里同时出现的候选人物对，是否有直接关系/是什么关系全交给模型判；
/// 结果必须有原文逐字依据、两人名都在依据句里、性别角色对得上，才并进人物表。
pub fn novel_cast_fill_relations(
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
    let ppl = arr(&cast, "people").to_vec();
    if ppl.is_empty() {
        return (true, String::new());
    }
    let mut sex_of: HashMap<String, String> = HashMap::new();
    let mut names_of: HashMap<String, Vec<String>> = HashMap::new();
    let mut people_desc: Vec<String> = Vec::new();
    let mut canon_list: Vec<String> = Vec::new();
    for p in &ppl {
        let nm = s(p, "name").trim().to_string();
        if nm.is_empty() {
            continue;
        }
        canon_list.push(nm.clone());
        let sx = s(p, "sex").trim().to_string();
        let als = str_arr(p, "aliases");
        if sx == "男" || sx == "女" {
            sex_of.entry(nm.clone()).or_insert_with(|| sx.clone());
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
        names_of.entry(nm.clone()).or_insert(all);
        let kinds = str_arr(p, "kinds").join("、");
        let age = s(p, "age");
        people_desc.push(format!(
            "{}（性别：{}；年龄：{}；身份：{}；别称：{}）",
            nm,
            if sx.is_empty() { "？" } else { &sx },
            if age.is_empty() { "？" } else { &age },
            if kinds.is_empty() { "？" } else { &kinds },
            if als.is_empty() {
                "无".to_string()
            } else {
                als.join("、")
            }
        ));
    }
    let mut pairs: HashSet<String> = HashSet::new();
    let mut edge_desc: Vec<String> = Vec::new();
    for e in arr(&cast, "edges") {
        let ea = s(e, "a");
        let eb = s(e, "b");
        if ea.is_empty() || eb.is_empty() {
            continue;
        }
        let pair = if ea <= eb {
            format!("{ea}|{eb}")
        } else {
            format!("{eb}|{ea}")
        };
        pairs.insert(pair);
        edge_desc.push(format!("{}-{}-{}", ea, s(e, "rel"), eb));
    }
    let app_in = |text: &str, nm: &str| -> bool { name_hits(text, nm, &names_of, &canon_list) };
    // 程序只做候选组装：同一段里同时提到两个已有表里的人 → 该对候选；是否有关系由模型判。
    let rel_kw = Regex::new(r"父|母|儿|女|妻|夫|哥|弟|姐|妹|爷|奶|伯|叔|姑|舅|姨|孙|嫂|媳|婿|表哥|表姐|堂|老师|同学|同事|朋友|结婚|生下|生下|生了|孩子|儿子|女儿").unwrap();
    let mut cand: Vec<(String, String, String)> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for para in book_text.split('\n') {
        let t = para.trim();
        if t.chars().count() < 4 {
            continue;
        }
        let mut here: Vec<String> = Vec::new();
        for nm in &canon_list {
            if !here.contains(nm) && app_in(t, nm) {
                here.push(nm.clone());
            }
        }
        if here.len() < 2 {
            continue;
        }
        let snippet: String = t.chars().take(360).collect();
        for i in 0..here.len() {
            for j in (i + 1)..here.len() {
                let (x, y) = (&here[i], &here[j]);
                let pair = if x <= y {
                    format!("{x}|{y}")
                } else {
                    format!("{y}|{x}")
                };
                if pairs.contains(&pair) || seen.contains(&pair) {
                    continue;
                }
                if !rel_kw.is_match(&snippet) {
                    continue;
                }
                seen.insert(pair);
                cand.push((x.clone(), y.clone(), snippet.clone()));
            }
        }
    }
    if cand.is_empty() {
        return (true, String::new());
    }
    if cand.len() > 120 {
        cand.truncate(120);
    }
    let cand_names: HashSet<String> = canon_list.iter().cloned().collect();
    let mut out: Vec<Value> = arr(&cast, "edges").to_vec();
    let mut added: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let mut nres = 0usize;
    let edges_txt = if edge_desc.is_empty() {
        "（无）".to_string()
    } else {
        edge_desc.join("\n")
    };
    let mut round_pairs = cand.clone();
    for _round in 0..2 {
        if round_pairs.is_empty() {
            break;
        }
        let mut next_unanswered: Vec<(String, String, String)> = Vec::new();
        for chunk in round_pairs.chunks(6) {
            let pairs_txt = chunk
                .iter()
                .enumerate()
                .map(|(i, (x, y, snip))| format!("{}. {} — {}｜原文：{}", i + 1, x, y, snip))
                .collect::<Vec<_>>()
                .join("\n");
            let q = format!(
                "（本批共 {} 对候选，结果里要有 {} 条）\n{}",
                chunk.len(),
                chunk.len(),
                REL_FILL_Q
                    .replace("__FNAME__", name)
                    .replace("__PEOPLE__", &people_desc.join("\n"))
                    .replace("__EDGES__", &edges_txt)
                    .replace("__PAIRS__", &pairs_txt)
            );
            let max_tok = (900 + chunk.len() as u64 * 160).min(3600) + novel::THINK_TOKENS;
            let opts = novel::ChatOpts {
                think: Some(true),
                remote_think: Some(true),
                ..Default::default()
            };
            let Ok(r) = novel::chat_opt(port, &q, novel::SYS_PROMPT, max_tok, 0.1, model, opts)
            else {
                skipped.push("模型调用失败".into());
                next_unanswered.extend(chunk.iter().cloned());
                continue;
            };
            if r.think_only || r.text.trim().is_empty() {
                skipped.push("模型空输出".into());
                next_unanswered.extend(chunk.iter().cloned());
                continue;
            }
            let d = parse_loose_json_obj(r.text.trim());
            if !d.is_object() {
                skipped.push("模型没吐出 JSON".into());
                next_unanswered.extend(chunk.iter().cloned());
                continue;
            }
            let results = d
                .get("结果")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            nres += results.len();
            let mut answered: HashSet<String> = HashSet::new();
            for item in &results {
                if !item.is_object() {
                    continue;
                }
                let an = s(item, "甲").trim().to_string();
                let bn = s(item, "乙").trim().to_string();
                let key = if an <= bn {
                    format!("{an}|{bn}")
                } else {
                    format!("{bn}|{an}")
                };
                if chunk.iter().any(|(x, y, _)| {
                    let ck = if x <= y {
                        format!("{x}|{y}")
                    } else {
                        format!("{y}|{x}")
                    };
                    ck == key
                }) {
                    answered.insert(key);
                }
            }
            for (x, y, _) in chunk {
                let ck = if x <= y {
                    format!("{x}|{y}")
                } else {
                    format!("{y}|{x}")
                };
                if !answered.contains(&ck) {
                    next_unanswered.push((x.clone(), y.clone(), "".to_string()));
                    if let Some(orig) = cand
                        .iter()
                        .find(|(ox, oy, _)| (ox == x && oy == y) || (ox == y && oy == x))
                    {
                        if let Some(pos) = next_unanswered.len().checked_sub(1) {
                            next_unanswered[pos] = orig.clone();
                        }
                    }
                }
            }
            for item in results {
                if !item.is_object() {
                    continue;
                }
                let has = match item.get("有") {
                    Some(Value::Bool(b)) => *b,
                    Some(Value::String(x)) => {
                        matches!(x.trim(), "是" | "true" | "有" | "有直接关系")
                    }
                    _ => false,
                };
                if !has {
                    continue;
                }
                let a_nm = s(&item, "甲").trim().to_string();
                let b_nm = s(&item, "乙").trim().to_string();
                if !cand_names.contains(&a_nm) || !cand_names.contains(&b_nm) || a_nm == b_nm {
                    skipped.push(format!("{a_nm}-{b_nm} 不在人物表里"));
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
                if !chunk
                    .iter()
                    .any(|(x, y, _)| (x == &a_nm && y == &b_nm) || (x == &b_nm && y == &a_nm))
                {
                    skipped.push(format!("{a_nm}-{b_nm} 不在候选对里"));
                    continue;
                }
                let rel: String = s(&item, "关系").trim().chars().take(6).collect();
                if rel.is_empty() {
                    skipped.push(format!("{a_nm}-{b_nm} 没写关系词"));
                    continue;
                }
                let ar0 = norm_cast_role(&s(&item, "甲是"));
                let br0 = norm_cast_role(&s(&item, "乙是"));
                let ar = if ar0 == a_nm || ar0 == b_nm {
                    String::new()
                } else {
                    ar0
                };
                let br = if br0 == a_nm || br0 == b_nm {
                    String::new()
                } else {
                    br0
                };
                if !relation_gender_ok(&a_nm, &b_nm, &ar, &br, &rel, &sex_of) {
                    skipped.push(format!("{a_nm}-{rel}-{b_nm} 性别/角色对不上"));
                    continue;
                }
                let quote = s(&item, "依据").trim().to_string();
                if quote.chars().count() < 4 || !_cast_cue_ok(&book_text, &quote) {
                    skipped.push(format!("{a_nm}-{rel}-{b_nm} 依据不是逐字原话"));
                    continue;
                }
                let snip_ok = chunk.iter().any(|(x, y, snip)| {
                    ((x == &a_nm && y == &b_nm) || (x == &b_nm && y == &a_nm))
                        && _cast_cue_ok(snip, &quote)
                });
                if !snip_ok {
                    skipped.push(format!("{a_nm}-{rel}-{b_nm} 依据不在候选原文段里"));
                    continue;
                }
                if !app_in(&quote, &a_nm) || !app_in(&quote, &b_nm) {
                    skipped.push(format!("{a_nm}-{rel}-{b_nm} 依据句里没有同时出现两个人"));
                    continue;
                }
                let aa: Vec<String> = clean_aa(&_patch_list(
                    &item.get("甲叫乙").cloned().unwrap_or(Value::Null),
                ))
                .into_iter()
                .filter(|t| book_text.contains(t.as_str()))
                .collect();
                out.push(json!({
                    "a": a_nm, "ar": ar, "rel": rel,
                    "b": b_nm, "br": br, "aa": aa, "ba": [],
                    "n": 1, "cues": [quote],
                    "layer": norm_layer(item.get("layer")),
                }));
                pairs.insert(pair);
                added.push(format!("{}-{}-{}", a_nm, rel, b_nm));
            }
        }
        round_pairs = next_unanswered;
    }
    let stat = format!("候选 {} 对/模型判了 {} 条", cand.len(), nres);
    if added.is_empty() {
        if skipped.is_empty() {
            return (true, format!("补关系：{stat}，没补出新关系"));
        }
        return (
            true,
            format!(
                "补关系：{stat}，{} 条没过校验（{}）",
                skipped.len(),
                skipped
                    .iter()
                    .take(3)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("；")
            ),
        );
    }
    cast["edges"] = json!(out);
    canon_edge_endpoints(&mut cast);
    let _ = save(style_root, &a, &cast);
    let mut note = format!("按原文补关系 {} 条（{}）", added.len(), added.join("；"));
    note += &format!("；{stat}");
    if !skipped.is_empty() {
        note += &format!(
            "；{} 条没过校验（{}）",
            skipped.len(),
            skipped
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        );
    }
    (true, note)
}

pub(super) const CALL_FILL_Q: &str = concat!(
    "你在补全小说《__FNAME__》人物关系表里的「甲称呼乙」（谁平时怎么叫谁）。\n\
下面给了【人物表】【关系表】【原文】。\n\
任务：找出原文里明确写到的、人物表里的人与人物表里的人之间互相怎么称呼，输出成称呼条目。\n\
硬规则：\n\
1. 称呼人、被称人只能是【人物表】里的标准名；原文用别称/代词时对到标准人。\n\
2. 只收原文里明确出现的称呼（如 明仔/强子/丫头/老陈/芳芳/大伯/大娘/表哥/外婆/爷爷/妈/爸/闺女 等），称呼词必须在「原文」引句里逐字出现；引句要逐字抄原文（4～40字）。\n\
3. 旁白/外人叫的职衔（周厂长/周工/周经理/陈医生/陈主任/赵总/林护士/王老师/小周/小林等）不算两人之间的称呼，不要收。\n\
3.1 「被称人」是被这个称呼指的那个人，不是说话的人：例「小陈对小晴说：丫头，叫外婆」里，外婆指的是赵姨，不是小陈；「小晴喊了一声外婆，赵姨答应」里称呼人是小晴、被称人是赵姨。被称人不在人物表里就不要收。\n\
3.2 ",
    narration_call_rule!(),
    "旁白叙述里出现的身份词不算有人这么喊。\n\
4. 每个称呼人只收他主动叫被称人的叫法；称呼人和被称人不能是同一个人；每人每对最多2个。对白里提到的名字/小名也算称呼（如「跟浩浩说一声」→ 小陈或小晴提张浩的小名浩浩）。\n\
5. 原文没直接写、猜的、推断的都不要。\n\
只输出 JSON，第一个字符就得是 {：{\"称呼\":[{\"称呼人\":\"\",\"被称人\":\"\",\"叫法\":[\"\"],\"原文\":\"\"}]}；没有就 {\"称呼\":[]}。不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【关系表】\n__EDGES__\n\n【原文】\n__TEXT__"
);

pub(super) fn kin_call_fits(term: &str, target_role: &str, target_extra: &str) -> bool {
    let t = term.trim();
    if t.is_empty() || target_extra.contains(t) {
        return true;
    }
    let allowed: &[&str] = match t {
        "妈" | "妈妈" | "母亲" | "娘" => &["母亲", "妈妈", "娘"],
        "爸" | "爸爸" | "父亲" | "爹" => &["父亲", "爸爸", "爹"],
        "闺女" | "女儿" => &["女儿", "闺女"],
        "儿子" => &["儿子"],
        "爷爷" | "祖父" => &["祖父", "爷爷"],
        "奶奶" | "祖母" => &["祖母", "奶奶"],
        "外公" | "外祖父" => &["外祖父", "外公"],
        "外婆" | "外祖母" => &["外祖母", "外婆"],
        "哥哥" | "哥" | "兄" | "兄长" => &["哥哥", "兄长", "大哥"],
        "姐姐" | "姐" => &["姐姐", "大姐"],
        "弟弟" | "弟" => &["弟弟"],
        "妹妹" | "妹" => &["妹妹"],
        "丈夫" | "老公" => &["丈夫", "老公"],
        "妻子" | "老婆" => &["妻子", "老婆"],
        "大伯" | "伯父" | "伯伯" => &["伯父", "大伯"],
        "大娘" | "伯母" => &["伯母", "大娘"],
        "叔叔" | "叔父" => &["叔叔", "叔父"],
        "阿姨" | "姨妈" => &["姨妈", "阿姨"],
        "姑姑" => &["姑姑"],
        "舅舅" => &["舅舅"],
        "表哥" | "表兄" => &["表哥", "表兄"],
        "表姐" => &["表姐"],
        "堂哥" | "堂兄" => &["堂哥", "堂兄", "堂弟"],
        "堂姐" => &["堂姐"],
        "媳妇" | "儿媳" => &["儿媳", "媳妇"],
        "女婿" => &["女婿"],
        "孙子" => &["孙子"],
        "孙女" => &["孙女"],
        "侄子" => &["侄子"],
        "侄女" => &["侄女"],
        "侄孙" => &["侄孙"],
        "嫂子" => &["嫂子", "儿媳", "妻子"],
        "岳父" => &["岳父"],
        "岳母" => &["岳母"],
        "公公" => &["公公"],
        "婆婆" => &["婆婆"],
        "女婿" => &["女婿"],
        "儿媳" | "媳妇" => &["儿媳", "媳妇"],
        "侄子" => &["侄子"],
        "侄女" => &["侄女"],
        "孙子" => &["孙子"],
        "孙女" => &["孙女"],
        "大哥" | "哥哥" | "哥" | "兄" => &["哥哥", "大哥", "兄长"],
        "大姐" | "姐姐" | "姐" => &["姐姐", "大姐"],
        _ => return false,
    };
    allowed.iter().any(|k| target_role.trim() == *k)
}

pub(super) fn is_narration_role_word(t: &str) -> bool {
    matches!(
        t.trim(),
        "儿子"
            | "女儿"
            | "妻子"
            | "丈夫"
            | "父亲"
            | "母亲"
            | "老伴"
            | "岳父"
            | "岳母"
            | "公公"
            | "婆婆"
            | "儿媳"
            | "女婿"
            | "媳妇"
            | "侄子"
            | "侄女"
            | "孙子"
            | "孙女"
            | "兄弟"
            | "姐妹"
            | "哥哥"
            | "姐姐"
            | "弟弟"
            | "妹妹"
    )
}

/// QCK-296：叙述身份词守卫词表——描述关系身份、当面一般喊不出口的名词，不进关系表「甲称呼乙/乙称呼甲」栏。
/// 基线是 [`is_narration_role_word`] 24 词，剔除「哥哥/姐姐/弟弟/妹妹/兄弟/姐妹」（这些当面喊得出，属合法称呼）；
/// 「夫人/老爷/太太/老公/老婆/先生」等当面可喊的词有意不进表。与旧的无条件拦截点并存：
/// 解析入口（补称呼/推断）维持全拦，合并/写盘入口走本表的「无逐字背书才摘」守卫。
pub const NARRATION_CALL_WORDS: &[&str] = &[
    "妻子", "丈夫", "父亲", "母亲", "儿子", "女儿", "岳父", "岳母", "公公", "婆婆", "老伴", "儿媳",
    "女婿", "媳妇", "侄子", "侄女", "孙子", "孙女",
];

/// 提示词通用口径句：所有产出称呼的提示词复用同一措辞（与 cast.rs 的 narration_call_rule! 字面同源）。
pub const NARRATION_CALL_PROMPT_RULE: &str = narration_call_rule!();

pub fn is_narration_call_word(t: &str) -> bool {
    let x = t.trim();
    !x.is_empty() && NARRATION_CALL_WORDS.contains(&x)
}

/// 单边称呼机械守卫（QCK-296）：把 aa/ba 里没有逐字背书的叙述身份词摘掉，返回说明行。
/// 背书＝该边 cues/why/原文/basis 引句的逐字拼接；背书里含该词视为原文有逐字喊法，保留。
/// 幂等：已摘干净的边再跑无副作用；非表内词一律不动。
pub fn guard_edge_role_calls(e: &mut Value) -> Vec<String> {
    let mut dropped: Vec<String> = Vec::new();
    if !e.is_object() {
        return dropped;
    }
    let a = s(e, "a");
    let b = s(e, "b");
    let mut backing: String = str_arr(e, "cues").join("\n");
    for k in ["why", "原文", "basis"] {
        let v = s(e, k);
        if !v.is_empty() {
            backing.push('\n');
            backing.push_str(&v);
        }
    }
    for fld in ["aa", "ba"] {
        let vals = str_arr(e, fld);
        if vals.iter().all(|t| !is_narration_call_word(t)) {
            continue;
        }
        let mut keep: Vec<String> = Vec::new();
        for t in vals {
            if is_narration_call_word(&t) && !backing.contains(t.as_str()) {
                dropped.push(format!(
                    "{a}→{b}「{t}」是叙述身份词、原文对白无逐字背书，摘掉"
                ));
                continue;
            }
            keep.push(t);
        }
        e[fld] = json!(keep);
    }
    dropped
}

/// 整表称呼守卫（QCK-296）：对全部关系边跑 [`guard_edge_role_calls`]，存量脏值在此自清。
pub fn guard_cast_role_calls(cast: &mut Value) -> Vec<String> {
    let mut notes: Vec<String> = Vec::new();
    if let Some(edges) = cast.get_mut("edges").and_then(Value::as_array_mut) {
        for e in edges.iter_mut() {
            notes.extend(guard_edge_role_calls(e));
        }
    }
    notes
}

pub(super) fn is_relation_call_word(t: &str) -> bool {
    let x = t.trim();
    if x.is_empty() {
        return false;
    }
    if role_gender(x).is_some() || is_kin(x) {
        return true;
    }
    matches!(
        x,
        "大伯"
            | "大娘"
            | "外公"
            | "外婆"
            | "爷爷"
            | "奶奶"
            | "表哥"
            | "表姐"
            | "表弟"
            | "表妹"
            | "堂哥"
            | "堂姐"
            | "堂弟"
            | "堂妹"
            | "闺女"
            | "儿子"
            | "女儿"
            | "爸爸"
            | "妈妈"
            | "爸"
            | "妈"
            | "哥哥"
            | "姐姐"
            | "弟弟"
            | "妹妹"
            | "叔叔"
            | "阿姨"
            | "伯伯"
            | "伯父"
            | "伯母"
            | "姑姑"
            | "舅舅"
            | "姨妈"
            | "孙子"
            | "孙女"
            | "老公"
            | "老婆"
            | "丈夫"
            | "妻子"
            | "媳妇"
            | "儿媳"
            | "女婿"
            | "嫂子"
            | "弟媳"
    )
}

pub(super) const CALL_REL_Q: &str = "下面是小说的人物表、已有关系、原文。\n\
原文里，甲叫乙一个称呼（见“原文里的称呼”）。请判断甲和乙之间是什么关系，输出一条关系边。\n\
规则：\n\
1. 甲、乙用人物表标准名；关系词不超过6字；甲是/乙是填角色称谓（例：外孙女/外祖母、婆婆/儿媳、侄媳/伯母、外孙女/外祖父），必须跟性别和方向一致（甲在左、乙在右；父女=甲父亲男、乙女儿女，母女=甲母亲女、乙女儿女，母子=甲母亲女、乙儿子男，兄妹=甲兄男、乙妹女，姐弟=甲姐女、乙弟男）；对不上就返回空。\n\
2. 只根据人物表/已有关系/原文判断，拿不准就用最常见直接关系；不要新造人物。\n\
3. 只输出 JSON，第一个字符就得是 {：{\"甲\":\"\",\"甲是\":\"\",\"乙\":\"\",\"乙是\":\"\",\"关系\":\"\"}；不要解释。\n\n\
【人物表】\n__PEOPLE__\n\n【已有关系】\n__EDGES__\n\n【原文】\n__QUOTE__\n\n【原文里的称呼】\n__CALL__";

pub(super) fn infer_relation_for_call(
    people_desc: &str,
    edges_v: &[Value],
    sex_of: &HashMap<String, String>,
    ca: &str,
    cb: &str,
    calls: &[String],
    quote: &str,
    port: u16,
    model: &str,
) -> Option<Value> {
    let edges_txt: Vec<String> = edges_v
        .iter()
        .map(|e| {
            format!(
                "{}({})-{}-{}({})",
                s(e, "a"),
                s(e, "ar"),
                s(e, "rel"),
                s(e, "b"),
                s(e, "br")
            )
        })
        .collect();
    let q = CALL_REL_Q
        .replace("__PEOPLE__", people_desc)
        .replace(
            "__EDGES__",
            &if edges_txt.is_empty() {
                "（无）".to_string()
            } else {
                edges_txt.join("\n")
            },
        )
        .replace("__QUOTE__", quote)
        .replace(
            "__CALL__",
            &format!("{} 叫 {}「{}」", ca, cb, calls.join("」「")),
        );
    let opts = novel::ChatOpts {
        think: Some(false),
        remote_think: Some(true),
        ..Default::default()
    };
    let r = novel::chat_opt(port, &q, novel::SYS_PROMPT, 1024, 0.1, model, opts).ok()?;
    if r.think_only || r.text.trim().is_empty() {
        return None;
    }
    let d = parse_loose_json_obj(r.text.trim());
    if !d.is_object() {
        return None;
    }
    let ma = s(&d, "甲").trim().to_string();
    let mb = s(&d, "乙").trim().to_string();
    let (ar, br) = if ma == ca && mb == cb {
        (
            clean_role_label(&s(&d, "甲是"), ca),
            clean_role_label(&s(&d, "乙是"), cb),
        )
    } else if ma == cb && mb == ca {
        (
            clean_role_label(&s(&d, "乙是"), ca),
            clean_role_label(&s(&d, "甲是"), cb),
        )
    } else {
        return None;
    };
    let rel: String = s(&d, "关系").trim().chars().take(6).collect();
    if rel.is_empty() || !relation_gender_ok(ca, cb, &ar, &br, &rel, sex_of) {
        return None;
    }
    // 让另一个审校提示词复核这条待补关系（防止把婆媳推成妯娌、把无直接关系推成学生）
    let vq = format!(
        "下面给人物表、已有关系，以及一条待补关系。请判断这条关系是否正确：\n- 关系词和甲乙角色必须准确，且能从人物表/已有关系/原文成立；\n- 只有通过已有关系链或原文明确成立的才判对；靠字面称呼猜的、绕远亲的判错。\n只输出 JSON {{\"对\":true/false,\"原因\":\"\"}}；若错但能改成正确的关系/角色，可加 \"关系\":\"\",\"甲是\":\"\",\"乙是\":\"\"。\n\n【人物表】\n{}\n\n【已有关系】\n{}\n\n【待补关系】\n{}({})-{}-{}({})｜原文：{}｜称呼：{} 叫 {}「{}」",
        people_desc,
        if edges_txt.is_empty() {
            "（无）".to_string()
        } else {
            edges_txt.join("\n")
        },
        ca,
        ar,
        rel,
        cb,
        br,
        quote,
        ca,
        cb,
        calls.join("」「")
    );
    let vr = novel::chat_opt(port, &vq, novel::SYS_PROMPT, 1024, 0.1, model, opts).ok()?;
    if vr.think_only || vr.text.trim().is_empty() {
        return None;
    }
    let vd = parse_loose_json_obj(vr.text.trim());
    if !vd.is_object() {
        return None;
    }
    let ok = match vd.get("对") {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(x)) => matches!(x.trim(), "对" | "true" | "是" | "正确"),
        _ => false,
    };
    let (mut fa, mut fr, mut fb) = (ar, rel, br);
    if !ok {
        let nrel: String = s(&vd, "关系").trim().chars().take(6).collect();
        let nar = clean_role_label(&s(&vd, "甲是"), ca);
        let nbr = clean_role_label(&s(&vd, "乙是"), cb);
        if nrel.is_empty() {
            return None;
        }
        if !relation_gender_ok(ca, cb, &nar, &nbr, &nrel, sex_of) {
            return None;
        }
        fa = nar;
        fr = nrel;
        fb = nbr;
    }
    Some(json!({
        "a": ca, "ar": fa, "rel": fr,
        "b": cb, "br": fb, "aa": [], "ba": [],
        "n": 1, "cues": [quote],
    }))
}

pub(super) const EDGE_CALL_Q: &str = "下面给小说的人物表、关系表（每条带编号）和原文。\n\
请逐条检查每条关系：甲平时怎么称呼乙（甲叫乙）、乙平时怎么称呼甲（乙叫甲）。\n\
规则：\n\
1. 只收原文里明确出现、是两人之间直接叫的称呼（例：明仔/强子/丫头/老陈/芳芳/大伯/大娘/王老师/妈/爸/外婆/闺女/小雅/浩浩）；旁白/外人叫的职衔不收？如果是人物表里某个人对另一个人叫的职衔（如小周叫李姨王老师）要收。\n\
2. 每条关系都要输出一行，不能漏；某一方向没有称呼就写 -。\n\
3. 原文依据逐字抄原文 4～40 字，要能看出这个称呼；没有称呼就依据写 -。\n\
4. 只输出竖线行，不要 JSON、不要解释、不要代码块：编号|甲叫乙（多个用、隔开，或-）|乙叫甲（或-）|原文\n\n\
【人物表】\n__PEOPLE__\n\n【关系表】\n__EDGES__\n\n【原文】\n__TEXT__";
