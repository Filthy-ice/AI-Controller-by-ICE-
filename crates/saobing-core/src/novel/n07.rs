//! 旧版 llama-console.py 6674–8026 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Instant;

// ---------------------------------------------------------------- 本片常量（旧版 7420–8026 段）

/// 旧版 `NOVEL_PREWRITE`（与 n06 同口径，私有副本免得跨模块依赖）。
const NOVEL_PREWRITE: &str = ".写前";

/// 旧版 `NOVEL_STORYBOARD_DIR`：分镜目录名。
const STORYBOARD_DIR: &str = "分镜";

/// 旧版 `NOVEL_RESIDUE_CARDS`：残留对账要扫的卡。
const NOVEL_RESIDUE_CARDS: [&str; 7] = [
    "人物状态.md",
    "其他.md",
    "伏笔清单.md",
    "大纲.md",
    "故事线.md",
    "前情摘要.md",
    "设定卡.md",
];

/// 旧版 `NOVEL_MATERIAL_FEED_MAX`：整坨素材最多喂这么多字（≈39000 token）。
pub const NOVEL_MATERIAL_FEED_MAX: usize = 60000;

// ---------------------------------------------------------------- 文本小工具

/// 旧版 `re.split(r"(?<=[…])", s)`：在每个分隔字之后断开、分隔字留在前一段。

fn placeholder_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^第\s*\d+\s*段$").unwrap())
}

fn ad_title_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(www\.|\.com|\.net|下载自|Download|搜书吧|搜索吧|域名)").unwrap()
    })
}

fn chapter_no_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^第\s*(\d+)\s*章").unwrap())
}

/// 文本里点名的所有章号（旧版 `re.findall(r"第\s*(\d+)\s*章", s)`）。
fn chapter_nos_in(s: &str) -> HashSet<u64> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"第\s*(\d+)\s*章").unwrap());
    re.captures_iter(s)
        .filter_map(|c| c.get(1).and_then(|m| m.as_str().parse::<u64>().ok()))
        .collect()
}

/// 旧版 `hashlib.sha1(...).hexdigest()[:8]`（style.rs 的 sha1 是私有的，这里自带一份）。
fn sha1_hex8(data: &[u8]) -> String {
    fn sha1(data: &[u8]) -> [u8; 20] {
        let mut h: [u32; 5] = [0x67452301, 0xEFCDAB89, 0x98BADCFE, 0x10325476, 0xC3D2E1F0];
        let mut msg = data.to_vec();
        let bit_len = (data.len() as u64).wrapping_mul(8);
        msg.push(0x80);
        while msg.len() % 64 != 56 {
            msg.push(0);
        }
        msg.extend_from_slice(&bit_len.to_be_bytes());
        for chunk in msg.chunks(64) {
            let mut w = [0u32; 80];
            for i in 0..16 {
                w[i] = u32::from_be_bytes([
                    chunk[i * 4],
                    chunk[i * 4 + 1],
                    chunk[i * 4 + 2],
                    chunk[i * 4 + 3],
                ]);
            }
            for i in 16..80 {
                w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
            }
            let (mut a, mut b, mut c, mut d, mut e) = (h[0], h[1], h[2], h[3], h[4]);
            for i in 0..80 {
                let (f, k) = match i {
                    0..=19 => ((b & c) | ((!b) & d), 0x5A827999u32),
                    20..=39 => (b ^ c ^ d, 0x6ED9EBA1u32),
                    40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1BBCDCu32),
                    _ => (b ^ c ^ d, 0xCA62C1D6u32),
                };
                let temp = a
                    .rotate_left(5)
                    .wrapping_add(f)
                    .wrapping_add(e)
                    .wrapping_add(k)
                    .wrapping_add(w[i]);
                e = d;
                d = c;
                c = b.rotate_left(30);
                b = a;
                a = temp;
            }
            h[0] = h[0].wrapping_add(a);
            h[1] = h[1].wrapping_add(b);
            h[2] = h[2].wrapping_add(c);
            h[3] = h[3].wrapping_add(d);
            h[4] = h[4].wrapping_add(e);
        }
        let mut out = [0u8; 20];
        for (i, v) in h.iter().enumerate() {
            out[i * 4..i * 4 + 4].copy_from_slice(&v.to_be_bytes());
        }
        out
    }
    sha1(data)
        .iter()
        .take(4)
        .map(|b| format!("{:02x}", b))
        .collect()
}

// ---------------------------------------------------------------- 7424

