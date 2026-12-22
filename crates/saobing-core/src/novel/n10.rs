//! 旧版 llama-console.py 9410–10761 的逐函数迁移。
use super::*;
use crate::cast as cast_mod;
use crate::style as style_mod;
use regex::Regex;
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

// ---------------------------------------------------------------- 本片常量（旧版 9366–9603 段）

/// 旧版 `NOVEL_SKILL_FILE`：本地模型写作技能文件名。
const NOVEL_SKILL_FILE: &str = "写作技能.md";
/// 远程模型专用写作技能文件名（与本地分开，默认模板未针对远程调试）。
const NOVEL_SKILL_FILE_REMOTE: &str = "写作技能-远程.md";

/// 本书文笔和文风文件名（兼容旧名「文笔格式.md」）。
const NOVEL_STYLE_FILE: &str = "文笔和文风.md";
const NOVEL_STYLE_FILE_LEGACY: &str = "文笔格式.md";

/// 旧版 `NOVEL_SKILL_DEFAULT`：默认的全局写作技能。
const NOVEL_SKILL_DEFAULT: &str = r#"# 写作技能（工坊每次动笔都读这一份，你可以直接改）

## 1 一场戏至少做两件事
只写景、只交代、只推进一件事的段落，并进别的场或压成一两句。
每一场同时做两件：推进一件事 ＋ 让一个人的想法或关系变一点。
情绪有变化的时刻才写成场景（实时、有动作有对话）；过渡、走路、回想、重复的日常一律概述。
同一件事不许在一章里演两遍，第二遍只能一句话带过。

## 2 张力来自差，不是来自事多
动笔前先想：读者已经知道什么、还怕什么、这一场故意不告诉他什么。
关键信息晚点给，先让人想要再给；最重要的事实放在一场戏的后半。
一场戏可以在冲突落地之前结束，把那个没解决的节拍带进下一场。

## 3 人物是矛盾
他想要的、他真正需要的、他实际做的，三样不许同向。
心里想的和嘴上说的留落差：人只说他说得起的话，说不出口的那部分才是戏。
用一个具体的、稍微不对劲的小习惯写人，别用形容词概括性格。

## 4 物件带记忆
反复出现的物件（收据、印章、钥匙、表）属性写定就不许变：
颜色、数目、日期、归属，前后必须一致，不许这一处是蓝的那一处是红的。
它再出现时要带上之前的分量，不是重新介绍一遍。

## 5 谁在说话必须清楚
对着爸爸说话不许说「我爸」，要说「你」；旁白不许把女儿的话写成父亲的口吻。
一段只跟一个人的视角，不许这一段在他脑子里、下一段突然全知。
对话标签只用「说」「问」。

## 6 句子
抽象心情换成看得见的动作：「她很难过」→「她关着灯坐着，没吃饭」。
砍掉解释前一个词的那个词（「冰冷的寒风」留一个）。
重量放句末；长段之后接一个短句。

## 7 章末钩子
钩子是一个读者开局不知道自己有的问题，不是写景收尾。
不许用「小镇显得格外安静又冷清」这类风景句当最后一句，把钩子冲掉。

## 8 情绪不贴标签
情绪不贴标签：正文里不许写出『松／紧／沉』这类心情词本身，用动作、生理反应、环境把它演出来。
"#;

// ---------------------------------------------------------------- 小工具

/// 旧版 `len(re.sub(r"\s", "", s or ""))`。

fn vf(v: &Value) -> f64 {
    v.as_f64()
        .or_else(|| v.as_i64().map(|x| x as f64))
        .or_else(|| v.as_u64().map(|x| x as f64))
        .unwrap_or(0.0)
}

/// 旧版 `re.search(tag + '(.*?)(?=stop|\Z)', text, re.S)`：从 tag 后取到最近一个 stop 或结尾。
fn section_between(text: &str, tag: &str, stops: &[&str]) -> Option<String> {
    let start = text.find(tag)? + tag.len();
    let rest = &text[start..];
    let mut end = rest.len();
    for s in stops {
        if let Some(p) = rest.find(s) {
            if p < end {
                end = p;
            }
        }
    }
    Some(rest[..end].trim().to_string())
}

/// 通过 cast::card_blocks 拆「## 姓名」/旧行格式；返回 (blocks, order)。
fn card_blocks(txt: &str) -> (Vec<(String, String)>, Vec<String>) {
    let cb = cast_mod::card_blocks(txt);
    (cb.blocks, cb.order)
}

fn cb_get<'a>(blocks: &'a [(String, String)], k: &str) -> Option<&'a str> {
    blocks.iter().find(|(n, _)| n == k).map(|(_, b)| b.as_str())
}

fn lifecycle_re() -> &'static Regex {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\[(进行中|未开始|已终结|不可逆)\]").unwrap())
}

fn lifecycle_lead_re() -> &'static Regex {
    static RE: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^\[(进行中|未开始|已终结|不可逆)\]\s*").unwrap())
}

// ---------------------------------------------------------------- 写作技能

fn skill_file_name(remote: bool) -> &'static str {
    if remote {
        NOVEL_SKILL_FILE_REMOTE
    } else {
        NOVEL_SKILL_FILE
    }
}

fn current_is_remote_model() -> bool {
    crate::novel::srv_info(cur_port()).engine == "remote"
}

fn remote_skill_notice() -> &'static str {
    "> 远程模型专用 Skill：尚未针对远程模型调试过，请按你实际使用的远程厂商/模型自行修改适配。\n\n"
}

fn remote_skill_default() -> String {
    let local_default = NOVEL_SKILL_DEFAULT
        .trim_start_matches("# 写作技能（工坊每次动笔都读这一份，你可以直接改）")
        .trim_start();
    format!(
        "# 写作技能（远程模型版）\n\n{}{}\n",
        remote_skill_notice(),
        local_default
    )
}

fn remote_skill_seed() -> String {
    let g = novel_root().join(NOVEL_SKILL_FILE);
    if g.is_file() {
        let cur = _read(&g);
        if !cur.trim().is_empty() {
            if cur.contains("远程模型专用 Skill") {
                return cur;
            }
            return format!(
                "# 写作技能（远程模型版）\n\n{}{}",
                remote_skill_notice(),
                cur.trim_start()
            );
        }
    }
    remote_skill_default()
}

fn ensure_remote_skill_default() -> String {
    let gr = novel_root().join(NOVEL_SKILL_FILE_REMOTE);
    if !gr.is_file() {
        let _ = std::fs::create_dir_all(novel_root());
        let txt = remote_skill_seed();
        let _ = _write(&gr, &txt);
    }
    String::new()
}

/// 写作技能是软件级全局 Skill：远程模型走独立的「写作技能-远程.md」，不跟本地 Skill 混用。
/// 每本书自己的只有「文笔和文风.md」（旧「文笔格式.md」兼容读取），不再从书目录覆盖写作技能。
pub fn novel_skill_path_for(_name: &str, remote: bool) -> (PathBuf, String) {
    let file = skill_file_name(remote);
    (novel_root().join(file), "全局".to_string())
}

