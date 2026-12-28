//! cast::prompt_graph
use super::*;

// ---------------------------------------------------------------- 卡片块、亲属词、性别闸、模型侧

pub const KIN_COMPOUND: [&str; 14] = [
    "父子", "父女", "母子", "母女", "兄弟", "姐妹", "兄妹", "姐弟", "祖孙", "夫妻", "婆媳", "翁婿",
    "叔侄", "姑侄",
];
pub const KIN_NEEDS_SON: [&str; 8] = [
    "爷爷", "奶奶", "祖父", "祖母", "婆婆", "公婆", "儿媳", "婆媳",
];
pub const KIN_NEEDS_DAUGHTER: [&str; 11] = [
    "外公",
    "外婆",
    "姥爷",
    "姥姥",
    "外祖父",
    "外祖母",
    "岳父",
    "岳母",
    "丈人",
    "丈母娘",
    "女婿",
];

pub fn novel_kin_candidates(text: &str) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    for w in KIN_COMPOUND {
        let n = text.matches(w).count();
        if n > 0 {
            out.push((w.to_string(), n));
        }
    }
    out
}

/// 旧版 `_cast_kin_words`：把人物表里的关系词摊平成一段字。
pub fn cast_kin_words(cast: &Value) -> String {
    let mut out: Vec<String> = Vec::new();
    for p in arr(cast, "people") {
        if !p.is_object() {
            continue;
        }
        let mut ks = str_arr(p, "kinds");
        if ks.is_empty() && !s(p, "kind").is_empty() {
            ks.push(s(p, "kind"));
        }
        for k in ks {
            if !k.is_empty() {
                out.push(k);
            }
        }
        for a in str_arr(p, "aliases") {
            if !a.is_empty() {
                out.push(a);
            }
        }
    }
    for e in arr(cast, "edges") {
        if !e.is_object() {
            continue;
        }
        for k in ["rel", "aa", "ar", "bb", "br"] {
            match e.get(k) {
                Some(Value::String(x)) if !x.is_empty() => out.push(x.clone()),
                Some(Value::Array(a)) => {
                    for x in a {
                        if let Some(x) = x.as_str() {
                            if !x.is_empty() {
                                out.push(x.to_string());
                            }
                        }
                    }
                }
                _ => {}
            }
        }
    }
    out.join("\n")
}

/// 只收男女说得死的角色词。
pub fn role_gender(role: &str) -> Option<&'static str> {
    Some(match role.trim() {
        "父亲" | "爸爸" | "爹" | "儿子" | "哥哥" | "弟弟" | "兄弟" | "丈夫" | "老公" | "爷爷"
        | "祖父" | "外公" | "姥爷" | "外祖父" | "外孙" | "孙子" | "公公" | "岳父" | "丈人"
        | "女婿" | "舅舅" | "叔叔" | "叔父" | "伯伯" | "伯父" | "大伯" | "二叔" | "少爷"
        | "男主人" | "先生" | "男友" | "侄子" | "外甥" | "姐夫" | "妹夫" | "兄长" | "堂哥"
        | "表哥" | "堂弟" | "表弟" | "堂叔" | "表叔" | "堂伯" | "表伯" | "堂舅" | "表舅"
        | "堂侄" | "表侄" | "叔" | "伯" | "舅" | "侄" | "甥" | "孙" | "堂兄" | "表兄"
        | "伯祖父" | "叔祖父" | "堂祖父" | "侄孙" | "亲家公" => "男",
        "母亲" | "妈妈" | "娘" | "女儿" | "姐姐" | "妹妹" | "姐妹" | "妻子" | "老婆" | "奶奶"
        | "祖母" | "外婆" | "姥姥" | "外祖母" | "外孙女" | "孙女" | "婆婆" | "岳母" | "丈母娘"
        | "儿媳" | "阿姨" | "姑姑" | "姑妈" | "姨妈" | "婶婶" | "婶母" | "伯母" | "女主人"
        | "太太" | "小姐" | "夫人" | "女士" | "姑娘" | "媳妇" | "女友" | "侄女" | "外甥女"
        | "嫂子" | "弟媳" | "堂姐" | "表姐" | "堂妹" | "表妹" | "堂姑" | "表姑" | "堂姨"
        | "表姨" | "堂侄女" | "表侄女" | "堂孙女" | "伯祖母" | "姑" | "姨" | "嫂" | "婶" | "婆" => {
            "女"
        }
        _ => return None,
    })
}

pub struct CardBlocks {
    pub blocks: Vec<(String, String)>,
    pub order: Vec<String>,
}

impl CardBlocks {
    pub fn get(&self, k: &str) -> Option<&str> {
        self.blocks
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, b)| b.as_str())
    }
}

pub(super) fn cb_put(cb: &mut CardBlocks, name: &str, block: String) {
    if let Some(b) = cb.blocks.iter_mut().find(|(n, _)| n == name) {
        b.1 = block;
    } else {
        cb.order.push(name.to_string());
        cb.blocks.push((name.to_string(), block));
    }
}

/// 旧版 `_card_blocks`：人物状态卡拆成 {姓名: 整块} ＋ 顺序。
pub fn card_blocks(txt: &str) -> CardBlocks {
    let mut cb = CardBlocks {
        blocks: Vec::new(),
        order: Vec::new(),
    };
    let re = Regex::new(r"^##\s+(.*)$").unwrap();
    let mut parts: Vec<Vec<String>> = Vec::new();
    let mut started = false;
    for ln in txt.split('\n') {
        if let Some(c) = re.captures(ln) {
            parts.push(vec![c[1].to_string()]);
            started = true;
        } else if started {
            if let Some(p) = parts.last_mut() {
                p.push(ln.to_string());
            }
        }
    }
    let any_field_re = Regex::new(r"^\s*-\s*[^\s：:]+[：:]").unwrap();
    for p in parts {
        let name: String = p[0].trim().chars().take(20).collect();
        if name.is_empty() {
            continue;
        }
        let body = p[1..].join("\n").trim_end().to_string();
        if !body.lines().any(|l| any_field_re.is_match(l)) {
            continue;
        }
        let block = format!("## {name}\n{body}");
        cb_put(&mut cb, &name, block);
    }
    let field_re = Regex::new(r"^-\s*(性别|身份|位置|状态|目标|关系|姓名|名字)[：:]").unwrap();
    for ln in txt.split('\n') {
        let t = ln.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if field_re.is_match(t) {
            continue;
        }
        let cells: Vec<&str> = t.split(['｜', '|']).collect();
        if cells.len() < 2 {
            continue;
        }
        let name = cells[0]
            .trim()
            .trim_start_matches(['-', '*', '·', '、', ' '])
            .to_string();
        if name.is_empty() || name.chars().count() > 20 {
            continue;
        }
        let block = ln
            .trim()
            .trim_start_matches(['-', '*', '·', '、', ' '])
            .trim()
            .to_string();
        cb_put(&mut cb, &name, block);
    }
    cb
}

pub(super) fn extract_json_array(t: &str) -> Vec<Value> {
    let Some(i) = t.find('[') else {
        return Vec::new();
    };
    let Some(j) = t.rfind(']') else {
        return Vec::new();
    };
    if j <= i {
        return Vec::new();
    }
    serde_json::from_str::<Value>(&t[i..=j])
        .ok()
        .and_then(|v| v.as_array().cloned())
        .unwrap_or_default()
}

pub(super) fn extract_json_object(t: &str) -> Value {
    let Some(i) = t.find('{') else {
        return json!({});
    };
    let Some(j) = t.rfind('}') else {
        return json!({});
    };
    if j <= i {
        return json!({});
    }
    serde_json::from_str::<Value>(&t[i..=j]).unwrap_or_else(|_| json!({}))
}

pub(super) fn semantic_opts() -> novel::ChatOpts {
    novel::ChatOpts {
        remote_think: Some(true),
        ..Default::default()
    }
}

/// QCK-291：本地模型思考同开的语义口（仅白名单模型口使用，其余口仍走 semantic_opts）。
pub(super) fn semantic_opts_think() -> novel::ChatOpts {
    novel::ChatOpts {
        think: Some(true),
        remote_think: Some(true),
        ..Default::default()
    }
}

pub(super) fn chat_plain(
    port: u16,
    model: &str,
    prompt: &str,
    max_tokens: u64,
    temperature: f64,
) -> Result<novel::Chat, String> {
    novel::chat_opt(
        port,
        prompt,
        novel::SYS_PROMPT,
        max_tokens,
        temperature,
        model,
        semantic_opts(),
    )
}

/// QCK-291：与 chat_plain 同参同链，仅 opts 换 semantic_opts_think（本地思考同开）。
pub(super) fn chat_plain_think(
    port: u16,
    model: &str,
    prompt: &str,
    max_tokens: u64,
    temperature: f64,
) -> Result<novel::Chat, String> {
    novel::chat_opt(
        port,
        prompt,
        novel::SYS_PROMPT,
        max_tokens,
        temperature,
        model,
        semantic_opts_think(),
    )
}

pub(super) fn chat_text(r: &novel::Chat) -> String {
    if r.think_only {
        String::new()
    } else {
        r.text.trim().to_string()
    }
}

/// 旧版 `_cast_card_alias`：人物状态卡上的写法跟人物表里哪一行是同一个人 → {卡上写法: 表里名字}。
pub fn card_alias(
    people: &Value,
    fresh: &[String],
    port: u16,
    model: &str,
) -> HashMap<String, String> {
    let mut rows: Vec<String> = Vec::new();
    let mut canon: HashMap<String, String> = HashMap::new();
    for p in arr(people, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        canon.entry(nm.clone()).or_insert_with(|| nm.clone());
        let als: Vec<String> = str_arr(p, "aliases")
            .into_iter()
            .map(|x| cast_short(&x, 12))
            .filter(|a| !a.is_empty() && *a != nm)
            .collect();
        for a in &als {
            canon.entry(a.clone()).or_insert_with(|| nm.clone());
        }
        if als.is_empty() {
            rows.push(nm);
        } else {
            rows.push(format!(
                "{nm}（{}）",
                als.iter().take(3).cloned().collect::<Vec<_>>().join("、")
            ));
        }
    }
    if rows.is_empty() {
        return HashMap::new();
    }
    let prompt = format!(
        "下面是同一本小说的两批名字。\n\
一批是人物表里已经有的行，一批是人物状态卡上写着的块标题。\n\
任务：把**确定是同一个人**的表里名字和卡上标题配成一组。\n\
必须遵守：\n\
1. 只按名字判断。看不出来就别配，宁可不配也别配错——配错了会把两个人合成一个。\n\
2. 「妈妈」和「女儿」是两个人，别因为书里关系近就配成一组。\n\
3. 只输出 JSON 数组，形如 [[\"林雪\", [\"林雪（王姨之女）\"]], …]；\n\
   一组里表里的名字只能有一个。没有可配的就输出 []。\n\n\
【人物表里已有的】\n{}\n\n【人物状态卡上的】\n{}",
        rows.iter()
            .map(|x| format!("- {x}"))
            .collect::<Vec<_>>()
            .join("\n"),
        fresh
            .iter()
            .map(|x| format!("- {x}"))
            .collect::<Vec<_>>()
            .join("\n")
    );
    let Ok(r) = chat_plain(port, model, &prompt, 2048, 0.1) else {
        return HashMap::new();
    };
    let mut alias: HashMap<String, String> = HashMap::new();
    for g in groups(&r.text) {
        let Some(a) = g.as_array() else { continue };
        if a.len() < 2 {
            continue;
        }
        let std = match canon.get(&cast_short(a[0].as_str().unwrap_or(""), 12)) {
            Some(x) => x.clone(),
            None => continue,
        };
        let xs: Vec<String> = if let Some(arr2) = a[1].as_array() {
            arr2.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect()
        } else {
            vec![a[1].as_str().unwrap_or("").to_string()]
        };
        for x in xs {
            let xn = cast_short(&x, 12);
            if !xn.is_empty() && fresh.contains(&xn) && !alias.contains_key(&xn) {
                alias.insert(xn, std.clone());
            }
        }
    }
    alias
}

pub(super) const CARD_NOW_ASK: &str = "下面是同一本小说的人物表里已有的行，和人物状态卡上这几块——卡上有、表里还没有这些人。\n\
逐块判一次：这个人**现在**该不该摆进人物表？__WHEN__\n\
规矩：\n\
- 看卡上那一块写的是已经发生的事、还是还没发生的计划。书里已经出场过、或者紧接着就要出场的，进表。\n\
- 卡上写明还没出生、还没登场、只是往后的计划的（将来才成的亲、将来才有的孩子、结局才发生的变动），先不进表。关系表是摆给作者看「现在这本是什么样」的：把三十章以后才登场的人摆进去，作者看一张表会以为她已经在书里了。\n\
- 拿不准就写「进表」：表里少一个人，比多摆一个还没出场的人难受。\n\
- 只输出 JSON 数组，形如 [[\"王芳\", \"先不进\", \"一句话依据\"], [\"小美\", \"进表\", \"\"]]；卡上有几块就列几条，一条不落。第二个字段只能写「进表」或「先不进」。\n\n\
【人物表里已有的】\n__ROWS__\n\n【人物状态卡上、表里还没有的】\n__WANT__";

