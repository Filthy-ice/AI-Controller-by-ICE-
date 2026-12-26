//! n08::novel_model_reread_2
use super::*;

// ---------------------------------------------------------------- 8402

/// 旧版 `_novel_model_reread`：novel_model_reread 持锁之后的正体。
pub fn _novel_model_reread(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    parts: Option<&[(String, String)]>,
    titles: Option<&[String]>,
    cont: bool,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
    cards_only: bool,
) -> (bool, String, String, String) {
    let d = _novel_dir(name);
    let busy = novel_inflight();
    if busy != 0 {
        return (
            false,
            format!(
                "模型里还挂着上一趟任务的 {} 个请求没跑完（多半是刚被中断的那本）。\
这时候开这一本，几路挤同一块卡，提料就会少交、后面容易被逼着编——\
等那几个跑完，或者把这个模型服务停止再运行一次，然后重来。",
                busy
            ),
            String::new(),
            String::new(),
        );
    }
    let (parts_vec, titles_vec): (Vec<(String, String)>, Vec<String>) = if let Some(p) = parts {
        (p.to_vec(), titles.map(|t| t.to_vec()).unwrap_or_default())
    } else {
        let chs = novel_chapters(name);
        if chs.is_empty() {
            return (
                false,
                format!("《{}》还没有章节，没什么可重读的", name),
                String::new(),
                String::new(),
            );
        }
        let mut ps: Vec<(String, String)> = Vec::new();
        let mut ts: Vec<String> = Vec::new();
        for p in &chs {
            let stem = file_stem_of(p);
            ts.push(
                stem.split_once('·')
                    .map(|(_, b)| b.to_string())
                    .unwrap_or_default(),
            );
            ps.push((stem, _read(p)));
        }
        (ps, ts)
    };
    if parts_vec.is_empty() {
        return (
            false,
            format!("《{}》一章都没有", name),
            String::new(),
            String::new(),
        );
    }
    let parts = &parts_vec[..];
    let titles = &titles_vec[..];
    let ts = stamp_short();
    for fn_ in [
        "设定卡.md",
        "人物状态.md",
        "前情摘要.md",
        "故事线.md",
        "大纲.md",
        "章节计划.md",
    ] {
        _novel_bak(&d, fn_, &ts);
    }
    let (batches, raws, short, secs, groups) =
        novel_extract_material(name, parts, titles, progress, stop, NOVEL_EXTRACT_PATHS);
    if stop() {
        return (
            false,
            "已取消：素材还没混总落盘，重来一遍要重问".to_string(),
            String::new(),
            String::new(),
        );
    }
    let material = novel_material_text(name, &batches, &raws);
    let _ = _write(&d.join(NOVEL_MATERIAL_FILE), &material);
    let big_book =
        parts.len() > NOVEL_BIG_BOOK_CHAPS || ch_len(&material) > NOVEL_MATERIAL_FEED_MAX;
    let mut big_note = String::new();
    let memory_material = if big_book {
        progress("检测到大书：改为逐段滚动汇总（不截掉前文）…", 0.065);
        let mut pwrap = |st: &str, pc: f64| progress(st, 0.065 + 0.010 * pc.clamp(0.0, 1.0));
        match novel_big_rolling_digest(name, parts.len(), &groups, &mut pwrap, stop) {
            Ok((digest, nwin)) => {
                big_note = format!("\n大书分段滚动汇总：{} 段（前文未截断；进度可续跑）", nwin);
                digest
            }
            Err(e) => {
                return (
                    false,
                    format!(
                        "《{}》分段汇总没完成：{}（逐章素材在 {}，分段进度已保存）",
                        name, e, NOVEL_MATERIAL_FILE
                    ),
                    String::new(),
                    String::new(),
                );
            }
        }
    } else {
        material.clone()
    };
    let miss: Vec<usize> = (1..=parts.len())
        .filter(|no| !groups.contains_key(no))
        .collect();
    let thresh = 2usize.max(((parts.len() as f64) * NOVEL_REREAD_MAX_MISS) as usize);
    if !miss.is_empty() && miss.len() > thresh {
        let why = short
            .iter()
            .take(5)
            .map(|s| format!("· {}", s))
            .collect::<Vec<_>>()
            .join("\n");
        return (
            false,
            format!(
                "《{}》有 {}／{} 章始终没问到素材（多半是服务被停了或中断在半路），\
这一遍就到此为止：卡、大纲、章名都没动，免得拿半本的料去编全书。\n\
具体是这几条：\n{}\n\
素材留在 {} 里可以自己翻。把服务起好，再点一次「让模型重读全书」",
                name,
                miss.len(),
                parts.len(),
                why,
                NOVEL_MATERIAL_FILE
            ),
            String::new(),
            String::new(),
        );
    }
    progress(
        &format!(
            "素材混总好了（{} 字），正在让模型拆成设定卡 / 人物状态 / 前情摘要 / 故事线…",
            ch_len(&material)
        ),
        0.08,
    );
    let (ok1, msg1, bp_raw, plan_raw) = _novel_import_memory(
        name,
        parts,
        progress,
        &memory_material,
        cont,
        author_idea,
        blueprint_cb,
        cards_only,
    );
    if !ok1 && msg1.contains("已取消") {
        return (false, msg1, bp_raw, plan_raw);
    }
    progress(
        "设定卡/人物状态/前情摘要/故事线好了，正在整理伏笔清单和账本…",
        0.375,
    );
    let (ok2, msg2) = novel_ledger_cards(name, &memory_material);
    // CHG-028 G2 挂载①：清单整理成功后紧跟一次状态复核（全跨度回收二值判定）。
    let msg2 = if ok2 {
        let rc = foreshadow_recheck(name, None, progress);
        if rc.is_empty() {
            msg2
        } else {
            format!("{}；{}", msg2, rc)
        }
    } else {
        msg2
    };
    let (rows, short2) =
        novel_ledger_rows(name, titles, &batches, &raws, progress, stop, Some(&groups));
    let mut bad: Vec<String> = short.clone();
    bad.extend(short2);
    let mut n_written = 0usize;
    let mut named: Vec<(usize, String)> = Vec::new();
    if !rows.is_empty() {
        n_written = _novel_write_ledger(name, &rows);
        let only: HashSet<usize> = groups.keys().copied().collect();
        named = novel_give_real_names(name, &rows, true, Some(&only));
    } else {
        bad.push("账本一段都没写出来，大纲保持原样".to_string());
    }
    // 拆已有章节的场景表：拆不成不算重读失败——正文和记忆卡都已经落盘了。
    let mut sb_msg = String::new();
    if cur_port() != 0 && !stop() {
        let mut adapt =
            |t: &str, f: f64| progress(&format!("拆解场景：{}", t), 0.54f64.min(0.42 + 0.12 * f));
        // QCK-298：重读尾段补漏遍，只拆从没拆过的章。
        let (_sb_ok, m) = novel_storyboard_decompose_book(name, &mut adapt, stop, true, true, None);
        sb_msg = m;
    }
    progress("场景表好了，接下来建人物关系表…", 0.54);
    let n_miss_named = parts.len().saturating_sub(groups.len());
    let mut msg = format!(
        "重读《{}》：{} 章 / {} 批 / 提料 {:.0} 秒，素材 {} 字（中间临时件，导入收口会自动清理）{}\n\
记忆卡：{}\n{}\n账本：{} 章写进 大纲.md（目录和每章一行都由模型重写过）\n\
章名：{} 章换成模型起的真名（文件名一起改）{}",
        name,
        parts.len(),
        batches.len(),
        secs,
        ch_len(&material),
        big_note,
        if ok1 {
            msg1.clone()
        } else {
            format!("⚠ {}", msg1)
        },
        if ok2 {
            msg2.clone()
        } else {
            format!("⚠ {}", msg2)
        },
        n_written,
        named.len(),
        if named.len() == parts.len() {
            String::new()
        } else {
            format!("（没提到素材的 {} 章沿用原名，没让它们编）", n_miss_named)
        }
    );
    if !bad.is_empty() {
        msg.push_str(&format!("\n⚠ {}", bad.join("；")));
    }
    if !sb_msg.is_empty() {
        msg.push_str(&format!("\n场景表：{}", sb_msg));
    }
    act_log(
        "小说工坊",
        &format!(
            "《{}》重读全书：{} 章 / {} 批 / 素材 {} 字 / 账本 {} 行 / 改名 {} 章 / {} 章没提到素材没改名",
            name,
            parts.len(),
            batches.len(),
            ch_len(&material),
            n_written,
            named.len(),
            n_miss_named
        ),
    );
    (ok1 && ok2 && !rows.is_empty(), msg, bp_raw, plan_raw)
}

