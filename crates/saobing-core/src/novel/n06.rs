//! 旧版 llama-console.py 6674–8026 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

// ---------------------------------------------------------------- 本片常量（旧版 6674–7423 段）

/// 旧版 `NOVEL_PREWRITE`：动笔前快照目录。
pub const NOVEL_PREWRITE: &str = ".写前";

/// 旧版 `NOVEL_CH_HEAD`：章回体章标题（`re.M | re.I`）。
pub const NOVEL_CH_HEAD: &str = r"(?im)^[ \t　]*(?:第\s*[0-9零一二三四五六七八九十百千两]+\s*[章节回卷篇]|序章|序言|楔子|引子|尾声|终章|后记|番外|Chapter\s+\d+)[^\n]{0,40}$";

/// 旧版 `NOVEL_HEAD_MIN`：命中少于 3 处不像章标题，当成巧合。
pub const NOVEL_HEAD_MIN: usize = 3;

/// 旧版 `NOVEL_SUM_BATCH_CHARS`：一批喂给模型的原文字数上限。
pub const NOVEL_SUM_BATCH_CHARS: usize = 45000;

/// 旧版 `NOVEL_SUM_CHAP_CHARS`：一章最多喂这么多字。
pub const NOVEL_SUM_CHAP_CHARS: usize = 6000;

/// 旧版 `NOVEL_SUM_MAX_CHAPS`：只给最近这么多章补摘要。
pub const NOVEL_SUM_MAX_CHAPS: usize = 40;

/// 旧版 `NOVEL_SUM_PATHS`：并行的线程数。
pub const NOVEL_SUM_PATHS: usize = 1;

/// 旧版 `NOVEL_SUM_NAME_CHARS`：章名最长多少字。
pub const NOVEL_SUM_NAME_CHARS: usize = 28;

/// 大书/小书分界：超过这个章数或逐章素材超过材料上限就走大书分段滚动。
pub const NOVEL_BIG_BOOK_CHAPS: usize = 300;

/// 大书分段滚动汇总每个窗口最多/最少多少章。
pub const NOVEL_BIG_WINDOW_CHAPS: usize = 80;

/// 大书分段滚动汇总每个窗口最多多少字素材。
pub const NOVEL_BIG_WINDOW_CHARS: usize = 25000;

/// 旧版 `NOVEL_ROLLBACK_CARDS`：删章回退要按章号抠的三张卡。
pub const NOVEL_ROLLBACK_CARDS: [&str; 3] = ["大纲", "故事线", "前情摘要"];

/// 旧版 `NOVEL_SNAP_CARDS`（15927 行那份口径）：动笔前快照要整张存的卡。
const SNAP_CARDS: [&str; 9] = [
    "设定卡.md",
    "人物状态.md",
    "大纲.md",
    "章节计划.md",
    "前情摘要.md",
    "故事线.md",
    "其他.md",
    "开书备注.md",
    "伏笔清单.md",
];

// ---------------------------------------------------------------- 文本小工具（按 chars 语义）

fn drop_last_n(s: &str, n: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    let end = c.len().saturating_sub(n);
    c[..end].iter().collect()
}

/// 旧版 `re.split(r"(?<=[…])", s)`：在每个分隔字之后断开、分隔字留在前一段。

/// `re.match(r"^第\s*(\d+)", ln)` 的章号。
fn lead_num(ln: &str) -> Option<u64> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^第\s*(\d+)").unwrap());
    re.captures(ln)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok())
}

/// 从 `text` 里取 `start_tag` 之后、下一个 `end_tag` 之前的那段（没有 end_tag 就取到结尾）。
fn find_section_between(text: &str, start_tag: &str, end_tag: &str) -> Option<String> {
    let i = text.find(start_tag)?;
    let rest_start = i + start_tag.len();
    let rest = &text[rest_start..];
    match rest.find(end_tag) {
        Some(j) => Some(rest[..j].to_string()),
        None => Some(rest.to_string()),
    }
}

/// 目录搬移：先试 rename，跨设备就递归拷贝再删源。

fn copy2(src: &Path, dst: &Path) {
    if let Some(p) = dst.parent() {
        let _ = std::fs::create_dir_all(p);
    }
    let _ = std::fs::copy(src, dst);
}

// ---------------------------------------------------------------- 6674