pub fn novel_skill_path(name: &str) -> (PathBuf, String) {
    novel_skill_path_for(name, current_is_remote_model())
}

/// 旧版 `novel_skill_block`：→ (注入提示词用的文本块, info{chars,src,created,path,remote,file})。
pub fn novel_skill_block(name: &str, create: bool) -> (String, Value) {
    let remote = current_is_remote_model();
    let (p, src) = novel_skill_path_for(name, remote);
    let mut txt = _read(&p);
    let mut created = false;
    let mut p = p;
    let mut src = src;
    if txt.trim().is_empty() && create {
        let g = novel_root().join(skill_file_name(remote));
        let _ = std::fs::create_dir_all(novel_root());
        let seed = if remote {
            remote_skill_seed()
        } else {
            NOVEL_SKILL_DEFAULT.to_string()
        };
        match _write(&g, &seed) {
            Ok(()) => {
                txt = seed.trim().to_string();
                p = g.clone();
                src = "全局".to_string();
                created = true;
                act_log(
                    "小说工坊",
                    &format!(
                        "‖ 写作技能文件已生成：{}（可以直接改，改完下一章就按新的写）",
                        g.display()
                    ),
                );
            }
            Err(e) => {
                act_log("小说工坊", &format!("‖ 写作技能文件没能生成：{}", e));
            }
        }
    }
    if txt.trim().is_empty() {
        return (
            String::new(),
            json!({"chars": 0, "src": "没有", "created": false, "path": p.display().to_string(), "remote": remote, "file": skill_file_name(remote)}),
        );
    }
    if !name.is_empty() {
        let sty = novel_style_text(name);
        if !sty.is_empty() {
            txt = format!(
                "{}\n\n【本书文笔和文风——这一本书自己的文笔格式（分段/断句/用词）与原作者文风（叙事腔调/气质/节奏/对话味道），必须照它】\n{}",
                txt, sty
            );
        }
    }
    let info = json!({
        "chars": nws(&txt),
        "src": src,
        "created": created,
        "path": p.display().to_string(),
        "remote": remote,
        "file": skill_file_name(remote)
    });
    (format!("【写作技能——每一场都照这个写】\n{}\n\n", txt), info)
}

/// 列出小说工坊会用到的全部 Skill / 文笔和文风文件（全局 + 每本书；本地/远程分开）。
pub fn skill_files_list() -> Vec<Value> {
    let root = novel_root();
    let _ = std::fs::create_dir_all(&root);
    let _ = ensure_remote_skill_default();
    let mut out: Vec<Value> = Vec::new();
    let mut push = |scope: &str,
                    book: &str,
                    model: &str,
                    kind: &str,
                    path: PathBuf,
                    remote: Option<bool>,
                    note: &str| {
        let exists = path.is_file();
        let chars = if exists { nws(&_read(&path)) } else { 0 };
        let file = path
            .file_name()
            .map(|x| x.to_string_lossy().into_owned())
            .unwrap_or_default();
        out.push(json!({
            "scope": scope,
            "book": book,
            "model": model,
            "kind": kind,
            "file": file,
            "path": path.display().to_string(),
            "exists": exists,
            "chars": chars,
            "remote": remote,
            "note": note,
        }));
    };
    push(
        "全局",
        "",
        "本地模型",
        "写作技能",
        root.join(NOVEL_SKILL_FILE),
        Some(false),
        "软件级本地模型写作 Skill；写章/改章/润色使用",
    );
    push(
        "全局",
        "",
        "远程模型",
        "写作技能",
        root.join(NOVEL_SKILL_FILE_REMOTE),
        Some(true),
        "软件级远程模型写作 Skill；默认模板尚未调试，请自行修改适配",
    );
    out
}

fn skill_path_checked(path: &str) -> Result<PathBuf, String> {
    use std::path::Component;
    let p = PathBuf::from(path);
    let root = novel_root();
    if p.components().any(|c| matches!(c, Component::ParentDir)) || !p.starts_with(&root) {
        return Err("只能在小说目录内操作 Skill/文笔和文风文件".to_string());
    }
    let fname = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
    if !matches!(
        fname,
        NOVEL_SKILL_FILE | NOVEL_SKILL_FILE_REMOTE | NOVEL_STYLE_FILE | NOVEL_STYLE_FILE_LEGACY
    ) {
        return Err("不是允许的 Skill/文笔和文风文件".to_string());
    }
    let rel: Vec<_> = p
        .strip_prefix(&root)
        .map(|x| x.components().collect())
        .unwrap_or_default();
    if rel.is_empty() || rel.len() > 2 {
        return Err("Skill/文笔文件路径层级不对".to_string());
    }
    Ok(p)
}

pub fn skill_file_read(path: &str) -> Result<String, String> {
    let p = skill_path_checked(path)?;
    if !p.is_file() {
        return Ok(String::new());
    }
    Ok(_read(&p))
}

pub fn skill_file_write(path: &str, text: &str) -> Result<String, String> {
    let p = skill_path_checked(path)?;
    if let Some(par) = p.parent() {
        std::fs::create_dir_all(par).map_err(|e| format!("建目录失败：{e}"))?;
    }
    _write(&p, text).map_err(|e| format!("保存失败：{e}"))?;
    Ok(format!("已保存 {}（{} 字）", p.display(), nws(text)))
}

/// 旧版 `novel_style_para_rules`：只取 文笔和文风.md 里「## 分段与断句（整理专用）」那一节。
pub fn novel_style_para_rules(name: &str) -> String {
    let txt = novel_style_text(name);
    if txt.is_empty() {
        return String::new();
    }
    let head_re = Regex::new(r"(?m)^##\s*分段与断句[^\n]*\n").unwrap();
    let Some(hm) = head_re.find(&txt) else {
        return String::new();
    };
    let rest = &txt[hm.end()..];
    let next_re = Regex::new(r"(?m)^##\s").unwrap();
    let cut = next_re.find(rest).map(|m| m.start()).unwrap_or(rest.len());
    rest[..cut].trim().to_string()
}

// ---------------------------------------------------------------- 文笔和文风

/// 本书文笔和文风的读写路径（新文件不存在时兼容读取旧「文笔格式.md」）。
pub fn novel_style_existing_path(name: &str) -> Option<std::path::PathBuf> {
    let d = _novel_dir(name);
    let np = d.join(NOVEL_STYLE_FILE);
    if np.is_file() {
        return Some(np);
    }
    let lp = d.join(NOVEL_STYLE_FILE_LEGACY);
    if lp.is_file() {
        return Some(lp);
    }
    None
}

/// 写入本书文笔和文风，写前备份当前文件（新/旧路径都算）。
pub fn novel_style_save_text(name: &str, text: &str) -> Result<std::path::PathBuf, String> {
    let d = _novel_dir(name);
    if let Some(old) = novel_style_existing_path(name) {
        let bak_dir = d.join("回收站/修改前/记忆卡");
        let _ = std::fs::create_dir_all(&bak_dir);
        let ts = stamp_short();
        let _ = std::fs::copy(&old, bak_dir.join(format!("文笔和文风.{}.md", ts)));
    }
    let path = d.join(NOVEL_STYLE_FILE);
    _write(&path, text)?;
    Ok(path)
}

