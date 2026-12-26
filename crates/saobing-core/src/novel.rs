//! 小说工坊基础层（文本底座／预算／清理／复读／标点／状态卡解析／聊天调用）。
//! 口径照当前 `llama-console.py:2368-3501`（12-15 现文件 `0ff66ad8`）。

use crate::paths::Paths;
use crate::store;
use regex::Regex;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

// ---------------------------------------------------------------- 常量
pub const TOKENS_PER_CHAR: f64 = 0.65;

pub const MAX_OUT: u64 = 32768;

pub const MIN_WORDS: u64 = 300;

pub const MAX_WORDS: u64 = 12000;

pub const TOPUP_MIN_LACK: u64 = 1000;

pub const SLACK_TOKENS: u64 = 256;

pub const THINK_TOKENS: u64 = 4096;

pub const SELF_GRAM: usize = 20;

pub const SELF_RATE: f64 = 0.05;

pub const SELF_HITS: usize = 3;

pub const ELL_CHAIN: usize = 5;

pub const REPEAT_PENALTY: f64 = 1.1;

pub const REPEAT_LAST_N: u64 = 512;

pub const THINK_DEFAULT: bool = false;

pub const SYS_PROMPT: &str = "你是中文网络小说作者。只用简体中文写作，直接输出正文，\
不要输出任何解释、提纲、客套话或英文。\n\
人物身体/生理描写必须符合该人物的性别；人物状态里没写性别就按设定卡/关系表，\
不确定就不写具体生理反应，不能把一种性别的特征写到另一种性别身上。\n\
亲属关系和称呼必须与双方性别一致：爸爸/父亲只能是男性，妈妈/母亲只能是女性；\
两个女性之间不能写成父女/父子，两个男性之间不能写成母女/母子；\
关系表里写定的关系、辈分和「甲称乙」不许改、不许换人。";

pub const TOK_PER_CHAR: f64 = 0.85;

pub const WORDS_SLACK: f64 = 1.10;

/// 旧版 `NOVEL_REG_LINE`：连载网文不是文学作品 + 段落按一个小镜头分（起草/润色/改章都带）。
pub const REG_LINE: &str = "这是连载网文，不是文学作品：叙述直给、口语化；不写抒情句、排比句和留白式的收尾，\
不用比喻／意象去装气氛，不堆四字成语（连着两个成语就算堆），人物说话像日常说话。\n\
段落按\"一个小镜头\"分：同一个镜头里的人、动作和要说的话／剧情放一段；换镜头\
（换人开口、换地点或时间、视线焦点转走）就另起一段；单独要强调的一句独白或反应可以自成一段。\
不要按句数机械地切。\n";

/// 旧版 `NOVEL_NAME_LINE`：同一个人被写成两种字形时按【人物当前状态】的写法。
pub const NAME_LINE: &str = "同一个人可能在【前情摘要】【上一章全文】里被写成另一种字形\
（形近或同音，例如「林雪」写成「夏雪」），那是同一个人：\
一律按【人物当前状态】里的写法，本章里不许两种写法混着用，\
也不许当成两个人各写一遍。\n";

/// 旧版 `NOVEL_EN_LINE`：不要英文/解释/大纲。
pub const EN_LINE: &str = "不要输出任何解释、大纲、小标题、字数统计或英文；\
外来词一律先换成中文说法再写（例如 Apgar 评分→新生儿评分、\
PVC 地胶→塑料地胶、B 超→超声检查、CT→影像检查），\
找不到现成中文说法的就直接描写它是什么样、起什么作用，\
不要留拉丁字母，也不要拿拼音顶替。\n";

pub const ROLE_STOPS: [&str; 10] = [
    "<|im_start|>",
    "<|im_end|>",
    "<|endoftext|>",
    "<|eot_id|>",
    "<|assistant|>",
    "<|user|>",
    "<|system|>",
    "<|/>",
    "<|>",
    "<|s|>",
];

pub const TRASH: &str = "回收站";

pub const MATERIAL_FILE: &str = "_逐章素材.md";

pub const LOCK_FILE: &str = ".写.lock";

pub const CKPT_FILE: &str = ".记忆进度.json";

pub const SNAP_DIR: &str = "保存点";

pub const NOPUNCT_MIN: usize = 40;

static ROLE_RE: OnceLock<Regex> = OnceLock::new();

static THINK_RE: OnceLock<Regex> = OnceLock::new();

static POLITE_RE: OnceLock<Regex> = OnceLock::new();

static INFLIGHT: OnceLock<Mutex<HashMap<u16, Vec<(u64, TcpStream)>>>> = OnceLock::new();

static KEY: AtomicU64 = AtomicU64::new(0);

static ELL_RE: OnceLock<Regex> = OnceLock::new();

static JUNK: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();

fn role_re() -> &'static Regex {
    ROLE_RE.get_or_init(|| {
        Regex::new(r"<\|im_start\|>|<\|im_end\|>|<\|endoftext\|>|<\|eot_id\|>|<\|assistant\|>|<\|user\|>|<\|system\|>|<\|tool_response\|>|<\|>").unwrap()
    })
}

// ---------------------------------------------------------------- 函数
/// 旧版 `novel_genre_line`：导入链路提示词的类型行（空类型给空串）。
pub fn genre_line(genre: &str) -> String {
    let g = genre.trim();
    if g.is_empty() {
        String::new()
    } else {
        format!(
            "【类型】这本书是「{g}」。反推设定、人物状态、人物关系和称呼都按这个类型该有的口径来，不要把它写成别的类型。\n"
        )
    }
}

