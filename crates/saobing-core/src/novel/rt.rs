//! 小说工坊翻译层的“运行环境”：用线程局部 Env 顶替旧代码里的全局变量
//! （`NOVEL_ROOT`／`STYLE_ROOT`／`servers[port]`），并给旧函数名提供 shim，
//! 使得从旧版 `llama-console.py` 逐函数搬过来的代码可以 1:1 对接。

use crate::cast;
use crate::novel::{self, Chat, ChatOpts};
use crate::paths::Paths;
use crate::style;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub struct Env {
    pub home: PathBuf,
    pub novel_root: PathBuf,
    pub style_root: PathBuf,
    pub logs_dir: PathBuf,
    pub port: u16,
    pub model: String,
    pub ctx: u64,
}

impl Env {
    pub fn detect() -> Env {
        let p = Paths::detect();
        Env {
            novel_root: p.home.join("小说"),
            style_root: p.home.join("文笔库"),
            logs_dir: p.logs(),
            home: p.home.clone(),
            port: 0,
            model: "local".to_string(),
            ctx: 16384,
        }
    }
    pub fn with_port(mut self, port: u16, model: &str, ctx: u64) -> Env {
        self.port = port;
        self.model = model.to_string();
        self.ctx = ctx;
        self
    }
}

thread_local! {
    static ENV: RefCell<Env> = RefCell::new(Env::detect());
}

pub fn set_env(e: Env) {
    ENV.with(|x| *x.borrow_mut() = e);
}

pub fn env() -> Env {
    ENV.with(|x| x.borrow().clone())
}

pub fn novel_root() -> PathBuf {
    env().novel_root
}

pub fn style_root() -> PathBuf {
    env().style_root
}

pub fn home() -> PathBuf {
    env().home
}

pub fn cur_port() -> u16 {
    env().port
}

pub fn cur_model() -> String {
    env().model
}

pub fn cur_ctx() -> u64 {
    env().ctx
}

// ---------------------------------------------------------------- 读写与书目（旧版名）

pub fn _novel_dir(name: &str) -> PathBuf {
    novel_root().join(name)
}

pub fn _read(path: &Path) -> String {
    novel::read(path)
}

pub fn _write(path: &Path, text: &str) -> Result<(), String> {
    novel::write(path, text)
}

pub fn novel_meta(name: &str) -> Value {
    novel::meta(&novel_root(), name)
}

pub fn _novel_save_meta(name: &str, meta: &Value) -> Result<(), String> {
    novel::save_meta(&novel_root(), name, meta)
}

/// 旧版 `_novel_meta_append`：给 novel.json 某个列表追加一条（进程内加锁）。
pub fn _novel_meta_append(name: &str, key: &str, item: Value) -> Result<(), String> {
    use std::sync::Mutex;
    static LOCK: std::sync::OnceLock<Mutex<()>> = std::sync::OnceLock::new();
    let _g = LOCK.get_or_init(|| Mutex::new(())).lock().unwrap();
    let mut m = novel_meta(name);
    if !m.is_object() {
        m = json!({});
    }
    let obj = m.as_object_mut().unwrap();
    let entry = obj.entry(key.to_string()).or_insert_with(|| json!([]));
    if !entry.is_array() {
        *entry = json!([]);
    }
    entry.as_array_mut().unwrap().push(item);
    _novel_save_meta(name, &m)
}

pub fn novel_chapters(name: &str) -> Vec<PathBuf> {
    novel::chapters(&novel_root(), name)
}

pub fn act_log(kind: &str, text: &str) {
    #[cfg(test)]
    {
        let _ = (kind, text);
        return;
    }
    #[cfg(not(test))]
    {
        let fname = match kind {
            "小说工坊" => "act-novel.log",
            "文笔库" => "act-style.log",
            _ => return,
        };
        let e = env();
        let _ = std::fs::create_dir_all(&e.logs_dir);
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(e.logs_dir.join(fname))
        {
            use std::io::Write;
            let body = crate::logs::prefix_lines(text.trim_end_matches('\n'));
            let _ = writeln!(f, "{body}");
        }
    }
}

// ---------------------------------------------------------------- 模型调用（env 里的 port/model）

pub fn chat_auto(
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
) -> Result<Chat, String> {
    let e = env();
    novel::chat(e.port, user, system, max_tokens, temperature, &e.model)
}