/// 旧版 `novel_extend_outline`：续排大纲，往后再接 10 章计划。
pub fn novel_extend_outline(name: &str, progress: &mut dyn FnMut(&str, f64)) -> (bool, String) {
    let d = _novel_dir(name);
    let plan = novel_plan(name);
    let chs = novel_chapters(name);
    let written_nos: Vec<u64> = chs
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as u64))
        .collect();
    let have: u64 = written_nos.iter().copied().max().unwrap_or(0);
    let pmax: u64 = plan["planned_max"].as_u64().unwrap_or(0);
    let n: u64 = have.max(pmax) + 1;
    if let Some(total) = plan["total"].as_u64() {
        if pmax > total {
            let dropped = novel_plan_trim_after_total(name, total);
            let now_max = novel_plan(name)["planned_max"].as_u64().unwrap_or(0);
            return (
                true,
                format!(
                    "《{}》章节计划原已超过全书总章数 {}（已清掉 {} 行超界计划），当前排到第 {} 章；没有可续排的章节，要写更多请先改总章数。",
                    name, total, dropped, now_max
                ),
            );
        }
        if n > total {
            return (
                true,
                format!(
                    "《{}》全书计划共 {} 章，章节计划已排到第 {} 章，已排满，不再往后排；要写更多请先改总章数。",
                    name, total, pmax
                ),
            );
        }
    }
    let outline_p = d.join("大纲.md");
    if !outline_p.exists() {
        let _ = _write(&outline_p, "# 大纲\n");
    }
    progress(&format!("正在排第 {} 章往后的大纲…", n), 0.2);
    let rows = novel_plan_rows(name);
    let row_line = |r: &Value| -> String { r["line"].as_str().unwrap_or("").to_string() };
    let anchor: String = rows
        .iter()
        .skip(rows.len().saturating_sub(3))
        .map(row_line)
        .collect::<Vec<_>>()
        .join("\n");
    let wrows_all: Vec<&Value> = rows
        .iter()
        .filter(|r| r["no"].as_u64().unwrap_or(0) <= have)
        .collect();
    let wrows: Vec<String> = wrows_all
        .iter()
        .skip(wrows_all.len().saturating_sub(10))
        .map(|r| row_line(r))
        .collect();
    let wlst: String = if wrows.is_empty() {
        "（没有）".to_string()
    } else {
        wrows.join("\n")
    };
    let full_plan_raw = _outline_cut(&_read(&outline_p), "全书计划");
    let full_plan = if full_plan_raw.is_empty() {
        "（空的）".to_string()
    } else {
        full_plan_raw
    };
    let mut last_tail = String::new();
    if have == n - 1 {
        let ch_last = novel_chapters(name);
        if let Some(last) = ch_last.last() {
            let t = _read(last);
            last_tail = last_n(t.trim(), 1200);
        }
    }
    let _state = _read(&d.join("人物状态.md"));
    let plan_str = plan["plan"].as_str().unwrap_or("").to_string();
    let cast_plan = format!("{}\n{}", plan_str, wlst);
    let _cast_blk = novel_cast_block(name, "", &cast_plan, &_state, &last_n(&last_tail, 200), "").0;
    let bp_blk = novel_blueprint_block(name);
    let recent_plan: Vec<String> = {
        let mut rs: Vec<(i64, String)> = rows
            .iter()
            .filter(|r| r["no"].as_i64().unwrap_or(0) < n as i64)
            .map(|r| (r["no"].as_i64().unwrap_or(0), row_line(r)))
            .collect();
        rs.sort_by_key(|x| x.0);
        let skip = rs.len().saturating_sub(30);
        rs.into_iter().skip(skip).map(|x| x.1).collect()
    };
    let recent_plan_txt = if recent_plan.is_empty() {
        "（空的）".to_string()
    } else {
        format!(
            "（只列最近 {} 行，之前的计划已归档；原有行不许改，新排的章接在最后一行后面）\n{}",
            recent_plan.len(),
            recent_plan.join("\n")
        )
    };
    let intro = if pmax != 0 {
        format!(
            "《{}》已经写到第 {} 章，【章节计划】已经排到第 {} 章，现在要从第 {} 章往后接着排。\n\n",
            name, have, pmax, n
        )
    } else {
        format!(
            "《{}》已经写到第 {} 章，现在要往后排后面几章的大纲。\n\n",
            name, have
        )
    };
    let last_state = if last_tail.is_empty() {
        String::new()
    } else {
        format!(
            "【上一章正文结尾·最高优先级事实】（第 {} 章实际写到了这里）\n{}\n\n【当前状态·必须接上】\n{}\n\n",
            have,
            last_tail,
            _read(&d.join("人物状态.md"))
        )
    };
    let state_cards = format!(
        "【设定卡】\n{}\n\n【人物状态】\n{}\n\n",
        _read(&d.join("设定卡.md")),
        _state
    );
    let cast_blk = if _cast_blk.is_empty() {
        String::new()
    } else {
        format!("【人物关系（只列相关）】\n{}\n\n", _cast_blk)
    };
    let tl_blk_plan = timeline_block(name, n as i64);
    let summary_blk = format!(
        "【前情摘要】\n{}\n\n【故事线】\n{}\n\n【时间线（唯一时间真源；新排章节必须接在它后面，不许倒退）】\n{}\n\n",
        _read(&d.join("前情摘要.md")),
        _novel_plot_card(&d, 4000),
        if tl_blk_plan.trim().is_empty() {
            "（暂无时间线；按上一章结尾与人物状态自然推进）"
        } else {
            tl_blk_plan.trim()
        }
    );
    let archive_blk = novel_archive_block(name, 8);
    let plan_sections = format!(
        "【全书计划】（总章数、结局、分卷，不许改）\n{}\n\n【章节计划】\n{}\n\n",
        full_plan, recent_plan_txt
    );
    let written_rows_blk = if wlst == "（没有）" {
        String::new()
    } else {
        format!(
            "【已经写完的章·计划行】（作者校正过，是事实；新章不许把时间线退回到这些事之前）\n{}\n\n",
            wlst
        )
    };
    let anchor_blk = if anchor.is_empty() {
        String::new()
    } else {
        format!(
            "【接着这几行往下】（最后 {} 行原文）：\n{}\n\n",
            anchor.lines().count(),
            anchor
        )
    };
    let total_opt = plan["total"].as_u64();
    let total_rule = if total_opt.is_none() {
        format!(
            "这本书还没有全书计划（没人定过写到第几章、怎么收尾），先补上：\n{}\n\n",
            NOVEL_PLAN_FMT.replace(
                "从下一章开始往下排 10 章",
                &format!("从第 {} 章开始往下排 10 章", n),
            )
        )
    } else {
        let total = total_opt.unwrap_or(0);
        let ending = plan["ending"].as_str().unwrap_or("");
        format!(
            "已有全书计划：总章数 {}，结局是「{}」。\n只输出【章节计划】这一个标题和它下面的内容：从第 {} 章开始往下排 10 章，\n每章一行任务单：\n「第N章 章名｜事件：1.谁做了什么 2.谁做了什么 3.谁做了什么｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜\n钩子：结尾留什么悬念」（事件 3～5 场、每场不超过 20 字，只写谁做了什么；情绪按场编号、一场一条、编号跟事件一一对应，每条写本场各人物「人物：起始情绪→结束情绪」（用→表示变化，多人用「；」隔开，不超过 100 字）。离总章数不足 10 章就只排到第 {} 章，最后一章那行末尾加「（结局章）」，内容要正好收回上面那个结局。\n**按卷摊开，不许一章吞一卷**：分卷说明写的是一整卷（10 章甚至更多）的事，要先按这几章的章数拆阶段（每章 1～2 个，比如 10 章就拆 10～20 个：铺垫、试探、受阻、代价、反转、爆点、收束……），再把阶段按顺序分给这几章——一章只推进 1～2 个阶段/剧情点。\n**不许超出这本书**：只用现有设定卡/人物状态里的人、地点和规则；新人物只能当次要配角且不与设定冲突；不写这几章范围之外的时间/地点；不提前写下一卷的事，不提前把结局写掉。\n卷说明给的点不够这几章用，就补过渡、阻碍、代价、支线（只能在本卷主线内补），让每章都有具体的事发生；但不许跳到下一卷，也不许把整卷的核心冲突/结局塞进一章。\n每章 3～5 场，场场写具体的人、地点和动作，不许写成概括。\n剧情必须接着【章节计划】最后几行往后排：时间、地点、人物状态都要能接上，不许和已经排过的行冲突，也不许推翻已经发生过的事；【章节计划】还是空的才用【故事线】的「下一章接点」。\n已经写到第 {} 章：新排的第一章必须**直接接着【上一章正文结尾】**那一刻往下（时间、地点、人物处境、谁知道什么）；\n**已经发生过的事实和人物状态一律不许倒退**，新章不能表现得像它们还没发生。\n事实优先级：上一章正文结尾 ＞ 已写章的计划行/人物状态 ＞ 故事线 ＞ 分卷说明。\n分卷说明跟前面的事实冲突时，忽略它冲突的部分，不要照着旧卷把剧情拉回去。\n【分卷】说明只是写作方向；如果它跟已经写完的章/已经排过的行对不上，一律以事实为准，不要照着旧的分卷描述把剧情拉回去。\n",
            total, ending, n, total, have
        )
    };
    let prompt = crate::prompts::render(
        &crate::novel::novel_root(),
        "plan_extend",
        &[
            ("intro", intro),
            ("last_state", last_state),
            ("state_cards", state_cards),
            ("cast", cast_blk),
            ("summary", summary_blk),
            ("blueprint", bp_blk),
            ("archive", archive_blk),
            ("plan_sections", plan_sections),
            ("written_rows", written_rows_blk),
            ("anchor", anchor_blk),
            ("total_rule", total_rule),
        ],
    );
    let prompt = format!(
        "{}{}{}{}\n\n",
        novel_style_prompt_block(name),
        novel_requirements_block(name),
        NOVEL_CONSTRAINT_RULE,
        prompt
    );
    let r = match chat_opt_auto(
        &prompt,
        SYS_PROMPT,
        MAX_OUT.min(3072 + THINK_TOKENS),
        0.7,
        Some(true),
        None,
        None,
        None,
    ) {
        Ok(r) => r,
        Err(e) => return (false, format!("模型调用失败：{}", e)),
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!(
                "模型没吐出正文（finish={}），大纲没排出来。再点一次试试",
                r.finish
            ),
        );
    }
    let out = r.text.trim().to_string();
    if r.finish == "length" {
        return (
            false,
            format!("排到 {} token 被截断了，大纲没改。稍后再试一次", r.tokens),
        );
    }
    let pm = find_section_between(&out, "【全书计划】", "【章节计划】");
    let cm = out
        .find("【章节计划】")
        .map(|i| out[i + "【章节计划】".len()..].to_string());
    let chapters: String = match cm {
        Some(c) => c.trim().to_string(),
        None => {
            // re.sub(r"^【全书计划】.*?(?=^第|\Z)", "", out, flags=re.S | re.M).strip()
            let lines: Vec<&str> = out.split('\n').collect();
            let mut kept: Vec<&str> = Vec::new();
            let mut i = 0usize;
            let mut found = false;
            while i < lines.len() {
                if !found && lines[i].starts_with("【全书计划】") {
                    found = true;
                    i += 1;
                    while i < lines.len() && !lines[i].starts_with('第') {
                        i += 1;
                    }
                    continue;
                }
                kept.push(lines[i]);
                i += 1;
            }
            kept.join("\n").trim().to_string()
        }
    };
    let mut cl = novel_plan_clean(pm.as_deref().unwrap_or(""), &chapters, n - 1);
    {
        let mut seen: HashSet<u64> = HashSet::new();
        if let Some(arr) = cl["lines"].as_array_mut() {
            arr.retain(|v| {
                let Some(no) = lead_num(v.as_str().unwrap_or("")) else {
                    return false;
                };
                if no < n {
                    return false;
                }
                if let Some(total) = total_opt {
                    if no > total {
                        return false;
                    }
                }
                seen.insert(no)
            });
        }
    }
    let lines_empty = cl["lines"].as_array().map(|a| a.is_empty()).unwrap_or(true);
    if lines_empty {
        return (
            false,
            format!(
                "模型没按「第N章 …」的格式排，大纲没改。返回的是：{}",
                first_n(&out, 120)
            ),
        );
    }
    let want_end = total_opt.unwrap_or(n + 9);
    let want: Vec<u64> = (n..=want_end).take(10).collect();
    let mut got_nos: HashSet<u64> = HashSet::new();
    for ln in cl["lines"].as_array().unwrap() {
        if let Some(no) = lead_num(ln.as_str().unwrap_or("")) {
            got_nos.insert(no);
        }
    }
    let miss: Vec<u64> = want
        .iter()
        .copied()
        .filter(|x| !got_nos.contains(x))
        .collect();
    if !miss.is_empty() {
        progress(
            &format!(
                "还缺第 {} 章，正在补问…",
                miss.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("、")
            ),
            0.7,
        );
        let cur_lines: Vec<String> = cl["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap_or("").to_string())
            .collect();
        let last_gen = cur_lines[cur_lines.len().saturating_sub(3)..].join("\n");
        let mut q2 = format!(
            "继续排《{}》第 {} 章往后的大纲。已经排好的行：\n{}\n\n",
            name, n, last_gen
        );
        if !last_tail.is_empty() {
            q2.push_str(&format!(
                "第 {} 章正文结尾（事实，必须接上）：\n{}\n\n",
                have,
                last_n(&last_tail, 800)
            ));
        }
        q2.push_str(&format!(
            "现在只补这些章：{}。每章一行任务单：\
「第N章 章名｜事件：1.谁做了什么 2.… 3.…｜情绪：1.人物甲：平静→紧张；人物乙：轻松→担心 2.人物甲：紧张→缓和；人物乙：担心→安心 3.…｜钩子：…」\
（3～5 场，情绪条数与事件相同（每条写本场各人物「人物：起始情绪→结束情绪」，用→表示变化，多人用「；」隔开））；接着上一行的时间/地点/人物状态，不许倒退，\
不许和已排行冲突，不许超出这本书。只输出这几章的行，不要解释。",
            miss.iter().map(|x| x.to_string()).collect::<Vec<_>>().join("、")
        ));
        if let Ok(r2) = chat_auto(&q2, SYS_PROMPT, 3072, 0.5) {
            let tx2 = if !r2.think_only {
                r2.text.trim().to_string()
            } else {
                String::new()
            };
            let cl2 = novel_plan_clean("", &tx2, n - 1);
            let mut add: Vec<String> = Vec::new();
            if let Some(arr) = cl2["lines"].as_array() {
                for ln in arr {
                    let s = ln.as_str().unwrap_or("");
                    if let Some(no) = lead_num(s) {
                        if miss.contains(&no) {
                            add.push(s.to_string());
                        }
                    }
                }
            }
            let mut all = cur_lines;
            all.extend(add);
            cl["lines"] = json!(all);
        }
        let mut arr: Vec<(u64, String)> = cl["lines"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|v| {
                let s = v.as_str().unwrap_or("");
                lead_num(s).map(|no| (no, s.to_string()))
            })
            .collect();
        arr.sort_by_key(|x| x.0);
        let mut seen: HashSet<u64> = HashSet::new();
        let mut u5: Vec<String> = Vec::new();
        for (no, s) in arr {
            if seen.insert(no) {
                u5.push(s);
            }
        }
        cl["lines"] = json!(u5);
    }
    let mut fb = String::new();
    if cl["total"].is_null() && plan["total"].is_null() {
        let t = n - 1 + 30;
        cl["total"] = json!(t);
        let blk_old = cl["block"].as_str().unwrap_or("").to_string();
        cl["block"] = json!(format!("总章数：{}\n{}", t, blk_old));
        fb = format!(
            "\n模型没给出总章数，先按 {} 章排；想改就编辑 大纲.md 里那一行",
            t
        );
    }
    let block_str = cl["block"].as_str().unwrap_or("").to_string();
    let extra_lines: Vec<String> = cl["lines"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let extra_str = extra_lines.join("\n");
    let plan_block = if block_str.is_empty() {
        None
    } else {
        Some(block_str.as_str())
    };
    let extra = if extra_str.is_empty() {
        None
    } else {
        Some(extra_str.as_str())
    };
    novel_outline_set(name, plan_block, extra);
    let new = novel_plan(name);
    act_log(
        "小说工坊",
        &format!(
            "《{}》续排大纲：接到第 {} 章（总章数 {}）",
            name,
            new["planned_max"].as_u64().unwrap_or(0),
            new["total"]
                .as_u64()
                .map(|x| x.to_string())
                .unwrap_or_else(|| "未定".to_string())
        ),
    );
    let new_plan_txt = new["plan"].as_str().unwrap_or("").to_string();
    let sus = novel_plan_audit(name, Some(new_plan_txt.as_str()));
    let planned_max = new["planned_max"].as_u64().unwrap_or(0);
    let total_part = new["total"]
        .as_u64()
        .map(|t| format!("，全书计划 {} 章", t))
        .unwrap_or_default();
    let ending = new["ending"].as_str().unwrap_or("");
    let ending_show = if ending.is_empty() {
        "（还没定，点「排大纲」补上）"
    } else {
        ending
    };
    let sus_part = if sus.is_empty() {
        String::new()
    } else {
        format!(
            "\n⚠ 这几行计划对应的章已经有正文了，可章名在这本书的正文/素材里找不到出处，多半是编的，别照它写：{}",
            sus.join("；")
        )
    };
    let msg = format!(
        "《{}》大纲已排到第 {} 章{}\n结局：{}{}{}{}",
        name,
        planned_max,
        total_part,
        ending_show,
        fb,
        sus_part,
        novel_plan_gap_warn(name, Some(new_plan_txt.as_str()))
    );
    (true, msg)
}

// ---------------------------------------------------------------- 6836

/// 旧版 `novel_create`：新建一本书（设定卡／人物状态／大纲／故事线／其他）。
pub fn novel_create(
    name: &str,
    genre: &str,
    idea: &str,
    plan_total: Option<u64>,
    requirements: &str,
    progress: &mut dyn FnMut(&str, f64),
    blueprint_cb: Option<BlueprintCb>,
) -> (bool, String) {
    let name = name.trim().replace('/', "／");
    if name.is_empty() {
        return (false, "书名不能为空".to_string());
    }
    let d = _novel_dir(&name);
    if d.exists() {
        return (
            false,
            format!("《{}》已经存在，换个书名，或直接续写它", name),
        );
    }
    let _ = std::fs::create_dir_all(d.join("章节"));
    if !requirements.trim().is_empty() {
        let _ = novel_requirements_save(&name, requirements);
    }
    progress("正在生成设定卡 / 人物 / 大纲…", 0.1);
    let names_blk = names_block(None, 2, 1500, None, None);
    let genre_show = if genre.is_empty() { "不限" } else { genre };
    let idea_show = if idea.is_empty() {
        "由你自由发挥"
    } else {
        idea
    };
    let mut prompt = String::new();
    prompt.push_str("为一部新的中文网络小说做开书准备。\n");
    prompt.push_str(&format!(
        "书名：《{}》\n类型：{}\n作者的一句话构想（可能很简略；明确写到的必须落实，没写到的由你结合类型补全）：{}\n\n",
        name, genre_show, idea_show
    ));
    if let Some(t) = plan_total {
        let big = t > 0 && t as usize > NOVEL_BIG_BOOK_CHAPS;
        prompt.push_str(&format!(
            "作者计划总章数：{} 章（第 {} 章完结）。续写蓝图里的建议总章数必须写 {}，结局必须落在第 {} 章；{}。\n\n",
            t, t, t, t,
            if big {
                "这是大书：关键阶段/分卷按每卷约 50～100 章拆分，并标清每卷起止章与阶段/预计章序"
            } else {
                "这是小书：关键阶段按总章数紧凑安排，标清阶段/预计章序"
            }
        ));
    }
    prompt.push_str(&novel_requirements_block(&name));
    prompt.push_str(&names_blk);
    prompt.push_str(
        "严格按下面五个小标题输出，标题各占一行，不要输出别的内容：\n
【设定卡】\n世界观、时代背景、力量/社会规则、主要场景、叙事视角与文风、\
三条主线伏笔、绝对不能写崩的硬性设定（各 1～3 行，总共不超过 800 字）\n
【人物状态】\n每人一块，格式：\n## 姓名\n- 性别：…\n- 年龄：…（初始年龄，写清是第1章时）\n- 身份：…\n- 位置：…\n
- 状态：[进行中] 初始设定事实（初始设定）\n- 目标：…\n- 关系：…\n
给 4～6 个人物。姓名只能从上面【人名池】里挑，或者照它的用字风格自己再变一个，\
不许用林凡、苏晴、张伟这类顺手名；有血缘关系的必须同姓，夫妻不同姓。\
每个角色的性别和年龄必须写清楚；作者构想没写时由你按类型、辈分和人物关系合理设定（年龄可写约数或范围），不要留空。\n
【故事线】\n只写下面两节，标题各占一行：\n
主线：一句话讲清楚这本书到底在追什么。\n
已发生：还没写正文，这一节就写「（暂无）」。\n
【其他】\n写下面两节：\n
在跑的线索：每条一行，格式「[未回收] 线索内容（第N章埋）」；把设定卡里的三条主线伏笔、\
还有你打算在前 10 章埋的钩子都列出来。\n
下一章接点：第一章怎么开头——什么场景、什么时间、谁先出场、第一个动作是什么。\
这一节要具体，别写「引入主角」这种空话。\n",
    );
    prompt.push_str(NOVEL_BLUEPRINT_NEW_FMT);
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.8) {
        Ok(r) => r,
        Err(e) => {
            let _ = std::fs::remove_dir_all(&d);
            return (false, format!("模型调用失败：{}", e));
        }
    };
    if r.think_only {
        let _ = std::fs::remove_dir_all(&d);
        return (
            false,
            "模型把输出预算全用在思考上，没写出正文。请把构想写短一点或重试".to_string(),
        );
    }
    if r.text.is_empty() {
        let _ = std::fs::remove_dir_all(&d);
        return (false, format!("模型返回空内容（finish={}）", r.finish));
    }
    if r.finish == "length" {
        let _ = std::fs::remove_dir_all(&d);
        return (
            false,
            format!(
                "生成到 {} token 被截断了（finish=length），半成品已删掉。重试一次，或把「一句话构想」写短一点",
                r.tokens
            ),
        );
    }
    let sec = sections(
        &r.text,
        &["设定卡", "人物状态", "故事线", "其他", "续写蓝图"],
    );
    let get = |k: &str| -> String { sec.get(k).cloned().unwrap_or_default() };
    let state_raw = get("人物状态");
    let state_src = if state_raw.is_empty() {
        "（待补充）".to_string()
    } else {
        state_raw
    };
    let _status = novel_state_fmt(&state_src);
    let mut _story = get("故事线");
    let mut _other = get("其他");
    let _leads = plot_section(&_story, "在跑的线索");
    let _hook = plot_section(&_story, "下一章接点");
    if !_leads.is_empty() || !_hook.is_empty() {
        let main_part = plot_section(&_story, "主线");
        let main_show = if main_part.is_empty() {
            "（还没定）".to_string()
        } else {
            main_part
        };
        let hap_part = plot_section(&_story, "已发生");
        let hap_show = if hap_part.is_empty() {
            "（暂无）".to_string()
        } else {
            hap_part
        };
        _story = format!("主线：{}\n已发生：\n{}\n", main_show, hap_show);
        let leads_show = if _leads.is_empty() {
            "（还没有线索）".to_string()
        } else {
            _leads.clone()
        };
        let hook_show = if _hook.is_empty() {
            "（还没写）".to_string()
        } else {
            _hook.clone()
        };
        let other_part = plot_section(&_other, "其他");
        let other_show = if other_part.is_empty() {
            "（没有）".to_string()
        } else {
            other_part
        };
        _other = format!(
            "在跑的线索：\n{}\n下一章接点：{}\n其他：\n{}",
            leads_show, hook_show, other_show
        );
    }
    let set_card = get("设定卡");
    let cards: [(&str, &str, &str); 4] = [
        ("设定卡", "设定卡.md", set_card.as_str()),
        ("人物状态", "人物状态.md", _status.as_str()),
        ("故事线", "故事线.md", _story.as_str()),
        ("其他", "其他.md", _other.as_str()),
    ];
    for (key, fn_, val) in cards {
        let v = if val.is_empty() {
            "（待补充）"
        } else {
            val
        };
        let _ = _write(&d.join(fn_), &format!("# {}\n\n{}\n", key, v));
    }
    let _ = _write(
        &d.join("前情摘要.md"),
        "# 前情摘要\n\n（还没开始写正文。写完第一章后这里会自动出现剧情摘要。）\n",
    );
    let bp_raw = get("续写蓝图");
    let bp_draft = if bp_raw.trim().is_empty() {
        format!(
            "时间跨度：按作者构想和类型由模型规划（写清从开书到结局经过多久）。\n结局走向：按作者构想和类型由模型规划。\n重要人物成长：\n- 主要人物：起点→成长/关键转折（婚姻/子女/师承/关键遭遇）→最终结果（按类型补全）。\n关键阶段：\n1. 按类型和构想规划关键阶段、地点、人物、遭遇与结果。\n建议总章数：由你按类型和构想定。\n说明：作者构想：{}",
            idea
        )
    } else {
        bp_raw
    };
    progress("正在确认续写蓝图…", 0.45);
    let Some(final_bp0) = blueprint_after_confirm(&bp_draft, idea, blueprint_cb) else {
        let _ = std::fs::remove_dir_all(&d);
        return (false, "已取消：续写蓝图没确认".to_string());
    };
    let final_bp = match plan_total {
        Some(t) if t > 0 => blueprint_with_total(&final_bp0, t),
        _ => final_bp0,
    };
    let (_, bmsg) = novel_blueprint_save(&name, &final_bp);
    let plan_msg = match generate_plan_from_blueprint(&name, &final_bp, 0, plan_total, progress) {
        Ok(s) => s,
        Err(e) => {
            let _ = novel_outline_write(
                &name,
                "# 大纲\n\n【全书计划】\n总章数：\n结局：\n分卷：\n\n（续写计划没排出来，稍后点「细化章节计划…」重试）\n",
            );
            format!("⚠ 续写计划没排出来：{}", e)
        }
    };
    let miss: Vec<&str> = ["设定卡", "人物状态", "故事线"]
        .iter()
        .copied()
        .filter(|k| sec.get(*k).map(|v| v.trim().is_empty()).unwrap_or(true))
        .collect();
    if !miss.is_empty() {
        let _ = _write(
            &d.join("开书备注.md"),
            &format!(
                "# 开书备注\n\n这几张卡没生成出来：{}\n点「只更新记忆」或重开一次书可以补上。\n",
                miss.join("、")
            ),
        );
    }
    let _ = _novel_save_meta(
        &name,
        &json!({
            "name": name,
            "genre": genre,
            "idea": idea,
            "model": cur_model(),
            "port": cur_port(),
            "created": now_ts(),
            "history": []
        }),
    );
    progress(&format!("《{}》开书完成", name), 1.0);
    let miss_part = if miss.is_empty() {
        String::new()
    } else {
        format!("；缺 {}，见目录里的 开书备注.md", miss.join("、"))
    };
    (
        true,
        format!(
            "《{}》已建好：设定卡 / 人物状态 / 续写蓝图 / 大纲 / 故事线 都在 {}（用了 {} token，{:.0} 秒）{}；{}；{}",
            name,
            d.display(),
            r.tokens,
            r.secs,
            miss_part,
            bmsg,
            plan_msg
        ),
    )
}

