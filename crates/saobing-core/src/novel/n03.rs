//! 旧版 llama-console.py 4463–5550 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

/// 界面那张计划表最多列这么多行，再多就是刷屏（旧版 5009 行）
pub const NOVEL_PLAN_ROWS_MAX: usize = 400;

fn moods_any(v: &Value) -> bool {
    v.as_array()
        .map(|a| {
            a.iter()
                .any(|x| x.as_str().map(|s| !s.is_empty()).unwrap_or(false))
        })
        .unwrap_or(false)
}

/// 旧版 4463 `novel_task_ask`：一次问最多 NOVEL_TASK_BATCH 章的任务单。
/// asks=[(章号, 章名或概述, 正文), …] → (是否问通, {章号: 一行任务单}, 秒数, 说明)。
/// 答得不合格的章这一趟不写回（宁可留着老行，下次再补）。老行里那句概述由模型排成
/// 1.2.3. 那几场，章名栏只留真正像章名的那半截；整份大纲在写回前留底（见 novel_task_expand）。
pub fn novel_task_ask(
    name: &str,
    asks: &[(i64, String, String)],
) -> (bool, BTreeMap<i64, String>, f64, String) {
    if asks.is_empty() {
        return (true, BTreeMap::new(), 0.0, String::new());
    }
    let d = _novel_dir(name);
    let batch = &asks[..asks.len().min(NOVEL_TASK_BATCH)];
    let mut blocks: Vec<String> = Vec::new();
    for (idx, (no, seed, body)) in batch.iter().enumerate() {
        let i = idx + 1;
        let it = if !body.is_empty() {
            format!("【第{}章 现在写的是】\n{}", no, take_chars(body, 1400))
        } else {
            format!("【第{}章 {}】（还没排内容）", no, seed)
        };
        blocks.push(format!("（{}）{}", i, it));
    }
    let _state = take_chars(&novel_state_fmt(&_read(&d.join("人物状态.md"))), 1600);
    let seeds_all: Vec<String> = asks.iter().map(|a| a.1.clone()).collect();
    let _cast_blk: String = novel_cast_block(name, "", &seeds_all.join("\n"), &_state, "", "").0;
    let cast_part = if _cast_blk.is_empty() {
        String::new()
    } else {
        format!("【人物关系（只列相关）】\n{}\n\n", _cast_blk)
    };
    let plot_all = plot_no_hook(&plot_no_leads(&plot_no_other(&_novel_plot_card(&d, 4000))));
    let plot = {
        let t = take_chars(&plot_all, 1600);
        if t.is_empty() {
            "（还没有）".to_string()
        } else {
            t
        }
    };
    let tl_blk = timeline_block(name, asks.first().map(|x| x.0).unwrap_or(1));
    let prompt = format!(
        "{}《{}》要按下面的清单逐章写正文。现在把每一章排成一张任务单，\
供程序逐条核对写出来的正文有没有照计划写。\n\n\
【设定卡】\n{}\n\n\
【人物当前状态】\n{}\n\n\
{}【前情摘要】\n{}\n\n\
【故事线】\n{}\n\n\
【时间线（唯一时间真源；新排任务单必须接在它后面，不许让故事日倒退）】\n{}\n\n\
{}\n\n\
每一章输出一行，严格按这个格式，不要解释、不要正文、不要代码块：\n\
（序号）｜事件：1.谁做了什么 2.谁做了什么 3.谁做了什么｜\
情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：结尾留什么悬念\n\
规矩：\n\
1. 事件排 3～5 场，按先后顺序，每场约 12～20 个字、最多不超过 25 字，只写\"谁做了什么\"；内容多就概括重点，程序不会替你截断，\
不许写心理评述、不许写\"继续推进\"这种空话。\n\
2. 情绪**按场编号、一场一条，编号跟事件一一对应**，每条写这一场里各个人物的情绪变化，格式「人物：起始情绪→结束情绪」，多个人物用「；」隔开（例：1.周伯：平静→严肃；小陈：轻松→紧张 2.周伯：严肃→缓和；小陈：紧张→释然 3.…）；必须用「→」写出从什么过渡到什么，不能只写一个固定心情，也不要整章只写一条弧线，每条不超过 100 字，第一个要接得住上一章停下的那一刻。\
不许整章只写一条弧线：程序拿它一场一场对账，\
要核的是\"文里这一场演的是不是这个心情\"。\n\
3. 钩子就是这一章最后一句要留下的悬念，一句话。\n\
4. 只能顺着上面【故事线】和【人物当前状态】里已经发生过的事往下推，\
不许推翻已经写定的剧情、不许新增重要人物。\n\
5. 一行只写一章，序号照抄上面给的（1）（2）……，一行都不许多、一行都不许少。\n\
6. 时间定位由你按剧情判定：每章事件开头要写清相对上一章的时间——跨天/跨周/跨年就写明过了多久（如「三天后」「半年后」「次年」），若紧接上一章同一时段就写明承接（如「同日下午」「接着上一场」），不要大量章挤在同一天却无交代；人物年龄随故事时间增长，同一人物年龄只增不减，不同人物的年龄/身份/阶段不得互换或串写。",
        // QCK-285 REQ-005：补任务单是排计划，本书硬性要求按硬约束形态注入。
        novel_requirements_block(name),
        name,
        take_chars(&_read(&d.join("设定卡.md")), 1200),
        _state,
        cast_part,
        take_chars(&_read(&d.join("前情摘要.md")), 1200),
        plot,
        if tl_blk.trim().is_empty() {
            "（暂无时间线）"
        } else {
            tl_blk.trim()
        },
        blocks.join("\n\n")
    );
    // 只回前缀：think_only／一个字没吐／被 max_tokens 截了——这三种以前全都算"没答出来"。
    let r = match chat_auto(
        &prompt,
        SYS_PROMPT,
        MAX_OUT.min(3072 + 450 * asks.len() as u64),
        0.7,
    ) {
        Ok(r) => r,
        Err(e) => return (false, BTreeMap::new(), 0.0, e),
    };
    if r.think_only {
        return (
            false,
            BTreeMap::new(),
            r.secs,
            "模型这趟只有思考、正文一个字没吐（换个 ctx 大点的服务或把这段要求写短点）".to_string(),
        );
    }
    if r.text.trim().is_empty() {
        return (
            false,
            BTreeMap::new(),
            r.secs,
            format!("模型这趟一个字没答（用了 {} 秒）", r.secs as i64),
        );
    }
    let mut got: BTreeMap<i64, String> = BTreeMap::new();
    let mut matched = 0usize;
    let mut asked_at: HashMap<i64, usize> = HashMap::new();
    for (k, a) in asks.iter().enumerate() {
        asked_at.insert(a.0, k);
    }
    let re = Regex::new(r"^\s*[（(]\s*(\d+)\s*[)）]\s*[｜|]?\s*(.*)$").unwrap();
    for ln in r.text.split('\n') {
        let Some(c) = re.captures(ln) else { continue };
        let i: i64 = c[1].parse().unwrap_or(0);
        // 行首那个号认两种：提示词让它照抄（1）（2）这种"这一趟里的第几章"，
        // 但 9B 经常直接照抄【第17章】里的**章号**。两种都认，同时对得上时按章号优先。
        let j = if let Some(k) = asked_at.get(&i) {
            *k
        } else if 1 <= i && i <= asks.len() as i64 {
            (i - 1) as usize
        } else {
            continue;
        };
        matched += 1;
        let no = asks[j].0;
        let seed = asks[j].1.clone();
        let Some(t) = novel_task_parse(&format!("第{}章 {}", no, &c[2])) else {
            continue;
        };
        if novel_task_ok(&t) {
            let title0 = vstr(&t["title"]);
            let title = if title0.is_empty() {
                _task_seed_name(&seed)
            } else {
                title0
            };
            let moods_nonempty = t
                .get("moods")
                .map(|m| m.as_array().map(|a| !a.is_empty()).unwrap_or(false))
                .unwrap_or(false);
            let mood = if moods_nonempty {
                t["moods"].clone()
            } else {
                t.get("mood").cloned().unwrap_or_else(|| json!(""))
            };
            got.insert(
                no,
                novel_task_line(
                    no as u64,
                    &title,
                    &vstrs(&t["events"]),
                    &mood,
                    &vstr(&t["hook"]),
                    None,
                ),
            );
        }
    }
    let mut why = String::new();
    if got.is_empty() {
        let cut = if r.finish == "length" {
            "；这趟答到一半被输出上限截了（finish=length）"
        } else {
            ""
        };
        let first: String = take_chars(
            r.text
                .split('\n')
                .map(|x| x.trim())
                .find(|x| !x.is_empty())
                .unwrap_or(""),
            40,
        );
        why = if matched > 0 {
            format!(
                "答了 {} 行，但没有一行排够「3～5 场事件＋按场编号的情绪＋钩子」{}",
                matched, cut
            )
        } else {
            format!(
                "答的都不是「（序号）｜事件：…｜情绪：…｜钩子：…」这样一行一章{}（它第一行是「{}」）",
                cut,
                if first.is_empty() {
                    "空的".to_string()
                } else {
                    first
                }
            )
        };
    }
    (true, got, r.secs, why)
}