pub fn chat_opt_auto(
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
    think: Option<bool>,
    top_p: Option<f64>,
    top_k: Option<u64>,
    presence_penalty: Option<f64>,
) -> Result<Chat, String> {
    let e = env();
    novel::chat_opt(
        e.port,
        user,
        system,
        max_tokens,
        temperature,
        &e.model,
        ChatOpts {
            think,
            remote_think: None,
            top_p,
            top_k,
            presence_penalty,
        },
    )
}

pub fn chat_semantic_auto(
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
) -> Result<Chat, String> {
    let e = env();
    novel::chat_opt(
        e.port,
        user,
        system,
        max_tokens,
        temperature,
        &e.model,
        ChatOpts {
            remote_think: Some(true),
            ..Default::default()
        },
    )
}

pub fn chat_prose_auto(
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
    think: Option<bool>,
) -> Result<Chat, String> {
    let e = env();
    novel::chat_prose(e.port, user, system, max_tokens, temperature, think)
}

pub fn novel_sampling_env(temperature: f64, think: Option<bool>) -> (f64, ChatOpts) {
    let e = env();
    let info = novel::srv_info(e.port);
    novel::sampling(&info, temperature, think)
}

pub fn novel_genre_line(name: Option<&str>, genre: Option<&str>) -> String {
    let g = match name {
        Some(n) => novel_meta(n)
            .get("genre")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        None => genre.unwrap_or("").to_string(),
    };
    novel::genre_line(&g)
}

pub fn _json_objs(t: &str) -> Vec<Value> {
    cast::json_objs(t)
}

pub fn novel_blank_reason(r: &Chat) -> &'static str {
    novel::blank_reason(r)
}

pub fn novel_inflight() -> u64 {
    novel::inflight_count() as u64
}

pub fn novel_revise_targeted(note: &str) -> bool {
    novel::revise_targeted(note)
}

pub fn read_text_file(path: &Path, max_chars: usize) -> Result<(String, String, bool), String> {
    novel::read_text_file(path, max_chars)
}

pub fn env_is_qwen4() -> bool {
    let e = env();
    let info = novel::srv_info(e.port);
    novel::is_qwen4(&info)
}

pub fn _is_gguf_qwen4() -> bool {
    let e = env();
    novel::is_gguf_qwen4(&novel::srv_info(e.port))
}

pub fn _qwen4_srv(_srv: Option<&Value>) -> bool {
    env_is_qwen4()
}

// ---------------------------------------------------------------- 文笔库 shim

pub fn _style_norm(text: &str) -> String {
    style::norm(text)
}

pub fn _style_norm_map(text: &str) -> (String, Vec<usize>) {
    let (chars, idx) = style::norm_map(text);
    (chars.into_iter().collect(), idx)
}

pub fn _style_cos(a: &[f32], b: &[f32]) -> Option<f64> {
    style::cos_opt(a, b)
}

pub fn _style_tags(tags: &[String]) -> Vec<String> {
    style::split_tags(tags)
}

pub fn style_text(row: &Value) -> String {
    let root = style_root();
    let file = row.get("file").and_then(Value::as_str).unwrap_or("");
    if file.is_empty() {
        return String::new();
    }
    novel::read(&style::entries_dir(&root).join(file))
}

pub fn style_text_row(row: &style::Row) -> String {
    style::entry_text(&style_root(), row)
}

pub fn style_embed(text: &str) -> Option<Vec<f32>> {
    style::embed(text)
}

pub fn style_embed_alive() -> bool {
    style::embed_alive()
}

pub fn style_mode_text() -> String {
    String::new()
}

pub fn style_overlap(new: &str, olds: &[String]) -> (f64, Vec<String>) {
    style::overlap(new, olds)
}

/// 旧版 `style_pick_for_chapter(srv, plan_text, ...)`：srv 用 env 里的 port/model 顶替。
#[allow(clippy::too_many_arguments)]
pub fn style_pick_for_chapter(
    has_srv: bool,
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
    if !has_srv {
        return json!({"cats": [], "cat_src": "none", "pool": 0, "picked": [], "block": "",
                      "report": "文笔参考 0 段：没接文本模型", "miss": []});
    }
    let e = env();
    style::pick_for_chapter(
        &e.style_root,
        e.port,
        &e.model,
        plan_text,
        require_text,
        state_text,
        n,
        max_chars,
        seed,
        kinds,
        rel,
        book,
        genre,
    )
}