// ---------------------------------------------------------------- 6922

/// 旧版 `_novel_plot_card`：故事线卡掐头留尾（开头「主线」＋结尾「下一章接点」最有用）。
pub fn _novel_plot_card(d: &Path, max_chars: usize) -> String {
    let mut txt = _read(&d.join("故事线.md"));
    let other = _read(&d.join("其他.md")).trim().to_string();
    if !other.is_empty() {
        txt = format!("{}\n\n{}", txt.trim_end(), other);
    }
    let _ = max_chars;
    txt
}

// ---------------------------------------------------------------- 6936–7004 章标题

fn ch_heads() -> &'static Vec<(&'static str, Regex)> {
    static HEADS: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    HEADS.get_or_init(|| {
        vec![
            ("章回体", Regex::new(NOVEL_CH_HEAD).unwrap()),
            (
                "符号标题",
                Regex::new(r"(?m)^[ \t　]*[☆★◆◇○●◎▲△■□※✦✧⊙＊*#]{1,3}[、.．,，:：]?\s*\S.*$")
                    .unwrap(),
            ),
            (
                "序号标题",
                Regex::new(r"(?m)^[ \t　]*(?:第\s*)?[0-9]{1,4}\s*[、.．)）]\s*\S[^\n]{0,38}$")
                    .unwrap(),
            ),
        ]
    })
}

/// 旧版 `novel_head_style`：这本书用哪种章标题写法 → (说法, 正则)；一种都不像就 (None, None)。
pub fn novel_head_style(text: &str) -> (Option<String>, Option<&'static Regex>) {
    let mut best = 0usize;
    let mut label: Option<String> = None;
    let mut rx: Option<&'static Regex> = None;
    for (lab, r) in ch_heads().iter() {
        let n = r
            .find_iter(text)
            .filter(|m| novel_head_ok(m.as_str()))
            .count();
        if n >= NOVEL_HEAD_MIN && n > best {
            best = n;
            label = Some((*lab).to_string());
            rx = Some(r);
        }
    }
    (label, rx)
}

/// 旧版 `NOVEL_HEAD_CJK` 的手写版：`^[^\u4e00-\u9fff]{4,}?(?=[\u4e00-\u9fff])`
/// ——开头连续 4 个以上非汉字、紧跟着一个汉字就砍掉（花体域名那种广告）。
fn strip_head_cjk_prefix(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut r = 0usize;
    while r < chars.len() && !('\u{4e00}'..='\u{9fff}').contains(&chars[r]) {
        r += 1;
    }
    if r >= 4 && r < chars.len() {
        chars[r..].iter().collect()
    } else {
        s.to_string()
    }
}

/// 旧版 `^[0-9]{1,3}(?=[\u4e00-\u9fff])` 的手写版：「1白嫩少女」没分隔符时砍掉前导数字。
fn strip_head_digits_before_cjk(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut d = 0usize;
    while d < chars.len() && chars[d].is_ascii_digit() {
        d += 1;
    }
    if (1..=3).contains(&d) && d < chars.len() && ('\u{4e00}'..='\u{9fff}').contains(&chars[d]) {
        chars[d..].iter().collect()
    } else {
        s.to_string()
    }
}

/// 旧版 `novel_head_title`：把切章切到的标题行洗成能当章名用的短标题。
pub fn novel_head_title(raw: &str) -> String {
    let ws = Regex::new(r"\s+").unwrap();
    let re_a = Regex::new(r"^[☆★◆◇○●◎▲△■□※✦✧⊙＊*#\s、.．,，:：()（）\[\]【】]+").unwrap();
    let re_c =
        Regex::new(r"^(?:第\s*)?[0-9零一二三四五六七八九十百千两]{1,8}\s*[、.．,，:：)）]\s*")
            .unwrap();
    let re_e =
        Regex::new(r"^第\s*[0-9零一二三四五六七八九十百千两]+\s*[章节回卷篇]\s*[、.．:：]?\s*")
            .unwrap();
    let mut t: String = ws.replace_all(raw.trim(), " ").into_owned();
    for _ in 0..4 {
        let mut t2 = re_a.replace(&t, "").into_owned();
        t2 = strip_head_cjk_prefix(&t2);
        t2 = re_c.replace(&t2, "").into_owned();
        t2 = strip_head_digits_before_cjk(&t2);
        t2 = re_e.replace(&t2, "").into_owned();
        if t2 == t || t2.is_empty() {
            break;
        }
        t = t2;
    }
    t.trim_matches(|c| " 　、.．,，:：☆★◆◇○●◎▲△■□※✦✧⊙＊*#".contains(c))
        .chars()
        .take(40)
        .collect()
}

/// 旧版 `novel_head_ok`：正则认出来的行还得有两个汉字才算章标题。
pub fn novel_head_ok(line: &str) -> bool {
    let t = line.trim();
    t.chars()
        .filter(|c| ('\u{4e00}'..='\u{9fff}').contains(c))
        .count()
        >= 2
}

/// 旧版 `novel_split_chapters`：把一整本书切成章。返回 ([(标题原文, 正文), …], 写法名)。
pub fn novel_split_chapters(
    text: &str,
    fallback_chars: usize,
) -> (Vec<(String, String)>, Option<String>) {
    let (style, rx) = novel_head_style(text);
    let mut parts: Vec<(String, String)> = Vec::new();
    if let Some(rx) = rx {
        let ms: Vec<_> = rx
            .find_iter(text)
            .filter(|m| novel_head_ok(m.as_str()))
            .collect();
        if !ms.is_empty() {
            if text[..ms[0].start()].chars().count() > 200 {
                parts.push(("序言".to_string(), text[..ms[0].start()].trim().to_string()));
            }
            for (i, m) in ms.iter().enumerate() {
                let end = if i + 1 < ms.len() {
                    ms[i + 1].start()
                } else {
                    text.len()
                };
                parts.push((
                    m.as_str().trim().to_string(),
                    text[m.start()..end].trim().to_string(),
                ));
            }
        }
    } else {
        let mut buf = String::new();
        let mut n = 0usize;
        for para in text.split('\n') {
            buf.push_str(para);
            buf.push('\n');
            if ch_len(&buf) >= fallback_chars {
                n += 1;
                parts.push((format!("第{}段", n), buf.trim().to_string()));
                buf.clear();
            }
        }
        if !buf.trim().is_empty() {
            parts.push((format!("第{}段", n + 1), buf.trim().to_string()));
        }
    }
    let out = parts
        .into_iter()
        .filter(|(_, b)| ch_len(b) >= 40)
        .collect::<Vec<(String, String)>>();
    (out, style)
}

// ---------------------------------------------------------------- 续写蓝图（导入 / 新书共用）

/// 作者确认后的续写蓝图：[draft]=模型初稿，idea=作者原话；回调返回 None 表示取消生成。
pub type BlueprintCb<'a> = &'a dyn Fn(&str, &str) -> Option<String>;

pub const NOVEL_ARCHIVE_FILE: &str = "摘要归档.md";
pub const NOVEL_ARCHIVE_CHUNK: usize = 5;
const NOVEL_ARCHIVE_LEVEL_MAX: usize = 20;

pub fn novel_archive_path(name: &str) -> PathBuf {
    _novel_dir(name).join(NOVEL_ARCHIVE_FILE)
}

pub fn novel_archive_read(name: &str) -> String {
    let p = novel_archive_path(name);
    if !p.is_file() {
        return String::new();
    }
    _read(&p).trim().to_string()
}

fn archive_parse_entries(txt: &str) -> Vec<(i64, i64, String)> {
    let re = Regex::new(r"^\s*第\s*(\d+)\s*[-~—到至]\s*(\d+)\s*章\s*[｜|]\s*(.+)$").unwrap();
    let mut out: Vec<(i64, i64, String)> = Vec::new();
    for ln in txt.lines() {
        let t = ln.trim();
        let Some(c) = re.captures(t) else { continue };
        let a: i64 = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let b: i64 = c.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
        let sm = c
            .get(3)
            .map(|m| m.as_str().trim().to_string())
            .unwrap_or_default();
        if a > 0 && b >= a && !sm.is_empty() {
            out.push((a, b, sm));
        }
    }
    out.sort_by_key(|x| (x.0, x.1));
    out
}

