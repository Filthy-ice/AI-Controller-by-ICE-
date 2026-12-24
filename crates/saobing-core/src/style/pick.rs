//! style::pick
use super::*;

// ---------------------------------------------------------------- 写章选文笔（pick_for_chapter）

/// CHG-010 REQ-001：模型意图条数程序夹取上限。
pub(super) const MAX_INTENT_COUNT: usize = 60;

/// 解析模型回包 `{"类目词":[...],"条数":N}`；坏包返回空（调用方回退现行为）。
pub(super) fn parse_intent_text(t: &str) -> (Vec<String>, Option<usize>) {
    let strip = Regex::new(r"(?s)```(?:json)?|```")
        .unwrap()
        .replace_all(t, "");
    let Some(obj) = first_json_object(strip.trim()) else {
        return (Vec::new(), None);
    };
    let Some(arr) = obj.get("类目词").and_then(Value::as_array) else {
        return (Vec::new(), None);
    };
    let cstrip = Regex::new(r#"[\s「」『』《》〈〉“”‘’"']"#).unwrap();
    let mut out: Vec<String> = Vec::new();
    for x in arr {
        let s0 = match &x {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let w: String = cstrip.replace_all(&s0, "").chars().take(16).collect();
        if !w.is_empty() && !out.contains(&w) {
            out.push(w);
        }
        if out.len() >= 6 {
            break;
        }
    }
    if out.is_empty() {
        return (Vec::new(), None);
    }
    let count = match obj.get("条数") {
        Some(Value::Number(v)) => v.as_u64().map(|x| x as usize),
        Some(Value::String(s)) => s.trim().parse::<usize>().ok(),
        _ => None,
    };
    (out, count)
}

/// REQ-001：条数夹取 0..=60；None（没给/坏包）用调用方默认。
pub(super) fn clamp_count(k: Option<usize>, default: usize) -> usize {
    k.unwrap_or(default).min(MAX_INTENT_COUNT)
}

pub(super) fn cats_model(
    port: u16,
    model: &str,
    plan_text: &str,
    require_text: &str,
    state_text: &str,
    genre: &str,
) -> (Vec<String>, Option<usize>) {
    let mut prompt = String::new();
    if !genre.is_empty() {
        prompt += &format!("这本书的类型：「{genre}」。拆类目词时按这个类型该有的口径来。\n");
    }
    prompt += &format!(
        "下面是一部小说某一章的任务单、作者要求和人物状态。从中拆出 3～6 个**描写类目词**（描写对象＋内容类型，4～10 个字，例如：雨夜氛围／调教时的心理挣扎／父女和解／少女的神态）。\n再判断这一章写作需要从文笔库取几段参考（0～{MAX_INTENT_COUNT} 的整数；氛围铺垫或简单过场可以少要甚至 0，重头戏多要；拿不准给 20）。\n只输出一个 JSON 对象，例如 {{\"类目词\":[\"雨夜氛围\",\"父女和解\"],\"条数\":12}}。\n\n【任务单】\n{}\n\n【作者要求】\n{}\n\n【人物状态】\n{}",
        plan_text.chars().take(1500).collect::<String>(),
        require_text.chars().take(1500).collect::<String>(),
        state_text.chars().take(1500).collect::<String>()
    );
    let Ok(r) = novel::chat(
        port,
        &prompt,
        "你是分类员。只输出一个 JSON 对象，不解释。",
        512,
        0.2,
        model,
    ) else {
        return (Vec::new(), None);
    };
    parse_intent_text(&r.text)
}

pub(super) fn cats_tags(root: &Path, plan_text: &str, require_text: &str) -> Vec<String> {
    let qb = bigrams(&format!("{plan_text}{require_text}"));
    if qb.is_empty() {
        return Vec::new();
    }
    let mut scored: Vec<(f64, String)> = Vec::new();
    for (t, _n) in tags_all(root) {
        let cat = t.split('·').next().unwrap_or("").trim().to_string();
        if cat.chars().count() < 2 {
            continue;
        }
        let tb = bigrams(&cat);
        if tb.is_empty() {
            continue;
        }
        let inter = qb.intersection(&tb).count() as f64;
        let s = jac(&qb, &tb).max(inter / tb.len() as f64);
        if s >= 0.15 {
            scored.push((s, cat));
        }
    }
    scored.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.cmp(&b.1))
    });
    let mut out: Vec<String> = Vec::new();
    for (_s, cat) in scored {
        if !out.contains(&cat) {
            out.push(cat);
        }
        if out.len() >= 6 {
            break;
        }
    }
    out
}

pub(super) fn cat_match(cat: &str, c0: &str) -> bool {
    let (a, b) = (cat.trim(), c0.trim());
    if a.is_empty() || b.is_empty() {
        return false;
    }
    if (a.contains(b) || b.contains(a)) && a.chars().count().min(b.chars().count()) >= 2 {
        return true;
    }
    let f = |s: &str| -> String { s.chars().filter(|c| !"的了着之".contains(*c)).collect() };
    let fa = f(a);
    !fa.is_empty() && fa == f(b)
}

pub(super) static PICK_TAG_VEC: OnceLock<Mutex<HashMap<String, Option<Vec<f32>>>>> =
    OnceLock::new();

/// 类目词／标签的向量（带缓存）；编码器不在＝None，调用方自己降级。
pub(super) fn cached_vec(s: &str) -> Option<Vec<f32>> {
    let cache = PICK_TAG_VEC.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(g) = cache.lock() {
        if let Some(v) = g.get(s) {
            return v.clone();
        }
    }
    let v = embed(s);
    if let Ok(mut g) = cache.lock() {
        g.insert(s.to_string(), v.clone());
    }
    v
}

pub(super) fn cat_vec_hit(cat: &str, c0: &str) -> bool {
    if !embed_alive() {
        return false;
    }
    let Some(va) = cached_vec(cat) else {
        return false;
    };
    let Some(vb) = cached_vec(c0) else {
        return false;
    };
    cos_opt(&va, &vb).map(|c| c >= COS_MIN).unwrap_or(false)
}

