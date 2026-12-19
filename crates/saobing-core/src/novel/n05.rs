//! 旧版 llama-console.py 5550–6674 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- 常量（旧版名）
const VOL_LINE_MAX: usize = 700; // NOVEL_VOL_LINE_MAX
const PLAN_TITLE_MAX: usize = 20; // NOVEL_PLAN_TITLE_MAX
const PLAN_ROWS_MAX: usize = 400; // NOVEL_PLAN_ROWS_MAX
const PLAN_AUDIT_MAX: usize = 60; // NOVEL_PLAN_AUDIT_MAX
const PLAN_AUDIT_COVER: f64 = 0.5; // NOVEL_PLAN_AUDIT_COVER

const OUTLINE_ORDER: [&str; 4] = ["全书计划", "章节计划", "已写章节", "原书目录"];
const OUTLINE_FREE: [&str; 2] = ["全书计划", "章节计划"];
const OUTLINE_LOCKED: [&str; 2] = ["已写章节", "原书目录"];

// ---------------------------------------------------------------- 小工具（旧版嵌套/行内写法的翻译）

fn v_i64(v: &Value) -> i64 {
    v.as_i64()
        .or_else(|| v.as_f64().map(|x| x as i64))
        .unwrap_or(0)
}

fn v_str(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn arr_str(v: &Value) -> Vec<String> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|x| {
                    x.as_str()
                        .map(|s| s.to_string())
                        .unwrap_or_else(|| x.to_string())
                })
                .collect()
        })
        .unwrap_or_default()
}

fn join_nos(nos: &[i64]) -> String {
    nos.iter()
        .map(|x| x.to_string())
        .collect::<Vec<_>>()
        .join("、")
}

fn lstrip_chap(s: &str) -> &str {
    s.trim_start_matches(['-', '*', '·', '、', ' '])
}

fn row_norm(s: &str) -> String {
    s.replace('|', "｜").replace(':', "：")
}

fn chap_no(s: &str) -> Option<i64> {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^第\s*(\d+)\s*章").unwrap());
    re.captures(s)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i64>().ok())
}

/// 取 `text` 里从 `marker` 起、到 `ends` 里最早出现者（或结尾）为止的那截（旧版 `re.search(marker + '(.*?)(?=ends|\Z)', re.S)`）。
fn cut_block(text: &str, marker: &str, ends: &[&str]) -> Option<String> {
    let start = text.find(marker)? + marker.len();
    let rest = &text[start..];
    let mut cut = rest.len();
    for e in ends {
        if let Some(p) = rest.find(e) {
            if p < cut {
                cut = p;
            }
        }
    }
    Some(rest[..cut].to_string())
}

/// 中文字符切片：末尾 n 个字。

/// 中文字符切片：开头 n 个字。
fn head_chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn dedupe_by_no(made: Vec<Value>) -> Vec<Value> {
    let mut seen: HashSet<i64> = HashSet::new();
    let mut out: Vec<Value> = Vec::new();
    for x in made {
        if seen.insert(v_i64(&x["no"])) {
            out.push(x);
        }
    }
    out
}

fn sort_rows(mut made: Vec<Value>) -> Vec<Value> {
    made.sort_by_key(|y| v_i64(&y["no"]));
    made
}

fn existing_line(existing: &BTreeMap<i64, Value>, no: i64) -> String {
    existing
        .get(&no)
        .map(|r| v_str(&r["line"]).to_string())
        .unwrap_or_default()
}

fn title_norm(s: &str) -> String {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r#"[\s，。、；：:、“”‘’"'！？…—\-（）()]"#).unwrap());
    re.replace_all(s, "").into_owned()
}

fn find_either(s: &str, a: &str, b: &str) -> Option<usize> {
    match (s.find(a), s.find(b)) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (Some(x), None) => Some(x),
        (None, Some(y)) => Some(y),
        (None, None) => None,
    }
}

/// 旧版 `novel_detail_volume` 里的嵌套 `_enrich_blocks`。
fn enrich_blocks(text: &str, existing: &BTreeMap<i64, Value>) -> Vec<Value> {
    let mut got: Vec<Value> = Vec::new();
    let mut got_nos: HashSet<i64> = HashSet::new();
    let re_no = Regex::new(r"^第\s*(\d+)\s*章").unwrap();
    let re_ap_end = Regex::new(r"[｜|]\s*心情").unwrap();
    for ln in text.split('\n') {
        let s = row_norm(lstrip_chap(ln.trim()));
        let Some(m) = re_no.captures(&s) else {
            continue;
        };
        let no: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if !existing.contains_key(&no) || got_nos.contains(&no) {
            continue;
        }
        let oldt = match novel_task_parse(&existing_line(existing, no)) {
            Some(t) => t,
            None => continue,
        };
        let old_moods = arr_str(&oldt["moods"]);
        let old_events = arr_str(&oldt["events"]);
        if old_moods.is_empty() || old_moods.len() != old_events.len() {
            continue;
        }
        let adds: Vec<String> = match find_either(&s, "新增：", "新增:") {
            Some(p) => {
                let rest = &s[p + "新增：".len()..];
                let seg = match re_ap_end.find(rest) {
                    Some(mm) => &rest[..mm.start()],
                    None => rest,
                };
                _split_numbered(seg)
            }
            None => Vec::new(),
        };
        let adds_md: Vec<String> = match find_either(&s, "心情：", "心情:") {
            Some(p) => _split_numbered(&s[p + "心情：".len()..]),
            None => Vec::new(),
        };
        if adds.is_empty()
            || adds.len() > 3
            || adds_md.len() != adds.len()
            || adds_md
                .iter()
                .any(|x| x.trim().is_empty() || x.chars().count() > NOVEL_TASK_MOOD_CHARS)
        {
            continue;
        }
        let mut ev: Vec<String> = old_events.clone();
        ev.extend(adds.clone());
        let mut md: Vec<String> = old_moods.clone();
        md.extend(adds_md.clone());
        if ev.len() > 6 {
            continue;
        }
        let ev_s = ev
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{}.{}", i + 1, e))
            .collect::<Vec<_>>()
            .join(" ");
        let md_s = md
            .iter()
            .enumerate()
            .map(|(i, m0)| format!("{}.{}", i + 1, m0))
            .collect::<Vec<_>>()
            .join(" ");
        got_nos.insert(no);
        got.push(json!({"no": no, "line": format!("第{}章 {}｜事件：{}｜情绪：{}｜钩子：{}", no, v_str(&oldt["title"]), ev_s, md_s, v_str(&oldt["hook"]))}));
    }
    got
}

/// 旧版 `novel_detail_volume` 里的嵌套 `_rows_of`。
#[allow(clippy::too_many_arguments)]
fn rows_of(
    text: &str,
    allowed: &HashSet<i64>,
    existing: &BTreeMap<i64, Value>,
    keep_old: bool,
    diag: &mut Vec<String>,
    cand: &mut Vec<Value>,
) -> Vec<Value> {
    let re_no = Regex::new(r"^第\s*(\d+)\s*章").unwrap();
    let re_mood_sep = Regex::new(r"[、，,；;／/\s]+").unwrap();
    // 模型有时把一行任务单折成好几行：只要下一行不是新的「第N章」/小标题，就接上
    let mut blocks: Vec<String> = Vec::new();
    let mut cur = String::new();
    for raw in text.split('\n') {
        let s = raw.trim();
        if re_no.is_match(lstrip_chap(s)) {
            if !cur.is_empty() {
                blocks.push(cur.clone());
            }
            cur = s.to_string();
        } else if !cur.is_empty() && !s.is_empty() && !s.starts_with('【') {
            cur.push_str(s);
        } else if s.starts_with('【') {
            if !cur.is_empty() {
                blocks.push(cur.clone());
            }
            cur = String::new();
        }
    }
    if !cur.is_empty() {
        blocks.push(cur);
    }
    let mut got: Vec<Value> = Vec::new();
    if blocks.is_empty() {
        diag.push("输出里没有以「第N章」开头的计划行".to_string());
    }
    for ln0 in &blocks {
        let ln = row_norm(lstrip_chap(ln0.trim()));
        let Some(m) = re_no.captures(&ln) else {
            continue;
        };
        let no: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if !allowed.contains(&no) {
            continue;
        }
        let mut task = match novel_task_parse(&ln) {
            Some(t) => t,
            None => {
                diag.push(format!("第{}章：解析不出「事件/情绪/钩子」三段", no));
                continue;
            }
        };
        if arr_str(&task["events"]).is_empty() || v_str(&task["hook"]).is_empty() {
            diag.push(format!("第{}章：解析不出「事件/情绪/钩子」三段", no));
            continue;
        }
        let oldt: Option<Value> = if keep_old && existing.contains_key(&no) {
            novel_task_parse(&existing_line(existing, no))
        } else {
            None
        };
        let mut title_use = if v_str(&task["title"]).is_empty() {
            "章名".to_string()
        } else {
            v_str(&task["title"]).to_string()
        };
        let mut hook_use = v_str(&task["hook"]).to_string();
        if let Some(oldt) = &oldt {
            // 扩写：章名必须不变；钩子由程序强制沿用原值（模型爱改）；
            // 原事件允许换说法（回城→穿过荒野回到县城边缘），按二字词组覆盖 ≥35% 算保住
            if title_norm(v_str(&task["title"])) != title_norm(v_str(&oldt["title"])) {
                diag.push(format!(
                    "第{}章：章名被改了（要保留「{}」）",
                    no,
                    v_str(&oldt["title"])
                ));
                continue;
            }
            let old_ev = arr_str(&oldt["events"]);
            if arr_str(&task["events"]).len() < old_ev.len().max(3) {
                diag.push(format!(
                    "第{}章：事件比原来还少（原 {} 场）",
                    no,
                    old_ev.len()
                ));
                continue;
            }
            let mut new_grams: HashSet<String> = HashSet::new();
            for e in arr_str(&task["events"]) {
                new_grams.extend(_audit_grams(&e));
            }
            let mut old_grams: HashSet<String> = HashSet::new();
            for oe in &old_ev {
                old_grams.extend(_audit_grams(oe));
            }
            let hit = old_grams.intersection(&new_grams).count() as f64;
            if new_grams.is_empty() || hit / (old_grams.len().max(1) as f64) < 0.35 {
                diag.push(format!("第{}章：原事件被改掉了（要保留原来的事）", no));
                continue;
            }
            title_use = v_str(&oldt["title"]).to_string();
            hook_use = v_str(&oldt["hook"]).to_string();
        }
        if arr_str(&task["moods"]).is_empty() && !v_str(&task["mood"]).is_empty() {
            // 模型有时没编号，只给「情绪：慌、急、怕」；条数对得上就按顺序用
            let mood = v_str(&task["mood"]).to_string();
            let parts: Vec<String> = re_mood_sep
                .split(&mood)
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            if parts.len() == arr_str(&task["events"]).len() {
                task["moods"] = json!(parts);
            }
        }
        let evs = arr_str(&task["events"]);
        if !(3..=6).contains(&evs.len()) {
            diag.push(format!("第{}章：事件 {} 场（要 3～5 场）", no, evs.len()));
            continue;
        }
        let mds = arr_str(&task["moods"]);
        if mds.is_empty()
            || mds.len() != evs.len()
            || mds
                .iter()
                .any(|x| x.trim().is_empty() || x.chars().count() > NOVEL_TASK_MOOD_CHARS)
        {
            if (3..=6).contains(&evs.len()) {
                cand.push(json!({"no": no, "title": title_use, "hook": hook_use, "events": evs}));
            }
            diag.push(format!(
                "第{}章：情绪条数和事件对不上（{} 对 {}）",
                no,
                mds.len(),
                evs.len()
            ));
            continue;
        }
        let ev_s = evs
            .iter()
            .enumerate()
            .map(|(i, e)| format!("{}.{}", i + 1, e))
            .collect::<Vec<_>>()
            .join(" ");
        let md_s = mds
            .iter()
            .enumerate()
            .map(|(i, m0)| format!("{}.{}", i + 1, m0))
            .collect::<Vec<_>>()
            .join(" ");
        got.push(json!({"no": no, "line": format!("第{}章 {}｜事件：{}｜情绪：{}｜钩子：{}", no, title_use, ev_s, md_s, hook_use)}));
    }
    got
}

/// 旧版 `novel_detail_volume` 里的嵌套 `_sim_rows`（相邻章事件撞车）。
fn sim_rows(a: &[String], b: &[String]) -> f64 {
    let mut ga: HashSet<String> = HashSet::new();
    let mut gb: HashSet<String> = HashSet::new();
    for e in a {
        ga.extend(_audit_grams(e));
    }
    for e in b {
        gb.extend(_audit_grams(e));
    }
    let inter = ga.intersection(&gb).count() as f64;
    let uni = ga.union(&gb).count().max(1) as f64;
    inter / uni
}