/// 本书当前保存的文笔和文风文本；兼容旧「文笔格式.md」，没有则返回空串。
pub fn novel_style_text(name: &str) -> String {
    match novel_style_existing_path(name) {
        Some(p) => _read(&p).trim().to_string(),
        None => String::new(),
    }
}

/// 排大纲/章节计划时注入的本书文笔和文风块；没有时返回空串。
pub fn novel_style_prompt_block(name: &str) -> String {
    let t = novel_style_text(name);
    if t.is_empty() {
        String::new()
    } else {
        format!(
            "【本书文笔和文风（作者已确认；排大纲/章节计划的用词、句长、叙述腔调、节奏和题材味道也按这份来，不要改成通用模板）】\n{}\n\n",
            t
        )
    }
}

/// 文笔确认弹窗回调：参数是 propose 的 data（current/optimized/flaws），返回 {choice:"original"|"optimized", text:"编辑后的内容"}；None=取消。
pub type StyleCb<'a> = &'a dyn Fn(&Value) -> Option<Value>;

/// 旧版 `novel_style_profile_propose`：读最近几章，产出三段，不写盘。→ (ok, data, msg)。
pub fn novel_style_profile_propose(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> (bool, Option<Value>, String) {
    let _d = _novel_dir(name);
    let chs = novel_chapters(name);
    if chs.is_empty() {
        return (
            false,
            None,
            format!("《{}》还没有章节，没法总结文笔和文风", name),
        );
    }
    progress("正在读这本书最近的章节，总结文笔和文风…", 0.2);
    let start = chs.len().saturating_sub(5);
    let joined = chs[start..]
        .iter()
        .map(|p| _read(p))
        .collect::<Vec<_>>()
        .join("\n\n");
    let sample = tail_n(&joined, 30000);
    let st = novel_style_stats(&sample);
    let nl_re = Regex::new(r"\n+").unwrap();
    let paras: Vec<String> = nl_re
        .split(&sample)
        .filter(|x| !x.trim().is_empty())
        .map(|x| ws_re().replace_all(x, "").into_owned())
        .collect();
    let max_para = paras.iter().map(|x| ch_len(x)).max().unwrap_or(0);
    let mut mech: Vec<String> = Vec::new();
    let para_len = vf(&st["para_len"]);
    let sent_len = vf(&st["sent_len"]);
    let short_para = vf(&st["short_para"]);
    let fourchar = vf(&st["fourchar"]);
    let simile = vf(&st["simile"]);
    if para_len >= 100.0 {
        mech.push(format!(
            "段均 {:.0} 字、最长 {} 字，段落偏长，容易成整块",
            para_len, max_para
        ));
    }
    if para_len != 0.0 && para_len <= 12.0 {
        mech.push(format!("段均只有 {:.0} 字，段落过碎", para_len));
    }
    if short_para >= 0.5 {
        mech.push(format!("≤30 字段占 {:.0}%，碎段偏多", short_para * 100.0));
    }
    if sent_len >= 40.0 {
        mech.push(format!("句均 {:.1} 字，长句偏多", sent_len));
    }
    if fourchar >= 8.0 {
        mech.push(format!("四字词 {:.1}/千字，堆得偏多", fourchar));
    }
    if simile >= 8.0 {
        mech.push(format!("比喻 {:.1}/千字，密度偏高", simile));
    }
    let genre = novel_meta(name)["genre"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();
    let genre_line = if genre.is_empty() {
        "（作者没填类型；从原文实际写法自己判断，不要套通用类型刻板印象）".to_string()
    } else {
        format!(
            "（作者填的类型：{}；只作参考，具体特征必须从原文提取，不能用通用类型印象覆盖原文）",
            genre
        )
    };
    let style_src = novel_meta(name)["src"]
        .as_str()
        .unwrap_or("")
        .trim()
        .to_string();
    let style_ckey = style_cache_key(name, &genre, &sample);
    if let Some(data) = load_style_cache(&style_ckey) {
        // 命中也登记归属：历史无归属的文笔缓存被这本书用到一次就挂到书名上。
        note_cache_owner("style", &style_ckey, name, &style_src);
        let n = data
            .get("flaws")
            .and_then(Value::as_array)
            .map(|a| a.len())
            .unwrap_or(0);
        return (
            true,
            Some(data),
            format!(
                "复用已缓存的文笔和文风：当前文笔和文风 + 缺点 {} 条 + 优化版（未写盘）",
                n
            ),
        );
    }
    let p1 = format!(
        "下面是《{}》已经写好的章节原文（最近几章）。本书{}。这次只做两件事，只谈写法，不谈剧情；不要写优化版。\n\n\
第一，如实总结**当前文笔和文风**，必须从原文提取具体特征，不能写通用模板：\n\
- 文笔：分段（段均/最长/对白是否独立成段/一段几个镜头）、句子（句均/长短句/标点习惯）、对白格式、章节开头结尾习惯；\n\
- 文风：原作者独有的叙述口吻与腔调、视角距离、语气和情绪基调、用词气质（口语/书面/年代感/圈层用语等）、比喻和意象习惯、节奏与留白方式、对话语气、题材类型在本书里的具体味道（不要只写类型名称，要写原文实际呈现出来的特征）。\n\
第二，指出这份写法作为**续写规范**的缺点（3～6 条，具体到规则，不评价内容好坏）。\n\n\
严格按两个小标题输出（标题照抄）：\n\
【当前文笔和文风】\n…\n【缺点】\n…\n\
不要输出正文、不要输出优化版、不要解释。\n\n{}【原文样本】\n{}",
        name,
        genre_line,
        // QCK-285：这一趟是照原文提取当前文风，本书写作要求只作参照，不许拿它美化原文写法。
        novel_requirements_ref_block(name),
        sample
    );
    let mut stage1 = String::new();
    let mut last_err = String::new();
    for attempt in 0..2 {
        let ask = if attempt == 0 {
            p1.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新输出【当前文笔和文风】和【缺点】两段，内容完整，不能中途截断。",
                p1, last_err
            )
        };
        let r = match chat_semantic_auto(&ask, SYS_PROMPT, MAX_OUT, 0.3) {
            Ok(r) => r,
            Err(e) => {
                last_err = format!("模型调用失败：{}", e);
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err = format!("模型没吐出内容（finish={}）", r.finish);
            continue;
        }
        if r.finish == "length" {
            last_err = "模型输出到上限被截断（finish=length）".to_string();
            continue;
        }
        let text = r.text.trim().to_string();
        let cm_chk = section_between(&text, "【当前文笔和文风】", &["【缺点】"])
            .or_else(|| section_between(&text, "【当前文笔格式】", &["【缺点】"]));
        let fm_chk = section_between(&text, "【缺点】", &[]);
        if cm_chk.as_deref().unwrap_or("").trim().is_empty() {
            last_err = "缺少【当前文笔和文风】段".to_string();
            continue;
        }
        if fm_chk.is_none() {
            last_err = "缺少【缺点】段".to_string();
            continue;
        }
        stage1 = text;
        break;
    }
    if stage1.is_empty() {
        return (
            false,
            None,
            format!(
                "文笔和文风没生成：{}",
                if last_err.is_empty() {
                    "模型没有返回完整的当前文笔和文风".to_string()
                } else {
                    last_err
                }
            ),
        );
    }
    let cm = section_between(&stage1, "【当前文笔和文风】", &["【缺点】"])
        .or_else(|| section_between(&stage1, "【当前文笔格式】", &["【缺点】"]));
    let fm = section_between(&stage1, "【缺点】", &[]);
    let current = cm.unwrap_or_default();
    let flaws_m: Vec<String> = fm
        .unwrap_or_default()
        .split('\n')
        .filter(|x| !x.trim().is_empty())
        .map(|x| x.trim_matches(|c: char| " \t-*·".contains(c)).to_string())
        .collect();
    let flaws_txt = flaws_m.join("\n");
    progress("原文文笔和文风提取好了，正在生成优化版…", 0.35);
    let p2 = format!(
        "下面是《{}》的原书文笔和文风总结、缺点和原文样本。这次只输出**优化后的文笔和文风**：只修这些缺点（分段、标点、重复、视角混乱、用词堆砌等），必须保留原作者文风、题材气质、人称、视角、口语程度和用词习惯，不要改成通用模板，也不要把作者文风磨平；写成可以直接当续写规范的条目。\n\n\
只输出一个标题和它下面的三节，不要输出当前总结、不要输出缺点、不要解释、不要正文：\n\
【优化后的文笔和文风】\n\
## 分段与断句（整理专用）\n\
（只写段落长度、对白是否独立成段、换镜头/地点/时间怎么断、标点习惯；这一节会被拿去整理已写章节，**不许写用词、称谓、人物、剧情或文风内容**）\n\
## 其他文笔规则（写章用）\n\
（用词、叙述视角、语气、章节开头结尾等）\n\
## 作者文风（写章用）\n\
（这本书/原作者独有的叙述腔调、用词气质、意象/比喻习惯、节奏与留白、对话语气、题材味道，续写必须保持）\n\n\
{}【当前文笔和文风】\n{}\n\n【缺点】\n{}\n\n【原文样本（只用于核对文风和用词，不要改写正文）】\n{}",
        // QCK-285：优化版文笔会当成后续写章规范用，属创作口径 → 吃硬约束块（不是只作参照）。
        name,
        novel_requirements_block(name),
        current,
        flaws_txt,
        sample
    );
    let mut optimized_raw = String::new();
    let mut last_err2 = String::new();
    for attempt in 0..2 {
        let ask = if attempt == 0 {
            p2.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新只输出完整的【优化后的文笔和文风】一节，必须包含三个小标题并写到收尾，不能中途截断。",
                p2, last_err2
            )
        };
        let r = match chat_semantic_auto(&ask, SYS_PROMPT, MAX_OUT, 0.3) {
            Ok(r) => r,
            Err(e) => {
                last_err2 = format!("模型调用失败：{}", e);
                continue;
            }
        };
        if r.think_only || r.text.trim().is_empty() {
            last_err2 = format!("模型没吐出内容（finish={}）", r.finish);
            continue;
        }
        if r.finish == "length" {
            last_err2 = "优化版输出到上限被截断（finish=length）".to_string();
            continue;
        }
        let text = r.text.trim().to_string();
        let om = section_between(&text, "【优化后的文笔和文风】", &[])
            .or_else(|| section_between(&text, "【优化后的文笔格式】", &[]))
            .unwrap_or(text.clone());
        if om.trim().is_empty() {
            last_err2 = "优化版内容为空".to_string();
            continue;
        }
        optimized_raw = om.trim().to_string();
        break;
    }
    if optimized_raw.is_empty() {
        return (
            false,
            None,
            format!(
                "优化后的文笔和文风没生成：{}",
                if last_err2.is_empty() {
                    "模型没有返回优化版".to_string()
                } else {
                    last_err2
                }
            ),
        );
    }
    let mut flaws = mech;
    flaws.extend(flaws_m);
    let mut optimized = optimized_raw;
    if !optimized.contains("## 分段与断句") {
        optimized = format!(
            "## 分段与断句（整理专用）\n\
段均约 {:.0} 字（最长 {} 字）；一句一段的碎段少用；\
对白独立成段；换说话人/地点/时间/视线另起一段；标点按原文习惯。\n\n\
## 其他文笔规则（写章用）\n{}",
            para_len, max_para, optimized
        );
    }
    if !optimized.contains("## 作者文风") {
        optimized.push_str("\n\n## 作者文风（写章用）\n续写保持原文作者的叙述腔调、用词气质、意象/比喻习惯、节奏留白与对话语气，不改成通用模板。");
    }
    let current_final = if current.trim().is_empty() {
        format!(
            "分段：段均约 {:.0} 字（最长 {} 字），碎段占比 {:.0}%\n句子：句均约 {:.1} 字\n统计来自最近章节样本 {} 字（模型没单独写出文字版原文笔，可直接在这份统计上补充/修改）",
            para_len,
            max_para,
            short_para * 100.0,
            sent_len,
            ch_len(&sample)
        )
    } else {
        current
    };
    let data = json!({
        "stats": st,
        "current": current_final,
        "flaws": flaws,
        "optimized": optimized,
        "sample_chars": ch_len(&sample)
    });
    let n = flaws.len();
    if save_style_cache(&style_ckey, &data) {
        let src = novel_meta(name)["src"]
            .as_str()
            .unwrap_or("")
            .trim()
            .to_string();
        note_cache_owner("style", &style_ckey, name, &src);
    }
    (
        true,
        Some(data),
        format!("已生成：当前文笔和文风 + 缺点 {} 条 + 优化版（未写盘）", n),
    )
}

/// 按作者选用的原文笔和文风/优化版（内容为作者编辑后的文本）写进 <书>/文笔和文风.md。
pub fn novel_style_profile_apply_chosen(name: &str, choice: &str, text: &str) -> (bool, String) {
    let text = text.trim();
    if text.is_empty() {
        return (false, "所选的文笔和文风内容是空的，没写".to_string());
    }
    let (label, head) = if choice == "original" {
        (
            "原文笔和文风",
            "# 文笔和文风（原文笔和文风；每次写章/改章/润色/排大纲自动注入，你可以直接改）\n\n## 写作规范（原文文笔和文风）\n",
        )
    } else {
        (
            "优化版",
            "# 文笔和文风（优化版；每次写章/改章/润色/排大纲自动注入，你可以直接改）\n\n## 写作规范（优化后的文笔和文风）\n",
        )
    };
    let path = match novel_style_save_text(name, &format!("{}{}\n", head, text)) {
        Ok(p) => p,
        Err(e) => return (false, format!("文笔和文风没写成：{}", e)),
    };
    act_log(
        "小说工坊",
        &format!(
            "《{}》应用文笔和文风（{}）→ {}",
            name,
            label,
            path.display()
        ),
    );
    (
        true,
        format!(
            "已应用{}：{}（排大纲和写章都会按它来）",
            label,
            path.display()
        ),
    )
}

/// 旧版 `novel_style_profile_apply`：把优化后的文笔和文风写进 <书>/文笔和文风.md。
pub fn novel_style_profile_apply(name: &str, optimized: &str) -> (bool, String) {
    novel_style_profile_apply_chosen(name, "optimized", optimized)
}

/// 生成原书文笔 + 优化版，弹窗让作者对照编辑并选用（cb=None 时兼容旧行为直接用优化版）。
pub fn novel_style_profile_confirm(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    cb: Option<StyleCb>,
) -> (bool, String) {
    let (ok, data, msg) = novel_style_profile_propose(name, progress);
    if !ok {
        return (false, msg);
    }
    let data = data.unwrap_or_else(|| json!({}));
    let (choice, text) = if let Some(cb) = cb {
        let Some(ans) = cb(&data) else {
            return (false, "已取消：文笔和文风没确认，没有写盘".to_string());
        };
        let choice = ans
            .get("choice")
            .and_then(|v| v.as_str())
            .unwrap_or("optimized")
            .to_string();
        let text = ans
            .get("text")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if text.is_empty() {
            return (
                false,
                "已取消：所选的文笔和文风内容是空的，没有写盘".to_string(),
            );
        }
        (choice, text)
    } else {
        let opt = data
            .get("optimized")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if opt.is_empty() {
            return (false, "优化后的文笔和文风是空的，没写".to_string());
        }
        ("optimized".to_string(), opt)
    };
    novel_style_profile_apply_chosen(name, &choice, &text)
}

/// 旧版 `novel_style_profile_gen`：兼容旧调用：propose + 直接应用优化版。
pub fn novel_style_profile_gen(name: &str, progress: &mut dyn FnMut(&str, f64)) -> (bool, String) {
    novel_style_profile_confirm(name, progress, None)
}

// ---------------------------------------------------------------- 写前核对报数

/// 旧版 `novel_ctx_checklist`：写前把喂进去的每一组账逐项报数。
#[allow(clippy::too_many_arguments)]
pub fn novel_ctx_checklist(
    c: &Value,
    skill_info: Option<&Value>,
    task: Option<&Value>,
    refs: i64,
    cast_info: Option<&Value>,
    prev_txt: &str,
    prev_note: &str,
    sb: Option<&Value>,
    tl: Option<i64>,
) -> (String, Vec<String>) {
    let skill_chars = skill_info.and_then(|v| v.get("chars")).map(vi).unwrap_or(0);
    let card = vstr(&c["设定卡"]);
    let state = vstr(&c["人物状态"]);
    let summary = vstr(&c["前情摘要"]);
    let plot = vstr(&c["故事线"]);
    let threads = vstr(&c["伏笔清单"]);
    let open_threads = threads.split('\n').filter(|x| !x.trim().is_empty()).count() as i64;
    let prev_line = if !prev_note.is_empty() {
        prev_note.to_string()
    } else if !prev_txt.is_empty() {
        format!("上一章全文 {} 字", nws(prev_txt))
    } else {
        "上一章全文 0 字".to_string()
    };
    let n_events = task
        .and_then(|t| t.get("events"))
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0) as i64;
    let n_people = cast_info
        .and_then(|t| t.get("people"))
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0) as i64;
    let mut items: Vec<(String, i64, String)> = vec![
        ("写作技能".to_string(), skill_chars, "字".to_string()),
        ("设定卡".to_string(), nws(&card) as i64, "字".to_string()),
        ("人物状态".to_string(), nws(&state) as i64, "字".to_string()),
        (
            "前情摘要".to_string(),
            nws(&summary) as i64,
            "字".to_string(),
        ),
        ("故事线".to_string(), nws(&plot) as i64, "字".to_string()),
        ("未回收伏笔".to_string(), open_threads, "条".to_string()),
        (prev_line, nws(prev_txt) as i64, String::new()),
        ("本章任务单".to_string(), n_events, "场".to_string()),
        ("人物关系表".to_string(), n_people, "人".to_string()),
        ("文笔参考".to_string(), refs, "段".to_string()),
    ];
    if let Some(tlv) = tl {
        items.push(("前情时间线".to_string(), tlv, "章".to_string()));
    }
    if let Some(sbv) = sb {
        let rws = sbv
            .get("rows")
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        if !rws.is_empty() {
            items.push(("分镜".to_string(), rws.len() as i64, "场".to_string()));
        } else {
            let note = sbv
                .get("note")
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .unwrap_or("退回场景账");
            items.push((format!("分镜 没排成（{}）", note), 0, String::new()));
        }
    }
    let line = items
        .iter()
        .map(|(k, v, u)| {
            if u.is_empty() {
                k.clone()
            } else {
                format!("{} {}{}", k, v, u)
            }
        })
        .collect::<Vec<_>>()
        .join("；");
    let missing: Vec<String> = items
        .iter()
        .filter(|(_, v, _)| *v == 0)
        .map(|(k, _, _)| k.clone())
        .collect();
    (line, missing)
}