fn archive_write_entries(name: &str, entries: &[(i64, i64, String)]) {
    let mut out = String::from("# 摘要归档\n\n");
    let mut sorted = entries.to_vec();
    sorted.sort_by_key(|x| (x.0, x.1));
    for (a, b, sm) in sorted {
        out.push_str(&format!("第{}-{}章｜{}\n", a, b, sm.trim()));
    }
    let _ = _write(&novel_archive_path(name), &out);
}

/// 长篇/无限流用：旧的阶段摘要归档，全部按范围顺序注入（层级合并后条数受控）。
pub fn novel_archive_block(name: &str, _max_chunks: usize) -> String {
    let t = novel_archive_read(name);
    let entries = archive_parse_entries(&t);
    if entries.is_empty() {
        return String::new();
    }
    let lines: Vec<String> = entries
        .iter()
        .map(|(a, b, sm)| format!("第{}-{}章｜{}", a, b, sm))
        .collect();
    format!(
        "【历史阶段摘要（旧章已归档摘要；完整保留，不得省略，且不得与最近正文/人物状态冲突）】\n{}\n\n",
        lines.join("\n")
    )
}

fn archive_chapter_summary_lines(name: &str, upto: i64) -> BTreeMap<i64, String> {
    let outline = _read(&_novel_dir(name).join("大纲.md"));
    let sec = _outline_cut(&outline, "已写章节");
    let re_no = Regex::new(r"^\s*第\s*(\d+)\s*章").unwrap();
    let mut map = BTreeMap::new();
    for l in sec.lines() {
        let l = l.trim();
        let Some(m) = re_no.captures(l) else { continue };
        let no: i64 = m.get(1).and_then(|x| x.as_str().parse().ok()).unwrap_or(0);
        if no > 0 && no <= upto {
            map.insert(no, l.to_string());
        }
    }
    map
}

fn archive_summarize_text(
    name: &str,
    label: &str,
    lines: &[String],
    prev_children: bool,
) -> Option<String> {
    if lines.is_empty() {
        return None;
    }
    let bp = novel_blueprint_read(name);
    let prompt = if prev_children {
        format!(
            "把下面这组相邻阶段摘要合并压缩成一条更粗的阶段摘要（{}），不得遗漏主线推进、重要人物成长/关系/婚姻/子女/师承变化、关键伏笔/物品、时间推进；保留人物标准姓名，不能把不同角色的事串人；不要编造、不要截断、不要分点，只输出一行摘要正文。\\n\\n【续写蓝图（背景，可参考）】\\n{}\\n\\n【要合并的阶段摘要】\\n{}",
            label,
            bp.trim(),
            lines.join("\n")
        )
    } else {
        format!(
            "把下面这些章的小说摘要压缩成一条阶段摘要（{}），不得遗漏主线推进、重要人物成长/关系/婚姻/子女/师承变化、关键伏笔/物品、时间推进；保留人物标准姓名，不能把不同角色的事串人；不要编造、不要截断、不要分点，只输出一行摘要正文。\\n\\n【续写蓝图（背景，可参考）】\\n{}\\n\\n【章节摘要】\\n{}",
            label,
            bp.trim(),
            lines.join("\n")
        )
    };
    let r = chat_auto(&prompt, SYS_PROMPT, 360, 0.2).ok()?;
    if r.think_only || r.text.trim().is_empty() {
        return None;
    }
    let summary = r
        .text
        .lines()
        .map(|x| x.trim())
        .find(|x| !x.is_empty())
        .unwrap_or("")
        .trim()
        .to_string();
    if summary.is_empty() {
        None
    } else {
        Some(summary)
    }
}

/// 分层剧情归档：每 5 章一条基础概述；某一层超过 20 条时把最旧相邻两条合并成上一级
/// （5→10→20→40…，层级自动滚动，上下文随章数对数增长）。不碰伏笔/人物/时间线。
pub fn novel_archive_sync(
    name: &str,
    upto: i64,
    progress: &mut dyn FnMut(&str, f64),
) -> (usize, String) {
    if upto < 1 {
        return (0, String::new());
    }
    let old = novel_archive_read(name);
    let mut entries = archive_parse_entries(&old);
    let summary_lines = archive_chapter_summary_lines(name, upto);
    let base = NOVEL_ARCHIVE_CHUNK as i64;
    let mut added = 0usize;
    let blocks: Vec<(i64, i64)> = (1..=upto)
        .step_by(base as usize)
        .filter_map(|st| {
            let en = st + base - 1;
            if en <= upto { Some((st, en)) } else { None }
        })
        .collect();
    let total_steps = blocks.len().max(1) as f64;
    for (bi, (st, en)) in blocks.iter().enumerate() {
        // 已有任意摘要覆盖该块就不再重复生成
        if entries.iter().any(|(a, b, _)| *a <= *st && *b >= *en) {
            continue;
        }
        let lines: Vec<String> = (*st..=*en)
            .filter_map(|no| summary_lines.get(&no).cloned())
            .collect();
        if lines.is_empty() {
            continue;
        }
        let label = format!("第{}-{}章", st, en);
        progress(
            &format!("剧情归档：正在压缩{}…", label),
            0.05 + 0.5 * bi as f64 / total_steps,
        );
        if let Some(sm) = archive_summarize_text(name, &label, &lines, false) {
            entries.push((*st, *en, sm));
            added += 1;
        }
    }
    // 层级滚动：每层最多 20 条，超出把最旧相邻两条合并为上一级
    let mut guard = 0usize;
    loop {
        guard += 1;
        if guard > 64 {
            break;
        }
        let mut spans: Vec<i64> = entries
            .iter()
            .map(|(a, b, _)| b - a + 1)
            .filter(|x| *x >= base)
            .collect();
        spans.sort_unstable();
        spans.dedup();
        let mut changed = false;
        for span in spans {
            let mut idxs: Vec<usize> = entries
                .iter()
                .enumerate()
                .filter(|(_, (a, b, _))| b - a + 1 == span)
                .map(|(i, _)| i)
                .collect();
            if idxs.len() <= NOVEL_ARCHIVE_LEVEL_MAX {
                continue;
            }
            idxs.sort_by_key(|i| entries[*i].0);
            let mut pair: Option<(usize, usize)> = None;
            for w in idxs.windows(2) {
                if entries[w[0]].1 + 1 == entries[w[1]].0 {
                    pair = Some((w[0], w[1]));
                    break;
                }
            }
            let Some((i0, i1)) = pair else { continue };
            let label = format!("第{}-{}章", entries[i0].0, entries[i1].1);
            progress(&format!("剧情归档：正在合并旧概述{}…", label), 0.6);
            let children = vec![entries[i0].2.clone(), entries[i1].2.clone()];
            if let Some(sm) = archive_summarize_text(name, &label, &children, true) {
                let a = entries[i0].0;
                let b = entries[i1].1;
                // 删除大索引先，避免位移
                let (hi, lo) = if i0 > i1 { (i0, i1) } else { (i1, i0) };
                entries.remove(hi);
                entries.remove(lo);
                entries.push((a, b, sm));
                added += 1;
                changed = true;
                break;
            }
        }
        if !changed {
            break;
        }
    }
    if added > 0 {
        archive_write_entries(name, &entries);
        return (added, format!("剧情归档已更新：新增/合并 {} 条概述", added));
    }
    (0, String::new())
}

/// 每写完一章调用：只在完成一个 5 章块（或层级滚动时）才生成归档；兼容旧调用。
pub fn novel_archive_maybe(name: &str, n: i64, progress: &mut dyn FnMut(&str, f64)) -> String {
    if n < NOVEL_ARCHIVE_CHUNK as i64 || n % NOVEL_ARCHIVE_CHUNK as i64 != 0 {
        return String::new();
    }
    let (_, msg) = novel_archive_sync(name, n, progress);
    msg
}

pub fn novel_blueprint_path(name: &str) -> PathBuf {
    _novel_dir(name).join("续写蓝图.md")
}

pub fn novel_blueprint_read(name: &str) -> String {
    let p = novel_blueprint_path(name);
    if !p.is_file() {
        return String::new();
    }
    _read(&p).trim().to_string()
}

pub fn novel_blueprint_save(name: &str, text: &str) -> (bool, String) {
    let p = novel_blueprint_path(name);
    let d = _novel_dir(name);
    if p.is_file() {
        let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
        let _ = std::fs::create_dir_all(&bak_dir);
        let ts = stamp_short();
        let _ = std::fs::copy(&p, bak_dir.join(format!("续写蓝图.{}.md", ts)));
    }
    match _write(&p, &format!("{}\n", text.trim())) {
        Ok(_) => (true, format!("续写蓝图已保存（{} 字）", ch_len(text))),
        Err(e) => (false, format!("续写蓝图保存失败：{}", e)),
    }
}

/// 给后续生成/细化/写章提示词用的硬约束块；没保存蓝图时返回空串。
pub fn novel_blueprint_block(name: &str) -> String {
    let bp = novel_blueprint_read(name);
    if bp.is_empty() {
        return String::new();
    }
    format!(
        "【续写蓝图（作者已确认，必须遵守：结局走向、重要人物成长/婚姻/子女/师承、关键阶段不得改写；作者可能按固定格式写，也可能随手写成自由文本，请按语义理解，不要因格式不工整而拒绝、遗漏或改成别的走向；蓝图没写到的地方由你补全，但不得和它冲突）】\n{}\n\n",
        bp
    )
}

fn blueprint_after_confirm(draft: &str, idea: &str, cb: Option<BlueprintCb>) -> Option<String> {
    let d = draft.trim().to_string();
    match cb {
        None => Some(d),
        Some(f) => match f(&d, idea) {
            Some(s) => {
                let t = s.trim();
                Some(if t.is_empty() { d } else { t.to_string() })
            }
            None => None,
        },
    }
}

const NOVEL_BLUEPRINT_IMPORT_FMT: &str = "【续写蓝图】\n先判断原书到结尾是否已经完结（主线已经收束、结局已经写出来）：\n· 已经完结：第一行只写「已完结：是」，然后停止，不要编后续剧情、不要排计划；\n· 还没完结 / 写断 / 烂尾：第一行写「已完结：否」，然后写续写蓝图：\n时间跨度：从原书结尾的时间/人物年龄起，到结局经过多久（例：3年/15年；主角从12岁到18岁）；后续关键阶段和章节必须按这个时间跨度推进，不能把大量章节挤在同一天。\n结局走向：一句话讲清楚最后要走向什么结局（最大的伏笔怎么揭晓、主角/这一家人/关键人物最终落到什么结果）。\n重要人物成长：\n- 姓名：起止年龄/时间→成长/关键转折（和谁结婚、生了孩子叫什么、孩子成长、师承/引导者/关键遭遇等）→最终结果\n关键阶段：\n1. 时间/阶段/预计章序：地点｜涉及人物｜遇到谁/发生什么｜结果（推进哪条线）\n建议总章数：只写一个阿拉伯数字（包含原书章数的总章数）\n若是无限流/副本/单元剧：关键阶段按每个副本/世界分别写清世界规则、进入方式、主要人物、任务/冲突、时间跨度、离开时的收获与收束。\n说明：作者想法里明确写到的人物、婚姻、子女姓名、师承、关键遭遇和结局必须原样落实；作者想法里的否定约束（没有/不出现/禁止/不要/不能/只能/不会/不许）必须原样保留进蓝图，不得删除或改成相反写法；作者只给大概想法时，由你结合原书和类型补全具体地点、涉及人物、时间和年龄、遇到的事情和结果；蓝图没定死的细节留白，后续章节计划再展开。";

/// 作者/蓝图的否定约束是硬规则：所有排蓝图/计划的入口都要注入。
pub const NOVEL_CONSTRAINT_RULE: &str = "作者/蓝图的禁止与限定是硬约束：作者想法或续写蓝图里明确写「没有/不出现/禁止/不要/只能/不能/不会/不许」的人物类型、身份、关系、事件，必须原样保留并落实到蓝图、全书计划和每一章计划；不得为了凑场面新增该类角色，也不得用路人、司机、医生、老师、同学等身份绕过；计划里只允许使用蓝图、设定卡、人物状态里已有的角色；蓝图没写到的地方可以补，但不得违反这些否定约束。";

/// 每本书独立的「必须遵守的要求」文件名。
pub const NOVEL_REQUIREMENTS_FILE: &str = "必须遵守.md";

/// 读本书必须遵守的要求（原样文本）。
pub fn novel_requirements_read(name: &str) -> String {
    let p = _novel_dir(name).join(NOVEL_REQUIREMENTS_FILE);
    if p.is_file() {
        _read(&p).trim().to_string()
    } else {
        String::new()
    }
}

/// 保存本书必须遵守的要求；空内容清除文件。
pub fn novel_requirements_save(name: &str, text: &str) -> Result<String, String> {
    let p = _novel_dir(name).join(NOVEL_REQUIREMENTS_FILE);
    let t = text.trim();
    if t.is_empty() {
        if p.is_file() {
            let _ = std::fs::remove_file(&p);
        }
        return Ok("必须遵守的要求已清空".to_string());
    }
    _write(&p, &format!("{}\n", t))?;
    Ok("必须遵守的要求已保存（之后蓝图/计划/写章/改章都会按它执行）".to_string())
}