/// 查空改写（REQ-004，Q-002 规则先行）：去「X的Y」的限定前缀、砍通用描写后缀——纯字符串规则，
/// 不叫模型、不掺任何书名/类目白名单。
pub(super) fn rewrite_cats(cats: &[String]) -> Vec<String> {
    const SUFFIXES: [&str; 8] = [
        "氛围", "场面", "场景", "描写", "片段", "时刻", "桥段", "对话",
    ];
    let mut out: Vec<String> = Vec::new();
    for c in cats {
        let mut w = c.as_str();
        if let Some(pos) = w.rfind('的') {
            let tail = &w[pos + '的'.len_utf8()..];
            if tail.chars().count() >= 2 {
                w = tail;
            }
        }
        for s in SUFFIXES {
            if w.len() > s.len() && w.ends_with(s) {
                w = &w[..w.len() - s.len()];
                break;
            }
        }
        let w = w.trim().to_string();
        if w.chars().count() >= 2 && !out.contains(&w) {
            out.push(w);
        }
    }
    out
}

/// 入围（REQ-002/REQ-003）：首标签（类目）硬匹配 → 手法标签硬匹配 → 向量兜底。
/// `probe=false` 只关向量兜底那一步（单测用），硬匹配口径与生产一致。
pub(super) fn build_pool(
    rows: &[Row],
    cats: &[String],
    probe: bool,
    hit_by: &mut serde_json::Map<String, Value>,
) -> Vec<Row> {
    let mut pool: Vec<Row> = Vec::new();
    for r in rows {
        if r.rest.get("fit_state").and_then(Value::as_str) == Some("存疑") {
            continue;
        }
        let lead = r
            .tags
            .first()
            .map(|t| t.split('·').next().unwrap_or("").trim().to_string())
            .unwrap_or_default();
        if lead.is_empty() {
            continue;
        }
        let mut w = cats.iter().find(|x| cat_match(x, &lead)).cloned();
        if w.is_none() {
            // CHG-010 REQ-003：首标签对不上时，「手法」标签（第 2 条起）也算硬匹配入围
            w = r.tags[1..]
                .iter()
                .find_map(|t| cats.iter().find(|x| cat_match(x, t)).cloned());
        }
        if w.is_none() && probe {
            for x in cats {
                if cat_vec_hit(x, &lead) {
                    w = Some(x.clone());
                    break;
                }
            }
        }
        if let Some(w) = w {
            pool.push(r.clone());
            hit_by.insert(r.id.clone(), json!(w.clone()));
        }
    }
    pool
}

/// 标签重合度兜底分（编码器/向量不可用时用）：意图词与整串标签的 bigram 重合。
fn tag_overlap(cat: &str, r: &Row) -> f64 {
    let cb = bigrams(cat);
    if cb.is_empty() {
        return 0.0;
    }
    jac(&cb, &bigrams(&r.tags.join(" ")))
}

/// 排序（REQ-002）：入围后按相关度——条目向量×意图词向量的 cosine（vector.rs 同款口径）；
/// 拿不到向量的条目退标签重合度，排在有 cosine 的之后；同分用 seed 打乱平局（稳定、可复现）。
pub(super) fn rank_pool(
    root: &Path,
    pool: &[Row],
    hit_by: &serde_json::Map<String, Value>,
    seed: u64,
) -> Vec<Row> {
    let mats = vec_matrix(root);
    let mut scored: Vec<(u8, f64, u64, usize, Row)> = pool
        .iter()
        .enumerate()
        .map(|(i, r)| {
            let cat = hit_by.get(&r.id).and_then(Value::as_str).unwrap_or("");
            let fb = tag_overlap(cat, r);
            let cos = if mats.is_empty() {
                None
            } else {
                match (mats.get(&r.id), cached_vec(cat)) {
                    (Some(ev), Some(qv)) => Some(cosine(ev, &qv)),
                    _ => None,
                }
            };
            let tie = crc32_simple(&format!("{seed}|{}", r.id).into_bytes());
            match cos {
                Some(c) => (0u8, c, tie, i, r.clone()),
                None => (1u8, fb, tie, i, r.clone()),
            }
        })
        .collect();
    scored.sort_by(|a, b| {
        a.0.cmp(&b.0)
            .then(b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal))
            .then(a.2.cmp(&b.2))
            .then(a.3.cmp(&b.3))
    });
    scored.into_iter().map(|(_, _, _, _, r)| r).collect()
}

/// 书名列对技法卡档案的归属判断（标题精确／前缀／互为包含，都算同一本）。
fn tech_book_hit(b: &str, s: &TechSet) -> bool {
    let t = s.title.trim();
    if !t.is_empty() && (t == b || t.starts_with(b) || t.contains(b) || b.contains(t)) {
        return true;
    }
    let p = s.book.trim();
    !p.is_empty() && (p.contains(b) || b.contains(p))
}

/// 技法卡联查（REQ-003）：kind/scene 与意图类目词硬匹配入围，desc 重合度排序，上限 cap。
/// 没有本书卡文件＝返回空，调用方按纯摘录走，不报错。
pub(super) fn pick_tech(
    root: &Path,
    book: Option<&str>,
    cats: &[String],
    cap: usize,
) -> Vec<TechCard> {
    let b = book.map(str::trim).unwrap_or("");
    if b.is_empty() || cap == 0 || cats.is_empty() {
        return Vec::new();
    }
    let Ok(rd) = std::fs::read_dir(tech_dir(root)) else {
        return Vec::new();
    };
    let mut keys: Vec<String> = rd
        .flatten()
        .filter_map(|e| {
            let n = e.file_name().to_string_lossy().into_owned();
            n.strip_suffix(".json").map(|s| s.to_string())
        })
        .collect();
    keys.sort();
    let mut cand: Vec<(f64, String, TechCard)> = Vec::new();
    for key in keys {
        let Some(set) = load_tech(root, &key) else {
            continue;
        };
        if !tech_book_hit(b, &set) {
            continue;
        }
        for c in set.cards {
            let Some(hit) = cats
                .iter()
                .find(|x| cat_match(x, &c.kind) || cat_match(x, &c.scene))
            else {
                continue;
            };
            let ov = jac(&bigrams(hit), &bigrams(&c.desc));
            cand.push((ov, c.id.clone(), c));
        }
    }
    // 平局按卡 id 稳定收口（不掺随机）
    cand.sort_by(|a, b| {
        b.0.partial_cmp(&a.0)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then(a.1.cmp(&b.1))
    });
    cand.truncate(cap);
    cand.into_iter().map(|(_, _, c)| c).collect()
}

