//! n08::novel_material_text
use super::*;

// ---------------------------------------------------------------- 8216

/// 旧版 `novel_material_text`：按章序把各批原话拼成一坨。
pub fn novel_material_text(
    name: &str,
    batches: &[(usize, Vec<(usize, String, String)>)],
    raws: &[String],
) -> String {
    let blocks: Vec<String> = batches
        .iter()
        .zip(raws.iter())
        .map(|((_first, items), raw)| {
            format!(
                "【第{}～{}章】\n{}",
                items.first().map(|x| x.0).unwrap_or(0),
                items.last().map(|x| x.0).unwrap_or(0),
                if raw.is_empty() {
                    "（这一批没问回来）".to_string()
                } else {
                    raw.clone()
                }
            )
        })
        .collect();
    format!(
        "# 《{}》逐章素材\n\n\
这是多线程逐章问回来的原始料，程序没整理过：重复、漏项、前后矛盾\
都留给模型在下一步自己拆分。\n\n{}\n",
        name,
        blocks.join("\n\n")
    )
}

pub(super) fn big_book_windows(groups: &HashMap<usize, String>) -> Vec<Vec<(usize, String)>> {
    let mut items: Vec<(usize, String)> =
        groups.iter().map(|(no, raw)| (*no, raw.clone())).collect();
    items.sort_by_key(|(no, _)| *no);
    let mut out: Vec<Vec<(usize, String)>> = Vec::new();
    let mut cur: Vec<(usize, String)> = Vec::new();
    let mut cur_chars = 0usize;
    for it in items {
        let l = ch_len(&it.1);
        if !cur.is_empty()
            && (cur.len() >= NOVEL_BIG_WINDOW_CHAPS || cur_chars + l > NOVEL_BIG_WINDOW_CHARS)
        {
            out.push(std::mem::take(&mut cur));
            cur_chars = 0;
        }
        cur_chars += l;
        cur.push(it);
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// 大书导入的分段滚动汇总：按章节窗口把逐章素材压缩成滚动长期记忆底稿，逐段落 checkpoint，可中断续跑。
pub fn novel_big_rolling_digest(
    name: &str,
    total_chaps: usize,
    groups: &HashMap<usize, String>,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> Result<(String, usize), String> {
    let windows = big_book_windows(groups);
    if windows.is_empty() {
        return Err("没有逐章素材，没法分段汇总".to_string());
    }
    let d = _novel_dir(name);
    let ck_path = d.join("_分段汇总进度.json");
    let mut start_idx = 0usize;
    let mut rolling = String::new();
    if let Ok(raw) = std::fs::read_to_string(&ck_path) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            let same = v["total"].as_u64() == Some(total_chaps as u64);
            let nx = v["next"].as_u64().unwrap_or(0) as usize;
            if same && nx <= windows.len() {
                start_idx = nx;
                rolling = v["rolling"].as_str().unwrap_or("").to_string();
            }
        }
    }
    let total_windows = windows.len();
    // QCK-285 v0.3 REQ-006：分段滚动汇总只合并已有素材里的事实，本书写作要求在此只作参照
    // （读一次复用，空文件时是空串，提示词与注入前逐字一致）。
    let req_ref = novel_requirements_ref_block(name);
    for (idx, win) in windows.iter().enumerate().skip(start_idx) {
        if stop() {
            return Err(format!(
                "已取消：大书分段汇总停在第 {}/{} 段，进度已保存，可再次重读接着跑",
                idx, total_windows
            ));
        }
        let first = win.first().map(|(n, _)| *n).unwrap_or(0);
        let last = win.last().map(|(n, _)| *n).unwrap_or(0);
        progress(
            &format!(
                "大书分段汇总 {}/{}（第{}～{}章）…",
                idx + 1,
                total_windows,
                first,
                last
            ),
            (idx + 1) as f64 / total_windows.max(1) as f64,
        );
        let body = win
            .iter()
            .map(|(no, raw)| format!("【第{}章】\n{}", no, raw.trim()))
            .collect::<Vec<_>>()
            .join("\n\n");
        let prev = if rolling.trim().is_empty() {
            "（这是第一段，还没有已有汇总）".to_string()
        } else {
            rolling.trim().to_string()
        };
        let base_q = format!(
            "{}下面是《{}》大书导入的分段滚动汇总。请把【已有滚动汇总】和【本段素材（第{}～{}章）】合并成新的长期记忆底稿，供续写和后面排大纲使用。\n\
要求：\n\
1. 只输出下面五个标题，标题各占一行、不要解释、不要写正文、不要其他标题：\n\
【全书总览】\n（目前全书主线、关键阶段、重要人物关系、仍在推进的核心矛盾；压缩但不要漏主线）\n\
【当前人物状态】\n（保留已有汇总里仍然有效的旧状态，只补充/更新本段发生变化的：身份、年龄、位置、关系、进行中的状态；不要无依据删除或覆盖旧事实）\n\
【故事线】\n（目前故事推进到哪、已发生的重要节点、当前目标）\n\
【未回收伏笔】\n（保留旧汇总里还没回收的伏笔并标出；本段明确回收的删掉或写已回收；本段新埋的写新增）\n\
【下一章接点】\n（只写本段结尾那一刻：时间、地点、在场人物、刚发生什么、下一步要接什么）\n\
2. 不能丢掉旧汇总里仍有效的主线、人物状态和未回收伏笔；本段原文与旧汇总冲突时以本段原文为准并更新。\n\
3. 宁可压缩早期细节，也不能漏掉主线、关键关系/身份/年龄变化、未回收伏笔。\n\
4. 总内容尽量控制在 2500 字以内。\n\n【已有滚动汇总】\n{}\n\n【本段素材（第{}～{}章）】\n{}",
            req_ref, name, first, last, prev, first, last, body
        );
        let mut got = String::new();
        let mut last_err = String::new();
        for attempt in 0..2 {
            let q = if attempt == 0 {
                base_q.clone()
            } else {
                format!(
                    "{}\n\n【上一次输出不合格：{}】请重新输出完整的五个标题（全书总览/当前人物状态/故事线/未回收伏笔/下一章接点），写到收尾，不能截断。",
                    base_q, last_err
                )
            };
            let r = match chat_semantic_auto(&q, SYS_PROMPT, MAX_OUT, 0.3) {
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
                last_err = "分段汇总输出到上限被截断（finish=length）".to_string();
                continue;
            }
            let text = r.text.trim().to_string();
            let sec = sections(
                &text,
                &[
                    "全书总览",
                    "当前人物状态",
                    "故事线",
                    "未回收伏笔",
                    "下一章接点",
                ],
            );
            let ok_all = sec
                .get("全书总览")
                .map(|x| !x.trim().is_empty())
                .unwrap_or(false)
                && sec
                    .get("故事线")
                    .map(|x| !x.trim().is_empty())
                    .unwrap_or(false);
            if !ok_all {
                last_err = "缺少【全书总览】或【故事线】".to_string();
                continue;
            }
            got = text;
            break;
        }
        if got.is_empty() {
            return Err(format!(
                "第{}～{}章分段汇总失败：{}（进度已保存，可再次重读接着跑）",
                first,
                last,
                if last_err.is_empty() {
                    "模型没有返回完整汇总".to_string()
                } else {
                    last_err
                }
            ));
        }
        rolling = got;
        let ck = json!({
            "total": total_chaps,
            "next": idx + 1,
            "rolling": rolling,
            "windows": total_windows
        });
        let _ = _write(
            &ck_path,
            &serde_json::to_string_pretty(&ck).unwrap_or_default(),
        );
    }
    let _ = _write(
        &d.join("_分段总览.md"),
        &format!("# 《{}》分段滚动汇总\n\n{}\n", name, rolling),
    );
    let _ = std::fs::remove_file(&ck_path);
    Ok((rolling, total_windows))
}
