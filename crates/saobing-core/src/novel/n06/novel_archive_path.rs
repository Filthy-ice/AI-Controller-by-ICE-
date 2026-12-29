//! n06::novel_archive_path
use super::*;

// ---------------------------------------------------------------- 续写蓝图（导入 / 新书共用）

/// 作者确认后的续写蓝图：[draft]=模型初稿，idea=作者原话；回调返回 None 表示取消生成。
pub type BlueprintCb<'a> = &'a dyn Fn(&str, &str) -> Option<String>;

pub const NOVEL_ARCHIVE_FILE: &str = "摘要归档.md";
pub const NOVEL_ARCHIVE_CHUNK: usize = 5;
pub(super) const NOVEL_ARCHIVE_LEVEL_MAX: usize = 20;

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

pub(super) fn archive_parse_entries(txt: &str) -> Vec<(i64, i64, String)> {
    let re = Regex::new(r"^\s*第\s*(\d+)\s*[-~～—–－―到至]\s*(\d+)\s*章\s*[｜|]\s*(.+)$").unwrap();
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

pub(super) fn archive_write_entries(name: &str, entries: &[(i64, i64, String)]) {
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

pub(super) fn archive_chapter_summary_lines(name: &str, upto: i64) -> BTreeMap<i64, String> {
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

pub(super) fn archive_summarize_text(
    name: &str,
    label: &str,
    lines: &[String],
    prev_children: bool,
) -> Option<String> {
    if lines.is_empty() {
        return None;
    }
    let bp = novel_blueprint_read(name);
    // QCK-285：归档摘要是从已写章节摘要里再压缩，本书写作要求只作参照，不得据它补写没发生的事。
    let req_ref = novel_requirements_ref_block(name);
    let prompt = if prev_children {
        format!(
            "把下面这组相邻阶段摘要合并压缩成一条更粗的阶段摘要（{}），不得遗漏主线推进、重要人物成长/关系/婚姻/子女/师承变化、关键伏笔/物品、时间推进；保留人物标准姓名，不能把不同角色的事串人；不要编造、不要截断、不要分点，只输出一行摘要正文。\\n\\n{}【续写蓝图（背景，可参考）】\\n{}\\n\\n【要合并的阶段摘要】\\n{}",
            label,
            req_ref,
            bp.trim(),
            lines.join("\n")
        )
    } else {
        format!(
            "把下面这些章的小说摘要压缩成一条阶段摘要（{}），不得遗漏主线推进、重要人物成长/关系/婚姻/子女/师承变化、关键伏笔/物品、时间推进；保留人物标准姓名，不能把不同角色的事串人；不要编造、不要截断、不要分点，只输出一行摘要正文。\\n\\n{}【续写蓝图（背景，可参考）】\\n{}\\n\\n【章节摘要】\\n{}",
            label,
            req_ref,
            bp.trim(),
            lines.join("\n")
        )
    };
    let r = chat_auto(&prompt, SYS_PROMPT, 1024, 0.2).ok()?;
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
    // QCK-257：不在此处做任何正则缓存失效动作——切片正则缓存按蓝图内容 sha256 实时推导，
    // 内容一变 sha 即不同，旧缓存自动视为无缓存（不新增标志位、不阻塞保存）。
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
pub fn novel_blueprint_block_text(bp: &str) -> String {
    if bp.trim().is_empty() {
        return String::new();
    }
    format!(
        "【续写蓝图（作者已确认，必须遵守：结局走向、重要人物成长/婚姻/子女/师承、关键阶段不得改写；作者可能按固定格式写，也可能随手写成自由文本，请按语义理解，不要因格式不工整而拒绝、遗漏或改成别的走向；蓝图没写到的地方由你补全，但不得和它冲突）】\n{}\n\n",
        bp.trim()
    )
}

pub fn novel_blueprint_block(name: &str) -> String {
    novel_blueprint_block_text(&novel_blueprint_read(name))
}

pub(super) fn blueprint_after_confirm(
    draft: &str,
    idea: &str,
    cb: Option<BlueprintCb>,
) -> Option<String> {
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

pub(super) const NOVEL_BLUEPRINT_IMPORT_FMT: &str = "【续写蓝图】\n先判断原书到结尾是否已经完结（主线已经收束、结局已经写出来）：\n· 已经完结：第一行只写「已完结：是」，然后停止，不要编后续剧情、不要排计划；\n· 还没完结 / 写断 / 烂尾：第一行写「已完结：否」，然后写续写蓝图：\n时间跨度：从原书结尾的时间/人物年龄起，到结局经过多久（例：3年/15年；主角从12岁到18岁）；后续关键阶段和章节必须按这个时间跨度推进，不能把大量章节挤在同一天。\n结局走向：一句话讲清楚最后要走向什么结局（最大的伏笔怎么揭晓、主角/这一家人/关键人物最终落到什么结果）。\n重要人物成长：\n- 姓名：起止年龄/时间→成长/关键转折（和谁结婚、生了孩子叫什么、孩子成长、师承/引导者/关键遭遇等）→最终结果\n关键阶段：\n1. 时间/阶段/预计章序：地点｜涉及人物｜遇到谁/发生什么｜结果（推进哪条线）｜判定：章号|时间|事件（可选）\n建议总章数：只写一个阿拉伯数字（包含原书章数的总章数）\n若是无限流/副本/单元剧：关键阶段按每个副本/世界分别写清世界规则、进入方式、主要人物、任务/冲突、时间跨度、离开时的收获与收束。\n说明：作者想法里明确写到的人物、婚姻、子女姓名、师承、关键遭遇和结局必须原样落实；作者想法里的否定约束（没有/不出现/禁止/不要/不能/只能/不会/不许）必须原样保留进蓝图，不得删除或改成相反写法；作者只给大概想法时，由你结合原书和类型补全具体地点、涉及人物、时间和年龄、遇到的事情和结果；蓝图没定死的细节留白，后续章节计划再展开；判定：章号|时间|事件 是可选字段，不强制每条阶段都写第A-B章，没写章号的阶段由程序按内容顺序合理分配。";

/// 作者/蓝图的否定约束是硬规则：所有排蓝图/计划的入口都要注入。
pub const NOVEL_CONSTRAINT_RULE: &str = "作者/蓝图的禁止与限定是硬约束：作者想法或续写蓝图里明确写「没有/不出现/禁止/不要/只能/不能/不会/不许」的人物类型、身份、关系、事件，必须原样保留并落实到蓝图、全书计划和每一章计划；不得为了凑场面新增该类角色，也不得用路人、司机、医生、老师、同学等身份绕过；计划里只允许使用蓝图、设定卡、人物状态里已有的角色；蓝图没写到的地方可以补，但不得违反这些否定约束。";

/// 每本书独立的「本书写作要求」文件名（历史名，存量书都靠它，不许改）。
pub const NOVEL_REQUIREMENTS_FILE: &str = "必须遵守.md";

/// 读本书写作要求（原样文本）。
pub fn novel_requirements_read(name: &str) -> String {
    let p = _novel_dir(name).join(NOVEL_REQUIREMENTS_FILE);
    if p.is_file() {
        _read(&p).trim().to_string()
    } else {
        String::new()
    }
}

/// 保存本书写作要求；空内容清除文件。
pub fn novel_requirements_save(name: &str, text: &str) -> Result<String, String> {
    let p = _novel_dir(name).join(NOVEL_REQUIREMENTS_FILE);
    let t = text.trim();
    if t.is_empty() {
        if p.is_file() {
            let _ = std::fs::remove_file(&p);
        }
        return Ok("本书写作要求已清空".to_string());
    }
    _write(&p, &format!("{}\n", t))?;
    Ok("本书写作要求已保存（之后蓝图/计划/写章/改章/验收都会按它执行）".to_string())
}

/// 硬约束块的纯文本形态：调用方已经把要求读出来了就用它，避免重复读盘。
/// 空（或全空白）→ 空串；提示词一律用 `format!("{}…", blk, …)` 前置拼接，空串时等同没注入。
pub fn novel_requirements_block_text(text: &str) -> String {
    let t = text.trim();
    if t.is_empty() {
        String::new()
    } else {
        format!(
            "【本书必须遵守的硬性要求（作者明确指定；蓝图、章节计划、写章、改章、验收全程必须遵守，不能忽略、不能改写成相反意思）】\n{}\n\n",
            t
        )
    }
}

/// 注入提示词的本书硬性要求块；没有时返回空串。
pub fn novel_requirements_block(name: &str) -> String {
    novel_requirements_block_text(&novel_requirements_read(name))
}

/// 注入提示词的本书写作要求**参照**块：只给「从已有正文里提取/总结/记录」的趟子当背景，
/// 不许拿它去改写、新增或删除已有章节的既有内容；没有要求时返回空串。
pub fn novel_requirements_ref_block(name: &str) -> String {
    let t = novel_requirements_read(name);
    if t.is_empty() {
        String::new()
    } else {
        format!(
            "【本书写作要求（作者明确指定；仅供参照：提取/总结/记录已有内容时不得据此改写、新增或删除已有章节的事实、文风、时间线；后续创作才按它执行）】\n{}\n\n",
            t
        )
    }
}

/// 没有蓝图时给作者/模型直接套用的固定格式与例子。
pub const NOVEL_BLUEPRINT_TEMPLATE: &str = "时间跨度：从原书结尾/开书的时间与年龄起，到结局经过多久（例：从小满3岁到18岁，跨15年；修仙从入门到成帝跨300年）。\n结局走向：写最终结局（例：阿明接手家族事务，小满考上大学，一家人和好）。\n重要人物成长：\n- 人物名：起止年龄/时间→关键转折（婚姻：和谁结婚；子女：孩子叫什么、成长如何；师承/引导者/关键遭遇）→最终结果\n  （例：小满：3岁→在青云山遇到师父引导→考上大学→18岁成为家里主心骨）\n关键阶段：\n1. 时间/阶段/预计章序：地点｜涉及人物｜遇到谁/发生什么｜结果（推进哪条线）｜判定：章号|时间|事件（可选）\n  （例：第6-10章·约半年后：县城｜阿明、小满｜阿明接店铺受挫、小满遇到师父｜阿明站稳脚跟、主角踏上修行线）\n建议总章数：只写一个阿拉伯数字（含原书章数的全书总章数）\n说明：判定字段是可选的，不强制每条阶段都写第A-B章；只写时间或事件锚点也可以，程序按命中的章号切片，切不出时按内容顺序分配。\n";

pub(super) const NOVEL_BLUEPRINT_NEW_FMT: &str = "【续写蓝图】\n时间跨度：从开书的时间/人物年龄起，到结局经过多久（例：3年/15年；主角从8岁到18岁）；关键阶段和章节必须按这个时间跨度推进，不能把大量章节挤在同一天。\n结局走向：一句话讲清楚最后要走向什么结局（主线怎么收尾、主角和重要人物最终落到什么结果）。\n重要人物成长：\n- 姓名：起止年龄/时间→成长/关键转折（和谁结婚、生了孩子叫什么、孩子成长、师承/引导者/关键遭遇等）→最终结果\n关键阶段：\n1. 时间/阶段/预计章序：地点｜涉及人物｜遇到谁/发生什么｜结果（推进哪条线）｜判定：章号|时间|事件（可选）\n建议总章数：只写一个阿拉伯数字\n若是无限流/副本/单元剧：关键阶段按每个副本/世界分别写清世界规则、进入方式、主要人物、任务/冲突、时间跨度、离开时的收获与收束。\n说明：作者构想可能很简略；根据类型和构想补全主要人物成长、婚姻/子女、师承/关键遭遇、时间推进、阶段和最终结局；作者明确写到的必须落实，作者写明的否定约束（没有/不出现/禁止/不要/只能/不能/不会/不许）必须原样保留进蓝图，不得删除或改反，没写到的地点、人物、事件由你规划；关键阶段可选写判定：章号|时间|事件，不强制每条阶段都写第A-B章，没写章号时按内容顺序合理分配。";

/// 用人物表/人物状态校对续写蓝图：修正人名、性别、身份、关系与事件归属/生理相容性。
/// 模型调用失败或输出不合格时返回原草稿（不阻断导入/开书）。
pub fn audit_blueprint_characters(name: &str, draft: &str, roster: &str) -> String {
    let draft = draft.trim();
    if draft.is_empty() || roster.trim().is_empty() {
        return draft.to_string();
    }
    let req = novel_requirements_block(name);
    let base = format!(
        "你是《{}》的续写蓝图人物事实校对员。下面有【人物与关系事实表】和【续写蓝图草稿】。请只修正蓝图里与人物姓名、性别、身份、年龄、亲属/关系、事件归属或生理/身份相容性不一致的内容，不改作者的结局方向、关键阶段安排和明确要求。\n\
规则：\n\
1. 蓝图中的人名必须使用事实表里的标准姓名；不得把两个角色合并、改名或互换，不得把甲的经历/关系/结果写到乙名下；\n\
2. 人物的性别、年龄、身份、关系必须与事实表一致；任何事件、结果、生理或身份变化只能写给具备相应性别、年龄、身份和关系条件的角色，不能写给不相容的角色；不相容的事件应改成相容角色或不写；怀孕/生产/月事等生理过程只能写给女性角色，射精等只能写给男性角色，除非设定卡明确写了例外设定；不相容的事件必须改挂到相容角色或删掉；\n\
3. 保留作者必须遵守的要求和否定约束，以及作者明确写的分卷数量/各卷范围；保留原蓝图的结构与原有格式（时间跨度/结局走向/重要人物成长/关键阶段/建议总章数等）；\n\
4. 「重要人物成长」的每一条/每一段都必须带章号锚点（第N章 或 第A-B章）；缺锚点的，必须按蓝图关键阶段的章号区间与人物事实补上（锚点归属由你判断，程序不猜）；补锚点不得改作者的结局方向、关键阶段安排、人物标准姓名与一人一条结构；\n\
5. 只输出修正后的完整续写蓝图正文，不要解释、不要正文、不要代码块。\n\n\
{}【人物与关系事实表】\n{}\n\n【续写蓝图草稿】\n{}",
        name,
        req.trim(),
        roster.trim(),
        draft
    );
    // QCK-276：蓝图校对按连续性统一口径判，避免把起点既定事实的自然变化当成不一致改掉。
    let base = format!("{}\n{}", base, CONTINUITY_RULES_BLUEPRINT);
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新输出修正后的完整续写蓝图正文；上一次片段：{}",
                base,
                last_err,
                first_n(&last_err, 100)
            )
        };
        let r = match chat_semantic_auto(&q, SYS_PROMPT, MAX_OUT, 0.15) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("调用失败：{}", e);
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err = format!("模型没吐出内容（finish={}）", r.finish);
            continue;
        }
        if r.finish == "length" {
            last_err = "校对输出被截断（finish=length）".to_string();
            continue;
        }
        let out = r.text.trim();
        act_log(
            "小说工坊",
            &format!(
                "《{}》蓝图人物事实校对：{}（{}字→{}字）",
                name,
                if out != draft { "改写" } else { "未改" },
                draft.chars().count(),
                out.chars().count()
            ),
        );
        return out.to_string();
    }
    act_log(
        "小说工坊",
        &format!(
            "《{}》蓝图人物事实校对：校对失败保留原稿：{}",
            name,
            first_n(&last_err, 120)
        ),
    );
    draft.to_string()
}

const BLUEPRINT_PLAN_SYS: &str = "你是续写蓝图与作者原始规划的一致性校对员。只逐项核对并改写有问题的蓝图内容，保持作者既定方向与蓝图格式；不写解释、不写正文、不写代码块。";

/// 续写蓝图与作者原始规划/必须遵守要求的一致性校对：人物与事件对应不上、漏写、错配或改写作者要求时修回蓝图。
pub fn audit_blueprint_against_plan(name: &str, draft: &str, author_idea: &str) -> String {
    let draft = draft.trim();
    if draft.is_empty() {
        return draft.to_string();
    }
    let meta = novel_meta(name);
    let given = author_idea.trim();
    let idea = if !given.is_empty() {
        given.to_string()
    } else {
        let a = meta
            .get("author_idea")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if !a.is_empty() {
            a
        } else if meta.get("imported").and_then(Value::as_bool) != Some(true) {
            meta.get("idea")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string()
        } else {
            String::new()
        }
    };
    let req = novel_requirements_read(name);
    if idea.is_empty() && req.trim().is_empty() {
        return draft.to_string();
    }
    let mut plan_block = String::new();
    if !idea.is_empty() {
        plan_block.push_str(&format!("【作者原始续写规划/想法】\n{}\n\n", idea));
    }
    if !req.trim().is_empty() {
        plan_block.push_str(&format!("【本书必须遵守的要求】\n{}\n\n", req.trim()));
    }
    let base = format!(
        "你是《{}》的续写蓝图与作者规划一致性校对员。请对照【作者原始规划与必须遵守要求】检查【续写蓝图草稿】：\n\
规则：\n\
1. 作者原始规划中明确写到的人物、人物对应的事件/经历/关系/成长转折/关键阶段/分卷数量与分卷范围/结局，必须在蓝图里保持一致：不得遗漏、不得把某个人物的事件或结果写到另一人物名下、不得把人物与事件对应错位、不得把作者明确要求改成别的剧情方向；作者明确写的分卷数量/卷号/章号范围和每卷内容必须按顺序落实到蓝图的关键阶段（章号范围与每阶段内容）中，不能把已写章节另算一卷；\n\
2. 作者明确写的否定约束和限定必须保留且不得改反；\n\
3. 作者没写到的细节可以保留蓝图补全，但不得与作者原始规划冲突；\n\
4. 发现对不上就改写蓝图对应部分使其与作者规划一致，保持原蓝图结构和格式（包括时间跨度/结局走向/重要人物成长/关键阶段/建议总章数等已有字段，不另加分卷字段）；\n\
5. 对齐作者规划时事件归属仍须与人物性别/年龄/身份相容：作者写明谁的事就归谁；作者没写明主语的事件按人物事实归到相容角色，不得把怀孕/生产等生理过程安到生理不相容的角色身上；\n\
6. 只输出修正后的完整续写蓝图正文，不要解释、不要正文、不要代码块。\n\n\
{}【续写蓝图草稿】\n{}",
        name, plan_block, draft
    );
    // QCK-276：第二道蓝图校对同样按蓝图版连续性口径判，蓝图没提到某持续事实不算矛盾。
    let base = format!("{}\n{}", base, CONTINUITY_RULES_BLUEPRINT);
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新输出修正后的完整续写蓝图正文。",
                base, last_err
            )
        };
        let r = match chat_semantic_auto(&q, BLUEPRINT_PLAN_SYS, MAX_OUT, 0.15) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("调用失败：{}", e);
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err = format!("模型没吐出内容（finish={}）", r.finish);
            continue;
        }
        if r.finish == "length" {
            last_err = "校对输出被截断（finish=length）".to_string();
            continue;
        }
        let out = r.text.trim();
        act_log(
            "小说工坊",
            &format!(
                "《{}》蓝图对照作者规划校对：{}（{}字→{}字）",
                name,
                if out != draft { "改写" } else { "未改" },
                draft.chars().count(),
                out.chars().count()
            ),
        );
        return out.to_string();
    }
    act_log(
        "小说工坊",
        &format!(
            "《{}》蓝图对照作者规划校对：校对失败保留原稿：{}",
            name,
            first_n(&last_err, 120)
        ),
    );
    draft.to_string()
}