/// REQ-001~REQ-004 的查询主体（不含模型拆词，方便脱网单测）。
/// `probe=false` 关向量兜底那一步（单测用），其余口径与生产一致。
#[allow(clippy::too_many_arguments)]
pub(super) fn pick_core(
    root: &Path,
    rows: &[Row],
    mut cats: Vec<String>,
    cat_src: &str,
    model_count: Option<usize>,
    n: usize,
    max_chars: usize,
    seed: Option<u64>,
    kinds: Option<&[String]>,
    rel: Option<&str>,
    book: Option<&str>,
    probe: bool,
    card_type: Option<&str>,
) -> Value {
    // REQ-001：意图条数（模型给了用模型的，夹取 0..=60；没给回退调用方默认）
    let want = clamp_count(model_count, n);
    if want == 0 {
        return json!({"cats": cats, "cat_src": cat_src, "pool": 0, "picked": [], "block": "",
                      "report": "文笔参考 0 段：模型判断本章不需要参考（意图条数 0），不注入", "miss": []});
    }
    // CHG-011 REQ-002：卡类型取舍（"摘录"＝只查摘录，"技法"＝只联查技法卡；None/"两者"＝章级同款两路都要）。
    // None 时两门都开，除下述 cap 分配外与 CHG-010 行为逐字节一致。
    let want_ex = !matches!(card_type, Some(s) if s == "技法");
    let want_tech = !matches!(card_type, Some(s) if s == "摘录");
    let mut hit_by: serde_json::Map<String, Value> = serde_json::Map::new();
    let mut pool = if want_ex {
        build_pool(rows, &cats, probe, &mut hit_by)
    } else {
        Vec::new()
    };
    // REQ-003：技法卡联查与摘录同轮决策（cap＝意图条数的一半向上取整；只要技法时全额给卡）
    let tech_cap = if want_ex { want.div_ceil(2) } else { want };
    let mut techs = if want_tech {
        pick_tech(root, book, &cats, tech_cap)
    } else {
        Vec::new()
    };
    let mut cats_hit: HashSet<String> = hit_by
        .values()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect();
    let mut miss: Vec<String> = cats
        .iter()
        .filter(|x| !cats_hit.contains(*x))
        .cloned()
        .collect();
    let mut retried = false;
    // REQ-004：查空（候选池与技法卡都空）→规则改写重试一次；仍空安静放弃（至多一次，不循环）
    if pool.is_empty() && techs.is_empty() {
        let rc = rewrite_cats(&cats);
        if !rc.is_empty() && rc != cats {
            retried = true;
            let mut hb2 = serde_json::Map::new();
            let p2 = if want_ex {
                build_pool(rows, &rc, probe, &mut hb2)
            } else {
                Vec::new()
            };
            let t2 = if want_tech {
                pick_tech(root, book, &rc, tech_cap)
            } else {
                Vec::new()
            };
            if !p2.is_empty() || !t2.is_empty() {
                cats = rc;
                pool = p2;
                techs = t2;
                hit_by = hb2;
                cats_hit = hit_by
                    .values()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect();
                miss = cats
                    .iter()
                    .filter(|x| !cats_hit.contains(*x))
                    .cloned()
                    .collect();
            }
        }
        if pool.is_empty() && techs.is_empty() {
            eprintln!(
                "[chg010] 文笔检索查空，改写重试一次后仍空，安静放弃注入（拆出：{}）",
                cats.join("、")
            );
            return json!({"cats": cats, "cat_src": cat_src, "pool": 0, "picked": [], "block": "",
                          "report": format!("文笔参考 0 段：类目词{}（改写重试一次仍没命中），本章不注入", if retried { "与改写后的都没命中（含技法卡）" } else { "没命中（含技法卡）" }),
                          "miss": miss});
        }
    }
    let kk: Vec<String> = kinds.map(|k| k.to_vec()).unwrap_or_default();
    let mut scene_note = "关".to_string();
    if !pool.is_empty() && (!kk.is_empty() || rel.map(|r| !r.is_empty()).unwrap_or(false)) {
        let (kept, _d, _u, _nc, note) = scene_filter(
            root,
            &pool,
            if kk.is_empty() {
                None
            } else {
                Some(kk.as_slice())
            },
            rel,
            book,
        );
        scene_note = if note.is_empty() {
            format!("按传入的身份／关系筛：{} 段留下", kept.len())
        } else {
            note
        };
        if kept.is_empty() {
            return json!({"cats": cats, "cat_src": cat_src, "pool": pool.len(), "picked": [], "block": "",
                          "report": format!("文笔参考 0 段：首标签命中 {} 段，但按传入的人物筛筛成 0 段（{scene_note}）", pool.len()),
                          "miss": miss});
        }
        pool = kept;
    }
    let seed_v = seed.unwrap_or_else(|| {
        let key = format!("{}|{}", book.unwrap_or(""), cats.join("|"));
        crc32_simple(key.as_bytes())
    });
    // REQ-002：相关度 top-N 取代池内随机（seed 只影响平局次序）
    let ranked = rank_pool(root, &pool, &hit_by, seed_v);
    let take = want.min(ranked.len());
    let picked: Vec<Row> = ranked.into_iter().take(take).collect();
    let mut parts: Vec<String> = techs
        .iter()
        .map(|c| {
            format!(
                "【技法】{}（适用：{}）：{}",
                c.kind,
                if c.scene.is_empty() {
                    "通用"
                } else {
                    &c.scene
                },
                snip(&c.desc, max_chars)
            )
        })
        .collect();
    parts.extend(picked.iter().enumerate().map(|(i, r)| {
        format!(
            "【摘录】{}",
            ref_part(i + 1, r, &snip(&entry_text(root, r), max_chars))
        )
    }));
    let block = if parts.is_empty() {
        String::new()
    } else {
        format!("{BLOCK_RULES}{}\n\n", parts.join("\n\n"))
    };
    let report = format!(
        "文笔参考：拆出类目 {} 个（{}{}）→ 标签硬匹配命中 {} 段{} → 相关度取 {} 段／意图 {} 段（每段≤{} 字）：{}（前 8 个）；技法卡 {} 张（上限 {}）；人物筛：{}",
        cats.len(),
        cats.join("、"),
        if cat_src == "tags" {
            "；标签兜底"
        } else {
            ""
        },
        pool.len(),
        if retried {
            "（改写重试一次后）"
        } else {
            ""
        },
        picked.len(),
        want,
        max_chars.max(60),
        picked
            .iter()
            .take(8)
            .map(|r| r.id.clone())
            .collect::<Vec<_>>()
            .join("、"),
        techs.len(),
        tech_cap,
        if !kk.is_empty() || rel.map(|r| !r.is_empty()).unwrap_or(false) {
            format!("开（{scene_note}）")
        } else {
            scene_note.clone()
        }
    );
    json!({"cats": cats, "cat_src": cat_src, "pool": pool.len(), "picked": picked, "block": block,
           "report": report, "miss": miss, "hit_by": hit_by,
           "tech": techs.iter().map(|c| json!({"id": c.id, "kind": c.kind, "scene": c.scene})).collect::<Vec<_>>(),
           "want": want})
}

