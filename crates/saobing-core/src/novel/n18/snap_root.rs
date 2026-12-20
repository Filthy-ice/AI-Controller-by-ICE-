//! n18::snap_root
use super::*;

// ---------------------------------------------------------------- 保存点（旧版 15931–16176）

/// 旧版 `_snap_root`：`<书>/保存点`。
pub fn _snap_root(name: &str) -> PathBuf {
    _novel_dir(name).join(NOVEL_SNAP_DIR)
}

/// 书目录 `.人物/` 里这张书的工坊人物表有几份（只数顶层 json，保存点/历史是子目录）。
fn count_cast_tables(dir: &Path) -> usize {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return 0;
    };
    rd.flatten()
        .filter(|e| {
            e.path().is_file() && e.path().extension().and_then(|s| s.to_str()) == Some("json")
        })
        .count()
}

/// 存点时把 `<书>/.人物/` 整树拷进 `<保存点>/.人物/`，返回顶层表份数（没建过表＝0）。
fn copy_book_cast(d: &Path, p: &Path) -> std::io::Result<usize> {
    let src = d.join(cast_mod::SUB_CAST);
    if !src.is_dir() {
        return Ok(0);
    }
    copy_tree(&src, &p.join(cast_mod::SUB_CAST))?;
    Ok(count_cast_tables(&src))
}

/// 旧版 `novel_snap_save`：把当前这本书整套存进 `<书>/保存点/<时间戳>/`。
pub fn novel_snap_save(name: &str, label: &str, title: &str) -> (bool, String, String) {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return (
            false,
            format!("《{}》这本书不在了（作品目录里找不到）", name),
            String::new(),
        );
    }
    let root = _snap_root(name);
    let ts0 = stamp();
    let mut p = root.join(&ts0);
    let mut n = 2usize;
    while p.exists() {
        // 同一秒连存两次不能互相盖掉
        p = root.join(format!("{}.{}", ts0, n));
        n += 1;
    }
    let ts = basename(&p);
    let res: std::io::Result<(bool, String, String)> = (|| {
        std::fs::create_dir_all(p.join("记忆卡"))?;
        std::fs::create_dir_all(p.join("章节"))?;
        let mut cards: Vec<Value> = Vec::new();
        let mut miss: Vec<String> = Vec::new();
        for fn_ in NOVEL_SNAP_CARDS {
            let src = d.join(fn_);
            if !src.exists() {
                miss.push(strip_md(fn_));
                continue;
            }
            std::fs::copy(&src, p.join("记忆卡").join(fn_)).map(|_| ())?;
            cards.push(json!([
                strip_md(fn_),
                _style_norm(&_read(&src)).chars().count()
            ]));
        }
        let chs = novel_chapters(name);
        for c in &chs {
            std::fs::copy(c, p.join("章节").join(basename(c))).map(|_| ())?;
        }
        // 分镜/（他 12-04 批的："存档也要保存镜像"）：每章的关联文件原样拷进去。
        let mut n_sb = 0usize;
        let sb_src = d.join(NOVEL_STORYBOARD_DIR);
        if sb_src.is_dir() {
            for f in list_md(&sb_src) {
                std::fs::create_dir_all(p.join(NOVEL_STORYBOARD_DIR))?;
                std::fs::copy(&f, p.join(NOVEL_STORYBOARD_DIR).join(basename(&f))).map(|_| ())?;
                n_sb += 1;
            }
        }
        let nj = d.join("novel.json");
        if nj.exists() {
            std::fs::copy(&nj, p.join("novel.json")).map(|_| ())?;
        }
        // 工坊人物表住在书目录里（`.人物/`，含表自己的保存点与历史），整本书存点要一起带上。
        let n_cast = copy_book_cast(&d, &p)?;
        let size = dir_size_bytes(&p);
        let ch_names: Vec<String> = chs.iter().map(|c| basename(c)).collect();
        let max_no = chs.iter().map(|c| _chapter_no(c)).max().unwrap_or(0);
        let msg = format!(
            "保存点 {}{}（{}）：{} 张卡{}＋{} 章正文{}{}，{:.1} KB",
            ts,
            if !title.is_empty() {
                format!("「{}」", title)
            } else {
                String::new()
            },
            label,
            cards.len(),
            if !miss.is_empty() {
                format!("（缺 {}）", miss.join("、"))
            } else {
                String::new()
            },
            chs.len(),
            if n_sb > 0 {
                format!("＋{} 份分镜", n_sb)
            } else {
                String::new()
            },
            if n_cast > 0 {
                format!("＋{} 份人物表", n_cast)
            } else {
                String::new()
            },
            size as f64 / 1024.0
        );
        let man = json!({
            "ts": ts,
            "label": label,
            "title": title,
            "cards": cards,
            "missing": miss,
            "chapters": ch_names,
            "storyboards": n_sb,
            "cast_files": n_cast,
            "max_no": max_no,
            "bytes": size,
            "when": when_now()
        });
        _write(&p.join("manifest.json"), &json_indent1(&man))
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        Ok((true, msg, ts.clone()))
    })();
    match res {
        Ok(v) => v,
        Err(exc) => {
            let _ = std::fs::remove_dir_all(&p);
            (false, format!("存不下：{}", os_err(&exc)), String::new())
        }
    }
}

