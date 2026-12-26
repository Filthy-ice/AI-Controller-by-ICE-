//! n08::novel_ledger_cards
use super::*;

// ---------------------------------------------------------------- 8228

/// 旧版 `novel_ledger_cards`：伏笔清单：整坨素材交给模型，它自己判哪条收回了。
pub fn novel_ledger_cards(name: &str, material: &str) -> (bool, String) {
    // CHG-022：提示词外置试点——模板走 prompts::render（foreshadow_ledger，默认模板与原 format! 逐字节等价，
    // 黄金回归见 prompts.rs tests；QCK-285 v0.3 REQ-006：伏笔清单只整理已有素材，本书写作要求在此只作参照）。
    let prompt = crate::prompts::render(
        &crate::novel::novel_root(),
        "foreshadow_ledger",
        &[
            ("genre_line", genre_line_for(name)),
            ("requirements_ref", novel_requirements_ref_block(name)),
            ("name", name.to_string()),
            ("material", _novel_feed_material(material)),
        ],
    );
    let r = match chat_semantic_auto(&prompt, SYS_PROMPT, MAX_OUT, 0.3) {
        Ok(r) => r,
        Err(e) => {
            return (
                false,
                format!("伏笔清单没生成（模型调用失败，finish=出错：{}）", e),
            );
        }
    };
    if r.think_only || r.text.trim().is_empty() {
        return (
            false,
            format!(
                "伏笔清单没生成（{}，finish={}）",
                novel_blank_reason(&r),
                r.finish
            ),
        );
    }
    let sec = sections(&r.text, &NOVEL_LEDGER_CARDS);
    let d = _novel_dir(name);
    let ts = stamp_short();
    // CHG-028 G1：已写前沿（与下方 foreshadow_done 同口径），落盘前机械丢弃埋章超前沿的行。
    let frontier = novel_chapters(name)
        .iter()
        .filter_map(|p| novel_chapter_no(p))
        .filter(|x| *x != 0)
        .max()
        .unwrap_or(0);
    let mut g1_dropped = 0usize;
    let mut got: Vec<String> = Vec::new();
    for key in NOVEL_LEDGER_CARDS {
        let mut val = sec.get(key).cloned().unwrap_or_default();
        if val.trim().is_empty() {
            continue;
        }
        if key == "伏笔清单" {
            let (kept, n) = foreshadow_g1_filter(&val, frontier);
            g1_dropped = n;
            val = kept;
            if val.trim().is_empty() {
                got.push(format!("{} 0 字（埋章全超已写前沿，没落盘）", key));
                continue;
            }
        }
        let key_md = format!("{}.md", key);
        _novel_bak(&d, &key_md, &ts);
        let _ = _write(&d.join(&key_md), &format!("# {}\n\n{}\n", key, val.trim()));
        if key == "伏笔清单" {
            // 程序写的清单记下 sha：没记过的新书会被当成"手改版"（只许改回收标记）。
            let mut meta = novel_meta(name);
            meta["foreshadow_sha"] = json!(sha1_hex8(_read(&d.join(&key_md)).as_bytes()));
            let nos: Vec<i64> = novel_chapters(name)
                .iter()
                .filter_map(|p| novel_chapter_no(p))
                .filter(|x| *x != 0)
                .collect();
            meta["foreshadow_done"] = json!(nos.iter().copied().max().unwrap_or(0));
            let _ = _novel_save_meta(name, &meta);
        }
        got.push(format!("{} {} 字", key, ch_len(&val)));
    }
    if got.is_empty() {
        return (
            false,
            format!(
                "模型没按【伏笔清单】这个标题分段，清单没解析出来（finish={}）",
                r.finish
            ),
        );
    }
    let mut msg = got.join("；");
    if g1_dropped > 0 {
        msg += &format!("；丢 {} 行埋章超已写前沿", g1_dropped);
    }
    (true, msg)
}

// ---------------------------------------------------------------- CHG-028 机械守卫

