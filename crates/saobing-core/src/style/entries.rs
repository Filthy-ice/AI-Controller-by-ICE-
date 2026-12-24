//! style::entries
use super::*;

// ---------------------------------------------------------------- 索引与条目

/// 索引里的一行。未知键原样保留（`rest`），别人（旧版）写进去的字段我们写回时不许丢。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Row {
    pub id: String,
    #[serde(default)]
    pub file: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub why: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub who: Vec<String>,
    #[serde(default)]
    pub book: String,
    #[serde(default)]
    pub chars: u64,
    #[serde(default)]
    pub ts: u64,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

impl Row {
    /// 取索引行里不认识的扩展字段（fit/who_rev 等都在 `rest` 里）。
    pub fn get(&self, k: &str) -> Option<&Value> {
        self.rest.get(k)
    }
}

/// 旧版 `style_index`：读索引文件；坏 JSON 当空库（旧版同款行为），但调用方要把条数说出来。
pub fn index(root: &Path) -> Vec<Row> {
    let txt = std::fs::read_to_string(index_path(root)).unwrap_or_default();
    serde_json::from_str::<Vec<Row>>(&txt).unwrap_or_default()
}

pub fn index_raw_text(root: &Path) -> Result<String, String> {
    std::fs::read_to_string(index_path(root))
        .map_err(|e| format!("读 {} 失败：{e}", index_path(root).display()))
}

/// 旧版 `_style_save`：写 index.json（缩进 1，保留中文）
pub fn save_index(root: &Path, rows: &[Row]) -> Result<(), String> {
    std::fs::create_dir_all(entries_dir(root))
        .map_err(|e| format!("建 {} 失败：{e}", entries_dir(root).display()))?;
    let txt = serde_json::to_string_pretty(rows).map_err(|e| format!("索引序列化失败：{e}"))?;
    novel::write(&index_path(root), &txt)
}

/// 旧版 `style_text`：条目 md 去掉头部元信息（"- 存入：" 那行之后才是正文）。
pub fn entry_text(root: &Path, row: &Row) -> String {
    let t = novel::read(&entries_dir(root).join(&row.file));
    match t.lines().position(|l| l.starts_with("- 存入：")) {
        Some(i) => t
            .lines()
            .skip(i + 1)
            .collect::<Vec<_>>()
            .join("\n")
            .trim()
            .to_string(),
        None => t,
    }
}

pub fn get(root: &Path, eid: &str) -> Option<(Row, String)> {
    index(root).into_iter().find(|r| r.id == eid).map(|r| {
        let t = entry_text(root, &r);
        (r, t)
    })
}

pub fn list(root: &Path, tag: Option<&str>) -> Vec<Row> {
    let mut rows = index(root);
    if let Some(t) = tag {
        rows.retain(|r| r.tags.iter().any(|x| x.contains(t)));
    }
    rows.sort_by(|a, b| b.ts.cmp(&a.ts));
    rows
}

/// 旧版 `style_tags_all`：按出现次数从多到少
pub fn tags_all(root: &Path) -> Vec<(String, u64)> {
    let mut c: Vec<(String, u64)> = Vec::new();
    for r in index(root) {
        for t in r.tags {
            match c.iter_mut().find(|(k, _)| *k == t) {
                Some((_, n)) => *n += 1,
                None => c.push((t, 1)),
            }
        }
    }
    c.sort_by(|a, b| b.1.cmp(&a.1));
    c
}

/// 旧版 `_style_tags`：逗号／顿号／分号／斜杠／竖线／换行都能切，去空白，最多 5 个，每个 ≤16 字。
pub fn split_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in tags {
        for part in raw.split([',', '，', '、', ';', '；', '/', '|', '\n']) {
            let t: String = part
                .chars()
                .filter(|c| !c.is_whitespace())
                .take(16)
                .collect();
            if !t.is_empty() && !out.contains(&t) {
                out.push(t);
            }
            if out.len() >= 5 {
                return out;
            }
        }
    }
    out
}