/// 旧版 `novel_snap_delete`：删掉一个保存点。
pub fn novel_snap_delete(name: &str, ts: &str, hard: bool) -> (bool, String) {
    let p = _snap_root(name).join(ts);
    if !p.is_dir() {
        return (false, format!("保存点 {} 已经不在了（可能刚删过）", ts));
    }
    if hard {
        match std::fs::remove_dir_all(&p) {
            Ok(_) => {
                act_log("小说工坊", &format!("《{}》彻底删除保存点 {}", name, ts));
                return (true, format!("已彻底删掉保存点 {}（没进回收站）", ts));
            }
            Err(exc) => {
                return (
                    false,
                    format!("删不掉（{}）：{}", os_err(&exc), p.display()),
                );
            }
        }
    }
    let base = _novel_dir(name).join(NOVEL_TRASH).join("保存点");
    if let Err(exc) = std::fs::create_dir_all(&base) {
        return (
            false,
            format!("删不掉（{}）：{}", os_err(&exc), p.display()),
        );
    }
    let stamp_v = stamp();
    let mut dst = base.join(format!("{}.{}", ts, stamp_v));
    let mut n = 2usize;
    while dst.exists() {
        dst = base.join(format!("{}.{}-{}", ts, stamp_v, n));
        n += 1;
    }
    if let Err(exc) = move_path(&p, &dst) {
        return (
            false,
            format!("删不掉（{}）：{}", os_err(&exc), p.display()),
        );
    }
    let note = format!(
        "《{}》删掉的保存点挪在这里，一个目录一个点。\n\
要还原：把对应目录搬回 {}，并去掉名字里第二个日期后缀（\".{}\" 这一段），\
界面上就能重新看到它。\n",
        name,
        _snap_root(name).display(),
        stamp_v
    );
    let _ = _write(&base.join("_还原说明.txt"), &note);
    let bn = basename(&dst);
    act_log(
        "小说工坊",
        &format!("《{}》删掉保存点 {}（挪进 回收站/保存点/{}）", name, ts, bn),
    );
    (
        true,
        format!(
            "已删掉保存点 {}：整个目录挪进了 回收站/保存点/{}（要还原就搬回 保存点/ 并去掉第二个日期后缀）",
            ts, bn
        ),
    )
}

/// 旧版 `novel_snap_list`：保存点清单，新的在前。
pub fn novel_snap_list(name: &str) -> Vec<Value> {
    let mut entries = list_entries(&_snap_root(name));
    entries.sort_by(|a, b| {
        let ta = entry_mtime(a);
        let tb = entry_mtime(b);
        tb.partial_cmp(&ta)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| basename(b).cmp(&basename(a)))
    });
    let mut rows: Vec<Value> = Vec::new();
    for p in entries {
        if !p.is_dir() {
            continue;
        }
        let raw = _read(&p.join("manifest.json"));
        let mut man: Value = if raw.is_empty() {
            json!({})
        } else {
            match serde_json::from_str::<Value>(&raw) {
                Ok(v) => v,
                Err(_) => json!({}),
            }
        };
        if !man.is_object() {
            man = json!({});
        }
        if man.as_object().map(|o| o.is_empty()).unwrap_or(true) {
            let chs = list_md(&p.join("章节"));
            let cards: Vec<Value> = list_md(&p.join("记忆卡"))
                .iter()
                .map(|f| {
                    json!([
                        strip_md(&basename(f)),
                        _style_norm(&_read(f)).chars().count()
                    ])
                })
                .collect();
            let ch_names: Vec<String> = chs.iter().map(|c| basename(c)).collect();
            let max_no = chs.iter().map(|c| _chapter_no(c)).max().unwrap_or(0);
            let bytes = dir_size_bytes(&p);
            man = json!({
                "ts": basename(&p),
                "label": "手动",
                "title": "",
                "cards": cards,
                "chapters": ch_names,
                "max_no": max_no,
                "bytes": bytes
            });
        }
        if let Some(obj) = man.as_object_mut() {
            obj.insert("dir".to_string(), json!(p.to_string_lossy().to_string()));
        }
        rows.push(man);
    }
    rows
}

