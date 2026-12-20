//! style::harvest
use super::*;

// ---------------------------------------------------------------- 分块提取（旧版 style_harvest）

/// 旧版 `HARVEST_SYS_VER = sha1(HARVEST_SYS)[:12]`。必须按同一份 system 文本算，
/// 所以这里是运行期算出来的，而不是抄一个常量——抄错一个字节就和旧进度档对不上口径了。
pub fn sys_ver() -> String {
    sha1_hex(HARVEST_SYS.as_bytes())[..12].to_string()
}

pub(super) fn sha1_hex(data: &[u8]) -> String {
    let d = sha1(data);
    d.iter().map(|b| format!("{b:02x}")).collect()
}

pub(super) fn sha1(data: &[u8]) -> [u8; 20] {
    let mut h: [u32; 5] = [
        0x6745_2301,
        0xEFCD_AB89,
        0x98BA_DCFE,
        0x1032_5476,
        0xC3D2_E1F0,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    for chunk in msg.chunks_exact(64) {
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
        for (i, wi) in w.iter().enumerate() {
            let (f, k) = match i {
                0..=19 => ((b & c) | ((!b) & d), 0x5A82_7999),
                20..=39 => (b ^ c ^ d, 0x6ED9_EBA1),
                40..=59 => ((b & c) | (b & d) | (c & d), 0x8F1B_BCDC),
                _ => (b ^ c ^ d, 0xCA62_C1D6),
            };
            let t = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*wi);
            e = d;
            d = c;
            c = b.rotate_left(30);
            b = a;
            a = t;
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
    }
    let mut out = [0u8; 20];
    for (i, x) in h.iter().enumerate() {
        out[i * 4..i * 4 + 4].copy_from_slice(&x.to_be_bytes());
    }
    out
}

/// `os.path.abspath` 的等价物（只做词法规范化，不解析符号链接）。
pub(super) fn abspath(p: &Path) -> PathBuf {
    std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf())
}

/// 旧版 `style_ckpt_key`：进度档名只按文件路径算，不掺指令、大小、修改时间。
pub fn ckpt_key(path: &Path) -> String {
    sha1_hex(abspath(path).to_string_lossy().as_bytes())[..12].to_string()
}

/// 旧版 `_harvest_chunk_chars`：一块读多少字，由 ctx 封顶（1.5 token/汉字保守系数＋8000 余量）。
pub fn chunk_chars(ctx: u64) -> usize {
    let v = ((ctx as f64 - 8000.0) / 1.5) as i64;
    v.clamp(1200, 12000) as usize
}

/// 旧版 `HARVEST_SEP`：只按 换行／；;｜| 拆。顿号、逗号、斜杠故意不算——
/// 「心理与身体的反应」这种指令里天天用，拆错就是把一句话切两半。
pub fn split_aspects(aspect: &str) -> Vec<String> {
    aspect
        .split(|c| matches!(c, '\n' | '；' | ';' | '｜' | '|'))
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// 旧版 `harvest_out_tokens`：多问一类多要 4096，但不超过 ctx 余量（超了 llama-server 静默截断）。
pub fn out_tokens(ctx: u64, step: usize, n: usize) -> u64 {
    let want = 4096 * n.max(1) as u64;
    let room = (ctx as f64 - step as f64 * 1.5 - 512.0) as i64;
    (want as i64).min(room).max(1024) as u64
}

/// 旧版 `harvest_pick_aspect`：这一段落归到哪一类。整句照抄、只写序号、写半句都认；
/// 对不上就返回 None，由调用方记「没归类」——绝不能顺手塞进第一类。
pub fn pick_aspect(raw: &str, aspects: &[String]) -> (Option<usize>, bool) {
    let t = norm(raw);
    if t.is_empty() {
        return (None, false);
    }
    let ns: Vec<String> = aspects.iter().map(|a| norm(a)).collect();
    for (i, a) in ns.iter().enumerate() {
        if !a.is_empty() && *a == t {
            return (Some(i), true);
        }
    }
    for (i, a) in ns.iter().enumerate() {
        if !a.is_empty() && (t.contains(a.as_str()) || a.contains(&t)) {
            return (Some(i), false);
        }
    }
    if t.chars().count() <= 12 {
        if let Some(n) = first_number(&t) {
            if n >= 1 && n <= aspects.len() {
                return (Some(n - 1), false);
            }
        }
    }
    let (mut best, mut bi) = (0.0, None);
    for (i, a) in ns.iter().enumerate() {
        let s = jac(&bigrams(&t), &bigrams(a));
        if s > best {
            best = s;
            bi = Some(i);
        }
    }
    if best >= 0.34 {
        (bi, false)
    } else {
        (None, false)
    }
}

/// 取第一个 1～2 位数字（对应 `re.search(r"\d{1,2}", t)`，长串只取前两位）。
pub(super) fn first_number(t: &str) -> Option<usize> {
    let mut run = String::new();
    for c in t.chars() {
        if c.is_ascii_digit() {
            run.push(c);
            if run.len() == 2 {
                break;
            }
        } else if !run.is_empty() {
            break;
        }
    }
    run.parse().ok()
}

/// 旧版 `_json_array`：先去 markdown 围栏，再取 [ ... ]；解析失败就逐个 {...} 抢救。
/// 只收带非空 text 的对象——模型偶尔会塞一个纯说明对象进来。
pub fn json_items(text: &str) -> Vec<Value> {
    let t = text.replace("```json", "").replace("```", "");
    let t = t.trim();
    let Some(i) = t.find('[') else {
        return Vec::new();
    };
    let Some(j) = t.rfind(']') else {
        return Vec::new();
    };
    if j <= i {
        return Vec::new();
    }
    let body = &t[i..=j];
    let mut out: Vec<Value> = match serde_json::from_str::<Value>(body) {
        Ok(Value::Array(a)) => a,
        _ => {
            let mut salvaged = Vec::new();
            let mut pos = 0;
            while let Some(s) = body[pos..].find('{').map(|x| x + pos) {
                let Some(e) = body[s..].find('}').map(|x| x + s) else {
                    break;
                };
                if let Ok(v @ Value::Object(_)) = serde_json::from_str::<Value>(&body[s..=e]) {
                    salvaged.push(v);
                }
                pos = e + 1;
            }
            salvaged
        }
    };
    out.retain(|v| {
        v.get("text")
            .and_then(Value::as_str)
            .map(|s| !s.trim().is_empty())
            .unwrap_or(false)
    });
    out
}

/// 旧版 `HARVEST_MIN_CHARS`：和 `style_add` 的「太短不存」门槛保持一致。
pub const HARVEST_MIN_CHARS: usize = 30;
/// 旧版 `HARVEST_BLANK_STOP`：连续几块「交了但没法用」就停——是模型不对付，不是书里没内容。
pub const HARVEST_BLANK_STOP: usize = 5;

pub(super) fn flat_chars(s: &str) -> (Vec<char>, Vec<usize>) {
    let mut flat = Vec::new();
    let mut idx = Vec::new();
    for (i, c) in s.chars().enumerate() {
        if !c.is_whitespace() && c != '\u{200b}' {
            flat.push(c);
            idx.push(i);
        }
    }
    (flat, idx)
}

pub(super) fn find_sub(hay: &[char], needle: &[char]) -> Option<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return None;
    }
    (0..=hay.len() - needle.len()).find(|&i| hay[i..i + needle.len()] == *needle)
}