/// 旧版 4551 `novel_mood_ask`：只问一件事：这一章已有的那几场，每一场人物是什么心情。
/// items=[(章号, 章名, [事件…], 原来那条整章弧线), …] → ({章号: [每场心情]}, 秒)。
/// 答不对的章不给（宁可留着弧线那条，也别把情绪编成跟事件无关的词）。
pub fn novel_mood_ask(
    name: &str,
    items: &[(i64, String, Vec<String>, String)],
) -> (BTreeMap<i64, Vec<String>>, f64) {
    if items.is_empty() {
        return (BTreeMap::new(), 0.0);
    }
    let batch = &items[..items.len().min(NOVEL_TASK_BATCH)];
    let mut blocks: Vec<String> = Vec::new();
    for (idx, it) in batch.iter().enumerate() {
        let i = idx + 1;
        let (no, title, evs, arc) = (&it.0, &it.1, &it.2, &it.3);
        let arc_txt = if arc.is_empty() {
            String::new()
        } else {
            format!("（这一章原来只写了一条弧线：{}）", arc)
        };
        let ev_txt = evs
            .iter()
            .enumerate()
            .map(|(j, e)| format!("{}.{}", j + 1, e))
            .collect::<Vec<_>>()
            .join("\n");
        blocks.push(format!(
            "（{}）【第{}章 {}】{}\n{}",
            i, no, title, arc_txt, ev_txt
        ));
    }
    let prompt = format!(
        "{}《{}》下面每一章已经排好了要发生的事（一场一行，已经编号）。\n\
现在只做一件事：**给每一场写这场里各个人物的情绪变化**，别的一个字都不许多写。\n\n\
{}\n\n\
每章输出一行，严格这个样子（编号跟上面那几场一一对上，不许多不许少）：\n\
（序号）情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…\n\
规矩：\n\
1. 每条按「人物：起始情绪→结束情绪」写本场各个人物的情绪变化，用→表示从什么过渡到什么；多个人物用「；」隔开；每条不超过 100 字。\
不许写成事件、不许只写一个固定心情、不许写\"很开心\"\"很复杂\"这种空话。\n\
2. 本场的主要人物都要写；同一个人的情绪要写出从哪到哪的变化，第一场要接得住上一章刚刚停下的那一刻。\n\
3. 不许改上面的事件，不许输出事件、正文、解释、代码块。\n\
4. 一行只写一章，序号照抄给的（1）（2）……，一行都不许多、一行都不许少。",
        // QCK-285 REQ-005：按原话拆每场情绪也是排计划，注入本书硬性要求。
        novel_requirements_block(name),
        name,
        blocks.join("\n\n")
    );
    let r = match chat_auto(
        &prompt,
        SYS_PROMPT,
        MAX_OUT.min(2048 + 320 * items.len() as u64),
        0.7,
    ) {
        Ok(r) => r,
        Err(_) => return (BTreeMap::new(), 0.0),
    };
    let mut got: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    let mut asked_at: HashMap<i64, usize> = HashMap::new();
    for (k, it) in items.iter().enumerate() {
        asked_at.insert(it.0, k);
    }
    let re = Regex::new(r"^\s*[（(]\s*(\d+)\s*[)）]\s*[｜|\s]*(.*)$").unwrap();
    for ln in r.text.split('\n') {
        let Some(c) = re.captures(ln) else { continue };
        let i: i64 = c[1].parse().unwrap_or(0);
        let k = if let Some(k) = asked_at.get(&i) {
            *k
        } else if 1 <= i && i <= items.len() as i64 {
            (i - 1) as usize
        } else {
            continue;
        };
        let v = c[2].trim().to_string();
        // 这一栏模型起什么名都行。真正要认的是冒号后面那串编号——编号凑不出两场就不收。
        let body = match v.find('：') {
            Some(idx) => v[idx + '：'.len_utf8()..].to_string(),
            None => v.clone(),
        };
        let (_arc, moods) = novel_mood_split(&body);
        if !moods.iter().any(|x| !x.is_empty()) {
            continue;
        }
        let want = items[k].2.len();
        let mut moods = moods;
        while moods.len() < want {
            moods.push(String::new());
        }
        moods.truncate(want);
        got.insert(items[k].0, moods);
    }
    (got, r.secs)
}