/// 旧版 `_cast_card_now`：卡上这几块（表里还没有的人）现在该不该进人物表。
pub fn card_now(
    plist: &Value,
    fresh: &[String],
    blocks: &CardBlocks,
    port: u16,
    model: &str,
    no: Option<u64>,
) -> (Option<HashMap<String, bool>>, String) {
    let mut rows: Vec<String> = Vec::new();
    for p in arr(plist, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        let als: Vec<String> = str_arr(p, "aliases")
            .into_iter()
            .map(|x| cast_short(&x, 12))
            .filter(|a| !a.is_empty() && *a != nm)
            .collect();
        if als.is_empty() {
            rows.push(nm);
        } else {
            rows.push(format!(
                "{nm}（{}）",
                als.iter().take(3).cloned().collect::<Vec<_>>().join("、")
            ));
        }
    }
    let mut want: Vec<String> = Vec::new();
    for t in fresh {
        let nm = cast_short(t, 12);
        if nm.is_empty() {
            continue;
        }
        let blk = blocks
            .get(t)
            .unwrap_or("")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        let blk: String = blk.trim().chars().take(300).collect();
        want.push(format!("- {}", if blk.is_empty() { nm } else { blk }));
    }
    if want.is_empty() {
        return (None, String::new());
    }
    let when = match no {
        Some(n) => format!("这本书刚写完第 {n} 章。"),
        None => String::new(),
    };
    let prompt = CARD_NOW_ASK
        .replace("__WHEN__", &when)
        .replace(
            "__ROWS__",
            &if rows.is_empty() {
                "（表里还没有人）".to_string()
            } else {
                rows.iter()
                    .map(|x| format!("- {x}"))
                    .collect::<Vec<_>>()
                    .join("\n")
            },
        )
        .replace("__WANT__", &want.join("\n"));
    let r = match chat_plain(port, model, &prompt, 2048, 0.1) {
        Ok(r) => r,
        Err(e) => {
            return (
                None,
                format!("该不该进表这一步没跑成（{e}），卡上的人全按老办法补进表"),
            );
        }
    };
    let t = chat_text(&r);
    let arr = extract_json_array(&t);
    let mut verdict: HashMap<String, bool> = HashMap::new();
    for g in arr {
        let Some(a) = g.as_array() else { continue };
        if a.len() < 2 {
            continue;
        }
        let nm = cast_short(a[0].as_str().unwrap_or(""), 12);
        if !nm.is_empty() {
            let vtxt = match &a[1] {
                Value::String(x) => x.clone(),
                other => other.to_string(),
            };
            verdict.insert(nm, !vtxt.contains('不'));
        }
    }
    if verdict.is_empty() {
        let show: String = if t.is_empty() {
            "（空）".to_string()
        } else {
            t.chars().take(60).collect()
        };
        return (
            None,
            format!(
                "该不该进表这一步模型没答出东西，卡上的人全按老办法补进表（它交回的是：{show}）"
            ),
        );
    }
    let silent: Vec<String> = fresh
        .iter()
        .map(|x| cast_short(x, 12))
        .filter(|x| !x.is_empty() && !verdict.contains_key(x))
        .collect();
    let mut say = String::new();
    if !silent.is_empty() {
        say += &format!(
            "模型没表态的 {} 这一轮先没进表",
            silent
                .iter()
                .take(6)
                .cloned()
                .collect::<Vec<_>>()
                .join("、")
        );
    }
    (Some(verdict), say)
}

/// 旧版 `_cast_card_sync`：人物状态卡上他手加的人，自动进人物表。
/// → (说明, 新表, 这一轮判下来没进表的名单)
pub fn card_sync(
    cast: &Value,
    port: Option<u16>,
    model: &str,
    card_txt: &str,
    no: Option<u64>,
) -> (String, Value, Vec<String>) {
    let cb = card_blocks(card_txt);
    let titles = &cb.order;
    if titles.is_empty() {
        return (String::new(), cast.clone(), Vec::new());
    }
    let mut plist: Vec<Value> = arr(cast, "people").to_vec();
    let mut rows: HashMap<String, usize> = HashMap::new();
    let mut canon: HashMap<String, String> = HashMap::new();
    for (i, p) in plist.iter().enumerate() {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        canon.entry(nm.clone()).or_insert_with(|| nm.clone());
        rows.entry(nm).or_insert(i);
        for a in str_arr(p, "aliases") {
            let an = cast_short(&a, 12);
            if !an.is_empty() {
                canon
                    .entry(an)
                    .or_insert_with(|| cast_short(&s(p, "name"), 12));
            }
        }
    }
    let mut fresh: Vec<String> = titles
        .iter()
        .filter(|t| !canon.contains_key(&cast_short(t, 12)))
        .cloned()
        .collect();
    if fresh.is_empty() {
        return (String::new(), cast.clone(), Vec::new());
    }
    let (verdict, vsay) = match port {
        Some(pt) => card_now(&json!({"people": plist}), &fresh, &cb, pt, model, no),
        None => (None, String::new()),
    };
    let mut held: Vec<String> = Vec::new();
    if let Some(v) = &verdict {
        let mut keep = Vec::new();
        for t in fresh {
            let nm = cast_short(&t, 12);
            if nm.is_empty() {
                continue;
            }
            if v.get(&nm).copied().unwrap_or(false) {
                keep.push(t);
            } else {
                held.push(nm);
            }
        }
        fresh = keep;
    }
    if fresh.is_empty() {
        let mut say = String::new();
        if !held.is_empty() {
            say += &format!(
                "人物状态卡上的 {} 这一轮没进人物表（模型判的：还没出场／只是计划）",
                held.iter().take(6).cloned().collect::<Vec<_>>().join("、")
            );
        }
        if !vsay.is_empty() {
            say += &if say.is_empty() {
                vsay.clone()
            } else {
                format!("；{vsay}")
            };
        }
        return (say, cast.clone(), held);
    }
    let alias_of = match port {
        Some(pt) => card_alias(&json!({"people": plist}), &fresh, pt, model),
        None => HashMap::new(),
    };
    let mut added: Vec<String> = Vec::new();
    let mut updated: Vec<String> = Vec::new();
    for t in &fresh {
        let nm = cast_short(t, 12);
        if nm.is_empty() {
            continue;
        }
        let hit_idx = alias_of.get(&nm).and_then(|std| rows.get(std)).copied();
        match hit_idx {
            None => {
                plist.push(json!({"name": nm, "n": 0, "aliases": [], "kinds": []}));
                rows.insert(nm.clone(), plist.len() - 1);
                added.push(nm);
            }
            Some(idx) => {
                let std = cast_short(&s(&plist[idx], "name"), 12);
                let mut als = str_arr(&plist[idx], "aliases");
                if nm != std && !als.iter().any(|x| cast_short(x, 12) == nm) {
                    als.push(nm.clone());
                    plist[idx]["aliases"] = json!(als);
                    updated.push(format!("{nm}→{std}"));
                }
            }
        }
    }
    let mut out = cast.as_object().cloned().unwrap_or_default();
    out.insert("people".into(), Value::Array(plist));
    let mut say = String::new();
    if !added.is_empty() {
        say += &format!(
            "人物状态卡上的 {} 已补进人物表（表里原来没有这个人）",
            added.join("、")
        );
    }
    if !updated.is_empty() {
        say += &format!(
            "；{} 表里已经有这个人，没另加一行，只把卡上的写法挂成别称",
            updated.join("、")
        );
    }
    if !held.is_empty() {
        say += &format!(
            "；人物状态卡上的 {} 这一轮没进人物表（模型判的：还没出场／只是计划）",
            held.iter().take(6).cloned().collect::<Vec<_>>().join("、")
        );
    }
    if !vsay.is_empty() {
        say += &if say.is_empty() {
            vsay.clone()
        } else {
            format!("；{vsay}")
        };
    }
    (say, Value::Object(out), held)
}

pub(super) const RECONCILE_Q: &str = concat!(
    "这是人物表里现有的关系（刚才从这一章正文里扫出来的，可能扫错、也可能扫漏）：\n__CUR__\n\n这是人物状态卡上每个人末尾那行「关系」，那是这本书里已经写定的事实，**以卡为准**：\n__CARD__\n\n__HELD__做两件事：\n【一】对上面**每一条**编号判一次对错。表里那条 a-rel-b 的意思是「甲在这条关系里是 ar、乙是 br」。跟卡对不上就算错，错的给出按卡应该有的 rel／ar／br（**a 和 b 照原来那条的顺序填，只改关系和两个角色**，不要把两头对调——对调是另一回事，只有卡上明写反了才调）。\n【二】卡上写明、而表里一条都对不上的关系，列进「补」。\n**补这一项要逐块点数**：卡上一个人末尾那行列了几个称谓，表里就得有关于这个人的几条边（表里已经有的不算在「补」里）。12-12 实测不点数就会漏——卡上林雪那行写了「母亲王姨」，表里却没有王姨和林雪之间的边，模型改完小夏那条姐妹就算完事、把该补的忘了。\n这几条规矩：\n- **ar／br 填称谓，不要填名字**：写「丈夫」「妻子」「父亲」「女儿」「姐妹」「外祖母」这种角色词。名字那一栏是 a 和 b，已经给了，不要在 ar／br 里再写一遍。\n- 卡上甲的「关系」里写了乙是什么称谓，那条边就是甲乙之间这层关系；写「父亲(外祖父)林远」这种带括号的，两个都是乙对甲的身份，按最基础的那一层亲缘出一条边即可，不要为同一身份层再出第二条边。\n- 写「大姐(母亲)小夏」要分两半看：括号里的「母亲」是乙对甲的身份，一条边；括号外的「大姐」是**乙在兄弟姐妹里的排行**——乙是甲的姐姐，那就 br 填「大姐」、ar 填「小妹」（a 是甲、b 是乙）。别写反这一头：12-12 实测写反过，表里出来「林晴-姐妹-小夏 ar=大姐 br=小妹」，而小夏比林晴大许多，排行却被写反了。\n- **括号里那一半永远是真实身份，必出一条边；括号外那一半要先看它是什么词**：是排行词（大姐／小妹／哥哥／二姐）按上面那条出排行边；也是身份词（林远对林晴：既是父亲又是外祖父）时同属长辈亲缘层，只按最基础的亲缘层出一条边；**括号外那个词只是甲平时怎么喊乙的话，就不要再出一条边，把它放进 aa**。12-12 实测：卡上「母亲(外祖母)王姨」被读成两条边，出来「王姨-母女-林晴」，而真正该出的「小夏-母女-林晴」（「大姐(母亲)小夏」括号那一半）反而没了——林晴的妈是小夏，王姨只是被她喊妈妈。\n- 表里有、卡上没提的**一律判「对」**，不要动它——卡只写他关心的那几层，没写不等于不成立（主仆、情人这类卡上不写、正文里确实有的关系照样留）。\n- 同一个人跟自己不算一条关系；有原文/人物状态卡依据的关系判「对」保留，原文无依据或原文明确否定的关系判错；原文后续揭示新身份/亲缘关系时可以改对、补齐；同一对人物最终保留哪几层按末尾的统一口径执行。\n- 关系两头的性别和方向必须对得上：父亲/儿子/兄弟是男的，母亲/女儿/姐妹是女的（性别看上面每块括号里那个）；关系词按甲左乙右读（父女=甲父亲男、乙女儿女；母女=甲母亲女、乙女儿女；母子=甲母亲女、乙儿子男；兄妹=甲兄男、乙妹女；姐弟=甲姐女、乙弟男），两端同性或方向对不上就不成立；刚出生的婴儿之间只能是姐妹／兄妹，不可能是母女／父子。\n- **排行词必须跟年龄对得上**：年龄看上面每块括号里那个，「新生儿」按 0 岁算。年龄大的那个才是姐／兄（br 填大姐／大哥、ar 填小妹／弟弟），小的才是妹／弟；两人年龄一样、或者卡上没写年龄，就用「姐妹」「兄妹」这种不排行的关系词，别硬排大姐／小妹。\n- 名字只能用卡上和表里出现过的写法，不要新造名字。\n- **【补】之前先查这一对在现有关系里有没有同层的边**：按卡上写到的层补，同一对人物最终保留哪几层按末尾的统一口径执行；同一层已有边的不要重复补；补的每一对在人物状态卡的关系里必须写到了这两个人，卡上没提到的这对不要补。\n- **每条边标 layer**：同一对人物若有多层关系：第一层＝血亲/明面关系（这一对最基础的亲缘或明面上的关系；没有血亲/明面关系时别的关系如情人等就作为第一层）=1，第二层＝别的关系（情人等，不限于配偶/情人，按原文能坐实才建）=2，第三层=3；玩笑昵称不算关系成立、不建第二层；只有一层写 1。\n- 卡上写「A与B之子/女」：要出 父子/父女（A 对孩子）和 母子/母女（B 对孩子）；不要写成叔侄。卡上写「A之弟/妹」时，如果卡上两人的父母不是同一对，要用堂兄弟/表兄弟／堂兄妹/表兄妹，别写成亲兄弟。\n- aa 填**甲平时怎么叫乙**：0～2 个、每个不超过 8 字、是称呼（例：爸爸、老公、妈妈）。",
    narration_call_rule!(),
    "比对过程、卡上写了什么依据、年龄这些说明一律不要放进 aa——这一栏会原样显示在关系表里给作者看。12-12 实测它把「林远卡写「二女儿林雪（小夏所生）」」整句思考写进去了。\n只输出 JSON：{\"判\":[{\"号\":1,\"对不对\":\"对|错\",\"rel\":\"\",\"ar\":\"\",\"br\":\"\",\"aa\":\"\",\"layer\":1}],\"补\":[{\"a\":\"\",\"rel\":\"\",\"ar\":\"\",\"b\":\"\",\"br\":\"\",\"aa\":\"\",\"layer\":1}],\"why\":\"一句话\"}；「判」要把每一条都列到，对的也要列（对不对写「对」，其余字段留空）。第一个字符就得是 {：不要写「先整理人物状态卡」「现在逐条检查」这类分析过程，也不要在 JSON 后面补充说明——12-12 实测这一条不给死，它会把额度全花在逐步比对上、JSON 一个字符都没吐出来，这一步于是等于没跑。\n"
);