/// REQ-001/REQ-002/REQ-003/REQ-004：写章前的一次性文笔查询（对外入口，含模型拆词）。
#[allow(clippy::too_many_arguments)]
pub fn pick_for_chapter(
    root: &Path,
    port: u16,
    model: &str,
    plan_text: &str,
    require_text: &str,
    state_text: &str,
    n: usize,
    max_chars: usize,
    seed: Option<u64>,
    kinds: Option<&[String]>,
    rel: Option<&str>,
    book: Option<&str>,
    genre: &str,
) -> Value {
    let rows = index(root);
    if rows.is_empty() {
        return json!({"cats": [], "cat_src": "none", "pool": 0, "picked": [], "block": "",
                      "report": "文笔库是空的，这次没参考（存几段进去，越写越不一样）", "miss": []});
    }
    let (mut cats, model_count) =
        cats_model(port, model, plan_text, require_text, state_text, genre);
    let mut cat_src = "model";
    if cats.is_empty() {
        cats = cats_tags(root, plan_text, require_text);
        cat_src = "tags";
    }
    if cats.is_empty() {
        return json!({"cats": [], "cat_src": "none", "pool": 0, "picked": [], "block": "",
                      "report": "文笔参考 0 段：类目词没拆出来，也没命中任何首标签（任务单和作者要求可能都是空的）", "miss": []});
    }
    pick_core(
        root,
        &rows,
        cats,
        cat_src,
        model_count,
        n,
        max_chars,
        seed,
        kinds,
        rel,
        book,
        true,
        None,
    )
}

// ---------------------------------------------------------------- 写中补查（CHG-011，场景边界入口）

/// CHG-011：分场补查的意图缺省条数（模型没给条数时用；比章级 30 保守，单场体量小）。
pub(super) const SCENE_PICK_DEFAULT: usize = 10;

/// CHG-011 REQ-001：解析场景意图回包 `{类目词,条数,卡类型}`。
/// 类目词/条数走 CHG-010 同款 parse_intent_text（坏包＝空回退）；卡类型只认
/// "摘录"/"技法"/"两者"，缺字段或坏值＝None（两路都要，与章级同款）。
pub(super) fn parse_scene_intent(t: &str) -> (Vec<String>, Option<usize>, Option<String>) {
    let (cats, count) = parse_intent_text(t);
    if cats.is_empty() {
        return (cats, count, None);
    }
    let strip = Regex::new(r"(?s)```(?:json)?|```")
        .unwrap()
        .replace_all(t, "");
    let card = first_json_object(strip.trim())
        .and_then(|o| {
            o.get("卡类型")
                .and_then(Value::as_str)
                .map(|s| s.trim().to_string())
        })
        .filter(|s| matches!(s.as_str(), "摘录" | "技法" | "两者"));
    (cats, count, card)
}

/// CHG-011：场景边界的一次意图小请求（max_tokens 小、失败隔离：服务挂了返回空＝回退拆词）。
/// 提示词只给规则与格式，不含书名/人名/情节/类目白名单（REQ-005）。
fn scene_cats_model(
    port: u16,
    model: &str,
    scene_text: &str,
    prev_text: &str,
    genre: &str,
) -> (Vec<String>, Option<usize>, Option<String>) {
    let mut prompt = String::new();
    if !genre.is_empty() {
        prompt += &format!("这本书的类型：「{genre}」。拆类目词时按这个类型该有的口径来。\n");
    }
    prompt += &format!(
        "一部小说正按场景逐场写作。根据下面这一场的内容与上文，判断这一场需要从文笔库补查什么样的文笔。\n\
先拆出 2～5 个**描写类目词**（描写对象＋内容类型，4～10 个字，例如：雨夜氛围／对峙时的心理拉扯／久别重逢／少女的神态）。\n\
再判断这一场要取几段参考（0～{MAX_INTENT_COUNT} 的整数；过场戏可以少要甚至 0，重头戏多要；拿不准给 {SCENE_PICK_DEFAULT}）。\n\
再选卡类型：这一场想学现成段落的写法选\"摘录\"，想按技法条目自查选\"技法\"，两种都要选\"两者\"。\n\
只输出一个 JSON 对象，例如 {{\"类目词\":[\"雨夜氛围\",\"久别重逢\"],\"条数\":6,\"卡类型\":\"摘录\"}}。\n\n\
【本场内容】\n{}\n\n【上文】\n{}",
        scene_text.chars().take(1500).collect::<String>(),
        prev_text.chars().take(800).collect::<String>()
    );
    let Ok(r) = novel::chat(
        port,
        &prompt,
        "你是分类员。只输出一个 JSON 对象，不解释。",
        384,
        0.2,
        model,
    ) else {
        return (Vec::new(), None, None);
    };
    parse_scene_intent(&r.text)
}