/// 旧版 `read_text_file`：网文 txt 十有八九是 GBK/GB18030，按 utf-8 → gb18030 → utf-16 → big5
/// 挨个严格试；本机没有编码库就直接调系统 `iconv`，全都失败才用替换字符兜底并明说。
pub fn read_text_file(path: &Path, max_chars: usize) -> Result<(String, String, bool), String> {
    let raw = std::fs::read(path).map_err(|e| format!("读不了 {}：{e}", path.display()))?;
    let truncated = raw.len() > max_chars;
    let raw = &raw[..raw.len().min(max_chars)];
    if let Ok(s) = std::str::from_utf8(raw) {
        return Ok((
            s.trim_start_matches('\u{feff}').to_string(),
            "utf-8-sig".into(),
            truncated,
        ));
    }
    let be = raw.starts_with(&[0xFE, 0xFF]);
    if be || raw.starts_with(&[0xFF, 0xFE]) {
        let body = &raw[2..];
        if body.len() % 2 == 0 {
            let units: Vec<u16> = body
                .chunks_exact(2)
                .map(|c| {
                    if be {
                        u16::from_be_bytes([c[0], c[1]])
                    } else {
                        u16::from_le_bytes([c[0], c[1]])
                    }
                })
                .collect();
            if let Ok(t) = String::from_utf16(&units) {
                return Ok((t, "utf-16".into(), truncated));
            }
        }
    }
    for enc in ["gb18030", "big5"] {
        if let Some(s) = iconv_decode(raw, enc) {
            return Ok((s, enc.to_string(), truncated));
        }
    }
    Ok((
        String::from_utf8_lossy(raw).into_owned(),
        "utf-8（有乱码）".into(),
        truncated,
    ))
}

fn iconv_decode(raw: &[u8], enc: &str) -> Option<String> {
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let tmp = std::env::temp_dir().join(format!(
        "sb-iconv-{}-{}-{}",
        std::process::id(),
        now_ts(),
        SEQ.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::write(&tmp, raw).ok()?;
    let out = std::process::Command::new("iconv")
        .arg("-f")
        .arg(enc)
        .arg("-t")
        .arg("UTF-8")
        .arg(&tmp)
        .output();
    let _ = std::fs::remove_file(&tmp);
    let out = out.ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8(out.stdout).ok()
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct Chat {
    pub text: String,
    pub finish: String,
    pub secs: f64,
    pub tokens: u64,
    pub prompt_tokens: u64,
    pub reasoning_len: usize,
    pub think_only: bool,
    pub role_leak: bool,
}

/// 旧版 `servers.get(str(port))` 的只读视图：引擎感知的请求口径（Basalt/Qwen4/Strata）要看它。
#[derive(Clone, Debug, Default)]
pub struct SvcInfo {
    pub engine: String,
    pub path: String,
    pub file: String,
    pub model_id: String,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct ChatOpts {
    pub think: Option<bool>,
    pub remote_think: Option<bool>,
    pub top_p: Option<f64>,
    pub top_k: Option<u64>,
    pub presence_penalty: Option<f64>,
}

pub fn default_root(p: &Paths) -> PathBuf {
    p.home.join("小说")
}

pub fn book_dir(root: &Path, name: &str) -> PathBuf {
    root.join(name)
}

pub fn chapters_dir(root: &Path, name: &str) -> PathBuf {
    book_dir(root, name).join("章节")
}

/// 旧版 `novel_chapters`：`glob(<书>/章节/*.md)` 按文件名排序。
pub fn chapters(root: &Path, name: &str) -> Vec<PathBuf> {
    let dir = chapters_dir(root, name);
    let Ok(rd) = std::fs::read_dir(&dir) else {
        return Vec::new();
    };
    let mut out: Vec<PathBuf> = rd
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("md"))
        .collect();
    out.sort();
    out
}

/// 旧版 `_read`：读不出、空文件都当空串；trim 掉首尾空白。
pub fn read(p: &Path) -> String {
    std::fs::read_to_string(p)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

/// 旧版 `_write`：先写同目录临时文件再改名，临时名带 PID＋线程号。
pub fn write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("建 {} 失败：{e}", dir.display()))?;
    }
    let file = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let tmp = path.with_file_name(format!(
        ".{file}.{}.{:?}.tmp",
        std::process::id(),
        std::thread::current().id()
    ));
    let mut f =
        std::fs::File::create(&tmp).map_err(|e| format!("建 {} 失败：{e}", tmp.display()))?;
    f.write_all(text.as_bytes())
        .map_err(|e| format!("写 {} 失败：{e}", tmp.display()))?;
    f.sync_all().ok();
    drop(f);
    std::fs::rename(&tmp, path).map_err(|e| format!("{} 换成正式文件失败：{e}", tmp.display()))
}

pub fn meta(root: &Path, name: &str) -> Value {
    std::fs::read_to_string(book_dir(root, name).join("novel.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .filter(|v| v.is_object())
        .unwrap_or_else(|| json!({}))
}

pub fn save_meta(root: &Path, name: &str, v: &Value) -> Result<(), String> {
    store::write_json(&book_dir(root, name).join("novel.json"), v)
}

pub fn stamp_short() -> String {
    let out = std::process::Command::new("date")
        .arg("+%m%d-%H%M%S")
        .output();
    out.ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| now_ts().to_string())
}

pub fn now_ts() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn mtime(p: &Path) -> u64 {
    std::fs::metadata(p)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// 文件名时间戳（旧版 `time.strftime("%Y%m%d-%H%M%S")`）。
pub fn stamp() -> String {
    let out = std::process::Command::new("date")
        .arg("+%Y%m%d-%H%M%S")
        .output();
    out.ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| now_ts().to_string())
}

/// 旧版 `novel_clean`：剥思考块、截越界角色标记、去客套开头。
pub fn clean(text: &str) -> (String, bool, bool) {
    let t = text.replace("\r\n", "\n");
    let t = THINK_RE
        .get_or_init(|| Regex::new(r"(?is)<think>.*?</think>").unwrap())
        .replace_all(&t, "")
        .into_owned();
    let leak = role_re().is_match(&t);
    let t = if leak {
        role_re().splitn(&t, 2).next().unwrap_or("").to_string()
    } else {
        t
    };
    let t = POLITE_RE
        .get_or_init(|| {
            Regex::new(r"(?i)^\s*(好的|当然|没问题|以下是|下面是)[，,：:][^\n]{0,80}\n+").unwrap()
        })
        .replace(&t, "")
        .trim()
        .to_string();
    let think = t.contains("<think>");
    (t, think, leak)
}

/// 旧版 `novel_sections`：按【标题】切段；模型没照格式来就把整段当第一块。
pub fn sections(text: &str, keys: &[&str]) -> BTreeMap<String, String> {
    let mut out: BTreeMap<String, String> = keys
        .iter()
        .map(|k| (k.to_string(), String::new()))
        .collect();
    let pat = Regex::new(&format!(r"(?m)^[\s#]*【({})】[\s:：]*$", keys.join("|"))).unwrap();
    let hits: Vec<_> = pat.find_iter(text).collect();
    for (i, m) in hits.iter().enumerate() {
        let end = hits.get(i + 1).map(|x| x.start()).unwrap_or(text.len());
        let key = pat
            .captures(m.as_str())
            .and_then(|c| c.get(1))
            .map(|g| g.as_str().to_string())
            .unwrap_or_default();
        out.insert(key, text[m.end()..end].trim().to_string());
    }
    if hits.is_empty() {
        if let Some(k) = keys.first() {
            out.insert(k.to_string(), text.trim().to_string());
        }
    }
    out
}

pub fn fix_title(body: &str) -> String {
    let mut lines: Vec<&str> = body.split('\n').collect();
    if let Some(first) = lines.first_mut() {
        let l = first.trim_start();
        if l.starts_with('#') {
            *first = l.trim_start_matches('#').trim();
        }
    }
    lines.join("\n")
}

/// 旧版 `novel_budget`：字数 → max_tokens（思考默认关，只留 256 收尾余量）。
pub fn budget(words: u64) -> u64 {
    budget_think(words, false)
}

/// 旧版 `novel_budget(words, think=…)`：这一趟显式要思考时给它 4096 的思考额度。
pub fn budget_think(words: u64, think: bool) -> u64 {
    let pad = if think || THINK_DEFAULT {
        THINK_TOKENS
    } else {
        SLACK_TOKENS
    };
    (words as f64 * TOKENS_PER_CHAR + pad as f64).clamp(1024.0, MAX_OUT as f64) as u64
}

/// 旧版 `novel_token_cap`：目标字数 → 这一趟输出的 token 上限（0.85×1.1＋96，下限 1024）。
/// 调用处一律 `min(原上限, token_cap(目标字数))`：只封顶，不抬高。
pub fn token_cap(target_chars: u64, think: bool) -> u64 {
    let base = ((target_chars.max(200) as f64 * TOK_PER_CHAR * WORDS_SLACK) as u64 + 96).max(1024);
    base + if think { THINK_TOKENS } else { 0 }
}

pub fn revise_words(target: &str, old_words: u64) -> (u64, String) {
    let t: u64 = target.trim().replace([',', '，'], "").parse().unwrap_or(0);
    if t > 0 {
        let t = t.clamp(MIN_WORDS, MAX_WORDS);
        return (t, format!("你在框里填的 {t} 字"));
    }
    let w = old_words.max(MIN_WORDS);
    (
        w,
        format!("没填目标字数，保持原来的 {old_words} 字（不许改短）"),
    )
}

/// 旧版 `_REVISE_LOCK_RE` + `novel_revise_targeted`：要求里写了"只改/文字不变"就不按字数框扩写/缩写。
pub fn revise_targeted(note: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"文字内容不变|一字不动|一字不改|原样保留|保持原样|不扩写|别扩写|不要扩写|\
不缩写|只改|只做|只加|只补|不改动|尽量照抄|其它不变|其他不变",
        )
        .unwrap()
    })
    .is_match(note)
}