/// 旧版 4610 `_task_seed_name`：老计划行里能当章名的那半截：冒号前面短、不带句读才算。
/// 认不出干净章名时**退回用他自己的那句话**（去尾点、超 20 字就切到第一个句读）。
pub fn _task_seed_name(seed: &str) -> String {
    let head: String = seed
        .split('：')
        .next()
        .unwrap_or("")
        .split(':')
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    if !head.is_empty()
        && head.chars().count() <= NOVEL_PLAN_TITLE_MAX
        && !head.chars().any(|c| "，,。；;".contains(c))
    {
        return head;
    }
    let whole = seed.trim();
    if whole.is_empty() {
        return String::new();
    }
    let cut0: String = whole
        .split(|c: char| "，,。；;！!？?".contains(c))
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    let cut = if cut0.is_empty() {
        whole.to_string()
    } else {
        cut0
    };
    cut
}

/// 旧版 4625 `novel_task_expand`：把【章节计划】里还没排成任务单的未写章节补齐。
/// 一趟问 12 章，一次性的；已经写了正文的章一律不动。两类分开问：还没排的、只缺每场心情的。
/// → (ok, 说明)
pub fn novel_task_expand(name: &str, progress: &mut dyn FnMut(&str, f64)) -> (bool, String) {
    let p = novel_plan(name);
    let plan_txt = vstr(&p["plan"]);
    if plan_txt.trim().is_empty() {
        return (
            true,
            "这本书的大纲还没排【章节计划】，任务单等排完大纲再补".to_string(),
        );
    }
    let chs = novel_chapters(name);
    // 已经写到第几章：认**最大章号**，不认文件数。
    let last_ch: i64 = chs
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .max()
        .unwrap_or(0);
    let mut want: Vec<i64> = Vec::new();
    let mut seeds: HashMap<i64, String> = HashMap::new();
    let mut mood_only: Vec<(i64, String, Vec<String>, String)> = Vec::new();
    let mut keep: HashMap<i64, Value> = HashMap::new();
    let re = Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章").unwrap();
    let mm_re = Regex::new(r"^\s*[-*·、]?\s*第\s*\d+\s*章\s*(.*)$").unwrap();
    for ln in plan_txt.split('\n') {
        let Some(c) = re.captures(ln) else { continue };
        let no: i64 = c[1].parse().unwrap_or(0);
        if no <= last_ch {
            continue; // 已经写了的章不许被改写
        }
        if let Some(t) = novel_task_parse(ln) {
            let has_moods = t.get("moods").map(|m| moods_any(m)).unwrap_or(false);
            let n_ev = t["events"].as_array().map(|a| a.len()).unwrap_or(0);
            if !has_moods && n_ev >= 2 {
                mood_only.push((no, vstr(&t["title"]), vstrs(&t["events"]), vstr(&t["mood"])));
                keep.insert(no, t);
            }
            continue; // 拆过了
        }
        want.push(no);
        let seed = mm_re
            .captures(ln)
            .map(|c| c[1].trim().to_string())
            .unwrap_or_default();
        seeds.insert(no, seed);
    }
    if want.is_empty() && mood_only.is_empty() {
        return (
            true,
            "该排的章节计划都已经是任务单了，这次一趟没问".to_string(),
        );
    }
    let mut out: BTreeMap<i64, String> = BTreeMap::new();
    let mut secs = 0.0f64;
    let mut why_log: Vec<String> = Vec::new();

    /// 问一批；**整批一章都没答出来就把这批拆小再问**（12 → 4 → 1）。
    fn shrink<T: Clone>(
        items: &[T],
        ask: &mut dyn FnMut(
            &[T],
            &mut dyn FnMut(&str, f64),
        ) -> (BTreeMap<i64, String>, f64, String),
        key: &dyn Fn(&[T]) -> Vec<i64>,
        out: &mut BTreeMap<i64, String>,
        secs: &mut f64,
        why_log: &mut Vec<String>,
        progress: &mut dyn FnMut(&str, f64),
    ) {
        // 旧版 NOVEL_TASK_ISOLATE = True
        let mut stack: Vec<Vec<T>> = if true {
            // 一次只问一章：同一批里的后续章节种子会把后面的事带进当前章（2026-12-07）。
            items.iter().map(|x| vec![x.clone()]).collect()
        } else {
            items.chunks(NOVEL_TASK_BATCH).map(|c| c.to_vec()).collect()
        };
        while !stack.is_empty() {
            let batch = stack.remove(0);
            let (got, s, why) = ask(&batch, progress);
            *secs += s;
            let had = !got.is_empty();
            out.extend(got);
            if had {
                continue;
            }
            if batch.len() <= 1 {
                why_log.push(format!(
                    "第 {} 章：{}",
                    key(&batch).first().copied().unwrap_or(0),
                    if why.is_empty() {
                        "没答出来".to_string()
                    } else {
                        why
                    }
                ));
                continue;
            }
            let n = NOVEL_TASK_RETRY_SIZES
                .iter()
                .copied()
                .find(|x| *x < batch.len())
                .unwrap_or(1);
            progress(
                &format!(
                    "一次问 {} 章它没答出来，拆成每 {} 章一趟再问…",
                    batch.len(),
                    n
                ),
                0.3,
            );
            for j in (0..batch.len()).step_by(n) {
                stack.push(batch[j..(j + n).min(batch.len())].to_vec());
            }
        }
    }

    let mut task_batch = |batch: &[i64],
                          progress: &mut dyn FnMut(&str, f64)|
     -> (BTreeMap<i64, String>, f64, String) {
        let names: Vec<String> = batch.iter().take(4).map(|x| x.to_string()).collect();
        let label = format!(
            "{}{}",
            names.join("、"),
            if batch.len() > 4 { "…" } else { "" }
        );
        progress(
            &format!(
                "正在给第 {} 章补任务单（共 {} 章在这一趟）…",
                label,
                batch.len()
            ),
            0.3,
        );
        let asks: Vec<(i64, String, String)> = batch
            .iter()
            .map(|n| (*n, seeds.get(n).cloned().unwrap_or_default(), String::new()))
            .collect();
        let (ok, got, s, why) = novel_task_ask(name, &asks);
        let why_out = if !ok {
            why
        } else if why.is_empty() {
            "答的行都对不上格式".to_string()
        } else {
            why
        };
        (got, s, why_out)
    };

    let mut mood_batch = |batch: &[(i64, String, Vec<String>, String)],
                          progress: &mut dyn FnMut(&str, f64)|
     -> (BTreeMap<i64, String>, f64, String) {
        let names: Vec<String> = batch.iter().take(4).map(|x| x.0.to_string()).collect();
        let label = format!(
            "{}{}",
            names.join("、"),
            if batch.len() > 4 { "…" } else { "" }
        );
        progress(
            &format!(
                "第 {} 章的事件你已经排好了，只问每场的心情（共 {} 章在这一趟）…",
                label,
                batch.len()
            ),
            0.3,
        );
        let (gotm, s) = novel_mood_ask(name, batch);
        let mut got: BTreeMap<i64, String> = BTreeMap::new();
        for (no, moods) in gotm {
            if let Some(t) = keep.get(&no) {
                let mood_val = Value::Array(moods.into_iter().map(Value::String).collect());
                got.insert(
                    no,
                    novel_task_line(
                        no as u64,
                        &vstr(&t["title"]),
                        &vstrs(&t["events"]),
                        &mood_val,
                        &vstr(&t["hook"]),
                        None,
                    ),
                );
            }
        }
        (
            got,
            s,
            "这几场的心情它没按场编号答出来（事件和钩子是你的原话，不会动）".to_string(),
        )
    };

    shrink(
        &want,
        &mut task_batch,
        &|b: &[i64]| b.to_vec(),
        &mut out,
        &mut secs,
        &mut why_log,
        progress,
    );
    shrink(
        &mood_only,
        &mut mood_batch,
        &|b: &[(i64, String, Vec<String>, String)]| b.iter().map(|x| x.0).collect(),
        &mut out,
        &mut secs,
        &mut why_log,
        progress,
    );
    if out.is_empty() {
        let joined = why_log
            .iter()
            .take(6)
            .cloned()
            .collect::<Vec<_>>()
            .join("；");
        let j = if joined.is_empty() {
            "整趟一个字都没答出来".to_string()
        } else {
            joined
        };
        return (
            false,
            format!(
                "模型没答出合格的任务单（一章都没补上，用了 {} 秒）。{}\n\
还是不行就选中那一行点「手动编辑」自己写，或者点「按原话拆」——\
那个只切你的原话，不问模型排场面。",
                secs as i64, j
            ),
        );
    }
    let ts = stamp_short();
    _novel_bak(&_novel_dir(name), "大纲.md", &ts);
    _novel_bak(&_novel_dir(name), "章节计划.md", &ts);
    let hit = novel_plan_set_lines(name, &out);
    if hit == 0 {
        return (false, "大纲里没有【章节计划】这一节，补不了".to_string());
    }
    let mut all_nos: Vec<i64> = want.clone();
    all_nos.extend(mood_only.iter().map(|x| x.0));
    let mut miss: Vec<i64> = all_nos
        .into_iter()
        .filter(|n| !out.contains_key(n))
        .collect();
    miss.sort();
    let miss_txt = if miss.is_empty() {
        String::new()
    } else {
        format!(
            "，还有 {} 章这次没答出来：{}",
            miss.len(),
            take_chars(
                &miss
                    .iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("、"),
                80
            )
        )
    };
    let why_txt = if !miss.is_empty() && !why_log.is_empty() {
        format!(
            "（没答出来的：拆到一章一趟也过不去——{}）",
            take_chars(
                &why_log
                    .iter()
                    .take(4)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("；"),
                200
            )
        )
    } else {
        String::new()
    };
    let names_out = take_chars(
        &out.keys()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join("、"),
        120,
    );
    (
        true,
        format!(
            "补好了 {} 章的任务单（第 {} 章{}），用了 {} 秒；\
原来那些行挪进了 回收站／修改前／记忆卡／大纲.{}.md，\
不满意就选中那一行点「手动编辑」自己写回来{}",
            hit, names_out, miss_txt, secs as i64, ts, why_txt
        ),
    )
}

