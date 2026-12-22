//! n16::novel_req_hard
use super::*;

// ---------------------------------------------------------------- 函数

/// 旧版 `novel_req_hard`：验收里"铁定没做到"的那几条。
pub fn novel_req_hard(audit: &[Value]) -> Vec<Value> {
    audit
        .iter()
        .filter(|d| py_truthy(&d["hard"]))
        .cloned()
        .collect()
}

/// 旧版 `novel_req_soft`：模型说没做到、可字面线索明明在稿子里——这种不拦，只写进报告。
pub fn novel_req_soft(audit: &[Value]) -> Vec<Value> {
    audit
        .iter()
        .filter(|d| py_truthy(&d["bad"]) && !py_truthy(&d["hard"]))
        .cloned()
        .collect()
}

/// 旧版 `novel_req_soft_txt`：把'只提醒不拦'的那几条列出来，必须带它自己的判词：
/// 这里面既有「写得不够」也有「没写但字样还在」，统一写成"判写得不够"就是程序在谎报。
pub fn novel_req_soft_txt(soft: &[Value]) -> String {
    fn lbl(d: &Value) -> String {
        // 「判「做到了」：抄的那句找不到」这种自相矛盾的话不要写出来（2026-11-05 真跑）
        if d["verdict"].as_str() == Some("做到了") && py_truthy(&d["bad"]) {
            return "做到了却拿不出证据".to_string();
        }
        d["verdict"].as_str().unwrap_or("").to_string()
    }
    soft.iter()
        .map(|d| {
            let why = d["why"].as_str().unwrap_or("");
            let why = if why.is_empty() { "没给理由" } else { why };
            format!(
                "{}〔判「{}」：{}〕",
                tchars(d["text"].as_str().unwrap_or(""), 22),
                lbl(d),
                tchars(why, 36)
            )
        })
        .collect::<Vec<_>>()
        .join("；")
}

/// 旧版 `novel_req_score`：实现度＝做到的条数／能核对的条数。验收模型没答的那几条不进分母（那是它的锅）。
/// 在 ≤8 条的清单上 95% 约等于"一条都不许多"：6 条里缺 1 条就只剩 83%。
pub fn novel_req_score(audit: &[Value]) -> (f64, usize, usize) {
    let judged: Vec<&Value> = audit
        .iter()
        .filter(|d| d["verdict"].as_str() != Some("没答"))
        .collect();
    if judged.is_empty() {
        return (1.0, 0, 0);
    }
    let done = judged.iter().filter(|d| !py_truthy(&d["bad"])).count();
    (done as f64 / judged.len() as f64, done, judged.len())
}

// `_cast_kin_words` 已在 cast.rs 实现（cast_mod::cast_kin_words），此处按约定跳过。
// `cast_kin_dangling` 已在 novel/rt.rs 有 shim（super::cast_kin_dangling），此处按约定跳过。

fn scope_has_any(scope: &str, words: &[&str]) -> bool {
    words.iter().any(|w| !w.is_empty() && scope.contains(w))
}

fn cast_person_in_scope(cast: &Value, scope: &str) -> bool {
    let Some(people) = cast["people"].as_array() else {
        return false;
    };
    people.iter().any(|p| {
        let name = p["name"].as_str().unwrap_or("").trim();
        if !name.is_empty() && scope.contains(name) {
            return true;
        }
        p["aliases"].as_array().into_iter().flatten().any(|a| {
            let a = a.as_str().unwrap_or("").trim();
            a.chars().count() >= 2 && scope.contains(a)
        })
    })
}

/// 只把本章正文/计划/要求里确实出现的人物交给验收：整份人物状态里没出场的人不占提示词。
fn state_people_in_scope(state_txt: &str, cast: &Value, scope_text: &str) -> Vec<String> {
    let scope = scope_text.trim();
    if scope.is_empty() {
        return Vec::new();
    }
    state_people(state_txt)
        .iter()
        .filter_map(|p| {
            let nm = disp(&p["name"]).trim().to_string();
            if nm.is_empty() {
                return None;
            }
            let mut hit = scope.contains(&nm);
            if !hit {
                if let Some(people) = cast["people"].as_array() {
                    hit = people.iter().any(|cp| {
                        cp["name"].as_str().unwrap_or("").trim() == nm
                            && cp["aliases"]
                                .as_array()
                                .into_iter()
                                .flatten()
                                .filter_map(|a| a.as_str())
                                .filter(|a| a.trim().chars().count() >= 2)
                                .any(|a| scope.contains(a.trim()))
                    });
                }
            }
            if !hit {
                return None;
            }
            let sex0 = p["sex"].as_str().unwrap_or("").trim().to_string();
            let sex = if sex0.is_empty() {
                "性别不明".to_string()
            } else {
                sex0
            };
            let role0 = p["role"].as_str().unwrap_or("").trim().to_string();
            let role = if role0.is_empty() {
                "身份不明".to_string()
            } else {
                role0
            };
            Some(format!("{}（{}；{}）", nm, sex, role))
        })
        .collect()
}

/// 旧版 `novel_card_items`：把记忆卡里已经定死的事实也切成检查点，跟作者点名的要求走同一道验收
/// （2026-10-29 他的原话："写完/让模型改某个章节后，让其核对内容是否和记忆卡及计划章节的
/// 概述是否对的上，对不上就让其修改"）。只挑当得了事实核的两类：
/// 人物状态里在场的人——名字和身份不许换（本地 9B 写着写着把妈写成姐是常态）。
/// 故事线的「下一章接点」不再进验收：它是可能过期的锚，曾让连续几章都从
/// "端着果盘走进来"那一幕开头（2026-12-06）。开头由模型看上一章正文结尾自己判断。
/// 设定卡那种腔调/世界观描述没法逐条判"有没有写出来"，不进来凑数分母。
pub fn novel_card_items(name: &str, n: i64, scope_text: &str) -> Vec<Value> {
    let d = _novel_dir(name);
    let mut out: Vec<String> = Vec::new();
    let state_txt = _read(&d.join("人物状态.md"));
    // 关系表要一起查：婆媳那条边只活在表里，人物状态里没有（2026-12-10 实测）
    let (_anchor, cast) = novel_cast_load(name);
    let cast_v: Value = cast.unwrap_or_else(|| json!({}));
    let scope = scope_text.trim();
    let who = state_people_in_scope(&state_txt, &cast_v, scope);
    let kin_scope = scope_has_any(scope, &cast_mod::KIN_COMPOUND)
        || scope_has_any(scope, &cast_mod::KIN_NEEDS_SON)
        || scope_has_any(scope, &cast_mod::KIN_NEEDS_DAUGHTER)
        || scope.contains("儿子")
        || scope.contains("女儿");
    let cast_scope = !who.is_empty() || kin_scope || cast_person_in_scope(&cast_v, scope);
    // 性别要跟着名字一起交出去：验收模型手里没有性别，就判不出「父女」被写成「父子」
    if !who.is_empty() {
        out.push(format!(
            "这几个人还是这几个人，名字和身份都不许换：{}",
            who.iter().take(5).cloned().collect::<Vec<_>>().join(" ")
        ));
    }
    if !state_txt.trim().is_empty() && cast_scope {
        out.push(
            "称呼只能按关系表的「甲称乙」，且只给甲本人用；外人提到某人时要用关系里的身份称呼，\
不许把私称套给外人；身份词/亲属称谓不能当成新人物，不能因此多出一个人"
                .to_string(),
        );
        out.push(
            "人物状态里已经写定的事实不许倒退、重复或重新发生；不可逆的事实不能复活；\
标[未开始]的只是计划，不能当成已经发生；人物状态里写定的人数/数量/个数不许写错，\
没写数量的不许自行增加或写成复数"
                .to_string(),
        );
        out.push(
            "亲属称谓必须跟这个人的性别对得上：儿子/父子/兄弟/丈夫这类指男性，\
女儿/母女/姐妹/妻子这类指女性。关系表写定的辈分照用——\
复杂家庭关系里一个人可以同时有好几个辈分，那不算错；\
但称谓跟人物状态里的性别直接矛盾时才判违反了"
                .to_string(),
        );
    }
    if cast_scope {
        let son_scope = scope_has_any(scope, &cast_mod::KIN_NEEDS_SON) || scope.contains("儿子");
        let daughter_scope =
            scope_has_any(scope, &cast_mod::KIN_NEEDS_DAUGHTER) || scope.contains("女儿");
        for line in cast_kin_dangling(&state_txt, &cast_v) {
            let relevant = if line.contains("「儿子」") {
                son_scope
            } else if line.contains("「女儿」") {
                daughter_scope
            } else {
                true
            };
            if relevant {
                out.push(line);
            }
        }
    }
    // 校验清单只放通用连续性约束，不把「其他.md」里其他章节的具体时间线/物品行抄进来，
    // 避免本章校验规则里出现别的章节内容；跨章细节由写后事实复核携带人物状态卡和上一章结尾核对。
    if !out.is_empty() || !state_txt.trim().is_empty() {
        out.push(
            "前面已经写过的章节发生过的事件、时间线、物品/资源状态、人物关系等既定事实不能倒退、重复发生或凭空恢复；本章只按本章计划和本章要求验收，不要求重写、照搬或核对其他章节的内容"
                .to_string(),
        );
        // QCK-239：这条单独成条——验收条目按 NOVEL_REQ_ITEM_CHARS 截断，
        // 接在上一条末尾会被切掉，只有自成一条才能完整交到验收模型。
        out.push(CONTINUITY_RULES_SHORT.to_string());
    }
    // 不再过 novel_req_items 的标点切分：接点整段能切出 8 条碎句（实测），
    // 人名行更是被顿号切成"小夏"这种 2 字碎片直接丢掉——那样记忆卡这两条反而把
    // 作者点名的要求全挤出去，正好跟"要它跟卡对账"相反。一条就是一个检查点。
    let ws_re = Regex::new(r"\s+").unwrap();
    out.iter()
        .filter_map(|t| {
            let flat = ws_re.replace_all(t, "").into_owned();
            if flat.chars().count() >= 4 {
                Some(json!({
                    "text": tchars(&flat, NOVEL_REQ_ITEM_CHARS),
                    "terms": novel_req_terms(t),
                    "约束": true,
                    "旧章历史": t.contains("旧章时间线") || t.contains("旧章物品与资源"),
                }))
            } else {
                None
            }
        })
        .collect()
}

