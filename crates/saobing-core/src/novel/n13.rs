//! 旧版 llama-console.py 11266–11880 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

// ---------------------------------------------------------------- 本片常量（旧版 11258–11262、11717–11719 段）

/// 旧版 `NOVEL_EXPAND_KEEP`：整章扩写后原文句子保留率下限。
pub const NOVEL_EXPAND_KEEP: f64 = 0.25;

/// 旧版 `NOVEL_END_SLACK`：结尾锚点之后还多出这么多字，才算"写到下一章去了"。
pub const NOVEL_END_SLACK: usize = 60;

/// 旧版 `NOVEL_END_MIN`：当锚点的句子至少这么长（去掉标点空白）。
pub const NOVEL_END_MIN: usize = 8;

/// 旧版 `NOVEL_END_MATCH_MIN`：换了说法时最少要对上这么多字。
pub const NOVEL_END_MATCH_MIN: usize = 16;

/// 旧版 `NOVEL_END_TAIL`：原文结尾那几句得落在新稿的后半篇。
pub const NOVEL_END_TAIL: f64 = 0.5;

/// 旧版 `NOVEL_ASK_MAX`：一次最多问几条。
pub const NOVEL_ASK_MAX: usize = 5;

/// 旧版 `NOVEL_ASK_MARK`：写进人物状态卡的口径用这个标记。
pub const NOVEL_ASK_MARK: &str = "[作者确认]";

/// 旧版 `NOVEL_REQ_EV_MATCH`（12878 行）：证据比对的宽松度（私有副本，免得跨模块依赖）。
const NOVEL_REQ_EV_MATCH: f64 = 0.6;

/// 旧版 `NOVEL_POLISH_PER_SCENE`（2952 行，True）：整章润色按场逐场润。
const NOVEL_POLISH_PER_SCENE: bool = true;

/// 旧版 `NOVEL_POLISH_REWRITE`（2988 行，True）：按场润允许改写句子。
const NOVEL_POLISH_REWRITE: bool = true;

fn sent_split_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[。！？!?…\n]+").unwrap())
}

fn end_note_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"结尾|末尾|收尾|钩子|结局|最后一[段句场章]|往下写|续写|接着写").unwrap()
    })
}

fn sep_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\n[ \t]*\n").unwrap())
}

fn nl_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\n").unwrap())
}

fn cut_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#"[。！？!?…]+[”」』"]?|\n"#).unwrap())
}

// ---------------------------------------------------------------- 文本小工具

fn chars_head(a: &str, n: usize) -> String {
    a.chars().take(n).collect()
}

fn chars_tail(a: &str, n: usize) -> String {
    let total = a.chars().count();
    if total <= n {
        return a.to_string();
    }
    a.chars().skip(total - n).collect()
}

/// 字节位置 → 字符下标。

/// 字符下标 → 字节位置（越界给结尾）。
fn byte_at_ch(s: &str, ci: usize) -> usize {
    s.char_indices().nth(ci).map(|(b, _)| b).unwrap_or(s.len())
}

fn round3(x: f64) -> f64 {
    (x * 1000.0).round() / 1000.0
}

fn polish_debug() -> bool {
    matches!(std::env::var_os("NOVEL_POLISH_DEBUG"), Some(v) if !v.is_empty())
}

// ---------------------------------------------------------------- 函数

/// 旧版 `novel_end_anchor`：这一章的"章尾锚点"：原文最后几句（去掉标点空白），
/// 从最后一句往前给。太短的句子不当锚点。
pub fn novel_end_anchor(body: &str, sents: usize) -> Vec<String> {
    let mut ss: Vec<String> = sent_split_re()
        .split(body)
        .map(|s| _req_norm(s))
        .filter(|s| ch_len(s) >= NOVEL_END_MIN)
        .collect();
    if sents > 0 && ss.len() > sents {
        ss = ss.split_off(ss.len() - sents);
    }
    ss.reverse();
    ss
}

/// 旧版 `_novel_flat_map`：归一化串＋每个字在原文里的下标：匹配到的位置要能换算回原文去切。
pub fn _novel_flat_map(s: &str) -> (String, Vec<usize>) {
    let mut flat = String::new();
    let mut idx: Vec<usize> = Vec::new();
    for (i, c) in s.char_indices() {
        if c.is_ascii_alphanumeric() || ('\u{4e00}'..='\u{9fff}').contains(&c) {
            flat.push(c);
            idx.push(i);
        }
    }
    (flat, idx)
}

/// 旧版 `_novel_end_find`：锚点在稿子里最后一次出现的位置＋对上多少字，找不到给 None。
/// 位置用归一化串的**字符下标**表述（与旧版同口径，调用方用 `_novel_flat_map` 的下标换算回原文）。
pub fn _novel_end_find(a: &str, flat: &str) -> Option<(usize, usize)> {
    if let Some(b) = flat.rfind(a) {
        return Some((ch_pos(flat, b), ch_len(a)));
    }
    let alen = ch_len(a);
    if alen == 0 {
        return None;
    }
    let need = NOVEL_END_MATCH_MIN.max(((alen as f64) * NOVEL_REQ_EV_MATCH) as usize);
    let start = alen - 1;
    if start < need {
        return None;
    }
    for l in (need..=start).rev() {
        for piece in [chars_tail(a, l), chars_head(a, l)] {
            if let Some(b) = flat.rfind(&piece) {
                return Some((ch_pos(flat, b), l));
            }
        }
    }
    None
}

/// 旧版 `novel_split_end`：把整章切成（结尾之前的全部, 结尾那一段）——补写要插在结尾**之前**。
pub fn novel_split_end(text: &str, anchors: &[String]) -> (String, String) {
    let t = text.trim_end().to_string();
    let mut seps: Vec<usize> = sep_re().find_iter(&t).map(|m| m.start()).collect();
    if seps.is_empty() {
        seps = nl_re().find_iter(&t).map(|m| m.start()).collect();
    }
    if seps.is_empty() {
        return (t, String::new());
    }
    let mut k = seps.len() - 1;
    let mut by_anchor = false;
    if !anchors.is_empty() {
        let (flat, idx) = _novel_flat_map(&t);
        for a in anchors {
            let Some(m) = _novel_end_find(a, &flat) else {
                continue;
            };
            let orig = idx.get(m.0).copied().unwrap_or(t.len());
            let earlier: Vec<usize> = seps.iter().copied().filter(|&s| s < orig).collect();
            if !earlier.is_empty() {
                k = earlier.len() - 1;
                by_anchor = true;
            }
            break;
        }
    }
    if !by_anchor && ch_len(&_req_norm(&t[seps[k]..])) < 12 && k >= 1 {
        k -= 1; // 末行只是"……"或一句短对话，往前多取一段当结尾
    }
    let head = t[..seps[k]].trim_end().to_string();
    let end = t[seps[k]..].trim().to_string();
    if ch_len(&_req_norm(&head)) >= 40 {
        (head, end)
    } else {
        (t, String::new())
    }
}