/// 旧版 4740 `novel_split_scan`：看【章节计划】里哪些行能按原话拆、哪些拆不开（**不问模型**）。
/// → (可拆 [(章号, 章名, [原话场…], 钩子原话)], 拆不开 [(章号, 原因)], 早退原因)
pub fn novel_split_scan(
    name: &str,
    only: Option<&HashSet<i64>>,
) -> (
    Vec<(i64, String, Vec<String>, String)>,
    Vec<(i64, String)>,
    String,
) {
    let p = novel_plan(name);
    let plan_txt = vstr(&p["plan"]);
    if plan_txt.trim().is_empty() {
        return (
            Vec::new(),
            Vec::new(),
            "这本书的大纲还没排【章节计划】，先点「排大纲」或自己写几行再拆".to_string(),
        );
    }
    let chs = novel_chapters(name);
    // 有正文的章认最大章号，不认文件数
    let last_ch: i64 = chs
        .iter()
        .filter_map(|x| novel_chapter_no(x).map(|n| n as i64))
        .max()
        .unwrap_or(0);
    let mut cand: Vec<(i64, String, Vec<String>, String)> = Vec::new();
    let mut skip: Vec<(i64, String)> = Vec::new();
    let re_ch = Regex::new(r"^\s*[-*·、]?\s*第\s*\d+\s*章").unwrap();
    for ln in plan_txt.split('\n') {
        if !re_ch.is_match(ln) {
            continue;
        }
        let (no_u, title, body) = novel_split_seed(ln);
        let no = no_u as i64;
        if let Some(o) = only {
            if !o.contains(&no) {
                continue;
            }
        }
        if no <= last_ch {
            skip.push((
                no,
                "已经有正文了（拆计划只动没写的章，你的正文和计划都不碰）".to_string(),
            ));
            continue;
        }
        if novel_task_parse(ln).is_some() {
            skip.push((no, "这行已经是任务单了，不用再拆".to_string()));
            continue;
        }
        if novel_flat(&body).is_empty() {
            skip.push((no, "这一行只有个章名，没写要发生什么".to_string()));
            continue;
        }
        let cl = novel_split_clauses(&body);
        let bad: Vec<&String> = cl
            .iter()
            .filter(|c| c.contains('：') || c.contains('｜') || c.contains('|'))
            .collect();
        if !bad.is_empty() {
            skip.push((
                no,
                format!(
                    "有一句里带了「：」或「｜」（「{}」）——这两个符号在这行里是\
分栏用的，拼进任务单会串栏；把那句里的符号改成逗号或句号再拆",
                    take_chars(bad[0], 14)
                ),
            ));
            continue;
        }
        if cl.len() < NOVEL_SPLIT_MIN_EVENTS + 1 {
            skip.push((
                no,
                format!(
                    "原话只切出 {} 句（要至少两场＋结尾一句留钩子）；\
再补一句怎么收尾，或者用「补任务单」让模型按记忆卡排",
                    cl.len()
                ),
            ));
            continue;
        }
        let hook = cl[cl.len() - 1].clone();
        let evs: Vec<String> = cl[..cl.len() - 1].to_vec();
        if evs.len() > NOVEL_TASK_EVENT_MAX {
            skip.push((
                no,
                format!(
                    "原话切出 {} 场，验收只装得下 {} 场；\
自己把那几场并成 {} 场再拆（我不替你删）",
                    evs.len(),
                    NOVEL_TASK_EVENT_MAX,
                    NOVEL_TASK_EVENT_MAX
                ),
            ));
            continue;
        }
        let long: Vec<&String> = evs
            .iter()
            .filter(|e| e.chars().count() > NOVEL_SPLIT_CLAUSE_CHARS)
            .collect();
        if !long.is_empty() {
            let mx = long.iter().map(|e| e.chars().count()).max().unwrap_or(0);
            skip.push((
                no,
                format!(
                    "有一句 {} 字，一场最多 {} 字；缩一下再拆\
（拼进任务单会被砍尾，那是替你改字）",
                    mx, NOVEL_SPLIT_CLAUSE_CHARS
                ),
            ));
            continue;
        }
        if hook.chars().count() > 40 {
            skip.push((
                no,
                format!(
                    "结尾那句 {} 字，钩子最多 40 字；缩一下再拆",
                    hook.chars().count()
                ),
            ));
            continue;
        }
        let short: Vec<&String> = cl
            .iter()
            .filter(|e| novel_flat(e).chars().count() < 4)
            .collect();
        if !short.is_empty() {
            let mn = short
                .iter()
                .map(|e| novel_flat(e).chars().count())
                .min()
                .unwrap_or(0);
            skip.push((
                no,
                format!(
                    "有几句只有 {} 个字（「{}」），当不了一场；\
验收会判「没写」，把那几句并到相邻那场再去拆",
                    mn,
                    take_chars(short[0], 12)
                ),
            ));
            continue;
        }
        cand.push((no, title, evs, hook));
    }
    (cand, skip, String::new())
}