/// CHG-011 shim：场景边界的写中补查（与 style_pick_for_chapter 同款 env 取 port/model）。
/// 无服务＝直接返回空块（该场照常写，REQ-003）。
pub fn style_pick_for_scene(
    has_srv: bool,
    scene_text: &str,
    prev_text: &str,
    max_chars: usize,
    book: Option<&str>,
    genre: &str,
) -> Value {
    if !has_srv {
        return json!({"cats": [], "cat_src": "none", "pool": 0, "picked": [], "block": "",
                      "report": "写中补查：没接文本模型，本场不补", "miss": []});
    }
    let e = env();
    style::pick_for_scene(
        &e.style_root,
        e.port,
        &e.model,
        scene_text,
        prev_text,
        max_chars,
        book,
        genre,
    )
}

// ---------------------------------------------------------------- 人物表 shim（工坊那份存在书目录里）
/// 工坊这本书的 (存储根＝书目录, 表钥匙)：工坊界面侧的解析入口。
/// **任何时候都不读、不复制文笔库那份**（QCK-253 砍掉开册迁移）：工坊没表就只给路径，表位仍空。
pub fn novel_cast_store(name: &str) -> Option<(PathBuf, PathBuf)> {
    cast::workshop::ensure(&novel_root(), &style_root(), name)
}

/// 工坊这本书的 (存储根, 表钥匙)，**不迁移**：导入链路用它，导入自己会扫建表，
/// 把文笔库那张（可能带错年龄的）旧表复制进来＝老缺陷换个入口复活。
pub fn novel_cast_store_local(name: &str) -> Option<(PathBuf, PathBuf)> {
    cast::workshop::ensure_local(&novel_root(), name)
}

pub fn style_cast_file(name: &str) -> Option<PathBuf> {
    cast::workshop::file(&novel_root(), &style_root(), name)
}

pub fn style_cast_load(name: &str) -> Option<Value> {
    let (store, anchor) = novel_cast_store(name)?;
    cast::load(&store, &anchor)
}

pub fn style_cast_save(name: &str, cast_v: &Value) -> Result<PathBuf, String> {
    let (store, anchor) = match novel_cast_store(name) {
        Some(v) => v,
        None => return Err(format!("找不到《{name}》的书目录，人物表没处放")),
    };
    cast::save(&store, &anchor, cast_v)
}

pub fn style_cast_load_file(fn_path: &Path) -> Option<Value> {
    cast::load_file(fn_path)
}

pub fn style_cast_save_file(fn_path: &Path, cast: &Value) -> Result<PathBuf, String> {
    cast::save_file(fn_path, cast)
}

/// 工坊表删除：软删的暂存根＝小说根（不落书目录、也不落文笔库回收站）。
pub fn style_cast_delete_file(name: &str, hard: bool) -> (Option<String>, String) {
    let nr = novel_root();
    cast::workshop::delete_book(&nr, &style_root(), name, hard, &nr)
}

/// 工坊表回退到某个保存点：被换下来的现表留底进 `小说/回收站/`（不落书目录、不落文笔库回收站）。
pub fn cast_snap_restore(name: &str, ts: &str) -> (bool, String) {
    let Some(fnp) = style_cast_file(name) else {
        return (false, format!("找不到《{name}》的书目录，人物表没处回退"));
    };
    cast::snap_restore_in(&fnp, ts, &novel_root())
}

/// 工坊删表的一个保存点：软删的暂存根＝小说根；hard 真删不进回收站。
pub fn cast_snap_delete(name: &str, ts: &str, hard: bool) -> (bool, String) {
    let Some(fnp) = style_cast_file(name) else {
        return (false, format!("找不到《{name}》的书目录，没有人物表保存点"));
    };
    cast::snap_delete_in(&fnp, ts, hard, &novel_root())
}

pub fn style_cast_people(cast: &Value) -> Vec<Value> {
    cast::people(cast).into_iter().cloned().collect()
}

pub fn style_cast_aliases(p: &Value) -> Vec<String> {
    cast::aliases(p)
}

pub fn style_person_kinds(cast: &Value, name: &str) -> Vec<String> {
    cast::person_kinds(cast, name)
}

pub fn _cast_short(s: &str, n: usize) -> String {
    cast::cast_short(s, n)
}