/// 旧版 `novel_detail_volume` 里的嵌套 `_bgrams`。
fn bgrams(s: &str) -> HashSet<String> {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re =
        RE.get_or_init(|| Regex::new(r#"[\s，。、；：:、“”‘’"'！？…—\-（）()0-9.．]"#).unwrap());
    let t = re.replace_all(s, "").into_owned();
    let ch: Vec<char> = t.chars().collect();
    let mut out: HashSet<String> = HashSet::new();
    if ch.len() > 1 {
        for i in 0..ch.len() - 1 {
            out.insert(ch[i..i + 2].iter().collect::<String>());
        }
    }
    out
}

/// 旧版 `novel_detail_volume`：把一卷的说明细化成该卷每一章的计划行：先拆 8～14 个节拍，再一章分 1～2 拍；
/// 已写章节绝不动；overwrite=False 时只补还没排的章。thicken=True 时同时补厚卷说明。
/// beats：用户确认过的节拍文本；给了就不再重新拆，直接照它排章节。
/// → (ok, data, msg)；data={"vol_idx","vol_old","vol_new","beats","rows":[{no,line}],"skipped"}
pub fn novel_detail_volume(
    name: &str,
    vol_idx: i64,
    overwrite: bool,
    thicken: bool,
    progress: &mut dyn FnMut(&str, f64),
    beats: Option<&str>,
) -> (bool, Option<Value>, String) {
    let d = _novel_dir(name);
    let _plan = novel_plan(name);
    let txt = novel_outline_read(name);
    let vols = _plan_volume_lines(&txt);
    if vols.is_empty() {
        return (false, None, "大纲里没有卷行（要写成「第16-25章：…」或「续写第一卷（第16-25章）：…」）；没有分卷时请改用「细化章节计划…」".to_string());
    }
    if vol_idx < 0 || vol_idx as usize >= vols.len() {
        return (false, None, "卷编号不对".to_string());
    }
    let vi = vol_idx as usize;
    let Some((a, b_raw)) = _vol_range(&vols[vi]) else {
        return (false, None, "这一卷没写章号范围，没法细化".to_string());
    };
    let total_cap = _plan["total"].as_u64().unwrap_or(0) as i64;
    let b = if total_cap > 0 {
        b_raw.min(total_cap)
    } else {
        b_raw
    };
    if a > b {
        return (
            false,
            None,
            format!(
                "这一卷从第 {} 章开始，超过全书总章数 {}，没有可细化的章节",
                a, total_cap
            ),
        );
    }
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .collect();
    let have = nos.iter().copied().max().unwrap_or(0);
    let rows = novel_plan_rows(name);
    let by_no: HashMap<i64, Value> = rows.iter().map(|r| (v_i64(&r["no"]), r.clone())).collect();
    let targets: Vec<i64> = (a..=b).filter(|no| *no > have).collect();
    if targets.is_empty() {
        return (
            false,
            None,
            "这一卷的章都已经写完了，没什么可细化的".to_string(),
        );
    }
    let existing: BTreeMap<i64, Value> = if overwrite {
        BTreeMap::new()
    } else {
        targets
            .iter()
            .filter(|no| by_no.contains_key(no))
            .map(|no| (*no, by_no[no].clone()))
            .collect()
    };
    let free: Vec<i64> = targets
        .iter()
        .filter(|no| !existing.contains_key(no))
        .copied()
        .collect();
    let todo: Vec<i64> = targets.clone();
    if todo.is_empty() {
        return (false, None, "这一卷还没有可细化的章".to_string());
    }
    if !overwrite && existing.is_empty() && free.is_empty() {
        return (false, None, "这一卷还没写的章都已有计划行".to_string());
    }
    let fixed: Vec<Value> = rows
        .iter()
        .filter(|r| {
            let n = v_i64(&r["no"]);
            a - 2 <= n && n <= b + 1 && n <= have
        })
        .cloned()
        .collect();
    let fixed_txt = {
        let j = fixed
            .iter()
            .map(|r| v_str(&r["line"]).to_string())
            .collect::<Vec<_>>()
            .join("\n");
        if j.is_empty() {
            "（这一卷前后还没有别的计划行）".to_string()
        } else {
            j
        }
    };
    let skel_txt = {
        let j = existing
            .iter()
            .map(|(_no, r)| v_str(&r["line"]).to_string())
            .collect::<Vec<_>>()
            .join("\n");
        if j.is_empty() {
            "（这一卷还没有计划行）".to_string()
        } else {
            j
        }
    };
    let free_txt = if free.is_empty() {
        "（没有空着的章号）".to_string()
    } else {
        join_nos(&free)
    };
    let (head, old_tail) = _plan_volume_split(&vols[vi]);
    let _ = &head;
    let k_all = b - a + 1;
    let written_in_vol = if have >= a {
        (b.min(have) - a + 1).max(0)
    } else {
        0
    };
    let _state = _read(&d.join("人物状态.md"));
    let _cast_blk: String = novel_cast_block(
        name,
        "",
        &format!("{}\n{}", vols[vi], skel_txt),
        &_state,
        "",
        "",
    )
    .0;
    let mut _last_tail = String::new();
    let _adjacent = have == a - 1;
    if _adjacent {
        let _chs = novel_chapters(name);
        if let Some(last) = _chs.last() {
            let s = _read(last);
            _last_tail = tail_chars(s.trim(), 1200);
        }
    }
    let _prev_row: Option<String> = if !_adjacent {
        by_no.get(&(a - 1)).map(|r| v_str(&r["line"]).to_string())
    } else {
        None
    };
    let todo_txt = join_nos(&todo);
    {
        let msg = format!(
            "正在把第 {} 卷拆成节拍（要细化的章：{}）…",
            vol_idx + 1,
            todo_txt
        );
        progress(&msg, 0.3);
    }
    let has_beats = beats.map(|s| !s.is_empty()).unwrap_or(false);
    let qianqing = _read(&d.join("前情摘要.md"));
    let plot_card = _novel_plot_card(&d, 4000);
    let bp_blk = novel_blueprint_block(name);
    let arch_blk = novel_archive_block(name, 9);
    let full_plan = _outline_cut(&txt, "全书计划");
    let last_tail_blk = if !_last_tail.is_empty() {
        format!(
            "【上一章正文结尾·最高优先级事实】（第 {} 章实际写到了这里）\n{}\n\n",
            have, _last_tail
        )
    } else {
        String::new()
    };
    let prev_plan_blk = match &_prev_row {
        Some(pr) => format!("【本卷前一章的计划行·必须接上】\n{}\n\n", pr),
        None => String::new(),
    };
    let cast_blk = if _cast_blk.is_empty() {
        String::new()
    } else {
        format!("【人物关系（只列相关）】\n{}\n\n", _cast_blk)
    };
    let thicken_block = if thicken {
        "【卷说明】\n（把这一卷的说明补厚：保留原来的卷名/主线方向，写成 1～2 句剧情点清单，不要写成正文）\n".to_string()
    } else {
        String::new()
    };
    let q = if !has_beats {
        let cont_source = if !_last_tail.is_empty() {
            "上一章正文结尾"
        } else {
            "上一章的落点"
        };
        crate::prompts::render(
            &crate::novel::novel_root(),
            "detail_volume",
            &[
                ("name", name.to_string()),
                ("vol_idx", (vol_idx + 1).to_string()),
                ("full_plan", full_plan.clone()),
                ("vol_desc", vols[vi].clone()),
                ("last_tail", last_tail_blk),
                ("prev_plan", prev_plan_blk),
                ("state", _state.clone()),
                ("cast", cast_blk),
                ("summary", qianqing.clone()),
                ("plot", plot_card.clone()),
                ("blueprint", bp_blk.clone()),
                ("archive", arch_blk.clone()),
                ("fixed_rows", fixed_txt.clone()),
                ("existing_rows", skel_txt.clone()),
                ("free_rows", free_txt.clone()),
                ("range_a", a.to_string()),
                ("range_b", b.to_string()),
                ("todo_rows", todo_txt.clone()),
                ("vol_total", k_all.to_string()),
                ("written_in_vol", written_in_vol.to_string()),
                ("todo_count", todo.len().to_string()),
                ("vol_beats_max", (k_all * 2).to_string()),
                ("cont_source", cont_source.to_string()),
                ("thicken_block", thicken_block),
            ],
        )
    } else {
        let beats_txt = beats.unwrap_or("").to_string();
        crate::prompts::render(
            &crate::novel::novel_root(),
            "detail_volume_confirmed",
            &[
                ("name", name.to_string()),
                ("vol_idx", (vol_idx + 1).to_string()),
                ("full_plan", full_plan.clone()),
                ("vol_desc", vols[vi].clone()),
                ("last_tail", last_tail_blk),
                ("prev_plan", prev_plan_blk),
                ("state", _state.clone()),
                ("cast", cast_blk),
                ("summary", qianqing.clone()),
                ("plot", plot_card.clone()),
                ("blueprint", bp_blk.clone()),
                ("archive", arch_blk.clone()),
                ("fixed_rows", fixed_txt.clone()),
                ("existing_rows", skel_txt.clone()),
                ("free_rows", free_txt.clone()),
                ("beats", beats_txt),
                ("range_a", a.to_string()),
                ("range_b", b.to_string()),
                ("todo_rows", todo_txt.clone()),
                ("thicken_block", thicken_block),
            ],
        )
    };
    let q = format!(
        "{}{}{}{}\n\n",
        novel_style_prompt_block(name),
        novel_requirements_block(name),
        NOVEL_CONSTRAINT_RULE,
        q
    );
    let max_tokens = MAX_OUT.min(6144 + THINK_TOKENS);
    let r = match chat_opt_auto(
        &q,
        SYS_PROMPT,
        max_tokens,
        0.6,
        Some(true),
        None,
        None,
        None,
    ) {
        Ok(r) => r,
        Err(e) => return (false, None, e),
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            None,
            format!("模型没吐出内容（finish={}），大纲没改", r.finish),
        );
    }
    let out = r.text.trim().to_string();
    if r.finish == "length" {
        return (
            false,
            None,
            "模型输出被截断了，大纲没改。再点一次试试".to_string(),
        );
    }
    let mut beats_out = if has_beats {
        beats.unwrap_or("").to_string()
    } else {
        match cut_block(
            &out,
            "【本卷节拍】",
            &[
                "【加厚已有章】",
                "【新章计划】",
                "【章节计划】",
                "【卷说明】",
            ],
        ) {
            Some(s) => s.trim().to_string(),
            None => String::new(),
        }
    };
    let _ = &mut beats_out;

    let em = cut_block(
        &out,
        "【加厚已有章】",
        &[
            "【修正已有章】",
            "【新章计划】",
            "【章节计划】",
            "【卷说明】",
        ],
    );
    let mut enriched: Vec<Value> = if let (Some(em_txt), false) = (em.as_deref(), has_beats) {
        enrich_blocks(em_txt, &existing)
    } else {
        Vec::new()
    };

    let cm = cut_block(&out, "【新章计划】", &["【卷说明】"])
        .or_else(|| cut_block(&out, "【章节计划】", &["【卷说明】"]));
    let body = cm.unwrap_or_else(|| out.clone());
    let mut diag: Vec<String> = Vec::new();
    let mut mood_cand: Vec<Value> = Vec::new();
    let fm = cut_block(
        &out,
        "【修正已有章】",
        &["【新章计划】", "【章节计划】", "【卷说明】"],
    );
    let fixed_rows: Vec<Value> =
        if let (Some(fm_txt), false, false) = (fm.as_deref(), existing.is_empty(), has_beats) {
            let mut dg0: Vec<String> = Vec::new();
            let mut cd0: Vec<Value> = Vec::new();
            let allow: HashSet<i64> = existing.keys().copied().collect();
            rows_of(fm_txt, &allow, &existing, false, &mut dg0, &mut cd0)
        } else {
            Vec::new()
        };
    if !fixed_rows.is_empty() {
        let fixed_nos: HashSet<i64> = fixed_rows.iter().map(|x| v_i64(&x["no"])).collect();
        enriched.retain(|x| !fixed_nos.contains(&v_i64(&x["no"])));
    }
    let allowed_main: HashSet<i64> = if !existing.is_empty() {
        free.iter().copied().collect()
    } else {
        todo.iter().copied().collect()
    };
    let mut made: Vec<Value> = Vec::new();
    made.extend(fixed_rows.clone());
    made.extend(rows_of(
        &body,
        &allowed_main,
        &existing,
        true,
        &mut diag,
        &mut mood_cand,
    ));
    made.extend(enriched.clone());
    let reason_txt = {
        let j = diag.iter().take(8).cloned().collect::<Vec<_>>().join("；");
        if j.is_empty() {
            "（没有解析出任何合格行）".to_string()
        } else {
            j
        }
    };
    let bad_txt = head_chars(&out, 800);
    made = dedupe_by_no(made);
    // 已有行即使被“加厚”也可能根本没接上事实（模型会照旧行写）。
    // 单独问一个是/否：这一行描述的事，在上一章结尾时是否已经结束或不可能再发生？
    let _anchor = if !_last_tail.is_empty() {
        tail_chars(&_last_tail, 600)
    } else {
        let f2: Vec<String> = fixed
            .iter()
            .rev()
            .take(2)
            .rev()
            .map(|r| v_str(&r["line"]).to_string())
            .collect();
        f2.join(" ")
    };
    if !_anchor.is_empty() && !existing.is_empty() {
        let mut _fix_now: Vec<i64> = Vec::new();
        let made_now = made.clone();
        for x in &made_now {
            let no = v_i64(&x["no"]);
            if !existing.contains_key(&no) {
                continue;
            }
            let _oldl = existing_line(&existing, no);
            let qc = format!(
                "只回答一个字：是 或 否。\n【上一章结尾】\n{}\n\n【这一章已有计划】\n{}\n\n问题：这条计划描述的剧情，在上一章结尾那一刻是否已经结束、已经发生过了，或者按上一章结尾已经不可能再发生？",
                _anchor, _oldl
            );
            let ac = match chat_auto(&qc, SYS_PROMPT, 8, 0.1) {
                Ok(rc) => rc.text.trim().to_string(),
                Err(_) => String::new(),
            };
            if ac.starts_with('是') {
                _fix_now.push(no);
            }
        }
        _fix_now.sort();
        _fix_now.dedup();
        for no in _fix_now {
            let qf = format!(
                "整行重写这一章的计划，让它接得上上一章结尾；只输出一行：\n第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n\n【上一章结尾】\n{}\n\n【人物状态】\n{}\n\n【要改掉的旧计划】\n{}\n\n3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开，不超过 100 字）；不许再写上一章结尾之前已经结束的事。",
                _anchor,
                _state,
                existing_line(&existing, no)
            );
            let tf = match chat_auto(&qf, SYS_PROMPT, 900, 0.4) {
                Ok(rf) => {
                    if rf.think_only {
                        String::new()
                    } else {
                        rf.text.trim().to_string()
                    }
                }
                Err(_) => String::new(),
            };
            let mut dg0: Vec<String> = Vec::new();
            let mut cd0: Vec<Value> = Vec::new();
            let allow: HashSet<i64> = [no].into_iter().collect();
            let _fr: Vec<Value> = rows_of(&tf, &allow, &existing, false, &mut dg0, &mut cd0)
                .into_iter()
                .filter(|y| v_i64(&y["no"]) == no)
                .collect();
            if !_fr.is_empty() {
                made.retain(|y| v_i64(&y["no"]) != no);
                made.extend(_fr);
                diag.push(format!("第{}章：旧行与事实冲突，已整行重写", no));
            }
        }
        made = sort_rows(made);
    }
    // 卷内每个未写章号都必须有计划行：缺口不是“可选衔接章”，不补满就不算完成
    let force: Vec<i64> = if !has_beats {
        todo.clone()
    } else {
        todo.iter()
            .copied()
            .filter(|no| !existing.contains_key(no))
            .collect()
    };
    let made_nos: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
    let missing: Vec<i64> = force
        .iter()
        .copied()
        .filter(|no| !made_nos.contains(no))
        .collect();
    let mut still: Vec<i64> = missing.clone();
    if !missing.is_empty() {
        {
            let msg = format!("还缺第 {} 章，正在补问…", join_nos(&missing));
            progress(&msg, 0.75);
        }
        let got_txt = {
            let j = made
                .iter()
                .map(|x| v_str(&x["line"]).to_string())
                .collect::<Vec<_>>()
                .join("\n");
            if j.is_empty() {
                "（还没有）".to_string()
            } else {
                j
            }
        };
        let q2 = format!(
            "继续细化《{}》第 {} 卷（第{}-{}章）。下面是已经拆好的节拍和已经排好的章，现在只补还缺的这几章：{}。\n\n【本卷节拍】\n{}\n\n【已经排好的章】\n{}\n\n已有计划的行只交**新增的场**：第N章｜新增：1.… 2.…｜心情：1.人物甲：平静→紧张；人物乙：轻松→担心 2.…（别重复原事件，别写章名/钩子）；空着的章号交整行：第N章 章名｜事件：1.… 2.…｜情绪：1.人物甲：起始情绪→结束情绪；人物乙：起始情绪→结束情绪 2.…｜钩子：…（3～5 场，情绪条数与事件相同；每条写本场各人物「人物：起→终」，用→表示变化，多人用「；」隔开，不超过 100 字）。接着已排好的时间线，不许冲突。只输出这两类行，不要节拍、不要解释。\n\n上一轮不合格的原因：{}\n上一轮输出片段：\n{}\n请按格式逐条修正重写。",
            name,
            vol_idx + 1,
            a,
            b,
            join_nos(&missing),
            if beats_out.is_empty() {
                "（没拆节拍）".to_string()
            } else {
                beats_out.clone()
            },
            got_txt,
            reason_txt,
            bad_txt
        );
        if let Ok(r2) = chat_auto(&q2, SYS_PROMPT, 3072, 0.5) {
            let tx2 = if r2.think_only {
                String::new()
            } else {
                r2.text.trim().to_string()
            };
            let missing_set: HashSet<i64> = missing.iter().copied().collect();
            let mut add = enrich_blocks(&tx2, &existing);
            add.extend(rows_of(
                &tx2,
                &missing_set,
                &existing,
                true,
                &mut diag,
                &mut mood_cand,
            ));
            made.extend(add);
        }
        made = dedupe_by_no(sort_rows(made));
    }
    let made_nos2: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
    still = force
        .iter()
        .copied()
        .filter(|no| !made_nos2.contains(no))
        .collect();
    if !still.is_empty() {
        // 最后一趟只给格式、不给节拍，温度调低；还是不合格才放弃
        {
            let msg = format!("格式再要一遍：第 {} 章…", join_nos(&still));
            progress(&msg, 0.9);
        }
        let q3 = format!(
            "只输出下面这些章的内容，不要节拍、不要解释、不要代码块。\n已有计划的行：第N章｜新增：1.新加的一场 2.…｜心情：1.人物甲：平静→紧张；人物乙：轻松→担心 2.…（只写新增，别重复原事件）。\n空着的章号：第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：……\n这些章：{}。已经排好的前后章（不许冲突）：\n{}\n\n上一轮不合格的原因：{}\n上一轮输出片段：\n{}\n",
            join_nos(&still),
            {
                let j = made
                    .iter()
                    .map(|x| v_str(&x["line"]).to_string())
                    .collect::<Vec<_>>()
                    .join("\n");
                if j.is_empty() {
                    "（没有）".to_string()
                } else {
                    j
                }
            },
            reason_txt,
            bad_txt
        );
        if let Ok(r3) = chat_auto(&q3, SYS_PROMPT, 4096, 0.3) {
            let tx3 = if r3.think_only {
                String::new()
            } else {
                r3.text.trim().to_string()
            };
            let still_set: HashSet<i64> = still.iter().copied().collect();
            let mut add = enrich_blocks(&tx3, &existing);
            add.extend(rows_of(
                &tx3,
                &still_set,
                &existing,
                true,
                &mut diag,
                &mut mood_cand,
            ));
            made.extend(add);
        }
        made = dedupe_by_no(sort_rows(made));
        let mn: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
        still = force
            .iter()
            .copied()
            .filter(|no| !mn.contains(no))
            .collect();
    }
    if !still.is_empty() {
        // 最后一趟：把原因和它上一轮的原文原样回给模型，只求格式正确
        {
            let msg = format!("按失败原因再修一遍：第 {} 章…", join_nos(&still));
            progress(&msg, 0.95);
        }
        let q4 = format!(
            "你上一轮排这一卷时，这些章没有合格：{}。原因：{}\n你上一轮输出的片段：\n{}\n\n现在只输出这些章的计划行，严格照这个格式，一行一章，不要节拍/解释/代码块：\n第N章 章名｜事件：1.谁做了什么 2.谁做了什么 3.谁做了什么｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n已有计划的行只交新增：第N章｜新增：1.… 2.…｜心情：1.人物甲：平静→紧张；人物乙：轻松→担心 2.…（别重复原事件）。\n每章 3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开）；顺着上一行的时间/地点/人物状态，不许冲突。",
            join_nos(&still),
            reason_txt,
            bad_txt
        );
        if let Ok(r4) = chat_auto(&q4, SYS_PROMPT, 4096, 0.3) {
            let tx4 = if r4.think_only {
                String::new()
            } else {
                r4.text.trim().to_string()
            };
            let still_set: HashSet<i64> = still.iter().copied().collect();
            let mut add = enrich_blocks(&tx4, &existing);
            add.extend(rows_of(
                &tx4,
                &still_set,
                &existing,
                true,
                &mut diag,
                &mut mood_cand,
            ));
            made.extend(add);
        }
        made = dedupe_by_no(sort_rows(made));
        let mn: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
        still = force
            .iter()
            .copied()
            .filter(|no| !mn.contains(no))
            .collect();
    }
    if !still.is_empty() {
        // 批量总抖：剩下的章逐章单独问，一次只要一行；坏一章只重试这一章
        let mut _prev = if !_last_tail.is_empty() {
            tail_chars(&_last_tail, 600)
        } else {
            _prev_row.clone().unwrap_or_default()
        };
        let _one_diag: Vec<String> = Vec::new();
        let _ = &_one_diag;
        for no in still.clone() {
            let old_line = existing_line(&existing, no);
            let mut qq = String::new();
            qq.push_str(&format!(
                "细化《{}》第 {} 卷·第 {} 章。\n\n",
                name,
                vol_idx + 1,
                no
            ));
            qq.push_str(&format!("【这一卷】\n{}\n\n", vols[vi]));
            if has_beats {
                qq.push_str(&format!(
                    "【用户确认过的节拍·这一章要落实其中还没被前后章覆盖的部分】\n{}\n\n",
                    beats.unwrap_or("")
                ));
            }
            if !_prev.is_empty() {
                qq.push_str(&format!("【上一章的落点·必须接上】\n{}\n\n", _prev));
            }
            qq.push_str(&format!("【人物状态】\n{}\n\n", _state));
            if !_cast_blk.is_empty() {
                qq.push_str(&format!("【人物关系（只列相关）】\n{}\n\n", _cast_blk));
            }
            qq.push_str(&format!("【前情摘要】\n{}\n\n", head_chars(&qianqing, 800)));
            qq.push_str(&format!("【故事线】\n{}\n\n", head_chars(&plot_card, 1000)));
            if !bp_blk.is_empty() {
                qq.push_str(&bp_blk);
            }
            if !arch_blk.is_empty() {
                qq.push_str(&arch_blk);
            }
            qq.push_str("【时间规则】沿用续写蓝图时间跨度和人物年龄；本章事件要写清距上一章过了多久，不能把大量章节挤在同一天。\n");
            qq.push_str(&format!(
                "【全书计划】\n{}\n\n",
                head_chars(&full_plan, 1200)
            ));
            if !old_line.is_empty() {
                qq.push_str(&format!("【这一章已有计划】\n{}\n\n", old_line));
            } else {
                qq.push_str("【这一章还没有计划】\n\n");
            }
            qq.push_str("这一章已有计划时先对照【上一章的落点】和【人物状态】：对不上就整行修正；对得上就只给新增的场（别重复原事件）。\n只输出一行，两种格式之一：\n· 没有计划/需要整行修正：第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n· 已有计划且不冲突：第N章｜新增：1.… 2.…｜心情：1.人物甲：平静→紧张；人物乙：轻松→担心 2.…\n3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开）；这一章开头必须紧接着【上一章的落点】（时间、地点、人物状态），不许跳跃、不许倒退、不许超出这本书。");
            let mut row: Option<Value> = None;
            for _try in 0..2 {
                let txr = match chat_auto(&qq, SYS_PROMPT, 900, 0.4) {
                    Ok(rr) => {
                        if rr.think_only {
                            String::new()
                        } else {
                            rr.text.trim().to_string()
                        }
                    }
                    Err(_) => String::new(),
                };
                let _en: Vec<Value> = enrich_blocks(&txr, &existing)
                    .into_iter()
                    .filter(|x| v_i64(&x["no"]) == no)
                    .collect();
                if !_en.is_empty() {
                    row = Some(_en[0].clone());
                    break;
                }
                let mut dg0: Vec<String> = Vec::new();
                let mut cd0: Vec<Value> = Vec::new();
                let allow: HashSet<i64> = [no].into_iter().collect();
                let _fr: Vec<Value> = rows_of(&txr, &allow, &existing, false, &mut dg0, &mut cd0)
                    .into_iter()
                    .filter(|x| v_i64(&x["no"]) == no)
                    .collect();
                if !_fr.is_empty() {
                    row = Some(_fr[0].clone());
                    break;
                }
                qq.push_str(
                    "\n上一轮不合格：没能给出符合格式的一行。请严格按上面两种格式之一重写。",
                );
            }
            if let Some(row) = row {
                _prev = v_str(&row["line"]).to_string();
                made.push(row);
            }
        }
        made = dedupe_by_no(sort_rows(made));
        let mn: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
        still = force
            .iter()
            .copied()
            .filter(|no| !mn.contains(no))
            .collect();
    }
    if !still.is_empty() {
        let still_set: HashSet<i64> = still.iter().copied().collect();
        let _need: Vec<Value> = mood_cand
            .iter()
            .filter(|c| still_set.contains(&v_i64(&c["no"])))
            .cloned()
            .collect();
        if !_need.is_empty() {
            {
                let msg = format!(
                    "只差每场心情，单独问一趟：第 {} 章…",
                    _need
                        .iter()
                        .map(|c| v_i64(&c["no"]).to_string())
                        .collect::<Vec<_>>()
                        .join("、")
                );
                progress(&msg, 0.98);
            }
            let items: Vec<(i64, String, Vec<String>, String)> = _need
                .iter()
                .map(|c| {
                    (
                        v_i64(&c["no"]),
                        v_str(&c["title"]).to_string(),
                        arr_str(&c["events"]),
                        String::new(),
                    )
                })
                .collect();
            let (_mm, _secs) = novel_mood_ask(name, &items);
            for c in &_need {
                let md: Vec<String> = _mm.get(&v_i64(&c["no"])).cloned().unwrap_or_default();
                let evs = arr_str(&c["events"]);
                if md.len() != evs.len() {
                    continue;
                }
                let ev_s = evs
                    .iter()
                    .enumerate()
                    .map(|(i, e)| format!("{}.{}", i + 1, e))
                    .collect::<Vec<_>>()
                    .join(" ");
                let md_s = md
                    .iter()
                    .enumerate()
                    .map(|(i, m0)| format!("{}.{}", i + 1, m0))
                    .collect::<Vec<_>>()
                    .join(" ");
                made.push(json!({"no": v_i64(&c["no"]), "line": format!("第{}章 {}｜事件：{}｜情绪：{}｜钩子：{}", v_i64(&c["no"]), v_str(&c["title"]), ev_s, md_s, v_str(&c["hook"]))}));
            }
            made = dedupe_by_no(sort_rows(made));
            let mn: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
            still = force
                .iter()
                .copied()
                .filter(|no| !mn.contains(no))
                .collect();
        }
    }
    let mut _linemap: HashMap<i64, String> = HashMap::new();
    // 相邻章衔接审计：只查本卷排出来的章，时间/地点/人物状态跳了的，按上一章重写那一章
    if made.len() >= 2 {
        let _seq = sort_rows(made.clone());
        let mut _pairs: Vec<String> = Vec::new();
        _linemap = _seq
            .iter()
            .map(|x| (v_i64(&x["no"]), v_str(&x["line"]).to_string()))
            .collect();
        for w in _seq.windows(2) {
            let pv = &w[0];
            let nx = &w[1];
            if v_i64(&nx["no"]) == v_i64(&pv["no"]) + 1 {
                _pairs.push(format!(
                    "第{}章结尾计划：{}\n第{}章开头计划：{}",
                    v_i64(&pv["no"]),
                    v_str(&pv["line"]),
                    v_i64(&nx["no"]),
                    v_str(&nx["line"])
                ));
            }
        }
        if !_pairs.is_empty() {
            let qa = format!(
                "下面每对是相邻两章的结尾/开头计划。判断后一章的起点是否接着前一章（时间、地点、人物状态）；不接的，把后一章的章号列出来。\n\n{}\n\n只输出 JSON：{{\"bad\":[章号,…]}}；都接得上就输出 {{\"bad\":[]}}。",
                _pairs.join("\n\n")
            );
            let bads: Vec<i64> = match chat_auto(&qa, SYS_PROMPT, 120, 0.1) {
                Ok(ra) => {
                    let ta = if ra.think_only {
                        String::new()
                    } else {
                        ra.text.trim().to_string()
                    };
                    let ma = Regex::new(r"(?s)\{.*\}")
                        .unwrap()
                        .find(&ta)
                        .map(|mm| mm.as_str().to_string());
                    match ma {
                        Some(j) => serde_json::from_str::<Value>(&j)
                            .ok()
                            .and_then(|v| v.get("bad").cloned())
                            .and_then(|b| b.as_array().cloned())
                            .map(|a| {
                                a.iter()
                                    .filter_map(|x| {
                                        if let Some(i) = x.as_i64() {
                                            Some(i)
                                        } else if let Some(f) = x.as_f64() {
                                            Some(f as i64)
                                        } else if let Some(s) = x.as_str() {
                                            s.trim().parse::<i64>().ok()
                                        } else {
                                            None
                                        }
                                    })
                                    .collect::<Vec<i64>>()
                            })
                            .unwrap_or_default(),
                        None => Vec::new(),
                    }
                }
                Err(_) => Vec::new(),
            };
            let mut _badn: Vec<i64> = Vec::new();
            for _bn in bads {
                if _linemap.contains_key(&_bn) {
                    _badn.push(_bn);
                }
            }
            for _bn in _badn {
                let _pvline = _linemap.get(&(_bn - 1)).cloned().unwrap_or_default();
                let qb = format!(
                    "重写第 {} 章的计划行，让它紧接着【上一章结尾计划】的时间、地点、人物状态；只输出一行：第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n\n【上一章结尾计划】\n{}\n\n【人物状态】\n{}\n\n3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开，不超过 100 字），不许跳跃。",
                    _bn,
                    if _pvline.is_empty() {
                        "（同上一章）".to_string()
                    } else {
                        _pvline.clone()
                    },
                    _state
                );
                let tb = match chat_auto(&qb, SYS_PROMPT, 900, 0.4) {
                    Ok(rb) => {
                        if rb.think_only {
                            String::new()
                        } else {
                            rb.text.trim().to_string()
                        }
                    }
                    Err(_) => String::new(),
                };
                let mut dg0: Vec<String> = Vec::new();
                let mut cd0: Vec<Value> = Vec::new();
                let allow: HashSet<i64> = [_bn].into_iter().collect();
                let _nb: Vec<Value> = rows_of(&tb, &allow, &existing, false, &mut dg0, &mut cd0)
                    .into_iter()
                    .filter(|y| v_i64(&y["no"]) == _bn)
                    .collect();
                if !_nb.is_empty() {
                    made.retain(|y| v_i64(&y["no"]) != _bn);
                    _linemap.insert(_bn, v_str(&_nb[0]["line"]).to_string());
                    made.extend(_nb);
                    diag.push(format!("第{}章：与上一章衔接跳了，已按上一章重写", _bn));
                }
            }
            made = sort_rows(made);
        }
    }
    // 重复审计：相邻章的事件撞车（二字词 Jaccard ≥0.6）就让后一章重写一次；还撞就点名
    let mut dup_bad: Vec<i64> = Vec::new();
    if made.len() >= 2 {
        let _m = sort_rows(made.clone());
        for (_i, nx) in _m.iter().enumerate() {
            let tb = match novel_task_parse(v_str(&nx["line"])) {
                Some(t) => t,
                None => continue,
            };
            // 同一卷里任意更早的一章都算，不只相邻；撞了就拿最像的那一章做「不许重复」的参照
            let mut _cand: Vec<(f64, Value)> = Vec::new();
            for pv in &_m[.._i] {
                let ta = match novel_task_parse(v_str(&pv["line"])) {
                    Some(t) => t,
                    None => continue,
                };
                let _s = sim_rows(&arr_str(&ta["events"]), &arr_str(&tb["events"]));
                if _s >= 0.6 {
                    _cand.push((_s, pv.clone()));
                }
            }
            if _cand.is_empty() {
                continue;
            }
            _cand.sort_by(|x, y| y.0.partial_cmp(&x.0).unwrap_or(std::cmp::Ordering::Equal));
            let pv = _cand[0].1.clone();
            let ta = novel_task_parse(v_str(&pv["line"])).unwrap_or_else(|| json!({}));
            let qd = format!(
                "第 {} 章和第 {} 章的计划事件太像了（换了个说法讲同一批事）。请只重写第 {} 章，换一批不同的事件/阻碍/信息；只输出一行：\n第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n\n【上一章（不许重复它）】\n{}\n\n【这一章旧计划】\n{}\n\n3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开）。",
                v_i64(&pv["no"]),
                v_i64(&nx["no"]),
                v_i64(&nx["no"]),
                v_str(&pv["line"]),
                v_str(&nx["line"])
            );
            let td = match chat_auto(&qd, SYS_PROMPT, 900, 0.5) {
                Ok(rd) => {
                    if rd.think_only {
                        String::new()
                    } else {
                        rd.text.trim().to_string()
                    }
                }
                Err(_) => String::new(),
            };
            let mut dg0: Vec<String> = Vec::new();
            let mut cd0: Vec<Value> = Vec::new();
            let nxn = v_i64(&nx["no"]);
            let allow: HashSet<i64> = [nxn].into_iter().collect();
            let _nr: Vec<Value> = rows_of(&td, &allow, &existing, false, &mut dg0, &mut cd0)
                .into_iter()
                .filter(|y| v_i64(&y["no"]) == nxn)
                .collect();
            if !_nr.is_empty() {
                if let Some(nt) = novel_task_parse(v_str(&_nr[0]["line"])) {
                    if sim_rows(&arr_str(&ta["events"]), &arr_str(&nt["events"])) < 0.6 {
                        made.retain(|y| v_i64(&y["no"]) != nxn);
                        _linemap.insert(nxn, v_str(&_nr[0]["line"]).to_string());
                        made.extend(_nr);
                        continue;
                    }
                }
            }
            dup_bad.push(nxn);
        }
        made = sort_rows(made);
        for no in &dup_bad {
            diag.push(format!(
                "第{}章：和上一章事件重复，重写一次还是像，预览里请手动改",
                no
            ));
        }
    }
    // 节拍落实审计：按章标注的节拍，哪一章没落实就只重写那一章（避免节拍对、行错位）
    if has_beats {
        let beats_txt = beats.unwrap_or("");
        let mut _bmap: BTreeMap<i64, String> = BTreeMap::new();
        let mut _cur: Option<i64> = None;
        let re_ch = Regex::new(r"^\s*第\s*(\d+)\s*章\s*[：:]\s*(.+)$").unwrap();
        for _ln in beats_txt.split('\n') {
            let _s = _ln.trim();
            if let Some(c) = re_ch.captures(_s) {
                let no: i64 = c.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
                _cur = Some(no);
                _bmap.insert(
                    no,
                    c.get(2)
                        .map(|x| x.as_str().trim().to_string())
                        .unwrap_or_default(),
                );
            } else if let Some(c) = _cur {
                if !_s.is_empty() {
                    if let Some(v) = _bmap.get_mut(&c) {
                        v.push(' ');
                        v.push_str(_s);
                    }
                }
            }
        }
        let mut _bad_beat: Vec<i64> = Vec::new();
        let made_now = made.clone();
        for x in &made_now {
            let no = v_i64(&x["no"]);
            if existing.contains_key(&no) || !_bmap.contains_key(&no) {
                continue;
            }
            let tk = match novel_task_parse(v_str(&x["line"])) {
                Some(t) => t,
                None => continue,
            };
            let gb = bgrams(&_bmap[&no]);
            let ge = bgrams(&arr_str(&tk["events"]).join(""));
            let hit = gb.intersection(&ge).count() as f64;
            if hit / (gb.len().max(1) as f64) < 0.22 {
                _bad_beat.push(no);
            }
        }
        for no in _bad_beat {
            {
                let msg = format!("第 {} 章没落实它那一章的节拍，单独重写…", no);
                progress(&msg, 0.97);
            }
            let _lm: HashMap<i64, String> = made
                .iter()
                .map(|y| (v_i64(&y["no"]), v_str(&y["line"]).to_string()))
                .collect();
            let mut qg = format!(
                "只重写第 {} 章的计划行。这一章的节拍已经定死，必须逐条落实，不许另起一件事、不许挪到别的章。只输出一行：\n第N章 章名｜事件：1.… 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…\n\n【这一卷的说明】\n{}\n\n【这一章必须落实的节拍】\n第{}章：{}\n\n【上一章的计划（开头要接上）】\n{}\n\n【下一章的计划（结尾要接得上）】\n{}\n\n【人物状态】\n{}\n\n3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开，不超过 100 字）。章名 2～6 个字，不许把节拍整句当章名；结尾必须有「钩子：…」。",
                no,
                vols[vi],
                no,
                _bmap[&no],
                _lm.get(&(no - 1))
                    .cloned()
                    .unwrap_or_else(|| "（本章是这一卷第一张新计划）".to_string()),
                _lm.get(&(no + 1))
                    .cloned()
                    .unwrap_or_else(|| "（后面还没有计划行）".to_string()),
                _state
            );
            let mut _rr: Vec<Value> = Vec::new();
            for _try in 0..2 {
                let tg = match chat_auto(&qg, SYS_PROMPT, 900, 0.4) {
                    Ok(rg) => {
                        if rg.think_only {
                            String::new()
                        } else {
                            rg.text.trim().to_string()
                        }
                    }
                    Err(_) => String::new(),
                };
                let mut dg0: Vec<String> = Vec::new();
                let mut cd0: Vec<Value> = Vec::new();
                let allow: HashSet<i64> = [no].into_iter().collect();
                _rr = rows_of(&tg, &allow, &existing, false, &mut dg0, &mut cd0)
                    .into_iter()
                    .filter(|y| v_i64(&y["no"]) == no)
                    .collect();
                let mut _good = false;
                if !_rr.is_empty() {
                    if let Some(_tk) = novel_task_parse(v_str(&_rr[0]["line"])) {
                        let tlen = v_str(&_tk["title"]).chars().count();
                        _good = (2..=10).contains(&tlen) && !v_str(&_tk["title"]).contains('·');
                    }
                }
                if _good {
                    break;
                }
                _rr = Vec::new();
                qg.push_str("\n上一轮不合格：没有按章名+事件+情绪+钩子给出一行，或章名太长/照抄了节拍。请严格重写一行。");
            }
            if !_rr.is_empty() {
                made.retain(|y| v_i64(&y["no"]) != no);
                made.extend(_rr);
                diag.push(format!("第{}章：没落实节拍，已按这一章的节拍重写", no));
            }
        }
        made = sort_rows(made);
    }
    if made.is_empty() {
        return (
            false,
            None,
            format!(
                "模型没按「第N章 章名｜事件…」的格式给出这一卷的计划，大纲没改。原因：{}",
                reason_txt
            ),
        );
    }
    let mut vol_new: Option<String> = None;
    if thicken {
        if let Some(pos) = out.find("【卷说明】") {
            let rest = &out[pos + "【卷说明】".len()..];
            let trimmed = rest.trim_start();
            if !trimmed.is_empty() {
                let end = trimmed
                    .char_indices()
                    .skip(1)
                    .find(|(_, c)| *c == '【')
                    .map(|(i, _)| i)
                    .unwrap_or(trimmed.len());
                let raw = &trimmed[..end];
                let cand = {
                    let c = Regex::new(r"\s+")
                        .unwrap()
                        .replace_all(raw, " ")
                        .into_owned();
                    head_chars(c.trim(), 300)
                };
                let oldlen = old_tail.chars().count() as f64;
                if !cand.is_empty()
                    && cand != old_tail
                    && chap_no(&cand).is_none()
                    && !(!old_tail.is_empty() && cand.starts_with(&old_tail))
                    && cand.chars().count() <= 200usize.max((oldlen * 2.2) as usize)
                {
                    vol_new = Some(cand);
                }
            }
        }
    }
    made = sort_rows(made);
    let _fixed_nos2: HashSet<i64> = fixed_rows.iter().map(|x| v_i64(&x["no"])).collect();
    let n_fix = _fixed_nos2.len();
    let n_en = made
        .iter()
        .filter(|x| {
            let n = v_i64(&x["no"]);
            existing.contains_key(&n) && !_fixed_nos2.contains(&n)
        })
        .count();
    let n_new = made.len() - n_en - n_fix;
    let made_nos_final: HashSet<i64> = made.iter().map(|x| v_i64(&x["no"])).collect();
    let free_left: Vec<i64> = free
        .iter()
        .copied()
        .filter(|no| !made_nos_final.contains(no))
        .collect();
    let msg = format!(
        "细化第 {} 卷（第{}-{}章）：加厚 {} 章、修正 {} 章、新排 {} 章{}{}{}",
        vol_idx + 1,
        a,
        b,
        n_en,
        n_fix,
        n_new,
        if !free_left.is_empty() {
            format!("；空着的章号没补 {} 个（剧情不需要衔接）", free_left.len())
        } else {
            String::new()
        },
        if vol_new.is_some() {
            "，并补厚卷说明".to_string()
        } else {
            String::new()
        },
        if !still.is_empty() {
            format!("；这些章没能加厚成功，保持原样：{}", join_nos(&still))
        } else {
            String::new()
        }
    );
    (
        true,
        Some(json!({
            "vol_idx": vol_idx,
            "vol_old": vols[vi],
            "vol_new": vol_new,
            "beats": beats_out,
            "rows": made,
            "skipped": [],
            "missing": still
        })),
        msg,
    )
}

/// 旧版 `novel_detail_volume_apply`：应用细化结果：只写这一卷还没写的章的行；可选替换卷说明正文；先整份 大纲.md 留底。
pub fn novel_detail_volume_apply(name: &str, data: Option<&Value>) -> (usize, String) {
    let empty = json!({});
    let data_v: &Value = data.unwrap_or(&empty);
    let mut rows: Vec<Value> = arr_values(&data_v["rows"]);
    if rows.is_empty() {
        return (0, "没有要写的计划行".to_string());
    }
    let d = _novel_dir(name);
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .collect();
    let have = nos.iter().copied().max().unwrap_or(0);
    rows.retain(|x| v_i64(&x["no"]) > have);
    if rows.is_empty() {
        return (0, "这些章都已经写完了，正文不动，计划也不改".to_string());
    }
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let ts = stamp_short();
    let _ = _write(
        &bak_dir.join(format!("大纲.{}.md", ts)),
        &format!("{}\n", novel_outline_read(name)),
    );
    let mut vhit = 0usize;
    if !data_v.get("vol_new").map(|v| v.is_null()).unwrap_or(true) {
        let txt = novel_outline_read(name);
        let vols = _plan_volume_lines(&txt);
        let idx_v = &data_v["vol_idx"];
        let idx_ok = if idx_v.is_i64() || idx_v.is_u64() {
            let idx = v_i64(idx_v);
            if idx >= 0 && (idx as usize) < vols.len() {
                Some(idx as usize)
            } else {
                None
            }
        } else {
            None
        };
        if let Some(idx) = idx_ok {
            let (head, _old) = _plan_volume_split(&vols[idx]);
            let new_txt = format!("{}{}", head, v_str(&data_v["vol_new"]));
            if let Some(t2) = _plan_volume_replace(&txt, idx as i64, &new_txt) {
                if let Err(e) = novel_outline_write(name, &t2) {
                    return (0, format!("细化本卷写回大纲失败：{e}"));
                }
                vhit = 1;
            }
        }
    }
    let mut lines_map: BTreeMap<i64, String> = BTreeMap::new();
    for x in &rows {
        lines_map.insert(v_i64(&x["no"]), v_str(&x["line"]).to_string());
    }
    let hits = novel_plan_set_lines(name, &lines_map);
    let vol_shown = v_i64(&data_v["vol_idx"]) + 1;
    act_log(
        "小说工坊",
        &format!(
            "《{}》细化第 {} 卷：写 {} 章计划{}",
            name,
            vol_shown,
            hits,
            if vhit != 0 { "，补厚卷说明" } else { "" }
        ),
    );
    (
        hits,
        format!(
            "细化本卷：{} 章计划已写入{}（原大纲留底在 回收站/修改前/记忆卡/）",
            hits,
            if vhit != 0 {
                "，卷说明已补厚"
            } else {
                ""
            }
        ),
    )
}

fn arr_values(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

/// 旧版 `novel_plan_health`：计划体检（纯代码）：缺行、超范围、卷重叠、重复章号、已写超出计划。
/// → (issues, summary)；issues=[{"kind","where","text"}]，只报告不改盘。
pub fn novel_plan_health(name: &str) -> (Vec<Value>, String) {
    let plan = novel_plan(name);
    let txt = novel_outline_read(name);
    let vols = _plan_volume_lines(&txt);
    let rows = novel_plan_rows(name);
    let mut by: Vec<(i64, Vec<Value>)> = Vec::new();
    for r in &rows {
        let no = v_i64(&r["no"]);
        match by.iter_mut().find(|(k, _)| *k == no) {
            Some((_, v)) => v.push(r.clone()),
            None => by.push((no, vec![r.clone()])),
        }
    }
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .collect();
    let have = nos.iter().copied().max().unwrap_or(0);
    let mut issues: Vec<Value> = Vec::new();
    let total = if plan["total"].is_null() {
        0
    } else {
        v_i64(&plan["total"])
    };
    // 重复章号
    for (no, rs) in &by {
        if rs.len() > 1 {
            issues.push(json!({"kind": "dup_no", "where": format!("第{}章", no),
                               "text": format!("第 {} 章在计划里出现了 {} 次", no, rs.len())}));
        }
    }
    // 超总章数
    let mut sorted_nos: Vec<i64> = by.iter().map(|(k, _)| *k).collect();
    sorted_nos.sort();
    if total != 0 {
        for no in &sorted_nos {
            if *no > total {
                issues.push(json!({"kind": "over_total", "where": format!("第{}章", no),
                                   "text": format!("第 {} 章超过总章数 {}", no, total)}));
            }
        }
    }
    // 卷范围
    let mut rngs: Vec<(usize, i64, i64, String)> = Vec::new();
    for (i, ln) in vols.iter().enumerate() {
        if let Some(rg) = _vol_range(ln) {
            rngs.push((i, rg.0, rg.1, format!("第{}卷", i + 1)));
        }
    }
    for i in 0..rngs.len() {
        for j in (i + 1)..rngs.len() {
            let a = &rngs[i];
            let b = &rngs[j];
            if a.1.max(b.1) <= a.2.min(b.2) {
                issues.push(json!({"kind": "vol_overlap", "where": a.3,
                                   "text": format!("{}（第{}-{}章）和{}（第{}-{}章）范围重叠",
                                                   a.3, a.1, a.2, b.3, b.1, b.2)}));
            }
        }
    }
    for no in &sorted_nos {
        if !rngs.is_empty() && !rngs.iter().any(|(_i, a, b, _n)| *a <= *no && *no <= *b) {
            issues.push(json!({"kind": "out_vol", "where": format!("第{}章", no),
                               "text": format!("第 {} 章不在任何分卷范围里", no)}));
        }
    }
    // 缺口：每个卷里、已写之后、没行的章
    let by_nos: HashSet<i64> = by.iter().map(|(k, _)| *k).collect();
    for (_i, a, b, vn) in &rngs {
        let lo = (*a).max(have + 1);
        for no in lo..=(*b) {
            if !by_nos.contains(&no) {
                issues.push(json!({"kind": "gap", "where": vn,
                                   "text": format!("第 {} 章缺计划行（{} 第{}-{}章）", no, vn, a, b)}));
            }
        }
    }
    if total != 0 && have > total {
        issues.push(json!({"kind": "written_over", "where": "全书",
                           "text": format!("正文已写到第 {} 章，超过总章数 {}", have, total)}));
    }
    let planned_max = v_i64(&plan["planned_max"]);
    if planned_max != 0 && have > planned_max {
        issues.push(json!({"kind": "written_over_plan", "where": "全书",
                           "text": format!("正文已写到第 {} 章，计划只排到第 {} 章", have, planned_max)}));
    }
    let summary = if issues.is_empty() {
        "计划体检：没发现问题".to_string()
    } else {
        format!("计划体检：{} 个问题", issues.len())
    };
    (issues, summary)
}

/// 旧版 `novel_plan_rows`：界面「章节计划」那张表的行：已写／未写＋计划行内容＋有没有任务单。
/// 只读盘不问模型。→ [{"no","title","line","task","written","events","mood","moods","hook"}]
/// mood 是显示用的：按场编号时给「1.松 2.空」，整章弧线时给原话。
pub fn novel_plan_rows(name: &str) -> Vec<Value> {
    let p = novel_plan(name);
    let chs = novel_chapters(name);
    let _wn: Vec<i64> = chs
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .collect();
    let written: HashSet<i64> = _wn.iter().copied().collect();
    let mut rows: Vec<Value> = Vec::new();
    let mut seen: HashSet<i64> = HashSet::new();
    let plan_txt = v_str(&p["plan"]).to_string();
    let re_line = Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章\s*(.*)$").unwrap();
    for ln in plan_txt.split('\n') {
        let Some(m) = re_line.captures(ln) else {
            continue;
        };
        let no: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if seen.contains(&no) {
            continue;
        }
        seen.insert(no);
        let t = novel_task_parse(ln);
        let moods: Vec<String> = t.as_ref().map(|t| arr_str(&t["moods"])).unwrap_or_default();
        let show = {
            let arc = t
                .as_ref()
                .map(|t| v_str(&t["mood"]).to_string())
                .unwrap_or_default();
            if !arc.is_empty() {
                arc
            } else {
                moods
                    .iter()
                    .enumerate()
                    .filter(|(_i, x)| !x.is_empty())
                    .map(|(i, x)| format!("{}.{}", i + 1, x))
                    .collect::<Vec<_>>()
                    .join(" ")
            }
        };
        let rest = m
            .get(2)
            .map(|x| x.as_str().trim().to_string())
            .unwrap_or_default();
        let title = match &t {
            Some(t) => v_str(&t["title"]).to_string(),
            None => {
                let first = rest
                    .split(|c| c == '：' || c == ':')
                    .next()
                    .unwrap_or("")
                    .to_string();
                head_chars(&first, PLAN_TITLE_MAX).trim().to_string()
            }
        };
        rows.push(json!({
            "no": no,
            "line": ln,
            "task": t.is_some(),
            "written": written.contains(&no),
            "title": title,
            "events": t.as_ref().map(|t| arr_str(&t["events"])).unwrap_or_default(),
            "mood": show,
            "moods": moods,
            "hook": t.as_ref().map(|t| v_str(&t["hook"]).to_string()).unwrap_or_default()
        }));
    }
    rows.sort_by_key(|r| v_i64(&r["no"]));
    rows
}

/// 旧版 `novel_task_block`：任务单 → 给模型看的**分场**说明块（2026-11-04 他问"每章的情感表达怎么拆开"）。
/// → 一块文字（含末尾换行）；不是任务单给空串。
pub fn novel_task_block(t: &Value) -> String {
    if t.is_null() || !t.is_object() {
        return String::new();
    }
    let moods = arr_str(&t["moods"]);
    let events = arr_str(&t["events"]);
    let mut rows: Vec<String> = Vec::new();
    for (i, e) in events.iter().enumerate() {
        let idx = i;
        let mood = moods.get(idx).cloned().unwrap_or_default();
        rows.push(format!(
            "第{}场 {}{}",
            i + 1,
            e,
            if !mood.is_empty() {
                format!("——这一场人物情绪变化「{}」", mood)
            } else {
                String::new()
            }
        ));
    }
    if rows.is_empty() {
        return String::new();
    }
    let mut out: Vec<String> = Vec::new();
    out.push(format!(
        "大纲里这一章的计划（{}{}）：",
        format!("第{}章 ", v_i64(&t["no"])),
        v_str(&t["title"])
    ));
    out.extend(rows);
    if !v_str(&t["mood"]).is_empty() && !moods.iter().any(|m| !m.is_empty()) {
        out.push(format!(
            "整章的情绪：{}（第一场是这个样子，往最后一场走过去）",
            v_str(&t["mood"])
        ));
    }
    if !v_str(&t["hook"]).is_empty() {
        out.push(format!("结尾钩子：{}", v_str(&t["hook"])));
    }
    out.push("演法：上面每场标的人物情绪变化（人物：起→终），要在**那一场的**动作、对话、身体反应、看见的东西里按人物演出从起始到结束的变化；不许用「她很失落」「心里一沉」这种旁白报情绪，不许提前演后面那场的变化，也不许把几场的变化挤在一句里说完。".to_string());
    format!("{}\n", out.join("\n"))
}

/// 旧版 `novel_plan_hint`：给模型看的"这一章要发生什么"。**只给那一行，不给整份大纲**。
pub fn novel_plan_hint(name: &str, n: i64, plan: Option<&Value>) -> String {
    let p: Value = match plan {
        Some(v) if v.is_object() && !v.as_object().map(|o| o.is_empty()).unwrap_or(true) => {
            v.clone()
        }
        _ => novel_plan(name),
    };
    let line = novel_outline_line(v_str(&p["plan"]), n as u64);
    if !line.is_empty() {
        let blk = novel_task_block(&novel_task_parse(&line).unwrap_or(Value::Null));
        return if !blk.is_empty() {
            blk
        } else {
            format!("大纲里这一章的计划：{}\n", line)
        };
    }
    let search_txt = v_str(&p["search_txt"]).to_string();
    if !search_txt.is_empty() {
        // 老书的大纲没有分段，或者这一章已经写完了（写完的账记在【已写章节】里）：
        // 那就把它记的那一行给模型，措辞得跟"计划"分开，不然模型以为还要再写一遍
        let re = Regex::new(&format!(r"(?m)^.*第\s*{}\s*章.*$", n)).unwrap();
        if let Some(m) = re.find(&search_txt) {
            return format!("大纲里这一章记的是：{}\n", m.as_str().trim());
        }
    }
    let total = if p["total"].is_null() {
        0
    } else {
        v_i64(&p["total"])
    };
    if total == 0 {
        return String::new();
    }
    let mut vol = String::new();
    let re_range = Regex::new(r"第\s*(\d+)\s*[-~—到至]\s*(\d+)\s*章").unwrap();
    for ln in v_str(&p["txt"]).split('\n') {
        if let Some(mm) = re_range.captures(ln) {
            let lo: i64 = mm.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
            let hi: i64 = mm.get(2).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
            if lo <= n && n <= hi {
                vol = head_chars(ln.trim(), VOL_LINE_MAX);
                break;
            }
        }
    }
    let planned_max = v_i64(&p["planned_max"]);
    format!(
        "大纲只排到第 {} 章，还没细排到这一章。全书计划里管着这一章的是这一段：\n{}\n按这一段往下推，别开新支线，写完这一章离结局还剩 {} 章。\n",
        planned_max,
        if vol.is_empty() {
            "（【全书计划】里没写分卷，按结局那段收着推）"
        } else {
            &vol
        },
        (total - n).max(0)
    )
}

/// 旧版 `_CHAP_LINE`：只认阿拉伯数字开头、且整行以「第N章」起头的行。
fn chap_line_re() -> &'static Regex {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\s*[-*·、]?\s*第\s*(\d+)\s*章").unwrap())
}

/// 旧版 `_chap_lines`：从一段文字里挑出「第N章 …」的行，返回 [(章号, 洗过的原文行)]。
pub fn _chap_lines(block: &str) -> Vec<(i64, String)> {
    let mut out: Vec<(i64, String)> = Vec::new();
    for ln in block.split('\n') {
        if let Some(m) = chap_line_re().captures(ln) {
            let no: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
            out.push((no, lstrip_chap(ln.trim()).trim().to_string()));
        }
    }
    out
}

/// 旧版 `_plan_dedupe`：【章节计划】按章号去重＋升序。同一个章号出现多次时留最后一次（最近排的更准）。
pub fn _plan_dedupe(body: &str) -> String {
    let rows = _chap_lines(body);
    if rows.is_empty() {
        return body.trim_matches('\n').to_string();
    }
    let notes: Vec<String> = body
        .split('\n')
        .filter(|ln| !ln.trim().is_empty() && !chap_line_re().is_match(ln))
        .map(|ln| ln.trim_end().to_string())
        .collect();
    let mut best: BTreeMap<i64, String> = BTreeMap::new();
    for (no, ln) in rows {
        best.insert(no, ln);
    }
    let mut all: Vec<String> = notes;
    for (_k, v) in best {
        all.push(v);
    }
    all.join("\n").trim_matches('\n').to_string()
}

/// 旧版 `_outline_cut`：把 大纲.md 里【key】这一段（含标题）抠出来；没有就返回空串。
pub fn _outline_cut(txt: &str, key: &str) -> String {
    let pat = format!(r"(?m)^【{}】\s*$", regex::escape(key));
    let re = Regex::new(&pat).unwrap();
    let Some(m) = re.find(txt) else {
        return String::new();
    };
    let rest = &txt[m.end()..];
    let cut = Regex::new(r"(?m)^【")
        .unwrap()
        .find(rest)
        .map(|x| x.start())
        .unwrap_or(rest.len());
    let body = &rest[..cut];
    format!("【{}】\n{}", key, body.trim_matches('\n'))
        .trim()
        .to_string()
}

/// 旧版 `novel_outline_set` / `outline_splice` 用的：把 `keys` 里那几段（含标题）从文字里整段删掉。
fn strip_sections(txt: &str, keys: &[&str]) -> String {
    let mut kept: Vec<&str> = Vec::new();
    let mut skipping = false;
    for line in txt.split('\n') {
        let starts_any = keys.iter().any(|k| line.starts_with(&format!("【{}】", k)));
        let starts_bracket = line.starts_with('【');
        if starts_any {
            skipping = true;
        } else if skipping && starts_bracket {
            skipping = false;
        }
        if !skipping {
            kept.push(line);
        }
    }
    kept.join("\n")
}

/// 旧版 `_outline_reorder`：大纲里的段落按固定顺序摆：说明 → 全书计划 → 章节计划 → 已写章节 → 原书目录。
pub fn _outline_reorder(txt: &str) -> String {
    let mut segs: BTreeMap<&str, String> = BTreeMap::new();
    for k in OUTLINE_ORDER.iter() {
        let s = _outline_cut(txt, k);
        let v = if s.is_empty() {
            String::new()
        } else {
            let pat = format!(r"(?m)^【{}】\s*\n?", regex::escape(k));
            Regex::new(&pat)
                .unwrap()
                .replace(&s, "")
                .trim_matches('\n')
                .to_string()
        };
        segs.insert(k, v);
    }
    let moved = _chap_lines(segs.get("全书计划").map(|s| s.as_str()).unwrap_or(""));
    if !moved.is_empty() {
        let kept: Vec<String> = segs
            .get("全书计划")
            .map(|s| s.as_str())
            .unwrap_or("")
            .split('\n')
            .filter(|ln| !chap_line_re().is_match(ln))
            .map(|ln| ln.to_string())
            .collect();
        let new_full = kept.join("\n").trim_matches('\n').to_string();
        segs.insert("全书计划", new_full);
        let cur = segs.get("章节计划").cloned().unwrap_or_default();
        let prefix = if !cur.trim().is_empty() {
            format!("{}\n", cur)
        } else {
            String::new()
        };
        let joined = moved
            .iter()
            .map(|(_no, ln)| ln.clone())
            .collect::<Vec<_>>()
            .join("\n");
        segs.insert("章节计划", format!("{}{}", prefix, joined));
    }
    let ch_cur = segs.get("章节计划").cloned().unwrap_or_default();
    if !ch_cur.trim().is_empty() {
        let deduped = _plan_dedupe(&ch_cur);
        segs.insert("章节计划", deduped);
    }
    let rest0 = strip_sections(txt, &OUTLINE_ORDER);
    let rest = Regex::new(r"(?m)^# 大纲\s*")
        .unwrap()
        .replace(&rest0, "")
        .trim_matches('\n')
        .to_string();
    let mut blocks: Vec<String> = Vec::new();
    for k in OUTLINE_ORDER.iter() {
        let s = segs.get(k).cloned().unwrap_or_default();
        if !s.trim().is_empty() {
            blocks.push(format!("【{}】\n{}", k, s));
        }
    }
    let mut all: Vec<String> = Vec::new();
    if !rest.is_empty() && !rest.trim().is_empty() {
        all.push(rest);
    }
    for b in blocks {
        if !b.is_empty() && !b.trim().is_empty() {
            all.push(b);
        }
    }
    all.join("\n\n")
}

/// 旧版 `outline_free`：大纲里"给作者改"的那两段（含标题）。
pub fn outline_free(txt: &str) -> String {
    OUTLINE_FREE
        .iter()
        .map(|k| _outline_cut(txt, k))
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// 旧版 `outline_splice`：把模型交回来的那两段拼回原大纲：锁着的两段一律用原来的字节，
/// 模型要是多嘴把它们又写了一遍，先删掉再拼回去。
pub fn outline_splice(new_free: &str, old: &str) -> String {
    let mut txt = strip_sections(new_free.trim(), &OUTLINE_LOCKED)
        .trim_matches('\n')
        .to_string();
    for k in OUTLINE_LOCKED.iter() {
        let s = _outline_cut(old, k);
        if !s.trim().is_empty() {
            if !txt.trim().is_empty() {
                txt.push_str("\n\n");
            }
            txt.push_str(&s);
        }
    }
    let txt = _outline_reorder(&txt);
    // _outline_reorder 会把「# 大纲」这一行吃掉，这里补回来：这张卡的第一行一直是它
    if txt.starts_with("# 大纲") {
        txt
    } else {
        format!("# 大纲\n\n{}", txt)
    }
}

/// 旧版 `outline_total`：【全书计划】里那个总章数；没写就返回 0。写下一章要靠它算还剩几章。
pub fn outline_total(txt: &str) -> i64 {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"总章数[：:]\s*(\d{1,4})").unwrap());
    re.captures(txt)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<i64>().ok())
        .unwrap_or(0)
}