/// 旧版 4804 `novel_task_split`：拆**他自己写好的**章节计划：原话切场＋只给每场标心情，一个字不替他改。
/// 只动未写的章；改前整份 大纲.md 留底进 回收站／修改前／记忆卡／。→ (ok, 说明)
pub fn novel_task_split(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    only: Option<&HashSet<i64>>,
) -> (bool, String) {
    let (cand, skip, why0) = novel_split_scan(name, only);
    if !why0.is_empty() {
        return (false, why0);
    }
    let p = novel_plan(name);
    let todo: Vec<(i64, String, Vec<String>, String)> = cand;
    if todo.is_empty() {
        return (
            false,
            if !skip.is_empty() {
                format!(
                    "这些行拆不开，原话一个字没动：{}",
                    skip.iter()
                        .take(10)
                        .map(|s| format!("第{}章：{}", s.0, s.1))
                        .collect::<Vec<_>>()
                        .join("；")
                )
            } else {
                "没有要拆的行（要么已经排成任务单，要么不是「第N章」开头的行）".to_string()
            },
        );
    }
    progress(
        &format!("正在按你的原话切场，只问每场的心情（{} 章）…", todo.len()),
        0.2,
    );
    let mut gotm: BTreeMap<i64, Vec<String>> = BTreeMap::new();
    let mut secs = 0.0f64;
    let mut i = 0usize;
    while i < todo.len() {
        let batch = &todo[i..(i + NOVEL_TASK_BATCH).min(todo.len())];
        let items: Vec<(i64, String, Vec<String>, String)> = batch
            .iter()
            .map(|c| (c.0, c.1.clone(), c.2.clone(), String::new()))
            .collect();
        let (m, s) = novel_mood_ask(name, &items);
        secs += s;
        gotm.extend(m);
        i += NOVEL_TASK_BATCH;
    }
    let mut out: BTreeMap<i64, String> = BTreeMap::new();
    let mut why: Vec<(i64, String)> = Vec::new();
    for (no, title, evs, hook) in &todo {
        let moods: Vec<String> = gotm.get(no).cloned().unwrap_or_default();
        let filled = moods.iter().filter(|x| !novel_flat(x).is_empty()).count();
        if filled < evs.len() {
            why.push((
                *no,
                format!("每场的心情没问齐（{}／{} 场）", filled, evs.len()),
            ));
            continue;
        }
        let mood_val = Value::Array(
            moods
                .iter()
                .take(evs.len())
                .map(|x| Value::String(x.clone()))
                .collect(),
        );
        let line = novel_task_line(
            *no as u64,
            title,
            evs,
            &mood_val,
            hook,
            Some(NOVEL_SPLIT_CLAUSE_CHARS),
        );
        let t = match novel_task_parse(&line) {
            Some(t) if novel_task_ok(&t) => t,
            _ => {
                why.push((*no, "拼出来不成一张任务单".to_string()));
                continue;
            }
        };
        if line.chars().count() > NOVEL_PLAN_LINE_MAX {
            why.push((
                *no,
                format!(
                    "这一行 {} 字，超过 {} 字上限；原话太长，自己删短再拆",
                    line.chars().count(),
                    NOVEL_PLAN_LINE_MAX
                ),
            ));
            continue;
        }
        let src = novel_flat(&format!("{}{}", evs.join(" "), hook));
        let raw = _raw_line(&p, *no);
        let raw_cmp = if raw.is_empty() {
            src.clone()
        } else {
            novel_flat(&raw)
        };
        let mismatch = vstrs(&t["events"])
            .iter()
            .any(|e| !raw_cmp.contains(&novel_flat(e)))
            || !src.contains(&novel_flat(&vstr(&t["hook"])));
        if mismatch {
            why.push((
                *no,
                "切出来的字跟那一行原话对不上（不认这趟的结果，原行留着）".to_string(),
            ));
            continue;
        }
        out.insert(*no, line);
    }
    if out.is_empty() {
        let why_txt = {
            let s = why
                .iter()
                .take(8)
                .map(|(n, w)| format!("第{}章 {}", n, w))
                .collect::<Vec<_>>()
                .join("；");
            if s.is_empty() {
                "模型没答出每场心情".to_string()
            } else {
                s
            }
        };
        return (
            false,
            format!(
                "一行都没拆成：{}（用了 {} 秒）。原行一个字没动。",
                why_txt, secs as i64
            ),
        );
    }
    let ts = stamp_short();
    _novel_bak(&_novel_dir(name), "大纲.md", &ts);
    _novel_bak(&_novel_dir(name), "章节计划.md", &ts);
    let hit = novel_plan_set_lines(name, &out);
    let miss: Vec<i64> = todo
        .iter()
        .map(|c| c.0)
        .filter(|n| !out.contains_key(n))
        .collect();
    let mut bits: Vec<String> = vec![format!(
        "拆好了 {} 章（第 {} 章），每场都是你的原话，只多了一栏每场的心情",
        hit,
        take_chars(
            &out.keys()
                .map(|n| n.to_string())
                .collect::<Vec<_>>()
                .join("、"),
            120
        )
    )];
    if !miss.is_empty() {
        let s = why
            .iter()
            .filter(|(n, _)| miss.contains(n))
            .map(|(n, w)| format!("第{}章 {}", n, w))
            .collect::<Vec<_>>()
            .join("；");
        bits.push(format!("还有 {} 章没拆：{}", miss.len(), take_chars(&s, 8)));
    }
    if !skip.is_empty() && only.is_none() {
        let is_hard =
            |s: &(i64, String)| !(s.1.contains("已经有正文") || s.1.contains("已经是任务单"));
        let hard: Vec<&(i64, String)> = skip.iter().filter(|s| is_hard(s)).collect();
        let soft: Vec<&(i64, String)> = skip.iter().filter(|s| !is_hard(s)).collect();
        if !hard.is_empty() {
            bits.push(format!(
                "这几章拆不开，原话留着：{}",
                hard.iter()
                    .take(6)
                    .map(|(n, w)| format!("第{}章 {}", n, w))
                    .collect::<Vec<_>>()
                    .join("；")
            ));
        }
        if !soft.is_empty() {
            let names = soft
                .iter()
                .take(8)
                .map(|s| s.0.to_string())
                .collect::<Vec<_>>()
                .join("、");
            bits.push(format!(
                "另外 {} 章不用拆（第 {} 章：已经排成任务单或已有正文）",
                soft.len(),
                format!("{}{}", names, if soft.len() > 8 { "…" } else { "" })
            ));
        }
    }
    bits.push(format!(
        "改前整份大纲留底在 回收站／修改前／记忆卡／大纲.{}.md",
        ts
    ));
    act_log(
        "小说工坊",
        &format!("《{}》拆原话计划：{}", name, bits.join("；")),
    );
    (
        true,
        format!("{}（用了 {} 秒）", bits.join("；"), secs as i64),
    )
}