/// CHG-011 REQ-001/REQ-002：场景边界补查的对外入口（含意图小请求）。
/// 守卫与章级同口径：夹取 0..=60、解析失败回退标签拆词、查空改写重试一次后安静放弃；
/// 检索主体复用 pick_core，不另写第二套排序。返回块由调用方加「本场补充文笔」标题注入。
pub fn pick_for_scene(
    root: &Path,
    port: u16,
    model: &str,
    scene_text: &str,
    prev_text: &str,
    max_chars: usize,
    book: Option<&str>,
    genre: &str,
) -> Value {
    let rows = index(root);
    if rows.is_empty() {
        return json!({"cats": [], "cat_src": "none", "pool": 0, "picked": [], "block": "",
                      "report": "写中补查：文笔库是空的", "miss": []});
    }
    let (mut cats, model_count, card) = scene_cats_model(port, model, scene_text, prev_text, genre);
    let mut cat_src = "model";
    if cats.is_empty() {
        cats = cats_tags(root, scene_text, prev_text);
        cat_src = "tags";
    }
    if cats.is_empty() {
        return json!({"cats": [], "cat_src": "none", "pool": 0, "picked": [], "block": "",
                      "report": "写中补查 0 段：类目词没拆出来（意图解析失败且标签兜底也没命中），本场不补注", "miss": []});
    }
    pick_core(
        root,
        &rows,
        cats,
        cat_src,
        model_count,
        SCENE_PICK_DEFAULT,
        max_chars,
        None,
        None,
        None,
        book,
        true,
        card.as_deref(),
    )
}