/// 旧版 `outline_check`：大纲只改【全书计划】【章节计划】这两段时的额外检查。返回原因串，空串＝通过。
pub fn outline_check(oldf: &str, new: &str, note: &str) -> String {
    if outline_total(oldf) != 0 && outline_total(new) == 0 {
        return "把【全书计划】里的「总章数：N」弄丢了（写下一章要靠它算还剩几章、什么时候收尾）"
            .to_string();
    }
    let body = |t: &str| -> String {
        Regex::new(r"(?m)^【章节计划】\s*")
            .unwrap()
            .replace(&_outline_cut(t, "章节计划"), "")
            .trim()
            .to_string()
    };
    let nil = |s: &str| -> bool {
        if s.is_empty() {
            return true;
        }
        matches!(
            s.trim_matches(|c| "（）() 　".contains(c)),
            "暂无" | "无" | "待定" | "待补"
        )
    };
    let was = body(oldf);
    let now = body(new);
    if nil(&now) && (Regex::new(r"章节计划").unwrap().is_match(note) || !nil(&was)) {
        return format!(
            "没给你排出【章节计划】——交回来的这一段还是「{}」",
            if now.is_empty() {
                "空的".to_string()
            } else {
                now.clone()
            }
        );
    }
    String::new()
}

// ---------------------------------------------------------------- 大纲 / 章节计划 分文件存储（CHG-005）