pub fn _cast_groups(text: &str) -> Vec<Value> {
    cast::groups(text)
}

pub fn _cast_klist(raw: &str) -> Vec<String> {
    cast::klist(raw)
}

pub fn _cast_is_generic(name: &str) -> bool {
    cast::is_generic(name)
}

pub fn _cast_is_kin(name: &str) -> bool {
    cast::is_kin(name)
}

pub fn _cast_clean_aa(vals: &[String]) -> Vec<String> {
    cast::clean_aa(vals)
}

pub fn _cast_kin_words(cast: &Value) -> String {
    cast::cast_kin_words(cast)
}

pub fn cast_union(base: &Value, extra: &Value) -> Value {
    cast::union(base, extra)
}

pub fn cast_fix_aa_dir(edges: &mut Vec<Value>, people: &Value) -> Vec<String> {
    let wrap = json!({"people": people});
    cast::fix_aa_dir(edges, &wrap)
}

pub fn cast_fix_rank_and_dup(out: &mut Vec<Value>, ages: &HashMap<String, f64>) -> Vec<String> {
    cast::fix_rank_and_dup(out, ages)
}

/// 工坊表留一份历史：走**不迁移**入口（导入链路用它，留底这一步不该把文笔库旧表复制进工坊）。
pub fn cast_hist_save(name: &str, cast: &Value, label: &str) -> String {
    let Some((store, anchor)) = novel_cast_store_local(name) else {
        return String::new();
    };
    cast::hist_save(&store, &anchor, cast, label)
}

pub fn cast_hist_list(name: &str) -> Vec<(String, String, PathBuf)> {
    let Some((store, anchor)) = novel_cast_store(name) else {
        return Vec::new();
    };
    cast::hist_list(&store, &anchor)
}

pub fn cast_hist_pick(name: &str, label: &str) -> Option<PathBuf> {
    let (store, anchor) = novel_cast_store(name)?;
    cast::hist_pick(&store, &anchor, label)
}

pub fn cast_restore_snap(
    fn_path: &Path,
    snap_path: &Path,
    stash: &Path,
    why: &str,
) -> (bool, String) {
    cast::restore_snap(fn_path, snap_path, stash, why)
}

pub fn _cast_hist_retire(paths: &[PathBuf], stash: &Path) {
    cast::hist_retire(paths, stash)
}

pub fn cast_rollback_chapter(name: &str, n: u64) -> String {
    let Some((store, _)) = novel_cast_store(name) else {
        return String::new();
    };
    cast::rollback_chapter(&novel_root(), &store, name, n)
}

pub fn novel_cast_anchor(name: &str) -> Option<PathBuf> {
    let (_store, anchor) = novel_cast_store(name)?;
    Some(anchor)
}

pub fn novel_cast_load(name: &str) -> (Option<PathBuf>, Option<Value>) {
    let Some((store, anchor)) = novel_cast_store(name) else {
        return (None, None);
    };
    let (_fp, cast) = cast::workshop::read_table(&store, &anchor, name);
    (Some(anchor), cast)
}

/// [`novel_cast_load`] 的不迁移版（导入链路用）：同样返回 (表钥匙, 表)。
pub fn novel_cast_load_local(name: &str) -> (Option<PathBuf>, Option<Value>) {
    let Some((store, anchor)) = novel_cast_store_local(name) else {
        return (None, None);
    };
    let (_fp, cast) = cast::workshop::read_table(&store, &anchor, name);
    (Some(anchor), cast)
}

/// 旧版 `style_cast_scan(path, srv, ...)`：srv 用 env 顶替；表落在这条原书路径所属工坊书的目录里。
/// 路径反查不到工坊归属时直接失败说明，绝不回落到文笔库那份表。
pub fn style_cast_scan(
    path: &Path,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    resume: bool,
    merge: bool,
    known: Option<&Value>,
    genre: &str,
) -> (bool, String, Option<Value>) {
    let e = env();
    let Some(store) = cast::workshop::owner_store(&e.novel_root, path) else {
        return (
            false,
            format!("这条路径没在小说工坊里建过人物表：{}", path.display()),
            None,
        );
    };
    let opts = cast::CastScanOpts {
        chunk_chars: 0,
        resume,
        merge,
        genre,
        known,
    };
    cast::cast_scan(&store, path, e.port, &e.model, e.ctx, &opts, progress, stop)
}

