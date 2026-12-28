//! cast::reconcile
use super::*;

pub fn novel_cast_cleanup(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》的人物表路径"));
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (false, format!("《{name}》还没有人物表"));
    };
    let book_text = novel_body_text(novel_root, name);
    let card_txt = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    let _ = &book_text;
    let mut msgs: Vec<String> = Vec::new();
    // 先补全人物性别/年龄/身份，再用完整人物表跑状态卡关系补全。
    cast = fill_sex_from_card(&cast, &card_txt);
    let (pm, c3) = fill_profile_from_card(&cast, &card_txt);
    cast = c3;
    if !pm.is_empty() {
        msgs.push(pm.join("；"));
    }
    let (kg, c4) = fix_kinds_gender(&cast);
    cast = c4;
    if !kg.is_empty() {
        msgs.push(kg.join("；"));
    }
    let (cm, c2) = fill_card_relations(&cast, &card_txt, port, model);
    cast = c2;
    if !cm.is_empty() {
        msgs.push(cm);
    }
    let mut ef = arr(&cast, "edges").to_vec();
    let fa = fix_aa_dir(&mut ef, &cast);
    let ages = cast_age_map(&cast);
    let mut sexmap: HashMap<String, String> = HashMap::new();
    for p in arr(&cast, "people") {
        let nm = s(p, "name");
        let sx = s(p, "sex");
        if !nm.is_empty() && (sx == "男" || sx == "女") {
            sexmap.insert(nm, sx);
        }
    }
    let fr = fix_rank_and_dup_sex(&mut ef, &ages, &sexmap);
    let fw = fix_relation_words(&mut ef, &sexmap);
    let fanc = fix_ancestor_roles_by_age(&mut ef, &ages);
    cast["edges"] = json!(ef);
    if !fa.is_empty() {
        msgs.push(format!("称呼方向摆正：{}", fa.join("；")));
    }
    if !fr.is_empty() {
        msgs.push(format!("排行/重复修正：{}", fr.join("；")));
    }
    if !fw.is_empty() {
        msgs.push(format!("关系词修正：{}", fw.join("；")));
    }
    if !fanc.is_empty() {
        msgs.push(format!("角色年龄修正：{}", fanc.join("；")));
    }
    {
        let (sg, cleaned) = sanitize_relation_gender(&cast);
        cast = cleaned;
        if !sg.is_empty() {
            msgs.push(format!("关系性别/方向修正：{}", sg.join("；")));
        }
    }
    // 清掉角色写成人物名的坏边（修错时可能被模型写进人名当角色）
    {
        let mut names_all: HashSet<String> = HashSet::new();
        for p in arr(&cast, "people") {
            let nm = s(p, "name");
            if !nm.is_empty() {
                names_all.insert(nm);
            }
            for al in str_arr(p, "aliases") {
                names_all.insert(al);
            }
        }
        let mut ef = arr(&cast, "edges").to_vec();
        let before = ef.len();
        ef.retain(|e| {
            let ar = s(e, "ar");
            let br = s(e, "br");
            let bad_ar = !ar.is_empty() && names_all.contains(&ar);
            let bad_br = !br.is_empty() && names_all.contains(&br);
            !(bad_ar || bad_br)
        });
        if ef.len() != before {
            cast["edges"] = json!(ef);
            msgs.push(format!(
                "摘掉角色写成人物名的坏关系 {} 条",
                before - ef.len()
            ));
        }
    }
    canon_edge_endpoints(&mut cast);
    let _ = save(style_root, &a, &cast);
    let (_, qmsg) = novel_cast_audit_relations(novel_root, style_root, name, port, model);
    if !qmsg.is_empty() {
        msgs.push(qmsg);
    }
    let (_, fmsg) = novel_cast_fill_relations(novel_root, style_root, name, port, model);
    if !fmsg.is_empty() {
        msgs.push(fmsg);
    }
    let (_, rnmsg) = novel_cast_refine(novel_root, style_root, name, port, model, 2);
    if !rnmsg.is_empty() {
        msgs.push(rnmsg);
    }
    let (_, amsg) = novel_cast_fill_calls(novel_root, style_root, name, port, model);
    if !amsg.is_empty() {
        msgs.push(amsg);
    }
    (
        true,
        if msgs.is_empty() {
            "人物表检查完成，没有要改的".to_string()
        } else {
            msgs.join("；")
        },
    )
}