/// 已经是标签列表的入口（旧版 `_style_tags` 对 list 不按分隔符再切）：逐项去空白、截 16 字、去重，最多 5 个。
pub fn clean_tags(tags: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for raw in tags {
        let t: String = raw
            .chars()
            .filter(|c| !c.is_whitespace())
            .take(16)
            .collect();
        if !t.is_empty() && !out.contains(&t) {
            out.push(t);
        }
        if out.len() >= 5 {
            break;
        }
    }
    out
}

/// 旧版 `_style_tags` 的 JSON 版：字符串按分隔符切，数组逐项保留。
pub(super) fn tags_value(v: Option<&Value>) -> Vec<String> {
    match v {
        Some(Value::String(s)) => split_tags(std::slice::from_ref(s)),
        Some(Value::Array(a)) => clean_tags(
            &a.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect::<Vec<_>>(),
        ),
        _ => Vec::new(),
    }
}

pub(super) fn norm_chars(text: &str) -> usize {
    norm(text).chars().count()
}

pub(super) fn now_ts() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub(super) fn stamp() -> String {
    // 只给回收站目录命名用：秒级时间戳＋进程号，够用且不引入 chrono
    format!("{}-{}", now_ts(), std::process::id())
}

/// 旧版 `_style_gate`：编号与索引的互斥门，用文件锁，界面／命令行／外部工具一起存也能排队。
pub(super) fn gate(root: &Path) -> Result<std::fs::File, String> {
    std::fs::create_dir_all(root).map_err(|e| format!("建 {} 失败：{e}", root.display()))?;
    let f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join(LOCK_FILE))
        .map_err(|e| format!("开编号锁失败：{e}"))?;
    f.lock().map_err(|e| format!("等编号锁失败：{e}"))?;
    Ok(f)
}

pub(super) fn busy_ids(root: &Path) -> Vec<String> {
    let txt = std::fs::read_to_string(busy_path(root)).unwrap_or_default();
    serde_json::from_str::<Vec<String>>(&txt).unwrap_or_default()
}

pub(super) fn save_busy(root: &Path, ids: &[String]) -> Result<(), String> {
    let txt = serde_json::to_string(ids).map_err(|e| format!("占用表序列化失败：{e}"))?;
    novel::write(&busy_path(root), &txt)
}