fn _plan_body_text(t: &str) -> String {
    let mut seen_head = false;
    let mut out: Vec<&str> = Vec::new();
    for l in t.lines() {
        if !seen_head && l.trim_start().starts_with("# 章节计划") {
            seen_head = true;
            continue;
        }
        out.push(l);
    }
    out.join("\n").trim().to_string()
}

/// 把合并文本拆成（大纲正文, 计划三节）：章节计划/已写章节/原书目录 进计划份，其余（含前言、全书计划）留大纲份。
pub fn novel_outline_split_txt(txt: &str) -> (String, String) {
    let re = Regex::new(r"(?m)^【[^】\n]+】").unwrap();
    let marks: Vec<usize> = re.find_iter(txt).map(|m| m.start()).collect();
    let mut outline = String::new();
    let mut plan: Vec<String> = Vec::new();
    let head_end = marks.first().copied().unwrap_or(txt.len());
    outline.push_str(txt[..head_end].trim_end());
    for i in 0..marks.len() {
        let a = marks[i];
        let b = if i + 1 < marks.len() {
            marks[i + 1]
        } else {
            txt.len()
        };
        let seg = txt[a..b].trim_end();
        let head = seg.lines().next().unwrap_or("");
        let is_plan = head.starts_with("【章节计划")
            || head.starts_with("【已写章节")
            || head.starts_with("【原书目录");
        if is_plan {
            plan.push(seg.to_string());
        } else {
            if !outline.trim().is_empty() {
                outline.push_str("\n\n");
            }
            outline.push_str(seg);
        }
    }
    (outline.trim_end().to_string(), plan.join("\n\n"))
}