/// 旧版 `novel_ledger_line`：大纲里记着"这一章发生过什么"的那一行（【已写章节】或导入书的【原书目录】）。
/// 【章节计划】只管还没写的章，所以要扩写／缩减**已经写完的某一章**时，
/// 能核"场面还在不在"的就只有这一行。
pub fn novel_ledger_line(name: &str, n: i64, plan: Option<&Value>) -> String {
    let p = match plan {
        Some(v) if py_truthy(v) => v.clone(),
        _ => novel_plan(name),
    };
    let st = p.get("search_txt").and_then(|v| v.as_str()).unwrap_or("");
    let re = Regex::new(&format!(r"(?m)^.*第\s*{}\s*章.*$", n)).unwrap();
    re.find(st)
        .map(|m| m.as_str().trim().to_string())
        .unwrap_or_default()
}

/// 旧版 `_req_meta_only`：这条要求是不是在说写作资料（状态表/设定卡/标注/规划），而不是正文里的事。
/// 这种条目不能拿去要求正文出现：稿子里当然没有"人物状态表"，拿它验会误判硬缺口。
pub fn _req_meta_only(txt: &str) -> bool {
    let t = Regex::new(r"\s+").unwrap().replace_all(txt, "");
    if !Regex::new(r"(人物状态表|状态卡|设定卡|记忆卡|故事线|伏笔清单|人物关系表)")
        .unwrap()
        .is_match(&t)
    {
        return false;
    }
    Regex::new(r"(标注|标记|规划|未出生|状态|记录|表中|卡里)")
        .unwrap()
        .is_match(&t)
}

/// 旧版 `novel_req_set`：这一章落盘前要核对哪几条＝作者点名的要求＋大纲【章节计划】里这一章的任务单＋记忆卡两条。
/// 分开算来源，才知道是谁把谁挤掉了：验收模型一次最多判 NOVEL_REQ_MAX_ITEMS 条（再多就串行
/// 答错行），以前不报数，2026-10-29 那次作者要求框是空的、本章计划又没进检查点（见
/// novel_outline_beats），清单上只剩卡里那两条，"实现度 100%"其实是只核了 2 条。
/// 2026-11-04 改两处（他要"写出来的跟计划对得上"）：
/// ① 顺序按优先级排——要求 → 这一章的任务单（含情绪、钩子那两条）→ 卡点。
///   以前卡点先占 2 个名额，任务单行尾的"人物心情从什么到什么"正好被挤掉，
///   验收 100% 其实没核过情绪；现在卡点排最后，装不下的是卡点，不是计划。
/// ② 短条目（任务单一句一场，都在 30 字内）一次最多核 NOVEL_REQ_ITEM_CAP 条，
///   长句子还是 8 条一到就收——那是模型串行答错行的实测边界，不许为了多核几条把验收搞坏。
/// 返回 (条目, 被挤掉的条目, 一句"本次有哪些没核"的说明)；说明为空表示核全了。
pub fn novel_req_set(
    name: &str,
    note: &str,
    plan_txt: &str,
    n: i64,
    body: &str,
) -> (Vec<Value>, Vec<Value>, String) {
    let nu = n as u64;
    let tl = novel_plan_title_only(plan_txt, nu);
    let cur_line = novel_outline_line(plan_txt, nu);
    let scope_line = if cur_line.is_empty() {
        plan_txt
    } else {
        cur_line.as_str()
    };
    let scope_text = format!("{}\n{}\n{}", note, scope_line, body);
    let beats: Vec<Value> = if !tl.is_empty() {
        Vec::new()
    } else {
        novel_outline_beats(plan_txt, nu)
    };
    let mut req = novel_req_items(note, "");
    for it in req.iter_mut() {
        it["src"] = json!("要求");
    }
    let mut pln: Vec<Value> = Vec::new();
    for b in &beats {
        let btext = b["text"].as_str().unwrap_or("");
        // "短条目"只认任务单排出来的那一场（格式规定 ≤20 字，存下来最多 30 字）。
        // 作者写的要求和一句话概述的碎片不算：那是整句话，8 条一到就得收
        // （NOVEL_REQ_MAX_ITEMS 是模型串行答错行的实测边界）。
        let txt = tchars(btext, NOVEL_REQ_ITEM_CHARS);
        pln.push(json!({
            "text": txt,
            "terms": novel_req_terms(btext),
            "src": "计划",
            "情绪": py_truthy(&b["情绪"]),
            "场": b.get("场").cloned().unwrap_or(Value::Null),
            "要演": if py_truthy(&b["要演"]) { b["要演"].clone() } else { json!("") },
            "钩子": txt.contains("章末钩子"),
            "短": py_truthy(&b["短"]),
        }));
    }
    let have: HashSet<String> = req
        .iter()
        .filter_map(|i| i["text"].as_str().map(|s| s.to_string()))
        .collect();
    pln.retain(|i| !have.contains(i["text"].as_str().unwrap_or("")));
    // 保留人物状态/关系这类通用约束（只含本章真正出现的人物与关系口径，
    // 不抄具体旧章/后续章内容）；旧章时间线/物品的具体片段不进来，
    // 跨章细节交给写后事实复核。
    let mut cards: Vec<Value> = novel_card_items(name, n, &scope_text)
        .into_iter()
        .map(|mut c| {
            c["src"] = json!("卡");
            c
        })
        .collect();
    let mut have2 = have.clone();
    for i in &pln {
        if let Some(s) = i["text"].as_str() {
            have2.insert(s.to_string());
        }
    }
    cards.retain(|c| !have2.contains(c["text"].as_str().unwrap_or("")));
    // 情绪、钩子那两条排在事件前面进清单：它们最容易被条数上限砍掉，而它们正是
    // "写出来跟计划对不上"里最敏感的那部分。事件按原来的先后顺序跟在后面。
    let must: Vec<Value> = pln
        .iter()
        .filter(|i| py_truthy(&i["情绪"]) || py_truthy(&i["钩子"]))
        .cloned()
        .collect();
    let evs: Vec<Value> = pln
        .iter()
        .filter(|i| !(py_truthy(&i["情绪"]) || py_truthy(&i["钩子"])))
        .cloned()
        .collect();
    let mut pool: Vec<Value> = Vec::new();
    pool.extend(req);
    pool.extend(must);
    pool.extend(evs);
    pool.extend(cards);
    let meta: Vec<Value> = pool
        .iter()
        .filter(|i| _req_meta_only(i["text"].as_str().unwrap_or("")))
        .cloned()
        .collect();
    if !meta.is_empty() {
        pool.retain(|i| !_req_meta_only(i["text"].as_str().unwrap_or("")));
    }
    let mut items: Vec<Value>;
    let cut: Vec<Value> = Vec::new();
    if !pool.is_empty() {
        let mut limit = NOVEL_REQ_MAX_ITEMS;
        while limit < NOVEL_REQ_ITEM_CAP && pool.len() > limit && py_truthy(&pool[limit - 1]["短"])
        {
            limit += 1;
        }
        // 12-12 他定的口径：「核对不能靠代码」。条数上限本来就是代码替模型做取舍——
        // 被挤掉的那几条作者看不见自己没被核过，实现度是拿剩下几条算出来的
        // （12-12 第30章真撞上：辈分那条被挤掉，报告只说"这 1 条本次没核"）。
        // 改成分批问：一批还是 limit 条（超过模型就串行答错行），装不下就再问一次，
        // 结果并成一份。判词仍然全归模型，代码只负责切和并。
        items = pool;
        for i in 0..items.len() {
            items[i]["批"] = json!(i / limit);
        }
    } else {
        // 一条清单都凑不出来（这一章的计划只有个章名、要求框空着、卡里也没"下一章接点"）。
        // 这种最危险：下面算实现度时 tot=0，看着像"全过"。改成拿大纲里记着这一章的
        // 那一行（已写章节／原书目录）切碎顶上，至少核场面。只有章名的那种不顶——
        // 章名不会照抄进正文，验收八成判「没写」，白白重写一整章（见上面 tl）。
        let led = novel_ledger_line(name, n, None);
        items = novel_req_items(&led, "");
        for i in 0..items.len() {
            items[i]["src"] = json!("大纲旧行");
            items[i]["批"] = json!(i / NOVEL_REQ_MAX_ITEMS);
        }
    }
    // 全书写作要求只以「约束」形态进验收：拆条后单独编批、追加在本章清单之后，
    // 本章事件/情绪/钩子的条数与分批不因它变化（8 条一批是模型答错行的实测边界，不调大）。
    let book_req = novel_requirements_read(name);
    if !book_req.trim().is_empty() {
        let seen: HashSet<String> = items
            .iter()
            .filter_map(|i| i["text"].as_str().map(|t| t.to_string()))
            .collect();
        let extra: Vec<Value> = novel_req_items(&book_req, "")
            .into_iter()
            .filter(|i| {
                let t = i["text"].as_str().unwrap_or("");
                !t.is_empty() && !seen.contains(t) && !_req_meta_only(t)
            })
            .map(|mut i| {
                i["约束"] = json!(true);
                i["src"] = json!("全书要求");
                i
            })
            .collect();
        if !extra.is_empty() {
            let base = items
                .iter()
                .filter_map(|i| i["批"].as_i64())
                .max()
                .map(|m| m + 1)
                .unwrap_or(0);
            for (j, mut i) in extra.into_iter().enumerate() {
                i["批"] = json!(base + (j / NOVEL_REQ_MAX_ITEMS) as i64);
                items.push(i);
            }
        }
    }
    let mut why = novel_req_cut_txt(&cut);
    if !tl.is_empty() {
        why += &format!(
            "\n⚠ 大纲里这一章只写了「{}」这样的章名，没有内容概述可核——\
这一章跟计划对不上也没人拦。这一行的计划改成任务单：\
「第N章 章名｜事件：1.谁做了什么 2.谁做了什么｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.…｜\
钩子：留什么悬念」（情绪按场编号、一场一条、编号跟事件一一对应，每条写本场各人物「人物：起始情绪→结束情绪」（用→表示变化，多人用；隔开）；选中它点「手动编辑」，或者点「补任务单」让模型排）。",
            tl
        );
    }
    if items.is_empty() {
        why += "\n⚠ 这一章一条检查点都没凑出来（计划没排到、要求框是空的、\
大纲里也没记这一章），下面的实现度不作数——它只核了个寂寞。\
要么先点「补任务单」，要么在要求框里写清这一章要发生哪几件事。";
    }
    if !meta.is_empty() {
        why += &format!(
            "\n⚠ 这几条写的是写作资料（状态表/标注/规划），不是正文事件，已跳过：{}",
            meta.iter()
                .map(|i| tchars(i["text"].as_str().unwrap_or(""), 20))
                .collect::<Vec<_>>()
                .join("、")
        );
    }
    (items, cut, why)
}