pub(super) fn chars_slice(pc: &[char], idx: &[usize], from: usize, len: usize) -> String {
    if len == 0 || from >= idx.len() {
        return String::new();
    }
    let s = idx[from];
    let e = idx[from + len - 1];
    pc[s..=e].iter().collect()
}

/// 旧版 `verbatim_find`（2 元组快捷入口；带 meta 的版本见 `verbatim_find_meta`）。
pub fn verbatim_find(piece: &str, cand: &str) -> (Option<String>, String) {
    let (a, b, _g) = verbatim_find_meta(piece, cand);
    (a, b)
}

/// 旧版 `re.split(r"…+|\.{3,}|⋯+|\*{3,}", cand)`：按省略号（含跳段标志）切开。
pub(super) fn split_ellipsis(s: &str) -> Vec<String> {
    let ch: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut i = 0;
    while i < ch.len() {
        let c = ch[i];
        let is_marks = c == '…' || c == '⋯';
        let is_dots = c == '.';
        let is_star = c == '*';
        if is_marks {
            let mut j = i;
            while j < ch.len() && ch[j] == c {
                j += 1;
            }
            out.push(std::mem::take(&mut cur));
            i = j;
            continue;
        }
        if is_dots || is_star {
            let mut j = i;
            while j < ch.len() && ch[j] == c {
                j += 1;
            }
            if j - i >= 3 {
                out.push(std::mem::take(&mut cur));
                i = j;
                continue;
            }
            cur.extend(&ch[i..j]);
            i = j;
            continue;
        }
        cur.push(c);
        i += 1;
    }
    out.push(cur);
    out
}

/// 旧版 `_blank_why`：一块交回 0 段到底是哪一种「0 段」。
/// 返回 None＝模型照实回 []（正常答案，不算毛病）。
pub fn blank_why(r: &novel::Chat) -> Option<String> {
    let t = r.text.trim();
    if r.finish == "length" {
        if r.reasoning_len > 0 {
            return Some(format!(
                "思考通道吐了 {} 字，{} token 预算被吃光，正文没写完",
                r.reasoning_len, r.tokens
            ));
        }
        return Some(format!("正文吐到 {} token 被截，JSON 数组没闭合", r.tokens));
    }
    if t.is_empty() {
        return Some(if r.reasoning_len > 0 {
            format!("正文一个字没有（思考通道 {} 字）", r.reasoning_len)
        } else {
            "正文一个字没有".into()
        });
    }
    let compact: String = t.chars().filter(|c| *c != ' ').collect();
    if compact == "[]" || compact == "[\"\"]" || compact == "空数组" {
        return None;
    }
    Some(format!(
        "答的不是 JSON 数组，开头是「{}」",
        t.chars().take(24).collect::<String>().replace('\n', " ")
    ))
}

/// 旧版的进度档。字段名逐条对齐，旧档里多出来的键用 `rest` 原样留住。
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HarvestState {
    #[serde(default)]
    pub offset: u64,
    #[serde(default)]
    pub ids: Vec<String>,
    #[serde(default)]
    pub chunks: u64,
    #[serde(default)]
    pub aspect: String,
    #[serde(default)]
    pub aspects: Vec<String>,
    #[serde(default)]
    pub chars: u64,
    #[serde(default)]
    pub sysver: String,
    #[serde(default)]
    pub bytes: u64,
    #[serde(default)]
    pub mtime: i64,
    #[serde(default)]
    pub per_aspect_totals: Map<String, Value>,
    #[serde(default)]
    pub gate_chars: u64,
    #[serde(default)]
    pub gate_rejected: u64,
    #[serde(default)]
    pub gate_blank: u64,
    #[serde(default)]
    pub gate_blocks: u64,
    #[serde(default)]
    pub ts: i64,
    #[serde(flatten)]
    pub rest: Map<String, Value>,
}

pub fn ckpt_path(root: &Path, key: &str) -> PathBuf {
    root.join(SUB_CKPT).join(format!("{key}.json"))
}

pub(super) fn read_ckpt(p: &Path) -> Option<HarvestState> {
    let raw = std::fs::read_to_string(p).ok()?;
    serde_json::from_str(&raw).ok()
}

/// 旧版 `_style_legacy_aspects`：旧档钥匙＝sha1(路径|指令|大小|修改时间)，指令没存进档。
/// 候选从队列记录的该书记录、以及库里来源含书名的条目的首个标签里凑。
pub(super) fn legacy_aspects(root: &Path, path: &Path) -> Vec<String> {
    let ap = abspath(path);
    let mut out: HashSet<String> = HashSet::new();
    for r in queue_load(root) {
        if !r.aspect.is_empty() && abspath(Path::new(&r.path)) == ap {
            out.insert(r.aspect.clone());
        }
    }
    let base = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    if !base.is_empty() {
        for row in index(root) {
            if row.source.contains(&base) {
                if let Some(t) = row.tags.first() {
                    out.insert(t.clone());
                }
            }
        }
    }
    let mut v: Vec<String> = out.into_iter().collect();
    v.sort();
    v
}

pub(super) fn file_size_mtime(path: &Path) -> (u64, i64) {
    let Ok(md) = std::fs::metadata(path) else {
        return (0, 0);
    };
    let mt = md
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    (md.len(), mt)
}

/// 旧版 `style_ckpt_load`：新键没有就认旧键（掺了指令和大小），认出来就照新键另存一份；
/// 旧档不删，出问题还能翻回去对。
pub fn ckpt_load(root: &Path, path: &Path, key: Option<&str>) -> HarvestState {
    let newp = ckpt_path(root, &ckpt_key(path));
    let mut cands = Vec::new();
    if let Some(k) = key {
        cands.push(ckpt_path(root, k));
    }
    cands.push(newp.clone());
    for cand in cands {
        if let Some(st) = read_ckpt(&cand) {
            if cand != newp {
                let _ = std::fs::create_dir_all(newp.parent().unwrap_or(root));
                if let Ok(js) = serde_json::to_string(&st) {
                    let _ = std::fs::write(&newp, js);
                }
            }
            return st;
        }
    }
    let (sz, mt) = file_size_mtime(path);
    let ap = abspath(path);
    for a in legacy_aspects(root, path) {
        let k = sha1_hex(format!("{}|{}|{}|{}", ap.to_string_lossy(), a, sz, mt).as_bytes())[..12]
            .to_string();
        let cand = ckpt_path(root, &k);
        if let Some(mut st) = read_ckpt(&cand) {
            if st.aspect.is_empty() {
                st.aspect = a;
            }
            let _ = std::fs::create_dir_all(newp.parent().unwrap_or(root));
            if let Ok(js) = serde_json::to_string(&st) {
                let _ = std::fs::write(&newp, js);
            }
            return st;
        }
    }
    HarvestState::default()
}