/// 旧版 `_residue_alive`：章节/ 里真有正文的章号集合。
pub fn _residue_alive(d: &Path) -> HashSet<u64> {
    let mut have: HashSet<u64> = HashSet::new();
    let chd = d.join("章节");
    if chd.is_dir() {
        if let Ok(rd) = std::fs::read_dir(&chd) {
            let re = chapter_no_re();
            for e in rd.filter_map(|e| e.ok()) {
                let fn_ = e.file_name().to_string_lossy().into_owned();
                if let Some(c) = re.captures(&fn_) {
                    if let Some(no) = c.get(1).and_then(|m| m.as_str().parse::<u64>().ok()) {
                        have.insert(no);
                    }
                }
            }
        }
    }
    have
}

// ---------------------------------------------------------------- 7436

/// 旧版 `_residue_drop`：把点名已删章的行（前情摘要按句）删掉 → (新文本, 删了几处)。
pub fn _residue_drop(sec: &str, dead: &dyn Fn(&str) -> bool, by_sentence: bool) -> (String, usize) {
    if by_sentence {
        let mut out: Vec<String> = Vec::new();
        let mut n = 0usize;
        for ln in sec.split('\n') {
            let ss = split_after_chars(ln, "。！？");
            let keep: Vec<String> = ss.iter().filter(|s| !dead(s)).cloned().collect();
            n += ss.len() - keep.len();
            out.push(keep.concat());
        }
        return (out.join("\n"), n);
    }
    let mut keep: Vec<&str> = Vec::new();
    let mut n = 0usize;
    for ln in sec.split('\n') {
        if dead(ln) {
            n += 1;
            continue;
        }
        keep.push(ln);
    }
    (keep.join("\n"), n)
}

// ---------------------------------------------------------------- 7456

/// 旧版 `_residue_ever`：「写过」的章号：大纲【已写章节】＋novel.json 的 history。
pub fn _residue_ever(d: &Path) -> HashSet<u64> {
    let mut ever: HashSet<u64> = HashSet::new();
    if d.join("大纲.md").is_file() || d.join("章节计划.md").is_file() {
        let sec = _outline_cut(&novel_outline_read_at(d), "已写章节");
        if !sec.is_empty() {
            ever.extend(chapter_nos_in(&sec));
        }
    }
    if let Ok(raw) = std::fs::read_to_string(d.join("novel.json")) {
        if let Ok(v) = serde_json::from_str::<Value>(&raw) {
            if let Some(arr) = v.get("history").and_then(|h| h.as_array()) {
                for h in arr {
                    if h.is_object() {
                        if let Some(no) = h.get("no").and_then(|x| x.as_u64()) {
                            ever.insert(no);
                        }
                    }
                }
            }
        }
    }
    ever
}

// ---------------------------------------------------------------- 7479