// ---------------------------------------------------------------- 人物状态卡整理

/// 旧版 `novel_state_fmt`：把旧的一行格式转成一人一块，只整理不增删。
pub fn novel_state_fmt(text: &str) -> String {
    let t = text;
    let head_re = Regex::new(r"(?m)^##\s+").unwrap();
    if head_re.is_match(t) {
        return t.to_string();
    }
    let sex_re = Regex::new(r"^(男|女|雄性|雌性|双性)$").unwrap();
    let cell_re = Regex::new(r"[｜|]").unwrap();
    let mut out: Vec<String> = Vec::new();
    for ln in t.split('\n') {
        let raw = ln.trim();
        if raw.is_empty() || raw.starts_with('#') {
            if !raw.is_empty() {
                out.push(raw.to_string());
            }
            continue;
        }
        let mut cells: Vec<String> = cell_re.split(raw).map(|x| x.trim().to_string()).collect();
        if cells.len() < 3 || cells[0].chars().count() < 1 || cells[0].chars().count() > 20 {
            out.push(raw.to_string());
            continue;
        }
        let name = cells[0].clone();
        let mut sex = String::new();
        if cells.len() >= 3 && sex_re.is_match(&cells[1]) {
            sex = cells[1].clone();
            let mut nc = vec![cells[0].clone()];
            nc.extend(cells[2..].iter().cloned());
            cells = nc;
        }
        let role = if cells.len() > 1 {
            cells[1].clone()
        } else {
            String::new()
        };
        let place = if cells.len() > 2 {
            cells[2].clone()
        } else {
            String::new()
        };
        let mut block: Vec<String> = vec![format!("## {}", name)];
        if !sex.is_empty() {
            block.push(format!("- 性别：{}", sex));
        }
        if !role.is_empty() {
            block.push(format!("- 身份：{}", role));
        }
        if !place.is_empty() {
            block.push(format!("- 位置：{}", place));
        }
        let labs = ["状态", "目标", "关系", "能力"];
        for (j, lab) in labs.iter().enumerate() {
            if let Some(v) = cells.get(3 + j) {
                if !v.is_empty() {
                    block.push(format!("- {}：{}", lab, v));
                }
            }
        }
        out.push(block.join("\n"));
    }
    out.join("\n\n")
}