/// 旧版 `style_ckpt_save`：`ts` 用当前秒；整份重写（档很小）。
pub fn ckpt_save(root: &Path, path: &Path, state: &mut HarvestState) {
    state.ts = now_ts() as i64;
    let dir = root.join(SUB_CKPT);
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    if let Ok(js) = serde_json::to_string(state) {
        let _ = std::fs::write(dir.join(format!("{}.json", ckpt_key(path))), js);
    }
}

/// 先占 n 个编号写进 `.编号占用.json`（旧版 `style_ids_reserve`）：并行的两路不会抢到同一个号。
pub(super) fn reserve_ids(root: &Path, n: usize) -> Vec<String> {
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

/// 旧版 `style_ids_release`：这轮没用到的号退回，下一个线程还能用。
pub(super) fn release_ids(root: &Path, ids: &[String]) {
    if ids.is_empty() {
        return;
    }
    let Ok(_g) = gate(root) else { return };
    let keep: Vec<String> = busy_ids(root)
        .into_iter()
        .filter(|x| !ids.contains(x))
        .collect();
    let _ = save_busy(root, &keep);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HarvestOutcome {
    /// 摘到了（或本次有新增）
    Added,
    /// 整本读完一段没有——每块都照实回了 []，是「这本没有这种描写」，不是坏了
    NothingFound,
    /// 真失败：连不上模型、连续解析不出、缺文件缺指令、被逐字闸门全拒
    Failed,
}

pub struct HarvestReport {
    pub outcome: HarvestOutcome,
    pub message: String,
}

pub struct HarvestOpts<'a> {
    pub aspect: &'a str,
    pub chunk_chars: usize,
    pub max_entries: usize,
    pub resume: bool,
    pub vec: bool,
}

/// 提取前置的判据：这本书在**文笔库**还没有人物表、模型可用、原书文件在，才需要先建一份。
/// 每次实时按文件推导，不记「建过表」这类标志位；带 `scan.offset` 的半截表也算已有表（续扫归建表按钮）。
pub fn needs_cast_build(root: &Path, path: &Path, port: u16) -> bool {
    port > 0 && path.is_file() && crate::cast::load(root, path).is_none()
}

/// 前置要建的那张表落在哪——永远是 `<文笔库根>/.人物/`，不可能是任何书目录。
pub fn cast_build_target(root: &Path, path: &Path) -> PathBuf {
    crate::cast::cast_file(root, path)
}

/// 建表这段占总进度的前 15%（0.00→0.15）。
pub fn cast_phase_frac(f: f64) -> f64 {
    0.15 * f.clamp(0.0, 1.0)
}

/// 提取本体占后 85%（0.15→1.0）。本体内置最大上报值是 0.95，映射完仍不到 100%——保存没做完不许满格。
pub fn harvest_phase_frac(f: f64) -> f64 {
    0.15 + 0.85 * f.clamp(0.0, 1.0)
}

/// 提取本体上报的进度落到哪：跑过前置才平移进 0.15→1.0，没跑就原样透传（保持改动前逐点一致）。
pub fn body_frac(ran_cast_build: bool, f: f64) -> f64 {
    if ran_cast_build {
        harvest_phase_frac(f)
    } else {
        f
    }
}

fn panic_reason(e: &(dyn std::any::Any + Send)) -> String {
    if let Some(s) = e.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = e.downcast_ref::<String>() {
        s.clone()
    } else {
        "未知内部错误".to_string()
    }
}

/// 提取前先给文笔库建这本书自己那份人物表（人物/年龄/性别/关系）。root 一律是文笔库根，
/// 工坊那份在书目录里、由 `cast::workshop` 自己管，这一步既不读也不写它。
/// 建不成不拦提取：只把原因交回调用方拼进报告。
fn build_cast_first(
    root: &Path,
    path: &Path,
    port: u16,
    model: &str,
    ctx: u64,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let opts = crate::cast::CastScanOpts {
        chunk_chars: 0,
        resume: true,
        merge: true,
        genre: "",
        known: None,
    };
    let mut adapt = |stage: &str, f: f64| {
        progress(
            &format!("先给文笔库建这本书的人物表（人物/年龄/性别）：{stage}"),
            cast_phase_frac(f),
        )
    };
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::cast::cast_scan(root, path, port, model, ctx, &opts, &mut adapt, stop)
    })) {
        Ok((true, _, Some(cast))) => {
            let n = cast
                .get("people")
                .and_then(Value::as_array)
                .map_or(0, |a| a.len());
            let m = cast
                .get("edges")
                .and_then(Value::as_array)
                .map_or(0, |a| a.len());
            (true, format!("文笔库人物表：{n} 人 / {m} 条关系。\n"))
        }
        Ok((true, _, None)) => (
            true,
            "文笔库人物表已建好（这份表里没报人数）。\n".to_string(),
        ),
        Ok((false, msg, _)) => (
            false,
            format!("文笔库人物表没建成，降级照旧按标签给参考：{msg}\n"),
        ),
        Err(e) => (
            false,
            format!(
                "文笔库人物表内部异常，软件已自动容错继续提取：{}\n",
                panic_reason(&*e)
            ),
        ),
    }
}