/// 旧版 `novel_audit_residue`：删章之后的残留对账（喂模型的面退回上一版）。
pub fn novel_audit_residue(name: &str, next_no: Option<u64>) -> String {
    let d = _novel_dir(name);
    if !d.is_dir() {
        return String::new();
    }
    let alive = _residue_alive(&d);
    let gone: HashSet<u64> = _residue_ever(&d).difference(&alive).copied().collect();
    let mut done: Vec<String> = Vec::new();

    // ① 分镜孤儿：这一章写过、正文没了、分镜还留着。
    let sbd = d.join(STORYBOARD_DIR);
    if sbd.is_dir() {
        let trash = d.join(TRASH);
        let _ = std::fs::create_dir_all(&trash);
        let stamp = stamp();
        let re = chapter_no_re();
        let mut names: Vec<String> = std::fs::read_dir(&sbd)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        for fn_ in names {
            let Some(c) = re.captures(&fn_) else { continue };
            let Some(k) = c.get(1).and_then(|m| m.as_str().parse::<u64>().ok()) else {
                continue;
            };
            if !gone.contains(&k) {
                continue;
            }
            if next_no.is_some() && Some(k) == next_no {
                continue;
            }
            let mut dst = trash.join(format!("分镜-第{:03}章-残留-{}.md", k, stamp));
            let mut j = 2usize;
            while dst.exists() {
                dst = trash.join(format!("分镜-第{:03}章-残留-{}-{}.md", k, stamp, j));
                j += 1;
            }
            if std::fs::rename(sbd.join(&fn_), &dst).is_ok() {
                done.push(format!("分镜第{}章挪进回收站", k));
            }
        }
    }

    // ② 动笔前快照：这一章写过、正文已经不在了。
    let proot = d.join(NOVEL_PREWRITE);
    if proot.is_dir() {
        let re_full = Regex::new(r"^第\s*(\d+)\s*章$").unwrap();
        let mut names: Vec<String> = std::fs::read_dir(&proot)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.file_name().to_string_lossy().into_owned())
                    .collect()
            })
            .unwrap_or_default();
        names.sort();
        for fn_ in names {
            if let Some(c) = re_full.captures(&fn_) {
                if let Some(k) = c.get(1).and_then(|m| m.as_str().parse::<u64>().ok()) {
                    if gone.contains(&k) {
                        let _ = std::fs::remove_dir_all(proot.join(&fn_));
                        done.push(format!(
                            "第{}章动笔前快照清掉",
                            c.get(1).map(|m| m.as_str()).unwrap_or("")
                        ));
                    }
                }
            }
        }
    }

    // ③ 卡里点名已删章的行。
    let dead = |s: &str| -> bool {
        let ks = chapter_nos_in(s);
        !ks.is_disjoint(&gone) && ks.is_disjoint(&alive)
    };
    let re_ch = Regex::new(r"第\s*\d+\s*章").unwrap();
    for cf in NOVEL_RESIDUE_CARDS {
        let p = d.join(cf);
        let is_outline = cf == "大纲.md";
        if is_outline {
            if !p.is_file() && !d.join("章节计划.md").is_file() {
                continue;
            }
        } else if !p.is_file() {
            continue;
        }
        let txt = if is_outline {
            novel_outline_read_at(&d)
        } else {
            _read(&p)
        };
        if !re_ch.is_match(&txt) {
            continue;
        }
        let secs: Vec<String> = if cf == "大纲.md" {
            let s = _outline_cut(&txt, "已写章节");
            if s.is_empty() { Vec::new() } else { vec![s] }
        } else if cf == "故事线.md" {
            let mut v = Vec::new();
            for k in ["已发生", "在跑的线索", "下一章接点", "其他"] {
                let s = plot_section(&txt, k);
                if !s.is_empty() {
                    v.push(s);
                }
            }
            v
        } else {
            vec![txt.clone()]
        };
        let mut new = txt.clone();
        let mut n = 0usize;
        for s in &secs {
            let (t2, k) = _residue_drop(s, &dead, cf == "前情摘要.md");
            if k == 0 {
                continue;
            }
            new = new.replacen(s, t2.trim_matches('\n'), 1);
            n += k;
        }
        if n == 0 {
            continue;
        }
        if cf == "人物状态.md" {
            let mut blocks: Vec<String> = new.split("\n\n").map(|s| s.to_string()).collect();
            for i in 0..blocks.len() {
                let b = blocks[i].clone();
                if b.trim().starts_with("##") && !b.contains("- 状态") {
                    blocks[i] = format!(
                        "{}\n- 状态：（这一章删了，等下一趟写章重算）",
                        b.trim_end_matches('\n')
                    );
                }
            }
            new = blocks.join("\n\n");
        }
        let _ = _write(&PathBuf::from(format!("{}.bak", p.display())), &txt);
        if is_outline {
            let _ = novel_outline_write_at(&d, &new);
        } else {
            let _ = _write(&p, &new);
        }
        done.push(format!("{}删掉{}处", cf.replace(".md", ""), n));
    }

    if done.is_empty() {
        return String::new();
    }
    // ④ 不喂模型的那些（回收站／保存点）只报数，不动它们。
    let mut keep: Vec<String> = Vec::new();
    for sub in [TRASH, SNAP_DIR] {
        let root = d.join(sub);
        if root.is_dir() {
            match std::fs::read_dir(&root) {
                Ok(rd) => keep.push(format!("{} {} 项", sub, rd.count())),
                Err(_) => keep.push(sub.to_string()),
            }
        }
    }
    let keep_part = if keep.is_empty() {
        String::new()
    } else {
        format!("（{} 不喂模型，没动）", keep.join("、"))
    };
    format!("删章残留对账：{}{}", done.join("；"), keep_part)
}

// ---------------------------------------------------------------- 7602

