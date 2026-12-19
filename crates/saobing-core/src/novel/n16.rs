//! 旧版 llama-console.py 13442–14191 的逐函数迁移。
#![allow(unused_imports)]
#![allow(dead_code)]
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- 本片常量（旧版同名常量，本片自留一份）

/// 旧版 `NOVEL_REQ_DONE`（13463）：实现度低于这个数就带着缺陷清单让它自己重写一遍。
const NOVEL_REQ_DONE: f64 = 0.95;
/// 旧版 `NOVEL_MAX_OUT`：单次请求最多要这么多输出 token。
const NOVEL_MAX_OUT: u64 = 8192;
/// 旧版 `NOVEL_CARD_NAMES`：记忆卡的七张卡名（顺序照旧版）。
const NOVEL_CARD_NAMES: [&str; 7] = [
    "设定卡",
    "人物状态",
    "大纲",
    "前情摘要",
    "故事线",
    "其他",
    "开书备注",
];
/// 旧版 `NOVEL_REQ_MAX_ITEMS`：一次最多验这几条，多了模型开始串行答错行。
const NOVEL_REQ_MAX_ITEMS: usize = 8;
/// 旧版 `NOVEL_REQ_ITEM_CAP`：短条目（任务单那种一句一场）可以一次多核到这几条。
const NOVEL_REQ_ITEM_CAP: usize = 11;
/// 旧版 `NOVEL_REQ_ITEM_CHARS`：单条检查点最多几个字。
const NOVEL_REQ_ITEM_CHARS: usize = 60;

// ---------------------------------------------------------------- 小工具

/// 取前 n 个字符（Python `s[:n]`）。

/// 旧版 `nw = lambda s: len(re.sub(r"\s", "", s))`：不算空白之后几个字。
fn nw(s: &str) -> usize {
    s.chars().filter(|c| !c.is_whitespace()).count()
}

/// Python 真值判断。

/// Python `str(v)` 的近似：拼进字符串时用的显示形态。
fn disp(v: &Value) -> String {
    match v {
        Value::Null => "None".to_string(),
        Value::Bool(b) => {
            if *b {
                "True".to_string()
            } else {
                "False".to_string()
            }
        }
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        other => other.to_string(),
    }
}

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