/// 旧版 4880 `_raw_line`：那一行原来的文字（拿它证明切出来的每场都是原话）。
pub fn _raw_line(plan: &Value, no: i64) -> String {
    let re = Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章").unwrap();
    for ln in vstr(&plan["plan_all"]).split('\n') {
        if let Some(c) = re.captures(ln) {
            if c[1].parse::<i64>().unwrap_or(-1) == no {
                return ln.to_string();
            }
        }
    }
    String::new()
}

/// 旧版 4889 `novel_plan_task_of`：【章节计划】里第 n 章那一行排出来的任务单
/// （一句话概述或没这一章 → None）。
pub fn novel_plan_task_of(name: &str, n: i64, plan: Option<&Value>) -> Option<Value> {
    let owned = novel_plan(name);
    let p: &Value = match plan {
        Some(v) if v.as_object().map(|o| !o.is_empty()).unwrap_or(false) => v,
        _ => &owned,
    };
    let re = Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章").unwrap();
    // QCK-238：已写完的章计划行搬在【已写计划】，按章号找行要走两段合并文本
    for ln in vstr(&p["plan_all"]).split('\n') {
        let Some(c) = re.captures(ln) else { continue };
        if c[1].parse::<i64>().unwrap_or(-1) != n {
            continue;
        }
        return novel_task_parse(ln);
    }
    None
}