/// 旧版 `_novel_rollback_chapter_raw`：删了一章，长期记忆跟着回退（按章号抠掉）。
pub fn _novel_rollback_chapter_raw(name: &str, path: &Path) -> (bool, String) {
    let n = match novel_chapter_no(path) {
        Some(n) => n as u64,
        None => {
            return (
                false,
                "文件名里没有章号（得是 第008章·xxx.md 这种），程序不知道要回退第几章的记忆"
                    .to_string(),
            );
        }
    };
    let d = _novel_dir(name);
    let mut cast_msg = String::new();
    let snap_n = _novel_restore_prewrite(name, n);
    let push_msg = |msg: String, cast_msg: &mut String| {
        if msg.is_empty() {
            return;
        }
        if cast_msg.is_empty() {
            *cast_msg = msg;
        } else {
            cast_msg.push_str("；");
            cast_msg.push_str(&msg);
        }
    };
    if snap_n == 0 {
        let m = cast_rollback_chapter(name, n);
        push_msg(m, &mut cast_msg);
    }
    // 还原回来的那张表可能带着更早几趟写章留下的未核。
    let a0 = novel_cast_anchor(name);
    let ct = if let Some(a) = &a0 {
        style_cast_load(a).unwrap_or_else(|| json!({}))
    } else {
        json!({})
    };
    let (ct2, ns, sm) = cast_drop_stale_suspects(name, &ct);
    if ns > 0 {
        if let Some(a) = &a0 {
            let _ = style_cast_save(a, &ct2);
        }
    }
    push_msg(sm, &mut cast_msg);
    // 分镜关联文件跟章节一起走。
    let sbp = _novel_storyboard_find(name, n as i64);
    if let Some(sbp) = sbp {
        let trash = d.join(TRASH);
        let _ = std::fs::create_dir_all(&trash);
        let stamp = stamp();
        let mut dst = trash.join(format!("分镜-第{:03}章-{}.md", n, stamp));
        let mut k = 2usize;
        while dst.exists() {
            dst = trash.join(format!("分镜-第{:03}章-{}-{}.md", n, stamp, k));
            k += 1;
        }
        if std::fs::rename(&sbp, &dst).is_ok() {
            push_msg(
                format!("分镜关联文件挪进了 回收站/{}", file_name_of(&dst)),
                &mut cast_msg,
            );
        }
    }
    // 伏笔清单跟着退。
    let fp = d.join("伏笔清单.md");
    if snap_n == 0 && fp.is_file() {
        let fo = _read(&fp);
        let del_prefix = format!("[未回收] 第{}章 埋：", n);
        let rev_prefix = format!("[已回收] 第{}章：", n);
        let mut kept: Vec<String> = Vec::new();
        let (mut rev, mut del) = (0usize, 0usize);
        for ln in fo.split('\n') {
            if ln.starts_with(&del_prefix) {
                del += 1;
                continue;
            }
            let mut ln = ln.to_string();
            if ln.starts_with(&rev_prefix) {
                ln = ln.replacen(&rev_prefix, "[未回收] ", 1);
                rev += 1;
            }
            kept.push(ln);
        }
        if rev > 0 || del > 0 {
            let mut fn_txt = kept.join("\n");
            if !fn_txt.ends_with('\n') {
                fn_txt.push('\n');
            }
            let _ = _write(&PathBuf::from(format!("{}.bak", fp.display())), &fo);
            let _ = _write(&fp, &fn_txt);
            let fm = format!("伏笔回退：恢复 {} 条／删掉本章新埋 {} 条", rev, del);
            push_msg(fm, &mut cast_msg);
        }
        let mut meta = novel_meta(name);
        let mut touch = false;
        if rev > 0 || del > 0 {
            let sha = sha1_hex8(_read(&fp).as_bytes());
            if let Some(obj) = meta.as_object_mut() {
                obj.insert("foreshadow_sha".to_string(), json!(sha));
            }
            touch = true;
        }
        let done_no = meta
            .get("foreshadow_done")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        if done_no >= n {
            if let Some(obj) = meta.as_object_mut() {
                obj.insert("foreshadow_done".to_string(), json!(n - 1));
            }
            touch = true;
        }
        if touch {
            let _ = _novel_save_meta(name, &meta);
        }
    }
    // 正文也留一份。
    if path.is_file() {
        let trash = d.join(TRASH);
        let _ = std::fs::create_dir_all(&trash);
        let stamp = stamp();
        let mut dst = trash.join(format!("章节-第{:03}章-{}.md", n, stamp));
        let mut k = 2usize;
        while dst.exists() {
            dst = trash.join(format!("章节-第{:03}章-{}-{}.md", n, stamp, k));
            k += 1;
        }
        let _ = std::fs::create_dir_all(&trash);
        if std::fs::copy(path, &dst).is_ok() {
            push_msg(
                format!("正文留底 回收站/{}", file_name_of(&dst)),
                &mut cast_msg,
            );
        }
    }
    let pruned = _prune_stale_prewrite(name, n);
    if !pruned.is_empty() {
        let pm = format!(
            "清掉比第 {} 章大、正文已不在的动笔前快照：{}",
            n,
            pruned
                .iter()
                .map(|k| format!("第{:03}章", k))
                .collect::<Vec<_>>()
                .join("、")
        );
        push_msg(pm, &mut cast_msg);
    }
    if snap_n > 0 {
        let cast_part = if cast_msg.is_empty() {
            String::new()
        } else {
            format!("{}；", cast_msg)
        };
        return (
            true,
            format!(
                "第 {} 章删了：{} 样记忆按动笔前的快照整张还原（人物状态、设定卡也在内）；\
分镜和正文留在 回收站/。\n{}下一次写章前点「只更新记忆」会按最后一章重算一遍兜底。",
                n, snap_n, cast_part
            ),
        );
    }
    let mut olds: HashMap<&'static str, String> = HashMap::new();
    let mut news: HashMap<&'static str, String> = HashMap::new();
    let mut done: Vec<String> = Vec::new();

    // 1) 大纲：删【已写章节】那一节的行；QCK-238 同步把【已写计划】里 第N章 计划行搬回【章节计划】。
    let otxt = novel_outline_read_at(&d);
    let mut new_otxt = otxt.clone();
    let mut outline_hit = false;
    let sec = _outline_cut(&otxt, "已写章节");
    if !sec.is_empty() {
        let re = Regex::new(&format!(r"(?m)^第\s*{}\s*章[^\n]*\n?", n)).unwrap();
        let k = re.find_iter(&sec).count();
        if k > 0 {
            let cut = re.replace_all(&sec, "").into_owned();
            new_otxt = otxt.replace(&sec, cut.trim_matches('\n'));
            outline_hit = true;
            done.push(format!("大纲【已写章节】删掉 {} 行", k));
        }
    }
    let (t2, back) = novel_plan_move_lines(&new_otxt, n as i64, "已写计划", "章节计划");
    if back > 0 {
        new_otxt = t2;
        outline_hit = true;
        done.push(format!(
            "【已写计划】第 {} 章计划行搬回【章节计划】（{} 行）",
            n, back
        ));
    }
    if outline_hit {
        olds.insert("大纲", otxt.clone());
        news.insert("大纲", new_otxt);
    }

    // 2) 故事线：「已发生」按行删；「在跑的线索」删括号里点了这一章的那几条。
    let sp = d.join("故事线.md");
    let stxt = _read(&sp);
    if !stxt.trim().is_empty() {
        let mut cur = stxt.clone();
        let mut hits: Vec<String> = Vec::new();
        let re_hap = Regex::new(&format!(r"(?m)^\s*第\s*{}\s*章", n)).unwrap();
        let re_lead = Regex::new(&format!(r"[（(]\s*第\s*{}\s*章", n)).unwrap();
        let preds: [(&str, &Regex); 2] = [("已发生", &re_hap), ("在跑的线索", &re_lead)];
        for (key, pred) in preds {
            let block = plot_section(&cur, key);
            if block.is_empty() {
                continue;
            }
            let lines: Vec<&str> = block.split('\n').collect();
            let left: Vec<&str> = lines
                .iter()
                .copied()
                .filter(|ln| !pred.is_match(ln))
                .collect();
            if left.len() != lines.len() {
                cur = cur.replace(&block, &left.join("\n"));
                hits.push(format!("「{}」少 {} 行", key, lines.len() - left.len()));
            }
        }
        if !hits.is_empty() {
            olds.insert("故事线", stxt.clone());
            news.insert("故事线", cur.clone());
            done.push(format!("故事线{}", hits.join("、")));
        }

        // 3) 前情摘要：删掉点到「第N章」的那一小句（按逗号也切）。
        let p = d.join("前情摘要.md");
        let ptxt = _read(&p);
        if !ptxt.trim().is_empty() {
            let re_n = Regex::new(&format!(r"第\s*{}\s*章", n)).unwrap();
            let mut out: Vec<String> = Vec::new();
            let mut drop_n = 0usize;
            for ln in ptxt.split('\n') {
                if ln.trim().is_empty() || ln.starts_with('#') {
                    out.push(ln.to_string());
                    continue;
                }
                let bits = split_after_chars(ln, "。！？，,；;");
                let keep: Vec<String> =
                    bits.iter().filter(|b| !re_n.is_match(b)).cloned().collect();
                drop_n += bits.len() - keep.len();
                out.push(keep.concat());
            }
            if drop_n > 0 {
                let new_txt = out.join("\n");
                let now_chars = ptxt.chars().filter(|c| !c.is_whitespace()).count();
                let out_chars = new_txt.chars().filter(|c| !c.is_whitespace()).count();
                olds.insert("前情摘要", ptxt.clone());
                news.insert("前情摘要", new_txt);
                done.push(format!(
                    "前情摘要删掉 {} 小句（{} 字 → {} 字）",
                    drop_n, now_chars, out_chars
                ));
            }
        }
    }

    if news.is_empty() {
        return (
            true,
            format!(
                "卡里没找到写的是第 {} 章的内容（章号在卡里没出现过），\
所以一张都没改。真觉得哪儿还留着这一章，选中那张卡点「让模型改…」，\
要求写「第 {} 章已经删了，把它写进去的事去掉，别的不要动」{}",
                n, n, cast_msg
            ),
        );
    }

    let bak_dir = d.join(TRASH).join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let ts = stamp_short();
    for c in NOVEL_ROLLBACK_CARDS {
        if !news.contains_key(c) {
            continue;
        }
        let mut bak = bak_dir.join(format!("{}.{}.md", c, ts));
        let mut k = 2usize;
        while bak.exists() {
            bak = bak_dir.join(format!("{}.{}-{}.md", c, ts, k));
            k += 1;
        }
        let _ = _write(
            &bak,
            &format!("{}\n", olds.get(c).cloned().unwrap_or_default()),
        );
        if c == "大纲" {
            let _ = novel_outline_write_at(&d, &news.get(c).cloned().unwrap_or_default());
        } else {
            let _ = _write(
                &d.join(format!("{}.md", c)),
                &format!("{}\n", news.get(c).cloned().unwrap_or_default()),
            );
        }
    }
    let left: Vec<Option<i64>> = novel_chapters(name)
        .iter()
        .map(|x| novel_chapter_no(x))
        .collect();
    let after: Vec<i64> = left
        .iter()
        .filter_map(|x| *x)
        .filter(|x| *x > n as i64)
        .collect();
    act_log(
        "小说工坊",
        &format!("《{}》删第 {} 章，记忆回退：{}", name, n, done.join("；")),
    );
    let after_part = if after.is_empty() {
        String::new()
    } else {
        format!(
            "⚠ 第 {} 章之后还有 {} 章没删，它们正文里要是提过被删的这一章，\
程序按章号对不上号，删不掉——要清就点「让模型改…」点名说。\n",
            n,
            after.len()
        )
    };
    let not_touch = if ["大纲", "故事线", "前情摘要"]
        .iter()
        .any(|x| news.contains_key(*x))
    {
        "（人物状态和设定卡没动，那两张不按章号记事，要清它们就选中点「让模型改…」）"
    } else {
        ""
    };
    (
        true,
        format!(
            "第 {} 章的记忆跟着删掉了：{}。改之前的 {} 张卡在 {}。\n\
{}下一次写章前点「只更新记忆」，程序会按剩下最后一章重算一遍兜底{}{}",
            n,
            done.join("；"),
            news.len(),
            bak_dir.display(),
            after_part,
            not_touch,
            cast_msg
        ),
    )
}