pub fn novel_cast_reconcile_card(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: u16,
    model: &str,
) -> (bool, String) {
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, "找不到这本书的人物表路径".to_string());
    };
    let Some(mut cast) = load(style_root, &a) else {
        return (true, String::new());
    };
    let card_txt = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    if card_txt.trim().is_empty() {
        return (true, String::new());
    }
    let mut notes: Vec<String> = Vec::new();
    let (m1, c1, held) = card_sync(&cast, Some(port), model, &card_txt, None);
    cast = c1;
    if !m1.is_empty() {
        notes.push(m1);
    }
    let _ = held;
    // 先把人物表的性别/年龄/身份和卡补齐，再让关系轮次在全人物表注入下重走。
    cast = fill_sex_from_card(&cast, &card_txt);
    let (pm, cpm) = fill_profile_from_card(&cast, &card_txt);
    cast = cpm;
    if !pm.is_empty() {
        notes.push(pm.join("；"));
    }
    let (kg, ckg) = fix_kinds_gender(&cast);
    cast = ckg;
    if !kg.is_empty() {
        notes.push(kg.join("；"));
    }
    let (crm, crc) = fill_card_relations(&cast, &card_txt, port, model);
    cast = crc;
    if !crm.is_empty() {
        notes.push(crm);
    }
    let mut ef = arr(&cast, "edges").to_vec();
    let n = fix_aa_dir(&mut ef, &cast);
    cast["edges"] = json!(ef);
    if !n.is_empty() {
        notes.push(format!("称呼方向摆正：{}", n.join("；")));
    }
    let (sg, cleaned) = sanitize_relation_gender(&cast);
    cast = cleaned;
    if !sg.is_empty() {
        notes.push(sg.join("；"));
    }
    canon_edge_endpoints(&mut cast);
    let _ = save(style_root, &a, &cast);
    (true, notes.join("；"))
}