pub fn novel_outline_join_txt(outline: &str, plan: &str) -> String {
    let o = outline.trim_end();
    let p = plan.trim();
    match (o.is_empty(), p.is_empty()) {
        (true, true) => String::new(),
        (true, false) => format!("{}\n", p),
        (false, true) => format!("{}\n", o),
        (false, false) => format!("{}\n\n{}\n", o, p),
    }
}

/// 读合并后的虚拟大纲文本（大纲.md + 章节计划.md）；旧书只有一个 大纲.md（混着章节计划等段）时
/// 自动拆成两个文件，原文件先留底到 回收站/修改前/记忆卡/大纲.拆分前.<ts>.md。
pub fn novel_outline_read_at(d: &std::path::Path) -> String {
    let op = d.join("大纲.md");
    let pp = d.join("章节计划.md");
    let otxt = _read(&op);
    let ptxt = _read(&pp);
    let pbody = _plan_body_text(&ptxt);
    if !pbody.is_empty() {
        return novel_outline_join_txt(&otxt, &pbody);
    }
    if otxt.trim().is_empty() {
        return otxt;
    }
    let (o, p) = novel_outline_split_txt(&otxt);
    if !p.is_empty() {
        let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
        let _ = std::fs::create_dir_all(&bak_dir);
        let ts = stamp_short();
        let _ = _write(
            &bak_dir.join(format!("大纲.拆分前.{}.md", ts)),
            &format!("{}\n", otxt),
        );
        let _ = _write(&op, &format!("{}\n", o.trim_end()));
        let _ = _write(&pp, &format!("# 章节计划\n\n{}\n", p.trim()));
        return novel_outline_join_txt(&o, &p);
    }
    otxt
}

