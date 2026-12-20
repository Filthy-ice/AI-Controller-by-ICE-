//! n17::novel_clean_then_append
use super::*;

// ---------------------------------------------------------------- 14439 novel_clean_then_append

/// 旧版 `novel_clean_then_append`：勾了「移除非正文内容」走这条路：两步，中间不重抄原文，改完不动记忆卡。
/// 记忆卡只在真的续写出了新内容、且改的是最后一章时按新版重算——
/// 清理那一轮不算：删掉的是求票和广告，故事没变，重算四张卡纯属白烧一次模型。
#[allow(clippy::too_many_arguments)]
pub fn novel_clean_then_append(
    name: &str,
    path: &Path,
    note: &str,
    words: u64,
    progress: &mut dyn FnMut(&str, f64),
    strip: bool,
) -> (bool, String) {
    let _guard = match novel_book_lock(name, false) {
        Ok(g) => g,
        Err(msg) => {
            act_log("小说工坊", &format!("✗ {}", msg));
            return (false, msg);
        }
    };
    if !path.exists() {
        return (false, "没有这个章节文件".to_string());
    }
    let old = _read(path);
    let old_words = nws(&old);
    let n: i64 = {
        let x = chapter_no_of(path);
        if x != 0 {
            x
        } else {
            novel_context(name)["next_no"].as_i64().unwrap_or(1) - 1
        }
    };
    let mut note = note.trim().to_string();
    let mut srep = String::new();
    let mut base = old.clone();
    if strip {
        let (_changed, base_new, srep_new) = novel_clean_junk(name, path, &mut *progress);
        base = base_new;
        srep = srep_new;
        progress(&format!("第一步清理：{}", srep), 0.4);
    }
    let mut body = base.clone();
    let mut arep = String::new();
    let mut words = words;
    let appending = !note.is_empty() || words > 0;
    if appending {
        if words == 0 {
            words = MIN_WORDS;
        }
        progress(&format!("第二步：只写新段落，目标约 {} 字…", words), 0.5);
        let (ok, cont, arep_new) =
            novel_append_chapter(name, path, &note, words, &base, &mut *progress, "");
        arep = arep_new;
        if !ok {
            if strip && base != old {
                _novel_write_cleaned(name, path, &old, &base, n, &srep, &mut *progress);
                return (
                    false,
                    format!(
                        "{}\n第一步清理已经落了盘：{}\n\
上面那句「原文一个字没动」指的是正文没动、非正文删了；\
改之前的整章原版在 回收站/修改前/。",
                        arep, srep
                    ),
                );
            }
            return (false, arep);
        }
        body = format!("{}\n\n{}", base.trim_end(), cont);
        if !_style_norm(&body).contains(&_style_norm(&base)) {
            return (
                false,
                "内部检查没过：拼回来的正文里找不到原来的整段，这一章一个字没写。".to_string(),
            );
        }
    }
    let mut got_words = nws(&body);
    if body == old {
        return (
            false,
            format!(
                "清理和续写都没找到要动的地方，这一章一个字没动。（{}{}）",
                srep, arep
            ),
        );
    }
    let pl = novel_plan(name);
    let plan_plan = pl["plan_all"].as_str().unwrap_or("").to_string();
    let (items, cut, cut_why) = novel_req_set(name, &note, &plan_plan, n, &body);
    let (mut audit, mut asecs): (Vec<Value>, f64) = if items.is_empty() {
        (Vec::new(), 0.0)
    } else {
        novel_req_audit(&items, &body)
    };
    let mut hard = novel_req_hard(&audit);
    let (mut score, mut ok_n, mut tot_n) = novel_req_score(&audit);
    let gaps = novel_req_gaps(&audit);
    let mut redo: i64 = 0;
    // 跟写下一章、改这一章走同一道闸：实现度没到 NOVEL_REQ_DONE 就带着缺陷清单
    // 让模型再写一遍新段落。这里不用递归整个函数——清理是程序干的，重跑一遍白烧一次。
    if !gaps.is_empty() && score < NOVEL_REQ_DONE {
        progress(
            &format!(
                "验收：{} 条里真写到的只有 {} 条（实现度 {:.0}%，要求 ≥95%），\
带着清单重写续写的那段…",
                tot_n,
                ok_n,
                score * 100.0
            ),
            0.65,
        );
        let (ok2, cont2, rep2) =
            novel_append_chapter(name, path, &note, words, &base, &mut *progress, &gaps);
        if ok2
            && _style_norm(&format!("{}\n\n{}", base.trim_end(), cont2))
                .contains(&_style_norm(&base))
        {
            redo = 1;
            body = format!("{}\n\n{}", base.trim_end(), cont2);
            arep = rep2;
            got_words = nws(&body);
            if !items.is_empty() {
                let (a2, s2) = novel_req_audit(&items, &body);
                audit = a2;
                asecs += s2;
            }
            hard = novel_req_hard(&audit);
            let (s3, o3, t3) = novel_req_score(&audit);
            score = s3;
            ok_n = o3;
            tot_n = t3;
        }
    }
    if !hard.is_empty() {
        let parts = hard
            .iter()
            .map(|d| {
                format!(
                    "{}（{}）",
                    tchars(d.get("text").and_then(|v| v.as_str()).unwrap_or(""), 24),
                    tchars(d.get("why").and_then(|v| v.as_str()).unwrap_or(""), 40)
                )
            })
            .collect::<Vec<_>>()
            .join("；");
        return (
            false,
            format!(
                "验收：你点名的这几条，重写一遍之后新写的部分里根本没写：{}\n\
这一章没有改动（清理后的版本也没落盘，原文还是原样）。\n\
把这几条单独写清「要发生什么场面」再来一次。",
                parts
            ),
        );
    }
    let bak_dir = _novel_dir(name).join("回收站").join("修改前");
    let _ = std::fs::create_dir_all(&bak_dir);
    let base_name = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let bak = _novel_ch_bak(&bak_dir, &base_name);
    let _ = _write(&bak, &format!("{}\n", old));
    let _ = _write(path, &format!("{}\n", body));
    let junk = junk_hits(&body);
    let mut meta = novel_meta(name);
    if !meta.is_object() {
        meta = json!({});
    }
    let act_txt = if strip && appending {
        "清理+续写"
    } else if appending {
        "续写"
    } else {
        "清理"
    };
    let req_plan_n = items
        .iter()
        .filter(|d| d.get("src").and_then(|v| v.as_str()) == Some("计划"))
        .count();
    let req_ok_n = audit
        .iter()
        .filter(|d| !d.get("bad").map(py_truthy).unwrap_or(false))
        .count();
    let entry = json!({
        "no": n,
        "file": base_name,
        "chars": got_words,
        "was": old_words,
        "target": words,
        "act": act_txt,
        "strip": tchars(&srep, 120),
        "append": tchars(&arep, 120),
        "note": tchars(&note, 120),
        "secs": asecs,
        "req": items.len(),
        "req_plan": req_plan_n,
        "req_cut": cut.len(),
        "req_ok": req_ok_n,
        "req_hard": hard.len(),
        "req_score": round_n(score, 3),
        "redo": redo,
        "junk": junk.len(),
        "ts": now_ts()
    });
    if let Some(obj) = meta.as_object_mut() {
        let e = obj
            .entry("revised".to_string())
            .or_insert_with(|| json!([]));
        if !e.is_array() {
            *e = json!([]);
        }
        e.as_array_mut().unwrap().push(entry);
    }
    let _ = _novel_save_meta(name, &meta);
    let chs = novel_chapters(name);
    let mut mem =
        "\n记忆卡没动：清理掉的只是求票、广告这类非正文，剧情没变，用不着重算。".to_string();
    if appending {
        if !chs.is_empty() && chs.last().map(|p| p.as_path()) == Some(path) {
            progress("正在按新版重算记忆卡…", 0.9);
            let (okm, mmsg) = novel_update_memory(name, path, &mut *progress);
            mem = if okm {
                format!("\n记忆卡已按新版重算：{}", mmsg)
            } else {
                format!(
                    "\n⚠ 章节写好了，但记忆卡没能重算（{}）。点一次「只更新记忆」补上。",
                    mmsg
                )
            };
        } else {
            mem = "\n改的是中间的章节：记忆卡还是按旧版记的，程序不能拿中间一章重算全书记忆。\
要让记忆对上就用「重压记忆」把这本书从头过一遍。"
                .to_string();
        }
    }
    let mut warn = String::new();
    if redo > 0 && score >= NOVEL_REQ_DONE {
        warn += &format!(
            "\n✓ 第一遍验收有没写够的，带着清单重写那一段之后全补上了（实现度 {:.0}%）。",
            score * 100.0
        );
    } else if tot_n > 0 && score < NOVEL_REQ_DONE {
        let parts = audit
            .iter()
            .filter(|d| d.get("bad").map(py_truthy).unwrap_or(false))
            .map(|d| {
                let why = {
                    let w = d.get("why");
                    if w.map(py_truthy).unwrap_or(false) {
                        py_str(w.unwrap())
                    } else {
                        match d.get("verdict") {
                            Some(v) if py_truthy(v) => py_str(v),
                            _ => String::new(),
                        }
                    }
                };
                format!(
                    "{}（{}）",
                    tchars(d.get("text").and_then(|v| v.as_str()).unwrap_or(""), 24),
                    tchars(&why, 40)
                )
            })
            .collect::<Vec<_>>()
            .join("；");
        warn += &format!(
            "\n⚠ 实现度 {:.0}%（{}／{} 条），没到 95%，差在：{}\n\
已经带清单重写了一遍还差这些。这次照常保存（没有\
「影子都没有」的硬缺口，那种上面直接不落盘退回去了）；再点一次这一步，\
把这几条原样贴进要求框，比一次要它全补上管用。",
            score * 100.0,
            ok_n,
            tot_n,
            parts
        );
    }
    let softw = novel_req_soft(&audit);
    if !softw.is_empty() {
        warn += &format!(
            "\n△ 这几条验收模型判没做到／写得不够，可这条要求的字样还在稿子里\
（不是影子都没有），只提醒不拦：{}",
            novel_req_soft_txt(&softw)
        );
    }
    if !junk.is_empty() {
        warn += &format!(
            "\n⚠ 非正文还有残留：{}。程序不自动删——正文里真出现这些字样时\
自动删就是毁原文。再点一次这一步，或手动删掉那几行。",
            fmt_junk(&junk)
        );
    }
    warn += &novel_req_report(&audit, asecs);
    warn += &cut_why;
    let (b_jd, _jd, _ji) = jargon_strip(&body);
    body = b_jd;
    if _jd > 0 || _ji > 0 {
        if _jd > 0 {
            warn += &format!("\n删了 {} 行漏进正文的分镜备注词（直接接／紧接着）", _jd);
        }
        if _ji > 0 {
            warn += &format!(
                "\n⚠ 正文里有 {} 处像分镜备注的字眼（依据：／转场：），没动请目检",
                _ji
            );
        }
    }
    let port_opt = {
        let p = cur_port();
        if p == 0 { None } else { Some(p) }
    };
    let (b_pf, _pf, _pb) = punct_fix(&body, port_opt);
    body = b_pf;
    if _pf > 0 {
        warn += &format!("\n补了 {} 段漏掉的标点（只加标点，字没动）", _pf);
    }
    if !_pb.is_empty() {
        warn += &format!(
            "\n⚠ 有 {} 段一个标点都没有、补标点那趟核不过，原样留着请目检：{}",
            _pb.len(),
            _pb.iter().take(2).cloned().collect::<Vec<_>>().join("、")
        );
    }
    warn += &novel_break_note(name, n, &body, None, None, None, None);
    (
        true,
        format!(
            "第 {} 章两步跑完：{} 字 → {} 字\n\
第一步（清理，程序删）：{}\n\
第二步（续写，程序拼接）：{}\n\
原文保证：清理后的 {} 字原样在里面，模型只交了新段落，没碰过原文。\n\
{}{}\n改之前的整章原版留在 {}",
            n,
            old_words,
            got_words,
            srep,
            arep,
            nws(&base),
            mem,
            warn,
            bak.display()
        ),
    )
}