/// 旧版 `novel_cast_update`：把新写／改写出来的正文读一遍，认出的人和关系并进人物表。
#[allow(clippy::too_many_arguments)]
pub fn novel_cast_update(
    novel_root: &Path,
    style_root: &Path,
    name: &str,
    port: Option<u16>,
    model: &str,
    _ctx: u64,
    texts: Option<Vec<String>>,
    no: Option<u64>,
    why: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    if stop() {
        return (false, "已取消，人物表没更新".into());
    }
    let Some(a) = anchor(novel_root, style_root, name) else {
        return (false, format!("找不到《{name}》所在目录，人物表没更新"));
    };
    let mut no = no;
    let texts: Vec<String> = match texts {
        Some(v) => v.into_iter().filter(|t| !t.trim().is_empty()).collect(),
        None => {
            let chs = novel::chapters(novel_root, name);
            let Some(last) = chs.last() else {
                return (false, format!("《{name}》还没有正文，人物表没更新"));
            };
            if no.is_none() {
                no = Some(chapter_no_of(last));
            }
            let t = novel::read(last);
            if t.trim().is_empty() {
                Vec::new()
            } else {
                vec![t]
            }
        }
    };
    if texts.is_empty() {
        return (false, "这次没有正文可读，人物表没更新".into());
    }
    let card_txt = novel::read(&novel::book_dir(novel_root, name).join("人物状态.md"));
    let mut base = load(style_root, &a).unwrap_or_else(|| json!({}));
    if !card_txt.trim().is_empty() {
        base = fill_sex_from_card(&base, &card_txt);
    }
    let before_p = arr(&base, "people").len();
    let before_e = arr(&base, "edges").len();
    let mut merged = base.clone();
    let mut bad: Vec<String> = Vec::new();
    let mut done = 0usize;
    // CHG-008 T-003：势力表读一份随循环携带（章间新建的势力后一章可见），保存人物表同处落盘。
    let cast_fn = cast_file(style_root, &a);
    let mut facs = faction_load(&cast_fn).0;
    let mut facs_changed = false;
    // CHG-012 T-002：物品账读一份随循环携带（章间新建的物品后一章可见），势力表同处落盘。
    let mut items = items_load(&cast_fn).0;
    let mut items_changed = false;
    let no_i = no.unwrap_or(0) as i64;
    // day 口径照写章后年龄收口：时间线里本章节点的最大故事日，取不到（无时钟）给 0。
    let fac_day = cast_story_clock(novel_root, name)
        .map(|(cd, _)| {
            let tl = novel::timeline_load_at(&novel::book_dir(novel_root, name));
            cast_chapter_story_day(&tl, no_i, cd)
        })
        .unwrap_or(0);
    for (i, t) in texts.iter().enumerate() {
        if stop() {
            bad.push("已取消".into());
            break;
        }
        if let Some(pt) = port {
            progress(
                &format!("正在把{why}读进人物表（{}/{}）…", i + 1, texts.len()),
                0.05 + 0.30 * (i as f64) / texts.len().max(1) as f64,
            );
            let (ok1, msg1, c1, f1, i1) = cast_update_from_text(
                name, &merged, t, pt, model, why, &facs, no_i, fac_day, &items, &cast_fn,
            );
            if ok1 {
                merged = c1;
                if let Some(f2) = f1 {
                    facs = f2;
                    facs_changed = true;
                }
                if let Some(i2) = i1 {
                    items = i2;
                    items_changed = true;
                }
                done += 1;
            } else {
                bad.push(msg1);
            }
        } else {
            bad.push("没有可用的模型服务".into());
        }
    }
    if stop() {
        return (false, "已取消，人物表没更新".into());
    }
    let mut mg = String::new();
    let mut cs = String::new();
    let mut sm = String::new();
    if done > 0 {
        progress("人物表：合并/去重人物与关系…", 0.38);
        if let Some(n) = no {
            let label = format!("ch{n:03}");
            let _ = hist_save(style_root, &a, &base, &label);
        }
        if arr(&merged, "people").len() > 1 {
            if let Some(pt) = port {
                let (ok2, m2, c2) = cast_merge(style_root, &a, &merged, pt, model);
                mg = m2;
                merged = c2;
                if !ok2 {
                    bad.push(mg.clone());
                }
            }
        }
        if let Some(pt) = port {
            let (m2, fd) = drop_folded(novel_root, name, &merged, pt, model);
            merged = m2;
            if !fd.is_empty() {
                cs = if cs.is_empty() {
                    fd
                } else {
                    format!("{cs}；{fd}")
                };
            }
            progress("人物表：正在用人物状态卡对账人…", 0.44);
            let (cs2, m3, held) = card_sync(&merged, port, model, &card_txt, no);
            merged = m3;
            if !cs2.is_empty() {
                cs = if cs.is_empty() {
                    cs2
                } else {
                    format!("{cs}；{cs2}")
                };
            }
            let _ = &held;
            progress("人物表：正在先补齐人物性别/年龄/身份…", 0.46);
            merged = fill_sex_from_card(&merged, &card_txt);
            let (pm0, pmv0) = fill_profile_from_card(&merged, &card_txt);
            merged = pmv0;
            for m in pm0 {
                cs = if cs.is_empty() {
                    m
                } else {
                    format!("{cs}；{m}")
                };
            }
            let (kg0, ckg0) = fix_kinds_gender(&merged);
            merged = ckg0;
            if !kg0.is_empty() {
                cs = if cs.is_empty() {
                    kg0.join("；")
                } else {
                    format!("{cs}；{}", kg0.join("；"))
                };
            }
            progress("人物表：正在用人物状态卡补关系…", 0.48);
            let (rs, m4) = fill_card_relations(&merged, &card_txt, pt, model);
            merged = m4;
            if !rs.is_empty() {
                cs = if cs.is_empty() {
                    rs
                } else {
                    format!("{cs}；{rs}")
                };
            }
        } else {
            let (cs2, m3, held) = card_sync(&merged, port, model, &card_txt, no);
            merged = m3;
            if !cs2.is_empty() {
                cs = if cs.is_empty() {
                    cs2
                } else {
                    format!("{cs}；{cs2}")
                };
            }
            let _ = held;
        }
        let (m5, _n, say2) = drop_stale_suspects(novel_root, name, &merged);
        merged = m5;
        sm = say2;
        let mut ef = arr(&merged, "edges").to_vec();
        let an = fix_aa_dir(&mut ef, &merged);
        merged["edges"] = json!(ef);
        if !an.is_empty() {
            let part = format!(
                "称呼方向摆正：{}",
                an.iter().take(3).cloned().collect::<Vec<_>>().join("；")
            );
            cs = if cs.is_empty() {
                part
            } else {
                format!("{cs}；{part}")
            };
        }
        {
            let mut ef = arr(&merged, "edges").to_vec();
            let ages = cast_age_map(&merged);
            let mut sexmap: HashMap<String, String> = HashMap::new();
            for p in arr(&merged, "people") {
                let nm = s(p, "name");
                let sx = s(p, "sex");
                if !nm.is_empty() && (sx == "男" || sx == "女") {
                    sexmap.insert(nm, sx);
                }
            }
            let fr = fix_rank_and_dup_sex(&mut ef, &ages, &sexmap);
            let fw = fix_relation_words(&mut ef, &sexmap);
            let _ = fix_ancestor_roles_by_age(&mut ef, &ages);
            merged["edges"] = json!(ef);
            if !fr.is_empty() {
                cs = if cs.is_empty() {
                    fr.join("；")
                } else {
                    format!("{cs}；{}", fr.join("；"))
                };
            }
            if !fw.is_empty() {
                cs = if cs.is_empty() {
                    fw.join("；")
                } else {
                    format!("{cs}；{}", fw.join("；"))
                };
            }
        }
        // 年龄收口：模型本章改过年龄的人把锚点重钉到当前故事日，其余人按时间线机械推算（时间线空则不推）。
        if let Some((cd, cno)) = cast_story_clock(novel_root, name) {
            let cn = no.unwrap_or(0) as i64;
            let anchor_no = if cn > 0 { cn } else { cno };
            cast_age_repin_changed(&base, &mut merged, cd, anchor_no);
            let an = cast_age_advance(&mut merged, cd, anchor_no);
            if !an.is_empty() {
                let part = format!(
                    "年龄推进：{} 人（{}）",
                    an.len(),
                    an.iter().take(4).cloned().collect::<Vec<_>>().join("；")
                );
                cs = if cs.is_empty() {
                    part
                } else {
                    format!("{cs}；{part}")
                };
            }
        }
        canon_edge_endpoints(&mut merged);
        let _ = save(style_root, &a, &merged);
        // CHG-008 T-003：势力表在人物表落盘同处落盘；本轮补丁没碰过且没建过表→不落（无势力书不生空文件）。
        if facs_changed || faction_built(&facs) {
            let _ = faction_save(&cast_fn, &facs);
        }
        // CHG-012 T-002：物品账同处落盘；本轮补丁没碰过且没建过账→不落（无物品书不生空文件）。
        if items_changed || items_built(&items) {
            let _ = items_save(&cast_fn, &items);
            // QCK-334：对账落账后机械跟调占用快照重算（零模型调用；无槽位定义表时空转）。
            let _ = slots_occ_sync(&cast_fn);
        }
        if let Some(pt) = port {
            // 年龄推进之后补一道复核：卡/蓝图/原书定位句里逐字明写的精确年龄把推断值升明写。
            progress("人物表：正在按卡/蓝图/原书定位句复核推断年龄…", 0.57);
            let (rc_notes, rc_fail) =
                novel_cast_recheck_ages(novel_root, style_root, name, pt, model, progress);
            if !rc_notes.is_empty() {
                let part = format!(
                    "年龄复核：{} 人（{}）",
                    rc_notes.len(),
                    rc_notes
                        .iter()
                        .take(4)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("；")
                );
                cs = if cs.is_empty() {
                    part
                } else {
                    format!("{cs}；{part}")
                };
            }
            if let Some(f) = rc_fail {
                cs = if cs.is_empty() {
                    f
                } else {
                    format!("{cs}；{f}")
                };
            }
            progress("人物表：正在按原文证据复核现有关系…", 0.58);
            let (_, qmsg) = novel_cast_audit_relations(novel_root, style_root, name, pt, model);
            if !qmsg.is_empty() {
                cs = if cs.is_empty() {
                    qmsg
                } else {
                    format!("{cs}；{qmsg}")
                };
            }
            progress("人物表：正在按原文补缺失关系…", 0.60);
            let (_, rmsg) = novel_cast_fill_relations(novel_root, style_root, name, pt, model);
            if !rmsg.is_empty() {
                cs = if cs.is_empty() {
                    rmsg
                } else {
                    format!("{cs}；{rmsg}")
                };
            }
            let mut rprog = |st: &str, pc: f64| progress(st, 0.65 + 0.27 * pc.clamp(0.0, 1.0));
            let (_, rnmsg) =
                novel_cast_refine_p(novel_root, style_root, name, pt, model, 2, &mut rprog);
            if !rnmsg.is_empty() {
                cs = if cs.is_empty() {
                    rnmsg
                } else {
                    format!("{cs}；{rnmsg}")
                };
            }
            progress("人物表：正在核对关系里的称呼…", 0.94);
            let (_, amsg) = novel_cast_fill_calls(novel_root, style_root, name, pt, model);
            if !amsg.is_empty() {
                cs = if cs.is_empty() {
                    amsg
                } else {
                    format!("{cs}；{amsg}")
                };
            }
            progress("人物表：正在自动补全空称呼…", 0.945);
            let mut iprog = |st: &str, pc: f64| progress(st, 0.945 + 0.035 * pc.clamp(0.0, 1.0));
            let (_, imsg) =
                novel_cast_infer_calls(novel_root, style_root, name, pt, model, &mut iprog);
            if !imsg.is_empty() {
                cs = if cs.is_empty() {
                    imsg
                } else {
                    format!("{cs}；{imsg}")
                };
            }
            if let Some(v) = load(style_root, &a) {
                merged = v;
            }
        }
        progress("人物表：已入库", 0.995);
    }
    let mut say = format!(
        "《{name}》人物表：{before_p} 人 / {before_e} 条关系 → {} 人 / {} 条关系",
        arr(&merged, "people").len(),
        arr(&merged, "edges").len()
    );
    if !mg.is_empty() {
        say += &format!("；{mg}");
    }
    if !cs.is_empty() {
        say += &format!("；{cs}");
    }
    if !sm.is_empty() {
        say += &format!("；{sm}");
    }
    for s2 in kin_dangling(&card_txt, &merged) {
        say += &format!("；{s2}");
    }
    if !bad.is_empty() {
        return (
            false,
            format!(
                "{say}（没跑完：{}）",
                bad.iter().take(3).cloned().collect::<Vec<_>>().join("；")
            ),
        );
    }
    (true, say)
}

