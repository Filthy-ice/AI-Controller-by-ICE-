//! n06::plan_chunk
//! 程序托管的分段写入工具层：模型只提交章节计划批次，由这里校验章号、合并、
//! 备份并原子落盘，只允许写当前书的章节计划，不向模型开放任意本地路径。
use super::*;

pub const NOVEL_PLAN_BATCH_SIZE: u64 = 10;
pub const NOVEL_PLAN_CHECKPOINT_FILE: &str = "_章节计划续排.json";

fn safe_book_name(name: &str) -> Result<(), String> {
    let n = name.trim();
    if n.is_empty() || n.contains('/') || n.contains('\\') || n == "." || n == ".." {
        return Err("书名不合法".to_string());
    }
    Ok(())
}

pub fn novel_plan_checkpoint_path(name: &str) -> PathBuf {
    _novel_dir(name).join(NOVEL_PLAN_CHECKPOINT_FILE)
}

pub fn novel_plan_checkpoint_read(name: &str) -> Option<Value> {
    let p = novel_plan_checkpoint_path(name);
    if !p.is_file() {
        return None;
    }
    let txt = novel_outline_read_dummy(&p);
    serde_json::from_str::<Value>(&txt).ok()
}

fn novel_outline_read_dummy(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

pub fn novel_plan_checkpoint_write(
    name: &str,
    floor_no: u64,
    total: Option<u64>,
    next_no: u64,
    planned_max: u64,
    status: &str,
    error: Option<&str>,
) {
    if safe_book_name(name).is_err() {
        return;
    }
    let mut v = json!({
        "version": 1,
        "op": "append_plan_chunk",
        "book": name,
        "floor_no": floor_no,
        "total": total,
        "next_no": next_no,
        "planned_max": planned_max,
        "batch_size": NOVEL_PLAN_BATCH_SIZE,
        "status": status,
        "updated_at": now_ts()
    });
    if let Some(e) = error {
        v["error"] = json!(e);
    }
    let _ = _write(&novel_plan_checkpoint_path(name), &v.to_string());
}

pub fn novel_plan_checkpoint_clear(name: &str) {
    if safe_book_name(name).is_ok() {
        let _ = std::fs::remove_file(novel_plan_checkpoint_path(name));
    }
}

/// 清理分批续排产生的临时件（断点、临时记忆卡副本等）；只删本软件生成的临时文件。
pub fn novel_plan_temp_cleanup(name: &str) {
    if safe_book_name(name).is_err() {
        return;
    }
    let d = _novel_dir(name);
    novel_plan_checkpoint_clear(name);
    for fn_ in [
        "_计划临时记忆卡.json",
        "_计划临时状态.json",
        "_计划临时卡.json",
    ] {
        let p = d.join(fn_);
        if p.is_file() {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// 导入成功收口的全量中间临时件清理（QCK-274）：计划临时件＋逐章素材＋分段总览。
/// 只删本软件生成的中间件：不动 _分段汇总进度.json（失败续跑档）、正式记忆卡、章节、.人物、.蓝图。
/// 失败/取消路径不许调它——素材要留着续跑。
pub fn novel_import_temp_cleanup(name: &str) {
    if safe_book_name(name).is_err() {
        return;
    }
    novel_plan_temp_cleanup(name);
    let d = _novel_dir(name);
    for fn_ in [crate::novel::MATERIAL_FILE, "_分段总览.md"] {
        let p = d.join(fn_);
        if p.is_file() {
            let _ = std::fs::remove_file(p);
        }
    }
}

/// 校验一批章节计划行：章号必须覆盖 start_no..=end_no、连续、不重复、不越已写/总章数。
pub fn validate_plan_chunk(
    lines: &[String],
    start_no: u64,
    end_no: u64,
    floor_no: u64,
    total: Option<u64>,
) -> Result<Vec<String>, String> {
    if start_no == 0 || end_no < start_no {
        return Err(format!("非法批次范围：第{}～{}章", start_no, end_no));
    }
    if let Some(t) = total {
        if end_no > t {
            return Err(format!("批次结束章 {} 超过总章数 {}", end_no, t));
        }
    }
    let mut by_no: std::collections::BTreeMap<u64, String> = std::collections::BTreeMap::new();
    for raw in lines {
        let ln = raw.trim();
        if ln.is_empty() {
            continue;
        }
        let Some(no) = lead_num(ln) else {
            return Err(format!(
                "章节计划行格式不对（必须以「第N章」开头）：{}",
                first_n(ln, 40)
            ));
        };
        if no < start_no || no > end_no {
            return Err(format!(
                "第{}章不在本批范围第{}～{}章内",
                no, start_no, end_no
            ));
        }
        if no <= floor_no {
            return Err(format!("第{}章是已写章节，不能重排", no));
        }
        if let Some(t) = total {
            if no > t {
                return Err(format!("第{}章超过总章数 {}", no, t));
            }
        }
        if by_no.contains_key(&no) {
            return Err(format!("第{}章在本批里重复出现", no));
        }
        by_no.insert(no, ln.to_string());
    }
    let mut miss: Vec<String> = Vec::new();
    let mut out: Vec<String> = Vec::new();
    for no in start_no..=end_no {
        match by_no.get(&no) {
            Some(ln) => out.push(ln.clone()),
            None => miss.push(no.to_string()),
        }
    }
    if !miss.is_empty() {
        return Err(format!("本批缺第 {} 章的计划行，未写入", miss.join("、")));
    }
    Ok(out)
}

fn merge_full_plan_block(txt: &str, plan_block: &str) -> String {
    let stripped = strip_sections(txt, &["全书计划"]);
    let stripped = Regex::new(r"(?m)^# 大纲\s*")
        .unwrap()
        .replace(&stripped, "")
        .trim_matches('\n')
        .to_string();
    format!(
        "# 大纲\n\n【全书计划】\n{}\n\n{}",
        plan_block.trim(),
        stripped
    )
}

fn existing_plan_nos(txt: &str) -> HashMap<u64, String> {
    let mut map: HashMap<u64, String> = HashMap::new();
    let cur = _outline_cut(txt, "章节计划");
    if cur.is_empty() {
        return map;
    }
    let re = Regex::new(r"(?m)^【章节计划】[^\n]*\n?").unwrap();
    let body = re.replace(&cur, "");
    for ln in body.lines() {
        let t = ln.trim();
        if let Some(no) = lead_num(t) {
            map.insert(no, t.to_string());
        }
    }
    map
}

/// 纯文本合并：替换【全书计划】（如给出）+ 追加本批章节计划行，返回合并后的大纲文本。
pub fn merge_plan_chunk_text(
    old: &str,
    plan_block: Option<&str>,
    lines: &[String],
    start_no: u64,
    end_no: u64,
    floor_no: u64,
    total: Option<u64>,
) -> Result<String, String> {
    let valid = validate_plan_chunk(lines, start_no, end_no, floor_no, total)?;
    let mut txt = old.trim().to_string();
    if let Some(pb) = plan_block.filter(|s| !s.trim().is_empty()) {
        txt = merge_full_plan_block(&txt, pb);
    }
    let existing = existing_plan_nos(&txt);
    let mut to_add: Vec<String> = Vec::new();
    for ln in valid {
        let no = lead_num(&ln).unwrap_or(0);
        if let Some(old_ln) = existing.get(&no) {
            if old_ln.trim() == ln.trim() {
                continue;
            }
            return Err(format!(
                "第{}章在章节计划里已有不同内容，拒绝覆盖：{}",
                no,
                first_n(old_ln, 30)
            ));
        }
        to_add.push(ln);
    }
    if !to_add.is_empty() {
        let cur = _outline_cut(&txt, "章节计划");
        let mut body = if cur.is_empty() {
            String::new()
        } else {
            Regex::new(r"(?m)^【章节计划】[^\n]*\n?")
                .unwrap()
                .replace(&cur, "")
                .trim_matches('\n')
                .to_string()
        };
        for ln in to_add {
            if !body.is_empty() {
                body.push('\n');
            }
            body.push_str(&ln);
        }
        let new_sec = format!("【章节计划】\n{}", body.trim());
        txt = if !cur.is_empty() {
            txt.replacen(&cur, &new_sec, 1)
        } else {
            let before = _outline_cut(&txt, "已写章节");
            if !before.is_empty() {
                txt.replacen(&before, &format!("{}\n\n{}", new_sec, before), 1)
            } else if txt.trim().is_empty() {
                format!("# 大纲\n\n{}", new_sec)
            } else {
                format!("{}\n\n{}", txt.trim_end(), new_sec)
            }
        };
    }
    let body = _outline_reorder(&txt);
    Ok(if body.starts_with("# 大纲") {
        body
    } else {
        format!("# 大纲\n\n{}", body)
    })
}

fn check_fixed_path(name: &str, call: &Value) -> Result<(), String> {
    let Some(path) = call.get("path").and_then(Value::as_str) else {
        return Ok(());
    };
    let p = path.trim();
    if p.is_empty() {
        return Ok(());
    }
    let d = _novel_dir(name);
    let allowed = [
        d.join("大纲.md"),
        d.join("章节计划.md"),
        PathBuf::from("大纲.md"),
        PathBuf::from("章节计划.md"),
    ];
    let pb = PathBuf::from(p);
    if allowed.iter().any(|x| *x == pb) {
        Ok(())
    } else {
        Err(format!(
            "append_plan_chunk 只允许写当前书《{}》的章节计划，拒绝路径：{}",
            name, p
        ))
    }
}

/// 程序托管工具入口：只支持 `op=append_plan_chunk`，固定目标为当前书的章节计划。
pub fn novel_plan_tool(name: &str, call: &Value) -> Result<Value, String> {
    safe_book_name(name)?;
    let d = _novel_dir(name);
    if !d.is_dir() {
        return Err(format!("《{}》目录不存在", name));
    }
    let op = call.get("op").and_then(Value::as_str).unwrap_or("").trim();
    if op != "append_plan_chunk" {
        return Err(format!("未知的章节计划写入工具操作：{}", op));
    }
    check_fixed_path(name, call)?;
    let start_no = call.get("start_no").and_then(Value::as_u64).unwrap_or(0);
    let end_no = call.get("end_no").and_then(Value::as_u64).unwrap_or(0);
    let floor_no = call.get("floor_no").and_then(Value::as_u64).unwrap_or(0);
    let total = call.get("total").and_then(Value::as_u64).filter(|x| *x > 0);
    let lines: Vec<String> = call
        .get("lines")
        .and_then(Value::as_array)
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    let plan_block = call.get("plan_block").and_then(Value::as_str);
    let written: HashSet<u64> = novel_chapters(name)
        .iter()
        .filter_map(|p| novel_chapter_no(p).map(|x| x as u64))
        .collect();
    for no in written {
        if no >= start_no && no <= end_no {
            return Err(format!("第{}章已有正文，拒绝重排该章计划", no));
        }
    }
    let old = novel_outline_read(name);
    let merged = merge_plan_chunk_text(
        &old,
        plan_block,
        &lines,
        start_no,
        end_no,
        floor_no.max(0),
        total,
    )?;
    if merged.trim() == old.trim() {
        let pm = novel_plan(name)["planned_max"].as_u64().unwrap_or(0);
        return Ok(json!({
            "ok": true,
            "op": "append_plan_chunk",
            "path": d.join("大纲.md").display().to_string(),
            "applied": 0,
            "planned_max": pm,
            "idempotent": true
        }));
    }
    let ts = stamp_short();
    _novel_bak(&d, "大纲.md", &ts);
    _novel_bak(&d, "章节计划.md", &ts);
    novel_outline_write(name, &merged)?;
    novel_refresh_prewrite(name, &["大纲.md", "章节计划.md"], false);
    let pm = novel_plan(name)["planned_max"].as_u64().unwrap_or(0);
    let next_no = pm + 1;
    novel_plan_checkpoint_write(
        name,
        floor_no,
        total,
        start_no.max(next_no),
        pm,
        "running",
        None,
    );
    Ok(json!({
        "ok": true,
        "op": "append_plan_chunk",
        "path": d.join("大纲.md").display().to_string(),
        "applied": end_no.saturating_sub(start_no) + 1,
        "planned_max": pm,
        "checkpoint": novel_plan_checkpoint_path(name).display().to_string()
    }))
}

#[cfg(test)]
mod plan_chunk_tests {
    use super::*;

    fn lines(a: u64, b: u64) -> Vec<String> {
        (a..=b)
            .map(|n| {
                format!(
                    "第{}章 第{}章名｜事件：1.甲做事 2.乙反应｜情绪：1.甲：平静→紧张｜钩子：悬念{}",
                    n, n, n
                )
            })
            .collect()
    }

    const BASE: &str = "# 大纲\n\n【全书计划】\n总章数：12\n结局：收束\n分卷：第一卷（第1-6章）：开局\n\n【章节计划】\n第1章 起点｜事件：1.旧事｜情绪：1.甲：平静→紧张｜钩子：旧\n\n【已写章节】\n第1章 起点：旧事。\n";

    #[test]
    fn validate_chunk_rejects_gap_duplicate_over_total_and_written() {
        let mut ls = lines(2, 5);
        assert!(validate_plan_chunk(&ls, 2, 5, 1, Some(12)).is_ok());
        ls.pop();
        assert!(validate_plan_chunk(&ls, 2, 5, 1, Some(12)).is_err());

        let mut dup = lines(2, 3);
        dup.push(dup[0].clone());
        assert!(validate_plan_chunk(&dup, 2, 3, 1, Some(12)).is_err());

        assert!(validate_plan_chunk(&lines(2, 3), 2, 3, 1, Some(2)).is_err());
        assert!(validate_plan_chunk(&lines(2, 3), 2, 3, 1, None).is_ok());
        // 已写章号不允许再被当成新批次
        assert!(validate_plan_chunk(&lines(1, 2), 1, 2, 1, Some(12)).is_err());
        assert!(validate_plan_chunk(&lines(1, 2), 0, 2, 0, Some(12)).is_err());
    }

    #[test]
    fn merge_appends_contiguous_batch_without_touching_other_sections() {
        let out = merge_plan_chunk_text(BASE, None, &lines(2, 4), 2, 4, 1, Some(12)).unwrap();
        assert!(out.contains("第1章 起点"));
        assert!(out.contains("第2章 第2章名"));
        assert!(out.contains("第3章 第3章名"));
        assert!(out.contains("第4章 第4章名"));
        assert!(out.contains("【已写章节】\n第1章 起点：旧事。"));
        assert!(out.contains("总章数：12"));
        // 重复同内容幂等
        let again = merge_plan_chunk_text(&out, None, &lines(2, 4), 2, 4, 1, Some(12)).unwrap();
        assert_eq!(again.trim(), out.trim());
    }

    #[test]
    fn merge_replaces_full_plan_only_when_initial_batch_supplies_it() {
        let new_block = "总章数：10\n结局：新结局\n分卷：第一卷（第1-5章）：新开局";
        let out =
            merge_plan_chunk_text(BASE, Some(new_block), &lines(2, 5), 2, 5, 1, Some(10)).unwrap();
        assert!(out.contains("总章数：10"));
        assert!(out.contains("结局：新结局"));
        assert!(!out.contains("总章数：12"));
        assert!(out.contains("第2章 第2章名"));
    }

    #[test]
    fn merge_refuses_overwriting_existing_different_line_or_written_chapter() {
        let mut ls = lines(1, 2);
        ls[0] = "第1章 被改写｜事件：1.新事｜情绪：1.甲：平→紧｜钩子：新".to_string();
        assert!(merge_plan_chunk_text(BASE, None, &ls, 1, 2, 0, Some(12)).is_err());
        // 已写章在工具层要拒绝（这里直接测 merge 的 chapter 1 若写成不同会拒绝覆盖）
        let mut ls2 = lines(2, 3);
        ls2[0] = "第2章 改｜事件：1.x｜情绪：1.x：平→紧｜钩子：x".to_string();
        let out = merge_plan_chunk_text(BASE, None, &ls2, 2, 3, 1, Some(12)).unwrap();
        assert!(out.contains("第2章 改"));
    }

    #[test]
    fn tool_appends_chunk_at_fixed_book_path_and_rejects_bad_path() {
        let root = std::env::temp_dir().join(format!(
            "sb-plan-tool-test-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let book = root.join("测试书");
        std::fs::create_dir_all(book.join("章节")).unwrap();
        novel_outline_write_at(&book, BASE).unwrap();
        let e = Env {
            home: root.clone(),
            novel_root: root.clone(),
            style_root: root.join("style"),
            logs_dir: root.join("logs"),
            port: 0,
            model: "local".to_string(),
            ctx: 16384,
        };
        set_env(e);
        let bad = novel_plan_tool(
            "测试书",
            &json!({
                "op": "append_plan_chunk",
                "path": "/tmp/other.md",
                "lines": lines(2, 3),
                "start_no": 2,
                "end_no": 3,
                "floor_no": 1,
                "total": 12
            }),
        );
        assert!(bad.is_err());
        let ok = novel_plan_tool(
            "测试书",
            &json!({
                "op": "append_plan_chunk",
                "lines": lines(2, 3),
                "start_no": 2,
                "end_no": 3,
                "floor_no": 1,
                "total": 12
            }),
        )
        .unwrap();
        assert_eq!(ok["applied"], 2);
        assert_eq!(ok["planned_max"], 3);
        let plan = novel_outline_read("测试书");
        assert!(plan.contains("第2章 第2章名") && plan.contains("第3章 第3章名"));
        let cp = novel_plan_checkpoint_read("测试书").unwrap();
        assert_eq!(cp["status"], "running");
        assert_eq!(cp["next_no"], 4);
        let dup = novel_plan_tool(
            "测试书",
            &json!({
                "op": "append_plan_chunk",
                "lines": lines(2, 3),
                "start_no": 2,
                "end_no": 3,
                "floor_no": 1,
                "total": 12
            }),
        )
        .unwrap();
        assert_eq!(dup["applied"], 0);
        assert_eq!(dup["idempotent"], true);
        assert!(novel_plan_tool("测试书", &json!({"op": "write_file", "lines": []})).is_err());
        std::fs::write(book.join("_计划临时记忆卡.json"), "{}").unwrap();
        novel_plan_temp_cleanup("测试书");
        assert!(!novel_plan_checkpoint_path("测试书").exists());
        assert!(!book.join("_计划临时记忆卡.json").exists());
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn 导入收口清理临时素材与总览但保留正式件与续跑档() {
        let root = std::env::temp_dir().join(format!(
            "sb-import-clean-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let book = root.join("测试书甲");
        std::fs::create_dir_all(book.join("章节")).unwrap();
        std::fs::create_dir_all(book.join(".人物")).unwrap();
        let e = Env {
            home: root.clone(),
            novel_root: root.clone(),
            style_root: root.join("style"),
            logs_dir: root.join("logs"),
            port: 0,
            model: "local".to_string(),
            ctx: 16384,
        };
        set_env(e);
        std::fs::write(book.join(crate::novel::MATERIAL_FILE), "素材甲").unwrap();
        std::fs::write(book.join("_分段总览.md"), "总览甲").unwrap();
        std::fs::write(book.join("_计划临时记忆卡.json"), "{}").unwrap();
        std::fs::write(book.join("_分段汇总进度.json"), "{}").unwrap();
        std::fs::write(book.join("人物状态.md"), "正式卡").unwrap();
        std::fs::write(book.join("章节").join("第001章·甲.md"), "正文").unwrap();
        std::fs::write(book.join(".人物").join("人物表.json"), "{}").unwrap();
        novel_import_temp_cleanup("测试书甲");
        assert!(
            !book.join(crate::novel::MATERIAL_FILE).exists(),
            "逐章素材应被导入收口清理"
        );
        assert!(
            !book.join("_分段总览.md").exists(),
            "分段总览应被导入收口清理"
        );
        assert!(
            !book.join("_计划临时记忆卡.json").exists(),
            "计划临时件应被顺带清理"
        );
        assert!(
            book.join("_分段汇总进度.json").exists(),
            "失败续跑档不得被成功清理碰"
        );
        assert!(book.join("人物状态.md").exists(), "正式记忆卡不得被删");
        assert!(
            book.join("章节").join("第001章·甲.md").exists(),
            "章节正文不得被删"
        );
        assert!(
            book.join(".人物").join("人物表.json").exists(),
            ".人物 数据不得被删"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn 导入成功收口全部换成导入级清理() {
        let ip = include_str!("../n08/with_cast_in_import.rs");
        assert!(
            ip.matches("crate::novel::novel_import_temp_cleanup(&name)")
                .count()
                >= 3,
            "三个导入成功收口没全换成 novel_import_temp_cleanup"
        );
        assert!(
            !ip.contains("crate::novel::novel_plan_temp_cleanup"),
            "成功收口不得再残留仅计划级清理"
        );
    }
}