/// 注入提示词的本书硬性要求块；没有时返回空串。
pub fn novel_requirements_block(name: &str) -> String {
    let t = novel_requirements_read(name);
    if t.is_empty() {
        String::new()
    } else {
        format!(
            "【本书必须遵守的硬性要求（作者明确指定；蓝图、章节计划、写章、改章、验收全程必须遵守，不能忽略、不能改写成相反意思）】\n{}\n\n",
            t
        )
    }
}

/// 没有蓝图时给作者/模型直接套用的固定格式与例子。
pub const NOVEL_BLUEPRINT_TEMPLATE: &str = "时间跨度：从原书结尾/开书的时间与年龄起，到结局经过多久（例：从小满3岁到18岁，跨15年；修仙从入门到成帝跨300年）。\n结局走向：写最终结局（例：阿明接手家族事务，小满考上大学，一家人和好）。\n重要人物成长：\n- 人物名：起止年龄/时间→关键转折（婚姻：和谁结婚；子女：孩子叫什么、成长如何；师承/引导者/关键遭遇）→最终结果\n  （例：小满：3岁→在青云山遇到师父引导→考上大学→18岁成为家里主心骨）\n关键阶段：\n1. 时间/阶段/预计章序：地点｜涉及人物｜遇到谁/发生什么｜结果（推进哪条线）\n  （例：第6-10章·约半年后：县城｜阿明、小满｜阿明接店铺受挫、小满遇到师父｜阿明站稳脚跟、主角踏上修行线）\n建议总章数：只写一个阿拉伯数字（含原书章数的全书总章数）\n";

const NOVEL_BLUEPRINT_NEW_FMT: &str = "【续写蓝图】\n时间跨度：从开书的时间/人物年龄起，到结局经过多久（例：3年/15年；主角从8岁到18岁）；关键阶段和章节必须按这个时间跨度推进，不能把大量章节挤在同一天。\n结局走向：一句话讲清楚最后要走向什么结局（主线怎么收尾、主角和重要人物最终落到什么结果）。\n重要人物成长：\n- 姓名：起止年龄/时间→成长/关键转折（和谁结婚、生了孩子叫什么、孩子成长、师承/引导者/关键遭遇等）→最终结果\n关键阶段：\n1. 时间/阶段/预计章序：地点｜涉及人物｜遇到谁/发生什么｜结果（推进哪条线）\n建议总章数：只写一个阿拉伯数字\n若是无限流/副本/单元剧：关键阶段按每个副本/世界分别写清世界规则、进入方式、主要人物、任务/冲突、时间跨度、离开时的收获与收束。\n说明：作者构想可能很简略；根据类型和构想补全主要人物成长、婚姻/子女、师承/关键遭遇、时间推进、阶段和最终结局；作者明确写到的必须落实，作者写明的否定约束（没有/不出现/禁止/不要/只能/不能/不会/不许）必须原样保留进蓝图，不得删除或改反，没写到的地点、人物、事件由你规划。";

/// 按作者确认过的续写蓝图生成【全书计划】+【章节计划】并保存到 大纲.md。
fn blueprint_with_total(bp: &str, total: u64) -> String {
    let re = Regex::new(r"(?m)^\s*建议总章数[:：].*$").unwrap();
    let line = format!("建议总章数：{}", total);
    if re.is_match(bp) {
        re.replace(bp, line).into_owned()
    } else {
        format!("{}\n{}", bp.trim_end(), line)
    }
}

/// 生成章节计划后，对照续写蓝图和现有设定/人物状态做一次硬约束审查，只改写违规章节行。
fn audit_plan_against_blueprint(
    name: &str,
    blueprint: &str,
    lines: &mut Vec<String>,
) -> Result<usize, String> {
    if lines.is_empty() {
        return Ok(0);
    }
    let d = _novel_dir(name);
    let state_ref = format!(
        "【设定卡】\n{}\n\n【人物状态】\n{}",
        first_n(&_read(&d.join("设定卡.md")), 4000),
        first_n(&_read(&d.join("人物状态.md")), 6000)
    );
    let plan_txt = lines.join("\n");
    let req_blk = novel_requirements_block(name);
    let base = format!(
        "下面是一部小说的【续写蓝图】、现有设定/人物状态、本书必须遵守的硬性要求和刚生成的【章节计划】。请对照蓝图和硬性要求审查章节计划并只改写有问题的章节行：\n\
逐章对照蓝图和硬性要求检查所有偏差：1) 蓝图里的结局走向、重要人物成长/婚姻/子女/师承/关键转折、关键阶段（顺序、预计章序、时间跨度、地点、人物、结果）是否逐条落实；2) 计划是否与蓝图矛盾、擅自改成别的剧情/阶段/结局/人物成长、跳过或挤压阶段、时间或年龄倒退；3) 是否出现蓝图/作者明确禁止、限定或写明“没有/不出现/不要/不能/只能/不会/不许”的人物类型、身份、关系、事件；4) 是否为了凑场面新增了蓝图+现有设定/人物状态里都没有的角色（包括路人、司机、医生、老师、同学等）。\n\
优先级：本书必须遵守的硬性要求最高；其次是作者最终覆盖保存的续写蓝图；设定卡/人物状态里与蓝图冲突的旧走向、旧阶段、旧结局一律以蓝图为准，不得沿用。\n\
改写要求：凡有上述偏差的章节行都改写，使计划严格对齐蓝图；只能用蓝图或现有设定/人物状态里已有的角色，删掉违规角色或换成已有角色/改成不需要该角色的写法；没问题章节不要改；不要改章节号。\n\
只输出需要改写的章节行，每行一条，格式照原样：「第N章 章名｜事件：…｜情绪：…｜钩子：…」；没有任何需要改写就只输出「无」。不要解释、不要正文。\n\n{}\n\n【续写蓝图】\n{}\n\n{}\n\n【章节计划】\n{}",
        req_blk.trim(),
        blueprint.trim(),
        state_ref,
        plan_txt
    );
    let existing_nos: HashSet<u64> = lines.iter().filter_map(|l| lead_num(l.trim())).collect();
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新只输出需要改写的章节行，或输出「无」。",
                base, last_err
            )
        };
        let r = match chat_semantic_auto(&q, SYS_PROMPT, MAX_OUT, 0.2) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("模型调用失败：{}", e);
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err = format!("模型没吐出内容（finish={}）", r.finish);
            continue;
        }
        if r.finish == "length" {
            last_err = "审查输出被截断（finish=length）".to_string();
            continue;
        }
        let txt = r.text.trim();
        if txt == "无" || txt.starts_with("无\n") || txt.starts_with("无。") {
            return Ok(0);
        }
        let mut fixes: HashMap<u64, String> = HashMap::new();
        for raw in txt.lines() {
            let ln = raw.trim().trim_start_matches(['-', '*', '·', '、', ' ']);
            let Some(no) = lead_num(ln) else { continue };
            if existing_nos.contains(&no)
                && (ln.contains('｜') || ln.contains('|'))
                && ln.contains('章')
            {
                fixes.insert(no, ln.to_string());
            }
        }
        if fixes.is_empty() {
            last_err = "没有返回可解析的章节计划修正行".to_string();
            continue;
        }
        let n = fixes.len();
        for line in lines.iter_mut() {
            if let Some(no) = lead_num(line.trim()) {
                if let Some(fix) = fixes.get(&no) {
                    *line = fix.clone();
                }
            }
        }
        return Ok(n);
    }
    Err(format!(
        "章节计划对照蓝图校验失败：{}",
        if last_err.is_empty() {
            "模型没有返回可用结果".to_string()
        } else {
            last_err
        }
    ))
}

/// floor_no：已经写到的章号（新书=0，导入=原书章数）；forced_total=作者指定总章数（可空）。
pub fn generate_plan_from_blueprint(
    name: &str,
    blueprint: &str,
    floor_no: u64,
    forced_total: Option<u64>,
    progress: &mut dyn FnMut(&str, f64),
) -> Result<String, String> {
    let bp = blueprint.trim();
    if bp.is_empty() {
        return Err("续写蓝图是空的".to_string());
    }
    let d = _novel_dir(name);
    let chs = novel_chapters(name);
    let mut last_tail = String::new();
    if floor_no > 0 {
        if let Some(last) = chs.last() {
            last_tail = last_n(_read(last).trim(), 1200);
        }
    }
    let start_no = floor_no + 1;
    let state_cards = format!(
        "【设定卡】\n{}\n\n【人物状态】\n{}\n\n【前情摘要】\n{}\n\n【故事线】\n{}\n\n",
        _read(&d.join("设定卡.md")),
        _read(&d.join("人物状态.md")),
        _read(&d.join("前情摘要.md")),
        _novel_plot_card(&d, 3000)
    );
    let tail_blk = if last_tail.is_empty() {
        String::new()
    } else {
        format!(
            "【上一章正文结尾·最高优先级事实】（第 {} 章实际写到了这里）\n{}\n\n",
            floor_no, last_tail
        )
    };
    let arch = novel_archive_block(name, 9);
    let plan_fmt = NOVEL_PLAN_FMT.replace(
        "从下一章开始往下排 10 章",
        &format!("从第 {} 章开始往下排 10 章", start_no),
    );
    let hinted_total = forced_total.or_else(|| {
        Regex::new(r"建议总章数[:：]\s*(\d+)")
            .ok()
            .and_then(|re| re.captures(bp))
            .and_then(|c| c.get(1))
            .and_then(|m| m.as_str().parse::<u64>().ok())
    });
    let plan_mode = match hinted_total {
        Some(t) if t > 0 && t as usize > NOVEL_BIG_BOOK_CHAPS => format!(
            "本书规划总章数 {} 章（第{}章完结），属于大书：全书计划/分卷请按每卷约 50～100 章拆分并标清起止章，关键阶段标注阶段/预计章序；本次仍只从第 {} 章起往下排 10 章，后续按卷分段继续细化，不要把全书塞进一次输出，但结局必须落在第 {} 章。\n\n",
            t, t, start_no, t
        ),
        Some(t) if t > 0 => format!(
            "本书规划总章数 {} 章（第{}章完结），属于小书：按总章数排，本次从第 {} 章起往下排 10 章（不足 10 章就排到第 {} 章），结局必须落在第 {} 章。\n\n",
            t, t, start_no, t, t
        ),
        _ => String::new(),
    };
    let prompt = crate::prompts::render(
        &crate::novel::novel_root(),
        "plan_from_blueprint",
        &[
            ("name", name.to_string()),
            ("blueprint", bp.to_string()),
            ("state_cards", state_cards),
            ("last_tail", tail_blk),
            ("archive", arch),
            ("plan_fmt", plan_fmt),
        ],
    );
    let bp_override = "本次的【续写蓝图】是作者最终确认/覆盖保存的版本，优先级高于旧记忆卡、旧故事线、旧大纲和旧章节计划：如果设定卡、人物状态、前情摘要、故事线或旧计划与新蓝图有冲突，一律以新蓝图为准，不得沿用旧蓝图/旧计划/旧记忆中的不同走向、阶段、人物成长或结局；蓝图的结局走向、重要人物成长（婚姻/子女/师承/关键转折）、关键阶段（含时间/预计章序）必须逐条落实到本次【全书计划】和【章节计划】。\n\n";
    let prompt = format!(
        "{}{}{}{}{}{}\n\n",
        novel_style_prompt_block(name),
        plan_mode,
        novel_requirements_block(name),
        bp_override,
        NOVEL_CONSTRAINT_RULE,
        prompt
    );
    progress("正在按续写蓝图排大纲与章节计划…", 0.3);
    let mut out = String::new();
    let mut last_err = String::new();
    for attempt in 0..2 {
        let ask = if attempt == 0 {
            prompt.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新输出完整的【全书计划】和【章节计划】两段；章节计划必须从第 {} 章起，每章一行可解析的任务单行（「第N章 章名｜事件：…｜情绪：…｜钩子：…」），至少要有第 {} 章这一行；不要只写全书计划，也不能中途截断。",
                prompt, last_err, start_no, start_no
            )
        };
        let r = match chat_semantic_auto(&ask, SYS_PROMPT, MAX_OUT, 0.5) {
            Ok(r) => r,
            Err(e) => return Err(format!("模型调用失败：{}", e)),
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err = format!("模型没写出大纲（{}）", novel_blank_reason(&r));
            continue;
        }
        if r.finish == "length" {
            last_err = format!("输出到上限被截断（finish=length，{} token）", r.tokens);
            continue;
        }
        let text = r.text.trim().to_string();
        let sec_chk = sections(&text, &["全书计划", "章节计划"]);
        let mut pm_chk = sec_chk.get("全书计划").cloned().unwrap_or_default();
        if let Some(t) = forced_total {
            let re_total = Regex::new(r"(?m)^(\s*总章数[:：])\s*\d+").unwrap();
            if re_total.is_match(&pm_chk) {
                pm_chk = re_total
                    .replace(&pm_chk, format!("${{1}}{}", t))
                    .into_owned();
            } else {
                pm_chk = format!("总章数：{}\n{}", t, pm_chk);
            }
        }
        let cm_chk = sec_chk.get("章节计划").cloned().unwrap_or_default();
        if pm_chk.trim().is_empty() || cm_chk.trim().is_empty() {
            last_err = "缺少【全书计划】或【章节计划】段".to_string();
            continue;
        }
        let test_cl = novel_plan_clean(&pm_chk, &cm_chk, floor_no);
        let lines_ok = test_cl["lines"]
            .as_array()
            .map(|a| !a.is_empty())
            .unwrap_or(false);
        if !lines_ok {
            last_err = format!(
                "没有可解析的章节计划行（必须从第 {} 章起逐章一行）",
                start_no
            );
            continue;
        }
        out = text;
        break;
    }
    if out.is_empty() {
        return Err(if last_err.is_empty() {
            "模型没交出可用的全书计划/章节计划".to_string()
        } else {
            last_err
        });
    }
    let sec = sections(&out, &["全书计划", "章节计划"]);
    let mut pm_str = sec.get("全书计划").cloned().unwrap_or_default();
    if let Some(t) = forced_total {
        let re_total = Regex::new(r"(?m)^(\s*总章数[:：])\s*\d+").unwrap();
        if re_total.is_match(&pm_str) {
            pm_str = re_total
                .replace(&pm_str, format!("${{1}}{}", t))
                .into_owned();
        } else {
            pm_str = format!("总章数：{}\n{}", t, pm_str);
        }
    }
    let cm_str = sec.get("章节计划").cloned().unwrap_or_default();
    if pm_str.trim().is_empty() && cm_str.trim().is_empty() {
        return Err("模型没按【全书计划】【章节计划】输出".to_string());
    }
    let mut cl = novel_plan_clean(&pm_str, &cm_str, floor_no);
    if cl["total"].is_null() {
        let t = floor_no + 30;
        cl["total"] = json!(t);
        let blk_old = cl["block"].as_str().unwrap_or("").to_string();
        cl["block"] = json!(format!("总章数：{}\n{}", t, blk_old));
    }
    if let Some(total) = cl["total"].as_u64() {
        let mut seen: HashSet<u64> = HashSet::new();
        if let Some(arr) = cl["lines"].as_array_mut() {
            arr.retain(|v| {
                let Some(no) = lead_num(v.as_str().unwrap_or("")) else {
                    return false;
                };
                no > floor_no && no <= total && seen.insert(no)
            });
        }
    }
    let mut cl_lines: Vec<String> = cl["lines"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|v| v.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let cl_block = cl["block"].as_str().unwrap_or("").to_string();
    if cl_lines.is_empty() && cl_block.trim().is_empty() {
        return Err("模型没给出可用的全书计划和章节计划".to_string());
    }
    if !cl_lines.is_empty() {
        progress("正在对照蓝图检查章节计划硬约束…", 0.42);
        audit_plan_against_blueprint(name, bp, &mut cl_lines)?;
    }
    let extra = cl_lines.join("\n");
    let pb = if cl_block.trim().is_empty() {
        None
    } else {
        Some(cl_block.as_str())
    };
    let ec = if extra.trim().is_empty() {
        None
    } else {
        Some(extra.as_str())
    };
    novel_outline_set(name, pb, ec);
    let new = novel_plan(name);
    Ok(format!(
        "续写计划（总章数 {}，排到第 {} 章）",
        new["total"]
            .as_u64()
            .map(|x| x.to_string())
            .unwrap_or_else(|| "未定".to_string()),
        new["planned_max"].as_u64().unwrap_or(0)
    ))
}

