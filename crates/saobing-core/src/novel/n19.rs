//! 旧版 llama-console.py 3019–3273：段落整理／重新分段（补标点、不改字）。
use super::*;
use regex::Regex;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

fn para_strip_re() -> &'static Regex {
    use std::sync::OnceLock;
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r#"[\s，。、；：？！“”‘’（）《》〈〉【】…—～·,.!?;:"'()\[\]<>~\-]"#).unwrap()
    })
}

/// 旧版 `_para_sig`：去掉空白和标点后的字（只许换行和补标点，正文必须一字不差）。
pub fn _para_sig(t: &str) -> String {
    para_strip_re().replace_all(t, "").into_owned()
}

/// 旧版 `_para_parts` → (标题, 正文)。
pub fn _para_parts(txt: &str, _n: i64) -> (String, String) {
    let t = txt.trim_start_matches('\n');
    let mut lines = t.split('\n');
    let Some(first) = lines.next() else {
        return (String::new(), String::new());
    };
    let head = first.trim();
    if Regex::new(r"^第\s*\d+\s*章").unwrap().is_match(head) && head.chars().count() <= 40 {
        let body: Vec<&str> = lines.collect();
        return (
            head.to_string(),
            body.join("\n").trim_matches('\n').to_string(),
        );
    }
    (String::new(), txt.trim_matches('\n').to_string())
}

/// 旧版 `_para_diff_note`。
pub fn _para_diff_note(old_body: &str, new_body: &str) -> String {
    let a: Vec<char> = _para_sig(old_body).chars().collect();
    let b: Vec<char> = _para_sig(new_body).chars().collect();
    let mut k = a.len().min(b.len());
    for i in 0..k {
        if a[i] != b[i] {
            k = i;
            break;
        }
    }
    let as_: String = a[k.saturating_sub(8)..(k + 8).min(a.len())]
        .iter()
        .collect();
    let bs: String = b[k.saturating_sub(8)..(k + 8).min(b.len())]
        .iter()
        .collect();
    format!(
        "原文 {} 字、交回来 {} 字，第 {} 个字起不一样（原文「{}」→ 交回来「{}」）",
        a.len(),
        b.len(),
        k + 1,
        as_,
        bs
    )
}

/// 旧版 `_para_map` → (去掉空白和标点后的字串, 每个字在原文里的字符下标)。
pub fn _para_map(txt: &str) -> (String, Vec<usize>) {
    let mut chars: Vec<char> = Vec::new();
    let mut pos: Vec<usize> = Vec::new();
    for (i, ch) in txt.chars().enumerate() {
        if !para_strip_re().is_match(&ch.to_string()) {
            chars.push(ch);
            pos.push(i);
        }
    }
    (chars.into_iter().collect(), pos)
}

/// 旧版 `_normalize_paragraphs`：段落分隔统一成空一行、去行尾空格、去首尾空行。
pub fn _normalize_paragraphs(txt: &str) -> String {
    let t = Regex::new(r"[ \t]+\n")
        .unwrap()
        .replace_all(txt.trim_matches('\n'), "\n")
        .into_owned();
    Regex::new(r"\n[ \t]*\n+")
        .unwrap()
        .replace_all(&t, "\n\n")
        .into_owned()
}

fn count_paras(txt: &str) -> usize {
    Regex::new(r"\n\s*\n")
        .unwrap()
        .split(txt)
        .filter(|p| !p.trim().is_empty())
        .count()
}