/// CHG-028 G1 纯函数：丢弃「（第X章埋）」章号＞已写前沿的行（只认埋章号；无埋章号的行不动）。
/// → (过滤后文本, 丢弃行数)
pub fn foreshadow_g1_filter(text: &str, frontier: i64) -> (String, usize) {
    let re = Regex::new(r"第(\d+)章埋").unwrap();
    let mut kept: Vec<&str> = Vec::new();
    let mut dropped = 0usize;
    for ln in text.split('\n') {
        let over = re
            .captures(ln)
            .and_then(|c| c[1].parse::<i64>().ok())
            .map(|x| x > frontier)
            .unwrap_or(false);
        if over {
            dropped += 1;
        } else {
            kept.push(ln);
        }
    }
    (kept.join("\n"), dropped)
}

/// CHG-028 G2 纯函数：把复核 JSON `{"recovered":[{"no":条号,"chapter":收章号}]}` 受控补丁到清单行上。
/// 只把命中的 `[未回收]` 行改成 `[已回收] …（第X章埋 / 第Y章收）`，其余行逐字不动；
/// 条号越界、收章号≤0 或＞已写前沿、同条号重复：程序忽略。→ (新行, 命中数, 忽略数)
pub fn foreshadow_recheck_apply(
    lines: &[String],
    recheck: &Value,
    frontier: i64,
) -> (Vec<String>, usize, usize) {
    // 只认行首的 [未回收]（镜像 n09 口径：手改标记行里也有"[未回收]"四个字，不能当成一条伏笔）
    let open_idx: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, ln)| ln.starts_with("[未回收]"))
        .map(|(i, _)| i)
        .collect();
    let mut out = lines.to_vec();
    let mut applied = 0usize;
    let mut ignored = 0usize;
    let mut seen: HashSet<i64> = HashSet::new();
    let arr = recheck
        .get("recovered")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for it in &arr {
        let no = recheck_num(it.get("no"));
        let ch = recheck_num(it.get("chapter"));
        let (Some(no), Some(ch)) = (no, ch) else {
            ignored += 1;
            continue;
        };
        if no < 1 || no > open_idx.len() as i64 || ch < 1 || ch > frontier || !seen.insert(no) {
            ignored += 1;
            continue;
        }
        let li = open_idx[(no - 1) as usize];
        let head = out[li].replacen("[未回收]", "[已回收]", 1);
        let head = head.trim_end();
        out[li] = if head.ends_with("）") && head.contains("章埋）") {
            let cut = head.chars().count() - 1;
            let stem: String = head.chars().take(cut).collect();
            format!("{} / 第{}章收）", stem, ch)
        } else {
            format!("{}（第{}章收）", head, ch)
        };
        applied += 1;
    }
    (out, applied, ignored)
}

fn recheck_num(v: Option<&Value>) -> Option<i64> {
    match v {
        Some(Value::Number(x)) => x.as_f64().map(|f| f as i64),
        Some(Value::String(s)) => s.trim().parse::<i64>().ok(),
        _ => None,
    }
}

/// CHG-028 G2：从逐章素材文本机械拼装「章号→内容行」摘要（批头【第X～Y章】内按组序对回章号；
/// 只取「内容：」一行，不喂全文、不喂计划）。
pub fn foreshadow_material_summaries(material: &str) -> Vec<(i64, String)> {
    let hdr = Regex::new(r"【第(\d+)(?:～(\d+))?章】").unwrap();
    let mut out: Vec<(i64, String)> = Vec::new();
    let mut cur: Option<(i64, i64)> = None;
    let mut idx = 0usize;
    for ln in material.split('\n') {
        let t = ln.trim();
        if let Some(c) = hdr.captures(t) {
            let a: i64 = c[1].parse().unwrap_or(0);
            let b: i64 = c.get(2).and_then(|m| m.as_str().parse().ok()).unwrap_or(a);
            cur = Some((a, b));
            idx = 0;
            continue;
        }
        let Some((a, b)) = cur else { continue };
        let rest = match t.strip_prefix("内容：").or_else(|| t.strip_prefix("内容:")) {
            Some(r) => r.trim(),
            None => continue,
        };
        let no = a + idx as i64;
        idx += 1;
        if no > b || rest.is_empty() {
            continue;
        }
        out.push((no, first_n(rest, 80)));
    }
    out
}