pub fn novel_outline_read(name: &str) -> String {
    novel_outline_read_at(&_novel_dir(name))
}

/// 把合并文本拆回两个文件：大纲.md（大纲正文）＋ 章节计划.md（`# 章节计划` + 计划三节）。
pub fn novel_outline_write_at(d: &std::path::Path, txt: &str) -> Result<(), String> {
    let (o, p) = novel_outline_split_txt(txt);
    _write(&d.join("大纲.md"), &format!("{}\n", o.trim_end()))?;
    let plan_txt = if p.trim().is_empty() {
        "# 章节计划\n".to_string()
    } else {
        format!("# 章节计划\n\n{}\n", p.trim())
    };
    _write(&d.join("章节计划.md"), &plan_txt)?;
    Ok(())
}

pub fn novel_outline_write(name: &str, txt: &str) -> Result<(), String> {
    novel_outline_write_at(&_novel_dir(name), txt)
}

/// 作者手动整段写/改【章节计划】。返回 (ok, msg)。
pub fn novel_plan_set_text_at(d: &std::path::Path, text: &str) -> (bool, String) {
    let txt = novel_outline_read_at(d);
    let body = text.trim_matches('\n').trim_end();
    let new_sec = if body.trim().is_empty() {
        "【章节计划】".to_string()
    } else {
        format!("【章节计划】\n{}", body)
    };
    let old = _outline_cut(&txt, "章节计划");
    let new_txt = if !old.is_empty() {
        txt.replacen(&old, &new_sec, 1)
    } else {
        let before = _outline_cut(&txt, "已写章节");
        if !before.is_empty() {
            txt.replacen(&before, &format!("{}\n\n{}", new_sec, before), 1)
        } else if txt.trim().is_empty() {
            format!("# 大纲\n\n{}\n", new_sec)
        } else {
            format!("{}\n\n{}\n", txt.trim_end(), new_sec)
        }
    };
    let ts = stamp_short();
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let _ = _write(&bak_dir.join(format!("章节计划.{}.md", ts)), &txt);
    match novel_outline_write_at(d, &new_txt) {
        Ok(_) => (true, "章节计划已保存".to_string()),
        Err(e) => (false, e),
    }
}

