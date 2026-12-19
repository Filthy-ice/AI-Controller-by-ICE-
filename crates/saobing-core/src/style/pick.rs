//! style::pick
use super::*;

// ---------------------------------------------------------------- 写章选文笔（pick_for_chapter）

pub(super) fn cats_model(
    port: u16,
    model: &str,
    plan_text: &str,
    require_text: &str,
    state_text: &str,
    genre: &str,
) -> Vec<String> {
    let mut prompt = String::new();
    if !genre.is_empty() {
        prompt += &format!("这本书的类型：「{genre}」。拆类目词时按这个类型该有的口径来。\n");
    }
    prompt += &format!(
        "下面是一部小说某一章的任务单、作者要求和人物状态。从中拆出 3～6 个**描写类目词**（描写对象＋内容类型，4～10 个字，例如：雨夜氛围／调教时的心理挣扎／父女和解／少女的神态）。只输出 JSON 数组，例如 [\"雨夜氛围\",\"父女和解\"]。\n\n【任务单】\n{}\n\n【作者要求】\n{}\n\n【人物状态】\n{}",
        plan_text.chars().take(1500).collect::<String>(),
        require_text.chars().take(1500).collect::<String>(),
        state_text.chars().take(1500).collect::<String>()
    );
    let Ok(r) = novel::chat(
        port,
        &prompt,
        "你是分类员。只输出 JSON 数组，不解释。",
        160,
        0.2,
        model,
    ) else {
        return Vec::new();
    };
    let t0 = Regex::new(r"(?s)```(?:json)?|```")
        .unwrap()
        .replace_all(&r.text, "");
    let t = t0.trim();
    let (Some(i), Some(j)) = (t.find('['), t.rfind(']')) else {
        return Vec::new();
    };
    if j <= i {
        return Vec::new();
    }
    let Ok(Value::Array(arr)) = serde_json::from_str::<Value>(&t[i..=j]) else {
        return Vec::new();
    };
    let strip = Regex::new(r#"[\s「」『』《》〈〉“”‘’"']"#).unwrap();
    let mut out: Vec<String> = Vec::new();
    for x in arr {
        let s0 = match &x {
            Value::String(s) => s.clone(),
            other => other.to_string(),
        };
        let w: String = strip.replace_all(&s0, "").chars().take(16).collect();
        if !w.is_empty() && !out.contains(&w) {
            out.push(w);
        }
        if out.len() >= 6 {
            break;
        }
    }
    out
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

pub(super) fn cat_vec_hit(cat: &str, c0: &str) -> bool {
    if !embed_alive() {
        return false;
    }
    let cache = PICK_TAG_VEC.get_or_init(|| Mutex::new(HashMap::new()));
    let getv = |k: &str| -> Option<Vec<f32>> {
        if let Ok(g) = cache.lock() {
            if let Some(v) = g.get(k) {
                if v.is_some() {
                    return v.clone();
                }
            }
        }
        let v = embed(k)?;
        cache.lock().unwrap().insert(k.to_string(), Some(v.clone()));
        Some(v)
    };
    let Some(va) = getv(cat) else { return false };
    let Some(vb) = getv(c0) else { return false };
    cos_opt(&va, &vb).map(|c| c >= COS_MIN).unwrap_or(false)
}

/// 旧版 `style_pick_for_chapter`：拆类目词 → 命中首标签 → 池子里按种子随机抽 n 段。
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
    let mut cats = cats_model(port, model, plan_text, require_text, state_text, genre);
    let mut cat_src = "model";
    if cats.is_empty() {
        cats = cats_tags(root, plan_text, require_text);
        cat_src = "tags";
    }
    if cats.is_empty() {
        return json!({"cats": [], "cat_src": "none", "pool": 0, "picked": [], "block": "",
                      "report": "文笔参考 0 段：类目词没拆出来，也没命中任何首标签（任务单和作者要求可能都是空的）", "miss": []});
    }
    let mut pool: Vec<Row> = Vec::new();
    let mut hit_by: serde_json::Map<String, Value> = serde_json::Map::new();
    let mut cats_hit: HashSet<String> = HashSet::new();
    for r in &rows {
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
            for x in &cats {
                if cat_vec_hit(x, &lead) {
                    w = Some(x.clone());
                    break;
                }
            }
        }
        if let Some(w) = w {
            pool.push(r.clone());
            hit_by.insert(r.id.clone(), json!(w.clone()));
            cats_hit.insert(w);
        }
    }
    let miss: Vec<String> = cats
        .iter()
        .filter(|x| !cats_hit.contains(*x))
        .cloned()
        .collect();
    let kk: Vec<String> = kinds.map(|k| k.to_vec()).unwrap_or_default();
    let mut scene_note = "关".to_string();
    if !kk.is_empty() || rel.map(|r| !r.is_empty()).unwrap_or(false) {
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
    if pool.is_empty() {
        return json!({"cats": cats, "cat_src": cat_src, "pool": 0, "picked": [], "block": "",
                      "report": format!("文笔参考 0 段：拆出的类目词没命中任何首标签（拆出：{}）", if cats.is_empty() { "没拆出来".to_string() } else { cats.join("、") }),
                      "miss": miss});
    }
    let seed_v = seed.unwrap_or_else(|| {
        let key = format!(
            "{}|{}",
            book.unwrap_or(""),
            plan_text.chars().take(80).collect::<String>()
        );
        crc32_simple(key.as_bytes())
    });
    let take = n.min(pool.len());
    // 简易随机抽样：按种子生成的确定性顺序洗牌，取前 take 个（同一个种子必得同一批）
    let mut idxs: Vec<usize> = (0..pool.len()).collect();
    let mut state_rng = if seed_v == 0 {
        0x9E3779B97F4A7C15u64
    } else {
        seed_v
    };
    for i in (1..idxs.len()).rev() {
        state_rng = state_rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let j = (state_rng >> 33) as usize % (i + 1);
        idxs.swap(i, j);
    }
    let picked: Vec<Row> = idxs
        .into_iter()
        .take(take)
        .map(|i| pool[i].clone())
        .collect();
    let parts: Vec<String> = picked
        .iter()
        .enumerate()
        .map(|(i, r)| ref_part(i + 1, r, &snip(&entry_text(root, r), max_chars)))
        .collect();
    let block = if parts.is_empty() {
        String::new()
    } else {
        format!("{BLOCK_RULES}{}\n\n", parts.join("\n\n"))
    };
    let report = format!(
        "文笔参考：拆出类目 {} 个（{}{}）→ 首标签命中 {} 段 → 随机取 {} 段（每段≤{} 字）：{}（前 8 个）；人物筛：{}",
        cats.len(),
        cats.join("、"),
        if cat_src == "tags" {
            "；标签兜底"
        } else {
            ""
        },
        pool.len(),
        picked.len(),
        max_chars.max(60),
        picked
            .iter()
            .take(8)
            .map(|r| r.id.clone())
            .collect::<Vec<_>>()
            .join("、"),
        if !kk.is_empty() || rel.map(|r| !r.is_empty()).unwrap_or(false) {
            format!("开（{scene_note}）")
        } else {
            scene_note
        }
    );
    json!({"cats": cats, "cat_src": cat_src, "pool": pool.len(), "picked": picked, "block": block, "report": report, "miss": miss, "hit_by": hit_by})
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