/// 按当前已保存的续写蓝图校准未写章节计划：逐行做模型审查，只替换被改写的计划行。
pub fn novel_plan_align_blueprint(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String) {
    let bp = novel_blueprint_read(name);
    if bp.trim().is_empty() {
        return (
            false,
            "还没有续写蓝图：先在「续写蓝图…」里写/确认蓝图，再按蓝图校准章节计划".to_string(),
        );
    }
    let rows = novel_plan_rows(name);
    let mut lines: Vec<String> = rows
        .iter()
        .filter(|r| !r["written"].as_bool().unwrap_or(false))
        .filter_map(|r| r["line"].as_str().map(|x| x.trim().to_string()))
        .filter(|x| lead_num(x).is_some())
        .collect();
    if lines.is_empty() {
        return (
            false,
            "还没有未写的章节计划行：先点「细化章节计划…」生成，再按蓝图校准".to_string(),
        );
    }
    progress("正在按当前续写蓝图逐章校准章节计划…", 0.3);
    let before = lines.clone();
    match audit_plan_against_blueprint(name, &bp, &mut lines) {
        Ok(_) => {
            let mut changed = 0usize;
            let mut errs: Vec<String> = Vec::new();
            for (old, new) in before.iter().zip(lines.iter()) {
                if old.trim() == new.trim() {
                    continue;
                }
                if let Some(no) = lead_num(old.trim()) {
                    let (ok, msg) = novel_plan_put_line(name, no as i64, new);
                    if ok {
                        changed += 1;
                    } else {
                        errs.push(format!("第{}章：{}", no, msg));
                    }
                }
            }
            if !errs.is_empty() {
                return (
                    false,
                    format!(
                        "按蓝图校准有 {} 章写回失败：{}",
                        errs.len(),
                        errs.join("；")
                    ),
                );
            }
            if changed == 0 {
                (
                    true,
                    "章节计划与当前续写蓝图一致，没有需要改的章节".to_string(),
                )
            } else {
                (
                    true,
                    format!(
                        "已按当前续写蓝图校准 {} 章章节计划（只改未写章节行）",
                        changed
                    ),
                )
            }
        }
        Err(e) => (false, format!("按蓝图校准章节计划失败：{}", e)),
    }
}

// ---------------------------------------------------------------- 7030

/// 旧版 `_novel_memory_prompt`：导入的书反推长期记忆的提示词。
pub fn _novel_memory_prompt(
    name: &str,
    parts: &[(String, String)],
    material: &str,
    cont: bool,
    author_idea: &str,
) -> String {
    let material: String = if material.is_empty() {
        String::new()
    } else {
        _novel_feed_material(material)
    };
    let mut titles = parts
        .iter()
        .enumerate()
        .map(|(i, (t, _b))| format!("第{}章：{}", i + 1, t))
        .collect::<Vec<_>>()
        .join("\n");
    let _ = &mut titles;
    let head = parts
        .get(0)
        .map(|p| first_n(&p.1, 4000))
        .unwrap_or_default();
    let tail_keep = if !material.is_empty() {
        8000usize
    } else {
        6000usize
    };
    let tail_take = parts.len().saturating_sub(3);
    let tail_joined = parts[tail_take..]
        .iter()
        .map(|(_t, b)| last_n(b, tail_keep))
        .collect::<Vec<_>>()
        .join("\n\n");
    let tail = last_n(&tail_joined, 18000);
    let mut out = String::new();
    out.push_str(&novel_genre_line(Some(name), None));
    out.push_str(&format!(
        "《{}》是一本已经写完/写断的小说，现在要接着它往下续写。\n
下面是它的原文摘录，请反推出这本书的长期记忆，供续写时使用。\n\n",
        name
    ));
    out.push_str(&novel_requirements_block(name));
    if !material.is_empty() {
        out.push_str(&format!(
            "【逐章素材（多线程一本一本问回来的，没整理过，重复和矛盾都在里面）】\n{}\n\n",
            material
        ));
    }
    if cont {
        let nparts = parts.len();
        out.push_str(&format!(
            "【原书现状】原书共 {} 章，这 {} 章已经是写完的正文，不要重写；续写从第 {} 章开始。续写蓝图只规划第 {} 章之后的内容；建议总章数写全书总章数（含原书已写的 {} 章）。\n\n",
            nparts, nparts, nparts + 1, nparts + 1, nparts
        ));
        let idea_s = if author_idea.trim().is_empty() {
            "（作者没写，由你按原书和人物走向合理规划）"
        } else {
            author_idea.trim()
        };
        out.push_str(&format!(
            "【作者对续写的大概想法（可能很简略；明确写到的必须落实，没写到的地方由你结合原书和类型补全）】\n{}\n\n{}\n\n",
            idea_s, NOVEL_CONSTRAINT_RULE
        ));
    }
    let n_sections = if cont { 5 } else { 4 };
    out.push_str(&format!(
        "【开头（世界观与主要人物出场）】\n{}\n\n\
【全部章节目录】\n{}\n\n\
【结尾原文（续写要接住这里）】\n{}\n\n\
【续写蓝图里的「重要人物成长」与「关键阶段」归属规则（必须遵守）】\n\
- 重要人物成长必须一人一条，以「- 姓名：」开头；姓名照【逐章素材】或原文里的标准姓名，绝不把两个人合并、改名或把一个角色的经历/关系/婚姻/子女/师承/遭遇/最终结果写到另一个角色名下。\n\
- **写重要人物成长时，优先以【逐章素材】里每个人物的「人物线：- 姓名：…」为依据**：人物线写的是谁的遭遇/变化就只能写到谁名下；「内容」只是整章概括，多人概括里如果和人物线冲突，以人物线为准，不能从概括里把其他人的动作拆给这个角色；人物线没有提到的经历不要补到某个人身上。\n\
- 每一条成长/转折都必须能在【逐章素材】或原文中找到明确出现这个人名的依据；能写出处就写「（第N章）」；素材只说「他/她/对方/那人」或称谓分不清是谁时，不要猜给某个角色，宁可不写或标「待定」，也不能串人。\n\
- 关键阶段的「涉及人物」和「遇到谁/发生什么」也按同样归属：谁做的事、谁的结果就写谁，不要把甲的事件写成乙的事件。\n\n\
【所有记忆卡和蓝图的人物归属硬规则（必须遵守）】\n\
- 人物状态：每人一块只写这个人的状态/经历/关系/目标，不能把别人的经历、关系、子女、师承、后果写进这一块；\n\
- 前情摘要/故事线：写事件必须用原文/逐章素材里明确的标准姓名，写清谁做了什么；不能因为多人在同一段里就把甲做的事写成乙做的；\n\
- 逐章素材里用「他/她/对方/那人」或称谓分不清是谁时，不要猜测归属；宁可不写或写待定，也不能串人；\n\
- 续写蓝图的关键阶段和重要人物成长同样按人名归属，优先采用逐章素材的「人物线」；\n\
严格按下面 {} 个小标题输出，标题各占一行，不要输出别的内容：\n
【设定卡】\n世界观、时代、地点、力量/社会规则、主要势力、这本书的写法和腔调，\
每条一行，只写原文里真的出现过的，不要编。\n
【人物状态】\n每人一块，格式：\n## 姓名\n- 性别：…（原文没直说时按称呼/代词/身份/关系上下文推断「男」或「女」；完全无依据写「不详」）\n- 年龄：…（结尾时的年龄或出生年；原文没明说时按身份/辈分/亲属/学校/工作/时间线推断约数或范围，如「约30岁」「16-18岁」；完全无依据写「不详」）\n- 身份：…\n- 位置：…\n
- 状态：[进行中] 具体事实（第N章）\n- 状态：[未开始] 计划/约定（第N章）\n
- 状态：[已终结] 或 [不可逆] 具体事实（第N章）\n
- 目标：…\n- 关系：…\n
只写结尾时的最新状态；死了或退场的用 [已终结]/[不可逆] 标清；\
事实尽量带章号（第N章），拿不准就不要编章号。\
**人物状态里的性别和年龄不要因为原文没明说就整项留空：必须根据上下文合理推断补全（性别写男/女，年龄写约数或范围，不要编造精确事实），只有完全没有任何线索才写「不详」；设定卡仍只写原文出现过的，不要编设定。**\n
【前情摘要】\n按时间顺序讲清楚到结尾为止发生过什么，保留所有没揭晓的伏笔、\
约定、悬念和人物动机，不超过 1500 个汉字。\n
{}\n
{}",
        head, titles, tail, n_sections, NOVEL_PLOT_FMT,
        if cont { NOVEL_BLUEPRINT_IMPORT_FMT } else { "" }
    ));
    if !cont {
        out = out.replace(
            "现在要接着它往下续写。",
            "现在只反推已有长期记忆（不规划后续续写）。",
        );
    }
    out
}

// ---------------------------------------------------------------- 7077

/// 导入时模型对原书是否已完结的判断（续写计划文本里第一行「已完结：是」）。
pub fn _import_plan_judged_finished(plan_txt: &str) -> bool {
    Regex::new(r"(?m)^\s*(?:已)?完结[:：]\s*是")
        .unwrap()
        .is_match(plan_txt)
}