// ---------------------------------------------------------------- 7809

/// 旧版 `novel_give_real_names`：把"第N段"这种占位章名换成模型起的真名。
pub fn novel_give_real_names(
    name: &str,
    rows: &BTreeMap<usize, (String, String)>,
    force: bool,
    only: Option<&HashSet<usize>>,
) -> Vec<(usize, String)> {
    let d = _novel_dir(name);
    let mut fixed: Vec<(usize, String)> = Vec::new();
    let clean_re = Regex::new(r#"[/\\:*?"<>|\s]"#).unwrap();
    for (idx, p) in novel_chapters(name).iter().enumerate() {
        let i = idx + 1;
        if let Some(only) = only {
            if !only.contains(&i) {
                continue;
            }
        }
        let stem = p
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        let cur = match stem.split_once('·') {
            Some((_, b)) => b.to_string(),
            None => String::new(),
        };
        if !force && !placeholder_re().is_match(cur.trim()) {
            continue;
        }
        let title_raw = rows.get(&i).map(|x| x.0.clone()).unwrap_or_default();
        let mut ti: String = first_n(&clean_re.replace_all(&title_raw, ""), 40);
        if placeholder_re().is_match(&ti) || ad_title_re().is_match(&ti) {
            ti = String::new();
        }
        if force && !ti.is_empty() && ti == cur.trim() {
            continue;
        }
        let np = d.join("章节").join(format!("第{:03}章·{}.md", i, ti));
        if ti.is_empty() || np.exists() {
            continue;
        }
        if std::fs::rename(p, &np).is_err() {
            continue;
        }
        // 分镜关联文件跟着章节改名。
        if let Some(sbp) = _novel_storyboard_find(name, i as i64) {
            let _ = std::fs::rename(
                &sbp,
                _novel_storyboard_dir(name).join(format!("第{:03}章·{}.md", i, ti)),
            );
        }
        let cp = d.join(CKPT_FILE);
        let ck_raw = _read(&cp);
        if let Ok(mut ck) = serde_json::from_str::<Value>(if ck_raw.is_empty() {
            "{}"
        } else {
            ck_raw.as_str()
        }) {
            let p_str = p.to_string_lossy().into_owned();
            let np_str = np.to_string_lossy().into_owned();
            if ck.get("chapter").and_then(|v| v.as_str()) == Some(p_str.as_str()) {
                ck["chapter"] = json!(np_str);
                if let Ok(s) = serde_json::to_string(&ck) {
                    let _ = _write(&cp, &s);
                }
            }
        }
        let txt = novel_outline_read_at(&d);
        let sec = _outline_cut(&txt, "原书目录");
        if !sec.is_empty() {
            let re = Regex::new(&format!(r"(?m)^第\s*{}\s*章：.*$", i)).unwrap();
            let repl = format!("第{}章：{}", i, ti);
            let new_sec = re
                .replacen(&sec, 1, |_: &regex::Captures| repl.clone())
                .into_owned();
            let _ = novel_outline_write_at(&d, &txt.replace(&sec, &new_sec));
        }
        fixed.push((i, ti));
    }
    fixed
}

// ---------------------------------------------------------------- 7868

/// 旧版 `novel_import_summaries`：给导入的书补上"每一章大致写了什么"。
pub fn novel_import_summaries(
    name: &str,
    parts: &[(String, String)],
    titles: &[String],
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    paths: usize,
) -> (bool, String) {
    let batches = novel_sum_batches(
        parts,
        titles,
        NOVEL_SUM_BATCH_CHARS,
        NOVEL_SUM_CHAP_CHARS,
        NOVEL_SUM_MAX_CHAPS,
        None,
    );
    if batches.is_empty() {
        return (true, "没有要补摘要的章".to_string());
    }
    let capped = parts.len() > NOVEL_SUM_MAX_CHAPS;
    struct SumRes {
        text: String,
        think_only: bool,
        finish: String,
        tokens: u64,
    }
    let mut out: Vec<Option<SumRes>> = (0..batches.len()).map(|_| None).collect();
    let t0 = Instant::now();
    // 旧版线程只负责问模型；这一版按同一顺序串行问（paths 默认 1，语义等价），
    // 结果按批号归位，中断时没跑到的批留 None。
    for k in 0..batches.len() {
        if stop() {
            break;
        }
        let (_first, items) = &batches[k];
        let mark = |no: usize, ti: &str| -> String {
            let t = ti.trim();
            if t.is_empty() || placeholder_re().is_match(t) || ad_title_re().is_match(t) {
                format!("【第{}章（原来没有章名，章名你要自己按内容起）】", no)
            } else {
                format!("【第{}章 {}】", no, t)
            }
        };
        let body = items
            .iter()
            .map(|(no, ti, bx)| format!("{}\n{}", mark(*no, ti), bx))
            .collect::<Vec<_>>()
            .join("\n\n");
        let first_no = items.first().map(|x| x.0).unwrap_or(0);
        let last_no = items.last().map(|x| x.0).unwrap_or(0);
        let mut prompt = novel_genre_line(Some(name), None);
        prompt.push_str(&format!(
            "下面是《{}》第 {}～{} 章的原文，每章前面用【第N章 章名】标好了。\n\
请给每一章写一行摘要，严格用这个格式，一章一行：\n\
第N章 章名：这一章发生了什么\n\n\
要求：\n\
1. N 照原文标好的章号抄，顺序也照原文；不许漏章、不许把两章并成一行、不许自己加章。\n\
2. 章名不超过 12 个字：原标题能用就照抄它的关键词；原标题是广告、是站点域名，\
或者只是「第1段」「第2段」这种没内容的占位，必须自己按这一章的内容起一个，\
不许照抄占位。\n\
3. 冒号后面一句话不超过 40 个字，写清这一章里谁对谁做了什么、结果怎样。\
不要写感想、不要评价文笔、不要预告后面的章。\n\
4. 只输出这些行：不要解释、不要抄正文原句、不要输出书名号或 markdown。\n\n\
{}",
            name, first_no, last_no, body
        ));
        let max_tokens = MAX_OUT.min(budget(180 * items.len() as u64)).max(2048);
        let r = match chat_semantic_auto(&prompt, SYS_PROMPT, max_tokens, 0.2) {
            Ok(r) => SumRes {
                text: r.text,
                think_only: r.think_only,
                finish: r.finish,
                tokens: r.tokens,
            },
            Err(e) => SumRes {
                text: String::new(),
                think_only: true,
                finish: format!("出错：{}", e),
                tokens: 0,
            },
        };
        out[k] = Some(r);
        let dn = out.iter().filter(|x| x.is_some()).count();
        progress(
            &format!(
                "正在让模型给每一章写一行摘要：{} / {} 批…",
                dn,
                batches.len()
            ),
            0.6 + 0.3 * dn as f64 / batches.len().max(1) as f64,
        );
    }
    let secs = t0.elapsed().as_secs_f64();

    let mut rows: BTreeMap<usize, (String, String)> = BTreeMap::new();
    let mut bad: Vec<String> = Vec::new();
    for (k, r) in out.iter().enumerate() {
        let (_first, items) = &batches[k];
        let nos: Vec<usize> = items.iter().map(|x| x.0).collect();
        let rng = format!(
            "第 {}～{} 章那批",
            nos.first().copied().unwrap_or(0),
            nos.last().copied().unwrap_or(0)
        );
        let Some(r) = r else {
            bad.push(format!("{}没跑完（被中断了）", rng));
            continue;
        };
        if r.think_only || r.text.trim().is_empty() {
            bad.push(format!("{}模型没返回内容（finish={}）", rng, r.finish));
            continue;
        }
        let nos_set: HashSet<usize> = nos.iter().copied().collect();
        let got = novel_sum_parse(&r.text, &nos_set);
        let miss: Vec<usize> = nos
            .iter()
            .copied()
            .filter(|n| !got.contains_key(n))
            .collect();
        if !miss.is_empty() {
            bad.push(format!(
                "{}漏了第 {} 章",
                rng,
                miss.iter()
                    .map(|x| x.to_string())
                    .collect::<Vec<_>>()
                    .join("、")
            ));
        }
        if r.finish == "length" {
            bad.push(format!("{}写到 {} token 被截断", rng, r.tokens));
        }
        rows.extend(got);
    }
    for (n, (ti, sm)) in rows.iter() {
        let title = if !ti.is_empty() {
            ti.clone()
        } else if *n >= 1 && *n <= titles.len() {
            titles[*n - 1].clone()
        } else {
            String::new()
        };
        novel_outline_mark_written(name, *n as i64, &title, sm);
    }
    let nline = if rows.is_empty() {
        0
    } else {
        plot_refresh_happened(name)
    };
    let named: Vec<(usize, String)> = if rows.is_empty() {
        Vec::new()
    } else {
        novel_give_real_names(name, &rows, false, None)
    };
    let npath = paths.min(batches.len()).max(1);
    let mut msg = format!(
        "每章一行摘要：{} 章补上了（{} 批 / 用时 {:.0} 秒{}）{}{}{}",
        rows.len(),
        batches.len(),
        secs,
        if npath > 1 {
            format!(" / {} 路并行", npath)
        } else {
            String::new()
        },
        if nline != 0 {
            format!("，故事线的「已发生」已换成 {} 行逐章摘要", nline)
        } else {
            String::new()
        },
        if !named.is_empty() {
            format!(
                "，{} 章的「第N段」换成了模型起的真章名（文件名和目录一起改）",
                named.len()
            )
        } else {
            String::new()
        },
        if capped {
            format!(
                "；这本书 {} 章，只补了最近 {} 章——更早的反正会被压成区间行",
                parts.len(),
                NOVEL_SUM_MAX_CHAPS
            )
        } else {
            String::new()
        },
    );
    if !bad.is_empty() {
        msg.push_str(&format!(
            "\n⚠ {}\n缺的那几章可以点「重压记忆」补，或者自己往 大纲【已写章节】里加一行",
            bad.join("；")
        ));
    }
    act_log(
        "小说工坊",
        &format!("《{}》{}", name, msg.replace('\n', " ")),
    );
    (bad.is_empty(), msg)
}

// ---------------------------------------------------------------- 8026

/// 旧版 `_novel_feed_material`：超上限时留尾巴（续写要接的是后文）。
pub fn _novel_feed_material(material: &str) -> String {
    let len = ch_len(material);
    if len <= NOVEL_MATERIAL_FEED_MAX {
        return material.to_string();
    }
    format!(
        "（前面 {} 字的素材太长，程序没敢喂，只喂了最后这些）\n{}",
        len - NOVEL_MATERIAL_FEED_MAX,
        last_n(material, NOVEL_MATERIAL_FEED_MAX)
    )
}