/// 旧版 4902 `novel_plan_span`：大纲.md 里【章节计划】那一节的正文区间（不含标题行本身）。
/// → (起, 止)；没有这一节返回 (0, 0)。止就是下一个【标题】的开头。
pub fn novel_plan_span(txt: &str) -> (usize, usize) {
    let re = Regex::new(r"(?m)^【章节计划】[^\n]*\n").unwrap();
    let Some(m) = re.find(txt) else { return (0, 0) };
    let start = m.end();
    let re2 = Regex::new(r"(?m)^【[^】]+】").unwrap();
    match re2.find(&txt[start..]) {
        Some(n) => (start, start + n.start()),
        None => (start, start + (txt.len() - start)),
    }
}

/// 旧版 4914 `novel_plan_lines`：【章节计划】里的每一行（含空行，按原顺序）＋这一节在文件里的区间。
pub fn novel_plan_lines(name: &str) -> (Vec<String>, usize, usize, String) {
    let txt = novel_outline_read(name);
    let (a, b) = novel_plan_span(&txt);
    let lines: Vec<String> = txt[a..b].split('\n').map(|s| s.to_string()).collect();
    (lines, a, b, txt)
}

/// 旧版 4922 `novel_plan_set_lines`：按章号替换【章节计划】里的整行（lines_map={章号: 新行}）
/// → 真正改掉的行数。别的行、别的段落一个字节都不动。
pub fn novel_plan_set_lines(name: &str, lines_map: &BTreeMap<i64, String>) -> usize {
    let (lines, a, b, txt) = novel_plan_lines(name);
    if b == 0 {
        return 0;
    }
    let re = Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章").unwrap();
    let no_of = |ln: &str| -> i64 {
        re.captures(ln)
            .and_then(|c| c[1].parse::<i64>().ok())
            .unwrap_or(0)
    };
    let mut out: Vec<String> = Vec::new();
    let mut hit = 0usize;
    let mut seen: HashSet<i64> = HashSet::new();
    for ln in &lines {
        let no = no_of(ln);
        if let Some(v) = lines_map.get(&no) {
            out.push(v.clone());
            seen.insert(no);
            hit += 1;
        } else {
            out.push(ln.clone());
        }
    }
    let miss: Vec<i64> = lines_map
        .keys()
        .copied()
        .filter(|no| !seen.contains(no))
        .collect();
    if !miss.is_empty() {
        for no in &miss {
            out.push(lines_map[no].clone());
        }
        out.sort_by_key(
            |ln| match re.captures(ln).and_then(|c| c[1].parse::<i64>().ok()) {
                Some(n) => (0i64, n),
                None => (1i64, 0),
            },
        );
        hit += miss.len();
    }
    if hit == 0 {
        return 0;
    }
    let new_txt = format!("{}{}{}", &txt[..a], out.join("\n"), &txt[b..]);
    if novel_outline_write(name, &new_txt).is_err() {
        return 0;
    }
    novel_refresh_prewrite(name, &["大纲.md", "章节计划.md"], false);
    hit
}

