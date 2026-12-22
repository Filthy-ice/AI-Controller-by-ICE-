//! n17::novel_clean_junk
use super::*;

// ---------------------------------------------------------------- 14211 novel_clean_junk

/// 旧版 `novel_clean_junk`：让模型点名，程序动手删。返回 (有没有改动, 清理后的全文, 给人看的那段报告)。
/// 两道锁：① 它得抄出那段开头的原话（程序逐字对上才删，对不上就丢弃这条指认）；
/// ② 一次都不许多删——所以只删它明确指认的整段，绝不"顺手"扩删相邻段。
pub fn novel_clean_junk(
    name: &str,
    path: &Path,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, String, String) {
    let old = _read(path);
    let lines: Vec<String> = old.split('\n').map(|s| s.to_string()).collect();
    let mut shown: Vec<(usize, String)> = lines
        .iter()
        .enumerate()
        .filter(|(_, ln)| !ln.trim().is_empty())
        .map(|(i, ln)| (i, ln.clone()))
        .collect();
    if shown.is_empty() {
        return (false, old, "这一章是空的，没什么可清理。".to_string());
    }
    if shown.len() > NOVEL_STRIP_MAX_LINES {
        shown.truncate(NOVEL_STRIP_MAX_LINES);
    }
    let listing = shown
        .iter()
        .map(|(i, ln)| format!("{}|{}", i + 1, ln))
        .collect::<Vec<_>>()
        .join("\n");
    // 点名趟只指认不改写：标准硬性块会诱导把「违反要求的正文」也指认掉，故用限称形态。
    let req_txt = novel_requirements_read(name);
    let req_blk = if req_txt.trim().is_empty() {
        String::new()
    } else {
        format!(
            "【本书写作要求（只作识别参照：帮助判断哪些段落属于作者附言、预告这类非正文；\
不得据此指认或删任何正文段落）】\n{}\n\n",
            req_txt
        )
    };
    progress(
        &format!(
            "第一步：让模型点名这一章里夹的非正文（共 {} 段）…",
            shown.len()
        ),
        0.15,
    );
    let prompt = format!(
        "下面是《{}》第 {} 章，每段前面标了「段号|」。这一章里可能夹着非正文内容：\
作者的话、求票求收藏、首发站点和网址、下一章预告、后续剧情安排、本章完、\
广告、译者注、成排的分隔线、跟这个故事无关的说明。\n\n\
你的任务只是指认，不是改写。程序会照你指认的段号去删，\
所以一个都不许多指——正文里被你点到的段会被真的删掉。\n\n\
两种指认写法：\n\
A 整段都是非正文：{{\"no\":段号,\"start\":\"这一段开头的 8～14 个字，照抄\"}}\n\
B 正文那段的尾巴上粘着一截非正文：{{\"no\":段号,\
\"cut\":\"从这一截开头的那几个字，照抄\"}}（程序把它和后面的都删掉）\n\n\
{}{}\n\n\
只输出一个 JSON 数组，元素按上面的写法，没有要删的就输出 []。\
不要输出正文，不要解释，不要用省略号，只用简体中文。",
        name,
        chapter_no_of(path),
        req_blk,
        listing
    );
    let mt = budget(1600).min(MAX_OUT);
    let r = match chat_auto(&prompt, NOVEL_STRIP_SYS, mt, 0.2) {
        Ok(c) => c,
        Err(e) => {
            return (
                false,
                old,
                format!(
                    "点名这一步没跑成（RuntimeError: {}），这一章一个字没动。",
                    e
                ),
            );
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            old,
            format!(
                "模型在点名这一步没交出指认（finish={}，正文空），这一章一个字没动。",
                r.finish
            ),
        );
    }
    let items = cast_mod::json_objs(&r.text);
    if items.is_empty() {
        let junk = junk_hits(&old);
        let tail = if !junk.is_empty() {
            format!(
                "，但程序还是查到了残留：{}（它没点出来，程序不自动删）",
                fmt_junk(&junk)
            )
        } else {
            "，程序复核也干净".to_string()
        };
        return (false, old, format!("模型说这一章没夹非正文{}。", tail));
    }
    let mut kept_paras: HashMap<i64, String> = HashMap::new();
    for (i, _) in &shown {
        kept_paras.insert(*i as i64 + 1, lines[*i].clone());
    }
    let mut drop_set: HashSet<i64> = HashSet::new();
    let mut tails: HashMap<i64, i64> = HashMap::new();
    let mut wrong: usize = 0;
    let mut unconfirmed: usize = 0;
    for it in &items {
        let Some(no) = it.get("no").and_then(py_int_try) else {
            wrong += 1;
            continue;
        };
        let Some(line) = kept_paras.get(&no).cloned() else {
            wrong += 1;
            continue;
        };
        let cut_v = it.get("cut");
        if cut_v.map(py_truthy).unwrap_or(false) {
            let cut_s = py_str(cut_v.unwrap());
            let frag = _style_norm(&cut_s);
            if !frag.is_empty() && _style_norm(&line).contains(&frag) {
                let pos = _cut_pos(&line, &cut_s);
                // 第三道锁：模型点的这一截里得真有非正文特征（网址、求票、本章完…），
                // 否则不删。模型完全可能把正文那句当成"作者的话"点上来，
                // 只按它的指认删就是毁原稿——这一条是作者实测出来的要求。
                if pos == 0 {
                    // 实测（qwen3.8-9b）：模型把整段的非正文也用 cut 报上来，
                    // 那一截正好在段首。这时按整段删，别当成"对不上"丢掉。
                    if !junk_hits(&line).is_empty() {
                        drop_set.insert(no);
                    } else {
                        unconfirmed += 1;
                    }
                } else if pos > 0 {
                    let tail_s: String = line.chars().skip(pos as usize).collect();
                    if !junk_hits(&tail_s).is_empty() {
                        tails.insert(no, pos);
                    } else {
                        unconfirmed += 1;
                    }
                } else {
                    unconfirmed += 1;
                }
            } else {
                wrong += 1;
            }
            continue;
        }
        let start_s = match it.get("start") {
            Some(v) if py_truthy(v) => py_str(v),
            _ => String::new(),
        };
        let head = _style_norm(&start_s);
        if !head.is_empty() && _style_norm(&line).contains(&head) {
            if !junk_hits(&line).is_empty() {
                drop_set.insert(no);
            } else {
                unconfirmed += 1;
            }
        } else {
            wrong += 1;
        }
    }
    let mut targets: Vec<i64> = drop_set
        .iter()
        .copied()
        .chain(tails.keys().copied())
        .collect();
    targets.sort_unstable();
    targets.dedup();
    if targets.is_empty() {
        let parts: Vec<String> = [
            if wrong > 0 {
                format!("{} 处对不上原话或段号不存在", wrong)
            } else {
                String::new()
            },
            if unconfirmed > 0 {
                format!(
                    "{} 处指认的那一段里没有非正文特征（可能是正文），程序不敢删",
                    unconfirmed
                )
            } else {
                String::new()
            },
        ]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect();
        let joined = if parts.is_empty() {
            "没有有效指认".to_string()
        } else {
            parts.join("、")
        };
        return (
            false,
            old,
            format!(
                "模型点名 {} 处，程序一条都没删：{}。这一章一个字没动。",
                items.len(),
                joined
            ),
        );
    }
    let mut out: Vec<String> = Vec::new();
    let mut cut_chars: usize = 0;
    for (i, ln0) in lines.iter().enumerate() {
        let no = (i + 1) as i64;
        if drop_set.contains(&no) {
            cut_chars += nws(ln0);
            continue;
        }
        let mut ln = ln0.clone();
        if let Some(&pos) = tails.get(&no) {
            let pos = pos as usize;
            let tail_part: String = ln.chars().skip(pos).collect();
            cut_chars += nws(&tail_part);
            let head_part: String = ln.chars().take(pos).collect();
            ln = head_part.trim_end().to_string();
            if ln.trim().is_empty() {
                continue;
            }
        }
        out.push(ln);
    }
    let joined = out.join("\n");
    let cleaned = Regex::new(r"\n{3,}")
        .unwrap()
        .replace_all(&joined, "\n\n")
        .into_owned();
    let cleaned = cleaned.trim_matches('\n').to_string();
    let junk = junk_hits(&cleaned);
    let mut rep = format!(
        "删了 {} 段整段、{} 段只砍掉尾巴，共 {} 字（{} 字 → {} 字）",
        drop_set.len(),
        tails.len(),
        cut_chars,
        nws(&old),
        nws(&cleaned)
    );
    if wrong > 0 {
        rep += &format!(
            "；模型另外 {} 处指认对不上原话或段号不存在，程序没删",
            wrong
        );
    }
    if unconfirmed > 0 {
        rep += &format!(
            "；{} 处模型点名了但那段里没有非正文特征，程序判定是正文、没删（不放心就自己看一眼）",
            unconfirmed
        );
    }
    if !junk.is_empty() {
        rep += &format!("；⚠ 清完还残留：{}", fmt_junk(&junk));
    } else {
        rep += "；程序复核干净";
    }
    (true, cleaned, rep)
}