#[cfg(test)]
mod tests {
    use super::*;

    // QCK-282 T5：存量书「人物表检查」路径落盘后端点已归一、未知端点一条不删。
    #[test]
    fn 人物表检查落盘后端点已归一且未知端点保留() {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let novel_root =
            std::env::temp_dir().join(format!("qck282-clean-{}-{nanos}", std::process::id()));
        let book = novel_root.join("测试书甲");
        std::fs::create_dir_all(&book).unwrap();
        let style_root = novel_root.join("库");
        std::fs::create_dir_all(&style_root).unwrap();
        std::fs::write(
            book.join("测试书甲.txt"),
            "人物甲与人物丙的事件A；人物乙拾起物件A。",
        )
        .unwrap();
        let anchor = book.join("测试书甲.txt");
        let cast = json!({"people": [
                {"name": "人物甲", "aliases": ["昵称甲"], "n": 5, "sex": "男", "kind": "身份甲", "age": ""},
                {"name": "人物丙", "aliases": [], "n": 2, "sex": "女", "kind": "身份丙", "age": ""}
            ],
            "edges": [
                {"a": "昵称甲", "b": "人物丙", "rel": "关系A", "n": 1, "cues": ["依据句一"], "ar": "", "br": "", "aa": [], "layer": 1},
                {"a": "未知丁", "b": "人物丙", "rel": "关系B", "n": 1, "cues": ["依据句二"], "ar": "", "br": "", "aa": [], "layer": 1}
            ],
            "scan": {"offset": 1, "blocks": 1, "chars": 1, "done": true, "schema": SCHEMA}});
        save(&style_root, &anchor, &cast).unwrap();
        // port=1 连不上本地模型：并组/审计各步走失败路径，机械归一守卫仍要在落盘前生效。
        let (ok, say) = novel_cast_cleanup(&novel_root, &style_root, "测试书甲", 1, "模型");
        let _ = (ok, say);
        let disk = load(&style_root, &anchor).expect("检查后表还在");
        let es = arr(&disk, "edges");
        assert_eq!(es.len(), 2, "一条边不删：{es:?}");
        let hit = es
            .iter()
            .find(|e| s(e, "rel") == "关系A")
            .expect("关系A 边保留");
        assert_eq!(s(hit, "a"), "人物甲", "别称端点落盘前应归一成标准名");
        let dang = es
            .iter()
            .find(|e| s(e, "rel") == "关系B")
            .expect("未知端点边保留");
        assert_eq!(s(dang, "a"), "未知丁", "未知端点原样保留");
        std::fs::remove_dir_all(&novel_root).ok();
    }
}