/// 旧版 `novel_card_items`：把记忆卡里已经定死的事实也切成检查点，跟作者点名的要求走同一道验收
/// （2026-10-29 他的原话："写完/让模型改某个章节后，让其核对内容是否和记忆卡及计划章节的
/// 概述是否对的上，对不上就让其修改"）。只挑当得了事实核的两类：
/// 人物状态里在场的人——名字和身份不许换（本地 9B 写着写着把妈写成姐是常态）。
/// 故事线的「下一章接点」不再进验收：它是可能过期的锚，曾让连续几章都从
/// "端着果盘走进来"那一幕开头（2026-12-06）。开头由模型看上一章正文结尾自己判断。
/// 设定卡那种腔调/世界观描述没法逐条判"有没有写出来"，不进来凑数分母。
pub fn novel_card_items(name: &str, n: i64) -> Vec<Value> {
    let d = _novel_dir(name);
    let mut out: Vec<String> = Vec::new();
    let state_txt = _read(&d.join("人物状态.md"));
    // 关系表要一起查：婆媳那条边只活在表里，人物状态里没有（2026-12-10 实测）
    let (_anchor, cast) = novel_cast_load(name);
    let cast_v: Value = cast.unwrap_or_else(|| json!({}));
    // 性别要跟着名字一起交出去：验收模型手里没有性别，就判不出「父女」被写成「父子」
    let who: Vec<String> = state_people(&state_txt)
        .iter()
        .filter(|p| py_truthy(&p["name"]))
        .map(|p| {
            let sex0 = p["sex"].as_str().unwrap_or("").trim().to_string();
            let sex = if sex0.is_empty() {
                "性别不明".to_string()
            } else {
                sex0
            };
            let role0 = p["role"].as_str().unwrap_or("").to_string();
            let role = if role0.is_empty() {
                "身份不明".to_string()
            } else {
                role0
            };
            format!("{}（{}；{}）", disp(&p["name"]), sex, role)
        })
        .collect();
    if !who.is_empty() {
        out.push(format!(
            "这几个人还是这几个人，名字和身份都不许换：{}",
            who.iter().take(5).cloned().collect::<Vec<_>>().join(" ")
        ));
    }
    if !state_txt.trim().is_empty() {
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
        out.extend(cast_kin_dangling(&state_txt, &cast_v));
    }
    // 物品/资源与时间线：这两节在「其他.md」里，和人物状态一样是已经写定的事实。
    // 不把整节塞进检查点：只取最近几条，要求模型按卡核对，别让一张卡挤掉作者要求。
    let other_txt = _read(&d.join("其他.md"));
    let strip_re = Regex::new(r"^\s*[-*·、]\s*").unwrap();
    let chap_re = Regex::new(r"第\s*(\d+)\s*章").unwrap();
    for key in ["物品与资源", "时间线"] {
        let sec = plot_section(&other_txt, key);
        let mut lines: Vec<String> = sec
            .split('\n')
            .filter(|x| !x.trim().is_empty())
            .map(|x| strip_re.replace(x, "").trim().to_string())
            .collect();
        lines.retain(|x| !matches!(x.as_str(), "（没有）" | "（空的）" | "（暂无）"));
        if key == "时间线" {
            // 只保留已经写完的旧章记录，避免把当前章/后续章误当成旧历史。
            lines.retain(|x| {
                chap_re
                    .captures(x)
                    .and_then(|c| c.get(1))
                    .and_then(|m| m.as_str().parse::<i64>().ok())
                    .map(|no| no < n)
                    .unwrap_or(true)
            });
        }
        if !lines.is_empty() {
            let tail: Vec<String> = lines[lines.len().saturating_sub(4)..].to_vec();
            let text = if key == "时间线" {
                format!(
                    "【旧章时间线·只防倒退】{}。核对口径：这些是前面章节已经发生的时间/地点记录，不是本章要重写的场景，也不要求本章沿用这些时间地点；本章推进到新时间、新地点、新场景都正常，只有时间倒回更早、重复已发生的旧事或与已发生事实矛盾才算违反。",
                    tail.join("；")
                )
            } else {
                format!(
                    "【旧章物品与资源·只防倒退】{}。核对口径：这些是前面章节已经写定的事实，不是要求本章重写或照搬；本章正常使用/消耗/新增物品正常，只有凭空恢复已丢/已用/送人的物品或和旧事实矛盾才算违反。",
                    tail.join("；")
                )
            };
            out.push(text);
        }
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
) -> (Vec<Value>, Vec<Value>, String) {
    let nu = n as u64;
    let tl = novel_plan_title_only(plan_txt, nu);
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
    let mut cards: Vec<Value> = novel_card_items(name, n)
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

// ---------------------------------------------------------------- 修订闭环（CHG-001）

/// 把硬缺口与事实矛盾汇成修订问题清单：硬缺口在前逐条，事实矛盾汇总一条。
/// 软缺口（写得不够等）不进清单——只有硬缺口和事实矛盾触发问答循环。
pub fn novel_revise_problems(hard: &[Value], fact_bad: bool, fact_why: &str) -> Vec<Value> {
    let mut out: Vec<Value> = hard
        .iter()
        .map(|d| {
            json!({
                "src": "硬缺口",
                "text": d.get("text").and_then(|v| v.as_str()).unwrap_or(""),
                "why": d.get("why").and_then(|v| v.as_str()).unwrap_or(""),
            })
        })
        .collect();
    if fact_bad {
        out.push(json!({
            "src": "事实矛盾",
            "text": "事实一致性复核",
            "why": fact_why,
        }));
    }
    out
}

/// 让模型为每条问题现给候选修改口径（每条 2–3 个），供作者点选或自写。
/// 解析失败或条数不齐时该条 opts 留空，界面仍允许自写；不替作者选择。
pub fn novel_revise_options(problems: &[Value], body: &str) -> Vec<Value> {
    if problems.is_empty() {
        return problems.to_vec();
    }
    let lines = problems
        .iter()
        .enumerate()
        .map(|(i, d)| {
            format!(
                "（{}）[{}] {}｜判词：{}",
                i + 1,
                d.get("src").and_then(|v| v.as_str()).unwrap_or(""),
                d.get("text").and_then(|v| v.as_str()).unwrap_or(""),
                d.get("why").and_then(|v| v.as_str()).unwrap_or(""),
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let q = format!(
        "下面是一章正文没通过验收的问题清单。给每一条问题列 2–3 个候选修改口径：\
每条口径说清“改哪里、改成什么口径”，一句话，供作者点选；作者也可以不选、自己写。\
不要解释、不要判对错。\n\
只输出 JSON：{{\"口径\":[[\"…\",\"…\"],[\"…\"]]}}；\
组的个数与问题条数一致、按顺序排。\n\n\
== 问题清单 ==\n{}\n\n== 当前正文（节选）==\n{}\n",
        lines,
        tchars(body, 3000)
    );
    let mut out = problems.to_vec();
    if let Ok(r) = chat_auto(&q, SYS_PROMPT, 600, 0.2) {
        let t = if r.think_only {
            String::new()
        } else {
            r.text.trim().to_string()
        };
        if let Some(d) = n15_json_obj(&t) {
            if let Some(arr) = d.get("口径").and_then(|v| v.as_array()) {
                for (i, o) in out.iter_mut().enumerate() {
                    let picks: Vec<String> = arr
                        .get(i)
                        .and_then(|v| v.as_array())
                        .map(|a| {
                            a.iter()
                                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                                .collect()
                        })
                        .unwrap_or_default();
                    if !picks.is_empty() {
                        if let Some(m) = o.as_object_mut() {
                            m.insert("opts".to_string(), json!(picks));
                        }
                    }
                }
            }
        }
    }
    out
}

/// 把作者逐条的所选口径/自写说明拼成整章重写的修改要求。
pub fn novel_revise_hint(problems: &[Value], answers: &[Value]) -> String {
    let mut body = String::new();
    for (i, d) in problems.iter().enumerate() {
        let a = answers.get(i);
        let pick = a
            .and_then(|v| v.get("pick"))
            .and_then(|n| n.as_i64())
            .unwrap_or(-1);
        let custom = a
            .and_then(|v| v.get("text"))
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        let opts = d
            .get("opts")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        let chosen = if pick >= 0 {
            opts.get(pick as usize)
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string()
        } else {
            String::new()
        };
        let how = if !custom.is_empty() {
            custom
        } else if !chosen.is_empty() {
            chosen
        } else {
            "按你的判断补足这一条，但必须在正文里真的写出来".to_string()
        };
        body.push_str(&format!(
            "- [{}]{}：{}（判词：{}）\n  重写口径：{}\n",
            i + 1,
            d.get("src").and_then(|v| v.as_str()).unwrap_or(""),
            d.get("text").and_then(|v| v.as_str()).unwrap_or(""),
            d.get("why").and_then(|v| v.as_str()).unwrap_or(""),
            how
        ));
    }
    format!(
        "\n\n== 上一版这些地方没通过验收，作者已给口径，整章重写必须逐条改掉 ==\n{}\n\
每一条都要在正文里有对应的具体文字（谁做了什么、说了哪句话），不许只在结尾概括一句带过，\
也不许删掉已经写好的场面来换；作者没点到的地方保持原意。\n",
        body
    )
}

/// 人物状态卡按「## 姓名」切块：返回 [(姓名, 块正文)]。
fn state_blocks(txt: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for ln in txt.lines() {
        if let Some(rest) = ln.trim().strip_prefix("## ") {
            out.push((rest.trim().to_string(), String::new()));
        } else if let Some((_, body)) = out.last_mut() {
            body.push_str(ln);
            body.push('\n');
        }
    }
    out
}

fn state_block_dead(body: &str) -> bool {
    body.contains("[已终结]")
        || body.contains("[不可逆]")
        || body.contains("已死亡")
        || body.contains("已死")
        || body.contains("身亡")
        || body.contains("阵亡")
}

fn state_heading_has(txt: &str, nm: &str) -> bool {
    txt.lines()
        .map(|l| l.trim())
        .filter(|l| l.starts_with("## "))
        .any(|l| l.trim_start_matches("## ").contains(nm))
}

/// 程序检索：人物状态里每个人物是否被后续章节计划或续写蓝图提到（可能复活/回归的人要保守保留）。
fn state_future_hits(name: &str, old_state: &str) -> HashMap<String, String> {
    let people = state_blocks(old_state);
    if people.is_empty() {
        return HashMap::new();
    }
    let have = novel_chapters(name)
        .iter()
        .filter_map(|p| novel_chapter_no(p))
        .max()
        .unwrap_or(0);
    let rows = novel_plan_rows(name);
    let bp = novel_blueprint_read(name);
    let mut out: HashMap<String, String> = HashMap::new();
    for (nm, _body) in people {
        let mut bits: Vec<String> = Vec::new();
        if bp.lines().any(|l| l.contains(&nm)) {
            bits.push("续写蓝图提到".to_string());
        }
        let mut plan_nos: Vec<i64> = Vec::new();
        for r in &rows {
            let no = r["no"].as_i64().unwrap_or(0);
            if no <= have || no == 0 {
                continue;
            }
            let line = r["line"].as_str().unwrap_or("");
            if line.contains(&nm) {
                plan_nos.push(no);
            }
        }
        if !plan_nos.is_empty() {
            let shown: Vec<String> = plan_nos
                .iter()
                .take(8)
                .map(|x| format!("第{}章", x))
                .collect();
            let more = if plan_nos.len() > shown.len() {
                format!(" 等共 {} 章计划", plan_nos.len())
            } else {
                String::new()
            };
            bits.push(format!("后续章节计划提到（{}{}）", shown.join("、"), more));
        }
        if !bits.is_empty() {
            out.insert(nm, bits.join("；"));
        }
    }
    out
}

fn card_section_labels(card: &str) -> &'static [&'static str] {
    match card {
        "故事线" => &["主线", "已发生", "在跑的线索", "下一章接点"],
        "其他" => &["在跑的线索", "下一章接点", "物品与资源", "时间线", "其他"],
        _ => &[],
    }
}

fn line_has_label(line: &str, label: &str) -> bool {
    let mut t = line.trim();
    while let Some(rest) = t.strip_prefix('#') {
        t = rest.trim_start();
    }
    if let Some(rest) = t.strip_prefix(label) {
        let rest = rest.trim_start();
        rest.starts_with('：') || rest.starts_with(':')
    } else {
        false
    }
}

fn block_field_names(body: &str) -> Vec<String> {
    body.lines()
        .filter_map(|l| {
            let t = l.trim().strip_prefix("- ")?;
            let name = t.split(['：', ':']).next().unwrap_or("").trim();
            if name.is_empty() {
                None
            } else {
                Some(name.to_string())
            }
        })
        .collect()
}

/// 压缩后必须保持原卡片格式：首行 # 卡名；故事线/其他保留原有小节标题顺序；人物状态保持人块+字段列表。
fn validate_compressed_card(
    card: &str,
    old: &str,
    new_txt: &str,
    future_hits: &HashMap<String, String>,
) -> Result<(), String> {
    let mut lines = new_txt.lines();
    let first = lines.next().unwrap_or("").trim();
    if first != format!("# {}", card) {
        return Err(format!("首行必须是「# {}」", card));
    }
    let labels = card_section_labels(card);
    if !labels.is_empty() {
        let mut last_pos: Option<usize> = None;
        let new_lines: Vec<&str> = new_txt.lines().collect();
        for &lab in labels {
            let in_old = old.lines().any(|l| line_has_label(l, lab));
            if !in_old {
                continue;
            }
            let pos = new_lines.iter().position(|l| line_has_label(l, lab));
            let Some(pos) = pos else {
                return Err(format!("缺少原来的小节标题「{}：」", lab));
            };
            if let Some(lp) = last_pos {
                if pos <= lp {
                    return Err(format!("小节标题「{}：」顺序变了", lab));
                }
            }
            last_pos = Some(pos);
        }
        return Ok(());
    }
    if card == "人物状态" {
        // 头部和第一个 ## 之间不能夹解释文字
        let mut seen_person = false;
        for l in new_txt.lines().skip(1) {
            let t = l.trim();
            if t.starts_with("## ") {
                seen_person = true;
                continue;
            }
            if !seen_person && !t.is_empty() {
                return Err("人物状态卡头部和第一个 ## 人物块之间不能写说明文字".to_string());
            }
            if seen_person && !t.is_empty() && !t.starts_with('-') {
                return Err("人物状态块里每一行必须保持「- 字段：值」格式".to_string());
            }
        }
        if !seen_person {
            return Err("人物状态卡没有「## 人物」块".to_string());
        }
        let old_blocks = state_blocks(old);
        let new_blocks = state_blocks(new_txt);
        for (nm, old_body) in &old_blocks {
            let alive = !state_block_dead(old_body);
            let must_keep = alive || future_hits.contains_key(nm);
            let nb = new_blocks
                .iter()
                .find(|(n, _)| n.contains(nm.as_str()) || nm.contains(n.as_str()));
            if must_keep && nb.is_none() {
                return Err(format!("丢了必须保留的人物块「{}」", nm));
            }
            if let Some((_, new_body)) = nb {
                let old_fields = block_field_names(old_body);
                let new_fields = block_field_names(new_body);
                let mut missing: Vec<String> = Vec::new();
                for f in old_fields {
                    let keep_field = must_keep && !new_fields.iter().any(|x| x == &f);
                    if keep_field {
                        missing.push(f);
                    }
                }
                if !missing.is_empty() {
                    return Err(format!(
                        "人物「{}」的字段格式少了：{}",
                        nm,
                        missing.join("、")
                    ));
                }
            }
        }
        return Ok(());
    }
    Ok(())
}

fn other_protected_lines(txt: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut in_sec = false;
    for ln in txt.lines() {
        let t = ln.trim();
        let is_head = [
            "在跑的线索：",
            "在跑的线索:",
            "下一章接点：",
            "下一章接点:",
            "物品与资源：",
            "物品与资源:",
            "时间线：",
            "时间线:",
        ]
        .iter()
        .any(|k| t.starts_with(k));
        if is_head {
            in_sec = true;
            continue;
        }
        if t.starts_with("其他：")
            || t.starts_with("其他:")
            || t.starts_with("主线：")
            || t.starts_with("主线:")
            || t.starts_with('#')
        {
            in_sec = false;
            continue;
        }
        if in_sec && !t.is_empty() {
            out.push(t.to_string());
        }
    }
    out
}

/// 手动压缩记忆卡：模型压缩到更短，但不允许截断/省略未回收线索和关键事实；改前留底。
pub fn novel_compress_memory(
    name: &str,
    cards: &[String],
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let d = _novel_dir(name);
    let allowed = ["前情摘要", "故事线", "其他", "人物状态"];
    let mut seen: HashSet<String> = HashSet::new();
    let mut targets: Vec<String> = cards
        .iter()
        .map(|x| x.trim().to_string())
        .filter(|x| allowed.iter().any(|a| *a == x.as_str()))
        .filter(|x| seen.insert(x.clone()))
        .collect();
    if targets.is_empty() {
        targets = allowed
            .iter()
            .filter(|c| d.join(format!("{}.md", c)).is_file())
            .map(|c| c.to_string())
            .collect();
    }
    if targets.is_empty() {
        return (false, "没有可压缩的记忆卡".to_string());
    }
    let mut notes: Vec<String> = Vec::new();
    let mut okn = 0usize;
    let mut failed: Vec<String> = Vec::new();
    if targets
        .iter()
        .any(|c| matches!(c.as_str(), "前情摘要" | "故事线" | "其他"))
    {
        let max_ch = novel_chapters(name)
            .iter()
            .filter_map(|p| novel_chapter_no(p))
            .max()
            .unwrap_or(0);
        if max_ch > 0 {
            progress("压缩记忆：正在按每5章整理/滚动剧情归档…", 0.03);
            let (_ac, amsg) = novel_archive_sync(name, max_ch, progress);
            if !amsg.is_empty() {
                notes.push(amsg);
            }
        }
    }
    for (i, card) in targets.iter().enumerate() {
        let p = d.join(format!("{}.md", card));
        if !p.is_file() {
            failed.push(format!("{}不存在", card));
            continue;
        }
        let old = _read(&p);
        if old.trim().is_empty() {
            continue;
        }
        progress(
            &format!("正在压缩「{}」…（{}/{}）", card, i + 1, targets.len()),
            0.05 + 0.9 * i as f64 / targets.len().max(1) as f64,
        );
        let old_show = old.trim();
        let future_hits = if card == "人物状态" {
            state_future_hits(name, old_show)
        } else {
            HashMap::new()
        };
        let state_extra = if card == "人物状态" {
            let hits_txt = if future_hits.is_empty() {
                "（程序没在后续章节计划和续写蓝图里检索到这些人物；但仍按下面规则判断）".to_string()
            } else {
                future_hits
                    .iter()
                    .map(|(nm, why)| format!("- {}：{}", nm, why))
                    .collect::<Vec<_>>()
                    .join("\n")
            };
            format!(
                "\n\n【人物状态压缩特别规则（必须遵守）】\n1. 活着、状态未终结的人物：整块保留当前状态/位置/目标/关系/称呼/年龄/技能能力/物品/未回收伏笔，只删重复过时枝节，绝对不能删除人物块。\n2. 已死亡/退场（[已终结]/[不可逆]）人物：\n   - 若后续章节计划或续写蓝图里还会出现、可能复活/回归、或还有未回收伏笔涉及他：绝对不能删除、不能压太狠；保留死前完整状态，尤其技能/能力/物品/关系/称呼/年龄/位置/目标/未回收线索，只删重复。\n   - 只有后续章节计划和续写蓝图都完全不提他、也没有复活/回归/遗留影响线索时，才可压成一条「## 姓名 / - 状态：[已终结] 已死亡或已退场（第N章）」，或删除整块。\n3. 无论生死：人物已经获得的技能/能力/物品/关系/称呼不会因死亡消失；如果后续复活/回归必须继续有效，压缩时不得删掉这些。\n【程序检索：后续章节计划/续写蓝图仍提到的人物（这些必须保守保留，不得删除、不得压太狠）】\n{}\n",
                hits_txt
            )
        } else {
            String::new()
        };
        let other_extra = if card == "其他" {
            "\n\n【「其他」卡压缩硬规则】「在跑的线索」「下一章接点」「物品与资源」「时间线」四节必须原样保留，不得改写、删改、合并或压缩；只允许压缩「其他」里的杂项/叙述性内容。伏笔/线索/时间线/物品都不能压掉。"
        } else {
            ""
        };
        let prompt = format!(
            "下面是小说《{}》的「{}」记忆卡。请把它压缩：只删掉重复、过时、可合并的枝节和重复解释；\
必须完整保留所有未回收伏笔/约定/悬念、人物状态/关系/称呼/年龄、时间线/日期、物品与资源、关键事实和因果。\
不许编造、不许改事实、不许截断、不许用省略号省略内容。\
只输出压缩后的完整「{}」卡片全文，第一行写「# {}」，不要解释。{}{}\n\n{}",
            name, card, card, card, state_extra, other_extra, old_show
        );
        let r = match chat_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.3) {
            Ok(r) => r,
            Err(e) => {
                failed.push(format!("{}：模型调用失败（{}）", card, e));
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            failed.push(format!(
                "{}：模型没返回内容（{}）",
                card,
                novel_blank_reason(&r)
            ));
            continue;
        }
        if r.finish == "length" {
            failed.push(format!("{}：模型输出被 token 上限截断，未保存", card));
            continue;
        }
        let raw_new = r.text.trim().to_string();
        let body_new = if let Some(pos) = raw_new.find('\n') {
            if raw_new[..pos].trim_start().starts_with('#') {
                raw_new[pos..].trim().to_string()
            } else {
                raw_new.clone()
            }
        } else if raw_new.starts_with('#') {
            String::new()
        } else {
            raw_new.clone()
        };
        let new_txt = format!("# {}\n\n{}", card, body_new);
        if let Err(why) = validate_compressed_card(card, old_show, &new_txt, &future_hits) {
            failed.push(format!("{}：压缩后格式不对（{}），未保存", card, why));
            continue;
        }
        // 未回收线索必须原样保留，防止压缩把悬念删丢
        let lost_open: Vec<String> = old
            .lines()
            .map(|l| l.trim())
            .filter(|l| l.contains("[未回收]"))
            .filter(|l| !new_txt.contains(l))
            .map(|l| l.to_string())
            .collect();
        if !lost_open.is_empty() {
            failed.push(format!(
                "{}：压缩后丢了未回收线索（{}），未保存",
                card,
                lost_open.len()
            ));
            continue;
        }
        if card == "其他" {
            let missing: Vec<String> = other_protected_lines(old_show)
                .into_iter()
                .filter(|l| !new_txt.contains(l.as_str()))
                .collect();
            if !missing.is_empty() {
                failed.push(format!(
                    "其他：压缩后改动了必须原样保留的线索/物品/时间线内容（{}），未保存",
                    missing
                        .iter()
                        .take(2)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("；")
                ));
                continue;
            }
        }
        if card == "人物状态" {
            let must_keep: Vec<String> = state_blocks(old_show)
                .into_iter()
                .filter(|(nm, body)| !state_block_dead(body) || future_hits.contains_key(nm))
                .map(|(nm, _)| nm)
                .collect();
            let missing: Vec<String> = must_keep
                .into_iter()
                .filter(|nm| !state_heading_has(&new_txt, nm))
                .collect();
            if !missing.is_empty() {
                failed.push(format!(
                    "人物状态：压缩后丢了必须保留的人物块（{}），未保存",
                    missing.join("、")
                ));
                continue;
            }
        }
        let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
        let _ = std::fs::create_dir_all(&bak_dir);
        let ts = stamp_short();
        let _ = std::fs::write(bak_dir.join(format!("{}.{}.md", card, ts)), old.as_bytes());
        match _write(&p, &format!("{}\n", new_txt)) {
            Ok(_) => {
                okn += 1;
                notes.push(format!(
                    "{}：{}→{} 字",
                    card,
                    old_show.chars().count(),
                    new_txt.trim().chars().count()
                ));
            }
            Err(e) => failed.push(format!("{}：写盘失败（{}）", card, e)),
        }
    }
    progress("压缩记忆完成", 1.0);
    let mut msg = if okn > 0 {
        format!("压缩记忆完成 {} 张（{}）", okn, notes.join("；"))
    } else {
        "压缩记忆：一张都没改".to_string()
    };
    if !failed.is_empty() {
        msg.push_str(&format!(
            "；{} 张没动（{}）",
            failed.len(),
            failed
                .iter()
                .take(3)
                .cloned()
                .collect::<Vec<_>>()
                .join("；")
        ));
    }
    (okn > 0, msg)
}

#[cfg(test)]
mod revise_tests {
    use super::*;

    fn hard_item(text: &str, why: &str) -> Value {
        json!({"text": text, "why": why, "hard": true})
    }

    #[test]
    fn problems_hard_first_then_fact() {
        let hard = vec![
            hard_item("甲必须发生", "没写"),
            hard_item("乙必须发生", "写得不够"),
        ];
        let p = novel_revise_problems(&hard, true, "双胞胎叫错");
        assert_eq!(p.len(), 3);
        assert_eq!(p[0]["src"].as_str(), Some("硬缺口"));
        assert_eq!(p[1]["src"].as_str(), Some("硬缺口"));
        assert_eq!(p[2]["src"].as_str(), Some("事实矛盾"));
        assert_eq!(p[2]["why"].as_str(), Some("双胞胎叫错"));
    }

    #[test]
    fn problems_only_hard_when_no_fact_conflict() {
        let hard = vec![hard_item("甲必须发生", "没写")];
        let p = novel_revise_problems(&hard, false, "");
        assert_eq!(p.len(), 1);
        assert_eq!(p[0]["src"].as_str(), Some("硬缺口"));
    }

    #[test]
    fn problems_empty_when_only_soft_gaps() {
        // 软缺口不进清单：hard 为空且无事实矛盾 → 不触发问答循环
        let p = novel_revise_problems(&[], false, "");
        assert!(p.is_empty());
    }

    #[test]
    fn hint_carries_each_answer() {
        let problems = vec![
            json!({"src": "硬缺口", "text": "甲必须发生", "why": "没写", "opts": ["补写这一场", "换一种写法"]}),
            json!({"src": "事实矛盾", "text": "事实一致性复核", "why": "双胞胎叫错"}),
        ];
        let answers = vec![
            json!({"pick": 0}),
            json!({"pick": -1, "text": "以正文为准，改状态卡里的数量"}),
        ];
        let h = novel_revise_hint(&problems, &answers);
        assert!(h.contains("补写这一场"));
        assert!(h.contains("以正文为准，改状态卡里的数量"));
        assert!(h.contains("整章重写必须逐条改掉"));
    }

    #[test]
    fn hint_falls_back_when_no_choice_made() {
        let problems = vec![json!({"src": "硬缺口", "text": "甲", "why": "没写"})];
        let h = novel_revise_hint(&problems, &[]);
        assert!(h.contains("按你的判断补足这一条"));
    }

    #[test]
    fn options_without_service_leave_opts_empty() {
        // 离线（无模型服务）：候选口径留空，问题清单原样返回，不 panic
        let problems = novel_revise_problems(&[hard_item("甲", "没写")], false, "");
        let out = novel_revise_options(&problems, "正文");
        assert_eq!(out.len(), 1);
        assert_eq!(out[0]["src"].as_str(), Some("硬缺口"));
        assert!(out[0].get("opts").is_none());
    }
}