/// 旧版 `novel_end_cut`：结尾之后多写的那截砍掉，砍在句末。→ (正文, 砍掉的字数, 锚点找到没有)。
pub fn novel_end_cut(new: &str, anchors: &[String]) -> (String, usize, bool) {
    let (flat, idx) = _novel_flat_map(new);
    if flat.is_empty() || anchors.is_empty() {
        return (new.to_string(), 0, false);
    }
    let flen = ch_len(&flat);
    for a in anchors {
        let Some(m) = _novel_end_find(a, &flat) else {
            continue;
        };
        if (m.0 as f64) < (flen as f64) * (1.0 - NOVEL_END_TAIL) {
            continue;
        }
        let end = m.0 + m.1;
        if flen.saturating_sub(end) <= NOVEL_END_SLACK {
            return (new.to_string(), 0, true);
        }
        let b = idx[end - 1];
        let mut stop = b + new[b..].chars().next().map(|c| c.len_utf8()).unwrap_or(0);
        if let Some(mm) = cut_re().find(&new[stop..]) {
            stop += mm.end();
        }
        let head = new[..stop].trim_end().to_string();
        let dropped = no_ws_len(&new[stop..]);
        return (head, dropped, true);
    }
    (new.to_string(), 0, false)
}

/// 旧版 `novel_end_kept`：原文那几句结尾还在不在新稿的**篇尾**（后半篇）。
pub fn novel_end_kept(new: &str, anchors: &[String]) -> bool {
    let (flat, _) = _novel_flat_map(new);
    let n = ch_len(&flat);
    let cut = ((n as f64) * (1.0 - NOVEL_END_TAIL)) as usize;
    let tail: &str = if cut >= n {
        ""
    } else {
        &flat[byte_at_ch(&flat, cut)..]
    };
    anchors.iter().any(|a| _novel_end_find(a, tail).is_some())
}

/// 旧版 `novel_end_lost`：砍复读把结尾那一段一起砍掉了没有？砍掉了就交出该接回去的那一段。
pub fn novel_end_lost(body: &str, src: &str, anchors: &[String]) -> String {
    let a: Vec<String> = if anchors.is_empty() {
        novel_end_anchor(src, 3)
    } else {
        anchors.to_vec()
    };
    if a.is_empty() || novel_end_kept(body, &a[..1]) {
        return String::new();
    }
    let end = novel_split_end(src, &a).1;
    if end.is_empty() {
        return String::new();
    }
    let (r0, w0, _) = self_repeat(&end, SELF_GRAM);
    if r0 > SELF_RATE || w0 >= SELF_HITS || tail_degenerate(&end) {
        return String::new();
    }
    end
}

/// 旧版 `novel_end_guarded`：作者自己点名要动结尾（"结尾再狠一点"）时不拦。
pub fn novel_end_guarded(note: &str) -> bool {
    !end_note_re().is_match(note)
}

// ---------------------------------------------------------------- novel_expand_whole（12-05 新口径：整章润色加厚）

struct PolishRes {
    text: String,
    finish: String,
    secs: f64,
    think_only: bool,
}

fn polish_res(c: Chat) -> PolishRes {
    PolishRes {
        text: c.text,
        finish: c.finish,
        secs: c.secs,
        think_only: c.think_only,
    }
}