/// 旧版 `_state_block_from_line`：把旧卡的一行/一块统一成「## 姓名」块。
pub fn _state_block_from_line(nm: &str, raw: &str) -> String {
    let raw = raw.trim();
    if raw.starts_with("## ") {
        return raw.to_string();
    }
    let cell_re = Regex::new(r"[｜|]").unwrap();
    let cells: Vec<&str> = cell_re.split(raw).map(|x| x.trim()).collect();
    if cells.len() >= 3 {
        let b = novel_state_fmt(raw);
        if b.starts_with("## ") {
            return b;
        }
    }
    let re =
        Regex::new(r"^([^\s（(:：]{1,20})\s*[（(]([^）)]{1,12})[）)]\s*[:：]\s*(.*)$").unwrap();
    if let Some(m) = re.captures(raw) {
        return format!("## {}\n- 身份：{}\n- 状态：{}", nm, &m[2], &m[3]);
    }
    format!("## {}\n- 状态：{}", nm, raw)
}

/// 旧版 `_state_old_facts`：从旧块里抠出“状态事实”原句。
pub fn _state_old_facts(block: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let b = block;
    if b.starts_with("## ") {
        let br_re = Regex::new(r"[；;]").unwrap();
        let arr_re = Regex::new(r"^-\s*\[").unwrap();
        let dash_re = Regex::new(r"^-\s*").unwrap();
        for ln in b.split('\n') {
            let t = ln.trim();
            if let Some(rest) = t.strip_prefix("- 状态：") {
                for x in br_re.split(rest) {
                    let x = x.trim();
                    if !x.is_empty() {
                        out.push(x.to_string());
                    }
                }
            } else if arr_re.is_match(t) {
                out.push(dash_re.replace(t, "").into_owned());
            }
        }
    } else {
        let cell_re = Regex::new(r"[｜|]").unwrap();
        let br_re = Regex::new(r"[；;]").unwrap();
        let cells: Vec<&str> = cell_re.split(b).map(|x| x.trim()).collect();
        if cells.len() > 3 {
            let j = cells[3..].join("｜");
            for x in br_re.split(&j) {
                let x = x.trim();
                if !x.is_empty() {
                    out.push(x.to_string());
                }
            }
        }
    }
    out.into_iter().filter(|x| x.chars().count() >= 4).collect()
}