pub fn novel_plan_set_text(name: &str, text: &str) -> (bool, String) {
    novel_plan_set_text_at(&_novel_dir(name), text)
}

/// 表单保存【全书计划】：整段替换为 总章数/结局/分卷（卷行规范为「第N卷（第A-B章）：内容」）。写前留底。
pub fn novel_plan_full_save_at(
    d: &std::path::Path,
    total: u64,
    ending: &str,
    vols: &[(u64, u64, String)],
) -> (bool, String) {
    if total == 0 {
        return (false, "计划结束章节数（总章数）必须是正整数".to_string());
    }
    let mut plan = format!("总章数：{}\n", total);
    plan.push_str(&format!("结局：{}\n", ending.trim()));
    if !vols.is_empty() {
        plan.push_str("分卷：\n");
        for (i, (a, b, c)) in vols.iter().enumerate() {
            let content = c.trim();
            let content = if content.is_empty() {
                "（待补）"
            } else {
                content
            };
            plan.push_str(&format!("第{}卷（第{}-{}章）：{}\n", i + 1, a, b, content));
        }
    }
    let txt = novel_outline_read_at(d);
    let new_sec = format!("【全书计划】\n{}", plan.trim_end());
    let old = _outline_cut(&txt, "全书计划");
    let new_txt = if !old.is_empty() {
        txt.replacen(&old, &new_sec, 1)
    } else {
        let before = _outline_cut(&txt, "章节计划");
        if !before.is_empty() {
            txt.replacen(&before, &format!("{}\n\n{}", new_sec, before), 1)
        } else if txt.trim().is_empty() {
            format!("# 大纲\n\n{}\n", new_sec)
        } else {
            format!("{}\n\n{}\n", txt.trim_end(), new_sec)
        }
    };
    let ts = stamp_short();
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let _ = _write(&bak_dir.join(format!("大纲.{}.md", ts)), &txt);
    match novel_outline_write_at(d, &new_txt) {
        Ok(_) => (
            true,
            format!(
                "全书计划已保存（总章数 {}，{} 卷）；可点「细化章节计划…」让模型按它排后续章节计划",
                total,
                vols.len()
            ),
        ),
        Err(e) => (false, e),
    }
}

pub fn novel_plan_full_save(
    name: &str,
    total: u64,
    ending: &str,
    vols: &[(u64, u64, String)],
) -> (bool, String) {
    novel_plan_full_save_at(&_novel_dir(name), total, ending, vols)
}

/// 旧版 `novel_outline_set`：重写 大纲.md：全书计划整块替换，章节计划往后追加，已写章节原样留着。
/// 旧文件里没有的段落就新建，顺序固定成 全书计划 → 章节计划 → 已写章节 → 原书目录。
pub fn novel_outline_set(
    name: &str,
    plan_block: Option<&str>,
    extra_chapters: Option<&str>,
) -> PathBuf {
    let p = _novel_dir(name).join("大纲.md");
    let old = novel_outline_read(name);
    let mut txt = old.clone();
    let plan_block = plan_block.filter(|s| !s.is_empty());
    let extra_chapters = extra_chapters.filter(|s| !s.is_empty());
    if let Some(pb) = plan_block {
        let stripped = strip_sections(&txt, &["全书计划"]);
        let stripped = Regex::new(r"(?m)^# 大纲\s*")
            .unwrap()
            .replace(&stripped, "")
            .trim_matches('\n')
            .to_string();
        txt = format!("# 大纲\n\n【全书计划】\n{}\n\n{}", pb.trim(), stripped);
    }
    if let Some(ec) = extra_chapters {
        let cur = _outline_cut(&txt, "章节计划");
        let body = Regex::new(r"(?m)^【章节计划】\s*")
            .unwrap()
            .replace(&cur, "")
            .trim_matches('\n')
            .to_string();
        let merged = format!(
            "{}{}",
            if !body.is_empty() {
                format!("{}\n", body)
            } else {
                String::new()
            },
            ec.trim()
        );
        let stripped = strip_sections(&txt, &["章节计划"]);
        let stripped = stripped.trim_matches('\n').to_string();
        txt = format!("{}\n\n【章节计划】\n{}", stripped, merged);
    }
    let body = _outline_reorder(&txt);
    if (plan_block.is_some() || extra_chapters.is_some())
        && !old.is_empty()
        && body.trim() != old.trim()
    {
        // 排错了能拿 .bak 还原
        let _ = _write(&PathBuf::from(format!("{}.bak", p.display())), &old);
    }
    let _ = novel_outline_write(name, &format!("# 大纲\n\n{}\n", body));
    p
}

/// 去掉【章节计划】里超过全书总章数的超界行（返回清掉的条数）；防止细化章节计划写穿总章数出现第二个结局。
pub fn novel_plan_trim_after_total(name: &str, total: u64) -> usize {
    let txt = novel_outline_read(name);
    let cur = _outline_cut(&txt, "章节计划");
    let body = Regex::new(r"(?m)^【章节计划】\s*")
        .unwrap()
        .replace(&cur, "")
        .trim_matches('\n')
        .to_string();
    let re_no = Regex::new(r"^\s*第\s*(\d+)\s*章").unwrap();
    let mut kept: Vec<String> = Vec::new();
    let mut removed = 0usize;
    for ln in body.lines() {
        let t = ln.trim();
        if t.is_empty() {
            continue;
        }
        if let Some(c) = re_no.captures(t) {
            if let Ok(no) = c[1].parse::<u64>() {
                if no > total {
                    removed += 1;
                    continue;
                }
            }
        }
        kept.push(ln.to_string());
    }
    if removed == 0 {
        return 0;
    }
    let txt2 = strip_sections(&txt, &["章节计划"]);
    let final_txt = format!(
        "# 大纲\n\n{}\n",
        _outline_reorder(&format!("{}\n\n【章节计划】\n{}", txt2, kept.join("\n")))
    );
    let _ = novel_outline_write(name, &final_txt);
    removed
}