/// 工坊侧按书名整本扫：表落在书目录里（`<书目录>/.人物/`），不碰文笔库那份。
#[allow(clippy::too_many_arguments)]
pub fn novel_cast_scan(
    name: &str,
    path: &Path,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    resume: bool,
    merge: bool,
    known: Option<&Value>,
    genre: &str,
) -> (bool, String, Option<Value>) {
    let e = env();
    let Some((store, _)) = novel_cast_store_local(name) else {
        return (
            false,
            format!("找不到《{name}》的书目录，人物表没处放"),
            None,
        );
    };
    let opts = cast::CastScanOpts {
        chunk_chars: 0,
        resume,
        merge,
        genre,
        known,
    };
    cast::cast_scan(&store, path, e.port, &e.model, e.ctx, &opts, progress, stop)
}

/// 旧版 `style_cast_merge(path, cast)`：同 `style_cast_scan`，只认工坊那份表。
pub fn style_cast_merge(path: &Path, cast: &Value) -> (bool, String, Value) {
    let e = env();
    let Some(store) = cast::workshop::owner_store(&e.novel_root, path) else {
        return (
            false,
            format!("这条路径没在小说工坊里建过人物表：{}", path.display()),
            cast.clone(),
        );
    };
    cast::cast_merge(&store, path, cast, e.port, &e.model)
}

pub fn cast_drop_folded(name: &str, cast: &Value) -> (Value, String) {
    let e = env();
    cast::drop_folded(&e.novel_root, name, cast, e.port, &e.model)
}

pub fn cast_drop_stale_suspects(name: &str, cast: &Value) -> (Value, usize, String) {
    let e = env();
    cast::drop_stale_suspects(&e.novel_root, name, cast)
}

pub fn _cast_card_sync(
    cast: &Value,
    card_txt: &str,
    no: Option<u64>,
) -> (String, Value, Vec<String>) {
    let e = env();
    let port = if e.port == 0 { None } else { Some(e.port) };
    cast::card_sync(cast, port, &e.model, card_txt, no)
}

pub fn _cast_card_reconcile(cast: &Value, card_txt: &str, held: &[String]) -> (String, Value) {
    let e = env();
    if e.port == 0 {
        return (String::new(), cast.clone());
    }
    cast::card_reconcile(cast, e.port, &e.model, card_txt, held)
}

pub fn cast_kin_dangling(state_txt: &str, cast: &Value) -> Vec<String> {
    cast::kin_dangling(state_txt, cast)
}

#[allow(clippy::too_many_arguments)]
pub fn style_cast_prompt_block(
    cast: &Value,
    note: &str,
    plan: &str,
    state: &str,
    prev: &str,
    old: &str,
) -> (String, Value) {
    cast::cast_prompt_block(cast, note, plan, state, prev, old, 10, 14)
}

#[allow(clippy::too_many_arguments)]
pub fn novel_cast_block(
    name: &str,
    note: &str,
    plan: &str,
    state: &str,
    prev: &str,
    old: &str,
) -> (String, Value) {
    let e = env();
    let Some((store, _)) = novel_cast_store(name) else {
        return (
            String::new(),
            json!({"people": [], "edges": 0, "why": format!("找不到《{name}》的书目录")}),
        );
    };
    cast::novel_cast_block(&e.novel_root, &store, name, note, plan, state, prev, old)
}

/// QCK-274：批量排章用的人物表临时副本（内存态，年龄已按当前故事时钟机械推进一次；拿不到表给 None）。
pub fn novel_cast_temp_copy(name: &str) -> Option<Value> {
    let e = env();
    let Some((store, _)) = novel_cast_store(name) else {
        return None;
    };
    cast::novel_cast_temp_copy(&e.novel_root, &store, name)
}

/// CHG-012 REQ-005：导入/排程用的物品账内存临时副本（只 clone 不写盘；没建账给 None）。
pub fn novel_items_temp_copy(name: &str) -> Option<Value> {
    let e = env();
    let Some((store, _)) = novel_cast_store(name) else {
        return None;
    };
    cast::novel_items_temp_copy(&e.novel_root, &store, name)
}