/// 旧版 `novel_expand_whole`：第一版字数不够＝拿整章**润色加厚**：场景、情感、事件顺序和
/// 最后一句都不变，用上一章的文笔把每一场写得更足。
/// → (True, 新正文, stats) / (False, 为什么不落盘, {})。
pub fn novel_expand_whole(
    name: &str,
    n: i64,
    body: &str,
    words: u64,
    note: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String, Value) {
    let old_words: u64 = no_ws_len(body) as u64;
    let anchors: Vec<String> = novel_end_anchor(body, 3);
    let c = novel_context(name);
    let state_txt = jstr(c.get("人物状态"));
    let setting_str = jstr(c.get("设定卡"));
    let prev_summary = jstr(c.get("前情摘要"));
    let plot_str = jstr(c.get("故事线"));
    let state_fmt = novel_state_fmt(&state_txt);
    let phint = novel_plan_hint(name, n, None);
    let (skill_blk, _skill_info) = novel_skill_block(name, true);
    let task_now = novel_plan_task_of(name, n, None);
    // 整章扩写共用同一张分镜表：有表就替代场景账块（他 12-04 批的四处共用）
    let sb = novel_storyboard(name, n, words as i64, false, "");
    let task_events: Vec<String> = task_now
        .as_ref()
        .and_then(|t| t.get("events"))
        .and_then(|e| e.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let task_moods: Vec<String> = task_now
        .as_ref()
        .and_then(|t| t.get("moods"))
        .and_then(|m| m.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    let task_hook = task_now
        .as_ref()
        .and_then(|t| t.get("hook"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let (sb_blk, _sb_info) = novel_storyboard_block(&sb, &task_events, &task_moods, &task_hook);
    let tl_canon = timeline_block(name, n);
    let tl_blk = if tl_canon.is_empty() {
        novel_timeline_block(name, n, 10)
    } else {
        tl_canon
    }; // 时间线：挨着【上一章全文】注入
    let (scene_blk0, _scene_info) = novel_scene_block(name, n, task_now.as_ref(), &c);
    let scene_blk = if !sb_blk.is_empty() {
        sb_blk
    } else {
        scene_blk0
    };
    let hook_last = novel_hook_last_line(task_now.as_ref());
    // 整章扩写也是写章：取素材走同一条新口径（拆类目→首标签→随机抽），库空时块为空串。
    let genre = novel_meta(name)
        .get("genre")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let pick = style_pick_for_chapter(
        cur_port() != 0,
        &phint,
        note,
        &state_txt,
        30,
        200,
        None,
        None,
        None,
        Some(name),
        &genre,
    );
    let pick_block = jstr(pick.get("block"));
    let pick_report = jstr(pick.get("report"));
    act_log(
        "小说工坊",
        &format!("‖ 文笔参考（整章扩写第 {} 章）：{}", n, pick_report),
    );
    let (prev, _prev_note): (String, String) = novel_prev_chapter_block(name, n, 8000);
    // 扩写不另起炉灶：按"这一章现在多少字 vs 目标多少字"沿用改章那套说法判定。
    let (act, _ab) = revise_act(old_words, words);
    let (cast_block, cast_info) = novel_cast_block(name, note, &phint, &state_txt, &prev, body);
    let (_h, end_now0) = novel_split_end(body, &[]);
    let end_now = if end_now0.is_empty() {
        tail_chars(body.trim_end(), 200)
    } else {
        end_now0
    };
    let plot_line = {
        let p = plot_no_hook(&plot_no_leads(&plot_no_other(&plot_str)));
        if p.is_empty() {
            "（没有）".to_string()
        } else {
            p
        }
    };
    // 12-05 新口径：第一版字数不够＝拿整章用上一章的文笔**润色加厚**。
    let polish_prompt = |draft: &str, prev_got: u64, short_of: u64| -> String {
        let dw = no_ws_len(draft) as u64;
        let extra: String = if short_of != 0 {
            // 12-05 二改：上一遍比第一版还短——点名这不是加厚，每一场都要比上一遍多写
            format!(
                "上一遍只润到 {} 字，比第一版的 {} 字还短——这不是加厚。\
这一遍每一场都要比上一遍多写，至少写到 {} 字。\n",
                short_of, old_words, words
            )
        } else if prev_got != 0 {
            format!(
                "上一遍只润到 {} 字——每一场再写足一些：动作、对白、感官、心理\
再加一层，事件、先后顺序和最后一句照旧一个都不动。\n",
                prev_got
            )
        } else {
            String::new()
        };
        let slack = (words as f64 * WORDS_SLACK) as u64;
        let note_t = note.trim();
        let mut p = String::new();
        p.push_str(&format!(
            "下面是《{}》第 {} 章的第一版全文（{} 字）。\n",
            name, n, dw
        ));
        p.push_str(
            "这是这一章已经写定的版本：事件、场景、情感、先后顺序和**最后一句**都已经定了。\n",
        );
        p.push_str(&format!(
            "作者要这一章写到 {} 字，现在只有 {} 字——不是情节没写完，",
            words, dw
        ));
        p.push_str("是每一场写得太薄。\n\n");
        p.push_str(&phint);
        p.push_str(&scene_blk);
        p.push_str(&format!(
            "【设定卡】\n{}\n\n【人物当前状态】\n{}\n",
            setting_str, state_fmt
        ));
        p.push_str("（标 [未开始] 的只是计划/约定，不能当成已经发生来写；");
        p.push_str("[进行中]/[已终结]/[不可逆] 才是既成事实。）\n");
        // 旧版这里写的是 `+ "\n{cast_block}"`（不是 f-string），照原样逐字保留。
        p.push_str("\n{cast_block}");
        p.push_str(&format!("【前情摘要】\n{}\n\n", prev_summary));
        p.push_str(&format!("【故事线】\n{}\n\n", plot_line));
        p.push_str("下面是上一章的全文，文风、称呼、场景以此为准。\n");
        p.push_str(&format!(
            "【上一章全文】\n{}\n\n",
            if prev.is_empty() {
                "（这是第一章，没有上文）"
            } else {
                prev.as_str()
            }
        ));
        p.push_str(&novel_style_std_line(&prev));
        p.push_str(&tl_blk);
        p.push_str(&format!("【这一章的第一版全文】\n{}\n\n", draft));
        p.push_str(&format!(
            "【这一章的最后一句——润完必须停在这句上】\n{}\n\n",
            end_now
        ));
        if !note_t.is_empty() {
            p.push_str(&format!("【作者对这一章的要求】\n{}\n\n", note_t));
        }
        p.push_str(&novel_requirements_block(name));
        p.push_str(&extra);
        p.push_str("【整章润色】这是这一章的第一版，请用上一章的文笔把整章重新写一遍：");
        p.push_str("每一场、每个情绪、事件顺序和最后一句都不变，只在每一场里把动作、对白、");
        p.push_str(&format!(
            "感官、心理写得更足，字数从 {} 加到约 {} 字",
            dw, words
        ));
        p.push_str(&format!("（封顶 {} 字，含标点，到顶就收尾）。\n", slack));
        p.push_str("**不是在结尾后面续写，也不是插一段。**\n\n");
        p.push_str(&pick_block);
        p.push_str(&skill_blk);
        p.push_str("改写规则：\n");
        p.push_str(&format!(
            "1. 第一行只写「第{}章 章名」，第二行开始就是正文，不要输出解释或大纲。\n",
            n
        ));
        p.push_str(&format!("2. 【字数是硬指标】正文写到 {} 字左右，", words));
        p.push_str(&format!("封顶 {} 字（含标点），到顶就收尾；", slack));
        p.push_str(&format!(
            "少于 {} 字就是没完成。以正文汉字数为准。\n",
            words
        ));
        p.push_str("3. 交回来必须是**完整的一章**：开头怎么开、中间每件事的先后、最后停在哪一句，");
        p.push_str("都跟第一版一模一样，只是每一场更厚。");
        p.push_str("不许只写一半就停笔，不许把情节挪到下一章。\n");
        p.push_str("4. 人物姓名、称呼、性格、能力、关系必须和【人物当前状态】完全一致；");
        p.push_str("称呼只用关系表「甲称乙」里的词，不许把亲属称谓安到别人身上。\n");
        p.push_str("5. 不许新增重复场面：同一句对话、同一个提问、同一个动作整章只能出现一次；第一版已经问过、教过、做过的，不要换个说法再写一遍；只把原有场面写细，不许在别处复制一场。\n");
        p.push_str("6. 一口气连续写完，不要中途停下征求意见，不要写「字数统计」这类说明，");
        p.push_str("不要用「一个字一个省略号」那种写法，不要复述前情。\n");
        p.push_str("※ 去掉文艺腔：抒情句、用比喻／意象装气氛的句子、堆四字成语的句子，改成直白的叙述或对话；");
        p.push_str("插写的新句子也别用比喻，整章别比上一章更文艺。\n");
        p.push_str("7. 只输出这一章的正文，只用简体中文。");
        p
    };
    // 结构闸要用的分镜事件原话：任务单里有就照抄任务单（跟分镜表同一套原话）
    let mut gate_events: Vec<String> = task_now
        .as_ref()
        .and_then(|t| t.get("events"))
        .and_then(|e| e.as_array())
        .map(|a| {
            a.iter()
                .map(|x| x.as_str().unwrap_or("").to_string())
                .collect()
        })
        .unwrap_or_default();
    if gate_events.is_empty() {
        gate_events = sb
            .get("rows")
            .and_then(|r| r.as_array())
            .map(|rows| {
                rows.iter()
                    .map(|r| {
                        r.get("event")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .to_string()
                    })
                    .collect()
            })
            .unwrap_or_default();
    }
    // 整章重写比写新章更吃预算：撞上限先加大 1024 重试一次，还不行就放弃——半章比短章更糟。
    let budget: u64 = MAX_OUT
        .min(super::budget(words.max(old_words)) + 512)
        .min(super::token_cap(words, false));
    let mut secs: f64 = 0.0;
    let mut cutn: usize = 0;
    let mut rounds: u64 = 0;
    let mut endcut: usize = 0;
    let mut short_pass: u64 = 0; // 12-05 二改：第一遍比第一版短的字数（≠0＝正在为它补润第二遍）
    let mut draft: String = body.to_string();
    let mut dw: u64 = old_words;
    let mut ov_self: f64 = 0.0;
    let mut kept_orig: Vec<usize> = Vec::new(); // 按场润时哪几场没润厚、保留了第一版那一场
    let sb_rows: Vec<Value> = sb
        .get("rows")
        .and_then(|r| r.as_array())
        .cloned()
        .unwrap_or_default();
    let tasks_moods: &Vec<String> = &task_moods;

    let polish_once = |draft_in: &str,
                       short_of: u64,
                       progress: &mut dyn FnMut(&str, f64),
                       kept_orig: &mut Vec<usize>,
                       rounds: u64,
                       dw_now: u64|
     -> Result<PolishRes, String> {
        let draft = draft_in;
        // 按场润（12-05 三改）：每一场单独一趟、给这一场明确的字数目标，最后一场必须停在原结尾上。
        let mut parts = draft.splitn(2, '\n');
        let first_part = parts.next().unwrap_or("");
        let rest = parts.next();
        let (title, body0): (&str, &str) = match rest {
            Some(b) => (first_part, b),
            None => ("", draft),
        };
        let spans: Vec<Option<(usize, usize)>> =
            if !gate_events.is_empty() && NOVEL_POLISH_PER_SCENE {
                novel_scene_spans(body0, &gate_events)
            } else {
                Vec::new()
            };
        if spans.iter().filter(|s| s.is_some()).count() < 2 {
            let ptext = format!(
                "{}{}",
                polish_prompt(draft, if rounds > 1 { dw_now } else { 0 }, short_of),
                hook_last
            );
            let mut r0 = chat_prose_auto(&ptext, SYS_PROMPT, budget, 0.85, None).map(polish_res)?;
            if r0.finish == "length" && budget + 1024 <= MAX_OUT {
                progress(
                    &format!("整章润色到 {} token 撞了上限，加大预算重试一次…", budget),
                    0.45,
                );
                let ptext2 = format!(
                    "{}{}",
                    polish_prompt(draft, if rounds > 1 { dw_now } else { 0 }, short_of),
                    hook_last
                );
                r0 = chat_prose_auto(
                    &ptext2,
                    SYS_PROMPT,
                    (budget + 1024).min(super::token_cap(words, false)),
                    0.85,
                    None,
                )
                .map(polish_res)?;
            }
            return Ok(r0);
        }
        let bw: Vec<i64> = sb_rows
            .iter()
            .map(|r| r.get("words").map(to_i64_val).unwrap_or(0))
            .collect();
        let tot: i64 = bw.iter().sum();
        let k = spans.len();
        let moods: &Vec<String> = tasks_moods;
        let prev_tail = tail_chars(&prev, 1500);
        let mut out: Vec<String> = Vec::new();
        let mut secs_sum: f64 = 0.0;
        kept_orig.clear();
        let first = spans.iter().filter_map(|s| *s).next();
        if let Some(f) = first {
            if f.0 > 0 {
                out.push(body0[..f.0].to_string()); // 第一场起点之前的话不是哪一场的，原样留住
            }
        }
        for (i, sp_opt) in spans.iter().enumerate() {
            let sp = *sp_opt;
            let seg: String = match sp {
                Some((s, e)) => body0[s..e].to_string(),
                None => String::new(),
            };
            let segw = no_ws_len(&seg) as u64;
            if sp.is_none() || segw < 40 {
                out.push(seg);
                continue;
            }
            let share: f64 = if tot != 0 && i < bw.len() && bw[i] != 0 {
                bw[i] as f64 / tot as f64
            } else {
                1.0 / k as f64
            };
            let tgt: u64 = (((words as f64) * share).trunc() as i64).max(200) as u64;
            let ev: String = gate_events.get(i).cloned().unwrap_or_default();
            let md: String = moods.get(i).cloned().unwrap_or_default();
            let last = i == k - 1;
            let sp_prompt = |prev_got: u64| -> String {
                let mut p = String::new();
                p.push_str(&format!(
                    "下面是《{}》第 {} 章里的一场（第 {} 场，共 {} 场）的第一版（{} 字）。\n",
                    name,
                    n,
                    i + 1,
                    k,
                    segw
                ));
                if !ev.is_empty() {
                    p.push_str(&format!("这一场的事件：{}\n", ev));
                }
                if !md.is_empty() {
                    p.push_str(&format!(
                        "这一场要演的情绪：{}（只演出来，不写出情绪词本身）\n",
                        md
                    ));
                }
                p.push_str(&format!(
                    "作者要整章写到 {} 字，这一场要写到约 {} 字",
                    words, tgt
                ));
                p.push_str(&format!(
                    "（封顶 {} 字）。\n",
                    (tgt as f64 * WORDS_SLACK) as u64
                ));
                if NOVEL_POLISH_REWRITE {
                    p.push_str(
                        "写法：【守住场景、可以改写】——这一场的事件、人物、情绪和先后顺序不变，\
第一句和最后一句不换；原来的句子可以改写、合并或拆开，删掉啰嗦和文艺腔的句子，\
把动作、对白、感官、心理写足；这一场要变厚，不许比第一版短。\
不许新增这一场事件之外的场面，不要重复别的场已经写过的提问、对话或动作。\n",
                    );
                } else {
                    p.push_str(
                        "写法：【原句保留、句间插写】——下面这一场的每一句原话都保留、顺序不变，\
只在句子与句子之间插入新的内容：动作、对白、感官、心理，插进去的要接得上前后句。\
不加新事件、不换人物、不改情绪，这一场的第一句和最后一句不动。\
实测这个模型把\"重新写得更厚\"做成同粒度复述，照这个写法才出得了字。\n",
                    );
                }
                p.push_str(
                    "润的时候不要去写文艺腔：太抒情的、用比喻／意象装气氛的、堆四字成语的句子，\
改成直白的动作或对话；插进来的新句子同样不许比喻、不许成语堆砌，也不加议论和抒情。\n\n",
                );
                p.push_str("下面是上一章的结尾，文风、称呼以此为准。\n");
                p.push_str(&format!(
                    "【上一章结尾】\n{}\n\n",
                    if prev_tail.is_empty() {
                        "（第一章，没有上文）"
                    } else {
                        prev_tail.as_str()
                    }
                ));
                p.push_str(&novel_style_std_line(&prev));
                p.push_str(&format!("【这一场的第一版】\n{}\n\n", seg));
                if last {
                    p.push_str(&format!(
                        "【这一场之后必须停在这一句上——润完的最后一句就是它】\n{}\n\n",
                        end_now
                    ));
                }
                if prev_got != 0 {
                    p.push_str(&format!(
                        "上一遍只写到 {} 字，没有变厚——这一遍至少写到 {} 字。\n",
                        prev_got, tgt
                    ));
                }
                // QCK-285 REQ-005：整章润色的分场趟是独立提示词组装点，同样注入本书硬性要求。
                p.push_str(&novel_requirements_block(name));
                p.push_str(&pick_block);
                p.push_str(&skill_blk);
                p.push_str("只输出这一场润完的正文（原句＋插入的内容，不要标题、不要解释、不要「第几场」字样），简体中文。");
                p
            };
            let suffix = if last { hook_last.as_str() } else { "" };
            let mut rr = chat_prose_auto(
                &format!("{}{}", sp_prompt(0), suffix),
                SYS_PROMPT,
                MAX_OUT.min(super::token_cap(tgt, false) + 256),
                0.8,
                None,
            )
            .map(polish_res)?;
            secs_sum += rr.secs;
            let mut got = no_ws_len(&rr.text) as u64;
            // 原句保留率：句间插写的前提是原句还在；保留率 <60% ＝它把这一场重写了
            // （NOVEL_POLISH_REWRITE 开着就允许改写，不再卡保留率，只卡"不许变短"和末句）
            let mut keep = if got != 0 {
                novel_keep_ratio(&seg, &rr.text)
            } else {
                0.0
            };
            let keep_min: f64 = if NOVEL_POLISH_REWRITE { 0.0 } else { 0.6 };
            if (rr.think_only || got < segw + 20 || keep < keep_min) && short_of == 0 {
                rr = chat_prose_auto(
                    &format!("{}{}", sp_prompt(got), suffix),
                    SYS_PROMPT,
                    MAX_OUT.min(super::token_cap(tgt, false) + 512),
                    0.8,
                    None,
                )
                .map(polish_res)?;
                secs_sum += rr.secs;
                got = no_ws_len(&rr.text) as u64;
                keep = if got != 0 {
                    novel_keep_ratio(&seg, &rr.text)
                } else {
                    0.0
                };
            }
            if rr.think_only || got < segw + 20 || keep < keep_min {
                out.push(seg);
                kept_orig.push(i + 1);
                continue;
            }
            let txt = rr.text.trim().to_string();
            if last && !end_now.is_empty() && !txt.contains(end_now.as_str()) {
                out.push(seg);
                kept_orig.push(i + 1);
                continue;
            }
            out.push(txt);
        }
        let cand = if title.is_empty() {
            out.join("\n\n")
        } else {
            format!("{}\n{}", title, out.join("\n\n"))
        };
        if polish_debug() {
            eprintln!(
                "[按场润] spans={:?} kept_orig={:?} lens={:?}",
                spans,
                kept_orig,
                out.iter().map(|x| x.chars().count()).collect::<Vec<_>>()
            );
        }
        if !kept_orig.is_empty() {
            progress(
                &format!(
                    "按场润色：第 {} 场没润厚，保留第一版那一场",
                    kept_orig
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join("、")
                ),
                0.5,
            );
        }
        Ok(PolishRes {
            text: cand,
            finish: "stop".to_string(),
            secs: secs_sum,
            think_only: false,
        })
    };

    let mut gate_warn = String::new();
    loop {
        rounds += 1;
        let r = match polish_once(
            &draft,
            short_pass,
            &mut *progress,
            &mut kept_orig,
            rounds,
            dw,
        ) {
            Ok(r) => r,
            Err(e) => return (false, e, json!({})),
        };
        secs += r.secs;
        if r.think_only || r.text.trim().is_empty() {
            return (
                false,
                format!(
                    "模型把预算全用在思考上了（finish={}），这一章保持 {} 字没动",
                    r.finish, old_words
                ),
                json!({}),
            );
        }
        if r.finish == "length" {
            return (
                false,
                format!(
                    "整章润色两次都撞上 token 上限（{} token），交回来的是半章。这一章保持 {} 字没动",
                    budget, old_words
                ),
                json!({}),
            );
        }
        let mut cand = fix_title(r.text.trim());
        // 太短＝润没了。地板跟第一版长短挂钩：95 字的底稿润到 177 字不算失败，
        // 真章（几百字往上）照旧 200 字地板。
        let cand_len = no_ws_len(&cand) as u64;
        if cand_len < (old_words + 20).max(60).min(200) {
            return (
                false,
                format!(
                    "整章润色只交回来 {} 字，比原来的 {} 字还少。这一章没动",
                    cand_len, old_words
                ),
                json!({}),
            );
        }
        let (rate, worst, _) = self_repeat(&cand, SELF_GRAM);
        if rate > SELF_RATE || worst >= SELF_HITS || tail_degenerate(&cand) {
            let (c2, cn) = cut_loop(&cand, SELF_GRAM);
            cand = c2;
            cutn += cn;
            // 砍复读是从循环起点一路砍到篇尾，结尾那一段常常跟着没。第一版还在手上，
            // 直接把它的结尾接回来（跟改章那一处同一个规矩 novel_end_lost）。
            let e0 = novel_end_lost(&cand, body, &anchors);
            if !e0.is_empty() {
                cand = format!("{}\n\n{}", cand.trim_end(), e0);
            }
        }
        // 章界闸门：原最后一句逐字落在篇尾，结尾之后多写的那截砍掉并报数；
        // 结尾整个被换掉、推到后面去的，宁可不动也不落盘。
        if !anchors.is_empty() && novel_end_guarded(note) {
            let (c2, ec, hit) = novel_end_cut(&cand, &anchors);
            cand = c2;
            endcut += ec;
            if polish_debug() {
                eprintln!(
                    "[按场润] 章界 cut={} hit={} anchors={:?} len={}",
                    ec,
                    hit,
                    anchors
                        .iter()
                        .map(|a| take_chars(a, 12))
                        .collect::<Vec<_>>(),
                    no_ws_len(&cand)
                );
            }
            if !hit && !novel_end_kept(&cand, &anchors) {
                return (
                    false,
                    format!(
                        "整章润色把这一章的结尾换掉了：原文最后那句在新稿的篇尾找不着（{} 字 → {} 字）——\
它顺着往下写，写到下一章去了。这一章保持第一版没动。再润一次，或者在要求里点名\
「结尾就停在……这件事上」。",
                        old_words,
                        no_ws_len(&cand)
                    ),
                    json!({}),
                );
            }
        }
        let got = no_ws_len(&cand) as u64;
        // 重述闸：跟第一版的 12 字滑窗重合 < 30% ＝另写了一章，不采纳，停在第一版。
        if _style_norm(&cand) == _style_norm(body) {
            ov_self = 1.0;
        } else {
            let (ov, _f) = style_overlap(&cand, &[body.to_string()]);
            ov_self = ov;
        }
        if ov_self < 0.30 {
            return (
                false,
                format!(
                    "整章润色交回来的版本跟第一版的 12 字重合只有 {:.0}%（要 ≥30%）——它不是在润色这一版，是另写了一章。这一章停在第一版没动。",
                    ov_self * 100.0
                ),
                json!({}),
            );
        }
        // 结构闸（12-05 二改：模糊判据只提醒，确定丢失才拒）：第一场、≥2 场、
        // 或最后一场连情绪/地点证据都没有＝真丢场，不采纳；只缺一场＝采纳，报告加一行 ⚠ 提醒目检。
        gate_warn = String::new();
        if !gate_events.is_empty() {
            let rows_opt: Option<&[Value]> = if sb_rows.is_empty() {
                None
            } else {
                Some(sb_rows.as_slice())
            };
            let marks = novel_scene_find(
                &cand,
                &gate_events,
                rows_opt,
                Some(&task_moods),
                Some(&anchors),
            );
            let strict: Vec<bool> = marks
                .iter()
                .map(|a_b_c| a_b_c.0 || a_b_c.1 || a_b_c.2)
                .collect();
            let miss: Vec<usize> = strict
                .iter()
                .enumerate()
                .filter(|(i, s)| !**s && !gate_events[*i].trim().is_empty())
                .map(|(i, _)| i + 1)
                .collect();
            if !miss.is_empty()
                && (miss[0] == 1 || miss.len() >= 2 || miss.contains(&gate_events.len()))
            {
                let idxs = miss
                    .iter()
                    .map(|i| i.to_string())
                    .collect::<Vec<_>>()
                    .join("、");
                let evs_txt = miss
                    .iter()
                    .map(|&i| take_chars(&gate_events[i - 1], 30))
                    .collect::<Vec<_>>()
                    .join("；");
                return (
                    false,
                    format!(
                        "整章润色丢了第 {} 场的事（{}）——润色是把每一场写足，不许把一整场润没了。这一章停在第一版没动。",
                        idxs, evs_txt
                    ),
                    json!({}),
                );
            }
            let soft: Vec<usize> = marks
                .iter()
                .enumerate()
                .filter(|(i, m)| !m.0 && !gate_events[*i].trim().is_empty())
                .map(|(i, _)| i + 1)
                .collect();
            if !soft.is_empty() {
                gate_warn = format!(
                    "第 {} 场在润色版里按字面定位不到（事件原话是抽象说法时常见），请目检这一场在不在",
                    soft.iter()
                        .map(|i| i.to_string())
                        .collect::<Vec<_>>()
                        .join("、")
                );
            }
        }
        // 缩水闸（12-05 二改）：第一遍比第一版短不再直接停——再润一遍（提示词点名
        // "比第一版还短，每一场都要比上一遍多写"），第二遍仍短才停。
        if got < old_words {
            if rounds >= 2 {
                if short_pass != 0 {
                    return (
                        false,
                        format!(
                            "润了两遍：第一遍 {} 字（比第一版短，没要）→第二遍 {} 字，仍短（比第一版的 {} 字还短）——这不是加厚，是把它润没了。这一章停在第一版没动。",
                            short_pass, got, old_words
                        ),
                        json!({}),
                    );
                }
                return (
                    false,
                    format!(
                        "第二遍只润到 {} 字，比第一版的 {} 字还短（比第一版短）——这不是加厚，是把它润没了。这一章停在第一版没动。",
                        got, old_words
                    ),
                    json!({}),
                );
            }
            short_pass = got;
            progress(
                &format!(
                    "润色交回来 {} 字，比第一版的 {} 字还短，再润一遍（每一场都要比上一遍多写）…",
                    got, old_words
                ),
                0.45,
            );
            continue;
        }
        draft = cand;
        dw = got;
        if words.saturating_sub(got) < TOPUP_MIN_LACK || rounds >= 2 {
            break;
        }
        progress(
            &format!(
                "润到 {} 字，离目标 {} 字还差 {} 字，再润一遍（每场再写足一些）…",
                got,
                words,
                words - got
            ),
            0.5,
        );
    }
    if words.saturating_sub(dw) >= TOPUP_MIN_LACK {
        return (
            false,
            format!(
                "润色两遍后 {} 字，还差 {} 字（目标 {} 字）——这个模型润不动这么厚，第一版没动。",
                dw,
                words - dw,
                words
            ),
            json!({}),
        );
    }
    let new = draft;
    let got = dw;
    let kept = novel_keep_ratio(body, &new); // 只当报告数字，不再是硬闸（12-05 口径）
    if !kept_orig.is_empty() {
        let tail = format!(
            "按场润色时第 {} 场没润厚，保留了第一版那一场",
            kept_orig
                .iter()
                .map(|x| x.to_string())
                .collect::<Vec<_>>()
                .join("、")
        );
        gate_warn = if gate_warn.is_empty() {
            tail
        } else {
            format!("{}；{}", gate_warn, tail)
        };
    }
    let stats = json!({
        "secs": secs,
        "was": old_words,
        "got": got,
        "cut": cutn,
        "rounds": rounds,
        "ov": round3(ov_self),
        "endcut": endcut,
        "kept": round3(kept),
        "act": act,
        "short_pass": short_pass,
        "gate_warn": gate_warn,
        "budget": budget,
        "cast": !cast_block.is_empty(),
        "per_scene": true,
        "kept_orig": kept_orig,
        "people": cast_info.get("people").and_then(|v| v.as_array()).map(|a| a.len()).unwrap_or(0),
        "edges": cast_info.get("edges").filter(|v| !v.is_null()).cloned().unwrap_or(json!(0)),
    });
    (true, new, stats)
}

// ---------------------------------------------------------------- 写前问答（12-12）

/// 旧版 `novel_confirm_write`：把作者写前答过的一条口径写进人物状态卡，挂到 who 那一块下面。
pub fn novel_confirm_write(name: &str, no: i64, ans: &str, who: &str) -> (bool, String) {
    let ans = squash_ws(ans);
    if ans.is_empty() {
        return (false, "答案是空的，这一条只这章用".to_string());
    }
    let p = _novel_dir(name).join("人物状态.md");
    let raw = _read(&p); // 备份存盘上原样那份
    let old = novel_state_fmt(&raw);
    if !Regex::new(r"(?m)^##\s+").unwrap().is_match(&old) {
        return (
            false,
            "人物状态卡还不是「一人一块」的格式，这一条只这章用".to_string(),
        );
    }
    let cb = cast_mod::card_blocks(&old);
    let names = cb.order.clone();
    let mut who = take_chars(&squash_ws(who), 20);
    if !names.contains(&who) {
        let near: Vec<&String> = names
            .iter()
            .filter(|x| !who.is_empty() && (x.contains(who.as_str()) || who.contains(x.as_str())))
            .collect();
        if near.len() != 1 {
            let shown = if who.is_empty() {
                "没指明是谁".to_string()
            } else {
                take_chars(&who, 12)
            };
            let names_txt = names.iter().take(6).cloned().collect::<Vec<_>>().join("、");
            let names_txt = if names_txt.is_empty() {
                "空".to_string()
            } else {
                names_txt
            };
            return (
                false,
                format!(
                    "卡上没有「{}」这一块（卡上是：{}），这一条只这章用",
                    shown, names_txt
                ),
            );
        }
        who = near[0].clone();
    }
    let blk = match cb.get(&who) {
        Some(b) => b.to_string(),
        None => return (false, "卡上没有这一块，这一条只这章用".to_string()),
    };
    if blk.contains(&take_chars(&ans, 60)) {
        return (false, "卡上已经有这一条了，没重复写".to_string());
    }
    let line = format!(
        "- 状态：{} {}（第{}章写前，作者确认）",
        NOVEL_ASK_MARK,
        take_chars(&ans, 160),
        no
    );
    let replacement = format!("{}\n{}", blk.trim_end_matches('\n'), line);
    let new = old.replacen(&blk, &replacement, 1);
    let bak = PathBuf::from(format!("{}.bak", p.display()));
    if let Err(e) = _write(&bak, &raw) {
        return (false, e);
    }
    if let Err(e) = _write(&p, &format!("{}\n", new.trim_end_matches('\n'))) {
        return (false, e);
    }
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c))
        .filter(|x| *x != 0)
        .collect();
    if let Some(mx) = nos.iter().copied().max() {
        let snap = _prewrite_dir(name, mx.max(0) as u64).join("人物状态.md");
        if snap.is_file() {
            if let Err(e) = _write(&snap, &new) {
                return (false, e);
            }
        }
    }
    act_log(
        "小说工坊",
        &format!(
            "‖ 写前口径写进卡（第 {} 章）：{} → {}",
            no,
            who,
            take_chars(&ans, 60)
        ),
    );
    (true, format!("已写进人物状态卡「{}」那块", who))
}

/// 旧版 `novel_open_questions`：写前问一句（12-12 他提的）：让模型把这一章它拿不准、
/// 要作者拍板的地方提出来，每条带依据句和 2~3 个候选答案。
/// 交回 [{"q":…, "why":…, "opts":[…], "who":…}]。
pub fn novel_open_questions(
    name: &str,
    no: i64,
    note: &str,
    plan_line: &str,
    card_txt: &str,
    found: Option<&Vec<String>>,
) -> Vec<Value> {
    if cur_port() == 0 {
        return Vec::new();
    }
    let note = note.trim().to_string();
    let plan_line = plan_line.trim().to_string();
    let card_txt = novel_state_fmt(card_txt);
    if plan_line.is_empty() && note.is_empty() && card_txt.trim().is_empty() {
        return Vec::new();
    }
    let mut mech: Vec<String> = Vec::new();
    if let Some(f) = found {
        for s in f {
            let s = squash_ws(s);
            if !s.is_empty() {
                mech.push(take_chars(&s, 300));
            }
        }
    }
    let tw = novel_twin_clash(name, &plan_line, "这一章的计划行");
    if !tw.is_empty() {
        mech.push(tw);
    }
    for s in cast_kin_dangling(&card_txt, &json!({})) {
        let s = s.trim().to_string();
        if !s.is_empty() {
            mech.push(take_chars(&s, 300));
        }
    }
    let mut prev = String::new();
    {
        let (pt, _pn): (String, String) = novel_prev_chapter_block(name, no, 8000);
        prev = tail_chars(&pt, 800);
    }
    let names = cast_mod::card_blocks(&card_txt).order;
    let mech_txt = if mech.is_empty() {
        "（程序没查出冲突）".to_string()
    } else {
        mech.iter()
            .map(|x| format!("- {}", x))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let plan_show = if plan_line.is_empty() {
        "（这一章还没排计划）".to_string()
    } else {
        plan_line.clone()
    };
    let note_tail = tail_chars(&note, 1500);
    let note_show = if note_tail.is_empty() {
        "（没填）".to_string()
    } else {
        note_tail
    };
    let card_tail = tail_chars(&card_txt, 4000);
    let card_show = if card_tail.is_empty() {
        "（空的）".to_string()
    } else {
        card_tail
    };
    let prev_show = if prev.is_empty() {
        "（没有上一章）".to_string()
    } else {
        prev
    };
    let mut q = String::new();
    q.push_str(&format!(
        "下面是《{}》第 {} 章要写的东西。你的任务**不是写这一章**，是找出你写这一章之前\n",
        name, no
    ));
    q.push_str(&format!(
        "拿不准、需要作者拍板的地方，最多 {} 条。\n\n",
        NOVEL_ASK_MAX
    ));
    q.push_str("能问的只有这几类（别的不要问）：\n");
    q.push_str("1. 这一章的计划跟人物状态卡对不上：谁是谁的谁、谁大谁小、有几个人、");
    q.push_str("一个产妇怀一个还是一对；\n");
    q.push_str("2. 计划里没写、但写这一章必须定下来的事：这一章谁在场、这件事排在另一件之前");
    q.push_str("还是之后、同一个人在这一章用哪个称呼；\n");
    q.push_str("3. 下面【程序已经查出来的】那几条，你判断该按哪一头写。\n");
    q.push_str("不要问文笔、不要问风格、不要问「要不要更生动」这种答不出两个互斥选项的。\n\n");
    q.push_str("每条给四样，一样都不能少：\n");
    q.push_str("- \"q\"：一句话问清楚，要能直接二选一或者答是/否，不要「你觉得呢」；\n");
    q.push_str(
        "- \"why\"：你为什么要问这一条。**只能抄下面给你的原文**（这一章的计划、人物状态卡、",
    );
    q.push_str("上一章结尾、程序查出来的那几条）；抄不到就老实写「（没抄到，是我推的）」，");
    q.push_str("不要自己编一句像证据的话；\n");
    q.push_str("- \"opts\"：2~3 个候选答案，每个不超过 25 字，互相排斥、能直接当选，");
    q.push_str("第一个写你建议的那个；\n");
    q.push_str("- \"who\"：这一条牵涉的人物姓名，**必须从【人物状态卡】的块标题里照抄一个**");
    q.push_str("（## 后面那个词），牵涉不到具体人就留空字符串。\n\n");
    q.push_str("只输出 JSON 数组，**第一个字符就得是 [**，不要 markdown 代码块、不要解释：\n");
    q.push_str("[{\"q\":\"…\",\"why\":\"…\",\"opts\":[\"…\",\"…\"],\"who\":\"…\"}]\n");
    q.push_str("一条都没有就输出 []。拿不准值不值得问就别问——凑数的条目会挤掉真问题。\n\n");
    q.push_str("【这一章的计划】\n");
    q.push_str(&plan_show);
    q.push_str("\n\n【作者填的本章要求】\n");
    q.push_str(&note_show);
    q.push_str("\n\n");
    q.push_str(&novel_requirements_block(name));
    q.push_str("【人物状态卡】\n");
    q.push_str(&card_show);
    q.push_str("\n\n【上一章结尾】\n");
    q.push_str(&prev_show);
    q.push_str("\n\n【程序已经查出来的】\n");
    q.push_str(&mech_txt);
    q.push('\n');
    let r = match chat_auto(&q, SYS_PROMPT, 4096, 0.2) {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };
    let t = if !r.think_only {
        r.text.trim().to_string()
    } else {
        String::new()
    };
    let mut out: Vec<Value> = Vec::new();
    for x in cast_mod::json_objs(&t) {
        if !x.is_object() {
            continue;
        }
        let qs = squash_ws(&jstr(x.get("q")));
        let qlen = ch_len(&qs);
        if !(6..=120).contains(&qlen) {
            continue;
        }
        let mut opts: Vec<String> = Vec::new();
        if let Some(arr) = x.get("opts").and_then(|v| v.as_array()) {
            for o in arr {
                let o = squash_ws(&jstr(Some(o)));
                let olen = ch_len(&o);
                // 下限是 1 不是 2：「是／否」这种一字候选是真会有的，砍掉等于把它逼成空话
                if (1..=40).contains(&olen) && !opts.contains(&o) {
                    opts.push(o);
                }
            }
        }
        if opts.len() < 2 {
            continue;
        }
        let why = take_chars(&squash_ws(&jstr(x.get("why"))), 200);
        let mut who = take_chars(&squash_ws(&jstr(x.get("who"))), 20);
        if !who.is_empty() && !names.contains(&who) {
            who = names
                .iter()
                .find(|nm| nm.contains(who.as_str()) || who.contains(nm.as_str()))
                .cloned()
                .unwrap_or_default();
        }
        // 模型会把同一个问题问两遍：字面全同、一条包着另一条、或同一个人配同一组候选，都算重复。
        let dup = out.iter().any(|o| {
            let oq = o.get("q").and_then(|v| v.as_str()).unwrap_or("");
            let owh = o.get("who").and_then(|v| v.as_str()).unwrap_or("");
            let oopts: Vec<String> = o
                .get("opts")
                .and_then(|v| v.as_array())
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str().map(|s| s.to_string()))
                        .collect()
                })
                .unwrap_or_default();
            qs == oq
                || oq.contains(qs.as_str())
                || qs.contains(oq)
                || (!who.is_empty() && who == owh && opts == oopts)
        });
        if dup {
            continue;
        }
        out.push(json!({"q": qs, "why": why, "opts": opts, "who": who}));
        if out.len() >= NOVEL_ASK_MAX {
            break;
        }
    }
    out
}