/// 旧版 `_state_dedupe`：同一块里，去掉生命周期标签后原句相同的状态事实只留一条。
pub fn _state_dedupe(blocks: &[String]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let br_re = Regex::new(r"[；;]").unwrap();
    for b in blocks {
        let mut seen: HashSet<String> = HashSet::new();
        let mut lines: Vec<String> = Vec::new();
        for ln in b.split('\n') {
            let mut ln = ln.to_string();
            let mut t = ln.trim().to_string();
            if t.starts_with("- 状态：") {
                let val = t.splitn(2, '：').nth(1).unwrap_or("");
                let mut segs: Vec<String> = Vec::new();
                let mut s2: HashSet<String> = HashSet::new();
                for x in br_re.split(val) {
                    let x = x.trim().to_string();
                    let k = _style_norm(&lifecycle_re().replace_all(&x, "").into_owned());
                    if !x.is_empty() && !s2.contains(&k) {
                        s2.insert(k);
                        segs.push(x);
                    }
                }
                ln = format!("- 状态：{}", segs.join("；"));
                t = ln.trim().to_string();
            }
            let k = _style_norm(&lifecycle_re().replace_all(&t, "").into_owned());
            if !t.is_empty() && !k.is_empty() && seen.contains(&k) {
                continue;
            }
            if !t.is_empty() {
                seen.insert(k);
            }
            lines.push(ln);
        }
        out.push(lines.join("\n"));
    }
    out
}

/// 旧版 `_state_fix_lifecycle`：对带未来语气的 [进行中] 事实逐条让模型判是否已发生。
pub fn _state_fix_lifecycle(
    blocks: &[String],
    progress: &mut dyn FnMut(&str, f64),
) -> (Vec<String>, usize) {
    let _ = progress;
    let pat = Regex::new(r"未|还没|尚未|计划|打算|约定|预定|将|待|准备|未来|以后").unwrap();
    let field_re = Regex::new(r"^-\s*(性别|身份|位置|目标|关系|姓名|名字)[：:]").unwrap();
    let tag_line_re = Regex::new(r"^-\s*\[(进行中|未开始|已终结|不可逆)\]").unwrap();
    let any_tag_re = Regex::new(r"\[(进行中|未开始|已终结|不可逆)\]").unwrap();
    let lead_re = Regex::new(r"^-\s*(状态[：:])?\s*").unwrap();
    let mut out: Vec<String> = Vec::new();
    let mut fixed = 0usize;
    let mut asked = 0usize;
    for b in blocks {
        let mut lines: Vec<String> = Vec::new();
        for ln0 in b.split('\n') {
            let mut ln = ln0.to_string();
            let st = ln.trim().to_string();
            let untagged =
                st.starts_with("- ") && !field_re.is_match(&st) && !tag_line_re.is_match(&st);
            let cand = (ln.contains("[进行中]") && pat.is_match(&ln)) || untagged;
            if cand && cur_port() != 0 && asked < 200 {
                asked += 1;
                let q = format!(
                    "只回答一个字：是 或 否。这条人物状态事实，到目前是否已经发生或正在进行？\n\
如果它只是计划、约定、设定里的未来事，或者还没发生，答 否。\n\n\
【事实】\n{}\n",
                    lifecycle_re().replace_all(&ln, "").trim()
                );
                let a = match chat_auto(&q, SYS_PROMPT, 8, 0.1) {
                    Ok(r) => {
                        if r.think_only {
                            String::new()
                        } else {
                            r.text.trim().to_string()
                        }
                    }
                    Err(_) => String::new(),
                };
                if a.starts_with('否') {
                    ln = ln.replacen("[进行中]", "[未开始]", 1);
                    if untagged && !ln.contains("[未开始]") {
                        ln = format!("- 状态：[未开始] {}", lead_re.replace(&ln, ""));
                    }
                    fixed += 1;
                } else if untagged && !any_tag_re.is_match(&ln) {
                    ln = format!("- 状态：[进行中] {}", lead_re.replace(&ln, ""));
                }
            }
            lines.push(ln);
        }
        out.push(lines.join("\n"));
    }
    (out, fixed)
}