/// QCK-274：用人物表临时副本渲染提示词块（书目录找不到时与 novel_cast_block 同样给空块＋why）。
#[allow(clippy::too_many_arguments)]
pub fn novel_cast_block_temp(
    name: &str,
    cast: &Value,
    note: &str,
    plan: &str,
    state: &str,
    prev: &str,
    old: &str,
) -> (String, Value) {
    let e = env();
    if novel_cast_store(name).is_none() {
        return (
            String::new(),
            json!({"people": [], "edges": 0, "why": format!("找不到《{name}》的书目录")}),
        );
    }
    cast::cast_block_from_value(
        &e.novel_root,
        name,
        cast,
        note,
        plan,
        state,
        prev,
        old,
        false,
        None,
        None,
        None,
    )
}

pub fn novel_cast_update(
    name: &str,
    texts: Option<Vec<String>>,
    no: Option<u64>,
    why: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let e = env();
    let port = if e.port == 0 { None } else { Some(e.port) };
    let Some((store, _)) = novel_cast_store(name) else {
        return (false, format!("找不到《{name}》的书目录，人物表没处放"));
    };
    cast::novel_cast_update(
        &e.novel_root,
        &store,
        name,
        port,
        &e.model,
        e.ctx,
        texts,
        no,
        why,
        progress,
        stop,
    )
}

/// 工坊侧年龄推进：表在书目录里；拿不到书目录就当没推（不回落到文笔库那份）。
pub fn novel_cast_age_sync(
    name: &str,
    chapter_no: i64,
    before: Option<&Value>,
) -> (Vec<String>, Vec<String>) {
    let Some((store, _)) = novel_cast_store(name) else {
        return (Vec::new(), Vec::new());
    };
    cast::cast_age_sync_book(&novel_root(), &store, name, chapter_no, before)
}

pub fn cast_graph_render(cast: &Value) -> (String, String, String) {
    cast::graph_render(cast)
}

/// 旧版 `style_row_cast(row, cache)`：只给 Row 版本（取 book）。
pub fn style_row_book(row: &style::Row) -> String {
    style::row_book(row)
}

// ---------------------------------------------------------------- 书目列表与 ST 世界书导出

/// 旧版 `novel_list`：作品表（回收站不是一本书；字数是文件体积÷3）。
pub fn novel_list() -> Vec<Value> {
    let root = novel_root();
    let Ok(rd) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    let mut rows: Vec<Value> = Vec::new();
    for e in rd.flatten() {
        let d = e.path();
        if !d.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().into_owned();
        if name == novel::TRASH || name == novel::ARCHIVE_DIR || name.starts_with('.') {
            continue;
        }
        let chs = novel::chapters(&root, &name);
        let words: u64 = chs
            .iter()
            .map(|c| std::fs::metadata(c).map(|m| m.len() / 3).unwrap_or(0))
            .sum();
        let m = novel::meta(&root, &name);
        let updated = chs
            .last()
            .and_then(|c| std::fs::metadata(c).ok())
            .and_then(|md| md.modified().ok())
            .or_else(|| std::fs::metadata(&d).ok().and_then(|md| md.modified().ok()))
            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
            .map(|x| x.as_secs())
            .unwrap_or(0);
        rows.push(json!({
            "name": name,
            "dir": d.display().to_string(),
            "genre": m.get("genre").and_then(Value::as_str).unwrap_or(""),
            "model": m.get("model").and_then(Value::as_str).unwrap_or(""),
            "chapters": chs.len(),
            "words": words,
            "updated": updated,
            "archived": novel::is_archived(&name),
        }));
    }
    rows.sort_by(|a, b| {
        let ua = a.get("updated").and_then(Value::as_u64).unwrap_or(0);
        let ub = b.get("updated").and_then(Value::as_u64).unwrap_or(0);
        ub.cmp(&ua)
    });
    rows
}

/// 旧版 `novel_text_server`：就绪的纯文本模型（多模态/文生图的不算）。
pub fn novel_text_server() -> Option<crate::srv::ServerRow> {
    let p = crate::paths::Paths::detect();
    crate::srv::server_status(&p)
        .into_iter()
        .find(|r| r.ready && !r.rec.multimodal)
}