/// CHG-028 G2 落盘（受控补丁后）：先 _novel_bak 伏笔清单.md，写新行，meta foreshadow_sha 同步
/// （镜像 n09 既有口径：指纹恒等于 sha1_hex8(_read(文件))）。
fn foreshadow_recheck_commit(name: &str, new_lines: &[String]) -> bool {
    let d = _novel_dir(name);
    let p = d.join("伏笔清单.md");
    _novel_bak(&d, "伏笔清单.md", &stamp_short());
    let mut txt = new_lines.join("\n");
    if !txt.ends_with('\n') {
        txt.push('\n');
    }
    if _write(&p, &txt).is_err() {
        return false;
    }
    let mut meta = novel_meta(name);
    meta["foreshadow_sha"] = json!(sha1_hex8(_read(&p).as_bytes()));
    let _ = _novel_save_meta(name, &meta);
    true
}

/// CHG-028 G2 薄封装：整理后/写章后的伏笔状态复核。章摘要机械拼装＋一次模型批量二值判定
/// （镜像 n09 复核口径），命中行受控补丁改标[已回收]；extra 为刚写完的新章，追加「第N章：…」一行喂入。
pub fn foreshadow_recheck(
    name: &str,
    extra: Option<(i64, &str)>,
    progress: &mut dyn FnMut(&str, f64),
) -> String {
    let d = _novel_dir(name);
    let p = d.join("伏笔清单.md");
    if !p.is_file() {
        return String::new();
    }
    let old = _read(&p);
    let lines: Vec<String> = old.split('\n').map(|s| s.to_string()).collect();
    let open_idx: Vec<usize> = lines
        .iter()
        .enumerate()
        .filter(|(_, ln)| ln.starts_with("[未回收]"))
        .map(|(i, _)| i)
        .collect();
    if open_idx.is_empty() {
        return String::new();
    }
    let frontier = novel_chapters(name)
        .iter()
        .filter_map(|x| novel_chapter_no(x))
        .filter(|x| *x != 0)
        .max()
        .unwrap_or(0);
    let mut summaries = foreshadow_material_summaries(&_read(&d.join(NOVEL_MATERIAL_FILE)));
    if let Some((n, body)) = extra {
        let ws_re = Regex::new(r"\s+").unwrap();
        let one = ws_re.replace_all(body.trim(), " ").to_string();
        if !one.is_empty() {
            summaries.push((n, first_n(&one, 120)));
        }
    }
    if summaries.is_empty() {
        return "伏笔复核：没有章内容摘要可拼，跳过".to_string();
    }
    let lst = open_idx
        .iter()
        .enumerate()
        .map(|(k, &i)| format!("第{}条｜{}", k + 1, lines[i].trim()))
        .collect::<Vec<_>>()
        .join("\n");
    let sum_txt = summaries
        .iter()
        .map(|(no, s)| format!("第{}章：{}", no, s))
        .collect::<Vec<_>>()
        .join("\n");
    let prompt = format!(
        "下面是一本小说的【已写章内容摘要】（一行一章）和伏笔清单里还没回收的全部条目（条号在最前）。\n\
对每一条判断：这条悬着的事，到已写结尾（最晚第 {} 章）有没有结果或答案——\
回收判全跨度：线索在任何已写章（含埋它的当章）被兑现、揭晓或解决都算收，收章号填兑现／揭晓发生那一章；\
只是又提了一遍、有人答应以后再做、还没兑现的不算；只为解释当前剧情/设定/背景的解释性提及不算；拿不准不算。\n\
只输出 JSON：{{\"recovered\":[{{\"no\":条号,\"chapter\":收章号}}]}}，没回收的条目不要列，每条必须给收章号。\n\n\
【已写章内容摘要】\n{}\n\n【未回收的伏笔】\n{}",
        frontier, sum_txt, lst
    );
    progress("正在复核伏笔状态（全跨度回收，一问多行）…", 0.96);
    let r = match chat_auto(&prompt, "你是伏笔核对员。只输出 JSON。", 4096, 0.2) {
        Ok(r) => r,
        Err(e) => return format!("伏笔复核：模型调用失败（{}），跳过", e),
    };
    let data: Value = match brace_json(&r.text) {
        Some(m) => serde_json::from_str::<Value>(&m).unwrap_or_else(|_| json!({})),
        None => json!({}),
    };
    let data = if data.is_object() { data } else { json!({}) };
    let (new_lines, applied, ignored) = foreshadow_recheck_apply(&lines, &data, frontier);
    if applied == 0 {
        return format!(
            "伏笔复核：没判出回收{}",
            if ignored > 0 {
                format!("（越界忽略 {} 条）", ignored)
            } else {
                String::new()
            }
        );
    }
    if !foreshadow_recheck_commit(name, &new_lines) {
        return "伏笔复核：落盘失败，没更新".to_string();
    }
    format!(
        "伏笔复核：补标已回收 {} 条{}",
        applied,
        if ignored > 0 {
            format!("／越界忽略 {} 条", ignored)
        } else {
            String::new()
        }
    )
}