/// 旧版 `novel_reparagraph_chapter`：按作者要求重新分段（整章原样交模型，核“字没改”，不行逐段重排）。
pub fn novel_reparagraph_chapter(
    name: &str,
    path: &Path,
    progress: &mut dyn FnMut(&str, f64),
    note: &str,
) -> (bool, String) {
    if !path.exists() {
        return (false, "没有这个章节文件".into());
    }
    let old = _read(path);
    if old.trim().is_empty() {
        return (false, "这一章是空的".into());
    }
    let n = novel_chapter_no(path).unwrap_or(0);
    let (old_title, mut old_body) = _para_parts(&old, n);
    if old_body.trim().is_empty() {
        old_body = old.clone();
    }
    let keep_title = if old_title.is_empty() {
        format!("第{n}章")
    } else {
        old_title.clone()
    };
    let prev_txt = if n > 1 {
        novel_prev_chapter_block(name, n, 8000).0
    } else {
        String::new()
    };
    let para_ref = if !prev_txt.is_empty() {
        novel_style_stats(&prev_txt)
            .get("para_len")
            .and_then(Value::as_f64)
            .unwrap_or(0.0)
    } else {
        0.0
    };
    let _ = para_ref;
    let para_rules = novel_style_para_rules(name);
    let note = note.trim();
    let want_split = !note.is_empty()
        && Regex::new(r"拆|太长|过长|短一点|多分|分段太")
            .unwrap()
            .is_match(note);
    let mut q = format!(
        "下面是《{}》第 {} 章的正文（现在的分段只作参考，可以改）。按下面的规矩把它重新分段（零标点的长句顺手补上标点）。\n",
        name, n
    );
    if !note.is_empty() {
        let s = if want_split {
            "要求拆长段时：现在超过两三句的段都算长段，把每一段按句意拆成更小的段（一个小动作、一次换人说话、视线一转就换段），整章段数必须明显增加，不许原样交回。\n"
        } else {
            "不要只改几句就交回。\n"
        };
        q += &format!(
            "\n【作者这次的分段要求·最优先，必须照做】\n{note}\n按这个要求把整章重新排一遍；它和这本书的分段习惯冲突时，一律按它来。{s}"
        );
    }
    q += "1. 正文的字一个都不改：用词、句子、顺序都不动；只改换行和补标点。\n\
2. 段落按内容分（不按句数）：同一件事、同一个人的动作和话放一段；换人说话、换时间或地点、视线焦点转到别处就另起一段；单独一句心里话或独白可以自成一段。太碎的（一句一段）该合，太长的一坨该拆；目标是一个小镜头一段。\n\
分段的依据只有两个：作者这次的要求（最优先）和这本书自己的文笔和文风；不要参考别的章节、平均数或别的书。\n";
    if !para_rules.is_empty() {
        q += &format!(
            "【这本书自己的分段习惯（只照这一节换行/分段/补标点；字一个都不改，这里没写的用词/称谓/剧情一律不参照；和作者这次的要求冲突时按作者要求）】\n{para_rules}\n"
        );
    }
    q += &format!(
        "段落之间空一行。从标题行开始输出整章，不要解释、不要小标题、不要「第几段」字样。\n\n【第 {n} 章正文】\n{old_body}\n"
    );
    let mut budget = super::MAX_OUT.min(super::token_cap(no_ws_len(&old_body) as u64, false) + 256);
    let paras0 = count_paras(&old_body);
    let fname = path
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    let save = |new_body: &str, how: &str, old: &str| -> (bool, String) {
        let bak_dir = _novel_dir(name).join(super::TRASH).join("修改前");
        let _ = std::fs::create_dir_all(&bak_dir);
        let bak = _novel_ch_bak(&bak_dir, &fname);
        let _ = _write(&bak, &format!("{old}\n"));
        let _ = _write(
            path,
            &format!("{}\n\n{}\n", keep_title, new_body.trim_matches('\n')),
        );
        let _ = _novel_meta_append(
            name,
            "revised",
            json!({"no": n, "file": fname, "chars": new_body.chars().count(),
                   "was": old.chars().count(), "act": "分段",
                   "note": format!("整理文笔结构{how}"), "ts": now_ts()}),
        );
        let paras1 = count_paras(new_body);
        let mut msg = format!(
            "第 {} 章分好段：{} 字没改，段数 {} → {}",
            n,
            no_ws_len(old),
            paras0,
            paras1
        );
        msg += &format!("；这一章段均约 {} 字", no_ws_len(new_body) / paras1.max(1));
        if !how.is_empty() {
            msg += &format!("（{how}）");
        }
        act_log("小说工坊", &format!("‖ 整理分段（第 {n} 章）：{msg}"));
        (true, msg)
    };
    let _last = String::new();
    let tries = if want_split { 3 } else { 2 };
    for t in 0..tries {
        let temp = if t == 0 { 0.3 } else { 0.1 };
        let r = chat_auto(&q, super::SYS_PROMPT, budget, temp);
        let r = match r {
            Ok(r) => r,
            Err(_) => continue,
        };
        if r.finish == "length" && budget + 1024 <= super::MAX_OUT {
            budget += 1024;
            continue;
        }
        let txt = if r.think_only {
            String::new()
        } else {
            super::fix_title(r.text.trim())
        };
        if txt.is_empty() {
            q += "\n\n【上一遍没写出正文】这次只输出重新分段后的整章正文，不要解释。";
            continue;
        }
        let (_mt, m_body) = _para_parts(&txt, n);
        let sig_ok = _para_sig(&m_body) == _para_sig(&old_body);
        let has_blank = Regex::new(r"\n[ \t]*\n").unwrap().is_match(&m_body);
        let p1m = count_paras(&m_body);
        let split_stuck = want_split && p1m <= paras0;
        if sig_ok && has_blank && !split_stuck {
            return save(&_normalize_paragraphs(&m_body), "", &old);
        }
        if t < tries - 1 {
            if !sig_ok && split_stuck {
                q += &format!(
                    "\n\n【上一遍两个问题都要改】① 文字被改了：只许换行和补标点，去掉空白和标点后必须和原文一字不差；② 没拆开：作者要求拆长段，段数必须比原来的 {paras0} 段多。只交排好段的整章。"
                );
            } else if !sig_ok {
                q += "\n\n【上一遍改动了文字】只许换行和补标点：去掉所有空白和标点之后必须和原文一字不差；一个汉字、一个数字都不许动，标题用原文的。";
            } else if split_stuck {
                q += &format!(
                    "\n\n【上一遍没拆开】作者要求拆长段，但段数还是 {paras0} 段。把每一段按句子和动作的自然断点拆小，段间空行；这一遍必须比原来的段数多。"
                );
            } else {
                q += "\n\n【上一遍没分出新段】段落之间空一行，把整章按新的分段交回来。";
            }
        }
    }
    // 逐段重排
    let paras: Vec<String> = Regex::new(r"\n\s*\n")
        .unwrap()
        .split(&old_body)
        .map(|p| p.trim().to_string())
        .filter(|p| !p.is_empty())
        .collect();
    let mut out: Vec<String> = Vec::new();
    let mut nsplit = 0usize;
    for (i, p) in paras.iter().enumerate() {
        if no_ws_len(p) < 80 {
            out.push(p.clone());
            continue;
        }
        progress(
            &format!(
                "整章没成，逐段交给模型重排（{}／{} 段）…",
                i + 1,
                paras.len()
            ),
            0.3 + 0.6 * i as f64 / paras.len().max(1) as f64,
        );
        let mut qq = format!(
            "按这本书自己的分段习惯重排下面这一段{}：该拆就拆、该合就合，具体在哪断由你按内容和这本书的习惯判断，不要套固定的段数。\n",
            if !note.is_empty() {
                "，并照作者这次的要求"
            } else {
                ""
            }
        );
        if !note.is_empty() {
            qq += &format!("【作者这次的要求】\n{note}\n");
        }
        if !para_rules.is_empty() {
            qq += &format!("【这本书自己的分段习惯】\n{para_rules}\n");
        }
        qq += &format!(
            "这一段正文的字一个都不改：只改换行、必要时补标点，不许增删改任何字。只输出重排好的这一段，不要解释、不要标题。\n\n【这一段】\n{p}\n"
        );
        let mut got = String::new();
        for k in 0..2 {
            let r = chat_auto(&qq, super::SYS_PROMPT, 4096, if k == 0 { 0.2 } else { 0.1 });
            let t = match r {
                Ok(r) => {
                    if r.think_only {
                        String::new()
                    } else {
                        super::fix_title(r.text.trim())
                    }
                }
                Err(_) => String::new(),
            };
            if t.is_empty() {
                continue;
            }
            let (_mt, b) = _para_parts(&t, n);
            let cand = if !b.trim().is_empty() { b } else { t }.trim().to_string();
            if _para_sig(&cand) == _para_sig(p)
                && Regex::new(r"\n[ \t]*\n").unwrap().is_match(&cand)
                && cand != *p
            {
                got = cand;
                break;
            }
            qq += "\n\n上一遍不合格：要么改动了字（去掉空白和标点必须和这一段一字不差），要么没拆开（必须有空行分段）。只许换行，重新输出这一段。";
        }
        if !got.is_empty() {
            out.push(got);
            nsplit += 1;
        } else {
            out.push(p.clone());
        }
    }
    if nsplit > 0 {
        return save(
            &_normalize_paragraphs(&out.join("\n\n")),
            "逐段由模型重排",
            &old,
        );
    }
    (
        false,
        format!(
            "第 {n} 章没分：整章复制改字，逐段重排也没拿到合格稿（模型改了字，或这一段本来就不用动）。这一章没动；可以在要求里写明你想要的分段方式再点一次。"
        ),
    )
}