/// 旧版 `novel_revise_act`：扩写／缩减／不变的具体指示（原文的整段提示词）。
pub fn revise_act(old_words: u64, words: u64) -> (String, String) {
    let ratio = words as f64 / old_words.max(1) as f64;
    let ceiling = (words as f64 * WORDS_SLACK) as u64;
    if ratio >= 1.02 {
        return (
            "扩写".into(),
            format!(
                "【这一章要扩写】原文一共 {old_words} 字（这个数是把非正文内容一起算进去的，\
删干净之后实际正文更少），要写到 {words} 字左右（封顶 {ceiling} 字，含标点，到顶就收尾）。\n\
**按这个顺序做，不许颠倒：**\n\
第一步 先把非正文内容全部删掉：作者的话、求票求收藏、首发站点和网址、\
下一章预告、后续剧情安排、本章完、广告、译者注、成排的分隔线，\
还有跟这个故事无关的任何说明文字。这些东西一个字都不许留，\
也不许把它们改写成正文情节。目标字数说的是**删完之后**的正文字数。\n\
第二步 判断这一章的正文是不是本来就没写完（断在半截、场面没收尾、\
话说一半）。没写完的部分要顺着已有的情节把它写完。\n\
第三步 才是把字数写够：往原有情节里面加对话来回、加动作和感官细节、\
加人物当下的心理活动，把原来一笔带过的场面铺开写。\n\
不许另起一条新情节，不许改变已经发生的事，不许把结尾往后推到下一章。\n"
            ),
        );
    }
    if ratio <= 0.98 {
        return (
            "缩减".into(),
            format!(
                "【这一章要缩减】原文 {old_words} 字，要压到 {words} 字左右（封顶 {ceiling} 字，含标点），\
得砍掉约 {} 字。\n\
先把非正文内容全部删掉（作者的话、求票求收藏、首发站点和网址、\
下一章预告、后续剧情安排、本章完、广告、成排的分隔线），\
这些不算在 {words} 字里面。\n\
然后在正文里砍：把同样的事写得更紧，合并重复的场面、\
压缩环境和外貌描写、把长对话收成一两句、删掉跟主线无关的支线和闲笔。\n\
但这一章发生过的事件一件都不能少，交回来必须是**完整的一章**：\
开头接住上一章，中间该发生的都发生，结尾照旧留钩子。\n\
**压缩不等于截断**：不许写到一半就停笔，不许把后半章的情节当成\
「要砍的字」直接扔掉、也不许挪到下一章去。宁可每一场都写得短，\
也不能少一场。\n",
                old_words - words
            ),
        );
    }
    (
        "字数基本不变".into(),
        format!(
            "【这一章字数基本不变】原文 {old_words} 字，目标 {words} 字（封顶 {ceiling} 字，含标点），\
不需要加也不需要砍。\n\
非正文内容（作者的话、求票、首发站点和网址、下一章预告、本章完、\
成排的分隔线）仍然要删掉，删掉之后不足的字数用正文补回来。\n\
除此之外只做作者要求的改动，要求里没提到的段落照原样保留，别顺手重写一遍。\n"
        ),
    )
}