// 让 `to_i64_val` 在本片不被判成未使用（分镜 words 兜底时用得到；保留 1:1 口径）。
#[allow(dead_code)]
fn _n13_keep_helpers(v: &Value) -> i64 {
    to_i64_val(v)
}

#[cfg(test)]
mod book_req_tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};

    /// 记录型假 llama-server：把每个请求原文收进 rec，回固定 JSON 对话响应。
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

    fn ask_run(write_req: bool) -> Vec<String> {
        let name = "测试书甲";
        let root = std::env::temp_dir().join(format!(
            "sb-qck285-ask-{}-{}",
            std::process::id(),
            if write_req { "on" } else { "off" }
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("小说").join(name)).unwrap();
        if write_req {
            std::fs::write(
                root.join("小说").join(name).join("必须遵守.md"),
                "人物甲的称呼全程只用甲名",
            )
            .unwrap();
        }
        let (port, rec) = recording_server("[]");
        crate::novel::set_env(crate::novel::Env {
            home: root.clone(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port,
            model: "假模型".to_string(),
            ctx: 8192,
        });
        let _ = novel_open_questions(
            name,
            7,
            "把这场写紧",
            "第7章 阶段A收束7｜事件：1.人物甲做事件A 2.人物甲撞上人物乙｜情绪：1.人物甲：平静→紧张｜钩子：悬念7",
            "## 人物甲\n- 性别：男\n- 身份：测试员\n",
            None,
        );
        let bodies = rec.lock().unwrap().clone();
        let _ = std::fs::remove_dir_all(&root);
        bodies
    }

    #[test]
    fn book_requirements_open_questions_prompt_includes_block() {
        let bodies = ask_run(true);
        assert!(!bodies.is_empty(), "写前问答应向模型发请求");
        let joined = bodies.join("\n");
        assert!(
            joined.contains("人物甲的称呼全程只用甲名"),
            "写前问答提示词应含全书写作要求原文"
        );
        assert!(joined.contains("【本书必须遵守的硬性要求"));
        let bodies0 = ask_run(false);
        let joined0 = bodies0.join("\n");
        assert!(!bodies0.is_empty());
        assert!(
            !joined0.contains("【本书必须遵守的硬性要求"),
            "空要求时写前问答提示词不得出现要求块"
        );
    }
}