/// 旧版 `st_world_entry`：一条世界书条目（字段照 ST worlds 实测形状）。
pub fn st_world_entry(
    uid: u64,
    keys: &[String],
    content: &str,
    comment: &str,
    constant: bool,
    order: i64,
    display: i64,
) -> Value {
    json!({
        "uid": uid,
        "key": keys,
        "keysecondary": [],
        "comment": comment,
        "content": content,
        "constant": constant,
        "selective": false,
        "order": order,
        "position": 0,
        "disable": false,
        "displayIndex": display,
        "addMemo": true,
        "group": "",
        "groupOverride": false,
        "groupWeight": 100,
        "sticky": 0,
        "cooldown": 0,
        "delay": 0,
        "probability": 100,
        "depth": 4,
        "useProbability": true,
        "role": Value::Null,
        "vectorized": false,
        "excludeRecursion": false,
        "preventRecursion": false,
        "delayUntilRecursion": false,
        "scanDepth": Value::Null,
        "caseSensitive": false,
        "matchWholeWords": false,
        "useGroupScoring": Value::Null,
        "automationId": "",
    })
}

pub const ST_WORLD_NOTE: &str = "下面这些条目来自「文笔库」：都是我认可过的原文段落，按标签自动注入。\n\
用法：只学它们的手法——节奏、感官落点、动作与对话的比例、怎么把情绪压在细节里；严禁照抄原句，严禁复用其中的比喻、意象和专有名词。\n\
严禁照搬其中的剧情（发生了什么、谁和谁冲突、怎么解决、关系推到哪一步），剧情只按本章要求和章节计划走。\n\
严禁照搬其中人物的性格：那个人的脾气、腔调、主动或被动属于原来那本书，和当前角色无关，当前角色只按人物卡与世界书里写好的性格来演。\n\
一次注入几条就够，不要为了用上参考而把剧情往那些标签上带。";

/// 旧版 `st_export_style`：把文笔库整库导出成 ST 的世界书。
pub fn st_export_style(
    style_root_dir: &Path,
    p: &crate::paths::Paths,
    name: &str,
    tag: Option<&str>,
) -> (bool, String) {
    let rows = style::list(style_root_dir, tag);
    if rows.is_empty() {
        return (false, "文笔库是空的，没东西可导出".into());
    }
    let worlds = crate::st::worlds_dir(p);
    if !worlds.is_dir() {
        return (
            false,
            format!("没找到 {}，SillyTavern 是不是没装在这", worlds.display()),
        );
    }
    let mut entries = serde_json::Map::new();
    entries.insert(
        "0".into(),
        st_world_entry(0, &[], ST_WORLD_NOTE, "文笔库用法（常驻）", true, 0, 0),
    );
    let mut skipped = 0usize;
    let mut i = 0usize;
    for r in &rows {
        i += 1;
        let text = style::entry_text(style_root_dir, r);
        if text.trim().is_empty() {
            skipped += 1;
            continue;
        }
        let keys: Vec<String> = r.tags.iter().filter(|t| !t.is_empty()).cloned().collect();
        let body = format!(
            "【编号 {}｜标签：{}】\n【为什么好】{}\n【参考段落】\n{}",
            r.id,
            r.tags.join("、"),
            r.why,
            text.trim()
        );
        let comment = format!("{} {}", r.id, keys.join("、"));
        entries.insert(
            i.to_string(),
            st_world_entry(
                i as u64,
                &keys,
                &body,
                &comment,
                false,
                100 + i as i64,
                i as i64,
            ),
        );
    }
    let path = worlds.join(format!("{name}.json"));
    let val = json!({"entries": entries});
    if let Err(e) = novel::write(
        &path,
        &serde_json::to_string_pretty(&val).unwrap_or_default(),
    ) {
        return (false, e);
    }
    let back: Value = std::fs::read_to_string(&path)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| json!({"entries": {}}));
    let n_entries = back
        .get("entries")
        .and_then(Value::as_object)
        .map(|o| o.len())
        .unwrap_or(0);
    let kb = std::fs::metadata(&path)
        .map(|m| m.len() as f64 / 1024.0)
        .unwrap_or(0.0);
    let msg = format!(
        "导出完成：{} 条（含 1 条常驻说明）→ {}，{:.0} KB{}\nST 不用重启，浏览器里刷新页面 → 世界书 → 选「{}」→ 勾上启用。",
        n_entries,
        path.display(),
        kb,
        if skipped > 0 {
            format!("，跳过 {skipped} 条空文件")
        } else {
            String::new()
        },
        name
    );
    act_log(
        "文笔库",
        &format!(
            "导出世界书 {name}：{n_entries} 条（跳过 {skipped}）→ {}",
            path.display()
        ),
    );
    (true, msg)
}