/// 旧版 `_style_next_ids`：从 S0001 起找没被索引或占用表用掉的号。
pub(super) fn next_ids(n: usize, rows: &[Row], busy: &[String]) -> Vec<String> {
    let mut used: HashSet<u64> = HashSet::new();
    for s in rows
        .iter()
        .map(|r| r.id.as_str())
        .chain(busy.iter().map(|s| s.as_str()))
    {
        if let Some(num) = s
            .chars()
            .filter(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u64>()
            .ok()
        {
            used.insert(num);
        }
    }
    let mut out = Vec::new();
    let mut i = 1u64;
    while out.len() < n {
        if !used.contains(&i) {
            out.push(if i < 10000 {
                format!("S{i:04}")
            } else {
                format!("S{i}")
            });
        }
        i += 1;
    }
    out
}

/// 旧版 `style_gram_pool`：每条正文的 12 字窗口（入库去重用）。
pub(super) fn gram_pool(root: &Path, rows: &[Row]) -> HashMap<String, HashSet<String>> {
    rows.iter()
        .map(|r| (r.id.clone(), grams(&entry_text(root, r), GRAM, 4)))
        .collect()
}

pub const FIT_DOUBT: f64 = 0.52;

/// 旧版 `_style_md`（12-03 版）：符合度行插在来源之后、存入之前；老条目没这行照样能切。
#[allow(clippy::too_many_arguments)]
pub fn style_md_full(
    title: &str,
    why: &str,
    source: &str,
    who: &[String],
    ts: &str,
    text: &str,
    fit: Option<f64>,
    fit_tag: &str,
    fit_state: &str,
    fit_note: &str,
    fit_judge: Option<&str>,
    fit_by: &str,
) -> String {
    let _ = fit_by;
    let fl = if fit_note == "没归类" || fit_state == "没归类" {
        "没归类".to_string()
    } else if let Some(j) = fit_judge.filter(|j| matches!(*j, "是" | "部分" | "否")) {
        format!(
            "模型判「{j}」{}（对「{fit_tag}」）",
            fit.map(|f| format!("·余弦 {f:.2}")).unwrap_or_default()
        )
    } else if fit.is_none() {
        if fit_state.is_empty() {
            "—".to_string()
        } else {
            "没量（编码器没在跑）".to_string()
        }
    } else if fit_state == "存疑" {
        format!("存疑 {:.2}（对「{}」）", fit.unwrap(), fit_tag)
    } else {
        format!("{:.2}（对「{}」）", fit.unwrap(), fit_tag)
    };
    let who_line = if who.is_empty() {
        "\n- 在场：（没认出表里的人）".to_string()
    } else {
        format!("\n- 在场：{}", who.join("、"))
    };
    let why = if why.is_empty() { "（没写）" } else { why };
    let source = if source.is_empty() {
        "（没写）"
    } else {
        source
    };
    format!(
        "# {title}\n\n- 为什么好：{why}\n- 来源：{source}{who_line}\n- 符合度：{fl}\n- 存入：{ts}\n\n{text}\n"
    )
}

pub(super) fn style_md(
    title: &str,
    why: &str,
    source: &str,
    who: &[String],
    ts: &str,
    text: &str,
) -> String {
    style_md_full(
        title, why, source, who, ts, text, None, "", "", "", None, "",
    )
}

pub(super) fn cut_text(text: &str) -> String {
    if text.chars().count() <= MAX_CHARS {
        return text.trim().to_string();
    }
    let chars: Vec<char> = text.chars().take(MAX_CHARS).collect();
    let mut cut: String = chars.iter().collect();
    for p in ['。', '！', '？', '…', '\n'] {
        if let Some(i) = cut.rfind(p) {
            let end = i + p.len_utf8();
            if cut[..end].chars().count() > MAX_CHARS / 2 {
                cut.truncate(end);
                break;
            }
        }
    }
    cut.trim().to_string()
}

/// 旧版 `style_fit_state`：fit（余弦）＋judge（是／部分／否）→ (fit_state, fit_by) 的唯一裁决表。
pub fn fit_state_reason(fit: Option<f64>, judge: Option<&str>) -> (&'static str, &'static str) {
    let judge = judge.filter(|j| matches!(*j, "是" | "部分" | "否"));
    if matches!(judge, Some("否") | Some("部分")) {
        return ("存疑", "judge");
    }
    if judge == Some("是") {
        return ("ok", "judge");
    }
    match fit {
        None => ("没量", ""),
        Some(f) => (if f < FIT_DOUBT { "存疑" } else { "ok" }, "cos"),
    }
}

/// 旧版 `_style_cos`：自己归一化再点积（没人做过 L2 归一化，不赌服务端）。
pub fn cos_opt(a: &[f32], b: &[f32]) -> Option<f64> {
    let na: f64 = a.iter().map(|x| (*x as f64).powi(2)).sum::<f64>().sqrt();
    let nb: f64 = b.iter().map(|x| (*x as f64).powi(2)).sum::<f64>().sqrt();
    if na == 0.0 || nb == 0.0 {
        return None;
    }
    let dot: f64 = a.iter().zip(b).map(|(x, y)| *x as f64 * *y as f64).sum();
    Some(dot / (na * nb))
}

pub(super) static FIT_TAG_VEC: OnceLock<Mutex<HashMap<String, Vec<f32>>>> = OnceLock::new();

/// 旧版 `style_fit`：段落正文跟类目名各编一次向量算余弦（只标记不拦）。
pub fn style_fit(text: &str, tag: &str) -> Option<f64> {
    if text.trim().is_empty() || tag.trim().is_empty() {
        return None;
    }
    let tv = embed(text)?;
    let cache = FIT_TAG_VEC.get_or_init(|| Mutex::new(HashMap::new()));
    let cv = {
        let hit = cache.lock().unwrap().get(tag).cloned();
        match hit {
            Some(v) => v,
            None => {
                let v = embed(tag)?;
                cache.lock().unwrap().insert(tag.to_string(), v.clone());
                v
            }
        }
    };
    cos_opt(&tv, &cv)
}

#[derive(Clone, Debug, Default)]
pub struct AddOpts {
    pub why: String,
    pub source: String,
    pub who: Vec<String>,
    pub book: String,
    pub pos: Option<(u64, u64)>,
    pub judge: Option<String>,
    pub eid: Option<String>,
    pub vec: bool,
}

/// 存一段被认可的描写（旧版 `style_add` 12-03 版）。
/// 跟已有条目 12 字窗口重合 60% 以上当重复丢掉；vec=true 顺手算向量；
/// who/book/pos/judge 落盘（检索按身份筛、符合度只标记不拦）。
pub fn add_ex(root: &Path, text: &str, tags: &[String], opts: &AddOpts) -> Result<String, String> {
    let text = cut_text(text);
    if norm_chars(&text) < 30 {
        return Err("段落太短（不足 30 字），存了也没参考价值".into());
    }
    let tags = clean_tags(tags);
    if tags.is_empty() {
        return Err("至少要有一个标签，不然以后检索不到".into());
    }
    let rows_now = index(root);
    let g = grams(&text, GRAM, 4);
    if !g.is_empty() {
        for (rid, og) in gram_pool(root, &rows_now) {
            if !og.is_empty() && g.intersection(&og).count() as f64 / g.len() as f64 > 0.6 {
                return Err(format!("跟已有条目 {rid} 基本重复"));
            }
        }
    }
    let mut judge: Option<String> = opts
        .judge
        .clone()
        .filter(|j| matches!(j.as_str(), "是" | "部分" | "否"));
    let mut fit: Option<f64> = None;
    let mut cat = String::new();
    let mut fit_state = String::new();
    let mut fit_note = String::new();
    let mut fit_by = String::new();
    if tags[0].starts_with("没归类") {
        judge = None;
        fit_state = "没量".into();
        fit_note = "没归类".into();
    } else {
        cat = tags[0].split('·').next().unwrap_or("").to_string();
        fit = style_fit(&text, &cat);
        let (st, by) = fit_state_reason(fit, judge.as_deref());
        fit_state = st.into();
        fit_by = by.into();
    }
    let q_vec = if opts.vec {
        embed(&vec_head(&tags, &opts.why, &text))
    } else {
        None
    };
    let _lock = gate(root)?;
    let rows = index(root); // 锁里重读：必须是最新的，不然会撞号
    let busy = busy_ids(root);
    let eid = match &opts.eid {
        Some(p) => {
            if rows.iter().any(|r| r.id == *p) {
                return Err(format!("编号 {p} 已经被占用了"));
            }
            p.clone()
        }
        None => next_ids(1, &rows, &busy)[0].clone(),
    };
    let clean_tag: String = tags[0]
        .chars()
        .filter(|c| !matches!(c, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .filter(|c| !c.is_whitespace())
        .take(20)
        .collect();
    let file = format!("{eid}·{clean_tag}.md");
    let body = style_md_full(
        &tags.join(" · "),
        &opts.why,
        &opts.source,
        &opts.who,
        &fmt_stamp(now_ts()),
        &text,
        fit,
        &cat,
        &fit_state,
        &fit_note,
        judge.as_deref(),
        &fit_by,
    );
    novel::write(&entries_dir(root).join(&file), &body)?;
    let mut rest = Map::new();
    rest.insert("fit".into(), fit.map(|f| json!(f)).unwrap_or(Value::Null));
    rest.insert("fit_tag".into(), json!(cat));
    rest.insert("fit_state".into(), json!(fit_state));
    rest.insert("fit_note".into(), json!(fit_note));
    rest.insert(
        "fit_judge".into(),
        judge.as_ref().map(|j| json!(j)).unwrap_or(Value::Null),
    );
    rest.insert("fit_by".into(), json!(fit_by));
    rest.insert(
        "pos".into(),
        opts.pos.map(|(a, b)| json!([a, b])).unwrap_or(Value::Null),
    );
    let row = Row {
        id: eid.clone(),
        file,
        tags,
        why: opts.why.clone(),
        source: opts.source.clone(),
        who: opts.who.clone(),
        book: opts.book.clone(),
        chars: text.chars().count() as u64,
        ts: now_ts(),
        rest,
    };
    let mut all = rows;
    all.push(row);
    save_index(root, &all)?;
    if let Some(v) = q_vec {
        let _ = vec_put(root, &eid, &v);
    }
    // 正式入库了：这个号从「占用中」撤掉（它已经在索引里，照样不会被重用）
    let b: Vec<String> = busy_ids(root).into_iter().filter(|x| *x != eid).collect();
    save_busy(root, &b)?;
    Ok(eid)
}

/// 旧版 `style_add` 的简化入口（不算向量，保持原测试行为）。
pub fn add(
    root: &Path,
    text: &str,
    tags: &[String],
    why: &str,
    source: &str,
    who: &[String],
    book: &str,
) -> Result<String, String> {
    add_ex(
        root,
        text,
        tags,
        &AddOpts {
            why: why.into(),
            source: source.into(),
            who: who.to_vec(),
            book: book.into(),
            ..Default::default()
        },
    )
}

#[allow(clippy::too_many_arguments)]
pub(super) fn add_with_id(
    root: &Path,
    text: &str,
    tags: &[String],
    why: &str,
    source: &str,
    who: &[String],
    book: &str,
    preferred: Option<&str>,
) -> Result<String, String> {
    add_ex(
        root,
        text,
        tags,
        &AddOpts {
            why: why.into(),
            source: source.into(),
            who: who.to_vec(),
            book: book.into(),
            eid: preferred.map(|s| s.to_string()),
            ..Default::default()
        },
    )
}

/// 旧版 `style_row_book`：来源串「<绝对路径> 第 N～M 字（…）」把书的路径抠回来。
pub fn row_book(row: &Row) -> String {
    if !row.book.is_empty() {
        return row.book.clone();
    }
    let re = regex::Regex::new(r"^(.*?) 第 \d+～\d+ 字").unwrap();
    if let Some(c) = re.captures(&row.source) {
        let p = c[1].to_string();
        if Path::new(&p).is_file() {
            return abspath(Path::new(&p)).display().to_string();
        }
    }
    String::new()
}

/// 旧版 `style_ids_reserve`：先占住 n 个编号写进占用表。
pub fn ids_reserve(root: &Path, n: usize) -> Vec<String> {
    if n == 0 {
        return Vec::new();
    }
    let Ok(_g) = gate(root) else {
        return Vec::new();
    };
    let rows = index(root);
    let busy = busy_ids(root);
    let ids = next_ids(n, &rows, &busy);
    let mut all = busy;
    all.extend(ids.iter().cloned());
    let _ = save_busy(root, &all);
    ids
}

/// 旧版 `style_ids_release`：没用到的号退回。
pub fn ids_release(root: &Path, ids: &[String]) {
    release_ids(root, ids);
}

pub(super) fn fmt_stamp(ts: u64) -> String {
    // 旧版写 "YYYY-MM-DD HH:MM"；这里按本地时区换算太啰嗦（不引 chrono），就用 UTC＋标注
    crate::style::utc_minute(ts)
}

/// 把 unix 秒换成 "YYYY-MM-DD HH:MM（UTC）"。旧版是本地时间；差 8 小时只影响 md 头部的显示行，
/// 正文与检索都不受影响——回填格式时照这行切，所以格式固定即可。
pub fn utc_minute(ts: u64) -> String {
    let days = (ts / 86400) as i64;
    let rem = ts % 86400;
    let (y, m, d) = civil_from_days(days);
    format!(
        "{y:04}-{m:02}-{d:02} {:02}:{:02}（UTC）",
        rem / 3600,
        (rem % 3600) / 60
    )
}

pub(super) fn civil_from_days(z: i64) -> (i64, u32, u32) {
    // Howard Hinnant 的 days→civil 算法
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m as u32, d as u32)
}

/// 删一条。默认把条目 md 与它的向量文件挪进 `文笔库/回收站/<时间戳>/` 并写还原说明；
/// `hard=true` 时彻底删除并直接从索引移除（界面勾选「彻底删除」时使用）。
pub fn delete(root: &Path, eid: &str) -> Result<String, String> {
    delete_mode(root, eid, false)
}

pub fn delete_hard(root: &Path, eid: &str) -> Result<String, String> {
    delete_mode(root, eid, true)
}

pub(super) fn delete_mode(root: &Path, eid: &str, hard: bool) -> Result<String, String> {
    let _lock = gate(root)?;
    let rows = index(root);
    let Some(gone) = rows.iter().find(|r| r.id == eid).cloned() else {
        return Err(format!("没有 {eid} 这个条目"));
    };
    let keep: Vec<Row> = rows.into_iter().filter(|r| r.id != eid).collect();
    let entry = entries_dir(root).join(&gone.file);
    let vec = vec_dir(root).join(format!("{eid}.f32"));
    if hard {
        if entry.is_file() {
            std::fs::remove_file(&entry).map_err(|e| format!("彻底删条目失败：{e}"))?;
        }
        if vec.is_file() {
            std::fs::remove_file(&vec).map_err(|e| format!("彻底删向量失败：{e}"))?;
        }
        save_index(root, &keep)?;
        return Ok(format!("已彻底删除 {eid}（没进回收站）"));
    }
    let base = format!("{}-{}", stamp(), eid);
    let mut trash = root.join(SUB_TRASH).join(&base);
    let mut k = 2usize;
    while trash.exists() {
        trash = root.join(SUB_TRASH).join(format!("{base}-{k}"));
        k += 1;
    }
    std::fs::create_dir_all(&trash).map_err(|e| format!("建回收站失败：{e}"))?;
    let mut moved = Vec::new();
    if entry.is_file() {
        let dst = trash.join(&gone.file);
        std::fs::rename(&entry, &dst).map_err(|e| format!("挪条目进回收站失败：{e}"))?;
        moved.push(dst.display().to_string());
    }
    if vec.is_file() {
        let dst = trash.join(format!("{eid}.f32"));
        std::fs::rename(&vec, &dst).map_err(|e| format!("挪向量进回收站失败：{e}"))?;
        moved.push(dst.display().to_string());
    }
    let note = format!(
        "这是文笔库条目 {eid} 的回收站留底。\n\n原本的位置：\n{}\n\n\
        要恢复：把上面这些文件挪回原目录，再把下面这行加回 {}/index.json 的数组里。\n\n{}\n",
        moved.join("\n"),
        root.display(),
        serde_json::to_string(&gone).unwrap_or_default()
    );
    novel::write(&trash.join("还原说明.txt"), &note)?;
    save_index(root, &keep)?;
    Ok(format!("已删除 {eid}（条目已挪进 {}）", trash.display()))
}

// ---------------------------------------------------------------- 技法卡存储（CHG-009 T-001）
// 与 条目/向量 完全隔离：只读写 技法/<ckpt_key>.json，index.json 一行不动（REQ-004）。

/// 技法卡的一条章号证据（REQ-003）。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TechEvidence {
    pub no: u64,
    #[serde(default)]
    pub note: String,
}

/// 一张技法卡：手法类型 / 适用场景 / 埋设回收章号证据 / 描述（REQ-003）。
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TechCard {
    pub id: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub scene: String,
    #[serde(default)]
    pub evidence: Vec<TechEvidence>,
    #[serde(default)]
    pub desc: String,
}

/// 一本书的技法卡集合，文件头带 `kind:"技法卡"` 类型标识（REQ-004）。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechSet {
    #[serde(default)]
    pub book: String,
    #[serde(default)]
    pub key: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub ts: u64,
    #[serde(default = "tech_set_kind")]
    pub kind: String,
    #[serde(default)]
    pub cards: Vec<TechCard>,
}