/// 按作者确认过的续写蓝图生成【全书计划】+【章节计划】并保存到 大纲.md。
pub(super) fn blueprint_with_total(bp: &str, total: u64) -> String {
    let re = Regex::new(r"(?m)^\s*建议总章数[:：].*$").unwrap();
    let line = format!("建议总章数：{}", total);
    if re.is_match(bp) {
        re.replace(bp, line).into_owned()
    } else {
        format!("{}\n{}", bp.trim_end(), line)
    }
}

/// QCK-263：窗口外已排计划的既定事实块（纯函数，机械抽行、不调模型）：取 章号 < win_from 的
/// 计划行按章号升序、总长 ≤cap 字；超预算只保留最近若干行并在块头注明共几行/列几行；
/// win_from<=0 返回固定句（本次审全计划，不需要窗口外块）。
/// QCK-263 修正：`novel_outline_read` 是大纲＋章节计划合并文本，卷行「第N卷（第A-B章）：…」
/// 会被 lead_num 当章号混进块里并与真章号撞号去重，故只收行首 `第N章` 的章节行。
pub fn prior_plan_facts(plan_txt: &str, win_from: i64, cap: usize) -> String {
    static CH_RE: OnceLock<Regex> = OnceLock::new();
    let ch_re = CH_RE.get_or_init(|| Regex::new(r"^第\s*\d+\s*章").unwrap());
    if win_from <= 0 {
        return "（本次审查全计划，无窗口外既定事实块）".to_string();
    }
    let head =
        "【已排计划（既定事实，窗口外事件若已在此落实则不算漏）】（已完成事实，不得重演/再次发生）";
    let mut rows: Vec<(u64, &str)> = Vec::new();
    let mut seen: HashSet<u64> = HashSet::new();
    for ln in plan_txt.lines() {
        let t = ln.trim();
        let Some(no) = lead_num(t) else { continue };
        if !ch_re.is_match(t) || no as i64 >= win_from || !seen.insert(no) {
            continue;
        }
        rows.push((no, t));
    }
    if rows.is_empty() {
        return format!("{head}\n（第{win_from}章之前没有已排计划行）");
    }
    rows.sort_by_key(|(no, _)| *no);
    let total = rows.len();
    let mut keep: Vec<&str> = Vec::new();
    let mut chars = 0usize;
    for (_, t) in rows.iter().rev() {
        let c = t.chars().count() + 1;
        if chars + c > cap && !keep.is_empty() {
            break;
        }
        chars += c;
        keep.push(t);
    }
    keep.reverse();
    let note = if keep.len() < total {
        format!(
            "（前窗已排计划共 {total} 行，字数上限所限这里只列最近 {} 行）",
            keep.len()
        )
    } else {
        format!("（共 {total} 行）")
    };
    format!("{head}\n{note}\n{}", keep.join("\n"))
}