// ---------------------------------------------------------------- CHG-028 守卫与规则句测试

#[cfg(test)]
mod chg028_tests {
    use super::*;

    fn lines(vs: &[&str]) -> Vec<String> {
        vs.iter().map(|s| s.to_string()).collect()
    }

    /// G1：埋章号＞已写前沿的行程序丢弃并计数；无埋章号/未越界的行逐字保留。
    #[test]
    fn chg028_g1_drops_rows_beyond_written_frontier() {
        let text = [
            "# 伏笔清单",
            "",
            "[未回收] 甲的玉佩（第2章埋）",
            "[未回收] 庚城的旧约（第7章埋）",
            "[已回收] 乙的身份（第1章埋 / 第3章收）",
            "[未回收] 没有章号的一条",
        ]
        .join("\n");
        let (kept, dropped) = foreshadow_g1_filter(&text, 6);
        assert_eq!(dropped, 1);
        assert!(!kept.contains("庚城的旧约"));
        assert!(kept.contains("[未回收] 甲的玉佩（第2章埋）"));
        assert!(kept.contains("（第1章埋 / 第3章收）"));
        assert!(kept.contains("没有章号的一条"));
    }

    /// G2 纯函数：命中行改标[已回收]并写明收章；条号越界/收章越界/重复条号忽略；未命中行逐字不动。
    #[test]
    fn chg028_g2_apply_controlled_patch() {
        let src = lines(&[
            "# 伏笔清单",
            "",
            "[未回收] 甲的玉佩（第2章埋）",
            "[未回收] 乙的身份",
            "[未回收] 丙的旧约（第5章埋）",
            "[已回收] 丁的信物（第1章埋 / 第3章收）",
        ]);
        let rc = json!({"recovered":[
            {"no":1,"chapter":4},
            {"no":2,"chapter":9},
            {"no":99,"chapter":3},
            {"no":1,"chapter":5},
            {"no":3,"chapter":0}
        ]});
        let (out, applied, ignored) = foreshadow_recheck_apply(&src, &rc, 6);
        assert_eq!(applied, 1);
        assert_eq!(ignored, 4);
        assert_eq!(out[2], "[已回收] 甲的玉佩（第2章埋 / 第4章收）");
        assert_eq!(out[0], "# 伏笔清单");
        assert_eq!(out[3], "[未回收] 乙的身份");
        assert_eq!(out[4], "[未回收] 丙的旧约（第5章埋）");
        assert_eq!(out[5], "[已回收] 丁的信物（第1章埋 / 第3章收）");
    }

    /// G2 纯函数：没有（第X章埋）后缀的行追加收章括号。
    #[test]
    fn chg028_g2_apply_appends_suffix_when_no_bury_mark() {
        let src = lines(&["[未回收] 乙的身份（第3章埋：线索）"]);
        let (out, applied, ignored) =
            foreshadow_recheck_apply(&src, &json!({"recovered":[{"no":1,"chapter":5}]}), 6);
        assert_eq!((applied, ignored), (1, 0));
        assert_eq!(out[0], "[已回收] 乙的身份（第3章埋：线索）（第5章收）");
    }