pub(super) fn crc32_simple(data: &[u8]) -> u64 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for b in data {
        crc ^= *b as u32;
        for _ in 0..8 {
            crc = if crc & 1 != 0 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    (!crc) as u64
}

// ---------------------------------------------------------------- CHG-010 单测（纯逻辑，不碰网络）

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static SEQ: AtomicUsize = AtomicUsize::new(0);

    fn tmpdir(tag: &str) -> PathBuf {
        let n = SEQ.fetch_add(1, Ordering::SeqCst);
        let p = std::env::temp_dir().join(format!("chg010-{tag}-{}-{n}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn row(id: &str, tags: &[&str]) -> Row {
        Row {
            id: id.into(),
            tags: tags.iter().map(|s| s.to_string()).collect(),
            ..Default::default()
        }
    }

    // ---- T-001 意图输出 ----

    #[test]
    fn 意图解析正常() {
        let (cats, count) = parse_intent_text(
            "```json\n{\"类目词\":[\"雨夜氛围\",\" 父女和解 \",\"雨夜氛围\"],\"条数\":12}\n```",
        );
        assert_eq!(cats, vec!["雨夜氛围", "父女和解"]);
        assert_eq!(count, Some(12));
    }

    #[test]
    fn 条数越界夹取() {
        assert_eq!(clamp_count(Some(999), 20), MAX_INTENT_COUNT);
        assert_eq!(clamp_count(Some(0), 20), 0);
        assert_eq!(clamp_count(Some(61), 20), MAX_INTENT_COUNT);
        assert_eq!(clamp_count(Some(0), 20), 0);
        assert_eq!(clamp_count(None, 30), 30);
        assert_eq!(clamp_count(None, 100), MAX_INTENT_COUNT);
    }

    #[test]
    fn 解析失败回退现行为() {
        // 非 JSON／旧数组格式／缺字段：一律 ([], None)，调用方走默认类目词＋默认条数
        let (a, c) = parse_intent_text("抱歉，我拆不出来");
        assert!(a.is_empty() && c.is_none());
        let (a, c) = parse_intent_text("[\"雨夜氛围\",\"父女和解\"]");
        assert!(a.is_empty() && c.is_none());
        let (a, c) = parse_intent_text("{\"类目词\":[],\"条数\":5}");
        assert!(a.is_empty() && c.is_none());
        let (a, c) = parse_intent_text("{\"类目词\":[\"雨夜氛围\"],\"条数\":\"八\"}");
        assert_eq!(a, vec!["雨夜氛围"]);
        assert_eq!(c, None); // 条数坏值不影响类目，落默认条数
    }

    // ---- T-002 入围＋排序 ----

    #[test]
    fn 手法标签也算硬匹配入围() {
        let rows = vec![
            row("a0001", &["雨夜氛围", "感官递进"]),
            row("a0002", &["打斗场面", "雨夜氛围"]),
            row("a0003", &["校园日常", "短句节奏"]),
        ];
        let cats = vec!["雨夜氛围".to_string()];
        let mut hb = serde_json::Map::new();
        let pool = build_pool(&rows, &cats, false, &mut hb);
        let ids: Vec<&str> = pool.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, vec!["a0001", "a0002"], "首标签或手法标签命中都要入围");
        assert_eq!(hb["a0002"], json!("雨夜氛围"));
        assert!(!hb.contains_key("a0003"));
    }

    #[test]
    fn 无向量回退标签重合度排序() {
        let root = tmpdir("rank");
        // 向量目录不存在 → 全部走标签重合度兜底
        let rows = vec![
            row("a0001", &["少女的神态", "微表情"]),
            row("a0002", &["少女的神态描写"]),
            row("a0003", &["雨夜氛围", "少女的神态"]),
        ];
        let mut hb = serde_json::Map::new();
        let pool = build_pool(&rows, &["少女的神态".to_string()], false, &mut hb);
        let ranked = rank_pool(&root, &pool, &hb, 7);
        let ids: Vec<&str> = ranked.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids[0], "a0002", "整串标签重合最高的排最前");
        assert_eq!(ids.len(), 3);
        // 同 seed 两次结果逐项一致（平局稳定）
        let again = rank_pool(&root, &pool, &hb, 7);
        assert_eq!(
            ids,
            again.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(),
            "平局次序必须可复现"
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 技法卡按kind_scene入围并受cap限制() {
        let root = tmpdir("tech");
        let cards = vec![
            TechCard {
                id: "tc1".into(),
                kind: "感官递进".into(),
                scene: "雨夜氛围".into(),
                desc: "雨夜氛围里用声音压节奏".into(),
                evidence: vec![],
            },
            TechCard {
                id: "tc2".into(),
                kind: "雨夜氛围".into(),
                scene: "".into(),
                desc: "雨夜氛围的贴合".into(),
                evidence: vec![],
            },
            TechCard {
                id: "tc3".into(),
                kind: "打斗场面".into(),
                scene: "追逐".into(),
                desc: "打斗场面切短句".into(),
                evidence: vec![],
            },
            TechCard {
                id: "tc4".into(),
                kind: "".into(),
                scene: "".into(),
                desc: "空卡不该入围".into(),
                evidence: vec![],
            },
        ];
        save_tech(
            &root,
            &TechSet {
                book: "对照书.txt".into(),
                key: "k".into(),
                title: "对照书".into(),
                ts: 0,
                kind: "技法卡".into(),
                cards,
            },
        )
        .unwrap();
        let cats = vec!["雨夜氛围".to_string()];
        let got = pick_tech(&root, Some("对照书"), &cats, 2);
        assert_eq!(
            got.iter().map(|c| c.id.as_str()).collect::<Vec<_>>(),
            vec!["tc2", "tc1"],
            "desc 重合度排序，cap=2 截断，tc3/tc4 不入围"
        );
        let one = pick_tech(&root, Some("对照书"), &cats, 1);
        assert_eq!(one.len(), 1);
        // 无本书卡（别的书名）＝空，不报错
        assert!(pick_tech(&root, Some("没这本书"), &cats, 3).is_empty());
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 技法目录不存在时跳过() {
        let root = tmpdir("notech");
        let cats = vec!["雨夜氛围".to_string()];
        assert!(pick_tech(&root, Some("对照书"), &cats, 3).is_empty());
        assert!(pick_tech(&root, None, &cats, 3).is_empty());
        std::fs::remove_dir_all(&root).ok();
    }

    // ---- T-003 查空重试 ----

    #[test]
    fn 改写规则去限定砍后缀() {
        let out = rewrite_cats(&[
            "少女的神态".into(),
            "雨夜氛围".into(),
            "调教时的心理挣扎".into(),
        ]);
        assert_eq!(out, vec!["神态", "雨夜", "心理挣扎"]);
        // 全被改没了的短词保持原样兜底
        let out2 = rewrite_cats(&["父女和解".into()]);
        assert_eq!(out2, vec!["父女和解"]);
    }

    #[test]
    fn 查空改写重试一次命中与仍空() {
        let rows = vec![
            row("a0001", &["神态分析", "微表情"]),
            row("a0002", &["打斗场面"]),
        ];
        let mut hb = serde_json::Map::new();
        // 首轮：「少女的神态」与「神态分析」字面互不包含、去"的"也不等 → 不中；改写「神态」后被标签包含 → 命中
        let first = build_pool(&rows, &["少女的神态".to_string()], false, &mut hb);
        assert!(
            first.is_empty(),
            "原词不该入围：{}",
            hb.keys().cloned().collect::<Vec<_>>().join(",")
        );
        let rc = rewrite_cats(&["少女的神态".to_string()]);
        let mut hb2 = serde_json::Map::new();
        let second = build_pool(&rows, &rc, false, &mut hb2);
        assert_eq!(second.len(), 1, "改写后应命中");
        // 仍空：两轮都空＝安静放弃路径（第二轮不再改写，至多一次）
        let rc2 = rewrite_cats(&rc);
        assert!(rc2.is_empty() || rc2 == rc, "已是最短形态，不再迭代改写");
        let mut hb3 = serde_json::Map::new();
        let third = build_pool(&rows, &["星际战争".to_string()], false, &mut hb3);
        assert!(third.is_empty());
    }

    // ---- T-003/T-004 pick_core 三路（脱网，probe=false）----

    fn core(root: &Path, rows: &[Row], cats: &[&str], count: Option<usize>) -> Value {
        pick_core(
            root,
            rows,
            cats.iter().map(|s| s.to_string()).collect(),
            "model",
            count,
            20,
            200,
            Some(7),
            None,
            None,
            Some("对照书"),
            false,
            None,
        )
    }

    #[test]
    fn 条数零则本章不注入() {
        let root = tmpdir("zero");
        let out = core(
            &root,
            &[row("a0001", &["雨夜氛围"])],
            &["雨夜氛围"],
            Some(0),
        );
        assert_eq!(out["block"], json!(""));
        assert_eq!(out["picked"].as_array().unwrap().len(), 0);
        assert!(out["report"].as_str().unwrap().contains("意图条数 0"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 两源皆空重试后仍空安静放弃() {
        let root = tmpdir("giveup");
        let out = core(
            &root,
            &[row("a0001", &["校园日常"])],
            &["星际战争"],
            Some(10),
        );
        assert_eq!(out["block"], json!(""));
        assert!(out["report"].as_str().unwrap().contains("本章不注入"));
        assert_eq!(out["pool"], json!(0));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 查空改写重试一次可命中() {
        let root = tmpdir("retryhit");
        // 「雨夜的氛围描写」对首标签「雨夜氛围」字面不中，规则改写砍前后缀后命中
        let out = core(
            &root,
            &[row("a0001", &["雨夜氛围", "短句节奏"])],
            &["雨夜的氛围描写"],
            Some(5),
        );
        assert_eq!(
            out["picked"].as_array().unwrap().len(),
            1,
            "改写重试应命中：{}",
            out["report"]
        );
        assert!(out["report"].as_str().unwrap().contains("改写重试一次"));
        assert_eq!(out["cats"].as_array().unwrap()[0], json!("氛围"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 池空卡不空照常注入技法() {
        let root = tmpdir("techonly");
        save_tech(
            &root,
            &TechSet {
                book: "对照书".into(),
                key: "k".into(),
                title: "对照书".into(),
                ts: 0,
                kind: "技法卡".into(),
                cards: vec![TechCard {
                    id: "tc1".into(),
                    kind: "感官递进".into(),
                    scene: "雨夜氛围".into(),
                    desc: "雨夜用声音与体温双线压节奏".into(),
                    evidence: vec![],
                }],
            },
        )
        .unwrap();
        let out = core(
            &root,
            &[row("a0001", &["校园日常"])],
            &["雨夜氛围"],
            Some(4),
        );
        let block = out["block"].as_str().unwrap();
        assert!(block.contains("【技法】"), "卡不该被空池拖累：{block}");
        assert!(!block.contains("【摘录】"));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 注入块前缀区分技法与摘录() {
        let root = tmpdir("prefix");
        save_tech(
            &root,
            &TechSet {
                book: "对照书".into(),
                key: "k".into(),
                title: "对照书".into(),
                ts: 0,
                kind: "技法卡".into(),
                cards: vec![TechCard {
                    id: "tc1".into(),
                    kind: "雨夜氛围".into(),
                    scene: "开场".into(),
                    desc: "雨夜氛围用声光收束".into(),
                    evidence: vec![],
                }],
            },
        )
        .unwrap();
        let out = core(
            &root,
            &[row("a0001", &["雨夜氛围", "感官递进"])],
            &["雨夜氛围"],
            Some(2),
        );
        let block = out["block"].as_str().unwrap();
        assert!(
            block.contains("【技法】") && block.contains("【摘录】"),
            "{block}"
        );
        // cap＝意图条数一半向上取整：want=2 → 至多 1 张
        assert_eq!(out["tech"].as_array().unwrap().len(), 1);
        std::fs::remove_dir_all(&root).ok();
    }

    // ---- T-004 真库对照取样（输入只有库结构与标签/向量元数据；不读条目正文，输出不含正文与标题文本）----

    #[test]
    #[ignore = "CHG-010 T-004：读用户真实文笔库结构做随机基线 vs 生产混合排序对照，只打印数字与编号"]
    fn 真库对照取样随机基线vs混合() {
        let root = crate::paths::Paths::detect().home.join("文笔库");
        if !root.is_dir() {
            println!("SKIP: 文笔库目录不存在");
            return;
        }
        let rows = index(&root);
        if rows.len() < 20 {
            println!("SKIP: 库结构不足 20 条");
            return;
        }
        let mats = vec_matrix(&root);
        println!(
            "库 {}/{} 条（有向量 {} 条；取样输入＝索引结构＋标签＋向量文件，未读条目正文）",
            rows.len(),
            rows.len(),
            rows.iter().filter(|r| mats.contains_key(&r.id)).count()
        );
        // 取样类目＝库里随机条目的首标签（标签元数据；文本不外泄，只进打分函数）
        let mut rng = 2026_1225u64;
        let mut next = move || {
            rng = rng
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            rng >> 33
        };
        let (mut total_pool, mut total_rand, mut total_mix, mut total_inter, mut tried) =
            (0usize, 0usize, 0usize, 0usize, 0usize);
        let mut cos_all: Vec<f64> = Vec::new();
        for round in 0..5 {
            let r = &rows[next() as usize % rows.len()];
            let Some(lead0) = r.tags.first() else {
                continue;
            };
            let cat = lead0.split('·').next().unwrap_or("").trim().to_string();
            if cat.chars().count() < 2 {
                continue;
            }
            tried += 1;
            // 共同入围池：标签硬匹配（含手法标签），probe=false 关向量兜底，两路口径一致
            let mut hb = serde_json::Map::new();
            let pool = build_pool(&rows, std::slice::from_ref(&cat), false, &mut hb);
            let want = 8.min(pool.len());
            // 随机基线＝改造前的池内 seed Fisher-Yates 取 want（原样复刻）
            let mut idxs: Vec<usize> = (0..pool.len()).collect();
            let mut s = next();
            for i in (1..idxs.len()).rev() {
                s = s
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                let j = (s >> 33) as usize % (i + 1);
                idxs.swap(i, j);
            }
            let rand_ids: Vec<String> = idxs
                .into_iter()
                .take(want)
                .map(|i| pool[i].id.clone())
                .collect();
            // 混合＝本票生产排序 rank_pool（硬匹配入围＋cosine，缺向量退标签重合度），非另写口径
            let ranked = rank_pool(&root, &pool, &hb, next());
            let mix_ids: Vec<String> = ranked.iter().take(want).map(|x| x.id.clone()).collect();
            // 命中分数分布：混合 top 条与意图词向量的 cosine（数字，不涉文本）
            let qv = cached_vec(&cat);
            let mut cv: Vec<f64> = Vec::new();
            if let Some(q) = &qv {
                for id in &mix_ids {
                    if let Some(m) = mats.get(id) {
                        cv.push(cosine(m, q));
                    }
                }
                cos_all.extend(cv.iter().cloned());
            }
            let cosdesc = if cv.is_empty() {
                "无向量分".to_string()
            } else {
                let mn = cv.iter().cloned().fold(f64::INFINITY, f64::min);
                let mx = cv.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
                let av = cv.iter().sum::<f64>() / cv.len() as f64;
                format!("min={mn:.3} 均={av:.3} max={mx:.3}")
            };
            let inter = mix_ids.iter().filter(|x| rand_ids.contains(x)).count();
            println!(
                "样本{round} 池={}/{} 随机取={} 混合取={} 命中cos分布[{cosdesc}] 两组交集={}",
                pool.len(),
                rows.len(),
                rand_ids.len(),
                mix_ids.len(),
                inter,
            );
            total_pool += pool.len();
            total_rand += rand_ids.len();
            total_mix += mix_ids.len();
            total_inter += inter;
        }
        let cossum = if cos_all.is_empty() {
            "无".to_string()
        } else {
            format!("{:.3}", cos_all.iter().sum::<f64>() / cos_all.len() as f64)
        };
        println!(
            "汇总：样本 {tried} 组｜池均 {}/{tried}｜随机均取 {}/{tried}｜混合均取 {}/{tried}｜两组选条平均交集 {}/{tried}（重合度 {:.2}）｜混合 top 条对意图词 cos 均值 {cossum}",
            total_pool,
            total_rand,
            total_mix,
            total_inter,
            if total_rand + total_mix > 0 {
                2.0 * total_inter as f64 / (total_rand + total_mix) as f64
            } else {
                0.0
            },
        );
        assert!(tried > 0, "取样 0 组：库结构异常");
    }

    // ---- CHG-011 写中补查（场景边界，纯逻辑脱网）----

    fn core_card(
        root: &Path,
        rows: &[Row],
        cats: &[&str],
        count: Option<usize>,
        card: Option<&str>,
    ) -> Value {
        pick_core(
            root,
            rows,
            cats.iter().map(|s| s.to_string()).collect(),
            "model",
            count,
            SCENE_PICK_DEFAULT,
            200,
            Some(7),
            None,
            None,
            Some("对照书"),
            false,
            card,
        )
    }

    fn tech_root(tag: &str) -> PathBuf {
        let root = tmpdir(tag);
        save_tech(
            &root,
            &TechSet {
                book: "对照书".into(),
                key: "k".into(),
                title: "对照书".into(),
                ts: 0,
                kind: "技法卡".into(),
                cards: vec![TechCard {
                    id: "tc1".into(),
                    kind: "雨夜氛围".into(),
                    scene: "开场".into(),
                    desc: "雨夜氛围用声光收束".into(),
                    evidence: vec![],
                }],
            },
        )
        .unwrap();
        root
    }

    #[test]
    fn 场景意图三字段解析() {
        let (cats, count, card) = parse_scene_intent(
            "```json\n{\"类目词\":[\"雨夜氛围\",\"对峙的心理拉扯\"],\"条数\":6,\"卡类型\":\"技法\"}\n```",
        );
        assert_eq!(cats, vec!["雨夜氛围", "对峙的心理拉扯"]);
        assert_eq!(count, Some(6));
        assert_eq!(card.as_deref(), Some("技法"));
        // 缺卡类型字段／坏值＝None（两路都要，同款回退口径）
        let (_, _, c2) = parse_scene_intent("{\"类目词\":[\"久别重逢\"],\"条数\":3}");
        assert_eq!(c2, None);
        let (_, _, c3) =
            parse_scene_intent("{\"类目词\":[\"久别重逢\"],\"条数\":3,\"卡类型\":\"随便\"}");
        assert_eq!(c3, None);
        let (cs, cn, cc) = parse_scene_intent("这不是 JSON");
        assert!(cs.is_empty() && cn.is_none() && cc.is_none());
    }

    #[test]
    fn 场景条数零则不补注() {
        let root = tech_root("sc-zero");
        let out = core_card(
            &root,
            &[row("a0001", &["雨夜氛围"])],
            &["雨夜氛围"],
            Some(0),
            Some("摘录"),
        );
        assert_eq!(out["block"], json!(""));
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 场景卡类型技法只要技法摘录只要摘录() {
        let root = tech_root("sc-card");
        let rows = [row("a0001", &["雨夜氛围", "感官递进"])];
        let only_tech = core_card(&root, &rows, &["雨夜氛围"], Some(4), Some("技法"));
        let bt = only_tech["block"].as_str().unwrap();
        assert!(bt.contains("【技法】") && !bt.contains("【摘录】"), "{bt}");
        // 只要技法时 cap＝全额，摘录路径不查
        assert_eq!(only_tech["picked"].as_array().unwrap().len(), 0);
        let only_ex = core_card(&root, &rows, &["雨夜氛围"], Some(4), Some("摘录"));
        let be = only_ex["block"].as_str().unwrap();
        assert!(be.contains("【摘录】") && !be.contains("【技法】"), "{be}");
        assert_eq!(only_ex["tech"].as_array().unwrap().len(), 0);
        // "两者"/None＝章级同款两路都要
        let both = core_card(&root, &rows, &["雨夜氛围"], Some(4), Some("两者"));
        let bb = both["block"].as_str().unwrap();
        assert!(bb.contains("【技法】") && bb.contains("【摘录】"), "{bb}");
        let none = core_card(&root, &rows, &["雨夜氛围"], Some(4), None);
        assert_eq!(
            both["block"].as_str().unwrap().as_bytes(),
            none["block"].as_str().unwrap().as_bytes(),
            "\"两者\" 与 None 必须逐字节一致"
        );
        std::fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn 场景检索空重试后仍空安静放弃() {
        let root = tmpdir("sc-empty");
        let out = core_card(
            &root,
            &[row("a0001", &["校园日常"])],
            &["星际战争"],
            Some(5),
            Some("摘录"),
        );
        assert_eq!(out["block"], json!(""));
        assert!(out["report"].as_str().unwrap().contains("不注入"));
        std::fs::remove_dir_all(&root).ok();
    }
}