/// 旧版 `novel_junk_hits`：返回 [("网址", N), …]，干净就是空。
pub fn junk_hits(body: &str) -> Vec<(String, usize)> {
    let regs = JUNK.get_or_init(|| vec![
        ("网址", Regex::new(r"(?i)(?:https?://|www\.|[\w-]+\.(?:com|net|org|xyz|cc|top|vip|info))").unwrap()),
        ("首发/转载声明", Regex::new(r"首发[：:]|转载自|转载至|出处[：:]|本书来自|请看最新章节|尽在[：:]|请记住本站|本站域名|手机版|无弹窗|笔趣阁").unwrap()),
        ("求票求收藏", Regex::new(r"求(?:月票|推荐票|收藏|订阅|打赏|关注|票|数据|全订)|点梗发电|前来乞讨|磕头|么么哒|加更条件").unwrap()),
        ("章节标记/预告", Regex::new(r"本章完|（完）|\(完\)|未完待续|下一章[:：]|后续的剧情安排|接下来的剧情|剧情安排分别|点击下一页|继续阅读|请收藏本站").unwrap()),
        ("作者插话", Regex::new(r"作者[：:作前]|作者的话|作者有话说|说点题外话|题外话[：:]|晚点更|今天先更|明天[一二三四五六日]更|小可爱们|各位读者").unwrap()),
    ]);
    regs.iter()
        .filter_map(|(label, rx)| {
            let n = rx.find_iter(body).count();
            (n > 0).then(|| (label.to_string(), n))
        })
        .collect()
}

/// 去标点（旧版 `_style_norm`）：空白＋标点全去掉，只留正文/字母数字。
pub fn is_punct(c: char) -> bool {
    c.is_whitespace() || "，。、；：？！“”‘’（）《》〈〉【】…—～·,.!?;:\"'()[]<>~-".contains(c)
}

pub fn norm(text: &str) -> String {
    text.chars().filter(|c| !is_punct(*c)).collect()
}

/// 归一化并记住每个字在原文的位置（查重复片段还原用）。
pub fn norm_map(text: &str) -> (String, Vec<usize>) {
    let mut s = String::new();
    let mut idx = Vec::new();
    for (i, ch) in text.chars().enumerate() {
        if !is_punct(ch) {
            s.push(ch);
            idx.push(i);
        }
    }
    (s, idx)
}

fn ell_chain(txt: &str) -> usize {
    ELL_RE
        .get_or_init(|| Regex::new(r"…+\s*[\u{4e00}-\u{9fff}]\s*…+").unwrap())
        .find_iter(txt)
        .count()
}

/// 旧版 `novel_self_repeat`：返回（复读位置占比, 最多重复次数, 循环起点字符下标）。
pub fn self_repeat(body: &str, gram: usize) -> (f64, usize, Option<usize>) {
    let (s, idx) = norm_map(body);
    let chars: Vec<char> = s.chars().collect();
    let total = chars.len().saturating_sub(gram) + 1;
    if chars.len() < gram || total < gram {
        return (0.0, 0, None);
    }
    let mut first: HashMap<String, usize> = HashMap::new();
    let mut cnt: HashMap<String, usize> = HashMap::new();
    let mut hits = 0usize;
    let mut onset = None;
    for i in 0..total {
        let g: String = chars[i..i + gram].iter().collect();
        if let Some(_prev) = first.get(&g) {
            *cnt.entry(g).or_insert(1) += 1;
            hits += 1;
            if onset.is_none() {
                onset = Some(idx[i]);
            }
        } else {
            first.insert(g, i);
        }
    }
    let worst = cnt.values().copied().max().unwrap_or(0);
    (hits as f64 / total.max(1) as f64, worst, onset)
}

/// 旧版 `novel_cut_loop`：从循环起点前最近的句读处砍掉。
pub fn cut_loop(body: &str, gram: usize) -> (String, usize) {
    let (rate, _worst, onset) = self_repeat(body, gram);
    let _ = rate;
    let chars: Vec<char> = body.chars().collect();
    let tail: String = chars[chars.len().saturating_sub(300)..].iter().collect();
    let mut onset = onset;
    if onset.is_none() && ell_chain(&tail) < ELL_CHAIN {
        return (body.to_string(), 0);
    }
    if onset.is_none() {
        let re = Regex::new(r"(?:…+\s*[\u{4e00}-\u{9fff}]\s*){2,}…+").unwrap();
        onset = re
            .find(body)
            .map(|m| body[..m.start()].chars().count())
            .or_else(|| Some(chars.len().saturating_sub(300)));
    }
    let onset = onset.unwrap_or(0);
    let head: String = chars[..onset.min(chars.len())].iter().collect();
    let cut_re = Regex::new(r"[。！？\n]").unwrap();
    let cut = cut_re
        .find_iter(&head)
        .last()
        .map(|m| m.end())
        .unwrap_or(head.len());
    let kept: String = body[..cut].trim_end().to_string();
    let n = body.chars().count().saturating_sub(kept.chars().count());
    (kept, n)
}

/// 旧版 `novel_tail_degenerate`：尾巴逐字退化，或者停在半句上。
pub fn tail_degenerate(body: &str) -> bool {
    if body.trim().is_empty() {
        return true;
    }
    let chars: Vec<char> = body.chars().collect();
    let tail: String = chars[chars.len().saturating_sub(300)..].iter().collect();
    if ell_chain(&tail) >= ELL_CHAIN {
        return true;
    }
    !Regex::new(r"[。！？…”』）)]\s*$")
        .unwrap()
        .is_match(body.trim_end())
}