    /// G2 素材机械拼装：批头【第X～Y章】内按组序对回章号，只取「内容：」行。
    #[test]
    fn chg028_g2_material_summaries_mechanical() {
        let m = [
            "# 《测试书甲》逐章素材",
            "",
            "【第1～2章】",
            "章名：开局",
            "内容：人物甲在庚城捡到玉佩。",
            "人物：甲",
            "伏笔：埋=玉佩来历",
            "",
            "章名：第二回",
            "内容：人物乙亮出旧信物。",
            "【第3章】",
            "章名：第三回",
            "内容：甲乙在城门口对峙。",
        ]
        .join("\n");
        let got = foreshadow_material_summaries(&m);
        assert_eq!(
            got,
            vec![
                (1, "人物甲在庚城捡到玉佩。".to_string()),
                (2, "人物乙亮出旧信物。".to_string()),
                (3, "甲乙在城门口对峙。".to_string())
            ]
        );
    }

    /// G2 落盘：先备份（回收站/修改前/记忆卡/伏笔清单.*.md 出现）、写新行补尾换行、meta foreshadow_sha 同步。
    #[test]
    fn chg028_g2_commit_backs_up_and_syncs_sha() {
        let name = "测试书甲";
        let root = std::env::temp_dir().join(format!(
            "sb-chg028-{}-{}-{:?}",
            std::process::id(),
            "cmt",
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let book = root.join("小说").join(name);
        std::fs::create_dir_all(&book).unwrap();
        std::fs::write(
            book.join("伏笔清单.md"),
            "# 伏笔清单\n\n[未回收] 甲的玉佩（第2章埋）\n",
        )
        .unwrap();
        crate::novel::set_env(crate::novel::Env {
            home: root.clone(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port: 1,
            model: "假模型".to_string(),
            ctx: 8192,
        });
        assert!(foreshadow_recheck_commit(
            name,
            &lines(&["# 伏笔清单", "", "[已回收] 甲的玉佩（第2章埋 / 第4章收）"])
        ));
        let bak_dir = book.join("回收站").join("修改前").join("记忆卡");
        let baks: Vec<_> = std::fs::read_dir(&bak_dir)
            .unwrap()
            .filter_map(|e| e.ok().map(|e| e.file_name().to_string_lossy().into_owned()))
            .filter(|s| s.starts_with("伏笔清单."))
            .collect();
        assert_eq!(baks.len(), 1, "应产生一份伏笔清单备份：{:?}", baks);
        let wrote = std::fs::read_to_string(book.join("伏笔清单.md")).unwrap();
        assert!(wrote.ends_with('\n'));
        assert!(wrote.contains("[已回收] 甲的玉佩（第2章埋 / 第4章收）"));
        let sha = novel_meta(name)["foreshadow_sha"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        assert_eq!(sha, sha1_hex8(_read(&book.join("伏笔清单.md")).as_bytes()));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// 三入口（逐章提料 / 清单整理模板＋oracle / 写章双闸）同口径挂全 R1-R4 关键词。
    #[test]
    fn chg028_rule_block_present_in_all_three_entries() {
        let e1 = include_str!("novel_extract_prompt.rs");
        let e2 = include_str!("../../prompt_defaults/foreshadow_ledger.md");
        let e2b = include_str!("../../prompts.rs");
        let e3 = include_str!("../n09.rs");
        for anchor in [
            "当场就范",
            "只为解释当前剧情",
            "含埋它的当章",
            "归章节计划模块",
        ] {
            assert!(
                e1.contains(anchor),
                "E1 缺 {}：{}",
                anchor,
                "novel_extract_prompt.rs"
            );
            assert!(
                e2.contains(anchor),
                "E2 模板缺 {}：{}",
                anchor,
                "foreshadow_ledger.md"
            );
            assert!(
                e2b.contains(anchor),
                "E2 oracle 缺 {}：{}",
                anchor,
                "prompts.rs"
            );
            assert!(e3.contains(anchor), "E3 缺 {}：{}", anchor, "n09.rs");
        }
    }
}