/// 旧版 `novel_req_cut_txt`：被 8 条上限挤掉的那些：不说出来，作者看到的"100% 实现度"其实只核了一部分。
pub fn novel_req_cut_txt(cut: &[Value]) -> String {
    if cut.is_empty() {
        return String::new();
    }
    format!(
        "\n⚠ 要核对的超过 {} 条，这 {} 条本次没核（验收模型一次判不了更多）：{}\n\
想要它们也被核到，就把要求拆短或分两次改。",
        NOVEL_REQ_MAX_ITEMS,
        cut.len(),
        cut.iter()
            .map(|d| tchars(d["text"].as_str().unwrap_or(""), 20))
            .collect::<Vec<_>>()
            .join("、")
    )
}

/// 旧版 `novel_req_gaps`：带回去重问的清单：没写的一条不许少，写得不够的也点名（95% 那条是他要求的）。
pub fn novel_req_gaps(audit: &[Value]) -> String {
    let gaps: Vec<&Value> = audit.iter().filter(|d| py_truthy(&d["bad"])).collect();
    if gaps.is_empty() {
        return String::new();
    }
    let body = gaps
        .iter()
        .map(|d| {
            let why = d["why"].as_str().unwrap_or("");
            let why = if !why.is_empty() {
                why
            } else {
                d["verdict"].as_str().unwrap_or("")
            };
            format!("- {} → {}", d["text"].as_str().unwrap_or(""), why)
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "\n\n== 上一版这些地方没写够，重做时必须一条一条真的写出来 ==\n{}\n\
每一条都要在正文里有对应的具体文字（谁做了什么、说了哪句话），\
不许只在结尾概括一句带过，也不许删掉已经写好的场面来换。\n",
        body
    )
}

/// 旧版 `novel_mood_trace`：验收结果里那些标了心情的场，单独列一段**情绪落点**（2026-11-04 他要的就是这句：
/// "情感在某一点的表达，在文中和给模型的提示词里一样吗"）。
/// 每场一行：计划要演什么 → 判词 ＋ 验收模型抄回来的那句原文（证据）。
/// 抄不出证据的那条不写句子，写"它没抄出那句"，不拿空引号糊弄。
pub fn novel_mood_trace(audit: &[Value]) -> String {
    let rows: Vec<&Value> = audit.iter().filter(|d| py_truthy(&d["要演"])).collect();
    if rows.is_empty() {
        return String::new();
    }
    let mut out: Vec<String> =
        vec!["\n情绪落点（计划要演的那一场 → 文里演成什么样）：".to_string()];
    for d in rows {
        let verdict = d["verdict"].as_str().unwrap_or("");
        let mark = match verdict {
            "做到了" => "✓ 演出来了",
            "写得不够" => "△ 事写了心情没演出来",
            "没写" => "✗ 这一场没写",
            "没答" => "？ 验收模型没答",
            other => other,
        };
        let fld = if py_truthy(&d["场"]) {
            disp(&d["场"])
        } else {
            "?".to_string()
        };
        let mut line = format!("第{}场 要演「{}」→ {}", fld, disp(&d["要演"]), mark);
        if verdict == "做到了" && py_truthy(&d["quote"]) {
            line += &format!("｜文中：{}", tchars(d["quote"].as_str().unwrap_or(""), 46));
        } else if verdict == "做到了" {
            line += "｜但它没抄出那句原文";
        } else if py_truthy(&d["why"]) {
            line += &format!("｜差在哪：{}", tchars(d["why"].as_str().unwrap_or(""), 46));
        }
        out.push(line);
    }
    format!("{}\n", out.join("\n"))
}

/// 旧版 `novel_req_report`：成功之后附给作者看的验收结果。
pub fn novel_req_report(audit: &[Value], secs: f64) -> String {
    if audit.is_empty() {
        return String::new();
    }
    let weak = audit
        .iter()
        .filter(|d| d["verdict"].as_str() == Some("写得不够"))
        .count();
    let (score, ok_n, tot_n) = novel_req_score(audit);
    let miss = audit.len().saturating_sub(tot_n); // 验收模型没答的那几条（不进分母，但要说出来）
    let miss_txt = if miss > 0 {
        format!("（另有 {} 条它没答，没算进分母）", miss)
    } else {
        String::new()
    };
    let mut out: Vec<String> = vec![format!(
        "\n验收：{} 条要核对的{} → 做到了 {} 条，写得不够 {} 条。实现度 {:.0}%（要求 ≥95%）。",
        tot_n,
        miss_txt,
        ok_n,
        weak,
        score * 100.0
    )];
    for d in audit {
        let verdict = d["verdict"].as_str().unwrap_or("");
        let text = tchars(d["text"].as_str().unwrap_or(""), 30);
        if verdict == "没答" {
            // 它没答的那条不能画成 ✓：画了就跟下面「？ 验收模型没答」自己打自己（2026-11-05 真跑抓到）
            out.push(format!("？ {}（验收模型没答这条，没算进实现度）", text));
        } else if !py_truthy(&d["bad"]) {
            out.push(format!("✓ {}", text));
        } else {
            let why0 = d["why"].as_str().unwrap_or("");
            let why = if !why0.is_empty() { why0 } else { verdict };
            out.push(format!(
                "{} {}（{}）",
                if py_truthy(&d["hard"]) { "✗" } else { "△" },
                text,
                tchars(why, 60)
            ));
        }
    }
    let tr = novel_mood_trace(audit).trim_matches('\n').to_string();
    if !tr.is_empty() {
        out.push(tr);
    }
    if secs != 0.0 {
        out.push(format!("（验收用了 {:.0} 秒）", secs));
    }
    format!("{}\n", out.join("\n"))
}

/// 旧版 `novel_card_verify`：改卡结果的硬校验（全是程序判定）：没写、被截断、缩水、抄进提示词脚手架、
/// 删掉结构性行、大纲段落跑偏、点名的章号没动。返回 (错误消息, 上下文)；
/// 通过时错误消息是空串，上下文里带着后面落盘和报告要用的数。
pub fn novel_card_verify(
    r: &Chat,
    oldf: &str,
    card: &str,
    ol: bool,
    note: &str,
) -> (String, Value) {
    if r.think_only || r.text.trim().is_empty() {
        return (
            format!(
                "{}，「{}」一个字没改（finish={}）",
                novel_blank_reason(r),
                card,
                r.finish
            ),
            json!({}),
        );
    }
    if r.finish == "length" {
        return (
            format!(
                "改写到 {} token 被截断了，「{}」没有改动。把要求写短一点再试",
                r.tokens, card
            ),
            json!({}),
        );
    }
    let new = r.text.trim().to_string();
    if (nw(&new) as f64) < nw(oldf) as f64 * 0.25 {
        return (
            format!(
                "模型只返回了 {} 字（原来 {} 字），像是把内容弄丢了，「{}」没有改动",
                nw(&new),
                nw(oldf),
                card
            ),
            json!({}),
        );
    }
    let leaks = novel_card_leak(&new, card);
    if !leaks.is_empty() {
        return (
            format!(
                "模型把提示词里的东西抄进卡里了：{}。这种脏字一旦落盘，\
后面读这张卡的地方全被带跑，所以「{}」没有改动。",
                leaks.join("、"),
                card
            ),
            json!({}),
        );
    }
    let lost = novel_card_lost(oldf, &new);
    if !lost.is_empty() {
        return (
            format!(
                "模型把「{}」里这几行整行删了：{}。这一版没有落盘，卡还是原来的。",
                card,
                lost.join("、")
            ),
            json!({}),
        );
    }
    if ol {
        let why = outline_check(oldf, &new, note);
        if !why.is_empty() {
            return (
                format!(
                    "模型{}，「大纲」没有改动。从头排章节这种活用「排大纲 / 续排」那个按钮更稳：\
它只让模型交章节计划这一段，排完由程序拼回大纲，【已写章节】【原书目录】碰不到。",
                    why
                ),
                json!({}),
            );
        }
    }
    let (hit, changed) = novel_card_hit(oldf, &new, note);
    if hit > 0 && changed * 3 < hit && novel_card_added(oldf, &new).is_empty() {
        return (
            format!(
                "模型只把你点名的 {} 行「第N章」改到位 {} 行，剩下 {} 行是照抄的\
（全文只动了 {} 字），「{}」没有落盘。这种整段重写要写清楚\
**要改成什么**（比如「第16章往后改成：旧线收拢、家里矛盾升级、家里乱起来……」），\
或者直接用「排大纲」重排这一段",
                hit,
                changed,
                hit - changed,
                (nw(&new) as i64 - nw(oldf) as i64).abs(),
                card
            ),
            json!({}),
        );
    }
    (
        "".to_string(),
        json!({"new": new, "nw": nw(&new), "hit": hit, "changed": changed}),
    )
}

/// 旧版 `novel_keep_ratio`：原文里那句话还在不在改后的版本里（按去掉标点的形态比）。
/// 「扩写」= 原样保留再加东西，这个值本该很高；很低说明它把整章重写了一遍。
pub fn novel_keep_ratio(old: &str, new: &str) -> f64 {
    let split_re = Regex::new(r"[。！？!?…\n]+").unwrap();
    let sents: Vec<&str> = split_re
        .split(old)
        .filter(|s| _req_norm(s).chars().count() >= 8)
        .collect();
    if sents.is_empty() {
        return 1.0;
    }
    let flat = _req_norm(new);
    let hit = sents
        .iter()
        .filter(|s| flat.contains(&_req_norm(s)))
        .count();
    hit as f64 / sents.len() as f64
}

/// 旧版 `novel_revise_card`：让模型按一句话指令重写某张记忆卡（设定卡 / 人物状态 / 大纲 / 前情摘要 / 故事线）。
/// 手改容易前后不一致，所以交给模型改，但旧内容一定留一份 .bak 好回退。
pub fn novel_revise_card(
    name: &str,
    card: &str,
    note: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let d = _novel_dir(name);
    let p = d.join(format!("{}.md", card));
    if !p.exists() {
        return (false, format!("《{}》没有{}这张卡", name, card));
    }
    let old = _read(&p);
    if note.trim().is_empty() {
        return (false, "得写一句要怎么改".to_string());
    }
    // 大纲只把"给作者改"的那两段交出去；【已写章节】【原书目录】是程序记的账，
    // 不给模型看也不让它交，改完由程序原样拼回去（见 outline_free / outline_splice）
    let ol = card == "大纲";
    let oldf = if ol { outline_free(&old) } else { old.clone() };
    progress(&format!("正在按你的要求重写「{}」…", card), 0.3);
    let mut others_parts: Vec<String> = Vec::new();
    for c in ["设定卡", "人物状态", "大纲", "故事线"] {
        if c == card {
            continue;
        }
        let t = _read(&d.join(format!("{}.md", c)));
        if t.trim().is_empty() {
            continue;
        }
        let body = if c == "大纲" { outline_free(&t) } else { t };
        others_parts.push(format!("=== 只读参考：{} ===\n{}", c, body));
    }
    let others = others_parts.join("\n\n");
    let mut prompt = String::new();
    prompt.push_str(&format!(
        "下面是《{}》的「{}」，请按作者的要求改写它。\n\n",
        name, card
    ));
    prompt.push_str(&format!("== 作者的要求 ==\n{}\n\n", note.trim()));
    // QCK-285：改卡只按作者点名改，本书写作要求在此只作对齐参照，免得模型拿它越权重写没点名的条目。
    prompt.push_str(&novel_requirements_ref_block(name));
    prompt.push_str(&format!("== 现在的{} ==\n{}\n\n", card, oldf));
    if ol {
        prompt.push_str(
            "（上面只给了大纲里【全书计划】【章节计划】这两段——【已写章节】和【原书目录】\
是程序自己记的账，没给你，也不许你写、不许你猜。）\n\n",
        );
    }
    if !others.is_empty() {
        prompt.push_str(&format!(
            "{}\n（上面这几张卡只拿来对齐设定，不许把它们的内容并进来，\
也不许照它们的格式写）\n\n",
            others
        ));
    }
    prompt.push_str(&names_block(None, 1, 700, None, None));
    prompt.push_str("规则：\n");
    if ol {
        prompt.push_str(
            "1. 只输出改好之后的这两段，第一段写「【全书计划】」、第二段写「【章节计划】」，\
两个标题独占一行；不要输出解释，不要输出别的段落标题，\
不许输出上面那些 == 标记、人名池和别的卡名。\n",
        );
    } else {
        prompt.push_str(&format!(
            "1. 只输出改好之后的「{}」全文，第一行写「# {}」；\
不要输出解释，不许输出上面那些 == 标记、人名池和别的卡名。\n",
            card, card
        ));
    }
    prompt.push_str(
        "2. 要求优先：作者点名要改的地方（比如某个章号往后的条目）**必须真的改掉**，\
照抄原来的句子、只换个词或只改空格都算没做。",
    );
    if ol {
        prompt.push_str(
            "作者让你「完善／补上／排」某一段，那段就必须真的写出来：原来写着「暂无」\
就按【全书计划】的总章数和结局，一章一行「第N章 章名：这一章发生什么、\
留下什么钩子」往下排，排到总章数为止，最后一章末尾加「（结局章）」。\n",
        );
    } else {
        prompt.push_str("\n");
    }
    prompt.push_str(
        "3. 没点名的地方原样保留，保持原来的条目结构（原来一行一个就还是一行一个），\
不许自己删设定。\n\
4. 人物姓名、称呼、关系要和其他设定一致；这一版里新加的人物只能从上面的人名池\
里挑名字，或者照它的用字风格自己再变一个。\n\
5. 篇幅不许缩水：原来多少条，改完至少还是那个量级；",
    );
    if ol {
        prompt.push_str("【全书计划】里的「总章数：N」那一行必须照样交回来。\n");
    } else {
        prompt.push_str(
            "卡里原有的小标题行、【…】这种段落标题、「主线：」「已发生：」「在跑的线索：」\
「下一章接点：」「物品与资源：」「时间线：」这几行必须照样交回来\
（后面的内容按新要求重写，整行不许删）。\n",
        );
    }
    prompt.push_str("6. 只用简体中文。");
    // 一遍问 → 程序硬校验 → 逐条验收；只要哪一道没过，就带着"上一版差在哪"再问一次。
    // 以前是不过就直接打回、让作者自己重跑，实测一次改卡 40～60 秒，白等一趟。
    let items = novel_req_items(note, "");
    let mut audit: Vec<Value> = Vec::new();
    let mut asecs: f64 = 0.0;
    let mut err = String::new();
    let mut hint = String::new();
    let mut secs: f64 = 0.0;
    let mut score: f64 = 1.0;
    let mut ok_n: usize = 0;
    let mut tot_n: usize = 0;
    let mut ctx = Value::Null;
    for attempt in 1..=2 {
        let r = match chat_auto(
            &format!("{}{}", prompt, hint),
            SYS_PROMPT,
            NOVEL_MAX_OUT,
            0.7,
        ) {
            Ok(c) => c,
            Err(e) => return (false, e),
        };
        secs += r.secs;
        let (e2, c2) = novel_card_verify(&r, &oldf, card, ol, note);
        err = e2;
        ctx = c2;
        if err.is_empty() {
            let new_txt = ctx["new"].as_str().unwrap_or("").to_string();
            let (ad, ase) = novel_req_audit(&items, &new_txt);
            audit = ad;
            asecs += ase;
            let hard = novel_req_hard(&audit);
            let (sc, okn, totn) = novel_req_score(&audit);
            score = sc;
            ok_n = okn;
            tot_n = totn;
            if hard.is_empty() && score >= NOVEL_REQ_DONE {
                break;
            }
            // 「没写」和「写了但不够」分开报：后者是他 2026-10-29 定的 95% 实现度闸，
            // 同样带清单再问一轮，但原因写清楚是差在够不够，不是影子都没有
            err = if !hard.is_empty() {
                format!(
                    "你点名的这几条它没写进「{}」：{}。这一版没落盘",
                    card,
                    hard.iter()
                        .map(|d| format!(
                            "{}（{}）",
                            tchars(d["text"].as_str().unwrap_or(""), 24),
                            tchars(d["why"].as_str().unwrap_or(""), 40)
                        ))
                        .collect::<Vec<_>>()
                        .join("、")
                )
            } else {
                format!(
                    "「{}」实现度只有 {:.0}%（{}／{} 条），没到 95%，差在：{}。这一版没落盘",
                    card,
                    score * 100.0,
                    ok_n,
                    tot_n,
                    audit
                        .iter()
                        .filter(|d| py_truthy(&d["bad"]))
                        .map(|d| {
                            let w0 = d["why"].as_str().unwrap_or("");
                            let w = if !w0.is_empty() {
                                w0
                            } else {
                                d["verdict"].as_str().unwrap_or("")
                            };
                            format!(
                                "{}〔{}〕",
                                tchars(d["text"].as_str().unwrap_or(""), 24),
                                tchars(w, 36)
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("、")
                )
            };
        }
        if attempt == 2 {
            return (
                false,
                format!(
                    "{}\n（已经带着这份缺陷清单重问过一轮，两轮都不行；\
把要求写得更具体——要点名「改到哪一章／哪个人／改成什么」）",
                    err
                ),
            );
        }
        hint = format!("\n\n== 上一版没过关的原因，这一版必须改掉 ==\n{}\n", err);
    }
    let new = ctx["new"].as_str().unwrap_or("").to_string();
    let nw_new = ctx["nw"].as_u64().unwrap_or(0) as usize;
    let hit = ctx["hit"].as_u64().unwrap_or(0) as usize;
    let changed = ctx["changed"].as_u64().unwrap_or(0) as usize;
    let body = if ol {
        outline_splice(&new, &old)
    } else {
        new.clone()
    };
    let bak = {
        let mut os = p.clone().into_os_string();
        os.push(".bak");
        PathBuf::from(os)
    };
    let _ = _write(&bak, &format!("{}\n", old));
    let _ = _write(&p, &format!("{}\n", body));
    if ol && _outline_cut(&body, "章节计划").is_empty() {
        act_log(
            "小说工坊",
            &format!(
                "《{}》大纲里没有【章节计划】这一段落（写下一章要读的就是它），\
建议点「排大纲 / 续排」补上",
                name
            ),
        );
    }
    let mut log = format!(
        "《{}》改「{}」，作者原话：{}",
        name,
        card,
        tchars(note.trim(), 120)
    );
    if hit > 0 {
        log += &format!("（点名 {} 行，改到位 {} 行）", hit, changed);
    }
    if !audit.is_empty() {
        log += &format!(
            "（验收 {} 条做到 {} 条，实现度 {:.0}%）",
            tot_n,
            ok_n,
            score * 100.0
        );
    }
    if ol {
        log += "（只改了【全书计划】【章节计划】，【已写章节】【原书目录】原样留着）";
    }
    act_log("小说工坊", &log);
    progress(&format!("「{}」已改好", card), 1.0);
    let mut extra = String::new();
    if hit > 0 && changed < hit {
        extra += &format!(
            "\n⚠ 你点名 {} 行，它只改到位 {} 行，剩下的还是原来的。\
再改一次时把那几行要改成什么写出来\n",
            hit, changed
        );
    }
    let soft = novel_req_soft(&audit);
    if !soft.is_empty() {
        extra += &format!(
            "\n△ 这几条验收模型判没做到／写得不够，可这条要求的字样还在卡里\
（不是影子都没有），照常落盘了：{}——要更足就再改一次，把「改成什么样」写具体。\n",
            novel_req_soft_txt(&soft)
        );
    }
    let report = novel_req_report(&audit, asecs);
    let ol_note = if ol {
        "【已写章节】【原书目录】是程序记的账，没给模型碰，原样留着。\n"
    } else {
        ""
    };
    (
        true,
        format!(
            "「{}」已按要求改好：{} 字 → {} 字，用时 {:.0} 秒（旧内容留在 {}.bak，\
改坏了直接把它改回 .md 就还原了）\n{}{}{}{}",
            card,
            nw(&oldf),
            nw_new,
            secs + asecs,
            card,
            extra,
            report,
            ol_note,
            "提示：设定变了之后点一次「只更新记忆」，让前情摘要和故事线跟上新设定。"
        ),
    )
}

/// 旧版 `novel_revise_cards`：一次改好几张记忆卡。多选一般是为了世界观里的同一个问题（"不要牛头人剧情"
/// 得同时改 设定卡／人物状态／故事线），一张一张改反而会互相打架，所以拼进同一个提示词。
///
/// 落盘是**一张一张算的**：哪张卡交回来通过了检查就存哪张，没通过的单独再跑一轮；
/// 两轮还不行就把那几张挑出来报给你，别的一律照存。以前是有一张没过就一张都不写
/// （怕改一半互相打架），实测五张卡因为一两张删了小标题就全丢，等于白跑一趟——
/// 剩下没改的那几张会在报告里点名列出来，改之前的每张卡也都存进
/// 回收站/修改前/记忆卡/（文件名带时间，反复试也不会互相覆盖），能单独还原。
pub fn novel_revise_cards(
    name: &str,
    cards: &[String],
    note: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let mut seen: HashSet<String> = HashSet::new();
    let cards: Vec<String> = cards
        .iter()
        .filter(|c| !c.is_empty())
        .filter(|c| seen.insert((*c).clone()))
        .cloned()
        .collect();
    if cards.is_empty() {
        return (false, "没选要改哪张卡".to_string());
    }
    if cards.len() == 1 {
        return novel_revise_card(name, &cards[0], note, progress);
    }
    let d = _novel_dir(name);
    let mut olds: HashMap<String, String> = HashMap::new();
    let mut miss: Vec<String> = Vec::new();
    for c in &cards {
        let p = d.join(format!("{}.md", c));
        if p.exists() {
            olds.insert(c.clone(), _read(&p));
        } else {
            miss.push(c.clone());
        }
    }
    if !miss.is_empty() {
        return (
            false,
            format!("《{}》没有这几张卡：{}", name, miss.join("、")),
        );
    }
    if note.trim().is_empty() {
        return (false, "改记忆卡得写一句要怎么改".to_string());
    }
    // 大纲只把"给作者改"的那两段放进提示词（另两段是程序记账，见 outline_free）
    let mut oldf: HashMap<String, String> = HashMap::new();
    for (c, v) in &olds {
        oldf.insert(
            c.clone(),
            if c == "大纲" {
                outline_free(v)
            } else {
                v.clone()
            },
        );
    }
    let total: usize = oldf.values().map(|v| v.chars().count()).sum(); // 带空白算，预算宁可留宽
    // TOKENS_PER_CHAR=0.65 是按正文散文量的。记忆卡里全是小标题、换行和「- [未回收]」
    // 这类符号，实测三张卡共 2734 字，给 2289 token 不够写完（finish=length）；
    // 又实测模型会顺手把条目写长，所以按 1 字 1.5 token 留，再给 512 的固定余量。
    let need = (total as f64 * 1.5) as u64 + 512;
    if need > NOVEL_MAX_OUT {
        let all: String = oldf.values().cloned().collect::<Vec<_>>().join("");
        return (
            false,
            format!(
                "勾中的 {} 张卡加起来 {} 字，改完要一次输出约 {} token，\
超过单次上限 {}——分两批改（先改两张，再改剩下的）",
                cards.len(),
                nw(&all),
                need,
                NOVEL_MAX_OUT
            ),
        );
    }
    progress(
        &format!(
            "正在把同一条要求落到 {} 张卡上：{}…",
            cards.len(),
            cards.join("、")
        ),
        0.25,
    );
    let mut rest: Vec<(String, String)> = Vec::new();
    for c in NOVEL_CARD_NAMES {
        if olds.contains_key(c) {
            continue;
        }
        let t = _read(&d.join(format!("{}.md", c)));
        if t.trim().is_empty() {
            continue;
        }
        let body = if c == "大纲" { outline_free(&t) } else { t };
        rest.push((c.to_string(), body));
    }
    let ref_txt = rest
        .iter()
        .map(|(c, t)| format!("〖{}〗（节选）\n{}", c, tchars(t, 1500)))
        .collect::<Vec<_>>()
        .join("\n\n");

    /// 旧版 `ask(subset, aligned, fixes)`：跑一次多卡改写。
    fn ask_cards(
        name: &str,
        note: &str,
        oldf: &HashMap<String, String>,
        ref_txt: &str,
        subset: &[String],
        aligned: &[(String, String)],
        fixes: &str,
    ) -> Result<Chat, String> {
        let blocks = subset
            .iter()
            .map(|c| {
                format!(
                    "〖{}〗\n{}",
                    c,
                    oldf.get(c).map(|s| s.as_str()).unwrap_or("")
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        let align_txt = aligned
            .iter()
            .map(|(c, t)| {
                format!(
                    "〖{}〗（这一张上一轮已经按新要求改好了，只照着它对齐，不许输出、不许改回去）\n{}",
                    c,
                    tchars(t, 1500)
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");
        let look = [ref_txt, align_txt.as_str()]
            .iter()
            .filter(|x| !x.is_empty())
            .cloned()
            .collect::<Vec<_>>()
            .join("\n\n");
        // 预算按这一轮要交回来的那几张算：重试时只剩一两张，没必要再占满单次上限
        let need_chars: usize = subset
            .iter()
            .map(|c| oldf.get(c).map(|s| s.chars().count()).unwrap_or(0))
            .sum();
        let need_k = (need_chars as f64 * 1.5) as u64 + 512;
        let mut prompt = String::new();
        prompt.push_str(&format!(
            "下面是《{}》的 {} 张记忆卡。作者只提了一条要求，\
要把这 {} 张**一起**改，改完彼此不能打架。\n\n",
            name,
            subset.len(),
            subset.len()
        ));
        prompt.push_str(&format!("【作者的要求】\n{}\n\n", note.trim()));
        // QCK-285：多卡联改同样只按作者点名改，本书写作要求只作对齐参照，不据此新增没点名的条目。
        prompt.push_str(&novel_requirements_ref_block(name));
        prompt.push_str(&format!(
            "【要改的卡（一共 {} 张，每张都要交回来）】\n{}\n\n",
            subset.len(),
            blocks
        ));
        if !look.is_empty() {
            prompt.push_str(&format!(
                "【下面这些卡只给你看着对齐用，一个字都不许改，也不许输出】\n{}\n\n",
                look
            ));
        }
        if !fixes.is_empty() {
            prompt.push_str(&format!(
                "【上一版没交对，这一轮必须修好】\n{}\n\
上面点名的那几行（小标题、【…】段落标题、「主线：」这类段名）\
这一轮要一行不少地原样带回，后面的内容再按作者的要求重写。\n\n",
                fixes
            ));
        }
        prompt.push_str(&names_block(None, 1, 700, None, None));
        prompt.push_str(
            "规则：\n\
1. 严格按这个格式输出，一张卡一段，顺序照上面【要改的卡】的顺序，一张都不许少，\
每张只准输出一次（写完了不要再重写第二遍）；分段标记必须用【】这两个方括号，\
不要用上面原文那种〖〗：\n",
        );
        for c in subset {
            if c != "大纲" {
                prompt.push_str(&format!("【{}】\n（改好之后的{}全文）\n", c, c));
            } else {
                prompt.push_str(
                    "【大纲】\n（只写【全书计划】和【章节计划】这两段，\
【已写章节】【原书目录】是程序记的账，没给你也不许你写）\n",
                );
            }
        }
        prompt.push_str(
            "2. 除了上面这几个【】标记，不要输出解释、不要输出别的小标题、\
不要输出只拿来对齐的卡。\n\
3. 同一条要求在每张卡里都要落实：改了人物关系，人物状态、故事线、前情摘要里\
就得一起改，不许一张改了另一张还留着旧设定。\n\
4. 作者点名要改的地方（比如某个章号往后的条目）必须真的改掉，照抄原来的句子、\
只换个词或只改空格都算没做；没点名的地方原样保留，保持原来的条目结构\
（原来一行一个人物就还是一行一个人物），不许自己删设定、不许把条目合并掉；\
也不许把原来的一行扩写成一大段——不许加原文里没有的心理描写和细节。",
        );
        let has_outline = subset.iter().any(|c| c == "大纲");
        if has_outline {
            prompt.push_str(
                "作者让你「完善／补上／排」某一段，那段就必须真的写出来：大纲的【章节计划】\
原来写着「暂无」，就按【全书计划】的总章数和结局一章一行往下排，\
每行「第N章 章名：这一章发生什么、留下什么钩子」，排到总章数为止，\
最后一章末尾加「（结局章）」。\n",
            );
        } else {
            prompt.push_str("\n");
        }
        prompt.push_str("5. 篇幅不许缩水：每张卡原来多少条，改完至少还是那个量级；");
        if has_outline {
            prompt.push_str(
                "大纲的【全书计划】里「总章数：N」那一行、【章节计划】这个标题都必须照样交回来；\
别的卡里原有的小标题行、【…】段落标题、「主线：」「已发生：」「在跑的线索：」\
「下一章接点：」「物品与资源：」「时间线：」这几行必须照样交回来\
（后面的内容按新要求重写，整行不许删）。\n",
            );
        } else {
            prompt.push_str(
                "卡里原有的小标题行、【…】这种段落标题、「主线：」「已发生：」「在跑的线索：」\
「下一章接点：」「物品与资源：」「时间线：」这几行必须照样交回来\
（后面的内容按新要求重写，整行不许删）。\n",
            );
        }
        prompt.push_str(
            "6. 人物姓名、称呼、关系要和只拿来对齐的那几张卡一致；\
**原来卡里有的名字一个字都不许改**\
（原来写「老赵」就还是「老赵」，不许顺手写成「老张」）；这一版里新加的人物只能从\
【人名池】里挑名字，或者照它的用字风格自己再变一个。\n\
7. 只用简体中文。",
        );
        chat_auto(&prompt, SYS_PROMPT, NOVEL_MAX_OUT.min(need_k), 0.7)
    }

    /// 旧版 `card_ok(c, new)`：这一张卡交回来的东西能不能落盘。能返回空串；不能就说清哪儿不对。
    fn card_ok(c: &str, new: &str, oldf: &HashMap<String, String>, note: &str) -> String {
        if new.is_empty() {
            return "压根没交回来".to_string();
        }
        let oldc = oldf.get(c).map(|s| s.as_str()).unwrap_or("");
        if (nw(new) as f64) < nw(oldc) as f64 * 0.25 {
            return format!(
                "只交回 {} 字（原来 {} 字），像是把内容弄丢了",
                nw(new),
                nw(oldc)
            );
        }
        let leak = novel_card_leak(new, c);
        if !leak.is_empty() {
            return format!("里混进了提示词本身的内容：{}", leak.join("、"));
        }
        let lost = novel_card_lost(oldc, new);
        if !lost.is_empty() {
            return format!("把这几行整行删了：{}", lost.join("、"));
        }
        if c == "大纲" {
            let why = outline_check(oldc, new, note);
            if !why.is_empty() {
                return why;
            }
        }
        let (hit, changed) = novel_card_hit(oldc, new, note);
        if hit > 0 && changed * 3 < hit && novel_card_added(oldc, new).is_empty() {
            return format!(
                "把你点名的 {} 行「第N章」只改到位 {} 行，剩下 {} 行是照抄的",
                hit,
                changed,
                hit - changed
            );
        }
        String::new()
    }

    let mut good: Vec<(String, String)> = Vec::new();
    let mut same: Vec<String> = Vec::new();
    let mut hits: Vec<(String, usize, usize)> = Vec::new();
    let mut why_stop = String::new();
    // 「严格按我的要求来」：每张卡交回来先过程序硬校验，再逐条验收作者点名的要求。
    // 验收判"铁定没做到"的，跟没交对一样单独再跑一轮（fixes 里带上差在哪）。
    let items = novel_req_items(note, "");
    let mut audits: HashMap<String, Vec<Value>> = HashMap::new();
    let mut asecs: f64 = 0.0;
    let mut subset: Vec<String> = cards.clone();
    let mut aligned: Vec<(String, String)> = Vec::new();
    let mut fixes = String::new();
    let mut secs: f64 = 0.0;
    let mut tries: usize = 0;
    // 切分标记按**整批勾中的卡**来认，不只认这一轮那几张：重试时模型常常把已经
    // 改好的几张又抄一遍，不切开就会被当成这张卡自己的内容，leak 检查误判这张废了
    let split_re = Regex::new(&format!(
        r"(?m)^(?:【|〖)\s*({})\s*(?:】|〗)\s*$",
        cards
            .iter()
            .map(|c| regex::escape(c))
            .collect::<Vec<_>>()
            .join("|")
    ))
    .unwrap();
    while !subset.is_empty() {
        tries += 1;
        let r = match ask_cards(name, note, &oldf, &ref_txt, &subset, &aligned, &fixes) {
            Ok(c) => c,
            Err(e) => return (false, e),
        };
        secs += r.secs;
        if r.think_only || r.text.trim().is_empty() {
            why_stop = format!(
                "{}，这一轮一个字没写（finish={}）",
                novel_blank_reason(&r),
                r.finish
            );
            break;
        }
        if r.finish == "length" {
            why_stop = format!(
                "这一轮写到 {} token 被截断（最后一张卡肯定是半截），\
这几张没敢收：{}",
                r.tokens,
                subset.join("、")
            );
            break;
        }
        let text = r.text.trim().to_string();
        // 仿 re.split 带捕获组：parts = [段前, 卡名, 内容, 卡名, 内容, …, 段尾]
        let mut parts: Vec<String> = Vec::new();
        let mut prev = 0usize;
        for caps in split_re.captures_iter(&text) {
            let m = caps.get(0).unwrap();
            parts.push(text[prev..m.start()].to_string());
            parts.push(
                caps.get(1)
                    .map(|g| g.as_str().to_string())
                    .unwrap_or_default(),
            );
            prev = m.end();
        }
        parts.push(text[prev..].to_string());
        let mut got: HashMap<String, String> = HashMap::new();
        let mut i = 1usize;
        while i + 1 < parts.len() {
            got.entry(parts[i].trim().to_string())
                .or_insert_with(|| parts[i + 1].trim().to_string());
            i += 2;
        }
        let mut still: Vec<(String, String)> = Vec::new();
        for c in &subset {
            let new = got.get(c).cloned().unwrap_or_default();
            let mut why = card_ok(c, &new, &oldf, note);
            if why.is_empty() {
                let (ad, ase) = novel_req_audit(&items, &new);
                asecs += ase;
                audits.insert(c.clone(), ad.clone());
                let hard = novel_req_hard(&ad);
                let (sc, okn, totn) = novel_req_score(&ad);
                if !hard.is_empty() {
                    why = format!(
                        "你点名的这几条没真的写进这张卡：{}",
                        hard.iter()
                            .map(|d| format!(
                                "{}（{}）",
                                tchars(d["text"].as_str().unwrap_or(""), 24),
                                tchars(d["why"].as_str().unwrap_or(""), 36)
                            ))
                            .collect::<Vec<_>>()
                            .join("；")
                    );
                } else if totn > 0 && sc < NOVEL_REQ_DONE {
                    why = format!(
                        "这张卡实现度只有 {:.0}%（{}／{} 条），没到 95%：{}",
                        sc * 100.0,
                        okn,
                        totn,
                        ad.iter()
                            .filter(|d| py_truthy(&d["bad"]))
                            .map(|d| {
                                let w0 = d["why"].as_str().unwrap_or("");
                                let w = if !w0.is_empty() {
                                    w0
                                } else {
                                    d["verdict"].as_str().unwrap_or("")
                                };
                                format!(
                                    "{}〔{}〕",
                                    tchars(d["text"].as_str().unwrap_or(""), 24),
                                    tchars(w, 36)
                                )
                            })
                            .collect::<Vec<_>>()
                            .join("；")
                    );
                }
            }
            if !why.is_empty() {
                still.push((c.clone(), why));
                continue;
            }
            good.push((c.clone(), new.clone()));
            if _style_norm(&new) == _style_norm(oldf.get(c).map(|s| s.as_str()).unwrap_or("")) {
                same.push(c.clone());
            }
            let (h, g) = novel_card_hit(oldf.get(c).map(|s| s.as_str()).unwrap_or(""), &new, note);
            if h > 0 {
                hits.push((c.clone(), h, g));
            }
        }
        if still.is_empty() {
            break;
        }
        fixes = still
            .iter()
            .map(|(c, w)| format!("「{}」{}", c, w))
            .collect::<Vec<_>>()
            .join("；");
        aligned = good.clone();
        subset = still.iter().map(|(c, _)| c.clone()).collect();
        if tries >= 2 {
            why_stop = format!("单独重试了一轮还是没交对：{}", fixes);
            break;
        }
        progress(
            &format!(
                "有 {} 张没交对（{}），正把这几张单独再跑一轮…",
                subset.len(),
                tchars(&fixes, 80)
            ),
            0.6,
        );
    }
    let good_get =
        |c: &str| -> Option<&String> { good.iter().find(|(k, _)| k == c).map(|(_, v)| v) };
    let done: Vec<String> = cards
        .iter()
        .filter(|c| good_get(c).is_some())
        .cloned()
        .collect();
    let dropped: Vec<String> = cards
        .iter()
        .filter(|c| good_get(c).is_none())
        .cloned()
        .collect();
    if done.is_empty() {
        let reason = if !why_stop.is_empty() {
            why_stop.clone()
        } else {
            fixes.clone()
        };
        return (
            false,
            format!(
                "这次一张都没改成：{}\n\
勾中的 {} 张卡内容都没动。可以少勾几张再试，或者把要求里\
\"改成什么\"写具体一点（比如「第16章往后改成：……」）。",
                reason,
                cards.len()
            ),
        );
    }
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let ts = stamp_short();
    for c in &done {
        let mut bak = bak_dir.join(format!("{}.{}.md", c, ts));
        let mut k = 2;
        while bak.exists() {
            // 同一秒里改两次也不许把上一份备份盖掉
            bak = bak_dir.join(format!("{}.{}-{}.md", c, ts, k));
            k += 1;
        }
        let oldc = olds.get(c).cloned().unwrap_or_default();
        let _ = _write(&bak, &format!("{}\n", oldc));
        // 大纲交回来的只有那两段，落盘前把程序记账的【已写章节】【原书目录】原样拼回去
        let newc = good_get(c).cloned().unwrap_or_default();
        let body = if c == "大纲" {
            outline_splice(&newc, &oldc)
        } else {
            newc
        };
        let _ = _write(&d.join(format!("{}.md", c)), &format!("{}\n", body));
    }
    let hit_txt = if hits.is_empty() {
        String::new()
    } else {
        format!(
            "（点名 {}）",
            hits.iter()
                .map(|(c, h, g)| format!("{} {}/{} 行", c, g, h))
                .collect::<Vec<_>>()
                .join("、")
        )
    };
    let drop_txt = if dropped.is_empty() {
        String::new()
    } else {
        format!("（没改成：{}）", dropped.join("、"))
    };
    act_log(
        "小说工坊",
        &format!(
            "《{}》改好 {} 张卡（{}），作者原话：{}{}{}",
            name,
            done.len(),
            done.join("、"),
            tchars(note.trim(), 120),
            hit_txt,
            drop_txt
        ),
    );
    let drop_note = if dropped.is_empty() {
        String::new()
    } else {
        format!("，还有 {} 张没改成", dropped.len())
    };
    progress(&format!("{} 张卡改好了{}", done.len(), drop_note), 1.0);
    let part: Vec<String> = hits
        .iter()
        .filter(|(_, h, g)| *g > 0 && *g < *h)
        .map(|(c, h, g)| format!("「{}」点名的 {} 行里只改到位 {} 行", c, h, g))
        .collect();
    let mut ar: Vec<String> = Vec::new();
    for c in &done {
        let ad = audits.get(c).cloned().unwrap_or_default();
        if !ad.is_empty() {
            let sf = novel_req_soft(&ad);
            let (sc, okn, totn) = novel_req_score(&ad);
            let sf_txt = if sf.is_empty() {
                String::new()
            } else {
                format!("（△ {}）", novel_req_soft_txt(&sf))
            };
            ar.push(format!(
                "  · {} 验收：{} 条里做到 {} 条，实现度 {:.0}%{}",
                c,
                totn,
                okn,
                sc * 100.0,
                sf_txt
            ));
        }
    }
    let arep = if ar.is_empty() {
        String::new()
    } else {
        format!("\n{}\n", ar.join("\n"))
    };
    let list_txt = done
        .iter()
        .map(|c| {
            let oldc = oldf.get(c).map(|s| s.as_str()).unwrap_or("");
            let newc = good_get(c).map(|s| s.as_str()).unwrap_or("");
            let suffix = if same.iter().any(|x| x == c) {
                "（模型认为这张不用动，交回来的和原来一样）"
            } else if c == "大纲" {
                "（大纲只改了【全书计划】【章节计划】两段，【已写章节】【原书目录】原样留着）"
            } else {
                ""
            };
            format!("  · {}：{} 字 → {} 字{}", c, nw(oldc), nw(newc), suffix)
        })
        .collect::<Vec<_>>()
        .join("\n");
    let drop_warn = if dropped.is_empty() {
        String::new()
    } else {
        let reason = if !why_stop.is_empty() {
            why_stop.clone()
        } else {
            fixes.clone()
        };
        let above = bak_dir
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        format!(
            "⚠ 这 {} 张没改成，内容还是原来的：{}\n原因：{}\n\
所以这几张和新改的那几张可能对不上：要么单独勾这几张再改一次，\
要么从 {} 还原改好的那几张。\n",
            dropped.len(),
            dropped.join("、"),
            reason,
            above
        )
    };
    let same_warn = if same.is_empty() {
        String::new()
    } else {
        format!(
            "⚠ 有 {} 张模型认为不用动：{}。要是你本来就是要改它，\
把要求写得更点名一点再改一次。\n",
            same.len(),
            same.join("、")
        )
    };
    let part_warn = if part.is_empty() {
        String::new()
    } else {
        format!(
            "⚠ {}，剩下的还是原来的句子。再改一次时把那几行要改成什么写出来。\n",
            part.join("；")
        )
    };
    let tip = if !cards.iter().any(|c| c == "前情摘要") && !cards.iter().any(|c| c == "故事线")
    {
        "提示：设定变了之后点一次「只更新记忆」，让前情摘要和故事线跟上新设定。"
    } else {
        ""
    };
    (
        true,
        format!(
            "已按同一条要求改好 {} 张卡（跑了 {} 轮模型，共 {:.0} 秒）：\n\
{}{}\n\
改之前的 {} 张都在 {}（文件名带时间，反复试也不会互相覆盖）\n\
{}{}{}{}",
            done.len(),
            tries,
            secs,
            list_txt,
            arep,
            done.len(),
            bak_dir.to_string_lossy(),
            drop_warn,
            same_warn,
            part_warn,
            tip
        ),
    )
}

#[cfg(test)]
mod scope_tests {
    use super::*;

    #[test]
    fn card_people_only_keep_current_chapter_names() {
        let state = "## 人物甲\n- 性别：男\n- 身份：父亲\n\n## 人物乙\n- 性别：女\n- 身份：女儿\n\n## 人物丙\n- 性别：男\n- 身份：路人\n";
        let cast = json!({"people": [{"name": "人物甲", "aliases": ["甲哥"]}]});
        let got = state_people_in_scope(state, &cast, "人物甲走进屋里，甲哥开口。");
        assert_eq!(got.len(), 1);
        assert!(got[0].starts_with("人物甲（男；"));
        assert!(
            !got.iter()
                .any(|x| x.contains("人物乙") || x.contains("人物丙"))
        );
    }

    #[test]
    fn card_people_match_alias_but_not_unseen() {
        let state = "## 人物甲\n- 性别：男\n- 身份：父亲\n\n## 人物乙\n- 性别：女\n- 身份：女儿\n";
        let cast = json!({"people": [
            {"name": "人物甲", "aliases": ["甲哥"]},
            {"name": "人物乙", "aliases": ["乙姐"]}
        ]});
        let got = state_people_in_scope(state, &cast, "乙姐看着窗外。");
        assert_eq!(got.len(), 1);
        assert!(got[0].starts_with("人物乙（女；"));
    }
}

#[cfg(test)]
mod continuity_req_tests {
    use super::*;

    #[test]
    fn 连续性短条目自成一条不被字数上限切掉() {
        let flat = ws_re().replace_all(CONTINUITY_RULES_SHORT, "").into_owned();
        assert!(flat.chars().count() <= NOVEL_REQ_ITEM_CHARS);
        assert!(flat.contains("持续/恒定事实无改变交代默认延续"));
        assert!(flat.contains("具体时刻佩戴/持有等可变属性按场景自然变化"));
        assert!(flat.contains("按最新明确记录理解"));
        assert!(flat.contains("跨章/跨天不算矛盾"));
        assert!(!flat.contains("旧章时间线"));
        assert!(!flat.contains("旧章物品与资源"));
    }
}

#[cfg(test)]
mod book_req_tests {
    use super::*;

    const REQ_TEXT: &str = "人物甲之后不得黑化\n事件A的真相只能由人物乙揭晓";

    fn book_env(name: &str, req: Option<&str>) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "sb-qck285-accept-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("小说").join(name)).unwrap();
        if let Some(r) = req {
            std::fs::write(
                root.join("小说").join(name).join(NOVEL_REQUIREMENTS_FILE),
                r,
            )
            .unwrap();
        }
        crate::novel::set_env(crate::novel::Env {
            home: root.clone(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port: 0,
            model: "假模型".to_string(),
            ctx: 8192,
        });
        root
    }

    fn plan_line() -> String {
        "第7章 阶段A收束7｜事件：1.人物甲做事件A 2.人物甲撞上人物乙 3.收尾7｜情绪：1.人物甲：平静→紧张｜钩子：悬念7"
            .to_string()
    }

    fn key(v: &Value) -> String {
        format!(
            "{}#{}#{}",
            v["src"].as_str().unwrap_or(""),
            v["text"].as_str().unwrap_or(""),
            v["批"].as_i64().unwrap_or(-1)
        )
    }

    #[test]
    fn book_requirements_accept_items_constraint_separate_batch() {
        let name = "测试书甲";
        let root = book_env(name, Some(REQ_TEXT));
        let body = "人物甲做了事件A，随后撞见人物乙。";
        let (items, _cut, _why) = novel_req_set(name, "", &plan_line(), 7, body);
        let book: Vec<&Value> = items
            .iter()
            .filter(|i| i["src"] == json!("全书要求"))
            .collect();
        assert!(!book.is_empty(), "有全书要求文件时清单必须含全书要求条目");
        for b in &book {
            assert_eq!(b["约束"], json!(true), "全书要求条目必须全部标约束");
        }
        for b in &book {
            assert!(
                items
                    .iter()
                    .all(|i| i["批"] != b["批"] || i["src"] == json!("全书要求")),
                "全书要求条目必须单独成批，不得与本章条目混批"
            );
        }
        let non_book: Vec<&Value> = items
            .iter()
            .filter(|i| i["src"] != json!("全书要求"))
            .collect();
        assert!(
            non_book.iter().any(|i| py_truthy(&i["情绪"])),
            "前提：本章情绪条目在场"
        );
        assert!(
            non_book.iter().any(|i| py_truthy(&i["钩子"])),
            "前提：本章钩子条目在场"
        );
        let root0 = book_env(name, None);
        let (items0, _, _) = novel_req_set(name, "", &plan_line(), 7, body);
        assert!(
            items0.iter().all(|i| i["src"] != json!("全书要求")),
            "空要求时不得出现全书要求条目"
        );
        let mut a: Vec<String> = items0.iter().map(key).collect();
        let mut b: Vec<String> = non_book.iter().map(|v| key(v)).collect();
        a.sort();
        b.sort();
        assert_eq!(
            a, b,
            "本章条目集合与分批不得因全书要求注入而变化（不挤占预算）"
        );
        let _ = std::fs::remove_dir_all(&root);
        let _ = std::fs::remove_dir_all(&root0);
    }

    #[test]
    fn book_requirements_accept_empty_file_unchanged() {
        let name = "测试书甲";
        let root = book_env(name, None);
        let body = "人物甲做了事件A，随后撞见人物乙。";
        let (items, _cut, _why) = novel_req_set(name, "", &plan_line(), 7, body);
        assert!(items.iter().all(|i| i["src"] != json!("全书要求")));
        assert!(
            !items
                .iter()
                .any(|i| i["text"].as_str().unwrap_or("").contains("不得黑化"))
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn book_requirements_rewrite_entries_inject_shared_block() {
        let revise = include_str!("../n17/novel_revise_chapter.rs");
        assert!(
            revise.contains("prompt.push_str(&novel_requirements_block(name));"),
            "改章提示词缺全书要求注入"
        );
        let append = include_str!("../n17/novel_append_chapter.rs");
        assert!(
            append.contains("prompt.push_str(&novel_requirements_block(name));"),
            "续写追加提示词缺全书要求注入"
        );
        let expand = include_str!("../n13.rs");
        assert!(
            expand.contains("p.push_str(&novel_requirements_block(name));"),
            "整章扩写提示词缺全书要求注入"
        );
        assert!(
            expand.contains("q.push_str(&novel_requirements_block(name));"),
            "写前问答提示词缺全书要求注入"
        );
        let clean = include_str!("../n17/novel_clean_junk.rs");
        assert!(clean.contains("只作识别参照"), "清理点名趟缺限称形态注入");
    }

    #[test]
    fn book_requirements_not_injected_into_mech_ops() {
        let seg = include_str!("../n19.rs");
        assert!(
            !seg.contains("novel_requirements"),
            "重新分段是字不许改的机械操作，不得注入要求"
        );
    }

    /// QCK-285 REQ-005：计划/任务单/审查/修候选类入口按硬约束形态注入本书写作要求。
    /// 测法＝源文件静态守卫（照本片 `book_requirements_rewrite_entries_inject_shared_block`）：
    /// 这些入口都在大函数里、参数不同，逐个起假服务器代价远大于收益，故只核对注入调用在场与处数。
    #[test]
    fn book_requirements_plan_entries_inject_hard_block() {
        let n03 = include_str!("../n03.rs");
        assert_eq!(
            n03.matches("novel_requirements_block(name)").count(),
            2,
            "补任务单与按原话拆各需 1 处注入"
        );
        let n04 = include_str!("../n04.rs");
        assert!(
            n04.matches("novel_requirements_block(name)").count() >= 3,
            "细化主入口＋拆节拍＋校准卷边界都要注入"
        );
        let pa = include_str!("../n06/plan_audit.rs");
        assert_eq!(
            pa.matches("novel_requirements_block(name)").count(),
            6,
            "六道计划核查各需 1 处注入"
        );
        let vol = include_str!("../n05/volume.rs");
        assert!(
            vol.contains("let req_blk = novel_requirements_block(name);"),
            "修卷子子趟缺共享要求块"
        );
        assert!(
            vol.matches("req_blk").count() >= 11,
            "修卷子各子趟（判定/重写/补问/审计）注入处数不足"
        );
        let eo = include_str!("../n06/novel_extend_outline.rs");
        assert!(
            eo.matches("novel_requirements_block(name)").count() >= 2,
            "批量续排与单章顶补都要注入"
        );
        for (file, src) in [
            ("plan_volume.rs", include_str!("../n06/plan_volume.rs")),
            (
                "blueprint_regex.rs",
                include_str!("../n06/blueprint_regex.rs"),
            ),
            (
                "novel_revise_problems.rs",
                include_str!("../n16/novel_revise_problems.rs"),
            ),
            ("draft.rs", include_str!("../n14/draft.rs")),
        ] {
            assert!(
                src.contains("novel_requirements_block_text(req_text)"),
                "{file} 的无书名入口缺硬约束块注入"
            );
        }
        let pv = include_str!("../n06/plan_volume.rs");
        assert!(
            pv.contains("&novel_requirements_read(name)"),
            "分卷规范化调用点没把本书要求原文传下去"
        );
        let br = include_str!("../n06/blueprint_regex.rs");
        assert!(
            br.contains("let req_txt = novel_requirements_read(name);"),
            "蓝图锚点调用点没读本书要求"
        );
        let dr = include_str!("../n14/draft.rs");
        assert!(
            dr.contains("novel_requirements_block(name)"),
            "写前问答回写章节计划缺注入"
        );
        let n13 = include_str!("../n13.rs");
        assert_eq!(
            n13.matches("novel_requirements_block(name)").count(),
            3,
            "整章扩写主趟＋分场趟＋写前问答各 1 处"
        );
        let n14 = include_str!("../n14.rs");
        assert!(
            n14.contains("novel_requirements_block(name),\n            skill_blk,"),
            "补收尾/补钩子趟缺注入"
        );
    }

    /// QCK-285 REQ-005：查重后的定点重写只是换说法（剧情/人物/时间线都不许变），
    /// 属机械改写，不注入要求块——注入反而会给它"顺手改剧情"的由头。
    #[test]
    fn book_requirements_not_injected_into_dedup_rewrite() {
        let n14 = include_str!("../n14.rs");
        let seg = n14
            .split("下面这一章有几处跟别的文字雷同")
            .nth(1)
            .unwrap_or("")
            .split("chat_auto(&q")
            .next()
            .unwrap_or("");
        assert!(!seg.is_empty(), "查重定点重写提示词锚点没找到");
        assert!(
            !seg.contains("novel_requirements"),
            "查重定点重写是机械换说法，不得注入本书写作要求"
        );
    }

    /// QCK-285 REQ-006：事实提取/总结/记录类入口按「只作参照」形态注入。
    /// 测法＝源文件静态守卫（这些趟都在带整套书环境的流程里，逐个起假服务器不划算）：
    /// 核对每个入口的参照块调用在场与处数；参照块措辞由 n06 的
    /// `book_requirements_ref_block_keeps_original_text_and_reference_only_words` 证明，
    /// 空要求＝空串（提示词与改前逐字一致）由 plan_state 的记录型假服务器用例证明。
    #[test]
    fn book_requirements_ref_block_in_extraction_entries() {
        for (file, src, want) in [
            (
                "n11/novel_storyboard_dir.rs",
                include_str!("../n11/novel_storyboard_dir.rs"),
                2,
            ),
            (
                "n18/memory_ckpt.rs",
                include_str!("../n18/memory_ckpt.rs"),
                1,
            ),
            (
                "n16/novel_revise_problems.rs",
                include_str!("../n16/novel_revise_problems.rs"),
                1,
            ),
            (
                "n16/novel_req_hard.rs",
                include_str!("novel_req_hard.rs"),
                2,
            ),
            ("n09.rs", include_str!("../n09.rs"), 1),
            ("n06/plan_state.rs", include_str!("../n06/plan_state.rs"), 2),
            (
                "n06/novel_archive_path.rs",
                include_str!("../n06/novel_archive_path.rs"),
                1,
            ),
            ("n21.rs", include_str!("../n21.rs"), 2),
            ("n10.rs", include_str!("../n10.rs"), 2),
        ] {
            // 只数生产代码：测试模块里守卫自己写的匹配串不算注入
            let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
            assert_eq!(
                prod.matches("novel_requirements_ref_block(name)").count(),
                want,
                "{file} 的参照块注入处数应为 {want}"
            );
        }
        // 文笔文风：提取趟（当前文笔总结＋状态卡整理）吃参照，优化规范趟吃硬块
        let n10 = include_str!("../n10.rs");
        let n10_prod = n10.split("#[cfg(test)]").next().unwrap_or(n10);
        assert_eq!(
            n10_prod.matches("novel_requirements_block(name)").count(),
            1,
            "优化版文风是续写规范生成，应有 1 处硬约束注入"
        );
    }

    /// QCK-285 v0.2 口径：计划时间线锚点/审查与计划节点生成是「给未写章节排」的规划生成，
    /// 不属事实提取，按硬约束块注入（spec REQ-005 的 n21 部分）。
    #[test]
    fn book_requirements_plan_timeline_entries_use_hard_block() {
        let n21 = include_str!("../n21.rs");
        let n21_prod = n21.split("#[cfg(test)]").next().unwrap_or(n21);
        assert_eq!(
            n21_prod.matches("novel_requirements_block(name)").count(),
            2,
            "锚点规划（共享 req）与计划节点生成各 1 处硬约束注入"
        );
        assert!(
            n21.contains("let req = novel_requirements_block(name);"),
            "锚点规划与锚点审查共用一份硬约束块"
        );
        assert_eq!(
            n21.matches("{req}\\").count(),
            2,
            "锚点规划趟与锚点审查趟各挂一次要求块"
        );
    }

    /// QCK-285 REQ-006/REQ-007 边界：只答一字/只判归属的二值复核趟不注入——
    /// 它们 8～16 token 出「是/否」，要求块既没有信息增益又会稀释「只回答一个字」。
    #[test]
    fn book_requirements_not_injected_into_binary_verifiers() {
        let plot = include_str!("../n18/plot_fact_merge.rs");
        assert!(
            !plot.contains("novel_requirements"),
            "故事线三条线索复核都是只答一字，不得注入"
        );
        let cast = include_str!("../n18/cast_merge.rs");
        assert!(!cast.contains("novel_requirements"), "别称归一判定不注入");
        let n10 = include_str!("../n10.rs");
        let seg = n10
            .split("pub fn _state_fix_lifecycle(")
            .nth(1)
            .unwrap_or("")
            .split("pub fn ")
            .next()
            .unwrap_or("");
        assert!(!seg.is_empty(), "生命周期判定趟锚点没找到");
        assert!(
            !seg.contains("novel_requirements"),
            "生命周期二值判定不注入"
        );
        let n09 = include_str!("../n09.rs");
        let seg = n09
            .split("pub fn _fs_verdicts(")
            .nth(1)
            .unwrap_or("")
            .split("pub fn ")
            .next()
            .unwrap_or("");
        assert!(!seg.is_empty(), "伏笔复核解析锚点没找到");
        assert!(
            !seg.contains("novel_requirements"),
            "伏笔二值复核是通用 JSON 解析入口，不注入"
        );
        let twin = include_str!("../n18/memory_ckpt.rs")
            .split("pub fn novel_twin_clash(")
            .nth(1)
            .unwrap_or("")
            .split("\npub fn ")
            .next()
            .unwrap_or("")
            .to_string();
        assert!(!twin.is_empty(), "撞名判定趟锚点没找到");
        assert!(
            !twin.contains("novel_requirements"),
            "撞名判定只挑重名，不注入要求"
        );
    }

    /// QCK-285 v0.3：第三片覆盖表清出的 7 处 spec 未列缺口全部补齐注入。
    /// 测法＝源文件静态守卫（逐处核对注入点存在、形态正确、处数不多不少）；
    /// 提示词层的真实形态由 n14（硬块入草稿查问题）、n08（提料参照）、
    /// n11（粘贴拆镜参照）的记录型/纯函数用例证明。
    #[test]
    fn book_requirements_slice3_gaps_all_injected() {
        // 参照形态：6 处事实提取/总结/记录趟
        for (file, src, want) in [
            ("n07.rs", include_str!("../n07.rs"), 1),
            (
                "n08/novel_extract_prompt.rs",
                include_str!("../n08/novel_extract_prompt.rs"),
                1,
            ),
            (
                "n08/novel_ledger_cards.rs",
                include_str!("../n08/novel_ledger_cards.rs"),
                1,
            ),
            (
                "n08/novel_ledger_rows.rs",
                include_str!("../n08/novel_ledger_rows.rs"),
                1,
            ),
            (
                "n08/novel_material_text.rs",
                include_str!("../n08/novel_material_text.rs"),
                1,
            ),
            (
                "n11/novel_storyboard_dir.rs",
                include_str!("../n11/novel_storyboard_dir.rs"),
                2,
            ),
        ] {
            let prod = src.split("#[cfg(test)]").next().unwrap_or(src);
            assert_eq!(
                prod.matches("novel_requirements_ref_block(name)").count(),
                want,
                "{file} 的参照块注入处数应为 {want}"
            );
        }
        // 逐处锚点：注入必须落在对应趟自己的提示词里，不是别处蹭到的同形参调用
        let n07 = include_str!("../n07.rs");
        let seg = n07
            .split("pub fn novel_import_summaries(")
            .nth(1)
            .unwrap_or("")
            .split("第 {}～{} 章的原文")
            .next()
            .unwrap_or("");
        assert!(
            seg.contains("novel_requirements_ref_block(name)"),
            "导入逐章摘要提示词缺参照块"
        );
        let lt = include_str!("../n08/novel_ledger_rows.rs");
        assert!(
            lt.contains("\"{}{}下面有《{}》的逐章素材"),
            "逐章台账提示词缺参照块占位"
        );
        let mt = include_str!("../n08/novel_material_text.rs");
        assert!(
            mt.contains("let req_ref = novel_requirements_ref_block(name);")
                && mt.contains("\"{}下面是《{}》大书导入的分段滚动汇总"),
            "大书分段汇总提示词缺参照块"
        );
        let sb = include_str!("../n11/novel_storyboard_dir.rs");
        assert!(
            sb.contains("\"{}{}下面是《{}》第 {} 章的正文，把它拆成场景表"),
            "粘贴文本拆镜提示词缺参照块占位"
        );
        // 硬块形态：草稿查问题（核对创作稿，要求是找违反的对照口径）
        let dr = include_str!("../n14/draft.rs");
        let dr_prod = dr.split("#[cfg(test)]").next().unwrap_or(dr);
        let seg = dr
            .split("pub(super) fn draft_check_prompt(")
            .nth(1)
            .unwrap_or("")
            .split("pub(super) fn check_chapter_draft(")
            .next()
            .unwrap_or("");
        assert!(
            seg.contains("let mut req = novel_requirements_block(name);"),
            "草稿查问题缺本书硬约束块注入"
        );
        assert!(
            seg.contains("if !req.is_empty()"),
            "草稿查问题的对照口径附加句必须只在有要求时出现（空文件保持逐字一致）"
        );
        assert!(
            seg.contains("{}【本章分场表"),
            "草稿查问题的要求块要落在分场表之前"
        );
        assert!(
            seg.contains("本趟仍以「只列明确需要修改的关键问题、不改写草稿」为限"),
            "草稿查问题要保持只找毛病不改写的原限定"
        );
        assert!(
            dr_prod.contains("novel_requirements_block(name)"),
            "draft.rs 生产代码应有硬块注入"
        );
    }
}