fn tech_set_kind() -> String {
    "技法卡".to_string()
}

impl Default for TechSet {
    fn default() -> Self {
        TechSet {
            book: String::new(),
            key: String::new(),
            title: String::new(),
            ts: 0,
            kind: tech_set_kind(),
            cards: Vec::new(),
        }
    }
}

/// 旧版 `json.dumps(v, ensure_ascii=False, indent=1)` 的同款缩进（照 novel/n18.rs:151 口径）：
/// serde 先 pretty（2 空格），再把每行行首缩进减半，中文不转义。
fn tech_json_indent1(v: &Value) -> String {
    let s = serde_json::to_string_pretty(v).unwrap_or_else(|_| "{}".to_string());
    s.lines()
        .map(|ln| {
            let n = ln.len() - ln.trim_start_matches(' ').len();
            if n >= 2 {
                format!("{}{}", " ".repeat(n / 2), &ln[n..])
            } else {
                ln.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// 读一本书的技法卡集合；缺文件或坏 JSON 一律当空集合（老库零迁移，REQ-004）。
pub fn load_tech(root: &Path, key: &str) -> Option<TechSet> {
    let txt = std::fs::read_to_string(tech_path(root, key)).ok()?;
    serde_json::from_str::<TechSet>(&txt).ok()
}

/// 只要卡片列表的便捷口径：缺文件＝空集合。
pub fn tech_cards(root: &Path, key: &str) -> Vec<TechCard> {
    load_tech(root, key).map(|s| s.cards).unwrap_or_default()
}

/// 写技法卡集合（缩进 1、保留中文，口径同 save_index :49 的落盘面）。
pub fn save_tech(root: &Path, set: &TechSet) -> Result<(), String> {
    std::fs::create_dir_all(tech_dir(root))
        .map_err(|e| format!("建 {} 失败：{e}", tech_dir(root).display()))?;
    let v = serde_json::to_value(set).map_err(|e| format!("技法卡序列化失败：{e}"))?;
    novel::write(&tech_path(root, &set.key), &tech_json_indent1(&v))
}

/// 「重新提取技法」的留底：把旧技法文件挪进 `回收站/<时间戳>-<key>/` 并写还原说明
/// （口径同 delete_mode :626-673），返回回收站目录；原本没有文件则不动、返回 None。
pub fn trash_tech(root: &Path, key: &str) -> Result<Option<PathBuf>, String> {
    let src = tech_path(root, key);
    if !src.is_file() {
        return Ok(None);
    }
    let base = format!("{}-技法-{}", stamp(), key);
    let mut trash = root.join(SUB_TRASH).join(&base);
    let mut k = 2usize;
    while trash.exists() {
        trash = root.join(SUB_TRASH).join(format!("{base}-{k}"));
        k += 1;
    }
    std::fs::create_dir_all(&trash).map_err(|e| format!("建回收站失败：{e}"))?;
    let dst = trash.join(
        src.file_name()
            .unwrap_or(std::ffi::OsStr::new("技法卡.json")),
    );
    std::fs::rename(&src, &dst).map_err(|e| format!("挪技法卡进回收站失败：{e}"))?;
    let note = format!(
        "这是文笔库技法卡 {key} 的回收站留底。\n\n原本的位置：\n{}\n\n\
        要恢复：把上面这个文件挪回 {}/技法/ 即可（技法卡不在 index.json 里，不用改索引）。\n",
        dst.display(),
        root.display()
    );
    novel::write(&trash.join("还原说明.txt"), &note)?;
    Ok(Some(trash))
}

#[cfg(test)]
mod tech_io_tests {
    use super::*;

    fn tmpdir(tag: &str) -> PathBuf {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "sb-tech-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    fn sample(key: &str) -> TechSet {
        TechSet {
            book: "/tmp/测试书甲.txt".into(),
            key: key.into(),
            title: "测试书甲.txt".into(),
            ts: 1,
            kind: "技法卡".into(),
            cards: vec![TechCard {
                id: "tc1-1".into(),
                kind: "感官递进".into(),
                scene: "情绪铺垫".into(),
                evidence: vec![
                    TechEvidence {
                        no: 1,
                        note: "开场用听觉堆氛围".into(),
                    },
                    TechEvidence {
                        no: 3,
                        note: "高潮处回收同一声响".into(),
                    },
                ],
                desc: "从远到近叠感官，收在最短的一句上".into(),
            }],
        }
    }

    #[test]
    fn 技法卡落盘取盘保留中文且缩进一() {
        let root = tmpdir("roundtrip");
        let set = sample("abc123def456");
        save_tech(&root, &set).unwrap();
        let raw = std::fs::read_to_string(tech_path(&root, "abc123def456")).unwrap();
        assert!(raw.contains("技法卡"), "类型标识没落盘：{raw}");
        assert!(raw.contains("感官递进"), "中文被转义：{raw}");
        assert!(raw.contains("\n \"book\":"), "缩进不是 1 格：{raw}");
        let back = load_tech(&root, "abc123def456").unwrap();
        assert_eq!(back.kind, "技法卡");
        assert_eq!(back.cards.len(), 1);
        assert_eq!(back.cards[0].evidence[1].no, 3);
        assert_eq!(back.cards[0].desc, set.cards[0].desc);
        assert_eq!(tech_cards(&root, "abc123def456").len(), 1);
    }

    #[test]
    fn 缺文件和坏json都是空集合() {
        let root = tmpdir("missing");
        assert!(load_tech(&root, "nokey0000000").is_none());
        assert!(tech_cards(&root, "nokey0000000").is_empty());
        std::fs::create_dir_all(tech_dir(&root)).unwrap();
        std::fs::write(tech_path(&root, "badkey0000000"), "{坏档").unwrap();
        assert!(load_tech(&root, "badkey0000000").is_none());
        assert!(matches!(trash_tech(&root, "nokey0000000"), Ok(None)));
    }

    #[test]
    fn 重提留底进回收站并写还原说明() {
        let root = tmpdir("trash");
        save_tech(&root, &sample("k1k2k3k4k5k6")).unwrap();
        let dir = trash_tech(&root, "k1k2k3k4k5k6").unwrap().unwrap();
        assert!(!tech_path(&root, "k1k2k3k4k5k6").exists());
        assert!(dir.join("k1k2k3k4k5k6.json").is_file(), "{}", dir.display());
        let note = std::fs::read_to_string(dir.join("还原说明.txt")).unwrap();
        assert!(note.contains("技法卡 k1k2k3k4k5k6"), "{note}");
        assert!(note.contains("不用改索引"), "还原说明口径不对：{note}");
        // 再存再挪：同秒撞名要另开目录，不许覆盖留底
        save_tech(&root, &sample("k1k2k3k4k5k6")).unwrap();
        let dir2 = trash_tech(&root, "k1k2k3k4k5k6").unwrap().unwrap();
        assert_ne!(dir, dir2);
        assert!(dir2.join("k1k2k3k4k5k6.json").is_file());
        assert!(dir.join("k1k2k3k4k5k6.json").is_file(), "老留底被覆盖");
    }

    #[test]
    fn 技法目录不污染索引与条目读写() {
        let root = tmpdir("isolate");
        let r1 = Row {
            id: "e001".into(),
            file: "e001.md".into(),
            tags: vec!["测试类目".into(), "占位手法词".into()],
            why: "好".into(),
            source: "/tmp/测试书甲.txt 第 1～40 字".into(),
            book: "/tmp/测试书甲.txt".into(),
            chars: 40,
            ts: 1,
            ..Default::default()
        };
        save_index(&root, &[r1.clone()]).unwrap();
        let before = std::fs::read(index_path(&root)).unwrap();
        save_tech(&root, &sample("iso123456789")).unwrap();
        assert_eq!(
            std::fs::read(index_path(&root)).unwrap(),
            before,
            "index.json 被动过"
        );
        let rows = index(&root);
        assert_eq!(rows.len(), 1);
        assert_eq!(
            serde_json::to_string(&rows[0]).unwrap(),
            serde_json::to_string(&r1).unwrap(),
            "老库条目读行为变了"
        );
        // 条目侧删除照常，回收站留底不碰技法文件
        delete(&root, "e001").unwrap();
        assert!(index(&root).is_empty());
        assert!(
            tech_path(&root, "iso123456789").is_file(),
            "删条目不该动技法卡"
        );
    }
}