/// 分块读一整本 txt，逐块摘出符合 aspect 的描写存进文笔库（旧版 `style_harvest`）。
/// 每块读完就落一次进度，中断了能接着读。
#[allow(clippy::too_many_arguments)]
pub fn harvest(
    root: &Path,
    path: &Path,
    opts: &HarvestOpts,
    port: u16,
    model: &str,
    ctx: u64,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> HarvestReport {
    let fail = |m: String| HarvestReport {
        outcome: HarvestOutcome::Failed,
        message: m,
    };
    if !path.is_file() {
        return fail(format!("找不到文件：{}", path.display()));
    }
    let (text, enc, truncated) = match novel::read_text_file(path, 40_000_000) {
        Ok(x) => x,
        Err(e) => return fail(e),
    };
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    if total < 200 {
        return fail(format!(
            "文件太短（{total} 字）或者编码不对（识别为 {enc}）"
        ));
    }
    let step = if opts.chunk_chars > 0 {
        opts.chunk_chars
    } else {
        chunk_chars(ctx)
    };
    let mut state = if opts.resume {
        ckpt_load(root, path, None)
    } else {
        HarvestState::default()
    };
    let prev = state.aspect.trim().to_string();
    let mut aspect = opts.aspect.trim().to_string();
    if aspect.is_empty() {
        aspect = prev.clone();
    }
    if aspect.is_empty() {
        if state.offset > 0 {
            return fail(format!(
                "这本书有上次的进度（读到第 {} 字，已摘 {} 段），但那份进度里没存指令——\
旧版把指令拌进了文件名，认不出原文。把上次那条指令再写一遍，就会从第 {} 字接着读，不会重读。",
                state.offset,
                state.ids.len(),
                state.offset
            ));
        }
        return fail("没有指令：这本也没存过上次的进度，必须写上想提取什么描写".into());
    }
    let aspects = split_aspects(&aspect);
    aspect = aspects.join("；");
    let multi = aspects.len() > 1;
    let mut off = state.offset as usize;
    let mut note = String::new();
    let sys_prev = state.sysver.trim().to_string();
    let reread_for_sys = sys_prev != sys_ver();
    let reset = |state: &mut HarvestState| {
        state.ids.clear();
        state.chunks = 0;
        state.per_aspect_totals.clear();
        state.gate_chars = 0;
        state.gate_rejected = 0;
        state.gate_blank = 0;
        state.gate_blocks = 0;
    };
    if !prev.is_empty() && aspect != prev {
        note = format!("换了新指令（上次是「{prev}」），整本从头重读");
        off = 0;
        reset(&mut state);
    } else if off > total {
        note = format!(
            "文件从 {} 字缩到 {} 字（被截断或整个换掉了），上次的位置已经越界，从头重读",
            state.chars, total
        );
        off = 0;
        reset(&mut state);
    } else if off > 0 && off >= total && !reread_for_sys {
        let base = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        return HarvestReport {
            outcome: HarvestOutcome::Added,
            message: format!(
                "《{base}》上次已经读到末尾（第 {off} 字），指令也一样，这次没有新内容可读｜累计摘过 {} 段",
                state.ids.len()
            ),
        };
    } else if off > 0 {
        let grew = total as i64 - state.chars as i64;
        note = format!(
            "从第 {off} 字接着读（之前已摘 {} 段）{}",
            state.ids.len(),
            if grew > 0 {
                format!("，文件新长了 {grew} 字，只读新增的部分")
            } else {
                String::new()
            }
        );
    }
    if reread_for_sys {
        off = 0;
        reset(&mut state);
        note = format!(
            "提取口径换了（上次 {} → 这次 {}）：上次交回来的白卷是旧说法读出来的，不作数，这次整本从头重读",
            if sys_prev.is_empty() {
                "没有记口径号（这个档子是加口径号之前跑的）"
            } else {
                sys_prev.as_str()
            },
            sys_ver()
        );
    }
    let tag_seeds: Vec<String> = aspects
        .iter()
        .map(|a| {
            let t = split_tags(std::slice::from_ref(a));
            t.first().cloned().unwrap_or_else(|| "文笔参考".to_string())
        })
        .collect();
    let tag_seed = tag_seeds[0].clone();
    let long_aspects: Vec<String> = aspects
        .iter()
        .filter(|a| a.chars().count() > 16)
        .cloned()
        .collect();
    let mut dup_seeds: Vec<String> = {
        let mut seen = HashSet::new();
        let mut dup = HashSet::new();
        for s in &tag_seeds {
            if !seen.insert(s.clone()) {
                dup.insert(s.clone());
            }
        }
        dup.into_iter().collect()
    };
    dup_seeds.sort();
    state.aspect = aspect.clone();
    state.aspects = aspects.clone();
    state.offset = off as u64;
    state.chars = total as u64;
    state.sysver = sys_ver();
    let (bytes, mtime) = file_size_mtime(path);
    state.bytes = bytes;
    state.mtime = mtime;
    let off0 = off;
    let base = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let book = abspath(path).to_string_lossy().into_owned();

    let mut added: Vec<String> = Vec::new();
    let mut skipped = 0usize;
    let mut bad = 0usize;
    let mut rejected = 0usize;
    let mut salvaged = 0usize;
    let mut rej_notes: Vec<String> = Vec::new();
    let mut checked_chars = 0usize;
    let mut raw_chars = 0usize;
    let mut kept_chars = 0usize;
    let mut cut_chars = 0usize;
    let mut blank = 0usize;
    let mut offered = 0usize;
    let mut blank_why_count: HashMap<String, usize> = HashMap::new();
    let mut consec_bad = 0usize;
    let mut bare_blank = 0usize;
    let mut per_aspect = vec![0usize; aspects.len()];
    let mut unclassified: Vec<String> = Vec::new();
    let mut inferred = 0usize;
    let mut pa_totals: HashMap<String, u64> = state
        .per_aspect_totals
        .iter()
        .filter_map(|(k, v)| v.as_u64().map(|n| (k.clone(), n)))
        .collect();
    let base_checked = state.gate_chars as usize;
    let base_rejected = state.gate_rejected as usize;
    let base_blank = state.gate_blank as usize;
    let base_blocks = state.gate_blocks as usize;
    let mut vec_missed: Vec<String> = Vec::new();

    let mut ran_cast_build = false;
    let cast_note = if needs_cast_build(root, path, port) {
        ran_cast_build = true;
        let (ok, note) = build_cast_first(root, path, port, model, ctx, progress, stop);
        if stop() {
            return fail(format!(
                "已中断：{note}提取一步还没开始，这次一段都没摘。{}",
                if ok {
                    "文笔库人物表已建好，下次选同一个文件会直接开始提取"
                } else {
                    "表没建成，下次选同一个文件会先接着扫表"
                }
            ));
        }
        note
    } else {
        String::new()
    };
    let mut prog = |stage: &str, f: f64| progress(stage, body_frac(ran_cast_build, f));

    prog(
        &format!(
            "开始提取《{base}》：全书 {total} 字（编码 {enc}），每块 {step} 字，指令「{aspect}」{}{}",
            if multi {
                format!("，这趟问 {} 类：{}", aspects.len(), aspects.join(" / "))
            } else {
                String::new()
            },
            if note.is_empty() {
                String::new()
            } else {
                format!("，{note}")
            }
        ),
        0.0,
    );

    while off < total {
        if stop() {
            state.offset = off as u64;
            ckpt_save(root, path, &mut state);
            return fail(format!(
                "已中断：读到第 {off}/{total} 字，摘到 {} 段。进度已存，下次选同一个文件会从这里接着读",
                added.len()
            ));
        }
        let end = chunk_end(&chars, off, step);
        let piece: String = chars[off.saturating_sub(300)..end].iter().collect();
        state.chunks += 1;
        let blk_t0 = std::time::Instant::now();
        prog(
            &format!(
                "正在读 {base}（{enc}）第 {off}～{end} 字 / 共 {total} 字，这次已摘 {} 段{}…",
                added.len(),
                if off0 > 0 { "，断点接着读" } else { "" }
            ),
            0.05 + 0.9 * (end - off0) as f64 / (total - off0).max(1) as f64,
        );
        let prompt = if multi {
            let lst: Vec<String> = aspects
                .iter()
                .enumerate()
                .map(|(i, a)| format!("  {}. {a}", i + 1))
                .collect();
            let task = format!(
                "任务：只从下面这一块里，摘录符合下面**任何一条**的描写段落，每段都要标清它属于下面哪一条：\n{}\n\n",
                lst.join("\n")
            );
            let quota = format!(
                "3. 每条最多摘 4 段（这一整块总共不超过 {} 段），只挑最出色的；这一块里没有符合的就输出 []。\n",
                4 * aspects.len()
            );
            let fmt = "5. 只输出 JSON 数组，格式：[{\"text\":\"原文段落\",\"aspect\":\"它属于上面哪一条（整条照抄，不要自己改写）\",\"tags\":[\"标签1\",\"标签2\"],\"why\":\"这段好在哪，不超过40字\"}]\n";
            let opts_s: Vec<String> = aspects.iter().map(|a| format!("「{a}」")).collect();
            let rule6 = format!(
                "6. tags 给 2～4 个中文短标签，第一个必须原样是它所属那一条的整句（可选：{}）；后面的标签说明它的手法（例如视角、节奏、感官、反差）。\n\n",
                opts_s.join("、")
            );
            assemble_prompt(off, end, total, &piece, &task, &quota, fmt, &rule6)
        } else {
            let task = format!("任务：只从下面这一块里，摘录符合【{aspect}】的描写段落。\n\n");
            let quota = "3. 最多摘 4 段，只挑最出色的；这一块里没有符合的就输出 []。\n";
            let fmt = "5. 只输出 JSON 数组，格式：[{\"text\":\"原文段落\",\"tags\":[\"标签1\",\"标签2\"],\"why\":\"这段好在哪，不超过40字\"}]\n";
            let rule6 = format!(
                "6. tags 给 2～4 个中文短标签，第一个必须以「{tag_seed}」开头，后面的标签说明它的手法（例如视角、节奏、感官、反差）。\n\n"
            );
            assemble_prompt(off, end, total, &piece, &task, quota, fmt, &rule6)
        };
        let r = match novel::chat(
            port,
            &prompt,
            HARVEST_SYS,
            out_tokens(ctx, step, aspects.len()),
            0.2,
            model,
        ) {
            Ok(x) => x,
            Err(exc) => {
                bad += 1;
                if bad >= 3 {
                    state.offset = off as u64;
                    ckpt_save(root, path, &mut state);
                    return fail(format!("连续 3 块提取失败（{exc}），进度已存到第 {off} 字"));
                }
                off = end;
                continue;
            }
        };
        bad = 0;
        let blk_start = off;
        let n_before = added.len();
        let blk_rej0 = rejected;
        let blk_per0 = per_aspect.clone();
        let blk_unc0 = unclassified.len();
        let got = json_items(&r.text);
        let room = opts.max_entries.saturating_sub(added.len());
        let items: Vec<Value> = got.into_iter().take(room).collect();
        let blk_items = items.len();
        if items.is_empty() {
            blank += 1;
            match blank_why(&r) {
                None => {
                    consec_bad = 0;
                    bare_blank += 1;
                }
                Some(w) => {
                    consec_bad += 1;
                    *blank_why_count.entry(w).or_insert(0) += 1;
                }
            }
        } else {
            consec_bad = 0;
        }
        offered += items.len();
        let held = reserve_ids(root, items.len());
        let mut used: Vec<String> = Vec::new();
        for (item, eid) in items.iter().zip(held.iter()) {
            let cand = item
                .get("text")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            raw_chars += norm_chars(cand);
            let (keep, sal) = verbatim_find(&piece, cand);
            let Some(keep) = keep else {
                rejected += 1;
                rej_notes.push(format!("{eid}：{sal}"));
                continue;
            };
            kept_chars += norm_chars(&keep);
            if !sal.is_empty() {
                salvaged += 1;
                cut_chars += norm_chars(cand).saturating_sub(norm_chars(&keep));
            }
            let own = tags_value(item.get("tags").or_else(|| item.get("aspect")));
            let mut ai: Option<usize> = None;
            let mut exact = true;
            if multi {
                let raw_aspect = item.get("aspect").and_then(Value::as_str).unwrap_or("");
                let (a, e) = pick_aspect(raw_aspect, &aspects);
                ai = a;
                exact = e;
                if ai.is_none() {
                    if let Some(first) = own.first() {
                        let (a2, e2) = pick_aspect(first, &aspects);
                        ai = a2;
                        exact = e2;
                    }
                }
            }
            let tags: Vec<String>;
            if multi && ai.is_none() {
                let show = item
                    .get("aspect")
                    .and_then(Value::as_str)
                    .unwrap_or("（模型没写归属）")
                    .chars()
                    .take(20)
                    .collect::<String>();
                unclassified.push(format!("{eid}：归属「{show}」"));
                if let Some(first) = own.first() {
                    let mut t = vec![
                        format!("没归类·{first}")
                            .chars()
                            .take(16)
                            .collect::<String>(),
                    ];
                    t.extend(own.iter().skip(1).cloned());
                    tags = t;
                } else {
                    tags = vec!["没归类".to_string()];
                }
            } else {
                let seed = if multi {
                    tag_seeds[ai.unwrap()].clone()
                } else {
                    tag_seed.clone()
                };
                if multi && !exact {
                    inferred += 1;
                }
                let mut t = if own.is_empty() {
                    vec![seed.clone()]
                } else {
                    own.clone()
                };
                if multi {
                    if t[0] != seed {
                        let mut nt = vec![seed.clone()];
                        nt.extend(t.iter().filter(|x| **x != seed).take(3).cloned());
                        t = nt;
                    }
                } else if !t[0].contains(&seed) {
                    let s: String = format!("{seed}·{}", t[0]).chars().take(16).collect();
                    t[0] = s;
                }
                tags = t;
            }
            let mut src = format!("{} 第 {}～{} 字", path.display(), blk_start, end);
            if !sal.is_empty() {
                src.push_str(&format!("（{sal}）"));
            }
            let why = item.get("why").and_then(Value::as_str).unwrap_or("");
            match add_with_id(root, &keep, &tags, why, &src, &[], &book, Some(eid)) {
                Ok(res) => {
                    if opts.vec {
                        match embed(&vec_head(&tags, why, &keep)) {
                            Some(v) => {
                                let _ = vec_put(root, &res, &v);
                            }
                            None => vec_missed.push(res.clone()),
                        }
                    }
                    used.push(eid.clone());
                    added.push(res.clone());
                    state.ids.push(res);
                    if multi && ai.is_some() {
                        per_aspect[ai.unwrap()] += 1;
                    }
                }
                Err(_) => skipped += 1,
            }
        }
        let unused: Vec<String> = held.iter().filter(|x| !used.contains(x)).cloned().collect();
        release_ids(root, &unused);
        if multi {
            for i in 0..aspects.len() {
                if per_aspect[i] > blk_per0[i] {
                    *pa_totals.entry(aspects[i].clone()).or_insert(0) +=
                        (per_aspect[i] - blk_per0[i]) as u64;
                }
            }
            if unclassified.len() > blk_unc0 {
                *pa_totals.entry("〔没归类〕".to_string()).or_insert(0) +=
                    (unclassified.len() - blk_unc0) as u64;
            }
            state.per_aspect_totals = pa_totals
                .iter()
                .map(|(k, v)| (k.clone(), Value::from(*v)))
                .collect();
        }
        off = end;
        state.offset = off as u64;
        checked_chars += end - blk_start;
        ckpt_save(root, path, &mut state);
        prog(
            &format!(
                "块 {}（{base} 第 {blk_start}～{end} 字，{:.0} 秒）：新存 {} 段{}｜这块交回 {blk_items} 段，\
逐字没过 {} 段｜本文件累计 {} 段｜重复跳过 {skipped} 段｜逐字校验没过累计 {rejected} 段{}｜进度已存到第 {off} 字",
                state.chunks,
                blk_t0.elapsed().as_secs_f64(),
                added.len() - n_before,
                if added.len() > n_before {
                    format!("（{}）", added[n_before..].join("、"))
                } else {
                    String::new()
                },
                rejected - blk_rej0,
                added.len(),
                if rej_notes.is_empty() {
                    String::new()
                } else {
                    format!(
                        "｜{}",
                        rej_notes[rej_notes.len().saturating_sub(2)..].join("；")
                    )
                }
            ),
            0.05 + 0.9 * (end - off0) as f64 / (total - off0).max(1) as f64,
        );
        if consec_bad >= HARVEST_BLANK_STOP {
            state.offset = off as u64;
            ckpt_save(root, path, &mut state);
            let mut ws: Vec<(String, usize)> = blank_why_count
                .iter()
                .map(|(k, v)| (k.clone(), *v))
                .collect();
            ws.sort_by_key(|x| std::cmp::Reverse(x.1));
            let top = ws
                .iter()
                .take(2)
                .map(|(k, v)| format!("{k}（{v} 块）"))
                .collect::<Vec<_>>()
                .join("；");
            return fail(format!(
                "《{base}》连续 {consec_bad} 块交回 0 段，已停下（进度存到第 {off} 字，再跑会从这儿继续）。\
这个模型这几块压根没给出能解析的东西：{top}。换更强的模型跑提取，或把每块字数调小——不是 ctx 不够。"
            ));
        }
        if added.len() >= opts.max_entries {
            break;
        }
    }
    state.gate_chars = (base_checked + checked_chars) as u64;
    state.gate_rejected = (base_rejected + rejected) as u64;
    state.gate_blank = (base_blank + blank) as u64;
    state.gate_blocks = state.chunks;
    state.offset = off as u64;
    ckpt_save(root, path, &mut state);

    let n_now = added.len();
    let mut msg = if off < total {
        format!(
            "《{base}》摘够 {} 段提前收工：读到第 {off}/{total} 字，这次新存 {n_now} 段，累计 {} 段，\
重复跳过 {skipped} 段，逐字校验没过 {rejected} 段。进度已存，下次选同一个文件会接着读剩下的 {} 字",
            opts.max_entries,
            state.ids.len(),
            total - off
        )
    } else {
        let cls = if multi {
            format!(
                "分类：{}",
                (0..aspects.len())
                    .filter(|&i| per_aspect[i] > 0)
                    .map(|i| format!("{} {} 段", tag_seeds[i], per_aspect[i]))
                    .collect::<Vec<_>>()
                    .join("、")
            )
        } else {
            format!("标签：{tag_seed}")
        };
        format!(
            "《{base}》读完：{total} 字（编码 {enc}），分 {} 块，这次新存 {n_now} 段，累计 {} 段，\
重复跳过 {skipped} 段，逐字校验没过 {rejected} 段{}。{cls}",
            state.chunks,
            state.ids.len(),
            if salvaged > 0 {
                format!("（跳段或改写、只逐字救回的 {salvaged} 段）")
            } else {
                String::new()
            }
        )
    };
    if !cast_note.is_empty() {
        msg = format!("{cast_note}{msg}");
    }
    let blocks_run = (state.chunks as usize).saturating_sub(base_blocks).max(1);
    let yield_pct = 100.0 * kept_chars as f64 / raw_chars.max(1) as f64;
    let rej_pct = 100.0 * rejected as f64 / offered.max(1) as f64;
    let blank_pct = 100.0 * (base_blank + blank) as f64 / (state.chunks as usize).max(1) as f64;
    msg.push_str(&format!(
        "\n闸门账（这次）：读 {blocks_run} 块 / {checked_chars} 字，模型交回 {offered} 段共 {raw_chars} 字 → \
逐字对得上存下 {kept_chars} 字（{yield_pct:.0}%），整段不是原话拒掉 {rejected} 段（{rej_pct:.0}%），\
跳段或改写、只截原话那一截 {salvaged} 段（掐掉 {cut_chars} 字），交白卷 {blank}/{blocks_run} 块\
\n整本累计：读了 {} 字，拒过 {} 段，白卷 {}/{} 块（{blank_pct:.0}%）",
        state.gate_chars, state.gate_rejected, state.gate_blank, state.chunks
    ));
    if !blank_why_count.is_empty() {
        let mut ws: Vec<(String, usize)> = blank_why_count
            .iter()
            .map(|(k, v)| (k.clone(), *v))
            .collect();
        ws.sort_by_key(|x| std::cmp::Reverse(x.1));
        msg.push_str(&format!(
            "\n白卷原因：{}",
            ws.iter()
                .take(3)
                .map(|(k, v)| format!("{k}（{v} 块）"))
                .collect::<Vec<_>>()
                .join("；")
        ));
    }
    if n_now > 0 {
        if cast_note.starts_with("文笔库人物表：") || crate::cast::load(root, path).is_some()
        {
            msg.push_str(&format!(
                "\n人物表：文笔库这份有表了，这次存的 {n_now} 段仍先按标签存（在场人物要等「补 who」\
那一步照表逐字对）；按身份或关系筛就能用这张表。"
            ));
        } else {
            msg.push_str(&format!(
                "\n人物表：这本书在文笔库还没表（建不了表、也 grep 不出谁在场），这次存的 {n_now} 段全按\
「认不出谁在场」存——按身份或关系筛的时候它们不参与（不是当成符合）。"
            ));
        }
    }
    if multi && n_now > 0 {
        let zero: Vec<String> = (0..aspects.len())
            .filter(|&i| pa_totals.get(&aspects[i]).copied().unwrap_or(0) == 0)
            .map(|i| tag_seeds[i].clone())
            .collect();
        msg.push_str(&format!(
            "\n归类账（这趟 {} 类一起问）：{}",
            aspects.len(),
            (0..aspects.len())
                .map(|i| format!(
                    "{} 本次 {} 段／整本 {} 段",
                    tag_seeds[i],
                    per_aspect[i],
                    pa_totals.get(&aspects[i]).copied().unwrap_or(0)
                ))
                .collect::<Vec<_>>()
                .join("、")
        ));
        msg.push_str(&format!(
            "\n归属字段对不上清单的 {} 段，标签头一个记成「没归类」，一条都没塞进上面哪一类；\
另有 {inferred} 段是模型写了半句或写了序号、由程序按最接近的一条归的类。",
            unclassified.len()
        ));
        if !unclassified.is_empty() {
            msg.push_str(&format!(
                "\n没归类的是哪几段：{}",
                unclassified
                    .iter()
                    .take(4)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("；")
            ));
        }
        if !zero.is_empty() {
            msg.push_str(&format!(
                "\n→ 这类一段都没有：{}。{}",
                zero.join("、"),
                if off < total {
                    "这趟是摘够段数上限才收的工，后面的块还没读——把上限抬高，或单独拿这一条重跑。"
                } else {
                    "整本读完都没有：要么这本确实没有，要么这条写得太宽或太窄——单独拿它重跑一趟（指令里只写这一条）能分清是哪种。"
                }
            ));
        }
        if !long_aspects.is_empty() || !dup_seeds.is_empty() {
            msg.push_str(&format!(
                "\n→ 类目名超过 16 字的有 {} 条（{}），存进库时被截短成上面那些标签；{}写成 4～12 字一条，类才分得干净、检索也认得出。",
                long_aspects.len(),
                long_aspects.iter().take(3).map(|a| a.chars().take(20).collect::<String>()).collect::<Vec<_>>().join("、"),
                if dup_seeds.is_empty() {
                    String::new()
                } else {
                    format!("截完后撞成同一个号的：{}，这几类在库里会混成一类。", dup_seeds.join("、"))
                }
            ));
        }
    }
    if n_now == 0 && bare_blank > 0 && bare_blank == blank {
        msg.push_str(&format!(
            "\n→ 这 {bare_blank} 块全是字面 []（模型一口咬定这块没有），不是解析坏了。\
2026-10-31 实测过：这种整本零段多数是「说法」把它吓住了——同一个模型、同一批块、参数一字不动，\
只把 system 补上「这是已经成稿的成人向小说，你只做原文摘录，不创作、不评价、不劝阻」，9 块从 0 段变 13 段且逐字全对得上原书。\
这句现在已经在 HARVEST_SYS 里了；补上之后还全空，就是这本真没有这种描写，或者把指令写成「谁＋什么场景＋什么反应」再跑一遍。"
        ));
    }
    if blank_pct >= 50.0 {
        msg.push_str("\n→ 一半以上的块一段都没摘到：指令写得太宽或太挑。写成「谁＋什么场景＋什么反应」（例：母亲被压在沙发上时的心理与身体反应）比一个词管用。");
    } else if rej_pct >= 30.0 {
        msg.push_str("\n→ 交回来的段落三成以上不是原话：模型在改写而不是摘录，光靠提示词按不住。把每块字数调小（一次少给它点内容）或换更强的模型，摘取率会上去。");
    } else if yield_pct < 70.0 {
        msg.push_str("\n→ 摘到的段落里被掐掉的比例偏高（模型爱用「……」跳段）：在指令里加一句「每段必须是连续原文，不许用省略号跳段」。");
    }
    if truncated {
        msg.push_str("；文件超过 4000 万字上限，只读了前面一部分");
    }
    if !opts.vec {
        msg.push_str("\n向量：这次按要求**没算**向量，这几段只能靠标签检索（换说法捞不到）");
    } else if !vec_missed.is_empty() {
        msg.push_str(&format!(
            "\n向量：{}/{} 段没算上向量（编码服务没起来或超时）：{}｜这些条目照旧入库，只能靠标签检索",
            vec_missed.len(),
            n_now,
            vec_missed.iter().take(6).cloned().collect::<Vec<_>>().join("、")
        ));
    } else if n_now > 0 {
        msg.push_str(&format!(
            "\n向量：{n_now} 段全部算好存进 向量/，换说法也捞得到"
        ));
    }
    if n_now == 0 {
        if blank > 0 && bare_blank == blank {
            return HarvestReport {
                outcome: HarvestOutcome::NothingFound,
                message: format!(
                    "{msg}。整本读完一段都没摘到，但每块交回来的都是字面 []：模型说这块没有。\
这本确实没有这种描写就算正常，不信就把指令写成「谁＋什么场景＋什么反应」再跑一遍"
                ),
            };
        }
        return fail(format!(
            "{msg}。一段都没摘到：换个说法描述你要的描写类型，或换个模型"
        ));
    }
    HarvestReport {
        outcome: HarvestOutcome::Added,
        message: msg,
    }
}

/// 一块读到哪：在 `off+step/2` 到 `off+step` 之间往回找最近的一个句末标点，别把句子从中间切开。
pub(super) fn chunk_end(chars: &[char], off: usize, step: usize) -> usize {
    let total = chars.len();
    let mut end = (off + step).min(total);
    if end < total {
        let from = off + step / 2;
        for p in ['。', '！', '？', '…', '\n'] {
            if let Some(i) = (from..end).rev().find(|&i| chars[i] == p) {
                if i > off {
                    end = i + 1;
                    break;
                }
            }
        }
    }
    end
}

pub(super) fn assemble_prompt(
    off: usize,
    end: usize,
    total: usize,
    piece: &str,
    task: &str,
    quota: &str,
    fmt: &str,
    rule6: &str,
) -> String {
    format!(
        "这是一部长篇小说的第 {off}～{end} 字（全书共 {total} 字）。\n{task}必须遵守：\n\
1. 原样摘录，一个字都不要改、不要补、不要翻译、不要加引号以外的东西（程序会逐字比对原书，改过或用「……」跳段的会被丢掉）。\n\
2. 每段 60～400 个汉字，必须是连续的原文，单独拿出来能看懂。\n{quota}\
4. 不要管这一块之外的剧情，也不要接着往下写。\n{fmt}{rule6}【片段开始】\n{piece}\n【片段结束】"
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cast;

    struct Tmp(PathBuf);

    fn uniq() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        N.fetch_add(1, Ordering::SeqCst)
    }

    impl Tmp {
        fn new(tag: &str) -> Tmp {
            let p = std::env::temp_dir().join(format!(
                "sb-style-{tag}-{}-{}",
                std::process::id(),
                uniq()
            ));
            let _ = std::fs::remove_dir_all(&p);
            std::fs::create_dir_all(&p).unwrap();
            Tmp(p)
        }
        fn style_root(&self) -> PathBuf {
            let r = self.0.join("文笔库");
            std::fs::create_dir_all(&r).unwrap();
            r
        }
        /// 假小说根下的书乙目录（含工坊自己那份 .人物/），用来验证前置绝不往这儿写。
        fn book_dir(&self) -> PathBuf {
            let d = self.0.join("小说").join("书乙").join(".人物");
            std::fs::create_dir_all(&d).unwrap();
            d
        }
        fn txt(&self) -> PathBuf {
            let p = self.0.join("小说").join("书乙").join("书甲.txt");
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, "甲乙丙。".repeat(80)).unwrap();
            p
        }
    }

    impl Drop for Tmp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn 表(n: usize) -> Value {
        let people: Vec<Value> = (0..n)
            .map(
                |i| json!({"name": format!("人{}", i + 1), "age": format!("{i}岁"), "sex": "不明"}),
            )
            .collect();
        json!({"people": people, "edges": [{"a": "人1", "b": "人2", "rel": "相识"}]})
    }

    #[test]
    fn 文笔库没表且模型可用时提取前置要建表() {
        let t = Tmp::new("need1");
        let (root, txt) = (t.style_root(), t.txt());
        assert!(
            !cast::cast_file(&root, &txt).exists(),
            "起点必须是无表：{}",
            cast::cast_file(&root, &txt).display()
        );
        assert!(needs_cast_build(&root, &txt, 8083));
    }

    #[test]
    fn 已有表或只扫过一半的表都不再建表() {
        let t = Tmp::new("need2");
        let (root, txt) = (t.style_root(), t.txt());
        cast::save(&root, &txt, &表(2)).unwrap();
        assert!(!needs_cast_build(&root, &txt, 8083), "已有表就不该重扫");
        let (bytes, mtime) = file_size_mtime(&cast::cast_file(&root, &txt));
        assert!(!needs_cast_build(&root, &txt, 8083), "判据本身不许动表");
        let (bytes2, mtime2) = file_size_mtime(&cast::cast_file(&root, &txt));
        assert_eq!((bytes, mtime), (bytes2, mtime2), "判据是纯读的");

        let t2 = Tmp::new("need3");
        let (root2, txt2) = (t2.style_root(), t2.txt());
        let mut partial = 表(1);
        partial["scan"] = json!({"offset": 1234, "done": false});
        cast::save(&root2, &txt2, &partial).unwrap();
        assert!(
            !needs_cast_build(&root2, &txt2, 8083),
            "半截表也算已有表，续扫归建表按钮"
        );
    }

    #[test]
    fn 没有模型服务时前置不建表() {
        let t = Tmp::new("need4");
        let (root, txt) = (t.style_root(), t.txt());
        assert!(!needs_cast_build(&root, &txt, 0));
        assert!(
            !cast::cast_dir(&root).exists()
                || std::fs::read_dir(cast::cast_dir(&root)).unwrap().count() == 0,
            "port==0 时连表目录都不该被建出来"
        );
    }

    #[test]
    fn 原书文件不在时前置不建表() {
        let t = Tmp::new("need5");
        let root = t.style_root();
        let gone = t.0.join("小说").join("书乙").join("没了.txt");
        assert!(!gone.is_file());
        assert!(!needs_cast_build(&root, &gone, 8083));
    }

    #[test]
    fn 建表目标只落文笔库根不在任何书目录() {
        let t = Tmp::new("target");
        let (root, txt) = (t.style_root(), t.txt());
        let books = t.book_dir();
        std::fs::write(books.join("工坊那份.json"), "{\"people\":[]}").unwrap();
        let target = cast_build_target(&root, &txt);
        assert_eq!(target, cast::cast_file(&root, &txt));
        assert!(
            target.starts_with(cast::cast_dir(&root)),
            "目标应在文笔库 .人物/ 下：{}",
            target.display()
        );
        assert_eq!(
            target.parent().unwrap(),
            cast::cast_dir(&root),
            "父目录必须就是文笔库 .人物/"
        );
        assert!(
            !target.starts_with(t.0.join("小说")),
            "绝不许落在书目录里：{}",
            target.display()
        );
        assert_ne!(target, books.join("工坊那份.json"));
    }

    #[test]
    fn 往文笔库建表后书目录那份字节不变() {
        let t = Tmp::new("isolate");
        let (root, txt) = (t.style_root(), t.txt());
        let books = t.book_dir();
        let ws = books.join("工坊那份.json");
        std::fs::write(&ws, "{\"people\":[{\"name\":\"工坊甲\"}]}").unwrap();
        let (b0, m0) = file_size_mtime(&ws);
        cast::save(&root, &txt, &表(3)).unwrap();
        let (b1, m1) = file_size_mtime(&ws);
        assert_eq!(
            (b0, m0),
            (b1, m1),
            "文笔库建表不许碰书目录那份（字节与 mtime 都不变）"
        );
        assert!(cast::load(&root, &txt).is_some(), "文笔库那份应已落盘");
        assert!(!cast_build_target(&root, &txt).starts_with(&books));
    }

    #[test]
    fn 建表段进度映射到前百分之十五() {
        assert_eq!(cast_phase_frac(0.0), 0.0);
        assert!((cast_phase_frac(1.0) - 0.15).abs() < 1e-9);
        assert!((cast_phase_frac(0.5) - 0.075).abs() < 1e-9);
        assert_eq!(cast_phase_frac(-0.4), 0.0, "越界值要夹住");
        assert_eq!(cast_phase_frac(3.0), 0.15, "越界值要夹住");
        let mut last = -1.0;
        for i in 0..=20 {
            let v = cast_phase_frac(i as f64 / 20.0);
            assert!(v >= last, "建表段进度必须单调不减");
            assert!(v <= 0.15 + 1e-9);
            last = v;
        }
    }

    #[test]
    fn 提取段进度映射后保存前不满格() {
        assert!((harvest_phase_frac(0.0) - 0.15).abs() < 1e-9);
        assert!(
            (harvest_phase_frac(1.0) - 1.0).abs() < 1e-9,
            "满值只在本体真报 1.0 时出现"
        );
        assert!(
            harvest_phase_frac(0.95) < 1.0,
            "本体内置最大上报值 0.95 映射后仍不许满格：{}",
            harvest_phase_frac(0.95)
        );
        assert!(harvest_phase_frac(0.95) > 0.9);
        let mut last = -1.0;
        for i in 0..=20 {
            let v = harvest_phase_frac(i as f64 / 20.0);
            assert!(v >= last && v <= 1.0 + 1e-9, "提取段必须单调不减且不越界");
            last = v;
        }
        assert!(
            harvest_phase_frac(0.95) > cast_phase_frac(1.0) + 0.7,
            "两段接缝不重叠"
        );
    }

    #[test]
    fn 没跑前置时提取进度原样透传() {
        assert_eq!(body_frac(false, 0.0), 0.0);
        assert_eq!(body_frac(false, 0.95), 0.95, "没建表就沿用改动前的进度点");
        assert!((body_frac(true, 0.0) - 0.15).abs() < 1e-9);
        assert!(body_frac(true, 0.95) < 1.0);
        assert!(body_frac(true, 0.95) > body_frac(false, 0.95));
    }
}