/// 旧版 `novel_jargon_strip`：分镜表的备注词漏进正文——孤立成段的「直接接／第N场｜…」整行删掉，
/// 内嵌的（「（依据：」「转场：」）可能是作者自己写的，只报出来。→ (正文, 删了几行, 内嵌几处)
pub fn jargon_strip(body: &str) -> (String, usize, usize) {
    static LINE: OnceLock<Regex> = OnceLock::new();
    static ROW: OnceLock<Regex> = OnceLock::new();
    static INLINE: OnceLock<Regex> = OnceLock::new();
    let line_re = LINE.get_or_init(|| {
        Regex::new(r"^\s*[（(]?(直接接|紧接着|看不出来|没排|没定|没写)[)）]?[。.．]?\s*$").unwrap()
    });
    let row_re = ROW.get_or_init(|| Regex::new(r"^\s*第\d+场[｜|]").unwrap());
    let inline_re =
        INLINE.get_or_init(|| Regex::new(r"[（(]依据：|转场：|情绪词：|字数预算[：:]").unwrap());
    let mut keep: Vec<&str> = Vec::new();
    let (mut dropped, mut inline) = (0usize, 0usize);
    for p in body.split('\n') {
        if line_re.is_match(p) || row_re.is_match(p) {
            dropped += 1;
            continue;
        }
        inline += inline_re.find_iter(p).count();
        keep.push(p);
    }
    if dropped == 0 {
        return (body.to_string(), 0, inline);
    }
    let out = keep.join("\n");
    let out = Regex::new(r"\n{3,}")
        .unwrap()
        .replace_all(&out, "\n\n")
        .into_owned();
    (out, dropped, inline)
}

fn is_punct_char(c: char) -> bool {
    "。！？；：，、…—“”‘’（）《》〈〉【】!?.,;:-'\"".contains(c) || c == '\n' || c == '\r'
}

/// 旧版 `novel_punct_runs`：正文里一个标点都没有的长段（≥NOPUNCT_MIN 字）→ 字节区间列表。
pub fn punct_runs(body: &str) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let mut n = 0usize;
    for (i, ch) in body.char_indices() {
        if is_punct_char(ch) {
            if let Some(s) = start {
                if n >= NOPUNCT_MIN {
                    out.push((s, i));
                }
            }
            start = None;
            n = 0;
        } else {
            if start.is_none() {
                start = Some(i);
            }
            n += 1;
        }
    }
    if let Some(s) = start {
        if n >= NOPUNCT_MIN {
            out.push((s, body.len()));
        }
    }
    out
}

/// 旧版 `novel_punct_fix`：让模型只给无标点的长段补标点；程序核"去标点去空白后一字不差"才采纳。
/// → (正文, 修了几段, [没修成的段头])
pub fn punct_fix(body: &str, port: Option<u16>) -> (String, usize, Vec<String>) {
    let runs = punct_runs(body);
    let Some(port) = port else {
        return (body.to_string(), 0, Vec::new());
    };
    if runs.is_empty() {
        return (body.to_string(), 0, Vec::new());
    }
    let model = {
        let f = srv_info(port).file;
        if f.is_empty() { "local".to_string() } else { f }
    };
    let mut out = String::new();
    let mut fixed = 0usize;
    let mut bad: Vec<String> = Vec::new();
    let mut pos = 0usize;
    for (s, e) in runs {
        let seg = &body[s..e];
        let prompt = format!(
            "下面这一段文字里一个标点都没有。请只在需要的地方补上标点\
（逗号、句号、引号等），一个字不改、不删、不加词，也不要换行。\
只输出补好标点后的这一段。\n\n【这一段】\n{seg}"
        );
        let max_tokens = seg.chars().count() as u64 * 2 + 64;
        let new = chat(
            port,
            &prompt,
            "你是标点校对。只补标点，不改字。",
            max_tokens,
            0.0,
            &model,
        )
        .map(|r| r.text.trim().to_string())
        .unwrap_or_default();
        if !new.is_empty() && norm(&new) == norm(seg) {
            out.push_str(&body[pos..s]);
            out.push_str(&new);
            pos = e;
            fixed += 1;
        } else {
            bad.push(seg.chars().take(20).collect());
        }
    }
    out.push_str(&body[pos..]);
    (out, fixed, bad)
}

/// 旧版 `novel_state_people`：人物状态.md → [{name,sex,age,role,place,desc}]。
/// 认三种：新格式「## 姓名」＋「- 身份：/位置：/状态：」；旧格式「姓名｜身份｜位置｜描述」；
/// 「- 姓名（身份）：描述」。认不出返回空表。
pub fn state_people(state_txt: &str) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let h2_re = Regex::new(r"^##\s+(.+)$").unwrap();
    let mut secs: Vec<(String, Vec<String>)> = Vec::new();
    let mut cur: Option<(String, Vec<String>)> = None;
    for ln in state_txt.split('\n') {
        if let Some(c) = h2_re.captures(ln) {
            if let Some(s) = cur.take() {
                secs.push(s);
            }
            cur = Some((c[1].trim().to_string(), Vec::new()));
        } else if let Some((_, body)) = cur.as_mut() {
            body.push(ln.to_string());
        }
    }
    if let Some(s) = cur.take() {
        secs.push(s);
    }
    if !secs.is_empty() {
        let kv_re = Regex::new(r"^[-*·]\s*([^：:]{1,10})[：:]\s*(.*)$").unwrap();
        let item_re = Regex::new(r"^[-*·]\s*\[").unwrap();
        let item_strip = Regex::new(r"^[-*·]\s*").unwrap();
        for (head, body) in secs {
            let mut name: String = head.trim().chars().take(20).collect();
            let (mut sex, mut role, mut place, mut age) =
                (String::new(), String::new(), String::new(), String::new());
            let mut facts: Vec<String> = Vec::new();
            let mut extra: Vec<String> = Vec::new();
            for ln in &body {
                let t = ln.trim();
                if t.is_empty() {
                    continue;
                }
                if let Some(c) = kv_re.captures(t) {
                    let k = c[1].trim();
                    let v = c[2].trim();
                    match k {
                        "姓名" | "名字" => {
                            if !v.is_empty() {
                                name = v.to_string();
                            }
                        }
                        "性别" => sex = v.to_string(),
                        "年龄" => age = v.to_string(),
                        "身份" | "角色" => role = v.to_string(),
                        "位置" | "地点" | "当前所在地" => place = v.to_string(),
                        "状态" | "状态事实" => {
                            if !v.is_empty() {
                                facts.push(v.to_string());
                            }
                        }
                        _ => extra.push(v.to_string()),
                    }
                } else if item_re.is_match(t) {
                    facts.push(item_strip.replace(t, "").to_string());
                } else if !t.starts_with('#') {
                    extra.push(t.to_string());
                }
            }
            if !name.is_empty() {
                let mut desc: Vec<String> = facts;
                desc.extend(extra);
                let desc: String = desc.join("；").chars().take(500).collect();
                out.push(json!({"name": name, "sex": sex, "age": age, "role": role, "place": place, "desc": desc}));
            }
        }
        return out;
    }
    let sex_re = Regex::new(r"^(男|女|雄性|雌性|双性)$").unwrap();
    let paren_re =
        Regex::new(r"^([^\s（(:：]{1,8})\s*[（(]([^）)]{1,12})[）)]\s*[:：]\s*(.*)$").unwrap();
    for ln in state_txt.split('\n') {
        let t = ln
            .trim()
            .trim_start_matches(['-', '*', '·', '、', '#', ' '])
            .trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        let cells: Vec<String> = t.split(['｜', '|']).map(|x| x.trim().to_string()).collect();
        if cells.len() >= 2
            && (1..=8).contains(&cells[0].chars().count())
            && !cells[0].contains('：')
        {
            let mut cells = cells;
            let mut sex = String::new();
            if cells.len() >= 3 && sex_re.is_match(&cells[1]) {
                sex = cells[1].clone();
                cells = std::iter::once(cells[0].clone())
                    .chain(cells[2..].iter().cloned())
                    .collect();
            }
            out.push(json!({
                "name": cells[0],
                "sex": sex,
                "role": cells.get(1).cloned().unwrap_or_default(),
                "place": cells.get(2).cloned().unwrap_or_default(),
                "desc": if cells.len() > 3 { cells[3..].join("｜") } else { String::new() }
            }));
            continue;
        }
        if let Some(c) = paren_re.captures(t) {
            out.push(
                json!({"name": c[1].trim(), "role": c[2].trim(), "place": "", "desc": c[3].trim()}),
            );
        }
    }
    out
}