/// 旧版 `novel_state_upgrade`：把人物状态卡升级成一人一块。→ (ok, msg)。
pub fn novel_state_upgrade(name: &str, progress: &mut dyn FnMut(&str, f64)) -> (bool, String) {
    let _ = progress;
    let d = _novel_dir(name);
    let p = d.join("人物状态.md");
    let orig_p = d.join(".状态卡原始.md");
    if !orig_p.is_file() {
        let cur0 = _read(&p);
        if !cur0.trim().is_empty() {
            let _ = _write(&orig_p, &cur0);
        }
    }
    let old = {
        let a = _read(&orig_p);
        if a.is_empty() { _read(&p) } else { a }
    };
    if old.trim().is_empty() {
        return (false, "人物状态卡是空的，没什么可整理".to_string());
    }
    let fmt = novel_state_fmt(&old);
    let (blocks, order) = card_blocks(&fmt);
    let mx: i64 = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c))
        .max()
        .unwrap_or(0);
    let mut cache: HashMap<String, String> = HashMap::new();
    let mut asked = 0usize;
    let mut fixed = 0usize;
    let mut out: Vec<String> = Vec::new();
    let status_re = Regex::new(r"^-\s*状态[：:]\s*(.+)$").unwrap();
    let br_re = Regex::new(r"[；;]").unwrap();
    let chap_re = Regex::new(r"第\s*(\d+)\s*章").unwrap();
    let tag_re = Regex::new(r"^\[(进行中|未开始|已终结|不可逆)\]").unwrap();
    for nm in &order {
        let mut lines: Vec<String> = Vec::new();
        let blk = cb_get(&blocks, nm).unwrap_or("").to_string();
        for ln in blk.split('\n') {
            let t = ln.trim();
            let Some(m) = status_re.captures(t) else {
                lines.push(ln.to_string());
                continue;
            };
            let facts: Vec<String> = br_re
                .split(&m[1])
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect();
            for fact in facts {
                let f0 = lifecycle_lead_re().replace(&fact, "").into_owned();
                let ns: Vec<i64> = chap_re
                    .captures_iter(&f0)
                    .filter_map(|c| c[1].parse::<i64>().ok())
                    .collect();
                if mx != 0 && !ns.is_empty() && ns.iter().copied().max().unwrap_or(0) > mx {
                    continue;
                }
                let mut tag = String::new();
                if let Some(mt) = tag_re.captures(&fact) {
                    tag = format!("[{}]", &mt[1]);
                } else if cur_port() != 0 {
                    let k = _style_norm(&f0);
                    if !cache.contains_key(&k) {
                        let q = format!(
                            "下面这条人物状态描述的是已经发生过/正在发生的状态，还是尚未发生的计划、约定或未来情节？\n\
只回答「已发生」或「未发生」。\n\n【描述】\n{}\n",
                            f0
                        );
                        let a = match chat_opt_auto(
                            &q,
                            "你是小说事实校对员。判断描述是已发生/正在发生的状态，还是还没发生的计划或未来情节。只回答「已发生」或「未发生」，不解释。",
                            16,
                            0.1,
                            Some(false),
                            None,
                            None,
                            None,
                        ) {
                            Ok(r) => {
                                if r.think_only {
                                    String::new()
                                } else {
                                    r.text.trim().to_string()
                                }
                            }
                            Err(_) => String::new(),
                        };
                        asked += 1;
                        let tagv = if a.starts_with("未发生") {
                            "[未开始]"
                        } else {
                            "[进行中]"
                        };
                        cache.insert(k.clone(), tagv.to_string());
                        if tagv == "[未开始]" {
                            fixed += 1;
                        }
                    }
                    tag = cache.get(&k).cloned().unwrap_or_default();
                }
                if !tag.is_empty() {
                    lines.push(format!("- 状态：{} {}", tag, f0));
                } else {
                    lines.push(format!("- 状态：{}", f0));
                }
            }
        }
        out.push(lines.join("\n"));
    }
    let out = _state_dedupe(&out);
    let body = format!("# 人物状态\n\n{}\n", out.join("\n\n"));
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let ts = stamp_short();
    let _ = _write(
        &bak_dir.join(format!("人物状态.{}.md", ts)),
        &format!("{}\n", old),
    );
    let _ = _write(&p, &body);
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c))
        .filter(|x| *x != 0)
        .collect();
    if !nos.is_empty() {
        let mxno = nos.iter().copied().max().unwrap_or(0) as u64;
        let snap = _prewrite_dir(name, mxno).join("人物状态.md");
        if snap.is_file() {
            let _ = _write(&snap, &body);
        }
    }
    let nfacts = body
        .split('\n')
        .filter(|ln| ln.trim().starts_with("- 状态："))
        .count();
    (
        true,
        format!(
            "人物状态卡已升级：{} 人、{} 条状态；模型判断 {} 条，\
其中 {} 条改成[未开始]；改前版本在 回收站/修改前/记忆卡/人物状态.{}.md",
            out.len(),
            nfacts,
            asked,
            fixed,
            ts
        ),
    )
}