/// 旧版 `_novel_import_memory`：导入的书让模型反推四张卡；续写时先生成可编辑的续写蓝图，
/// 作者确认后按蓝图生成全书计划+章节计划。
pub fn _novel_import_memory(
    name: &str,
    parts: &[(String, String)],
    progress: &mut dyn FnMut(&str, f64),
    material: &str,
    cont: bool,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
) -> (bool, String) {
    let prompt = _novel_memory_prompt(name, parts, material, cont, author_idea);
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.4) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("模型调用失败，没生成记忆（finish=出错：{}）", e),
            );
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!(
                "{}，没生成记忆（finish={}）",
                novel_blank_reason(&r),
                r.finish
            ),
        );
    }
    let sec = sections(
        &r.text,
        &[
            "设定卡",
            "人物状态",
            "前情摘要",
            "故事线",
            "续写蓝图",
            "续写计划",
        ],
    );
    let mut got: Vec<String> = Vec::new();
    for (key, fn_) in [
        ("设定卡", "设定卡.md"),
        ("人物状态", "人物状态.md"),
        ("前情摘要", "前情摘要.md"),
        ("故事线", "故事线.md"),
    ] {
        if let Some(val) = sec.get(key) {
            if !val.is_empty() {
                let body = if key == "人物状态" {
                    novel_state_fmt(val)
                } else {
                    val.clone()
                };
                let _ = _write(
                    &_novel_dir(name).join(fn_),
                    &format!("# {}\n\n{}\n", key, body),
                );
                got.push(format!("{} {} 字", key, ch_len(&body)));
            }
        }
    }
    if got.is_empty() {
        return (
            false,
            format!(
                "模型没按小标题输出，一张卡都没解析出来（finish={}）",
                r.finish
            ),
        );
    }
    let blueprint_raw = sec
        .get("续写蓝图")
        .cloned()
        .unwrap_or_default()
        .trim()
        .to_string();
    let plan_txt = sec
        .get("续写计划")
        .cloned()
        .unwrap_or_default()
        .trim()
        .to_string();
    if cont && !blueprint_raw.is_empty() {
        if _import_plan_judged_finished(&blueprint_raw) {
            let tmpl = "总章数：\n结局：\n分卷：\n\n（AI 判断原书已经完结，没有规划后续。若要接着写，请按上面格式手动补全书计划，再去「章节计划」子标签补章节计划。）";
            novel_outline_set(name, Some(tmpl), None);
            got.push("AI 判断原书已完结，未规划后续".to_string());
        } else {
            // 重读任务没有确认回调时，已有蓝图优先保留；首次导入/新书走作者确认。
            let existing = novel_blueprint_read(name);
            let draft = if blueprint_cb.is_none() && !existing.is_empty() {
                existing
            } else {
                blueprint_raw.clone()
            };
            progress("正在等待作者确认续写蓝图…", 0.25);
            let Some(final_bp) = blueprint_after_confirm(&draft, author_idea, blueprint_cb) else {
                return (false, "已取消：续写蓝图没确认".to_string());
            };
            let (_, bmsg) = novel_blueprint_save(name, &final_bp);
            got.push(bmsg);
            match generate_plan_from_blueprint(name, &final_bp, parts.len() as u64, None, progress)
            {
                Ok(s) => got.push(s),
                Err(e) => got.push(format!("续写计划没排出来：{}", e)),
            }
        }
    } else if cont && !plan_txt.is_empty() {
        // 兼容旧模型只交【续写计划】的输出：走旧解析，不丢计划。
        if _import_plan_judged_finished(&plan_txt) {
            let tmpl = "总章数：\n结局：\n分卷：\n\n（AI 判断原书已经完结，没有规划后续。若要接着写，请按上面格式手动补全书计划，再去「章节计划」子标签补章节计划。）";
            novel_outline_set(name, Some(tmpl), None);
            got.push("AI 判断原书已完结，未规划后续".to_string());
        } else {
            let pm_str: String = match plan_txt
                .find("总章数：")
                .or_else(|| plan_txt.find("总章数:"))
            {
                Some(i) => {
                    let rest = &plan_txt[i..];
                    let tail_re = Regex::new(r"\ns*【章节计划】").unwrap();
                    match tail_re.find(rest) {
                        Some(m) => rest[..m.start()].to_string(),
                        None => rest.to_string(),
                    }
                }
                None => String::new(),
            };
            let cm_str: String = match plan_txt.find("【章节计划】") {
                Some(i) => {
                    let rest = &plan_txt[i + "【章节计划】".len()..];
                    rest.trim_start().to_string()
                }
                None => String::new(),
            };
            let mut cl = novel_plan_clean(&pm_str, &cm_str, parts.len() as u64);
            if cl["total"].is_null() {
                let t = parts.len() as u64 + 30;
                cl["total"] = json!(t);
                let blk_old = cl["block"].as_str().unwrap_or("").to_string();
                cl["block"] = json!(format!("总章数：{}\n{}", t, blk_old));
            }
            let cl_lines: Vec<String> = cl["lines"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|v| v.as_str().unwrap_or("").to_string())
                        .collect()
                })
                .unwrap_or_default();
            let cl_block = cl["block"].as_str().unwrap_or("").to_string();
            if !cl_lines.is_empty() || !cl_block.is_empty() {
                let extra = cl_lines.join("\n");
                let pb = if cl_block.is_empty() {
                    None
                } else {
                    Some(cl_block.as_str())
                };
                let ec = if extra.is_empty() {
                    None
                } else {
                    Some(extra.as_str())
                };
                novel_outline_set(name, pb, ec);
                let new = novel_plan(name);
                got.push(format!(
                    "续写计划（总章数 {}，排到第 {} 章）",
                    new["total"].as_u64().unwrap_or(0),
                    new["planned_max"].as_u64().unwrap_or(0)
                ));
            }
        }
    }
    if !cont {
        let tmpl = "总章数：\n结局：\n分卷：\n\n（导入时选了不续写：想要续写就按上面格式把全书计划补全；再到「章节计划」子标签点「写计划全文…」或「插一行」补章节计划，之后可用「按原话拆」「补任务单」让模型整理。）";
        novel_outline_set(name, Some(tmpl), None);
        got.push("不续写：大纲模板已写入（总章数/结局/分卷待补）".to_string());
    }
    (true, got.join("；"))
}

// ---------------------------------------------------------------- 7114–7187 补摘要底座

/// 旧版 `novel_sum_batches`：把要补摘要的章分成批（不把一章拆开）。
/// 返回 [(这一批第一章的章号, [(章号, 章名, 正文节选), …]), …]。
pub fn novel_sum_batches(
    parts: &[(String, String)],
    titles: &[String],
    max_chars: usize,
    chap_chars: usize,
    last: usize,
    max_items: Option<usize>,
) -> Vec<(usize, Vec<(usize, String, String)>)> {
    let start = if last != 0 {
        parts.len().saturating_sub(last)
    } else {
        0
    };
    let mut out: Vec<(usize, Vec<(usize, String, String)>)> = Vec::new();
    let mut cur: Vec<(usize, String, String)> = Vec::new();
    let mut n_chars = 0usize;
    let mut first = start + 1;
    let blank_re = Regex::new(r"\n{3,}").unwrap();
    for i in start..parts.len() {
        let raw = parts[i].1.as_str();
        let body: String = first_n(blank_re.replace_all(raw, "\n\n").trim(), chap_chars);
        let too_many = max_items.map(|m| m > 0 && cur.len() >= m).unwrap_or(false);
        if !cur.is_empty() && (n_chars + ch_len(&body) > max_chars || too_many) {
            out.push((first, std::mem::take(&mut cur)));
            n_chars = 0;
            first = i + 1;
        }
        let ti = if i < titles.len() {
            titles[i].clone()
        } else {
            String::new()
        };
        cur.push((i + 1, ti, body.clone()));
        n_chars += ch_len(&body);
    }
    if !cur.is_empty() {
        out.push((first, cur));
    }
    out
}

/// 旧版 `novel_sum_name`：截章名别截在半句话上（能在标点处收就在标点处收）。
pub fn novel_sum_name(s: &str, limit: usize) -> String {
    let ws = Regex::new(r"\s+").unwrap();
    let t: String = ws.replace_all(s.trim(), "").into_owned();
    let chars: Vec<char> = t.chars().collect();
    if chars.len() <= limit {
        return t;
    }
    let cut: Vec<char> = chars[..limit].to_vec();
    let mut i: i64 = -1;
    for c in ['，', '、', ',', '；', ';', '。'] {
        if let Some(p) = cut.iter().rposition(|x| *x == c) {
            if (p as i64) > i {
                i = p as i64;
            }
        }
    }
    let kept: String = if i >= 6 {
        cut[..i as usize].iter().collect()
    } else {
        cut.iter().collect()
    };
    kept.trim_end_matches(|c| "，、,；;。".contains(c))
        .to_string()
}

fn sum_num_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"^(?:第\s*)?[0-9零一二三四五六七八九十百千两]{1,8}\s*[、.．,，:：)）]\s*")
            .unwrap()
    })
}

/// 旧版 `^\(?(\d{1,3})\)?\s*[、.．)）]\s*(?=第\s*\d+\s*章)` 的手写版。
fn strip_num_prefix_before_chapter(ln: &str) -> String {
    let chars: Vec<char> = ln.chars().collect();
    let mut i = 0usize;
    if i < chars.len() && chars[i] == '(' {
        i += 1;
    }
    let d0 = i;
    while i < chars.len() && chars[i].is_ascii_digit() && i - d0 < 3 {
        i += 1;
    }
    if i == d0 || (i < chars.len() && chars[i].is_ascii_digit()) {
        return ln.to_string();
    }
    if i < chars.len() && chars[i] == ')' {
        i += 1;
    }
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    if i < chars.len() && "、.．)）".contains(chars[i]) {
        i += 1;
    } else {
        return ln.to_string();
    }
    while i < chars.len() && chars[i].is_whitespace() {
        i += 1;
    }
    // lookahead: 第\s*\d+\s*章
    let mut j = i;
    if j < chars.len() && chars[j] == '第' {
        j += 1;
        while j < chars.len() && chars[j].is_whitespace() {
            j += 1;
        }
        let d1 = j;
        while j < chars.len() && chars[j].is_ascii_digit() {
            j += 1;
        }
        if j > d1 {
            while j < chars.len() && chars[j].is_whitespace() {
                j += 1;
            }
            if j < chars.len() && chars[j] == '章' {
                return chars[i..].iter().collect();
            }
        }
    }
    ln.to_string()
}

/// 旧版 `novel_sum_parse`：把模型交回来的一批章摘要解析成 {章号: (章名, 一句话)}。
pub fn novel_sum_parse(txt: &str, nos: &HashSet<usize>) -> BTreeMap<usize, (String, String)> {
    let mut got: BTreeMap<usize, (String, String)> = BTreeMap::new();
    let mut loose: Vec<(String, String)> = Vec::new();
    let re_full = Regex::new(r"^第\s*(\d+)\s*章[\s·、:：]*(.*?)[：:]\s*(.+)$").unwrap();
    let re_short = Regex::new(r"^第\s*(\d+)\s*章[\s·、:：]*(.+)$").unwrap();
    for raw_ln in txt.split('\n') {
        let t = raw_ln.trim();
        if t.is_empty() {
            continue;
        }
        let ln = t.trim_start_matches(|c: char| {
            c == '-' || c == '*' || c == '•' || c == '·' || c.is_whitespace()
        });
        let ln = strip_num_prefix_before_chapter(ln);
        if let Some(c) = re_full.captures(&ln) {
            let no: usize = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
            if nos.contains(&no) {
                let name = novel_sum_name(
                    c.get(2).map(|m| m.as_str()).unwrap_or(""),
                    NOVEL_SUM_NAME_CHARS,
                );
                let one = first_n(c.get(3).map(|m| m.as_str()).unwrap_or("").trim(), 60);
                got.insert(no, (name, one));
                continue;
            }
        }
        if let Some(c) = re_short.captures(&ln) {
            let no: usize = c.get(1).and_then(|m| m.as_str().parse().ok()).unwrap_or(0);
            if nos.contains(&no) {
                let one = first_n(c.get(2).map(|m| m.as_str()).unwrap_or("").trim(), 60);
                got.insert(no, (String::new(), one));
                continue;
            }
        }
        if ln.contains('：') || ln.contains(':') {
            let (a, b) = match ln.find(['：', ':']) {
                Some(i) => (
                    ln[..i].to_string(),
                    ln[i + ln[i..].chars().next().map(|c| c.len_utf8()).unwrap_or(1)..].to_string(),
                ),
                None => (ln.clone(), String::new()),
            };
            loose.push((
                novel_sum_name(&sum_num_re().replace(&a, ""), NOVEL_SUM_NAME_CHARS),
                first_n(b.trim(), 60),
            ));
        } else {
            loose.push((String::new(), first_n(&sum_num_re().replace(&ln, ""), 60)));
        }
    }
    let mut free: Vec<usize> = nos
        .iter()
        .copied()
        .filter(|n| !got.contains_key(n))
        .collect();
    free.sort();
    let mut idx = 0usize;
    for item in loose {
        if idx >= free.len() {
            break;
        }
        got.insert(free[idx], item);
        idx += 1;
    }
    got
}

// ---------------------------------------------------------------- 7190

/// 旧版 `plot_refresh_happened`：把故事线卡的「已发生」整节换成按大纲【已写章节】重建的结果。
pub fn plot_refresh_happened(name: &str) -> usize {
    let p = _novel_dir(name).join("故事线.md");
    let txt = _read(&p);
    let hap = plot_happened(name, 40);
    if txt.trim().is_empty() || hap.is_empty() {
        return 0;
    }
    let head_re = Regex::new(r"(?m)^已发生\s*[:：]").unwrap();
    let Some(hm) = head_re.find(&txt) else {
        return 0;
    };
    let start = hm.start();
    let next_re = Regex::new(r"(?m)^(?:主线|在跑的线索|下一章接点)\s*[:：]").unwrap();
    let end = next_re
        .find_at(&txt, hm.end())
        .map(|m| m.start())
        .unwrap_or(txt.len());
    let new = format!("{}已发生：\n{}\n{}", &txt[..start], hap, &txt[end..]);
    if new != txt {
        let out = if new.ends_with('\n') {
            new
        } else {
            format!("{}\n", new)
        };
        let _ = _write(&p, &out);
        return hap.split('\n').filter(|x| !x.trim().is_empty()).count();
    }
    0
}

// ---------------------------------------------------------------- 7210–7220

/// 旧版 `novel_chapter_no`：从 `第008章·xxx.md` 这种文件名里取章号；取不出来返回 None。
pub fn novel_chapter_no(path: &Path) -> Option<i64> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^第\s*(\d+)\s*章").unwrap());
    let stem = path.file_stem()?.to_string_lossy().into_owned();
    re.captures(&stem)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse().ok())
}