/// 旧版 `novel_outline_mark_written`：写完一章就往【已写章节】里追加一行：第N章 章名：一句话内容。
pub fn novel_outline_mark_written(name: &str, n: i64, title: &str, oneline: &str) {
    let txt = novel_outline_read(name);
    let line0 = format!(
        "第{}章 {}：{}",
        n,
        title,
        oneline.trim().trim_end_matches('。')
    );
    let line = Regex::new(r"\s{2,}")
        .unwrap()
        .replace_all(&line0, " ")
        .trim()
        .to_string();
    let cur = _outline_cut(&txt, "已写章节");
    let body: String = if !cur.is_empty() {
        let mut body = Regex::new(r"(?m)^【已写章节】\s*")
            .unwrap()
            .replace(&cur, "")
            .trim_matches('\n')
            .to_string();
        let re_has = Regex::new(&format!(r"(?m)^第\s*{}\s*章", n)).unwrap();
        if re_has.is_match(&body) {
            // 重写过的章不追加第二行
            let re_ln = Regex::new(&format!(r"(?m)^第\s*{}\s*章.*$", n)).unwrap();
            body = re_ln.replace_all(&body, line.as_str()).into_owned();
        } else {
            body.push('\n');
            body.push_str(&line);
        }
        body
    } else {
        line.clone()
    };
    let txt2 = strip_sections(&txt, &["已写章节"]);
    let final_txt = format!(
        "# 大纲\n\n{}\n",
        _outline_reorder(&format!("{}\n\n【已写章节】\n{}", txt2, body))
    );
    let _ = novel_outline_write(name, &final_txt);
}

/// 旧版 `novel_plan_clean`：把模型给的全书计划洗一遍。
pub fn novel_plan_clean(block: &str, chapters: &str, floor_no: u64) -> Value {
    let block = block;
    let total: Option<i64> = {
        let m = Regex::new(r"总章数[:：]\s*(\d+)").unwrap().captures(block);
        match m {
            Some(c) => {
                let v: i64 = c.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
                if v > floor_no as i64 { Some(v) } else { None }
            }
            None => None,
        }
    };
    let e: Option<String> = Regex::new(r"(?m)^\s*结局[:：]\s*(.+)$")
        .unwrap()
        .captures(block)
        .and_then(|c| c.get(1))
        .map(|m| m.as_str().trim().to_string());
    let mut vols: Vec<String> = Vec::new();
    if let Some(m) = Regex::new(r"(?m)^\s*分卷[:：]?\s*").unwrap().find(block) {
        let rest_full = &block[m.end()..];
        let rest = rest_full.trim_start();
        let re_end = Regex::new(r"(?m)^\s*(总章数|结局)[:：]").unwrap();
        let cut = re_end.find(rest).map(|x| x.start()).unwrap_or(rest.len());
        let seg = &rest[..cut];
        let re_vol = Regex::new(r"第\s*\d+\s*[-~—到至]\s*\d+\s*章").unwrap();
        for ln in seg.split('\n') {
            if re_vol.is_match(ln) {
                vols.push(ln.trim().to_string());
            }
        }
    }
    let mut lines: Vec<String> = Vec::new();
    for ln in chapters.split('\n') {
        let ln = ln
            .trim()
            .trim_start_matches(['-', '*', '·', '、', '：', ':', ' ']);
        if chap_no(ln).is_some() {
            lines.push(ln.to_string());
        }
    }
    let mut rebuilt: Vec<String> = Vec::new();
    if let Some(t) = total {
        rebuilt.push(format!("总章数：{}", t));
    }
    if let Some(e) = &e {
        rebuilt.push(format!("结局：{}", e));
    }
    if !vols.is_empty() {
        rebuilt.push("分卷：".to_string());
        rebuilt.extend(vols);
    }
    let planned_max: i64 = lines.iter().filter_map(|l| chap_no(l)).max().unwrap_or(0);
    json!({
        "total": total,
        "block": rebuilt.join("\n"),
        "lines": lines,
        "planned_max": planned_max
    })
}

/// 旧版 `_audit_grams`：按二字词组算命中率——真编出来的名字一个词组都对不上。
pub fn _audit_grams(s: &str) -> HashSet<String> {
    let t = _style_norm(s);
    let ch: Vec<char> = t.chars().collect();
    let mut out: HashSet<String> = HashSet::new();
    if ch.len() > 1 {
        for i in 0..ch.len() - 1 {
            out.insert(ch[i..i + 2].iter().collect::<String>());
        }
    }
    out
}

/// 旧版 `novel_plan_audit`：【章节计划】里凡是章号已经有正文（或素材）的行，章名必须在这本书里找得到出处。
pub fn novel_plan_audit(name: &str, plan: Option<&str>) -> Vec<String> {
    let plan_txt: Option<String> = match plan {
        Some(s) => Some(s.to_string()),
        None => Some(v_str(&novel_plan(name)["plan"]).to_string()),
    };
    let chs = novel_chapters(name);
    let mat = _audit_grams(&_read(&_novel_dir(name).join(MATERIAL_FILE)));
    // 工具照计划写的章（novel.json history 里有账）章名对不上多半是模型换了说法，
    // 不是编出来的目录——静音；导入／人手放进去的原文章（history 没有）照旧核。
    let hist: HashSet<i64> = novel_meta(name)
        .get("history")
        .and_then(|h| h.as_array().cloned())
        .map(|arr| {
            arr.iter()
                .filter(|h| h.is_object())
                .filter_map(|h| h.get("no").map(v_i64))
                .collect()
        })
        .unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    let re = Regex::new(r"^[\-*·、\s]*第\s*(\d+)\s*章").unwrap();
    for ln in plan_txt.unwrap_or_default().split('\n') {
        let trimmed = ln.trim();
        let Some(m) = re.captures(trimmed) else {
            continue;
        };
        let no: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if no <= 0 || no > chs.len() as i64 {
            continue; // 这一章还没写，允许是新剧情
        }
        if hist.contains(&no) {
            continue; // 工具照计划写的，章名静音
        }
        let m0 = m.get(0).unwrap();
        let end_chars = trimmed[..m0.end()].chars().count();
        let rest: String = trimmed.chars().skip(end_chars).collect();
        let rest = rest.trim_start_matches(|c| " ：:·—-".contains(c));
        let t = novel_task_parse(ln);
        let nm: String = match &t {
            Some(t) => v_str(&t["title"]).trim().to_string(),
            None => rest
                .split(|c| c == '：' || c == ':')
                .next()
                .unwrap_or("")
                .trim()
                .to_string(),
        };
        let g = _audit_grams(&nm);
        if nm.chars().count() < 4 || g.is_empty() {
            continue;
        }
        let own_raw = _read(&chs[(no - 1) as usize]);
        // 先去首行标题再归一化：_style_norm 把换行也吃掉，顺序反了整章会被当成标题丢掉
        let own_body: String = match own_raw.split_once('\n') {
            Some((_head, tail)) => tail.to_string(),
            None => String::new(),
        };
        let own = _audit_grams(&own_body);
        let mut pool: HashSet<String> = own;
        pool.extend(mat.iter().cloned());
        let hit = g.intersection(&pool).count();
        if hit as f64 >= g.len() as f64 * PLAN_AUDIT_COVER {
            continue;
        }
        out.push(format!(
            "第{}章：{}（章名 {} 个词组只有 {} 个在正文或素材里找得到）",
            no,
            head_chars(&nm, 24),
            g.len(),
            hit
        ));
        if out.len() >= PLAN_AUDIT_MAX {
            break;
        }
    }
    out
}

#[cfg(test)]
mod outline_split_tests {
    use super::*;

    const LEGACY: &str = "# 大纲\n\n【全书计划】\n总章数：45\n结局：收束\n分卷：第一卷（第1-20章）：开局\n\n【章节计划】\n第16章 章名｜事件：1.甲 2.乙｜情绪：1.起 2.落｜钩子：悬\n\n【已写章节】\n第1章 开始：事情发生了。\n\n【原书目录】\n第1章：开始\n";

    #[test]
    fn split_puts_plan_sections_in_plan_file() {
        let (o, p) = novel_outline_split_txt(LEGACY);
        assert!(o.contains("【全书计划】"));
        assert!(!o.contains("【章节计划】"));
        assert!(!o.contains("【已写章节】"));
        assert!(!o.contains("【原书目录】"));
        assert!(p.contains("【章节计划】"));
        assert!(p.contains("【已写章节】"));
        assert!(p.contains("【原书目录】"));
        assert!(!p.contains("【全书计划】"));
    }

    #[test]
    fn join_roundtrip_keeps_all_sections() {
        let (o, p) = novel_outline_split_txt(LEGACY);
        let merged = novel_outline_join_txt(&o, &p);
        for key in [
            "【全书计划】",
            "【章节计划】",
            "【已写章节】",
            "【原书目录】",
        ] {
            assert!(merged.contains(key), "missing {key}");
        }
        let (o2, p2) = novel_outline_split_txt(&merged);
        assert_eq!(o2, o);
        assert_eq!(p2, p);
    }

    #[test]
    fn read_at_migrates_legacy_and_backs_up() {
        let d = std::env::temp_dir().join(format!("sb-outline-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("大纲.md"), LEGACY).unwrap();
        let merged = novel_outline_read_at(&d);
        assert!(merged.contains("【章节计划】") && merged.contains("【全书计划】"));
        let o = std::fs::read_to_string(d.join("大纲.md")).unwrap();
        let p = std::fs::read_to_string(d.join("章节计划.md")).unwrap();
        assert!(!o.contains("【章节计划】"));
        assert!(p.contains("【章节计划】") && p.contains("【已写章节】"));
        assert!(p.starts_with("# 章节计划"));
        let baks: Vec<_> = std::fs::read_dir(d.join("回收站/修改前/记忆卡"))
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().starts_with("大纲.拆分前."))
            .collect();
        assert_eq!(baks.len(), 1);
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod plan_text_tests {
    use super::*;

    #[test]
    fn plan_set_text_replaces_and_preserves_other_sections() {
        let d = std::env::temp_dir().join(format!("sb-plan-text-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let combined = "# 大纲\n\n【全书计划】\n总章数：20\n结局：收束\n\n【章节计划】\n第1章 旧｜事件：1.旧｜情绪：1.平｜钩子：无\n\n【已写章节】\n第1章 旧：摘要。\n";
        novel_outline_write_at(&d, combined).unwrap();
        let (ok, _) = novel_plan_set_text_at(
            &d,
            "第2章 新章｜事件：1.甲 2.乙｜情绪：1.起 2.落｜钩子：悬\n第3章 续｜事件：1.丙｜情绪：1.平｜钩子：无",
        );
        assert!(ok);
        let merged = novel_outline_read_at(&d);
        assert!(merged.contains("第2章 新章"));
        assert!(merged.contains("第3章 续"));
        assert!(!merged.contains("第1章 旧｜"));
        assert!(merged.contains("【全书计划】") && merged.contains("总章数：20"));
        assert!(merged.contains("【已写章节】") && merged.contains("第1章 旧：摘要"));
        let _ = std::fs::remove_dir_all(&d);
    }
}

#[cfg(test)]
mod plan_full_tests {
    use super::*;

    #[test]
    fn full_save_replaces_plan_and_keeps_plan_file() {
        let d = std::env::temp_dir().join(format!("sb-plan-full-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let combined = "# 大纲\n\n【全书计划】\n总章数：20\n结局：旧\n分卷：\n第1卷（第1-20章）：旧卷\n\n【章节计划】\n第1章 旧｜事件：1.旧｜情绪：1.平｜钩子：无\n\n【已写章节】\n第1章 旧：摘要。\n";
        novel_outline_write_at(&d, combined).unwrap();
        let vols = vec![(16, 30, "第一卷内容".to_string()), (31, 45, "".to_string())];
        let (ok, _) = novel_plan_full_save_at(&d, 45, "收束", &vols);
        assert!(ok);
        let merged = novel_outline_read_at(&d);
        assert!(merged.contains("总章数：45"));
        assert!(merged.contains("结局：收束"));
        assert!(merged.contains("第1卷（第16-30章）：第一卷内容"));
        assert!(merged.contains("第2卷（第31-45章）：（待补）"));
        assert!(!merged.contains("旧卷"));
        assert!(merged.contains("【章节计划】") && merged.contains("第1章 旧｜"));
        assert!(merged.contains("【已写章节】") && merged.contains("第1章 旧：摘要"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn full_save_rejects_zero_total() {
        let d = std::env::temp_dir().join(format!("sb-plan-full-zero-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        let (ok, _) = novel_plan_full_save_at(&d, 0, "", &[]);
        assert!(!ok);
        let _ = std::fs::remove_dir_all(&d);
    }
}