/// 旧版 `novel_tidy_chapter`。
pub fn novel_tidy_chapter(
    name: &str,
    path: &Path,
    progress: &mut dyn FnMut(&str, f64),
    note: &str,
) -> (bool, String) {
    novel_reparagraph_chapter(name, path, progress, note)
}

/// 旧版 `novel_tidy_chapters`：多选整理（逐章串行——线程局部 env 不跨线程）。
pub fn novel_tidy_chapters(
    name: &str,
    paths: &[PathBuf],
    workers: usize,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    note: &str,
) -> (bool, String) {
    let paths: Vec<&PathBuf> = paths.iter().filter(|p| !p.as_os_str().is_empty()).collect();
    if paths.is_empty() {
        return (false, "没选章节".into());
    }
    let mut rows: Vec<(usize, i64, bool, String)> = Vec::new();
    for (i, p) in paths.iter().enumerate() {
        if stop() {
            break;
        }
        let no = novel_chapter_no(p).unwrap_or(0);
        progress(
            &format!("正在整理第 {no} 章（{}／{} 章）…", i + 1, paths.len()),
            0.05 + 0.9 * i as f64 / paths.len().max(1) as f64,
        );
        let res = novel_tidy_chapter(name, p, &mut |_, _| {}, note);
        let (ok, msg) = res;
        rows.push((
            i,
            no,
            ok,
            msg.replace('\n', " ").chars().take(160).collect(),
        ));
        progress(
            &format!(
                "整理文笔结构：{}／{}（第 {no} 章{}）…",
                rows.len(),
                paths.len(),
                if ok { "好了" } else { "没改成" }
            ),
            0.05 + 0.9 * rows.len() as f64 / paths.len().max(1) as f64,
        );
    }
    let oks = rows.iter().filter(|r| r.2).count();
    let mut lines = vec![format!(
        "整理文笔结构（{} 章，{} 路并行）：好了 {} 章，没改成 {} 章",
        paths.len(),
        workers.max(1).min(paths.len()),
        oks,
        rows.len() - oks
    )];
    for (_i, no, ok, msg) in &rows {
        lines.push(format!(
            "第 {no} 章：{}",
            if *ok {
                format!("好了——{msg}")
            } else {
                format!("没改成——{msg}")
            }
        ));
    }
    if rows.len() < paths.len() {
        lines.push(format!(
            "（点过取消：后面 {} 章没开始）",
            paths.len() - rows.len()
        ));
    }
    (
        oks == paths.len() && rows.len() == paths.len(),
        lines.join("\n"),
    )
}