/// 旧版 `_prewrite_dir`：`.写前/第NNN章`。
pub fn _prewrite_dir(name: &str, n: u64) -> PathBuf {
    _novel_dir(name)
        .join(NOVEL_PREWRITE)
        .join(format!("第{:03}章", n))
}

// ---------------------------------------------------------------- 7223

/// 旧版 `novel_cleanup_partial`：取消/失败后清掉这次操作留下的临时件（只删没做完的）。
pub fn novel_cleanup_partial(name: &str) -> String {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return String::new();
    }
    let mut gone: Vec<String> = Vec::new();
    let mark = d.join(".导入中");
    if mark.is_file() {
        let trash = novel_root().join(TRASH).join("未完成");
        let _ = std::fs::create_dir_all(&trash);
        let dst = trash.join(format!("{}.{}", name, stamp_short()));
        let _ = std::fs::remove_file(&mark);
        if fs_move(&d, &dst).is_ok() {
            return "没做完的导入".to_string();
        }
    }
    let n: u64 = match novel_context(name)["next_no"].as_u64() {
        Some(x) => x,
        None => 0,
    };
    if n != 0 {
        let snap = d.join(NOVEL_PREWRITE).join(format!("第{:03}章", n));
        if snap.is_dir() {
            let prefix = format!("第{:03}章", n);
            let chd = d.join("章节");
            let mut has = false;
            if chd.is_dir() {
                if let Ok(rd) = std::fs::read_dir(&chd) {
                    has = rd
                        .filter_map(|e| e.ok())
                        .any(|e| e.file_name().to_string_lossy().starts_with(&prefix));
                }
            }
            if !has {
                let _ = std::fs::remove_dir_all(&snap);
                gone.push("动笔前快照".to_string());
            }
        }
    }
    let chd = d.join("章节");
    if chd.is_dir() {
        if let Ok(rd) = std::fs::read_dir(&chd) {
            for e in rd.filter_map(|e| e.ok()) {
                let fn_ = e.file_name().to_string_lossy().into_owned();
                if fn_.starts_with(".tmp") {
                    if std::fs::remove_file(e.path()).is_ok() {
                        gone.push("临时文件".to_string());
                    }
                }
            }
        }
    }
    gone.join("、")
}

// ---------------------------------------------------------------- 7275

/// 旧版 `novel_drop_empty_book`：新建作品失败/取消时，空壳移进 回收站/未完成/。
pub fn novel_drop_empty_book(name: &str) -> String {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return String::new();
    }
    if d.join("大纲.md").is_file()
        || d.join("章节计划.md").is_file()
        || !novel_chapters(name).is_empty()
    {
        return String::new();
    }
    let trash = novel_root().join(TRASH).join("未完成");
    let _ = std::fs::create_dir_all(&trash);
    let dst = trash.join(format!("{}.{}", name, stamp_short()));
    match fs_move(&d, &dst) {
        Ok(_) => "；没建完的空书已移到 回收站/未完成/".to_string(),
        Err(_) => String::new(),
    }
}

// ---------------------------------------------------------------- 7294

/// 旧版 `novel_snapshot_before_write`：动笔前把会随这一章变的卡整张存一份。
pub fn novel_snapshot_before_write(name: &str, n: u64) -> bool {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return false;
    }
    let dst = _prewrite_dir(name, n);
    let _ = std::fs::create_dir_all(&dst);
    let mut files: Vec<String> = SNAP_CARDS.iter().map(|s| s.to_string()).collect();
    files.push("novel.json".to_string());
    files.push(CKPT_FILE.to_string());
    for fn_ in files {
        let p = d.join(&fn_);
        if p.is_file() {
            copy2(&p, &dst.join(&fn_));
        }
    }
    if let Some(a0) = novel_cast_anchor(name) {
        let cp = style_cast_file(&a0);
        if cp.is_file() {
            copy2(&cp, &dst.join("_人物表.json"));
        }
    }
    true
}

// ---------------------------------------------------------------- 7314

/// 旧版 `novel_refresh_prewrite`：手动保存卡/大纲/人物表后，同步进最新一章的动笔前快照。
pub fn novel_refresh_prewrite(name: &str, files: &[&str], cast: bool) -> bool {
    let d = _novel_dir(name);
    let mut nos: Vec<u64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as u64))
        .collect();
    if nos.is_empty() {
        return false;
    }
    nos.sort();
    let snap = _prewrite_dir(name, *nos.last().unwrap());
    if !snap.is_dir() {
        return false;
    }
    let mut got: Vec<String> = Vec::new();
    for fn_ in files {
        let p = d.join(fn_);
        if p.is_file() {
            copy2(&p, &snap.join(fn_));
            got.push((*fn_).to_string());
        }
    }
    if cast {
        if let Some(a0) = novel_cast_anchor(name) {
            let cp = style_cast_file(&a0);
            if cp.is_file() {
                copy2(&cp, &snap.join("_人物表.json"));
                got.push("人物表".to_string());
            }
        }
    }
    !got.is_empty()
}

// ---------------------------------------------------------------- 7339

/// 旧版 `_novel_restore_prewrite`：删章时动笔前留过快照就整张还原 → 还原了几样。
pub fn _novel_restore_prewrite(name: &str, n: u64) -> usize {
    let d = _novel_dir(name);
    let snap = _prewrite_dir(name, n);
    if !snap.is_dir() {
        return 0;
    }
    let mut got: Vec<String> = Vec::new();
    let mut files: Vec<String> = SNAP_CARDS.iter().map(|s| s.to_string()).collect();
    files.push("novel.json".to_string());
    files.push(CKPT_FILE.to_string());
    for fn_ in files {
        let p = snap.join(&fn_);
        if p.is_file() {
            copy2(&p, &d.join(&fn_));
            got.push(fn_);
        }
    }
    let cp = snap.join("_人物表.json");
    if cp.is_file() {
        if let Some(a0) = novel_cast_anchor(name) {
            copy2(&cp, &style_cast_file(&a0));
            got.push("人物表".to_string());
        }
    }
    if !got.is_empty() {
        act_log(
            "小说工坊",
            &format!(
                "《{}》删第 {} 章，记忆按动笔前快照整张还原：{}",
                name,
                n,
                got.join("、")
            ),
        );
    }
    got.len()
}

// ---------------------------------------------------------------- 7363

/// 旧版 `_prune_stale_prewrite`：删章之后，把比这一章大、正文却已经不存在的快照清掉。
pub fn _prune_stale_prewrite(name: &str, above: u64) -> Vec<u64> {
    let d = _novel_dir(name);
    let root = d.join(NOVEL_PREWRITE);
    if !root.is_dir() {
        return Vec::new();
    }
    let mut have: HashSet<u64> = HashSet::new();
    let chd = d.join("章节");
    if chd.is_dir() {
        if let Ok(rd) = std::fs::read_dir(&chd) {
            let re = Regex::new(r"^第\s*(\d+)\s*章").unwrap();
            for e in rd.filter_map(|e| e.ok()) {
                let fn_ = e.file_name().to_string_lossy().into_owned();
                if let Some(c) = re.captures(&fn_) {
                    if let Some(no) = c.get(1).and_then(|m| m.as_str().parse::<u64>().ok()) {
                        have.insert(no);
                    }
                }
            }
        }
    }
    let mut gone: Vec<u64> = Vec::new();
    let re_full = Regex::new(r"^第\s*(\d+)\s*章$").unwrap();
    let mut names: Vec<String> = std::fs::read_dir(&root)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    for fn_ in names {
        let Some(c) = re_full.captures(&fn_) else {
            continue;
        };
        let Some(k) = c.get(1).and_then(|m| m.as_str().parse::<u64>().ok()) else {
            continue;
        };
        if k <= above || have.contains(&k) {
            continue;
        }
        let p = root.join(&fn_);
        if p.is_dir() {
            let _ = std::fs::remove_dir_all(&p);
            gone.push(k);
        }
    }
    gone
}

// ---------------------------------------------------------------- 7399

/// 旧版 `novel_rollback_chapter`：删章回退 ＋ 回退完再对一遍账。
pub fn novel_rollback_chapter(name: &str, path: &Path) -> (bool, String) {
    let (ok, msg) = _novel_rollback_chapter_raw(name, path);
    let mut msg = msg;
    let nxt: Option<u64> = novel_context(name)["next_no"].as_u64();
    let rm = novel_audit_residue(name, nxt);
    if !rm.is_empty() {
        msg = if msg.is_empty() {
            rm
        } else {
            format!("{}；{}", msg, rm)
        };
    }
    (ok, msg)
}

/// 删一章：只允许删最新一章；先把正文挪进 回收站/（hard=false）或彻底删掉，
/// 再回退记忆卡/人物表/伏笔/分镜等（旧界面删章口径）。
pub fn novel_delete_chapter(name: &str, path: &Path, hard: bool) -> (bool, String) {
    let Some(this) = novel_chapter_no(path) else {
        return (
            false,
            "文件名里没有章号（得是 第008章·xxx.md 这种），程序不知道要回退第几章的记忆"
                .to_string(),
        );
    };
    let chs = novel_chapters(name);
    let Some(max_no) = chs.iter().filter_map(|p| novel_chapter_no(p)).max() else {
        return (false, format!("《{}》还没有章节", name));
    };
    if this != max_no {
        return (
            false,
            format!(
                "只能删最新一章（这本书现在最新是第 {} 章），第 {} 章后面还有正文。\n
要删它就先把它后面的章一章一章删掉——中间抽掉一章会留下编号空缺，\
记忆卡也回不到写它之前的状态。",
                max_no, this
            ),
        );
    }
    if !path.is_file() {
        return (false, format!("找不到这一章的正文文件：{}", path.display()));
    }
    let d = _novel_dir(name);
    let base = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem = base.strip_suffix(".md").unwrap_or(&base).to_string();
    let move_msg = if hard {
        if let Err(e) = std::fs::remove_file(path) {
            return (false, format!("删正文文件失败：{e}"));
        }
        format!("{} 已彻底删除（没进回收站）", stem)
    } else {
        let trash = d.join(TRASH);
        if let Err(e) = std::fs::create_dir_all(&trash) {
            return (false, format!("建回收站目录失败：{e}"));
        }
        let mut dst = trash.join(&base);
        let mut k = 2usize;
        while dst.exists() {
            dst = trash.join(format!("{}.{}.md", stem, k));
            k += 1;
        }
        if let Err(e) = std::fs::rename(path, &dst) {
            return (false, format!("{} 挪进回收站失败：{e}", stem));
        }
        format!("{} 已挪到 回收站/", stem)
    };
    let (ok, msg) = novel_rollback_chapter(name, path);
    let joined = if msg.is_empty() {
        move_msg
    } else {
        format!("{}\n{}", move_msg, msg)
    };
    (ok, joined)
}

#[cfg(test)]
mod import_state_tests {
    use super::*;

    #[test]
    fn import_prompt_requests_new_state_card_format() {
        let parts = vec![("第1章".to_string(), "正文".to_string())];
        let p = _novel_memory_prompt("测试书", &parts, "", true, "");
        assert!(p.contains("## 姓名"));
        assert!(p.contains("- 状态：[进行中]"));
        assert!(p.contains("每人一块"));
        assert!(!p.contains("每个人物一行"));
    }

    #[test]
    fn import_prompt_without_continuation_omits_plan() {
        let parts = vec![("第1章".to_string(), "正文".to_string())];
        let off = _novel_memory_prompt("测试书", &parts, "", false, "");
        assert!(!off.contains("【续写蓝图】"));
        assert!(!off.contains("总章数："));
        assert!(off.contains("不规划后续续写"));
        let on = _novel_memory_prompt("测试书", &parts, "", true, "");
        assert!(on.contains("【续写蓝图】"));
        assert!(on.contains("总章数："));
    }

    #[test]
    fn import_prompt_embeds_author_idea_and_blueprint() {
        let parts = vec![("第1章".to_string(), "正文".to_string())];
        let p = _novel_memory_prompt("测试书", &parts, "", true, "阿明接家业；小满最后考上大学");
        assert!(p.contains("阿明接家业；小满最后考上大学"));
        assert!(p.contains("【续写蓝图】"));
        assert!(p.contains("时间跨度"));
        assert!(p.contains("【原书现状】原书共 1 章"));
        assert!(p.contains("重要人物成长"));
        assert!(p.contains("关键阶段"));
        assert!(p.contains("作者想法里明确写到的人物"));
    }

    #[test]
    fn import_plan_judged_finished_parses() {
        assert!(_import_plan_judged_finished("已完结：是\n"));
        assert!(!_import_plan_judged_finished("已完结：否\n总章数：50\n"));
        assert!(!_import_plan_judged_finished(""));
        let parts = vec![("第1章".to_string(), "正文".to_string())];
        let on = _novel_memory_prompt("测试书", &parts, "", true, "");
        assert!(on.contains("已完结：是"));
        assert!(on.contains("已完结：否"));
    }

    #[test]
    fn import_state_card_falls_back_to_new_block_format() {
        let old = "张三｜男｜学生｜学校｜正常｜想毕业｜父子｜无";
        let fmt = novel_state_fmt(old);
        assert!(fmt.contains("## 张三"));
        assert!(fmt.contains("- 状态：正常"));
    }
}
