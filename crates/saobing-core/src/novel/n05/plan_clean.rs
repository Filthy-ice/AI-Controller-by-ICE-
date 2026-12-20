//! n05::plan_clean
use super::*;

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
        let re_vol = Regex::new(r"第\s*\d+\s*[-~～—–－―到至]\s*\d+\s*章").unwrap();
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
        None => Some(v_str(&novel_plan(name)["plan_all"]).to_string()),
    };
    let chs = novel_chapters(name);
    // QCK-274：导入成功收口会清理 _逐章素材.md，这里 _read 拿到空串、词组池只剩正文词组，
    // 核查功能仍在（略严），属预期，不改逻辑。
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