pub(super) fn split_aa(v: &str) -> Vec<String> {
    v.split(['、', ',', '，']).map(|x| x.to_string()).collect()
}

/// 旧版 `_cast_card_reconcile`：并完表之后拿人物状态卡把关系核一遍 → (说明, 改过的表)。
pub fn card_reconcile(
    cast: &Value,
    port: u16,
    model: &str,
    card_txt: &str,
    held: &[String],
) -> (String, Value) {
    if card_txt.trim().is_empty() {
        return (String::new(), cast.clone());
    }
    let edges: Vec<Value> = arr(cast, "edges").to_vec();
    if edges.is_empty() {
        return (String::new(), cast.clone());
    }
    let mut blocks: Vec<(String, Vec<String>, String, String)> = Vec::new();
    for l in card_txt.split('\n') {
        let t = l.trim();
        if let Some(rest) = t.strip_prefix("## ") {
            blocks.push((
                rest.trim().to_string(),
                Vec::new(),
                String::new(),
                String::new(),
            ));
        } else if let Some(cur) = blocks.last_mut() {
            if let Some(r) = t.strip_prefix("- 关系：") {
                cur.1.push(r.trim().to_string());
            } else if let Some(g) = t.strip_prefix("- 性别：") {
                cur.2 = g.trim().to_string();
            } else if let Some(a) = t.strip_prefix("- 年龄：") {
                cur.3 = a.trim().to_string();
            }
        }
    }
    let blocks: Vec<(String, Vec<String>, String, String)> = blocks
        .into_iter()
        .filter(|(t, r, _, _)| !t.is_empty() && !r.is_empty())
        .collect();
    if blocks.is_empty() {
        return (String::new(), cast.clone());
    }
    let mut people: HashSet<String> = HashSet::new();
    for p in arr(cast, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if !nm.is_empty() {
            people.insert(nm);
        }
        for a in str_arr(p, "aliases") {
            let an = cast_short(&a, 12);
            if !an.is_empty() {
                people.insert(an);
            }
        }
    }
    let mut alias2: HashMap<String, String> = HashMap::new();
    for p in arr(cast, "people") {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        alias2.entry(nm.clone()).or_insert_with(|| nm.clone());
        for a in str_arr(p, "aliases") {
            let an = cast_short(&a, 12);
            if !an.is_empty() {
                alias2.entry(an).or_insert_with(|| nm.clone());
            }
        }
    }
    let mut gend: HashMap<String, String> = HashMap::new();
    for (t, _r, g, _ag) in &blocks {
        if g == "男" || g == "女" {
            let mut ks: Vec<String> = vec![t.clone()];
            let tk = cast_short(t, 12);
            for a in &people {
                if alias2.get(a) == Some(&tk) {
                    ks.push(a.clone());
                }
            }
            for k2 in ks {
                gend.entry(k2).or_insert_with(|| g.clone());
            }
        }
    }
    let gok = |e: &Value| -> bool {
        let rel = s(e, "rel").trim().to_string();
        let ga = gend.get(&s(e, "a"));
        let gb = gend.get(&s(e, "b"));
        let (Some(ga), Some(gb)) = (ga, gb) else {
            return true;
        };
        let mut ok = true;
        if let Some((wa, wb)) = rel_expected_sexes(&rel) {
            ok = ok && ga == wa && gb == wb;
        } else if matches!(rel.as_str(), "夫妻" | "夫妇") {
            ok = ok && ga != gb;
        }
        for (role, g) in [(s(e, "ar"), ga), (s(e, "br"), gb)] {
            if let Some(want) = role_gender(role.trim()) {
                if want != g {
                    ok = false;
                }
            }
        }
        ok
    };
    let kin_hay = format!("{}\n{}", cast_kin_words(cast), card_txt);
    let kin_ok = |e: &Value| -> bool {
        let ws: Vec<String> = ["rel", "ar", "br"]
            .iter()
            .map(|k| s(e, k).trim().to_string())
            .filter(|w| !w.is_empty())
            .collect();
        for (kw, need) in [
            (&KIN_NEEDS_SON[..], "儿子"),
            (&KIN_NEEDS_DAUGHTER[..], "女儿"),
        ] {
            if !ws.is_empty()
                && ws.iter().any(|w| kw.iter().any(|k| w.as_str() == *k))
                && !kin_hay.contains(need)
            {
                return false;
            }
        }
        true
    };
    let cur_txt = edges
        .iter()
        .enumerate()
        .map(|(i, e)| {
            format!(
                "{}. {}-{}-{}（{}={}，{}={}）",
                i + 1,
                s(e, "a"),
                s(e, "rel"),
                s(e, "b"),
                s(e, "a"),
                {
                    let v = s(e, "ar");
                    if v.is_empty() { "?".to_string() } else { v }
                },
                s(e, "b"),
                {
                    let v = s(e, "br");
                    if v.is_empty() { "?".to_string() } else { v }
                }
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let card_txt2 = blocks
        .iter()
        .map(|(t, r, g, ag)| {
            format!(
                "## {}（性别：{}，年龄：{}）\n  关系：{}",
                t,
                if g.is_empty() { "？" } else { g },
                if ag.is_empty() { "？" } else { ag },
                r.join("；")
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let grounded = |a: &str, b: &str| -> bool {
        blocks.iter().any(|(t, rs, _, _)| {
            let title_hit = t == a || t == b;
            rs.iter().any(|r| {
                (title_hit && (r.contains(a) || r.contains(b))) || (r.contains(a) && r.contains(b))
            })
        })
    };
    let held_line = if held.is_empty() {
        String::new()
    } else {
        format!(
            "这几个人卡上有、但这一轮没进人物表（还没出场／只是计划）：{}。他们跟别人之间这一轮**不要补**关系，等他们进表了再补；表里现有的、两头是他们的边照原样判，不要撤。\n\n",
            held.iter().take(8).cloned().collect::<Vec<_>>().join("、")
        )
    };
    let mut q = RECONCILE_Q
        .replace("__CUR__", &cur_txt)
        .replace("__CARD__", &card_txt2)
        .replace("__HELD__", &held_line);
    q.push_str(&format!("\n{REL_PRIMARY_RULES}"));
    let Ok(r) = chat_plain_think(port, model, &q, 16384, 0.1) else {
        return (String::new(), cast.clone());
    };
    let t = chat_text(&r);
    let d = extract_json_object(&t);
    if !d.is_object() {
        return (String::new(), cast.clone());
    }
    let mut out: Vec<Value> = edges.clone();
    let mut fixed: Vec<String> = Vec::new();
    let mut skipped: Vec<String> = Vec::new();
    let mk = |e: &Value, roles: bool| -> Option<Value> {
        if !e.is_object() {
            return None;
        }
        let a = cast_short(&s(e, "a"), 12);
        let b = cast_short(&s(e, "b"), 12);
        if a.is_empty() || b.is_empty() || a == b || !people.contains(&a) || !people.contains(&b) {
            return None;
        }
        let mut o = json!({
            "a": a, "b": b,
            "rel": s(e, "rel").trim().chars().take(6).collect::<String>(),
            "aa": clean_aa(&split_aa(&s(e, "aa"))),
            "layer": norm_layer(e.get("layer")),
        });
        if roles {
            o["ar"] = json!(s(e, "ar").trim());
            o["br"] = json!(s(e, "br").trim());
        }
        Some(o)
    };
    let same_pair = |x: &Value, y: &Value| -> bool {
        (s(x, "a") == s(y, "a") && s(x, "b") == s(y, "b"))
            || (s(x, "a") == s(y, "b") && s(x, "b") == s(y, "a"))
    };
    if let Some(arr_j) = d.get("判").and_then(Value::as_array) {
        for j in arr_j {
            if !j.is_object() {
                continue;
            }
            let k = j
                .get("号")
                .and_then(|v| {
                    v.as_i64()
                        .or_else(|| v.as_str().and_then(|x| x.trim().parse::<i64>().ok()))
                })
                .unwrap_or(0);
            if !(1..=edges.len() as i64).contains(&k) {
                skipped.push(format!(
                    "判的号 {} 不在 1～{} 里",
                    j.get("号").cloned().unwrap_or(Value::Null),
                    edges.len()
                ));
                continue;
            }
            let verdict = j.get("对不对").and_then(Value::as_str).unwrap_or("");
            if !verdict.contains('错') {
                continue;
            }
            let ki = (k - 1) as usize;
            let mut rel: String = j
                .get("rel")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .chars()
                .take(6)
                .collect();
            let mut ar = j
                .get("ar")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let mut br = j
                .get("br")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            let aa = clean_aa(&split_aa(j.get("aa").and_then(Value::as_str).unwrap_or("")));
            if rel.is_empty() && ar.is_empty() && br.is_empty() {
                skipped.push(format!("第 {k} 条判了错、但没给出应该是什么"));
                continue;
            }
            let ea = s(&edges[ki], "a");
            let eb = s(&edges[ki], "b");
            if ar == ea || ar == eb {
                ar.clear();
            }
            if br == ea || br == eb {
                br.clear();
            }
            if rel.is_empty() {
                rel = s(&edges[ki], "rel");
            }
            out[ki]["rel"] = json!(rel);
            if !ar.is_empty() {
                out[ki]["ar"] = json!(ar);
            }
            if !br.is_empty() {
                out[ki]["br"] = json!(br);
            }
            if !aa.is_empty() {
                out[ki]["aa"] = json!(aa);
            }
            fixed.push(format!(
                "改第 {} 条 {}-{}-{}",
                k,
                s(&out[ki], "a"),
                s(&out[ki], "rel"),
                s(&out[ki], "b")
            ));
        }
    }
    if let Some(arr_b) = d.get("补").and_then(Value::as_array) {
        for e in arr_b {
            match mk(e, true) {
                None => {
                    if e.is_object() {
                        let a = cast_short(&s(e, "a"), 12);
                        let b = cast_short(&s(e, "b"), 12);
                        if !a.is_empty()
                            && !b.is_empty()
                            && a != b
                            && (!people.contains(&a) || !people.contains(&b))
                        {
                            let missing: Vec<String> = [a.clone(), b.clone()]
                                .into_iter()
                                .filter(|x| !people.contains(x))
                                .collect();
                            skipped.push(format!(
                                "模型要补的 {}-{}-{} 里，{} 不在人物表里",
                                a,
                                {
                                    let r = s(e, "rel");
                                    if r.is_empty() { "?".to_string() } else { r }
                                },
                                b,
                                missing.join("／")
                            ));
                        }
                    }
                    continue;
                }
                Some(ne) => {
                    if out.iter().any(|x| same_pair(x, &ne)) {
                        skipped.push(format!(
                            "补的 {}-{}-{} 这一对表里已经有关系了，没重复加",
                            s(&ne, "a"),
                            s(&ne, "rel"),
                            s(&ne, "b")
                        ));
                        continue;
                    }
                    if !grounded(&s(&ne, "a"), &s(&ne, "b")) {
                        skipped.push(format!(
                            "补的 {}-{}-{} 在人物状态卡的关系里找不到依据，没加",
                            s(&ne, "a"),
                            s(&ne, "rel"),
                            s(&ne, "b")
                        ));
                        continue;
                    }
                    fixed.push(format!(
                        "补 {}-{}-{}",
                        s(&ne, "a"),
                        s(&ne, "rel"),
                        s(&ne, "b")
                    ));
                    out.push(ne);
                }
            }
        }
    }
    let drop_n: Vec<usize> = (0..out.len())
        .filter(|i| !(gok(&out[*i]) && kin_ok(&out[*i])))
        .collect();
    if !drop_n.is_empty() {
        let names: Vec<String> = drop_n
            .iter()
            .map(|i| {
                format!(
                    "{}-{}-{}",
                    s(&out[*i], "a"),
                    s(&out[*i], "rel"),
                    s(&out[*i], "b")
                )
            })
            .collect();
        out = out
            .into_iter()
            .enumerate()
            .filter(|(i, _)| !drop_n.contains(i))
            .map(|(_, x)| x)
            .collect();
        fixed.push(format!(
            "撤掉称呼／辈分对不上的 {} 条（{}）",
            drop_n.len(),
            names.join("、")
        ));
    }
    let mut ages: HashMap<String, f64> = HashMap::new();
    let age_re = Regex::new(r"^\s*(\d+)").unwrap();
    for (t, _r, _g, ag) in &blocks {
        if let Some(c) = age_re.captures(ag) {
            if let Ok(n) = c[1].parse::<f64>() {
                ages.insert(t.clone(), n);
            }
        }
    }
    let fx = fix_rank_and_dup(&mut out, &ages);
    fixed.extend(fx);
    let ax = fix_aa_dir(&mut out, cast);
    fixed.extend(ax);
    // QCK-296：卡对账入口守卫——判修正/补边写进 aa 与存量的无背书叙述身份词摘掉，说明进 skipped
    for e in out.iter_mut() {
        skipped.extend(guard_edge_role_calls(e));
    }
    if fixed.is_empty() && skipped.is_empty() {
        return (String::new(), cast.clone());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("edges".into(), Value::Array(out));
    let mut say = String::new();
    if !fixed.is_empty() {
        say = format!("拿人物状态卡核了一遍关系：{}", fixed.join("；"));
    }
    if !skipped.is_empty() {
        let head: Vec<String> = skipped.iter().take(2).cloned().collect();
        if !say.is_empty() {
            say += &format!("（另有 {} 条没落：{}）", skipped.len(), head.join("；"));
        } else {
            say = format!("有 {} 条没落：{}", skipped.len(), head.join("；"));
        }
    }
    let w = s(&d, "why").trim().chars().take(80).collect::<String>();
    if !w.is_empty() {
        say += &format!("。模型说：{w}");
    }
    (say, Value::Object(res))
}

pub fn novel_body_text(novel_root: &Path, name: &str) -> String {
    let mut s = String::new();
    for c in novel::chapters(novel_root, name) {
        s.push_str(&novel::read(&c));
    }
    s
}

/// 旧版 `cast_drop_stale_suspects`：把「未核」里这本书已经找不到的条目剔掉。
pub fn drop_stale_suspects(novel_root: &Path, name: &str, cast: &Value) -> (Value, usize, String) {
    let sus = arr(cast, "未核");
    if sus.is_empty() {
        return (cast.clone(), 0, String::new());
    }
    let body = novel_body_text(novel_root, name);
    if body.trim().is_empty() {
        return (cast.clone(), 0, String::new());
    }
    let subj = |ent: &Value| -> Vec<String> {
        ["name", "a", "b"]
            .iter()
            .map(|k| cast_short(&s(ent, k), 12))
            .filter(|x| !x.is_empty())
            .collect()
    };
    let mut keep: Vec<Value> = Vec::new();
    let mut gone: Vec<Value> = Vec::new();
    for it in sus {
        let ent = it.get("条目").cloned().unwrap_or_else(|| json!({}));
        let subs = subj(&ent);
        let cue = s(&ent, "cue").trim().to_string();
        let ok = (subs.is_empty() && cue.is_empty())
            || (!cue.is_empty() && style::verbatim_find(&body, &cue).0.is_some())
            || subs.iter().any(|x| body.contains(x));
        if ok {
            keep.push(it.clone());
        } else {
            gone.push(it.clone());
        }
    }
    if gone.is_empty() {
        return (cast.clone(), 0, String::new());
    }
    let mut res = cast.as_object().cloned().unwrap_or_default();
    res.insert("未核".into(), Value::Array(keep));
    let who: Vec<String> = gone
        .iter()
        .map(|it| {
            let s0 = subj(it.get("条目").unwrap_or(&json!({})));
            s0.first()
                .cloned()
                .unwrap_or_else(|| "（没写主语）".to_string())
        })
        .collect();
    let say = format!(
        "未核清掉 {} 条（主语和依据句在现存正文里都找不到了）：{}{}",
        gone.len(),
        who.iter().take(6).cloned().collect::<Vec<_>>().join("、"),
        if gone.len() > 6 { "等" } else { "" }
    );
    (Value::Object(res), gone.len(), say)
}

pub(super) const CAST_FOLD_ASK: &str = "下面是一本连载小说的人物表：每一行是一个人的标准名，冒号后面挂着这一行的别称（同一个人的另一种叫法——本名、小名、别人怎么喊她）。再下面这本书的人物状态卡，卡上一块是一个人。\n\
逐行判一次：挂在这一行上的别称里，有没有**其实是另一个人**的？\n\
规矩：\n\
- 别称是同一个人的另一种叫法。另一个人不是别称：卡上另有其人、或者书里跟这一行是两个人（母女、姐妹、婆媳、主仆这类）的，都不算别称。\n\
- 别称跟卡上某一块的标题同名，不等于就是那个人——同名同一个人、和同名而书里是两个人，两种都有；看卡上那一块写的是谁。\n\
- 卡上没提到这个名字，不等于它是别人：别称常常只在正文里出现，而正文不在这里。所以判「是另一个人」得有一条正面依据——卡上明写了这个名字指的是谁，或者明写了这两个人是两个人。找不到正面依据就留着。\n\
- 称呼、敬称、角色扮演里的叫法（书里有人当面这么叫这一行的人）也算别称，别因为它是身份词、不是姓名就摘掉。\n\
- 拿不准就留着：错摘一个别称比错留一个别称难受——留着最多是表里多一个写法，摘错了是把两个人当成一个。\n\
- 只输出 JSON 数组，形如 [[\"小夏\", [\"林雪\"], \"卡上林雪单独有一块\"], …]：第一格是行名，第二格是这一行里该摘掉的别称，第三格是一句话依据（凭什么认定它是另一个人）；一行里一个都该摘的，就不要列这一行。\n\n\
【人物表里每一行】\n__FEED__\n\n【人物状态卡】\n__CARD__";

/// 旧版 `cast_drop_folded`：把挂在别人行上的「其实是另一个人」的别称摘掉 → (新表, 说明)。
pub fn drop_folded(
    novel_root: &Path,
    name: &str,
    cast: &Value,
    port: u16,
    model: &str,
) -> (Value, String) {
    let mut rows: Vec<Value> = arr(cast, "people").to_vec();
    if rows.is_empty() {
        return (cast.clone(), String::new());
    }
    let mut feed: Vec<String> = Vec::new();
    for p in &rows {
        let nm = cast_short(&s(p, "name"), 12);
        if nm.is_empty() {
            continue;
        }
        let als: Vec<String> = str_arr(p, "aliases")
            .into_iter()
            .map(|x| cast_short(&x, 12))
            .filter(|a| !a.is_empty() && *a != nm)
            .collect();
        feed.push(format!(
            "- {nm}：{}",
            if als.is_empty() {
                "（没有别称）".to_string()
            } else {
                als.join("、")
            }
        ));
    }
    let card = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    if card.trim().is_empty() {
        return (cast.clone(), String::new());
    }
    let prompt = CAST_FOLD_ASK
        .replace("__FEED__", &feed.join("\n"))
        .replace("__CARD__", &card);
    let r = match chat_plain(port, model, &prompt, 2048, 0.1) {
        Ok(r) => r,
        Err(e) => {
            return (
                cast.clone(),
                format!("别称有没有挂错人这一步没跑成（{e}），表照旧"),
            );
        }
    };
    let t = chat_text(&r);
    let mut drop: HashMap<String, HashSet<String>> = HashMap::new();
    let mut why: HashMap<(String, String), String> = HashMap::new();
    for g in groups(&t) {
        let Some(a) = g.as_array() else { continue };
        if a.len() < 2 {
            continue;
        }
        let nm = cast_short(a[0].as_str().unwrap_or(""), 12);
        if nm.is_empty() {
            continue;
        }
        let vs: Vec<String> = if let Some(arr2) = a[1].as_array() {
            arr2.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect()
        } else {
            vec![a[1].as_str().unwrap_or("").to_string()]
        };
        let rsn: String = if a.len() > 2 {
            match &a[2] {
                Value::String(x) => x.trim().chars().take(60).collect(),
                other => other.to_string().chars().take(60).collect(),
            }
        } else {
            String::new()
        };
        for x in vs {
            let x = cast_short(&x, 12);
            if x.is_empty() {
                continue;
            }
            drop.entry(nm.clone()).or_default().insert(x.clone());
            if !rsn.is_empty() {
                why.entry((nm.clone(), x)).or_insert_with(|| rsn.clone());
            }
        }
    }
    if drop.is_empty() {
        return (cast.clone(), String::new());
    }
    let mut gone: Vec<(String, String, String)> = Vec::new();
    for p in rows.iter_mut() {
        let nm = cast_short(&s(p, "name"), 12);
        let Some(want) = drop.get(&nm) else { continue };
        let als: Vec<String> = str_arr(p, "aliases");
        let keep: Vec<String> = als
            .iter()
            .filter(|a| !want.contains(&cast_short(a, 12)))
            .cloned()
            .collect();
        if keep.len() == als.len() {
            continue;
        }
        for a in &als {
            if !keep.contains(a) {
                let sn = cast_short(a, 12);
                gone.push((
                    nm.clone(),
                    sn.clone(),
                    why.get(&(nm.clone(), sn)).cloned().unwrap_or_default(),
                ));
            }
        }
        p["aliases"] = json!(keep);
    }
    if gone.is_empty() {
        return (cast.clone(), String::new());
    }
    let mut out = cast.as_object().cloned().unwrap_or_default();
    let gone_set: HashSet<String> = gone
        .iter()
        .map(|g| g.1.clone())
        .filter(|x| !x.is_empty())
        .collect();
    let mut live: HashSet<String> = HashSet::new();
    for p in &rows {
        let mut xs = vec![s(p, "name")];
        xs.extend(str_arr(p, "aliases"));
        for x in xs {
            let sn = cast_short(&x, 12);
            if !sn.is_empty() {
                live.insert(sn);
            }
        }
    }
    out.insert("people".into(), Value::Array(rows));
    let mut kept: Vec<Value> = Vec::new();
    let mut edrop: Vec<String> = Vec::new();
    for e in arr(cast, "edges") {
        let a_ = cast_short(&s(e, "a"), 12);
        let b_ = cast_short(&s(e, "b"), 12);
        let rel = s(e, "rel");
        if !a_.is_empty() && !b_.is_empty() && a_ == b_ {
            edrop.push(format!("{a_}-{rel}-{b_}（自己对自己）"));
        } else if (!a_.is_empty() && !live.contains(&a_) && gone_set.contains(&a_))
            || (!b_.is_empty() && !live.contains(&b_) && gone_set.contains(&b_))
        {
            let who = if !a_.is_empty() && !live.contains(&a_) && gone_set.contains(&a_) {
                &a_
            } else {
                &b_
            };
            edrop.push(format!("{a_}-{rel}-{b_}（{who} 已经不在册）"));
        } else {
            kept.push(e.clone());
        }
    }
    if !edrop.is_empty() {
        out.insert("edges".into(), Value::Array(kept));
    }
    let gone_desc: Vec<String> = gone
        .iter()
        .take(6)
        .map(|(nm, x, rsn)| {
            format!(
                "{nm} 行上的 {x}{}",
                if rsn.is_empty() {
                    String::new()
                } else {
                    format!("（{rsn}）")
                }
            )
        })
        .collect();
    let mut say = format!(
        "别称挂错人摘掉了 {} 个（模型判的：卡上另有其人）：{}{}",
        gone.len(),
        gone_desc.join("、"),
        if gone.len() > 6 { "等" } else { "" }
    );
    if !edrop.is_empty() {
        say += &format!(
            "；跟着摘掉挂在他们身上的关系 {} 条：{}{}",
            edrop.len(),
            edrop.iter().take(4).cloned().collect::<Vec<_>>().join("、"),
            if edrop.len() > 4 { "等" } else { "" }
        );
    }
    (Value::Object(out), say)
}

/// 旧版 `style_cast_scene`：这一段属不属于「这个身份／这条关系」。
pub fn cast_scene(
    who: &[String],
    hit: &[String],
    cast: &Value,
    kinds: Option<&[String]>,
    rel: Option<&str>,
) -> (Option<bool>, String) {
    if hit.is_empty() {
        return (
            None,
            "这段没出现表里任何人的称呼（可能表不全，也可能原文只用代词在写）".into(),
        );
    }
    if let Some(kw) = kinds.filter(|k| !k.is_empty()) {
        let names = self::kinds(cast, kw);
        if names.is_empty() {
            return (
                Some(false),
                format!("表里没有标「{}」的人——先建表或改表，不猜", kw.join("、")),
            );
        }
        let got: Vec<String> = who.iter().filter(|n| names.contains(n)).cloned().collect();
        if !got.is_empty() {
            return (
                Some(true),
                format!(
                    "在场的是{}，其中 {} 表里标的是「{}」",
                    who.join("、"),
                    got.join("、"),
                    kw.join("、")
                ),
            );
        }
        return (
            Some(false),
            format!(
                "这段在场的是{}，表里没有一个是「{}」",
                who.join("、"),
                kw.join("、")
            ),
        );
    }
    if let Some(rel) = rel.filter(|r| !r.is_empty()) {
        let pairs = rel_rows(cast, rel);
        if pairs.is_empty() {
            return (Some(false), format!("关系表里没有「{rel}」这条边"));
        }
        let hs: HashSet<&String> = hit.iter().collect();
        for (ga, gb) in &pairs {
            if ga.iter().any(|x| hs.contains(x)) && gb.iter().any(|x| hs.contains(x)) {
                return (
                    Some(true),
                    format!("这段同时出现了这条边的两头（{} 和 {}）", ga[0], gb[0]),
                );
            }
        }
        return (
            Some(false),
            format!(
                "段里出现的称呼是{}，凑不齐「{rel}」这条边的两头",
                who.join("、")
            ),
        );
    }
    (None, "没给身份也没给关系，不判".into())
}

/// 旧版 `style_cast_prompt_block`：写作/改章前按这一章真要看的东西从人物表里挑人。
#[allow(clippy::too_many_arguments)]
pub fn cast_prompt_block(
    cast: &Value,
    note: &str,
    plan: &str,
    state: &str,
    prev: &str,
    old: &str,
    max_people: usize,
    max_edges: usize,
) -> (String, Value) {
    // 选人主看本章要求、本章计划和上一章结尾；整张人物状态卡每章本来就全量注入，
    // 若拿来选人会变成“卡里所有人都在场”，连带把所有关系边都注进去。
    // 状态卡只在上面几类都没命中时兜底。
    let prev_focus: String = {
        let cs: Vec<char> = prev.chars().collect();
        let start = cs.len().saturating_sub(3000);
        cs[start..].iter().collect()
    };
    let docs0: [(&str, u32, &str); 4] = [
        (note, 8, "作者要求"),
        (plan, 4, "这一章的计划"),
        (&prev_focus, 2, "上一章结尾"),
        (old, 1, "要改的这一章"),
    ];
    let docs: Vec<(&str, u32, &str)> = docs0
        .into_iter()
        .filter(|(t, _, _)| !t.trim().is_empty())
        .collect();
    if docs.is_empty() && state.trim().is_empty() {
        return (
            String::new(),
            json!({"people": [], "edges": 0, "why": "要求、计划、上一章和人物状态都是空的，没法认人"}),
        );
    }
    let people: Vec<&Value> = arr(cast, "people")
        .iter()
        .filter(|p| !s(p, "name").is_empty())
        .collect();
    let mut kin_rows: HashMap<String, Vec<String>> = HashMap::new();
    for p in &people {
        let nm = s(p, "name");
        let mut terms: Vec<String> = vec![nm.clone()];
        terms.extend(aliases(p));
        let mut seen: HashSet<String> = HashSet::new();
        for a in terms {
            let a = cast_short(&a, 12);
            if seen.insert(a.clone()) && kin().contains(a.as_str()) {
                kin_rows.entry(a).or_default().push(nm.clone());
            }
        }
    }
    let amb_kin: HashSet<String> = kin_rows
        .iter()
        .filter(|(_, rows)| {
            let uq: HashSet<&String> = rows.iter().collect();
            uq.len() > 1
        })
        .map(|(a, _)| a.clone())
        .collect();
    let mut multi: Vec<String> = Vec::new();
    let mut amb_sorted: Vec<String> = amb_kin.iter().cloned().collect();
    amb_sorted.sort();
    for a in &amb_sorted {
        if docs
            .iter()
            .any(|(t, _, _)| style::norm(t).contains(a.as_str()))
        {
            let mut rs: Vec<String> = kin_rows.get(a).cloned().unwrap_or_default();
            rs.sort();
            rs.dedup();
            multi.push(format!("{a}→{}", rs.join("、")));
        }
    }
    let mut score: HashMap<String, u32> = HashMap::new();
    let mut where_: HashMap<String, String> = HashMap::new();
    for p in &people {
        let nm = s(p, "name");
        for (t, w, lab) in &docs {
            let tt = style::norm(t);
            let hit = aliases(p)
                .into_iter()
                .find(|a| !a.is_empty() && !amb_kin.contains(a) && tt.contains(a.as_str()))
                .unwrap_or_default();
            if !hit.is_empty() && score.get(&nm).copied().unwrap_or(0) < *w {
                score.insert(nm.clone(), *w);
                where_.insert(nm.clone(), format!("{lab}里写了「{hit}」"));
            }
        }
    }
    let mut kr_sorted: Vec<(String, Vec<String>)> = kin_rows
        .iter()
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    kr_sorted.sort_by(|a, b| a.0.cmp(&b.0));
    for (a, rows) in &kr_sorted {
        let mut rs = rows.clone();
        rs.sort();
        rs.dedup();
        if rs.len() > 1 {
            continue;
        }
        let nm = rs[0].clone();
        let p = people.iter().find(|x| s(x, "name") == nm).copied();
        let Some(p) = p else { continue };
        if score.contains_key(&nm)
            || !p
                .get("kin")
                .map(|v| v.as_bool().unwrap_or(false))
                .unwrap_or(false)
        {
            continue;
        }
        for (t, w, lab) in &docs {
            if style::norm(t).contains(a.as_str()) {
                score.insert(nm.clone(), *w);
                where_.insert(nm.clone(), format!("{lab}里用了称呼「{a}」"));
                break;
            }
        }
    }
    if score.is_empty() && !state.trim().is_empty() {
        let st = style::norm(state);
        for p in &people {
            let nm = s(p, "name");
            if aliases(p)
                .into_iter()
                .any(|a| !a.is_empty() && st.contains(a.as_str()))
            {
                score.insert(nm.clone(), 1);
                where_.insert(nm, "人物状态里提到（兜底补充）".to_string());
            }
        }
    }
    if score.is_empty() {
        return (
            String::new(),
            json!({"people": [], "edges": 0,
                   "why": "这一章的要求、计划和上一章结尾里都没出现表里任何人的称呼（人物状态卡也没匹配到）",
                   "ambiguous": multi}),
        );
    }
    let order: HashMap<String, usize> = people
        .iter()
        .enumerate()
        .filter_map(|(i, p)| Some((s(p, "name"), i)))
        .collect();
    let mut picked: Vec<String> = score.keys().cloned().collect();
    picked.sort_by(|a, b| {
        let sa = score.get(a).copied().unwrap_or(0);
        let sb = score.get(b).copied().unwrap_or(0);
        sb.cmp(&sa).then(
            order
                .get(a)
                .copied()
                .unwrap_or(999)
                .cmp(&order.get(b).copied().unwrap_or(999)),
        )
    });
    picked.truncate(max_people);
    let chosen: HashSet<String> = picked.iter().cloned().collect();
    let byname: HashMap<String, &Value> = people.iter().map(|p| (s(p, "name"), *p)).collect();
    let mut plines: Vec<String> = Vec::new();
    for nm in &picked {
        let Some(p) = byname.get(nm) else { continue };
        let mut ks: Vec<String> = str_arr(p, "kinds");
        if ks.is_empty() {
            let k = s(p, "kind");
            if !k.is_empty() {
                ks.push(k);
            }
        }
        let ks: Vec<String> = ks
            .into_iter()
            .filter(|k| !k.is_empty() && k != "不明")
            .collect();
        let mut seg = format!("- {nm}");
        let sx = s(p, "sex").trim().to_string();
        if sx == "男" || sx == "女" || sx == "双性" {
            seg += &format!("｜性别：{sx}");
        }
        if let Some(age) = p.get("age") {
            let at = match age {
                Value::String(x) => x.clone(),
                other => other.to_string(),
            };
            if !at.is_empty() {
                let cell = cast_age_cell(p);
                seg += &format!(
                    "｜年龄：{}",
                    if cell.is_empty() {
                        at.as_str()
                    } else {
                        cell.as_str()
                    }
                );
            }
        }
        if !ks.is_empty() {
            seg += &format!("｜身份：{}", ks.join("、"));
        }
        plines.push(seg);
    }
    let mut sex_map: HashMap<String, String> = HashMap::new();
    for p in &people {
        let sx = s(p, "sex").trim().to_string();
        if sx == "男" || sx == "女" {
            let nm = s(p, "name");
            if !nm.is_empty() {
                sex_map.insert(nm.clone(), sx.clone());
            }
            for al in str_arr(p, "aliases") {
                if !al.is_empty() {
                    sex_map.entry(al).or_insert_with(|| sx.clone());
                }
            }
        }
    }
    // 同一对人物（无序对）的多层关系合并成一行：第一关系为主句，第二/三层行内标注并存，
    // 不再渲染成两条看似矛盾的独立行。称呼/性别校验/选中过滤口径照旧。
    let mut pair_order: Vec<String> = Vec::new();
    let mut pair_groups: HashMap<String, Vec<Value>> = HashMap::new();
    for e in all_edges(cast) {
        let ea = s(&e, "a");
        let eb = s(&e, "b");
        let ar = s(&e, "ar");
        let br = s(&e, "br");
        if chosen.contains(&ea)
            && chosen.contains(&eb)
            && super::card_relations::relation_gender_ok(
                &ea,
                &eb,
                &ar,
                &br,
                &s(&e, "rel"),
                &sex_map,
            )
        {
            let key = if ea <= eb {
                format!("{ea}|{eb}")
            } else {
                format!("{eb}|{ea}")
            };
            if !pair_groups.contains_key(&key) {
                if pair_order.len() >= max_edges {
                    break;
                }
                pair_order.push(key.clone());
            }
            pair_groups.entry(key).or_default().push(e);
        }
    }
    let cn_of = |e: &Value| -> String {
        let ea = s(e, "a");
        let eb = s(e, "b");
        let aa = str_arr(e, "aa");
        let ba = str_arr(e, "ba");
        let mut cn = String::new();
        if !aa.is_empty() {
            cn += &format!("；{} 称 {}「{}」", ea, eb, aa.join("」「"));
        }
        if !ba.is_empty() {
            cn += &format!("；{} 称 {}「{}」", eb, ea, ba.join("」「"));
        }
        cn
    };
    let mut elines: Vec<String> = Vec::new();
    for key in &pair_order {
        let mut g = pair_groups.remove(key).unwrap_or_default();
        g.sort_by_key(|e| norm_layer(e.get("layer")));
        let first = &g[0];
        let ar = s(first, "ar");
        let br = s(first, "br");
        let mut line = format!(
            "- {} 是 {} 的{}；{} 是 {} 的{}{}{}",
            s(first, "a"),
            s(first, "b"),
            if ar.is_empty() { "（不明）" } else { &ar },
            s(first, "b"),
            s(first, "a"),
            if br.is_empty() { "（不明）" } else { &br },
            cn_of(first),
            if first.get("derived").is_some()
                && !first["derived"].is_null()
                && first["derived"] != json!(false)
            {
                "（按两头角色推出来的）"
            } else {
                ""
            }
        );
        // QCK-279：行内标注按组内相对层序（与关系图一致），不按绝对 layer 数字。
        let min_l = norm_layer(first.get("layer"));
        let mut group_layers: Vec<i64> = Vec::new();
        for e0 in &g {
            let l0 = norm_layer(e0.get("layer"));
            if !group_layers.contains(&l0) {
                group_layers.push(l0);
            }
        }
        group_layers.sort_unstable();
        for e2 in &g[1..] {
            let rel2 = s(e2, "rel");
            let rel2 = if rel2.is_empty() {
                "（不明）".to_string()
            } else {
                rel2
            };
            let l2 = norm_layer(e2.get("layer"));
            if l2 <= min_l {
                line += &format!("；并存关系：{rel2}{}", cn_of(e2));
            } else {
                let rank = group_layers
                    .iter()
                    .position(|x| *x == l2)
                    .map(|p| p + 1)
                    .unwrap_or(2);
                let ord = if rank >= 3 {
                    "第三关系"
                } else {
                    "第二关系"
                };
                line += &format!("；{ord}：{rel2}（原文明写并存）{}", cn_of(e2));
            }
        }
        elines.push(line);
    }
    let mut out: Vec<String> =
        vec!["【本书人物关系（文笔库·人物表，这一章可能用到的人）】".to_string()];
    out.extend(plines);
    if !elines.is_empty() {
        out.push("关系（以表为准）：".to_string());
        out.extend(elines.iter().cloned());
    }
    if !multi.is_empty() {
        out.push(format!(
            "注意：{} 在表里对得上不止一个人，程序没有替你指认——按上文写清楚是谁。",
            multi.join("、")
        ));
    }
    out.push("用法：写到上面这些人时，姓名、辈分、亲疏一律照这张表；称呼只能原样用关系表里「甲称乙」后面列出的词，没列出的不许自创；人物状态里提到的亲属称谓只是事实描述，不是称呼指令，更不许把一个人的称呼安到另一个人身上；关系表里的「甲称乙」只给甲本人称呼乙用；外人/旁人提到乙时，必须用这条关系里乙的身份来说（谁的妻子/女儿/父亲等），不许把甲对乙的私称套给外人；身份词/亲属称谓（谁是妻子、谁的母亲）只是称谓，不是新人物：必须落到表里对应的那个人，不许因为用了「妻子」就多写一个人；不许改名、不许改辈分、不许给表里的人新加关系。表里没列出的人按【人名池】起名，不许硬塞进表里的亲属关系。年龄栏是给到当前时点的推算值，括号里标了起算章；这一章之后又过了整年就要接着加岁，不许把出场年龄当永远不变的年龄用。".to_string());
    let why: Vec<String> = picked
        .iter()
        .map(|n| {
            format!(
                "{}（{}）",
                n,
                where_
                    .get(n)
                    .cloned()
                    .unwrap_or_else(|| "有关系的人".to_string())
            )
        })
        .collect();
    (
        out.join("\n") + "\n\n",
        json!({"people": picked, "edges": elines.len(), "ambiguous": multi, "why": why.join("；")}),
    )
}

/// 旧版 `novel_cast_block`：写作/改章要注进提示词的人物关系块。
#[allow(clippy::too_many_arguments)]
pub fn novel_cast_block(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    note: &str,
    plan: &str,
    state: &str,
    prev: &str,
    old: &str,
) -> (String, Value) {
    let Some(src) = book_src(novel_root, style_root, name) else {
        return (
            String::new(),
            json!({"people": [], "edges": 0, "why": "这本没有原始 txt（不是导入的书），对不上人物表"}),
        );
    };
    let Some(cast) = load(style_root, &src) else {
        return (
            String::new(),
            json!({"people": [], "edges": 0, "why": format!("《{name}》还没建人物表（文笔库 → 人物表 → 给这本书建）")}),
        );
    };
    // CHG-008 T-004：正式渲染路径按人物表文件推导势力表路径加载；加载警告只进日志不炸。
    let (facs, fwarns) = faction_load(&cast_file(style_root, &src));
    for w in fwarns {
        eprintln!("势力表加载警告：{w}");
    }
    // CHG-012 T-003：物品账同款加载口径（按人物表文件推导路径，警告进日志不炸）。
    let (its, iwarns) = items_load(&cast_file(style_root, &src));
    for w in iwarns {
        eprintln!("物品账加载警告：{w}");
    }
    // QCK-334：槽位表同款加载口径（按人物表文件推导路径，警告进日志不炸）。
    let (sl, swarns) = slots_load(&cast_file(style_root, &src));
    for w in swarns {
        eprintln!("槽位表加载警告：{w}");
    }
    cast_block_from_value(
        novel_root,
        name,
        &cast,
        note,
        plan,
        state,
        prev,
        old,
        true,
        Some(&facs),
        Some(&its),
        Some(&sl),
    )
}

/// `novel_cast_block` 的「load 之后」部分：把一份已在内存里的人物表渲染成提示词块。
/// advance=true 时按当前故事时钟机械推进年龄（正式表渲染路径）；advance=false 原样用传入副本
/// （QCK-274 批量排章的临时副本：年龄由补丁维护，只改内存，绝不写盘）。
#[allow(clippy::too_many_arguments)]
pub fn cast_block_from_value(
    novel_root: &Path,
    name: &str,
    cast: &Value,
    note: &str,
    plan: &str,
    state: &str,
    prev: &str,
    old: &str,
    advance: bool,
    facs: Option<&Value>,
    items: Option<&Value>,
    slots: Option<&Value>,
) -> (String, Value) {
    let mut cast = cast.clone();
    fill_sex(&mut cast, state);
    cast = sanitize_relation_gender(&cast).1;
    let mut ch_at: Option<(i64, i64)> = None;
    if advance {
        // 时间线有节点时机械推算年龄（只改内存里的派生字段，不写盘）。
        // 年龄按「本章」的故事日渲染：顺序写作时本章＝时间线末章＋1；时间线没有该章节点退回当前故事日。
        if let Some((day, cno)) = cast_story_clock(novel_root, name) {
            let tl_raw = novel::read(&novel::book_dir(novel_root, name).join(novel::TIMELINE_FILE));
            let tl = serde_json::from_str::<Value>(&tl_raw)
                .map(novel::timeline_normalize)
                .unwrap_or_else(|_| Value::Null);
            let ch_no = cno + 1;
            let ch_day = cast_chapter_story_day(&tl, ch_no, day);
            cast_age_advance(&mut cast, ch_day, ch_no);
            ch_at = Some((ch_day, ch_no));
        }
    }
    let (mut text, info) = cast_prompt_block(&cast, note, plan, state, prev, old, 14, 14);
    // QCK-331：叙事角色机械声明行——最终文本非空时最前拼一句（不调模型）；
    // 人物段取表序 nrole 非空者「名字（角色）」顿号连，势力段取 important 者标准名；
    // 某段空省略该段（分号随之省略），两段全空不加行。写章/续排/改章/排章同函数一处生效。
    if !text.is_empty() {
        if let Some(decl) = nrole_decl_line(&cast, facs) {
            text = format!("{decl}{text}");
        }
    }
    // CHG-008 T-004：势力上下文注入（纯内存渲染，不落盘）。facs=None / 空表 / 拿不到本章时点
    // 一律整段省略，其余注入一字不变。
    if let (Some(facs), Some((day, no))) = (facs, ch_at) {
        if !text.is_empty() && !arr(facs, "factions").is_empty() {
            let picked: Vec<String> = info
                .get("people")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .map(str::to_string)
                        .collect()
                })
                .unwrap_or_default();
            text = inject_faction_context(&text, &cast, facs, day, no, &picked);
        }
    }
    // CHG-012 T-003：物品账注入段（按定位加权，纯内存渲染，不落盘）。items=None /
    // 空账 / 拿不到本章时点一律整段省略，其余注入一字不变（不覆盖人物/年龄/势力既有段）。
    if let (Some(its), Some((day, no))) = (items, ch_at) {
        if !text.is_empty() && !arr(its, "items").is_empty() {
            text = inject_items_context(&text, its, day, no);
        }
    }
    // QCK-334：装备槽位注入段（结构化小数据，不注入设定长文；空表整段跳过）。
    if let Some(sl) = slots {
        if !text.is_empty() && !arr(sl, "slots").is_empty() {
            text = inject_slots_context(&text, sl);
        }
    }
    (text, info)
}

/// QCK-331：人物表 nrole / 势力表 important 的机械声明行（供 cast_block_from_value 最前拼接）。
fn nrole_decl_line(cast: &Value, facs: Option<&Value>) -> Option<String> {
    let ppl: Vec<String> = arr(cast, "people")
        .iter()
        .filter_map(|p| {
            // QCK-332：trim 后非空即拼（自定义词原词照拼），不再词表过滤
            let nr = s(p, "nrole").trim().to_string();
            if nr.is_empty() {
                return None;
            }
            let nm = s(p, "name").trim().to_string();
            if nm.is_empty() {
                return None;
            }
            Some(format!("{nm}（{nr}）"))
        })
        .collect();
    let fac_names: Vec<String> = facs
        .map(|f| arr(f, "factions").to_vec())
        .unwrap_or_default()
        .iter()
        .filter(|x| x.get("important").and_then(Value::as_bool).unwrap_or(false))
        .map(|x| s(x, "name").trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
    if ppl.is_empty() && fac_names.is_empty() {
        return None;
    }
    let mut segs: Vec<String> = Vec::new();
    if !ppl.is_empty() {
        segs.push(format!("本书叙事角色：{}", ppl.join("、")));
    }
    if !fac_names.is_empty() {
        segs.push(format!("主要势力：{}", fac_names.join("、")));
    }
    Some(format!("{}\n", segs.join("；")))
}

/// CHG-008 T-004：把势力归属折进提示词块——出场人物行尾加「｜归属：…」（按本章故事日/章号
/// 折叠 affil 事件），块尾按出场人物归属并集收 fedges 出「【势力关系】」段。
/// 上级链自顶向下「顶→…→标准名」；类型空省略类型段；链只剩自身只写标准名；多属顿号隔开。
/// parent_chain 悬空/成环→只写标准名（注入是展示，绝不因数据瑕疵炸写章）。
fn inject_faction_context(
    text: &str,
    cast: &Value,
    facs: &Value,
    day: i64,
    no: i64,
    picked: &[String],
) -> String {
    let canon = faction_canon(facs);
    let frows = arr(facs, "factions");
    let disp_of = |name: &str| -> String {
        let std = canon.get(name).cloned().unwrap_or_else(|| name.to_string());
        let ftype = frows
            .iter()
            .find(|f| s(f, "name") == std)
            .map(|f| s(f, "type").trim().to_string())
            .unwrap_or_default();
        let chain = parent_chain(facs, &std).unwrap_or_else(|_| vec![std.clone()]);
        let chain_txt = if chain.len() > 1 {
            Some(
                chain
                    .iter()
                    .rev()
                    .map(|x| x.as_str())
                    .collect::<Vec<_>>()
                    .join("→"),
            )
        } else {
            None
        };
        match (ftype.is_empty(), chain_txt) {
            (true, None) => std,
            (false, None) => format!("{std}（{ftype}）"),
            (true, Some(c)) => format!("{std}（{c}）"),
            (false, Some(c)) => format!("{std}（{ftype}·{c}）"),
        }
    };
    let byname: HashMap<String, &Value> = arr(cast, "people")
        .iter()
        .map(|p| (s(p, "name"), p))
        .collect();
    let mut affils: Vec<(String, Vec<String>)> = Vec::new();
    let mut union: Vec<String> = Vec::new();
    for nm in picked {
        let Some(rec) = byname.get(nm) else { continue };
        let affs: Vec<String> = affil_current(rec, day, no)
            .into_iter()
            .map(|f| canon.get(&f).cloned().unwrap_or(f))
            .collect();
        for f in &affs {
            if !union.contains(f) {
                union.push(f.clone());
            }
        }
        affils.push((nm.clone(), affs));
    }
    if union.is_empty() {
        return text.to_string();
    }
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    for (nm, affs) in &affils {
        if affs.is_empty() {
            continue;
        }
        let prefix = format!("- {nm}");
        if let Some(l) = lines.iter_mut().find(|l| {
            l.strip_prefix(&prefix)
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('｜'))
        }) {
            let disp: Vec<String> = affs.iter().map(|f| disp_of(f)).collect();
            *l = format!("{l}｜归属：{}", disp.join("、"));
        }
    }
    let mut rel_lines: Vec<String> = Vec::new();
    for e in arr(facs, "fedges") {
        let a = canon.get(&s(e, "a")).cloned().unwrap_or_else(|| s(e, "a"));
        let b = canon.get(&s(e, "b")).cloned().unwrap_or_else(|| s(e, "b"));
        let rel = s(e, "rel");
        if !rel.is_empty() && union.contains(&a) && union.contains(&b) {
            rel_lines.push(format!("- {a}—{rel}—{b}"));
        }
    }
    let mut out = lines.join(
        "
",
    );
    if !rel_lines.is_empty() {
        out.push_str(
            "

【势力关系】
",
        );
        out.push_str(&rel_lines.join(
            "
",
        ));
    }
    out.push_str(
        "

",
    );
    out
}

/// QCK-274：用人物表临时副本渲染提示词块（不做正式时钟推算，年龄以副本上的推进值为准）。
#[allow(clippy::too_many_arguments)]
pub fn novel_cast_block_temp(
    novel_root: &Path,
    name: &str,
    cast: &Value,
    note: &str,
    plan: &str,
    state: &str,
    prev: &str,
    old: &str,
) -> (String, Value) {
    cast_block_from_value(
        novel_root, name, cast, note, plan, state, prev, old, false, None, None, None,
    )
}

/// CHG-012 T-003：把物品账按定位加权注到提示词块尾（REQ-007）。
/// 贯穿/重要＝整行（名＋类目＋品级＋当前数量/状态/所在＋持有者＋归属人＋描述＋定位），
/// 贯穿组内按排名升序；普通＝短行（名｜当前状态）；可有可无＝不注入；
/// 空账→整段省略；当前值一律按 (day,no) 机械折叠（fold_item_current），不读死列。
/// 本段只追加在既有块尾，绝不覆盖人物/年龄/势力既有段。
pub fn inject_items_context(text: &str, items: &Value, day: i64, no: i64) -> String {
    let rows = arr(items, "items");
    if rows.is_empty() {
        return text.to_string();
    }
    let mut full: Vec<(i64, usize, String)> = Vec::new();
    let mut short: Vec<String> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let pos = item_norm_pos(&s(row, "pos"));
        if pos == "可有可无" {
            continue;
        }
        let (cur, _) = fold_item_current(row, day, no);
        let nm = s(row, "name");
        if pos == "贯穿" || pos == "重要" {
            let mut seg: Vec<String> = vec![nm.clone(), s(row, "cat")];
            let g = s(row, "grade");
            if !g.trim().is_empty() {
                seg.push(g);
            }
            seg.push(format!("数量{}", i64_of(&cur, "qty")));
            let st = s(&cur, "state");
            if !st.is_empty() {
                seg.push(st);
            }
            let wh = s(&cur, "where");
            if !wh.is_empty() {
                seg.push(wh);
            }
            let hs = str_arr(&cur, "holders");
            seg.push(format!(
                "持有：{}",
                if hs.is_empty() {
                    "无人".to_string()
                } else {
                    hs.join("、")
                }
            ));
            if let Some(o) = row.get("owner").filter(|o| o.is_object()) {
                seg.push(format!(
                    "归属：{}({})",
                    s(o, "name"),
                    if s(o, "type") == "faction" {
                        "势力"
                    } else {
                        "人物"
                    }
                ));
            }
            let d = s(row, "desc");
            if !d.trim().is_empty() {
                seg.push(cast_short(&d, 60));
            }
            seg.push(format!("{pos}·第{}名", i64_of(row, "rank")));
            full.push((i64_of(row, "rank"), i, seg.join("｜")));
        } else {
            let st = s(&cur, "state");
            short.push(format!("- {nm}｜{st}"));
        }
    }
    if full.is_empty() && short.is_empty() {
        return text.to_string();
    }
    // 贯穿/重要按排名升序（同排名按表内原序，机械稳定）
    full.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut out = text.to_string();
    out.push_str("\n\n【物品账】\n");
    for (_, _, l) in &full {
        out.push_str(&format!("- {l}\n"));
    }
    for l in &short {
        out.push_str(&format!("{l}\n"));
    }
    out.trim_end_matches('\n').to_string()
}

/// QCK-334：把装备槽位小表＋占用清单注到提示词块尾（照 inject_items_context 口径）。
/// 内容为槽位定义行（名｜容量｜适用｜例外）＋占用清单（人物：槽位→占用(物品)/空/？），
/// 结构化小数据，不注入设定长文；空表整段省略；只追加块尾，绝不覆盖既有段。
pub fn inject_slots_context(text: &str, slots: &Value) -> String {
    let body = slots_view_text(slots);
    if body.is_empty() {
        return text.to_string();
    }
    let mut out = text.to_string();
    out.push('\n');
    out.push_str(&body);
    out
}

/// QCK-274：初始化人物表临时副本：载入正式表后按当前故事时钟机械推进一次年龄，
/// 并记下 `plan_as_of_no`（推进到的章号）。只改内存，绝不写盘；拿不到表返回 None。
pub fn novel_cast_temp_copy(novel_root: &Path, style_root: &Path, name: &str) -> Option<Value> {
    let src = book_src(novel_root, style_root, name)?;
    let mut cast = load(style_root, &src)?;
    fill_sex(&mut cast, "");
    cast = sanitize_relation_gender(&cast).1;
    if let Some((day, cno)) = cast_story_clock(novel_root, name) {
        let tl_raw = novel::read(&novel::book_dir(novel_root, name).join(novel::TIMELINE_FILE));
        let tl = serde_json::from_str::<Value>(&tl_raw)
            .map(novel::timeline_normalize)
            .unwrap_or_else(|_| Value::Null);
        let ch_no = cno + 1;
        let ch_day = cast_chapter_story_day(&tl, ch_no, day);
        cast_age_advance(&mut cast, ch_day, ch_no);
        cast["plan_as_of_no"] = json!(ch_no);
    }
    Some(cast)
}

/// 旧版 `cast_graph_render` → (Mermaid, DOT, 说明)。默认图（关系表视图主图）只画每对的最小层边
/// （每对最小层＝该对第一关系；无血亲/明面关系的对由其最低层边充当第一关系，不再整对消失）。
pub fn graph_render(cast: &Value) -> (String, String, String) {
    let (mm, dt, note, _) = graph_render_with(cast, false);
    (mm, dt, note)
}

/// 全图层版：高于该对最小层的边用虚线并按相对层序后缀「（第二关系）」「（第三关系）」。
/// 第 4 个返回值＝存在某对有高于该对最小层的边（真正有第二关系）。
pub fn graph_render_all(cast: &Value) -> (String, String, String, bool) {
    graph_render_with(cast, true)
}

fn graph_render_with(cast: &Value, all: bool) -> (String, String, String, bool) {
    let people: Vec<&Value> = arr(cast, "people")
        .iter()
        .filter(|p| !s(p, "name").trim().is_empty())
        .collect();
    let mut nid: HashMap<String, String> = HashMap::new();
    let mut nodes: Vec<(String, String)> = Vec::new();
    for p in people {
        let nm: String = s(p, "name")
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        if nm.is_empty() || nid.contains_key(&nm) {
            continue;
        }
        let mut seg: Vec<String> = vec![cast_short(&nm, 16)];
        let age = s(p, "age");
        if !age.is_empty() {
            seg.push(format!("年龄{}", cast_short(&age, 10)));
        }
        let ks: Vec<String> = person_kinds(cast, &nm)
            .into_iter()
            .filter(|k| !k.is_empty())
            .collect();
        if !ks.is_empty() {
            seg.push(cast_short(
                &ks.iter().take(4).cloned().collect::<Vec<_>>().join("、"),
                28,
            ));
        }
        let id = format!("n{}", nodes.len());
        nid.insert(nm, id.clone());
        nodes.push((id, seg.join("｜")));
    }
    let mut edges: Vec<(String, String, String, bool, bool)> = Vec::new();
    let mut edge_roles: Vec<(String, String)> = Vec::new();
    let mut seen: HashSet<(String, String, String, bool, bool)> = HashSet::new();
    let mut dangling = 0usize;
    let mut has_secondary = false;
    // QCK-279：每对最小层＝该对第一关系（纯机械 layer 运算，不按关系词判层）。
    // 默认图只画每对最小层边——无血亲/明面关系的对也画出其第一关系，不再整对消失。
    let edges_all = all_edges(cast);
    let pair_key = |a: &str, b: &str| -> Option<String> {
        if a.is_empty() || b.is_empty() || a == b {
            return None;
        }
        Some(if a <= b {
            format!("{a}|{b}")
        } else {
            format!("{b}|{a}")
        })
    };
    let mut pair_min: HashMap<String, i64> = HashMap::new();
    let mut pair_layers: HashMap<String, Vec<i64>> = HashMap::new();
    for e in &edges_all {
        let a: String = s(e, "a").chars().filter(|c| !c.is_whitespace()).collect();
        let b: String = s(e, "b").chars().filter(|c| !c.is_whitespace()).collect();
        let Some(key) = pair_key(&a, &b) else {
            continue;
        };
        let layer = norm_layer(e.get("layer"));
        match pair_min.get_mut(&key) {
            Some(m) => *m = (*m).min(layer),
            None => {
                pair_min.insert(key.clone(), layer);
            }
        }
        let lv = pair_layers.entry(key).or_default();
        if !lv.contains(&layer) {
            lv.push(layer);
        }
    }
    for lv in pair_layers.values_mut() {
        lv.sort_unstable();
    }
    for e in &edges_all {
        let layer = norm_layer(e.get("layer"));
        let a: String = s(e, "a").chars().filter(|c| !c.is_whitespace()).collect();
        let b: String = s(e, "b").chars().filter(|c| !c.is_whitespace()).collect();
        let key = pair_key(&a, &b);
        let pmin = key
            .as_ref()
            .and_then(|k| pair_min.get(k))
            .copied()
            .unwrap_or(1);
        let is_first = layer <= pmin;
        if !all && !is_first {
            continue;
        }
        let (Some(ia), Some(ib)) = (nid.get(&a), nid.get(&b)) else {
            dangling += 1;
            continue;
        };
        if a == b {
            dangling += 1;
            continue;
        }
        if !is_first {
            has_secondary = true;
        }
        let mut lab = s(&e, "rel").trim().to_string();
        if lab.is_empty() {
            let ar = s(&e, "ar");
            let br = s(&e, "br");
            lab = format!(
                "{}→{}",
                cast_short(if ar.is_empty() { "?" } else { &ar }, 10),
                cast_short(if br.is_empty() { "?" } else { &br }, 10)
            );
        }
        let der = e
            .get("derived")
            .map(|v| !v.is_null() && v != &json!(false))
            .unwrap_or(false);
        if der {
            lab += "（推）";
        }
        // 相对层序标注：该对去重升序层里排第 2 →「（第二关系）」、第 3 →「（第三关系）」，
        // 不按绝对 layer 数字（避免无亲缘对 [2,3] 把第 2 关系误标第三）。
        let rank = key
            .as_ref()
            .and_then(|k| pair_layers.get(k))
            .and_then(|v| v.iter().position(|x| *x == layer))
            .map(|p| p + 1)
            .unwrap_or(1);
        let layer_tag = if is_first {
            ""
        } else if rank >= 3 {
            "（第三关系）"
        } else {
            "（第二关系）"
        };
        let lab = if layer_tag.is_empty() {
            cast_short(&lab, 24)
        } else {
            format!("{}{}", cast_short(&lab, 18), layer_tag)
        };
        let dashed = der || !is_first;
        let key = (ia.clone(), ib.clone(), lab.clone(), der, dashed);
        if !seen.insert(key.clone()) {
            continue;
        }
        edges.push((ia.clone(), ib.clone(), lab, der, dashed));
        edge_roles.push((cast_short(&s(&e, "ar"), 10), cast_short(&s(&e, "br"), 10)));
    }
    let q = |x: &str| x.replace('"', "'");
    let mut mm = vec!["graph TD".to_string()];
    for (i, lab) in &nodes {
        mm.push(format!("    {}[\"{}\"]", i, q(lab).replace('｜', "<br/>")));
    }
    for (i, (a, b, lab, der, dashed)) in edges.iter().enumerate() {
        mm.push(format!(
            "    {} {}|\"{}\"| {}",
            a,
            if *dashed { "-.->" } else { "-->" },
            q(lab),
            b
        ));
        if !*der {
            if let Some((ar, br)) = edge_roles.get(i) {
                if !ar.is_empty() || !br.is_empty() {
                    let cl = |x: &str| x.replace(' ', "_").replace('\n', "_");
                    mm.push(format!("    %%roles ar={} br={}", cl(ar), cl(br)));
                }
            }
        }
    }
    let mut dt = vec![
        "digraph cast {".to_string(),
        "    rankdir=TB;".into(),
        "    node [shape=box, fontname=\"Sans\"];".into(),
        "    edge [fontname=\"Sans\", fontsize=10];".into(),
    ];
    for (i, lab) in &nodes {
        dt.push(format!(
            "    {} [label=\"{}\"];",
            i,
            q(lab).replace('"', "\\\"")
        ));
    }
    for (a, b, lab, der, dashed) in &edges {
        let mut attr = String::new();
        if *dashed {
            attr += ", style=dashed";
        }
        if *der {
            attr += ", fontcolor=gray60";
        }
        dt.push(format!(
            "    {} -> {} [label=\"{}\"{}];",
            a,
            b,
            q(lab),
            attr
        ));
    }
    dt.push("}".into());
    let note = if dangling > 0 {
        format!("有 {dangling} 条边的两头不在人物表里，图上画不出来。")
    } else if nodes.is_empty() {
        "这张表里还没有人。".into()
    } else {
        String::new()
    };
    (
        mm.join("\n") + "\n",
        dt.join("\n") + "\n",
        note,
        has_secondary,
    )
}

/// 旧版 `cast_kin_dangling`：人物状态或人物表里写了称呼、但册内没有中间那一代 → 提醒列表。
pub fn kin_dangling(state_txt: &str, cast: &Value) -> Vec<String> {
    let txt = state_txt;
    let tbl = cast_kin_words(cast);
    if txt.trim().is_empty() && tbl.trim().is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    for (words, need) in [
        (&KIN_NEEDS_SON[..], "儿子"),
        (&KIN_NEEDS_DAUGHTER[..], "女儿"),
    ] {
        let mut hit: Vec<&str> = words.iter().copied().filter(|w| txt.contains(w)).collect();
        for w in words {
            if tbl.contains(w) && !hit.contains(w) {
                hit.push(w);
            }
        }
        if !hit.is_empty() && !txt.contains(need) && !tbl.contains(need) {
            out.push(format!(
                "人物状态或人物表里写了{}这类称呼，可册内没有「{}」这一代——写这一章时别自己补一个出来，补出来的必须跟册内的人对得上",
                hit.join("、"), need
            ));
        }
    }
    out
}

// ---------------------------------------------------------------- CHG-008 T-004 势力注入单测

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_root(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let d =
            std::env::temp_dir().join(format!("chg008-inj-{tag}-{}-{nanos}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    const BOOK: &str = "测试书甲";

    /// 时间线：已发生 ch1（故事日2）/ch2（故事日5）；渲染时本章＝ch3，
    /// 时间线无 ch3 节点 → 退回 current.day。cur_day 由夹具参数定。
    fn write_timeline(root: &Path, cur_day: i64) {
        let dir = novel::book_dir(root, BOOK);
        std::fs::create_dir_all(&dir).unwrap();
        let tl = json!({
            "current": {"day": cur_day, "time": "", "place": ""},
            "events": [
                {"chapter": 1, "day": 2, "event": "起事"},
                {"chapter": 2, "day": 5, "event": "对峙"}
            ]
        });
        std::fs::write(
            dir.join(novel::TIMELINE_FILE),
            serde_json::to_string_pretty(&tl).unwrap(),
        )
        .unwrap();
    }

    fn fac_fixture() -> Value {
        json!({
            "kind": "factions", "book": "", "key": "", "title": "", "ts": 0, "schema": 1,
            "factions": [
                {"name":"势力甲","aliases":[],"type":"门派","parent":"","desc":"","n":0,"cues":[],"src":"明写"},
                {"name":"势力乙","aliases":[],"type":"宗门","parent":"势力甲","desc":"","n":0,"cues":[],"src":"明写"},
                {"name":"势力丙","aliases":[],"type":"分舵","parent":"势力乙","desc":"","n":0,"cues":[],"src":"明写"},
                {"name":"势力丁","aliases":[],"type":"","parent":"","desc":"","n":0,"cues":[],"src":"明写"}
            ],
            "fedges": [
                {"a":"势力甲","b":"势力乙","rel":"统属","n":0,"cues":[],"src":"明写"},
                {"a":"势力乙","b":"势力丙","rel":"合作","n":0,"cues":[],"src":"明写"},
                {"a":"势力丙","b":"势力丁","rel":"敌对","n":0,"cues":[],"src":"明写"}
            ],
            "note": ""
        })
    }

    fn cast_fixture() -> Value {
        json!({
            "people": [
                {"name":"人物甲","sex":"男","affil":[{"f":"势力丙","act":"加入","day":4,"no":2}]},
                {"name":"人物乙","sex":"女","affil":[{"f":"势力乙","act":"加入","day":4,"no":2}]}
            ],
            "edges": []
        })
    }

    #[test]
    fn 注入_有表有事件_人物行尾归属加势力关系段() {
        let root = tmp_root("hit");
        write_timeline(&root, 5);
        let (text, _info) = cast_block_from_value(
            &root,
            BOOK,
            &cast_fixture(),
            "本章要求：写人物甲与人物乙的对峙",
            "",
            "",
            "",
            "",
            true,
            Some(&fac_fixture()),
            None,
            None,
        );
        // 归属折进人物行尾；链自顶向下、类型进括号
        assert!(
            text.contains("- 人物甲｜性别：男｜归属：势力丙（分舵·势力甲→势力乙→势力丙）"),
            "甲行尾归属不符：\n{text}"
        );
        assert!(
            text.contains("- 人物乙｜性别：女｜归属：势力乙（宗门·势力甲→势力乙）"),
            "乙行尾归属不符：\n{text}"
        );
        // 势力关系段只收两端都在归属并集（丙、乙）里的边
        assert!(text.contains("【势力关系】"), "缺势力关系段：\n{text}");
        assert!(
            text.contains("- 势力乙—合作—势力丙"),
            "命中边未渲染：\n{text}"
        );
        assert!(
            !text.contains("- 势力甲—统属—势力乙"),
            "未命中边混入：\n{text}"
        );
        assert!(
            !text.contains("- 势力丙—敌对—势力丁"),
            "未命中边混入：\n{text}"
        );
        // 既有段落不被动：用法口径行仍在
        assert!(
            text.contains("【本书人物关系（文笔库·人物表"),
            "原有人物块头丢失"
        );
        assert!(text.contains("用法：写到上面这些人时"), "既有用法段被覆盖");
    }

    #[test]
    fn 注入_空表或None整段省略其余不变() {
        let root = tmp_root("nil");
        write_timeline(&root, 5);
        let args = |facs: Option<&Value>| {
            cast_block_from_value(
                &root,
                BOOK,
                &cast_fixture(),
                "本章要求：写人物甲与人物乙的对峙",
                "",
                "",
                "",
                "",
                true,
                facs,
                None,
                None,
            )
            .0
        };
        let none = args(None);
        let empty = args(Some(&faction_empty()));
        assert_eq!(none, empty, "None 与空表渲染必须一致");
        assert!(
            !none.contains("势力") && !none.contains("归属"),
            "势力字样漏出：\n{none}"
        );
        // 空表骨架的 factions 为空：即便传 Some 也不出任何势力内容
        let hit = args(Some(&fac_fixture()));
        assert!(hit.contains("归属："), "对照组应注入——夹具失效？");
        assert_ne!(none, hit);
        // 人物/用法等既有内容本身没被顺手改动
        assert!(none.contains("- 人物甲｜性别：男") && none.contains("- 人物乙｜性别：女"));
    }

    #[test]
    fn 注入_时间线缺该章节点退回当前故事日仍渲染归属() {
        let root = tmp_root("fb");
        // 时间线只到 ch2（故事日5），current.day=9：本章 ch3 无节点 → ch_day 兜底 9。
        write_timeline(&root, 9);
        let mut cast = cast_fixture();
        // 甲在故事日6（>5 且 ≤9）新入势力丁：只有兜底口径取到 9 才会折进这条
        cast["people"][0]["affil"] = json!([
            {"f":"势力丙","act":"加入","day":4,"no":2},
            {"f":"势力丁","act":"加入","day":6,"no":3},
            {"f":"势力甲","act":"加入","day":11,"no":4}
        ]);
        let (text, _info) = cast_block_from_value(
            &root,
            BOOK,
            &cast,
            "本章要求：写人物甲与人物乙的对峙",
            "",
            "",
            "",
            "",
            true,
            Some(&fac_fixture()),
            None,
            None,
        );
        assert!(
            text.contains("归属：势力丙（分舵·势力甲→势力乙→势力丙）、势力丁"),
            "兜底故事日下归属未按序渲染：\n{text}"
        );
        // 势力丁无类型无上级：只写标准名（顿号多属并排）
        assert!(
            !text.contains("势力丁（"),
            "无类型无上级不应带括号：\n{text}"
        );
        // day=11 的未来事件不进本章折叠
        assert!(
            !text.contains("势力甲（门派）"),
            "晚于本章时点的加入事件被提前折入：\n{text}"
        );
    }

    // ---------------------------------------------------------------- CHG-012 T-003 物品注入单测

    fn items_fixture() -> Value {
        json!({
            "kind": "items", "book": "", "key": "", "title": "", "ts": 0, "schema": 1, "note": "",
            "items": [
                {"name":"物品甲","cat":"器物","grade":"品级一","qty0":2,"state0":"完好","where0":"背包",
                 "holders":["人物甲"],"owner":{"type":"person","name":"人物甲"},"desc":"描述甲","pos":"贯穿","rank":3,"note":"",
                 "events":[{"day":4,"no":2,"act":"消耗","dq":-1,"cue":"依据"},{"day":5,"no":3,"act":"磨损","state_to":"磨损","cue":"依据"}]},
                {"name":"物品乙","cat":"名册","grade":"","qty0":1,"state0":"封存","where0":"存放",
                 "holders":[],"owner":{"type":"faction","name":"势力甲"},"desc":"","pos":"重要","rank":1,"note":"","events":[]},
                {"name":"物品丙","cat":"消耗品","grade":"","qty0":9,"state0":"完好","where0":"背包",
                 "holders":["人物乙"],"owner":null,"desc":"","pos":"普通","rank":0,"note":"","events":[]},
                {"name":"物品丁","cat":"器物","grade":"","qty0":1,"state0":"完好","where0":"背包",
                 "holders":[],"owner":null,"desc":"","pos":"可有可无","rank":0,"note":"","events":[]}
            ]
        })
    }

    #[test]
    fn 物品注入_定位加权整行短行与省略() {
        let out = inject_items_context("前块内容", &items_fixture(), 5, 3);
        assert!(out.starts_with("前块内容"), "既有内容必须原样在前");
        assert!(out.contains("【物品账】"), "缺物品账段：\n{out}");
        let yi = out.find("- 物品乙").expect("重要整行缺失");
        let jia = out.find("- 物品甲").expect("贯穿整行缺失");
        assert!(yi < jia, "排名升序不符：\n{out}");
        let jia_line = out[jia..].lines().next().unwrap();
        assert!(jia_line.contains("数量1"), "折叠数量不符：{jia_line}");
        assert!(jia_line.contains("磨损"), "状态折叠不符：{jia_line}");
        assert!(jia_line.contains("持有：人物甲"), "持有者不符：{jia_line}");
        assert!(
            jia_line.contains("归属：人物甲(人物)"),
            "归属不符：{jia_line}"
        );
        assert!(
            jia_line.contains("品级一")
                && jia_line.contains("描述甲")
                && jia_line.contains("贯穿·第3名"),
            "整行字段缺项：{jia_line}"
        );
        let yi_line = out[yi..].lines().next().unwrap();
        assert!(
            yi_line.contains("归属：势力甲(势力)"),
            "势力归属口径不符：{yi_line}"
        );
        assert!(out.contains("- 物品丙｜完好"), "普通短行不符：\n{out}");
        assert!(!out.contains("物品丁"), "可有可无不应注入：\n{out}");
    }

    #[test]
    fn 物品注入_空账与全无注入路整段省略() {
        let t = "既有块内容".to_string();
        assert_eq!(
            inject_items_context(&t, &items_empty(), 5, 3),
            t,
            "空账必须整段省略"
        );
        let only_disp = json!({"items":[{"name":"物品丁","pos":"可有可无","qty0":1,"state0":"完好","where0":"背包","holders":[],"events":[]}]});
        assert_eq!(
            inject_items_context(&t, &only_disp, 5, 3),
            t,
            "全是可有可无也应省略"
        );
    }

    #[test]
    fn 物品注入_挂进cast_block后不覆盖人物与势力既有段() {
        let root = tmp_root("items-block");
        write_timeline(&root, 5);
        let (text, _info) = cast_block_from_value(
            &root,
            BOOK,
            &cast_fixture(),
            "本章要求：写人物甲与人物乙的对峙",
            "",
            "",
            "",
            "",
            true,
            Some(&fac_fixture()),
            Some(&items_fixture()),
            None,
        );
        assert!(
            text.contains("- 人物甲｜性别：男｜归属：势力丙（分舵·势力甲→势力乙→势力丙）"),
            "人物/势力既有段被改动：\n{text}"
        );
        assert!(text.contains("【势力关系】"), "势力关系段缺失：\n{text}");
        assert!(text.contains("【物品账】"), "物品账段缺失：\n{text}");
        assert!(
            text.find("【势力关系】").unwrap() < text.find("【物品账】").unwrap(),
            "物品段应在势力段之后：\n{text}"
        );
    }
}

#[cfg(test)]
mod qck331_nrole_decl_tests {
    use super::*;

    #[test]
    fn 声明行有值出句表序顿号连() {
        let cast = json!({"people": [
            {"name": "人物甲", "nrole": "男主"},
            {"name": "路人", "nrole": ""},
            {"name": "人物乙", "nrole": "女主"},
            {"name": "人物丙", "nrole": "反派越界"},
        ]});
        let facs = json!({"factions": [
            {"name": "势力乙", "important": true},
            {"name": "势力甲", "important": true},
            {"name": "势力丙"},
        ]});
        let d = nrole_decl_line(&cast, Some(&facs)).unwrap();
        // 表序（甲在乙前）；QCK-332：词表外自定义词原词照拼；势力按表序
        assert_eq!(
            d,
            "本书叙事角色：人物甲（男主）、人物乙（女主）、人物丙（反派越界）；主要势力：势力乙、势力甲\n"
        );
    }

    /// QCK-332：自定义词（九词外）在声明行原词照拼，不再被词表过滤吞掉。
    #[test]
    fn 声明行自定义词原词照拼() {
        let cast = json!({"people": [
            {"name": "人物甲", "nrole": " 白月光 "},
            {"name": "人物乙", "nrole": "   "}
        ]});
        let d = nrole_decl_line(&cast, None).unwrap();
        assert_eq!(
            d, "本书叙事角色：人物甲（白月光）\n",
            "trim 后原词照拼，全空白＝无值：{d}"
        );
    }

    #[test]
    fn 声明行单段空省略该段与分号() {
        let cast0 = json!({"people": [{"name": "人物甲"}]});
        let facs = json!({"factions": [{"name": "势力甲", "important": true}]});
        assert_eq!(
            nrole_decl_line(&cast0, Some(&facs)).unwrap(),
            "主要势力：势力甲\n",
            "人物段空＝整段省略（含『本书叙事角色：』前缀），分号随之省略"
        );
    }

    #[test]
    fn 声明行势力空省略分号() {
        let cast = json!({"people": [{"name": "人物甲", "nrole": "主角"}]});
        assert_eq!(
            nrole_decl_line(&cast, Some(&json!({"factions": []}))).unwrap(),
            "本书叙事角色：人物甲（主角）\n"
        );
    }

    #[test]
    fn 声明行两段全空不加行() {
        let cast = json!({"people": [{"name": "人物甲", "nrole": "  "}]});
        assert_eq!(nrole_decl_line(&cast, None), None);
        let facs = json!({"factions": [{"name": "势力甲"}]});
        assert_eq!(nrole_decl_line(&json!({"people": []}), Some(&facs)), None);
    }
}