/// 生成章节计划后，对照续写蓝图和现有设定/人物状态做一次硬约束审查，只改写违规章节行。
/// QCK-257：核查喂整篇蓝图，切片只退化成章号窗口提示（win_from<=0 表示不限窗口）。
pub fn audit_plan_against_blueprint(
    name: &str,
    bp_full: &str,
    win_from: i64,
    win_to: i64,
    lines: &mut Vec<String>,
) -> Result<usize, String> {
    if lines.is_empty() {
        return Ok(0);
    }
    let d = _novel_dir(name);
    let plan_txt = lines.join("\n");
    let cast_blk = novel_cast_block(name, "", &plan_txt, "", "", "").0;
    let state_ref = format!(
        "【设定卡】\n{}\n\n【人物状态】\n{}\n\n【人物表与关系表（姓名/性别/身份/关系权威）】\n{}",
        first_n(&_read(&d.join("设定卡.md")), 4000),
        first_n(&_read(&d.join("人物状态.md")), 6000),
        cast_blk.trim()
    );
    let req_blk = novel_requirements_block(name);
    let win_txt = if win_from <= 0 {
        "全计划（本次审查不限定章号窗口）".to_string()
    } else {
        format!("第{}-{}章", win_from, win_to)
    };
    // QCK-263：有窗口时机械读窗口前已排计划作既定事实，补上核查看不见的“前批已排行”视野。
    let prior_blk = if win_from > 0 {
        prior_plan_facts(&novel_outline_read(name), win_from, 3000)
    } else {
        prior_plan_facts("", win_from, 3000)
    };
    let base = format!(
        "下面是一部小说的【续写蓝图】、现有设定/人物状态、本书必须遵守的硬性要求和刚生成的【章节计划】。请对照蓝图和硬性要求审查章节计划并只改写有问题的章节行：\n\
【本批章号窗口】{win_txt}：窗口只用于定位本批计划行，核对必须以整篇蓝图的全部关键阶段为准。\n\
逐章对照蓝图和硬性要求检查所有偏差：1) 蓝图里的结局走向、重要人物成长/婚姻/子女/师承/关键转折、关键阶段（顺序、预计章序、时间跨度、地点、人物、结果）是否逐条落实；每个阶段和结局必须落在蓝图规定的时间与章序范围内，后续阶段或结局的事件不得提前到更早章节，前面阶段的事件不得推迟到后续章节；2) 计划是否与蓝图矛盾、擅自改成别的剧情/阶段/结局/人物成长、跳过或挤压阶段、时间或年龄倒退；3) 是否出现蓝图/作者明确禁止、限定或写明“没有/不出现/不要/不能/只能/不会/不许”的人物类型、身份、关系、事件；4) 是否为了凑场面新增了蓝图+现有设定/人物状态里都没有的角色（包括路人、司机、医生、老师、同学等）；5) 同窗含多个阶段时，后面阶段的章节里复述/重演前面阶段已完成的事件＝错置，必须改写移除该复述（前阶段事件已在【已排计划】或本批前阶段章落实的，不得再补写进后阶段章）；窗口外阶段事件若已在【已排计划】落实则不算漏，不得补写进本批；6) 人物成长/蓝图全局约束/结局走向/必须遵守/大纲结局里标注章号或阶段的事件，本批窗口外已完成的不得重演/再次发生（如已生产不得再怀孕）；这些全书事实只作状态参照，不是本批任务清单。\n\
硬性要求：逐阶段核对整篇蓝图：计划行把某阶段事件提前、错置、漏掉都要报；不得因为窗口提示而忽略窗口外的阶段（“漏掉/窗口外阶段”以下面判定条第5条为准：已在【已排计划】落实的不算漏，也不得补写进本批）。\n\
优先级：本书必须遵守的硬性要求最高；其次是作者最终覆盖保存的续写蓝图；设定卡/人物状态里与蓝图冲突的旧走向、旧阶段、旧结局一律以蓝图为准，不得沿用。\n\
改写要求：凡有上述偏差的章节行都改写，使计划严格对齐蓝图；只能用蓝图或现有设定/人物状态里已有的角色，删掉违规角色或换成已有角色/改成不需要该角色的写法；没问题章节不要改；不要改章节号。\n\
只输出需要改写的章节行，每行一条，格式照原样：「第N章 原标题｜事件：…｜情绪：…｜钩子：…」（原标题照抄输入行，不要写字面「章名」或「原标题」）；没有任何需要改写就只输出「无」。不要解释、不要正文。\n\n{}\n\n【续写蓝图】\n{}\n\n{}\n\n{}\n\n【章节计划】\n{}",
        req_blk.trim(),
        bp_full.trim(),
        state_ref,
        prior_blk,
        plan_txt
    );
    let base = format!("{}\n{}", base, PLAN_TIME_PRESERVE);
    let base = format!("{}\n{}", base, BLUEPRINT_WINDOW_DONE_RULE);
    // QCK-276：计划审核按章节计划版连续性口径判，防止已确认的持续事实在校对里被改写成丢失。
    let base = format!("{}\n{}", base, CONTINUITY_RULES_PLAN);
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
        let r = match chat_semantic_auto(&q, PLAN_BLUEPRINT_SYS, MAX_OUT, 0.1) {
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
        let known: HashMap<u64, String> = lines
            .iter()
            .filter_map(|l| lead_num(l.trim()).map(|no| (no, l.trim().to_string())))
            .collect();
        let fixes = extract_fix_lines(txt, &known);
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

fn plan_chronology_facts(name: &str, lines: &[String], win_end_no: i64) -> String {
    let bp = novel_blueprint_read(name);
    let vols = plan_volumes_struct(name);
    let vol_txt = vols
        .iter()
        .enumerate()
        .map(|(i, v)| {
            format!(
                "第{}卷（第{}-{}章）：{}",
                i + 1,
                v.start,
                v.end,
                v.content.trim()
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let cast_facts = novel_cast_block(name, "", &lines.join("\n"), "", "", "").0;
    let state_txt = _read(&_novel_dir(name).join("人物状态.md"));
    // 年龄锚点＋推算值单独成块：状态卡被截断也不会把年龄信息一起截掉。
    let age_facts = {
        let (_, cast) = novel_cast_load(name);
        match cast {
            Some(c) => {
                let (cur_day, _) =
                    cast_mod::cast_story_clock(&novel_root(), name).unwrap_or((0, 0));
                // 本批窗末章自己的故事日参与算年龄：时间线有该章节点按节点日，没有退回当前故事日。
                let tl_raw =
                    crate::novel::read(&_novel_dir(name).join(crate::novel::TIMELINE_FILE));
                let tl = serde_json::from_str::<serde_json::Value>(&tl_raw)
                    .map(crate::novel::timeline_normalize)
                    .unwrap_or_else(|_| serde_json::Value::Null);
                let day = cast_mod::cast_chapter_story_day(&tl, win_end_no, cur_day);
                cast_mod::cast_age_facts(&c, day, 80)
            }
            None => String::new(),
        }
    };
    let age_blk = if age_facts.trim().is_empty() {
        String::new()
    } else {
        format!(
            "\n\n【人物年龄锚点与推算（程序按时间线机械算到已写末章，跨年必须加岁；更晚章节的年龄随故事时间继续向前，不许沿用出场年龄或改回更早值）】\n{}",
            age_facts.trim()
        )
    };
    format!(
        "【续写蓝图】\n{}\n\n【作者分卷/续写要求】\n{}\n\n【人物与关系事实】\n{}\n\n【人物状态】\n{}{age_blk}",
        first_n(bp.trim(), 7000),
        first_n(vol_txt.trim(), 7000),
        cast_facts.trim(),
        first_n(&state_txt, 6000)
    )
}

fn finalize_plan_chronology(name: &str, progress: &mut dyn FnMut(&str, f64)) -> usize {
    let rows = novel_plan_rows(name);
    let mut lines: Vec<String> = rows
        .iter()
        .filter(|r| !r["written"].as_bool().unwrap_or(false))
        .filter_map(|r| r["line"].as_str().map(|x| normalize_plan_line(x)))
        .filter(|x| lead_num(x).is_some())
        .collect();
    if lines.is_empty() {
        return 0;
    }
    let before = lines.clone();
    let win_end_no = lines
        .iter()
        .filter_map(|l| lead_num(l.trim()))
        .max()
        .unwrap_or(0) as i64;
    let facts = plan_chronology_facts(name, &lines, win_end_no);
    progress("正在核对全计划时间线、人物年龄与事件重复…", 0.97);
    match audit_plan_chronology(name, &facts, &mut lines) {
        Ok(n) => {
            act_log(
                "小说工坊",
                &format!("《{}》全计划 时间线年龄核查 改写{}行", name, n),
            );
        }
        Err(e) => {
            act_log(
                "小说工坊",
                &format!(
                    "《{}》全计划时间线/年龄复核未生效：{}",
                    name,
                    first_n(&e, 120)
                ),
            );
        }
    }
    for _ in 0..2 {
        if duplicate_title_groups(&lines).is_empty() {
            break;
        }
        match repair_plan_duplicate_lines(name, &facts, &mut lines) {
            Ok(n) => {
                act_log(
                    "小说工坊",
                    &format!("《{}》全计划 重复章名修正 改写{}行", name, n),
                );
                if n == 0 {
                    break;
                }
            }
            _ => break,
        }
    }
    let mut changed = 0usize;
    for (old, new) in before.iter().zip(lines.iter()) {
        if old.trim() == new.trim() {
            continue;
        }
        if let Some(no) = lead_num(old.trim()) {
            let (ok, _) = novel_plan_put_line(name, no as i64, new);
            if ok {
                changed += 1;
            }
        }
    }
    changed
}

/// QCK-337：排计划装备卡（纯函数，与写章同一派生视图）：块非空则带权威块头返回，空→空串（整段跳过）。
pub(super) fn plan_equipment_card(cast: &Value, slots: &Value, items: &Value) -> String {
    let blk = cast_mod::equipment_block_text(cast, slots, items);
    if blk.trim().is_empty() {
        return String::new();
    }
    format!(
        "【人物装备（姓名/槽位/随身物权威；计划中人物穿戴与持有必须与之一致或安排合理变更）】\n{}\n\n",
        blk.trim()
    )
}

/// QCK-337：本书三表装载→排计划装备卡（装载口径照 prompt_graph 槽位段：警告进日志不炸；没表→空串）。
fn novel_equipment_card(name: &str) -> String {
    let Some(cf) = style_cast_file(name) else {
        return String::new();
    };
    let Some(cast) = novel_cast_load(name).1 else {
        return String::new();
    };
    let (sl, swarns) = cast_mod::slots_load(&cf);
    for w in swarns {
        eprintln!("槽位表加载警告：{w}");
    }
    let (its, iwarns) = cast_mod::items_load(&cf);
    for w in iwarns {
        eprintln!("物品账加载警告：{w}");
    }
    plan_equipment_card(&cast, &sl, &its)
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
    let cast_blk = novel_cast_block(name, "", bp, "", "", "").0;
    // QCK-337：排计划注入装备派生视图（同一视图整块，含势力持有与未归属节；表空整段跳过）。
    let equip_card = novel_equipment_card(name);
    let state_cards = format!(
        "【设定卡】\n{}\n\n【人物状态】\n{}\n\n【前情摘要】\n{}\n\n【故事线】\n{}\n\n{}",
        _read(&d.join("设定卡.md")),
        _read(&d.join("人物状态.md")),
        _read(&d.join("前情摘要.md")),
        _novel_plot_card(&d, 3000),
        if cast_blk.trim().is_empty() {
            String::new()
        } else {
            format!(
                "【人物表与关系表（姓名/性别/身份/关系权威；计划只能使用表中角色，事件主体必须与性别/身份相容）】\n{}\n\n",
                cast_blk.trim()
            )
        } + &equip_card
    );
    let first_day_blk = if floor_no > 0 {
        if novel_plan_allow_same_day(name) {
            format!(
                "【第一计划章起始时间】第{}章是衔接已写内容的第一个计划章；作者已允许它与已写内容同一天开始，由你按剧情决定同一天或更晚。\n\n",
                start_no
            )
        } else {
            format!(
                "【第一计划章起始时间·硬规则】第{}章是衔接已写内容的第一个计划章：必须从已写最后一章的次日或更晚开始，不能和已写内容同一天；第{}章事件开头要明确体现时间已推进到次日或更晚。\n\n",
                start_no, start_no
            )
        }
    } else {
        String::new()
    };
    let tail_blk = if last_tail.is_empty() {
        first_day_blk
    } else {
        format!(
            "【上一章正文结尾·最高优先级事实】（第 {} 章实际写到了这里）\n{}\n\n{}",
            floor_no, last_tail, first_day_blk
        )
    };
    let arch = novel_archive_block(name, 9);
    let plan_fmt = NOVEL_PLAN_FMT.replace(
        "从下一章开始排本卷的章节计划",
        &format!(
            "从第 {} 章开始排当前卷（第一/下一卷）的开头一批章节计划（卷内每批最多 10 章，后续按批继续，不跨卷）；没有分卷时先按剧情阶段和总章数分卷、不要固定每卷 10 章，再按卷排",
            start_no
        ),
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
            "本书规划总章数 {} 章（第{}章完结），属于大书：全书计划/分卷请按剧情阶段拆分并标清每卷起止章（每卷章数按阶段定，不要机械固定 10 章），关键阶段标注阶段/预计章序；本次只从第 {} 章起排当前卷的章节计划，后续按卷分段继续细化，不要把全书塞进一次输出，但结局必须落在第 {} 章。\n\n",
            t, t, start_no, t
        ),
        Some(t) if t > 0 => format!(
            "本书规划总章数 {} 章（第{}章完结），属于小书：先按总章数和剧情阶段拆卷，本次从第 {} 章起排当前卷的章节计划（排到本卷结尾/总章数 {}），结局必须落在第 {} 章。\n\n",
            t, t, start_no, t, t
        ),
        _ => String::new(),
    };
    let first_win_end = hinted_total
        .map(|t| (start_no + NOVEL_PLAN_BATCH_SIZE as u64 - 1).min(t))
        .unwrap_or(start_no + NOVEL_PLAN_BATCH_SIZE as u64 - 1);
    // QCK-241：首批也只喂「按首批章号命中的关键阶段原文」＋蓝图全局约束，不再整篇灌蓝图发散。
    let _rx = ensure_blueprint_regex(name, bp, progress);
    let bp_slice =
        blueprint_stage_slice_detail_named(name, bp, start_no as i64, first_win_end as i64);
    blueprint_growth_stats_log(name, &bp_slice, start_no as i64, first_win_end as i64);
    let bp_inj = if bp_slice.is_empty() || !bp_slice.has_hard() {
        act_log(
            "小说工坊",
            &format!(
                "《{}》{}：{}",
                name,
                if bp_slice.is_empty() {
                    "首批计划没切出蓝图阶段原文，回退整篇蓝图注入"
                } else {
                    "本批蓝图阶段无章号锚点，回退整篇蓝图注入"
                },
                first_n(&bp_slice.reason, 80)
            ),
        );
        bp.to_string()
    } else {
        bp_slice.text.clone()
    };
    let prompt = crate::prompts::render(
        &crate::novel::novel_root(),
        "plan_from_blueprint",
        &[
            ("name", name.to_string()),
            ("blueprint", bp_inj.clone()),
            ("state_cards", state_cards),
            ("last_tail", tail_blk),
            ("archive", arch),
            ("plan_fmt", plan_fmt),
            // QCK-276：模板里的连续性口径占位符，由程序注入章节计划版统一口径。
            ("continuity_plan", CONTINUITY_RULES_PLAN.to_string()),
            // CHG-024：实力变化规划产出要求（有已定义维度才注入，无→空）。
            ("power_plan", crate::novel::power_plan_rule(name)),
        ],
    );
    let bp_override = format!(
        "本次的【续写蓝图】是作者最终确认/覆盖保存的版本，优先级高于旧记忆卡、旧故事线、旧大纲和旧章节计划：如果设定卡、人物状态、前情摘要、故事线或旧计划与新蓝图有冲突，一律以新蓝图为准，不得沿用旧蓝图/旧计划/旧记忆中的不同走向、阶段、人物成长或结局；蓝图的结局走向、重要人物成长（婚姻/子女/师承/关键转折）、关键阶段（含时间/预计章序）必须逐条落实到本次【全书计划】和【章节计划】。\n蓝图阶段映射与区间硬规则见注入的蓝图阶段块：事件只落本阶段区间，同批不得跨阶段复述前阶段事件。\n{}\n\n",
        BLUEPRINT_WINDOW_DONE_RULE
    );
    let prompt = format!(
        "{}{}{}{}{}{}{}{}{}\n\n",
        novel_style_prompt_block(name),
        plan_mode,
        novel_requirements_block(name),
        bp_override,
        NOVEL_CONSTRAINT_RULE,
        format!("人物现实常识硬规则：{}\n\n", PLAN_PLAUSIBILITY_RULE),
        // QCK-328：蓝图→全书/章节计划入口注入状态与活动物理常识规则。
        format!("状态与活动物理常识硬规则：{}\n\n", PLAN_STATE_COMPAT_RULE),
        // QCK-276：蓝图→全书/章节计划入口注入章节计划版连续性口径。
        format!("{}\n", CONTINUITY_RULES_PLAN),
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
                "{}\n\n【上一次输出不合格：{}】请重新输出完整的【全书计划】和【章节计划】两段；章节计划必须从第 {} 章起，每章一行可解析的任务单行（「第N章 章名｜事件：…｜情绪：…｜钩子：…」），至少要有第 {} 章这一行；不要只写全书计划，也不能中途截断。\n{}",
                prompt, last_err, start_no, start_no, PLAN_TIME_PRESERVE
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
        let limit = test_cl["total"].as_u64().or(forced_total);
        let mut nos: std::collections::BTreeSet<u64> = std::collections::BTreeSet::new();
        if let Some(arr) = test_cl["lines"].as_array() {
            for v in arr {
                if let Some(no) = lead_num(v.as_str().unwrap_or("")) {
                    if no > floor_no && limit.map(|t| no <= t).unwrap_or(true) {
                        nos.insert(no);
                    }
                }
            }
        }
        let has_start = nos.contains(&start_no);
        let max_no = nos.iter().copied().max().unwrap_or(0);
        let contiguous =
            has_start && max_no >= start_no && nos.len() as u64 == max_no - start_no + 1;
        if !lines_ok || !has_start || !contiguous {
            last_err = format!(
                "没有可解析的章节计划行（必须从第 {} 章起连续逐章一行，不能跳号/缺章）",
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
    let mut first_vol_end: Option<u64> = None;
    if let Some(total) = cl["total"].as_u64() {
        let ending = cl["ending"].as_str().unwrap_or("").to_string();
        let block0 = cl["block"].as_str().unwrap_or("").to_string();
        match ensure_volumes_in_block(
            name,
            total,
            &ending,
            &block0,
            bp,
            floor_no,
            progress,
            &|| false,
        ) {
            Ok((nb, vols)) => {
                if nb.trim() != block0.trim() {
                    cl["block"] = json!(nb);
                }
                let start_no = floor_no + 1;
                if let Some(v) = vols
                    .iter()
                    .find(|v| v.start <= start_no && start_no <= v.end)
                    .or_else(|| vols.iter().find(|v| v.end >= start_no))
                {
                    first_vol_end = Some(v.end.min(total));
                }
            }
            Err(e) => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》首批计划分卷固化未生效，稍后按固定批次继续：{}",
                        name,
                        first_n(&e, 120)
                    ),
                );
            }
        }
    }
    if let Some(total) = cl["total"].as_u64() {
        let start_no = floor_no + 1;
        let chunk_cap = (start_no + NOVEL_PLAN_BATCH_SIZE - 1).min(total);
        let first_end = first_vol_end.map(|e| e.min(chunk_cap)).unwrap_or(chunk_cap);
        let mut seen: HashSet<u64> = HashSet::new();
        if let Some(arr) = cl["lines"].as_array_mut() {
            arr.retain(|v| {
                let Some(no) = lead_num(v.as_str().unwrap_or("")) else {
                    return false;
                };
                no > floor_no && no <= first_end && seen.insert(no)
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
        let n_bp = audit_plan_against_blueprint(
            name,
            bp,
            start_no as i64,
            first_win_end as i64,
            &mut cl_lines,
        )?;
        act_log(
            "小说工坊",
            &format!(
                "《{}》第{}-{}章 对照蓝图核查 改写{}行",
                name, start_no, first_win_end, n_bp
            ),
        );
        match audit_plan_continuity(name, "", &mut cl_lines) {
            Ok(n) => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》第{}-{}章 连续性核查 改写{}行",
                        name, start_no, first_win_end, n
                    ),
                );
            }
            Err(e) => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》首批章节计划连续性审查未生效，保留原批：{}",
                        name,
                        first_n(&e, 120)
                    ),
                );
            }
        }
        let cast_facts = novel_cast_block(name, "", &cl_lines.join("\n"), "", "", "").0;
        let state_txt = _read(&_novel_dir(name).join("人物状态.md"));
        let facts = format!(
            "【人物与关系事实】\n{}\n\n【续写蓝图（时间跨度/人物成长与年龄事实）】\n{}\n\n【人物状态】\n{}",
            cast_facts.trim(),
            first_n(bp.trim(), 6000),
            first_n(&state_txt, 12000)
        );
        match audit_plan_plausibility(name, &facts, &mut cl_lines) {
            Ok(n) => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》第{}-{}章 现实常识核查 改写{}行",
                        name, start_no, first_win_end, n
                    ),
                );
            }
            Err(e) => {
                act_log(
                    "小说工坊",
                    &format!(
                        "《{}》首批章节计划现实常识审查未生效，保留原批：{}",
                        name,
                        first_n(&e, 120)
                    ),
                );
            }
        }
        // QCK-241：章级绑定覆盖率守卫（只警告、提示复核，不自动重写）——置于所有审计之后。
        if !bp_slice.is_empty() {
            for w in blueprint_binding_guard(name, &bp_slice.text, &cl_lines) {
                act_log(
                    "小说工坊",
                    &format!("《{}》首批章节计划蓝图绑定复核：{}", name, w),
                );
            }
        }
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
    let initial = novel_plan(name);
    let initial_max = initial["planned_max"].as_u64().unwrap_or(0);
    let total = initial["total"].as_u64();
    if let Some(t) = total {
        if initial_max < t {
            progress(
                &format!(
                    "首批已排到第 {} 章，正在自动分批续排到第 {} 章…",
                    initial_max, t
                ),
                0.55,
            );
            let mut mapped = |st: &str, pc: f64| progress(st, 0.55 + pc * 0.4);
            let (ok, msg) = novel_extend_outline_stop(name, &mut mapped, &|| false);
            let after = novel_plan(name);
            let pmax = after["planned_max"].as_u64().unwrap_or(0);
            if !ok {
                return Err(format!(
                    "续写计划首批已排到第 {} 章（共 {} 章），但后续自动续排失败：{}",
                    initial_max, t, msg
                ));
            }
            if pmax < t {
                return Err(format!(
                    "续写计划已排到第 {} 章（共 {} 章），后续自动续排未完成：{}",
                    pmax, t, msg
                ));
            }
            let fixed = finalize_plan_chronology(name, progress);
            let note = if fixed > 0 {
                format!("；时间线/年龄/重复事件修正 {} 章", fixed)
            } else {
                String::new()
            };
            return Ok(format!(
                "续写计划（总章数 {}，已自动分批排到第 {} 章）{}",
                t, pmax, note
            ));
        }
    }
    let fixed = if initial_max > 0 && total.is_some() {
        finalize_plan_chronology(name, progress)
    } else {
        0
    };
    let new = novel_plan(name);
    Ok(format!(
        "续写计划（总章数 {}，排到第 {} 章）{}",
        new["total"]
            .as_u64()
            .map(|x| x.to_string())
            .unwrap_or_else(|| "未定".to_string()),
        new["planned_max"].as_u64().unwrap_or(0),
        if fixed > 0 {
            format!("；时间线/年龄/重复事件修正 {} 章", fixed)
        } else {
            String::new()
        }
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
    let raw_lines: Vec<String> = rows
        .iter()
        .filter(|r| !r["written"].as_bool().unwrap_or(false))
        .filter_map(|r| r["line"].as_str().map(|x| x.trim().to_string()))
        .filter(|x| lead_num(x).is_some())
        .collect();
    let mut lines: Vec<String> = raw_lines.iter().map(|x| normalize_plan_line(x)).collect();
    if lines.is_empty() {
        return (
            false,
            "还没有未写的章节计划行：先点「细化章节计划…」生成，再按蓝图校准".to_string(),
        );
    }
    if let Err(e) = ensure_plan_volumes_for_book(name, &bp, progress, &|| false) {
        act_log(
            "小说工坊",
            &format!(
                "《{}》按蓝图校准前分卷固化未生效，继续校准章节行：{}",
                name,
                first_n(&e, 120)
            ),
        );
    }
    progress("正在按当前续写蓝图逐章校准章节计划…", 0.3);
    let before = raw_lines.clone();
    match audit_plan_against_blueprint(name, &bp, 0, 0, &mut lines) {
        Ok(n_bp) => {
            act_log(
                "小说工坊",
                &format!("《{}》全计划 对照蓝图核查 改写{}行", name, n_bp),
            );
            let prior_ctx = rows
                .iter()
                .filter(|r| r["written"].as_bool().unwrap_or(false))
                .filter_map(|r| r["line"].as_str().map(|x| x.trim().to_string()))
                .collect::<Vec<_>>()
                .join("\n");
            let mut cont_note = String::new();
            match audit_plan_continuity(name, &prior_ctx, &mut lines) {
                Ok(n) => {
                    act_log(
                        "小说工坊",
                        &format!("《{}》全计划 连续性核查 改写{}行", name, n),
                    );
                    if n > 0 {
                        cont_note = format!("；连续性修正 {} 章", n);
                    }
                }
                Err(e) => {
                    cont_note = format!("；⚠ 连续性审查未生效：{}", e);
                    act_log(
                        "小说工坊",
                        &format!(
                            "《{}》计划按蓝图校准的连续性审查未生效：{}",
                            name,
                            first_n(&e, 120)
                        ),
                    );
                }
            }
            let cast_facts = novel_cast_block(name, "", &lines.join("\n"), "", "", "").0;
            let state_txt = _read(&_novel_dir(name).join("人物状态.md"));
            let facts = format!(
                "【人物与关系事实】\n{}\n\n【续写蓝图（时间跨度/人物成长与年龄事实）】\n{}\n\n【人物状态】\n{}",
                cast_facts.trim(),
                first_n(bp.trim(), 6000),
                first_n(&state_txt, 12000)
            );
            match audit_plan_plausibility(name, &facts, &mut lines) {
                Ok(n) => {
                    act_log(
                        "小说工坊",
                        &format!("《{}》全计划 现实常识核查 改写{}行", name, n),
                    );
                    if n > 0 {
                        cont_note.push_str(&format!("；现实常识修正 {} 章", n));
                    }
                }
                Err(e) => {
                    cont_note.push_str(&format!("；⚠ 现实常识审查未生效：{}", first_n(&e, 80)));
                }
            }
            let vols = plan_volumes_struct(name);
            if !vols.is_empty() {
                let total_opt = novel_plan(name)["total"].as_u64();
                let mut vfixed = 0usize;
                for (vi, v) in vols.iter().enumerate() {
                    let mut vl: Vec<String> = lines
                        .iter()
                        .filter(|l| {
                            lead_num(l.trim())
                                .map(|n| n >= v.start && n <= v.end)
                                .unwrap_or(false)
                        })
                        .cloned()
                        .collect();
                    if vl.is_empty() {
                        continue;
                    }
                    let last = total_opt
                        .map(|t| v.end >= t)
                        .unwrap_or(vi + 1 == vols.len());
                    let desc = format!(
                        "本卷：第{}卷（第{}-{}章），全书共{}卷；{}　本卷不是最后一卷：本卷不能提前写后续卷或全书结局\n【本卷蓝图分段内容/要求】\n{}",
                        vi + 1,
                        v.start,
                        v.end,
                        vols.len(),
                        if last {
                            "本卷是最后一卷：最后一章必须收束全书结局"
                        } else {
                            ""
                        },
                        v.content.trim()
                    );
                    match audit_plan_volume_scope(name, &desc, &mut vl) {
                        Ok(n) => {
                            act_log(
                                "小说工坊",
                                &format!(
                                    "《{}》第{}-{}章 分卷范围核查 改写{}行",
                                    name, v.start, v.end, n
                                ),
                            );
                            vfixed += n;
                        }
                        Err(e) => cont_note.push_str(&format!(
                            "；⚠ 分卷范围审查未生效（第{}-{}章）：{}",
                            v.start,
                            v.end,
                            first_n(&e, 60)
                        )),
                    }
                    for line in lines.iter_mut() {
                        if let Some(no) = lead_num(line.trim()) {
                            if no >= v.start && no <= v.end {
                                if let Some(nl) =
                                    vl.iter().find(|x| lead_num(x.trim()) == Some(no)).cloned()
                                {
                                    *line = nl;
                                }
                            }
                        }
                    }
                }
                if vfixed > 0 {
                    cont_note.push_str(&format!("；分卷范围修正 {} 章", vfixed));
                }
            }
            let win_end_no = lines
                .iter()
                .filter_map(|l| lead_num(l.trim()))
                .max()
                .unwrap_or(0) as i64;
            let chrono_facts = plan_chronology_facts(name, &lines, win_end_no);
            match audit_plan_chronology(name, &chrono_facts, &mut lines) {
                Ok(n) => {
                    act_log(
                        "小说工坊",
                        &format!("《{}》全计划 时间线年龄核查 改写{}行", name, n),
                    );
                    if n > 0 {
                        cont_note.push_str(&format!("；时间线/年龄/重复事件修正 {} 章", n));
                    }
                }
                Err(e) => {
                    cont_note.push_str(&format!("；⚠ 时间线/年龄复核未生效：{}", first_n(&e, 60)))
                }
            }
            for _ in 0..2 {
                if duplicate_title_groups(&lines).is_empty() {
                    break;
                }
                match repair_plan_duplicate_lines(name, &chrono_facts, &mut lines) {
                    Ok(n) => {
                        act_log(
                            "小说工坊",
                            &format!("《{}》全计划 重复章名修正 改写{}行", name, n),
                        );
                        if n > 0 {
                            cont_note.push_str(&format!("；重复章节改写 {} 章", n));
                        } else {
                            break;
                        }
                    }
                    _ => break,
                }
            }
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
                    format!("章节计划与当前续写蓝图一致，没有需要改的章节{}", cont_note),
                )
            } else {
                (
                    true,
                    format!(
                        "已按当前续写蓝图校准 {} 章章节计划（只改未写章节行）{}",
                        changed, cont_note
                    ),
                )
            }
        }
        Err(e) => (false, format!("按蓝图校准章节计划失败：{}", e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 行(n: u64) -> String {
        format!(
            "第{n}章 阶段A收束{n}｜事件：1.人物甲做第{n}件事 2.人物乙配合 3.收尾{n}｜情绪：1.人物甲：平静→紧张｜钩子：悬念{n}"
        )
    }

    #[test]
    fn 排计划装备卡有块带头空表跳过() {
        let cast = json!({"people": [{"name": "甲", "kinds": ["剑客"]}]});
        let sl = json!({
            "slots": [], "exc": [],
            "occ": [{"who": "甲", "slot": "颈环", "state": "occ", "item": "狗链"}]
        });
        let its = json!({"items": [{"name": "剑胚", "owner": null}]});
        let card = plan_equipment_card(&cast, &sl, &its);
        assert!(
            card.starts_with("【人物装备（姓名/槽位/随身物权威；计划中人物穿戴与持有必须与之一致或安排合理变更）】\n【人物装备】\n甲：剑客\n装备：\n- 颈环：狗链\n\n【未归属物品】\n剑胚\n\n"),
            "实际：{card}"
        );
        // 三表全空→空串（老书排计划零影响）
        assert!(plan_equipment_card(&json!({}), &json!({}), &json!({})).is_empty());
    }

    #[test]
    fn 窗口外既定事实只取早于窗口的行且按章升序() {
        let mut txt = String::new();
        for n in [24u64, 23, 25, 26, 27] {
            txt.push_str(&行(n));
            txt.push('\n');
        }
        let blk = prior_plan_facts(&txt, 26, 3000);
        assert!(blk.starts_with("【已排计划（既定事实，窗口外事件若已在此落实则不算漏）】"));
        let i23 = blk.find("第23章").unwrap();
        let i24 = blk.find("第24章").unwrap();
        let i25 = blk.find("第25章").unwrap();
        assert!(i23 < i24 && i24 < i25, "必须按章号升序：{blk}");
        assert!(
            !blk.contains("第26章") && !blk.contains("第27章"),
            "窗口内行不得进既定事实块"
        );
        assert!(blk.contains("（共 3 行）"), "未截断要注明总行数：{blk}");
        assert!(!blk.contains("只列最近"), "未超预算不该出现截断说明");
    }

    #[test]
    fn 超预算只留最近几行并注明共几行列几行() {
        let mut txt = String::new();
        for n in 1..=25u64 {
            txt.push_str(&行(n));
            txt.push('\n');
        }
        let blk = prior_plan_facts(&txt, 26, 260);
        assert!(blk.contains("前窗已排计划共 25 行"), "缺总行数注记：{blk}");
        assert!(blk.contains("这里只列最近"), "缺截断注记：{blk}");
        assert!(blk.contains("第25章"), "必须保留最近章的行：{blk}");
        assert!(
            !blk.contains("第1章 阶段A收束1｜"),
            "最早的行应被截掉：{blk}"
        );
        let 列出行数 = blk.lines().filter(|l| lead_num(l.trim()).is_some()).count();
        assert!(
            (1..25).contains(&列出行数),
            "截断后列出行数要小于总数：{列出行数}"
        );
        let 字符数 = blk
            .lines()
            .filter(|l| lead_num(l.trim()).is_some())
            .map(|l| l.chars().count() + 1)
            .sum::<usize>();
        assert!(字符数 <= 260, "列出内容不得超预算：{字符数}");
    }

    #[test]
    fn 窗口从零到固定句() {
        let txt = 行(1);
        assert_eq!(
            prior_plan_facts(&txt, 0, 3000),
            "（本次审查全计划，无窗口外既定事实块）"
        );
        assert_eq!(
            prior_plan_facts(&txt, -5, 3000),
            "（本次审查全计划，无窗口外既定事实块）"
        );
    }

    #[test]
    fn 窗口前没有已排行时给空说明() {
        let txt = format!("{}\n{}\n", 行(26), 行(27));
        let blk = prior_plan_facts(&txt, 26, 3000);
        assert!(blk.contains("（第26章之前没有已排计划行）"), "{blk}");
    }

    #[test]
    fn 卷行不进既定事实块只收章行() {
        let txt = format!(
            "第1卷（第1-25章）：阶段A 地点：甲地 人物：甲乙\n{}\n{}\n",
            行(2),
            行(26)
        );
        let blk = prior_plan_facts(&txt, 26, 3000);
        assert!(blk.contains("第2章 阶段A收束2"), "章行必须保留：{blk}");
        assert!(!blk.contains("第1卷"), "卷行不得进既定事实块：{blk}");
        assert!(!blk.contains("第26章"), "窗口内行不得进块：{blk}");
        assert!(blk.contains("（共 1 行）"), "卷行不计入行数：{blk}");
    }

    #[test]
    fn 卷号与章号同号不被去重误吞() {
        let txt = format!("第2卷（第26-50章）：阶段B 地点：乙地\n{}\n", 行(2));
        let blk = prior_plan_facts(&txt, 26, 3000);
        assert!(
            blk.contains("第2章 阶段A收束2"),
            "先出现的卷行不得占号把同章号计划行去重吞掉：{blk}"
        );
        assert!(!blk.contains("第2卷"), "卷行不得进既定事实块：{blk}");
    }

    #[test]
    fn 核查与首批提示词接窗口外完成与时间保留规则() {
        let src = include_str!("novel_archive_path.rs");
        assert!(
            src.contains("已完成事实，不得重演"),
            "既定事实块抬头缺窗口外已完成注记"
        );
        assert!(
            src.contains("【已排计划（既定事实，窗口外事件若已在此落实则不算漏）】"),
            "既定事实块原字面被改动"
        );
        assert!(
            src.contains("6) 人物成长"),
            "对照蓝图核查缺窗口外已完成判定条"
        );
        assert!(
            src.contains("PLAN_TIME_PRESERVE"),
            "首批/核查没接时间保留规则"
        );
        assert!(
            src.contains("BLUEPRINT_WINDOW_DONE_RULE"),
            "首批/核查没接窗口外事实规则"
        );
    }

    #[test]
    fn 蓝图校对规则明示生理相容短句与取证日志() {
        let src = include_str!("novel_archive_path.rs");
        assert!(
            src.matches(
                "怀孕/生产/月事等生理过程只能写给女性角色，射精等只能写给男性角色，除非设定卡明确写了例外设定；不相容的事件必须改挂到相容角色或删掉"
            )
            .count()
                >= 2,
            "人物事实校对规则缺生理相容明示短句（本条断言字面 1 次＋提示词规则至少 1 次）"
        );
        assert!(
            src.matches("不得把怀孕/生产等生理过程安到生理不相容的角色身上")
                .count()
                >= 2,
            "对照作者规划校对缺生理相容归属条（本条断言字面 1 次＋提示词规则至少 1 次）"
        );
        assert!(
            src.matches("《{}》蓝图人物事实校对：").count() >= 2
                && src.matches("《{}》蓝图对照作者规划校对：").count() >= 2,
            "两处蓝图校对缺 act_log 取证（各应出现于代码与守卫断言）"
        );
        assert!(
            src.matches("校对失败保留原稿").count() >= 3,
            "两处校对失败回落原稿各需一条 act_log 取证（代码 2 次＋断言字面 1 次）"
        );
        let mp = include_str!("novel_memory_prompt.rs");
        assert!(
            mp.contains(
                "怀孕/生产/月事等生理过程只能写给女性角色，射精等只能写给男性角色，除非设定卡明确写了例外设定；不相容的事件必须改挂到相容角色或删掉"
            ),
            "记忆提示词人物事实硬规则缺生理相容明示短句"
        );
    }

    #[test]
    fn 成长条目章号锚点规则字面在生成与校对提示词() {
        // QCK-274：生成侧强制锚点＋校对侧补锚点，两侧字面都要在
        let mp = include_str!("novel_memory_prompt.rs");
        assert!(
            mp.contains("整条没有任何章号锚点视为不合格"),
            "生成提示词成长归属规则缺章号锚点强制条"
        );
        assert!(
            mp.contains("续写规划里安排的经历标续写章号"),
            "生成提示词缺续写章号与关键阶段区间一致的措辞"
        );
        let src = include_str!("novel_archive_path.rs");
        assert!(
            src.matches(
                "缺锚点的，必须按蓝图关键阶段的章号区间与人物事实补上（锚点归属由你判断，程序不猜）"
            )
            .count()
                >= 2,
            "人物事实校对缺补锚点规则（提示词 1 次＋本守卫字面 1 次）"
        );
        assert!(
            src.matches("补锚点不得改作者的结局方向、关键阶段安排、人物标准姓名与一人一条结构")
                .count()
                >= 2,
            "补锚点约束的不得改边界字面缺失"
        );
    }

    #[test]
    fn 导入与开书蓝图先对照规划后人物事实兜底() {
        let ip = include_str!("import_plan_judged_finished.rs");
        let ap = ip
            .find("audit_blueprint_against_plan(name, &blueprint_raw")
            .expect("导入正常分支缺对照作者规划校对调用");
        let ac = ip[ap..]
            .find("audit_blueprint_characters(name, &bp0")
            .expect("导入正常分支缺人物事实校对兜底调用（必须在对照规划之后）");
        assert!(ac > 0, "人物事实校对必须排在对照规划调用之后");
        assert!(
            ip.contains("audit_blueprint_characters(name, &existing, &roster)"),
            "保留分支必须仍按人物事实校对已有蓝图"
        );
        assert!(
            !ip.contains("audit_blueprint_against_plan(name, &bp0"),
            "旧顺序（先人物事实后对照规划）不得残留"
        );
        let nc = include_str!("novel_create.rs");
        let ap = nc
            .find("audit_blueprint_against_plan(")
            .expect("开书流程缺对照作者规划校对调用");
        let ac = nc
            .find("audit_blueprint_characters(")
            .expect("开书流程缺人物事实校对调用");
        assert!(
            ap < ac,
            "开书蓝图必须最后过人物事实校对这道：ap={ap} ac={ac}"
        );
    }
}

#[cfg(test)]
mod book_req_tests {
    use super::*;

    fn book_env(name: &str, req: Option<&str>) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "sb-qck285-{}-{}-{:?}",
            name,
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

    #[test]
    fn book_requirements_block_present_and_absent() {
        let name = "测试书甲";
        let root = book_env(name, None);
        assert!(
            novel_requirements_block(name).is_empty(),
            "空要求必须是空串"
        );
        std::fs::write(
            root.join("小说").join(name).join(NOVEL_REQUIREMENTS_FILE),
            "人物甲之后的性格走向不得反转",
        )
        .unwrap();
        let blk = novel_requirements_block(name);
        assert!(blk.contains("人物甲之后的性格走向不得反转"));
        assert!(blk.contains("【本书必须遵守的硬性要求"));
        std::fs::write(
            root.join("小说").join(name).join(NOVEL_REQUIREMENTS_FILE),
            "  
",
        )
        .unwrap();
        assert!(
            novel_requirements_block(name).is_empty(),
            "全空白等同没有要求"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn book_requirements_ref_block_empty_is_empty_string() {
        let name = "测试书甲";
        let root = book_env(name, None);
        assert!(
            novel_requirements_ref_block(name).is_empty(),
            "空要求时参照块必须是空串"
        );
        std::fs::write(
            root.join("小说").join(name).join(NOVEL_REQUIREMENTS_FILE),
            "  \n",
        )
        .unwrap();
        assert!(
            novel_requirements_ref_block(name).is_empty(),
            "全空白等同没有要求，参照块也应是空串"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn book_requirements_ref_block_keeps_original_text_and_reference_only_words() {
        let name = "测试书甲";
        let root = book_env(name, Some("事件A的真相只能由人物乙揭晓"));
        let blk = novel_requirements_ref_block(name);
        assert!(
            blk.contains("仅供参照"),
            "参照块必须写明只作参照：{}",
            first_n(&blk, 80)
        );
        assert!(
            blk.contains("不得据此改写"),
            "参照块必须写明不得据此改写既有事实"
        );
        assert!(
            blk.contains("事件A的真相只能由人物乙揭晓"),
            "参照块必须原样带上作者要求"
        );
        assert!(
            !blk.contains("【本书必须遵守的硬性要求"),
            "参照块不得写成硬约束形态"
        );
        assert!(
            novel_requirements_block(name).contains("【本书必须遵守的硬性要求"),
            "同一份要求的硬约束形态不受影响"
        );
        let _ = std::fs::remove_dir_all(&root);
    }
}