/// 旧版 `novel_snap_restore`：回到某个保存点：记忆卡＋正文＋账本一起换回去。
pub fn novel_snap_restore(name: &str, ts: &str, backup: bool) -> (bool, String) {
    let src = _snap_root(name).join(ts);
    if !src.is_dir() {
        return (
            false,
            format!("保存点 {} 已经不在了（被清掉过？重新存一个）", ts),
        );
    }
    let raw = _read(&src.join("manifest.json"));
    let _man: Value = if raw.is_empty() {
        json!({})
    } else {
        serde_json::from_str::<Value>(&raw).unwrap_or_else(|_| json!({}))
    };
    let mut want_cards: Vec<String> = list_md(&src.join("记忆卡"))
        .iter()
        .map(|f| basename(f))
        .collect();
    want_cards.sort();
    let mut want_ch: Vec<String> = list_md(&src.join("章节"))
        .iter()
        .map(|f| basename(f))
        .collect();
    want_ch.sort();
    if want_cards.is_empty() && want_ch.is_empty() {
        return (
            false,
            format!(
                "保存点 {} 里既没有记忆卡也没有正文，退不回去\
（这个点是在书还没内容时存的？）",
                ts
            ),
        );
    }
    let guard = match novel_book_lock(name, false) {
        Ok(g) => g,
        Err(_) => {
            return (
                false,
                "这本书正被另一路写着（写章／改章没结束），\
等它完了再回退，不然两路会互相盖掉"
                    .to_string(),
            );
        }
    };
    let d = _novel_dir(name);
    let trash = d.join(NOVEL_TRASH).join("回退剔除").join(ts);
    let mut rep: Vec<String> = Vec::new();
    let mut newts = String::new();
    if backup {
        let (ok, keep, newts2) = novel_snap_save(name, "回退前留底", "");
        if !ok {
            drop(guard);
            return (false, format!("回退前先保存现在这版就失败了：{}", keep));
        }
        newts = newts2;
        rep.push(format!("现在这版已存成保存点 {}", newts));
    }
    let run: std::io::Result<()> = (|| {
        let mut kept: Vec<String> = Vec::new();
        if !backup {
            // 不另存保存点（他嫌列表里越退越多），但把要盖掉的记忆卡挪进回收站留个底
            for fn_ in NOVEL_SNAP_CARDS {
                let p0 = d.join(fn_);
                if !p0.exists() {
                    continue;
                }
                std::fs::create_dir_all(trash.join("记忆卡"))?;
                std::fs::copy(&p0, trash.join("记忆卡").join(fn_)).map(|_| ())?;
                kept.push(strip_md(fn_));
            }
        }
        for fn_ in &want_cards {
            std::fs::copy(src.join("记忆卡").join(fn_.as_str()), d.join(fn_.as_str()))
                .map(|_| ())?;
        }
        let back: Vec<String> = NOVEL_SNAP_CARDS
            .iter()
            .filter(|fn_| !want_cards.iter().any(|x| x.as_str() == **fn_) && d.join(**fn_).exists())
            .map(|fn_| strip_md(fn_))
            .collect();
        for cn in &back {
            // 那个点还没有的卡，退回成占位而不是留着旧内容
            _write(
                &d.join(format!("{}.md", cn)),
                &format!("# {}\n\n（保存点 {} 那时这张卡还不存在。）\n", cn, ts),
            )
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
        }
        std::fs::create_dir_all(src.join("章节"))?;
        let have: HashSet<String> = novel_chapters(name).iter().map(|p| basename(p)).collect();
        let mut moved: Vec<String> = Vec::new();
        let mut chs = novel_chapters(name);
        chs.sort();
        for p in &chs {
            let b = basename(p);
            if want_ch.iter().any(|x| x == &b) {
                continue;
            }
            std::fs::create_dir_all(&trash)?;
            let dst = trash.join(&b);
            std::fs::rename(p, &dst)?;
            moved.push(b);
        }
        let mut restored: Vec<String> = Vec::new();
        for b in &want_ch {
            if have.contains(b) {
                continue; // 那个点有、现在没有 → 从保存点补回来
            }
            std::fs::copy(src.join("章节").join(b), d.join("章节").join(b)).map(|_| ())?;
            restored.push(b.clone());
        }
        let snap_nj = src.join("novel.json");
        if snap_nj.exists() {
            std::fs::copy(&snap_nj, d.join("novel.json")).map(|_| ())?;
        }
        // 工坊人物表跟着回档：现表先进回收站留底，再换回那个点的副本（老快照没带 .人物/ 就不动现表）。
        let snap_cast = src.join(cast_mod::SUB_CAST);
        let cur_cast = d.join(cast_mod::SUB_CAST);
        if snap_cast.is_dir() {
            if cur_cast.is_dir() {
                std::fs::create_dir_all(trash.join("人物表"))?;
                move_path(&cur_cast, &trash.join("人物表").join(cast_mod::SUB_CAST))?;
            }
            copy_tree(&snap_cast, &cur_cast)?;
            rep.push(format!(
                "人物表换回 {} 份（被换下来的在 回收站/回退剔除/{}/人物表/）",
                count_cast_tables(&cur_cast),
                ts
            ));
        } else {
            rep.push("那个点还没把人物表搬进书目录，人物表没动".to_string());
        }
        // 分镜/（他 12-04 批的："回档也要回去"）：回档必须回到快照当时的状。
        let cur_sb = d.join(NOVEL_STORYBOARD_DIR);
        let snap_sb = src.join(NOVEL_STORYBOARD_DIR);
        let sb_before = if cur_sb.is_dir() {
            list_md(&cur_sb).len()
        } else {
            0
        };
        let mut sb_set: Vec<String> = Vec::new();
        if sb_before > 0 {
            let tbase = d.join(NOVEL_TRASH).join(format!("分镜-回档前-{}", ts));
            let mut tdst = tbase.clone();
            let mut tn = 2usize;
            while tdst.exists() {
                tdst = PathBuf::from(format!("{}-{}", tbase.to_string_lossy(), tn));
                tn += 1;
            }
            move_path(&cur_sb, &tdst)?;
            sb_set.push(format!(
                "回档前的 {} 份挪进了 {}",
                sb_before,
                relpath(&tdst, &d)
            ));
        }
        let mut want_sb: Vec<String> = if snap_sb.is_dir() {
            list_md(&snap_sb).iter().map(|f| basename(f)).collect()
        } else {
            Vec::new()
        };
        want_sb.sort();
        std::fs::create_dir_all(&cur_sb)?;
        for f in &want_sb {
            std::fs::copy(snap_sb.join(f), cur_sb.join(f)).map(|_| ())?;
        }
        sb_set.insert(0, format!("分镜 {} 份 → {} 份", sb_before, want_sb.len()));
        rep.push(format!(
            "记忆卡换回 {} 张{}",
            want_cards.len(),
            if !back.is_empty() {
                format!("；那张点那时还没有，写成占位：{}", back.join("、"))
            } else {
                String::new()
            }
        ));
        rep.push(format!("正文 {} 章 → {} 章", have.len(), want_ch.len()));
        if !moved.is_empty() {
            let names: Vec<String> = moved.iter().take(6).map(|x| strip_md(x)).collect();
            rep.push(format!(
                "比这个点晚写的 {} 章已挪进 回收站/回退剔除/{}/：{}{}",
                moved.len(),
                ts,
                names.join("、"),
                if moved.len() > 6 { "…" } else { "" }
            ));
        }
        if !kept.is_empty() {
            rep.push(format!(
                "现在这版的记忆卡留在 回收站/回退剔除/{}/记忆卡/（不是保存点）",
                ts
            ));
        }
        if !restored.is_empty() {
            let names: Vec<String> = restored.iter().take(6).map(|x| strip_md(x)).collect();
            rep.push(format!(
                "从保存点补回 {} 章：{}",
                restored.len(),
                names.join("、")
            ));
        }
        rep.push(format!(
            "{}{}",
            sb_set.join("；"),
            if want_sb.is_empty() {
                "（老快照没有 分镜/，回档后就是没有）"
            } else {
                ""
            }
        ));
        Ok(())
    })();
    if let Err(exc) = run {
        let tail = if !newts.is_empty() {
            format!(
                "\n现在这版的留底在 保存点/{}，手工把里面的文件拷回去就能恢复",
                newts
            )
        } else {
            String::new()
        };
        drop(guard);
        return (
            false,
            format!(
                "回退中途出错（{}）：{}{}",
                os_err(&exc),
                rep.join("；"),
                tail
            ),
        );
    }
    act_log(
        "小说工坊",
        &format!("《{}》回到保存点 {}：{}", name, ts, rep.join("；")),
    );
    drop(guard);
    (
        true,
        format!("《{}》已回到 {}。{}", name, ts, rep.join("；")),
    )
}