fn inflight() -> &'static Mutex<HashMap<u16, Vec<(u64, TcpStream)>>> {
    INFLIGHT.get_or_init(|| Mutex::new(HashMap::new()))
}

/// 旧版 `novel_cancel`：把这个端口上**所有**在飞连接都关掉（llama-server 发现客户端断开就停 slot）。
pub fn cancel(port: u16) -> usize {
    let bucket = {
        let mut m = inflight().lock().unwrap();
        m.remove(&port).unwrap_or_default()
    };
    let mut n = 0;
    for (_, s) in bucket {
        if s.shutdown(std::net::Shutdown::Both).is_ok() {
            n += 1;
        }
    }
    n
}

/// 取消正在跑的任务时用：不分端口，关掉所有在飞的模型连接（服务端发现客户端断开即停）。
pub fn cancel_all() -> usize {
    let buckets = {
        let mut m = inflight().lock().unwrap();
        std::mem::take(&mut *m)
    };
    let mut n = 0;
    for (_, v) in buckets {
        for (_, s) in v {
            if s.shutdown(std::net::Shutdown::Both).is_ok() {
                n += 1;
            }
        }
    }
    n
}

pub fn inflight_count() -> usize {
    inflight().lock().unwrap().values().map(|v| v.len()).sum()
}

fn read_http(stream: &mut TcpStream, deadline: Duration) -> Result<(u16, String), String> {
    let start = Instant::now();
    let mut buf = Vec::new();
    let mut chunk = [0u8; 65536];
    loop {
        if start.elapsed() > deadline {
            return Err("等模型回答超时".into());
        }
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&chunk[..n]);
                if let Some(pos) = find_headers_end(&buf) {
                    let head = String::from_utf8_lossy(&buf[..pos]).to_ascii_lowercase();
                    if head.contains("transfer-encoding: chunked") {
                        if let Some(body) = decode_chunked(&buf[pos + 4..]) {
                            return finish_parse(&buf[..pos], body);
                        }
                    } else if let Some(len) = content_length(&head) {
                        if buf.len() >= pos + 4 + len {
                            return finish_parse(&buf[..pos], buf[pos + 4..pos + 4 + len].to_vec());
                        }
                    }
                }
            }
            Err(e)
                if e.kind() == std::io::ErrorKind::WouldBlock
                    || e.kind() == std::io::ErrorKind::TimedOut =>
            {
                continue;
            }
            Err(e) => return Err(format!("读回答失败：{e}")),
        }
    }
    let pos = find_headers_end(&buf).ok_or_else(|| "模型回的东西不像 HTTP".to_string())?;
    finish_parse(&buf[..pos], buf[pos + 4..].to_vec())
}

fn find_headers_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4).position(|w| w == b"\r\n\r\n")
}

fn content_length(head: &str) -> Option<usize> {
    head.lines()
        .find_map(|l| l.strip_prefix("content-length:"))
        .and_then(|v| v.trim().parse().ok())
}

fn finish_parse(head: &[u8], body: Vec<u8>) -> Result<(u16, String), String> {
    let text = String::from_utf8_lossy(head);
    let status = text
        .split_whitespace()
        .nth(1)
        .and_then(|n| n.parse::<u16>().ok())
        .ok_or_else(|| "模型回的东西不像 HTTP".to_string())?;
    Ok((status, String::from_utf8_lossy(&body).into_owned()))
}

fn decode_chunked(mut data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        let pos = data.windows(2).position(|w| w == b"\r\n")?;
        let line = String::from_utf8_lossy(&data[..pos]);
        let size = usize::from_str_radix(line.trim().split(';').next()?.trim(), 16).ok()?;
        data = &data[pos + 2..];
        if size == 0 {
            return Some(out);
        }
        if data.len() < size + 2 {
            return None;
        }
        out.extend_from_slice(&data[..size]);
        data = &data[size + 2..];
    }
}

fn http_post(
    port: u16,
    path: &str,
    body: &str,
    timeout: Duration,
) -> Result<(u16, String), String> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_millis(4000))
        .map_err(|e| format!("连 127.0.0.1:{port} 失败：{e}"))?;
    let req = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\