/// 旧版 4953 `novel_plan_put_line`：把第 no 章那一行换成 line（可多行，存的时候折成一行）。
/// 这一章本来没排到就在计划段末尾插一行，并按章号排好序。line 为空＝删掉这一行。→ (ok, 说明)。
pub fn novel_plan_put_line(name: &str, no: i64, line: &str) -> (bool, String) {
    if no <= 0 {
        return (false, "章号得是 1 以上的数字".to_string());
    }
    let d = _novel_dir(name);
    let txt = novel_outline_read(name);
    if txt.trim().is_empty() {
        return (false, "这本书还没有大纲，先点「排大纲」".to_string());
    }
    let one0 = if line.trim().is_empty() {
        String::new()
    } else {
        novel_task_join(line, Some(no as u64)).trim().to_string()
    };
    let (lines, a, b, _txt2) = novel_plan_lines(name);
    if b == 0 {
        return (
            false,
            "大纲里没有【章节计划】这一节。点「排大纲」排一次，程序会把这一节建出来再改。"
                .to_string(),
        );
    }

    let save = |new_txt: &str, act: &str| -> String {
        let ts = stamp_short();
        _novel_bak(&d, "大纲.md", &ts);
        _novel_bak(&d, "章节计划.md", &ts);
        let _ = novel_outline_write(name, new_txt);
        novel_refresh_prewrite(name, &["大纲.md", "章节计划.md"], false);
        format!(
            "{}｜改前的 大纲.md 在 回收站／修改前／记忆卡／大纲.{}.md",
            act, ts
        )
    };

    let re_ch = Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章").unwrap();
    let mut one = one0;
    if one.is_empty() {
        let re_del = Regex::new(&format!(r"^\s*[-*·、]?\s*第\s*{}\s*章", no)).unwrap();
        let kept: Vec<String> = lines
            .iter()
            .filter(|ln| !re_del.is_match(ln))
            .cloned()
            .collect();
        if kept.len() == lines.len() {
            return (
                false,
                format!("第 {} 章本来就没排在【章节计划】里，没东西可删", no),
            );
        }
        return (
            true,
            save(
                &format!("{}{}{}", &txt[..a], kept.join("\n"), &txt[b..]),
                &format!("删掉了第 {} 章那一行计划", no),
            ),
        );
    }
    if !Regex::new(r"^第\s*\d+\s*章").unwrap().is_match(&one) {
        one = format!("第{}章 {}", no, one);
    }
    let mut out: Vec<String> = Vec::new();
    let mut replaced = false;
    for ln in &lines {
        match re_ch.captures(ln).and_then(|c| c[1].parse::<i64>().ok()) {
            Some(n) if n == no => {
                out.push(one.clone());
                replaced = true;
            }
            _ => out.push(ln.clone()),
        }
    }
    if !replaced {
        // 插在该排的位置上，不是无脑塞到段尾：他以后翻大纲是按章号看的
        let mut at = out.len();
        for (j, ln) in out.iter().enumerate() {
            if let Some(n) = re_ch.captures(ln).and_then(|c| c[1].parse::<i64>().ok()) {
                if n > no {
                    at = j;
                    break;
                }
            }
        }
        out.insert(at, one.clone());
    }
    let act = if replaced {
        format!("改好了第 {} 章的计划", no)
    } else {
        format!("给第 {} 章新排了一行计划", no)
    };
    (
        true,
        save(
            &format!("{}{}{}", &txt[..a], out.join("\n"), &txt[b..]),
            &act,
        ),
    )
}

#[cfg(test)]
mod book_req_plan_tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};

    /// QCK-285：只回同一段话的记录型假 llama-server，把收到的请求原文存下来供断言。
    fn recording_server(content: &'static str) -> (u16, Arc<Mutex<Vec<String>>>) {
        let rec: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let payload =
            json!({"choices": [{"message": {"content": content}, "finish_reason": "stop"}]})
                .to_string();
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            payload.len(),
            payload
        );
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let sink = rec.clone();
        std::thread::spawn(move || {
            for stream in l.incoming() {
                let Ok(mut s) = stream else { break };
                let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                let mut buf: Vec<u8> = Vec::new();
                let mut tmp = [0u8; 8192];
                loop {
                    let n = s.read(&mut tmp).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..p]).to_ascii_lowercase();
                        let need: usize = head
                            .lines()
                            .find_map(|x| x.strip_prefix("content-length:"))
                            .and_then(|v| v.trim().parse().ok())
                            .unwrap_or(0);
                        if buf.len() >= p + 4 + need {
                            break;
                        }
                    }
                }
                sink.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&buf).to_string());
                let _ = s.write_all(resp.as_bytes());
                let _ = s.flush();
            }
        });
        (port, rec)
    }

    fn task_ask_run(write_req: bool) -> Vec<String> {
        let name = "测试书甲";
        let root = std::env::temp_dir().join(format!(
            "sb-qck285-task-{}-{}",
            std::process::id(),
            if write_req { "on" } else { "off" }
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("小说").join(name)).unwrap();
        if write_req {
            std::fs::write(
                root.join("小说").join(name).join(NOVEL_REQUIREMENTS_FILE),
                "人物甲的称呼全程只用甲名",
            )
            .unwrap();
        }
        let (port, rec) = recording_server(
            "（1）｜事件：1.人物甲做事件A｜情绪：1.人物甲：平静→紧张｜钩子：悬念A",
        );
        crate::novel::set_env(crate::novel::Env {
            home: root.clone(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port,
            model: "假模型".to_string(),
            ctx: 8192,
        });
        let _ = novel_task_ask(
            name,
            &[(7, "事件A".to_string(), "人物甲做了事件A。".to_string())],
        );
        let bodies = rec.lock().unwrap().clone();
        let _ = std::fs::remove_dir_all(&root);
        bodies
    }

    #[test]
    fn book_requirements_task_ask_prompt_includes_block() {
        let bodies = task_ask_run(true);
        assert!(!bodies.is_empty(), "补任务单应向模型发请求");
        let joined = bodies.join("\n");
        assert!(
            joined.contains("【本书必须遵守的硬性要求"),
            "补任务单提示词缺本书写作要求硬约束块"
        );
        assert!(
            joined.contains("人物甲的称呼全程只用甲名"),
            "补任务单提示词应含全书写作要求原文"
        );
        let bodies0 = task_ask_run(false);
        assert!(
            !bodies0.is_empty(),
            "空要求时也要发请求（不得因注入改动主流程）"
        );
        assert!(
            !bodies0.join("\n").contains("【本书必须遵守的硬性要求"),
            "空要求时补任务单提示词不得出现要求块"
        );
    }
}