#[cfg(test)]
mod cont_switch_reread_tests {
    use super::*;
    use std::io::{Read, Write};

    fn tmp_root(tag: &str) -> PathBuf {
        let r = std::env::temp_dir().join(format!(
            "sb-qck284r-{}-{:?}-{}",
            std::process::id(),
            std::thread::current().id(),
            tag
        ));
        let _ = std::fs::remove_dir_all(&r);
        std::fs::create_dir_all(r.join("小说")).unwrap();
        std::fs::create_dir_all(r.join("文笔库")).unwrap();
        r
    }

    fn env_at(root: &Path, port: u16) {
        crate::novel::set_env(crate::novel::Env {
            home: root.to_path_buf(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port,
            model: "假模型".to_string(),
            ctx: 8192,
        });
    }

    /// 只回同一段话的假 llama-server。
    fn fake_server(reply: String) -> u16 {
        let payload =
            json!({"choices": [{"message": {"content": reply}, "finish_reason": "stop"}]})
                .to_string();
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            payload.len(),
            payload
        );
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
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
                let _ = s.write_all(resp.as_bytes());
                let _ = s.flush();
            }
        });
        port
    }

    fn cards_reply() -> String {
        "【设定卡】\n地点：测试城\n规则：事件A\n\n【人物状态】\n## 人物甲\n- 性别：女\n- 年龄：约20岁\n- 身份：测试员\n- 目标：查清事件A\n\n【前情摘要】\n人物甲在测试城遇上人物乙，发生了事件A。\n\n【故事线】\n1. 起：事件A\n2. 收：事件A 收尾\n\n【续写蓝图】\n已完结：是\n"
            .to_string()
    }

    /// 全局在飞请求数被别的测试占住时重试，避免并行串味。
    fn reread(
        name: &str,
        parts: &[(String, String)],
        titles: &[String],
        cont: bool,
    ) -> (bool, String) {
        let mut last = (false, String::new());
        for i in 0..5 {
            let mut prog = |_: &str, _: f64| {};
            let (o, m, _, _) = novel_model_reread(
                name,
                &mut prog,
                &|| false,
                Some(parts),
                Some(titles),
                cont,
                "",
                None,
                false,
            );
            last = (o, m);
            if !last.1.contains("上一趟任务") {
                return last;
            }
            std::thread::sleep(std::time::Duration::from_millis(100 * (i + 1)));
        }
        last
    }

    #[test]
    fn cont_switch_off_reaches_memory_step_through_reread_chain() {
        let root = tmp_root("chain-off");
        let port = fake_server(cards_reply());
        env_at(&root, port);
        let name = "测试书甲";
        let d = root.join("小说").join(name);
        std::fs::create_dir_all(&d).unwrap();
        let parts = vec![(
            "第1章·事件A".to_string(),
            "人物甲在测试城遇上人物乙，发生了事件A。".to_string(),
        )];
        let titles = vec!["事件A".to_string()];
        let (_, msg) = reread(name, &parts, &titles, false);
        let outline = std::fs::read_to_string(d.join("大纲.md")).unwrap_or_default();
        assert!(
            outline.contains("没勾续写开关"),
            "reread 链应把不续写传到底：{msg}\n{outline}"
        );
        assert!(
            std::fs::read_to_string(d.join("设定卡.md"))
                .unwrap_or_default()
                .contains("地点：测试城"),
            "四张记忆卡属保留步骤：{msg}"
        );
        assert!(
            !d.join("续写蓝图.md").exists(),
            "不勾续写开关不许落蓝图文件"
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn cont_switch_on_through_reread_chain_keeps_planning() {
        let root = tmp_root("chain-on");
        let port = fake_server(cards_reply());
        env_at(&root, port);
        let name = "测试书乙";
        let d = root.join("小说").join(name);
        std::fs::create_dir_all(&d).unwrap();
        let parts = vec![(
            "第1章·事件A".to_string(),
            "人物甲在测试城遇上人物乙，发生了事件A。".to_string(),
        )];
        let titles = vec!["事件A".to_string()];
        reread(name, &parts, &titles, true);
        let outline = std::fs::read_to_string(d.join("大纲.md")).unwrap_or_default();
        assert!(
            outline.contains("AI 判断原书已经完结"),
            "勾上时仍走蓝图判定：{outline}"
        );
        assert!(!outline.contains("没勾续写开关"), "勾上时不写待补模板");
        std::fs::remove_dir_all(&root).ok();
    }
}