/// 旧版 `novel_state_rewrite`：让模型把当前人物状态卡整理成「一人一块」的新格式。
pub fn novel_state_rewrite(name: &str, progress: &mut dyn FnMut(&str, f64)) -> (bool, String) {
    let d = _novel_dir(name);
    let p = d.join("人物状态.md");
    let old_orig = _read(&p);
    if old_orig.trim().is_empty() {
        return (false, "人物状态卡是空的，没什么可整理".to_string());
    }
    // 旧的生命周期标记先剥掉，交给模型按事实重新判（它会照抄旧 [进行中]）。
    let tagstrip_re = Regex::new(r"\[(进行中|未开始|已终结|不可逆)\]\s*").unwrap();
    let mut old = tagstrip_re.replace_all(&old_orig, "").into_owned();
    // 删过章时，旧卡里可能还留着“第29/30章”的事实；先按当前最大已写章号过滤掉。
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c))
        .filter(|x| *x != 0)
        .collect();
    let mx = nos.iter().copied().max().unwrap_or(0);
    let mut dropped = 0usize;
    if mx != 0 {
        let chap_re = Regex::new(r"第\s*(\d+)\s*章").unwrap();
        let mut kept_lines: Vec<String> = Vec::new();
        for ln in old.split('\n') {
            let ns: Vec<i64> = chap_re
                .captures_iter(ln)
                .filter_map(|c| c[1].parse::<i64>().ok())
                .collect();
            if !ns.is_empty() && ns.iter().copied().max().unwrap_or(0) > mx {
                dropped += 1;
                continue;
            }
            kept_lines.push(ln.to_string());
        }
        old = kept_lines.join("\n");
    }
    let plan = novel_plan(name);
    let plan_txt = vstr(&plan["txt"]);
    let ledger_full = _outline_cut(&plan_txt, "已写章节");
    let ledger = tail_n(&ledger_full, 3500);
    let summary_full = _read(&d.join("前情摘要.md"));
    let summary = tail_n(&summary_full, 1500);
    progress("正在把人物状态卡整理成一人一块…", 0.2);
    let q = format!(
        "把下面这张人物状态卡整理成新的卡片格式：**只整理格式和归类，不新增、不删改任何事实**。\n\
每人一块，格式：\n## 姓名\n- 性别：…\n- 身份：…\n- 位置：…\n\
- 状态：[进行中]/[未开始]/[已终结]/[不可逆] 具体事实（第N章）\n- 目标：…\n- 关系：…\n\
位置只写地点；生命状态、计划、还没发生的事不要写进位置，放进状态事实并按生命周期标。\n\n\
规矩：\n\
1. 旧卡里出现的人一个都不能少，原来的事实**一条都不能丢、原句必须保留**；\
只允许改生命周期标签和拆成多条，不许改写、合并掉或省略事实。\n\
2. 状态按生命周期标 [进行中]/[未开始]/[已终结]/[不可逆]：旧标记已经剥掉，按事实重新判。\
**描述的是尚未发生的事、未来打算、设定里的未来情节，一律标[未开始]**，\
不要因为\"现在还没发生\"就标成[进行中]；已经发生的才标进行中，结束的标[已终结]，\
不可逆的标[不可逆]；只有下面材料里能对上章号的才写（第N章），\
对不上就不写章号，不许编。\n\
标着 [作者确认] 的那几条是作者写章前问答里当面答过的口径：原句保留，\
标记也原样留着，不要给它换生命周期标签。\n\
3. 不要新增剧情、不要改名字、不要替人物做判断。\n\
4. 只输出整理后的卡片正文，不要解释。\n\n\
{}【旧人物状态卡】\n{}\n\n【大纲已写章节】\n{}\n\n【前情摘要】\n{}",
        // QCK-285：这趟只整理已有卡的格式与归类，本书写作要求只作参照，不得据它新增或改动事实。
        novel_requirements_ref_block(name),
        old,
        if ledger.is_empty() {
            "（没有）"
        } else {
            &ledger
        },
        if summary.is_empty() {
            "（没有）"
        } else {
            &summary
        }
    );
    let r = match chat_auto(&q, SYS_PROMPT, MAX_OUT, 0.2) {
        Ok(r) => r,
        Err(e) => return (false, e),
    };
    if r.finish == "length" {
        return (false, "模型输出被截断了，状态卡没动，再点一次".to_string());
    }
    let txt = if r.think_only {
        String::new()
    } else {
        r.text.trim().to_string()
    };
    if txt.is_empty() {
        return (false, "模型没吐出内容，状态卡没动".to_string());
    }
    let (nb, norder) = card_blocks(&txt);
    let (ob, oorder) = card_blocks(&old);
    if nb.is_empty() {
        return (
            false,
            "模型没按「## 姓名」格式给出卡片，状态卡没动".to_string(),
        );
    }
    // 旧卡里的人一个都不能少：模型漏掉的用整理前的块补回去
    let mut out: Vec<String> = Vec::new();
    let mut missing = 0usize;
    for nm in &oorder {
        if cb_get(&nb, nm).is_some() {
            out.push(cb_get(&nb, nm).unwrap_or("").to_string());
        } else {
            out.push(_state_block_from_line(nm, cb_get(&ob, nm).unwrap_or("")));
            missing += 1;
        }
    }
    for nm in &norder {
        if cb_get(&ob, nm).is_none() {
            out.push(cb_get(&nb, nm).unwrap_or("").to_string());
        }
    }
    // 旧事实逐条核对：模型漏掉的原句补回（先按进行中占位，下面复核会再判）
    let mut byname: Vec<(String, String)> = Vec::new();
    let head_re = Regex::new(r"^##\s+(.+)$").unwrap();
    for b in &out {
        let first = b.splitn(2, '\n').next().unwrap_or("");
        if let Some(nm) = head_re.captures(first) {
            let key = nm[1].trim().to_string();
            if let Some(e) = byname.iter_mut().find(|(n, _)| *n == key) {
                e.1 = b.clone();
            } else {
                byname.push((key, b.clone()));
            }
        }
    }
    let mut lost_facts = 0usize;
    for nm in &oorder {
        let Some(b) = byname.iter().find(|(n, _)| n == nm).map(|(_, b)| b.clone()) else {
            continue;
        };
        let nb_norm = _style_norm(&b);
        let mut add: Vec<String> = Vec::new();
        for fact in _state_old_facts(cb_get(&ob, nm).unwrap_or("")) {
            if !nb_norm.contains(&_style_norm(&fact)) {
                add.push(format!("- 状态：[进行中] {}", fact));
                lost_facts += 1;
            }
        }
        if !add.is_empty() {
            let newb = format!("{}\n{}", b.trim_end(), add.join("\n"));
            if let Some(e) = byname.iter_mut().find(|(n, _)| n == nm) {
                e.1 = newb;
            }
        }
    }
    let byname_snapshot = byname.clone();
    let mut out2: Vec<String> = Vec::new();
    for nm in &oorder {
        if let Some((_, b)) = byname_snapshot.iter().find(|(n, _)| n == nm) {
            out2.push(b.clone());
        }
    }
    for (nm, b) in &byname_snapshot {
        if !oorder.contains(nm) {
            out2.push(b.clone());
        }
    }
    let mut out = out2;
    let mut fixed = 0usize;
    if cur_port() != 0 {
        progress("复核生命周期：把还没发生的事改成未开始…", 0.75);
        let (o, f) = _state_fix_lifecycle(&out, progress);
        out = o;
        fixed = f;
    }
    let out = _state_dedupe(&out);
    let body = format!("# 人物状态\n\n{}\n", out.join("\n\n"));
    if (nws(&body) as f64) < 0.9 * (nws(&old) as f64) {
        return (
            false,
            "整理后的卡片比原卡短太多，怕丢事实，没写盘".to_string(),
        );
    }
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let ts = stamp_short();
    let _ = _write(
        &bak_dir.join(format!("人物状态.{}.md", ts)),
        &format!("{}\n", old_orig),
    );
    let _ = _write(&p, &body);
    // 当前节点：最新一章的动笔前快照，删章回退时也拿到新格式
    let nos2: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c))
        .filter(|x| *x != 0)
        .collect();
    if !nos2.is_empty() {
        let mxno = nos2.iter().copied().max().unwrap_or(0) as u64;
        let snap = _prewrite_dir(name, mxno).join("人物状态.md");
        if snap.is_file() {
            let _ = _write(&snap, &body);
        }
    }
    let nfacts = body
        .split('\n')
        .filter(|ln| ln.trim().starts_with("- 状态："))
        .count();
    let s_dropped = if dropped != 0 {
        format!("；已丢掉指向已删章节的旧事实 {} 条", dropped)
    } else {
        String::new()
    };
    let s_fixed = if fixed != 0 {
        format!("；复核后把 {} 条未发生的事实改成[未开始]", fixed)
    } else {
        String::new()
    };
    let s_lost = if lost_facts != 0 {
        format!("；模型漏掉的旧事实补回 {} 条", lost_facts)
    } else {
        String::new()
    };
    (
        true,
        format!(
            "人物状态卡已按一人一块整理：{} 人、{} 条状态（漏写的旧人补回 {} 个）；\
改前版本在 回收站/修改前/记忆卡/人物状态.{}.md{}{}{}",
            out.len(),
            nfacts,
            missing,
            ts,
            s_dropped,
            s_fixed,
            s_lost
        ),
    )
}

// novel_state_people 已在 novel.rs 实现（state_people），此处按约定跳过。