Content-Type: application/json\r\nContent-Length: {}\r\nAccept: */*\r\n\r\n{}",
        body.as_bytes().len(),
        body
    );
    s.write_all(req.as_bytes())
        .map_err(|e| format!("发请求失败：{e}"))?;
    s.set_read_timeout(Some(Duration::from_millis(1500)))
        .map_err(|e| format!("设超时失败：{e}"))?;
    let key = KEY.fetch_add(1, Ordering::SeqCst);
    let clone = s.try_clone().map_err(|e| format!("复制连接失败：{e}"))?;
    inflight()
        .lock()
        .unwrap()
        .entry(port)
        .or_default()
        .push((key, clone));
    let got = read_http(&mut s, timeout);
    let mut m = inflight().lock().unwrap();
    if let Some(v) = m.get_mut(&port) {
        v.retain(|(k, _)| *k != key);
        if v.is_empty() {
            m.remove(&port);
        }
    }
    drop(m);
    let _ = s.shutdown(std::net::Shutdown::Both);
    got
}

/// 旧版 `_server_model_id(port)` 等从服务状态读出来的那几个字段。
pub fn srv_info(port: u16) -> SvcInfo {
    let p = Paths::detect();
    if let Some(rm) = crate::remote::find_by_port(&p, port) {
        return SvcInfo {
            engine: "remote".to_string(),
            path: String::new(),
            file: rm.model.clone(),
            model_id: rm.model.clone(),
        };
    }
    let (st, _) = store::load_state(&p.state());
    match st.servers.get(&port.to_string()) {
        Some(r) => SvcInfo {
            engine: r.engine.clone(),
            path: r.path.clone(),
            file: r.file.clone(),
            model_id: r.model_id.clone().unwrap_or_default(),
        },
        None => SvcInfo::default(),
    }
}

/// 旧版 `_is_gguf_qwen4`：Qwen4 的 GGUF 要求 enable_thinking 与 reasoning_effort 成对出现。
pub fn is_gguf_qwen4(info: &SvcInfo) -> bool {
    if info.engine == "strata" {
        return false;
    }
    let p = if !info.path.is_empty() {
        info.path.clone()
    } else {
        info.file.clone()
    }
    .to_lowercase();
    p.ends_with(".gguf") && p.contains("qwen4")
}

/// 旧版 `_qwen4_srv`：model_id 优先，其次文件名里带 qwen4。
pub fn is_qwen4(info: &SvcInfo) -> bool {
    let mid = if !info.model_id.is_empty() {
        info.model_id.clone()
    } else {
        info.file.clone()
    };
    mid.to_lowercase().contains("qwen4")
}

/// 旧版 `novel_sampling`：Qwen4 官方采样档（思考 1.0/.95/20/0；非思考 0.7/.80/20/1.5）。
/// 其它模型原样用调用方的 temperature、不追加字段。
pub fn sampling(info: &SvcInfo, temperature: f64, think: Option<bool>) -> (f64, ChatOpts) {
    if info.engine == "remote" {
        return (
            temperature,
            ChatOpts {
                think,
                presence_penalty: Some(0.5),
                ..Default::default()
            },
        );
    }
    if !is_qwen4(info) {
        return (
            temperature,
            ChatOpts {
                think,
                ..Default::default()
            },
        );
    }
    let on = think.unwrap_or(THINK_DEFAULT);
    if on {
        (
            1.0,
            ChatOpts {
                think,
                remote_think: None,
                top_p: Some(0.95),
                top_k: Some(20),
                presence_penalty: Some(0.0),
            },
        )
    } else {
        (
            0.7,
            ChatOpts {
                think,
                remote_think: None,
                top_p: Some(0.80),
                top_k: Some(20),
                presence_penalty: Some(1.5),
            },
        )
    }
}

/// 旧版 `novel_chat` 的请求体：按引擎套参数（Basalt 用顶层 reasoning_effort；Qwen4 GGUF 两个都带；
/// Strata 认 model_id 且 stop 最多 4 条）。
pub fn chat_payload(
    info: &SvcInfo,
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
    model: &str,
    opts: &ChatOpts,
) -> Value {
    let on = opts.think.unwrap_or(THINK_DEFAULT);
    let mut p = json!({
        "model": if info.model_id.is_empty() { model } else { info.model_id.as_str() },
        "stream": false,
        "temperature": temperature,
        "max_tokens": max_tokens,
        "stop": if info.model_id.is_empty() { json!(ROLE_STOPS) } else { json!(&ROLE_STOPS[..4]) },
        "repeat_penalty": REPEAT_PENALTY,
        "repeat_last_n": REPEAT_LAST_N,
        "messages": [
            {"role": "system", "content": system},
            {"role": "user", "content": user}
        ]
    });
    let mut ctk: Option<Value> = Some(json!({"enable_thinking": on}));
    let mut reason: Option<&str> = None;
    if info.engine == "basalt" {
        reason = Some(if on { "high" } else { "none" });
        ctk = None;
    } else if is_gguf_qwen4(info) {
        ctk = Some(
            json!({"enable_thinking": on, "reasoning_effort": if on { "high" } else { "off" }}),
        );
    }
    if let Some(c) = ctk {
        p["chat_template_kwargs"] = c;
    }
    if let Some(r) = reason {
        p["reasoning_effort"] = json!(r);
    }
    if let Some(v) = opts.top_p {
        p["top_p"] = json!(v);
    }
    if let Some(v) = opts.top_k {
        p["top_k"] = json!(v);
    }
    if let Some(v) = opts.presence_penalty {
        p["presence_penalty"] = json!(v);
    }
    p
}

/// 发一次聊天补全；失败按旧版原话报（HTTP 500 的上下文池占满要翻成中文）。
pub fn chat(
    port: u16,
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
    model: &str,
) -> Result<Chat, String> {
    chat_opt(
        port,
        user,
        system,
        max_tokens,
        temperature,
        model,
        ChatOpts::default(),
    )
}

pub fn chat_opt(
    port: u16,
    user: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
    model: &str,
    opts: ChatOpts,
) -> Result<Chat, String> {
    let paths = Paths::detect();
    if let Some(rm) = crate::remote::find_by_port(&paths, port) {
        return crate::remote::chat(&rm, user, system, max_tokens, temperature, model, &opts);
    }
    let info = srv_info(port);
    let payload = chat_payload(&info, user, system, max_tokens, temperature, model, &opts);
    let body = serde_json::to_string(&payload).map_err(|e| format!("拼请求失败：{e}"))?;
    let t0 = Instant::now();
    let (status, body) = http_post(
        port,
        "/v1/chat/completions",
        &body,
        Duration::from_secs(3600),
    )?;
    if status != 200 {
        let detail: String = body.chars().take(200).collect();
        let low = detail.to_ascii_lowercase();
        if low.contains("context size") || status == 500 {
            return Err(format!(
                "这个服务的上下文池被占满了（HTTP {status}：{}）。它是一张统一 KV 池，\
前面几次的提示词缓存还赖在里面，新请求挤不进去。把这个服务停止再运行一次就清空了；\
要长期不撞，就换 ctx 更大的模型。",
                detail.trim().chars().take(120).collect::<String>()
            ));
        }
        return Err(format!("模型回 HTTP {status}：{}", detail.trim()));
    }
    let v: Value = serde_json::from_str(&body).map_err(|e| format!("模型回的不是 JSON：{e}"))?;
    let ch = v.get("choices").and_then(|c| c.get(0)).ok_or_else(|| {
        format!(
            "模型回答里没有 choices：{}",
            body.chars().take(200).collect::<String>()
        )
    })?;
    let raw = ch
        .get("message")
        .and_then(|m| m.get("content"))
        .and_then(|s| s.as_str())
        .unwrap_or("");
    let reasoning = ch
        .get("message")
        .and_then(|m| m.get("reasoning_content"))
        .and_then(|s| s.as_str())
        .unwrap_or("");
    let (text, think, leak) = clean(raw);
    let usage = v.get("usage").cloned().unwrap_or_else(|| json!({}));
    Ok(Chat {
        think_only: think && text.is_empty(),
        text,
        finish: ch
            .get("finish_reason")
            .and_then(|s| s.as_str())
            .unwrap_or("")
            .to_string(),
        secs: t0.elapsed().as_secs_f64(),
        tokens: usage
            .get("completion_tokens")
            .and_then(|x| x.as_u64())
            .unwrap_or(0),
        prompt_tokens: usage
            .get("prompt_tokens")
            .and_then(|x| x.as_u64())
            .unwrap_or(0),
        reasoning_len: reasoning.chars().count(),
        role_leak: leak,
    })
}

/// 旧版 `novel_chat_prose`：写正文、润正文这一类调用——Qwen4 端点按模型卡换采样档，其它模型原参数。
pub fn chat_prose(
    port: u16,
    prompt: &str,
    system: &str,
    max_tokens: u64,
    temperature: f64,
    think: Option<bool>,
) -> Result<Chat, String> {
    let info = srv_info(port);
    let (t, opts) = sampling(&info, temperature, think);
    let model = if info.file.is_empty() {
        "local".to_string()
    } else {
        info.file.clone()
    };
    chat_opt(port, prompt, system, max_tokens, t, &model, opts)
}

pub fn blank_reason(r: &Chat) -> &'static str {
    if r.think_only {
        "模型把输出预算全花在思考块上，正文一个字没写"
    } else if r.role_leak {
        "模型整段回复都是越界的角色标记（自己扮用户往下问），截掉之后就空了"
    } else {
        "模型一个字都没交回来（它自己就停了，不是预算不够）"
    }
}

pub mod rt;
pub use rt::*;

pub mod common;
pub use common::*;

pub mod n01;
pub mod n02;
pub mod n03;
pub mod n04;
pub mod n05;
pub mod n06;
pub mod n07;
pub mod n08;
pub mod n09;
pub mod n10;
pub mod n11;
pub mod n12;
pub mod n13;
pub mod n14;
pub mod n15;
pub mod n16;
pub mod n17;
pub mod n18;
pub use n01::*;
pub use n02::*;
pub use n03::*;
pub use n04::*;
pub use n05::*;
pub use n06::*;
pub use n07::*;
pub use n08::*;
pub use n09::*;
pub use n10::*;
pub use n11::*;
pub use n12::*;
pub use n13::*;
pub use n14::*;
pub use n15::*;
pub use n16::*;
pub use n17::*;
pub use n18::*;
pub mod n19;
pub use n19::*;
pub mod n20;
pub use n20::*;
pub mod n21;
pub use n21::*;
pub mod n22;
pub use n22::*;
pub mod n23;
pub use n23::*;
pub mod n24;
pub use n24::*;
pub mod n25;
pub use n25::*;

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sb-novel-{}-{tag}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn 人物状态认三种格式() {
        let new_fmt = "## 林远\n- 性别：男\n- 年龄：46\n- 身份：父亲\n- 位置：主卧\n- 状态：在书房\n\n## 小夏\n- 性别：女\n- 身份：女儿\n";
        let ppl = state_people(new_fmt);
        assert_eq!(ppl.len(), 2);
        assert_eq!(ppl[0]["name"], "林远");
        assert_eq!(ppl[0]["sex"], "男");
        assert_eq!(ppl[0]["age"], "46");
        assert_eq!(ppl[0]["role"], "父亲");
        assert_eq!(ppl[0]["place"], "主卧");
        assert!(ppl[0]["desc"].as_str().unwrap().contains("在书房"));
        let old_fmt = "林远｜男｜父亲｜主卧｜描述一\n小夏｜女儿｜医院\n- 小满（儿子）：在客厅\n";
        let ppl2 = state_people(old_fmt);
        assert_eq!(ppl2[0]["name"], "林远");
        assert_eq!(ppl2[0]["sex"], "男");
        assert_eq!(ppl2[0]["role"], "父亲");
        assert_eq!(ppl2[1]["name"], "小夏");
        assert_eq!(ppl2[1]["role"], "女儿");
        assert_eq!(ppl2[1]["place"], "医院");
        assert_eq!(ppl2[2]["name"], "小满");
        assert_eq!(ppl2[2]["role"], "儿子");
    }
}
