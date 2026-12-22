//! n06::blueprint_regex
//! QCK-257：本地模型读续写蓝图后**输出章号区间正则**，程序只做机械活：
//! 编译正则、试跑、数字校验、落盘缓存、按行应用。语义判断（作者用了哪些分隔符写法）交模型。
//!
//! 缓存：`<书目录>/.蓝图/切片正则.json`，按蓝图内容 sha256 实时推导是否失效，
//! 不存任何「是否已生成」标志位。本模块绝不把蓝图正文、正则命中的原文、人物名写进日志或缓存。
use super::*;

/// 模型正则缓存文件路径。
fn bp_regex_cache_path(name: &str) -> PathBuf {
    _novel_dir(name).join(".蓝图").join("切片正则.json")
}

/// 蓝图内容 sha256（hex，全 64 位）。
fn sha256_hex(text: &str) -> String {
    use ring::digest::{SHA256, digest};
    digest(&SHA256, text.as_bytes())
        .as_ref()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// 缓存是否对当前蓝图内容有效（纯函数，便于单测）：sha 不同即视为无缓存。
pub fn bp_regex_cache_valid(stored_sha: &str, bp: &str) -> bool {
    !bp.trim().is_empty() && stored_sha == sha256_hex(bp)
}

/// 按书名取模型正则缓存：无书名 / 无文件 / sha 不匹配 / 正则编译失败 → 一律 None（无缓存）。
pub fn cached_blueprint_regex(name: &str, bp: &str) -> Option<String> {
    if name.trim().is_empty() || bp.trim().is_empty() {
        return None;
    }
    let p = bp_regex_cache_path(name);
    if !p.is_file() {
        return None;
    }
    let v: Value = serde_json::from_str(&_read(&p)).ok()?;
    if !bp_regex_cache_valid(v["blueprint_sha256"].as_str().unwrap_or(""), bp) {
        return None;
    }
    let rx = v["regex"].as_str()?;
    Regex::new(rx).ok()?;
    Some(rx.to_string())
}

/// 蓝图里的「建议总章数：N」（复用仓里既有口径）；没有则 None。
pub fn blueprint_suggested_total(bp: &str) -> Option<u64> {
    Regex::new(r"建议总章数[:：]\s*(\d+)")
        .unwrap()
        .captures(bp)
        .and_then(|c| c.get(1))
        .and_then(|m| m.as_str().parse::<u64>().ok())
}

/// 机械校验模型给的正则（六条硬门，全过才采纳）：
/// 1) 可编译；2) 含 `from` 命名组；3) 在 bp 上命中 1..=200 条；
/// 4) 每条 from/to 为正整数且 to>=from（to 缺省取 from）；
/// 5) 有建议总章数时区间必须落在 1..=N；6) 长度 ≤2000。
/// 失败原因只返回固定措辞（不含蓝图正文），供回喂模型与写日志。
pub fn check_blueprint_regex(bp: &str, rx: &str) -> Result<(usize, Vec<(i64, i64)>), &'static str> {
    if rx.chars().count() > 2000 {
        return Err("正则超长");
    }
    let re = Regex::new(rx).map_err(|_| "正则编译失败")?;
    if !re.capture_names().flatten().any(|n| n == "from") {
        return Err("缺from命名组");
    }
    let mut hits: usize = 0;
    let mut ranges: Vec<(i64, i64)> = Vec::new();
    for c in re.captures_iter(bp) {
        hits += 1;
        if hits > 200 {
            return Err("命中超过200条");
        }
        let Some(f) = c
            .name("from")
            .and_then(|m| m.as_str().trim().parse::<i64>().ok())
        else {
            return Err("from组非正整数");
        };
        let t = c
            .name("to")
            .and_then(|m| m.as_str().trim().parse::<i64>().ok())
            .unwrap_or(f);
        if f <= 0 || t < f {
            return Err("数字越界");
        }
        ranges.push((f, t));
    }
    if hits == 0 {
        return Err("命中0条");
    }
    if let Some(total) = blueprint_suggested_total(bp) {
        if ranges.iter().any(|(a, b)| *a < 1 || *b > total as i64) {
            return Err("超出建议总章数");
        }
    }
    ranges.sort_by_key(|x| (x.0, x.1));
    Ok((hits, ranges))
}

/// 从模型输出里机械抠出 JSON 对象的 regex 字段（要求首个 `{` 起能解析出对象；不含语义判断）。
fn regex_from_model_out(out: &str) -> Option<String> {
    let t = out.trim();
    let v: Value = serde_json::from_str(t).ok().or_else(|| {
        let i = t.find('{')?;
        let j = t.rfind('}')?;
        if j > i {
            serde_json::from_str::<Value>(&t[i..=j]).ok()
        } else {
            None
        }
    })?;
    let rx = v.get("regex")?.as_str()?;
    if rx.trim().is_empty() {
        return None;
    }
    Some(rx.to_string())
}

/// 生成任务的用户提示词：本书写作要求硬约束块 + 蓝图原文注入；`extra` 为上次失败原因回喂。
/// QCK-285 REQ-005：蓝图锚点（阶段/卷的章号区间）由这一趟判定，区间错了后续排章就错，
/// 所以本书写作要求按硬约束形态注入；`req_text` 是「必须遵守.md」原文，空串时不注入。
fn build_regex_prompt(bp: &str, extra: &str, req_text: &str) -> String {
    let mut s = format!(
        "{}下面是一份续写蓝图原文。",
        novel_requirements_block_text(req_text)
    );
    s.push_str(
        "请输出一个 Rust regex crate 语法的正则，用来从这份蓝图里抠出每条关键阶段/分卷的章号区间。\n\
硬性要求：\n\
- 必须用命名捕获组：(?P<no>…)（阶段/卷序号，可选）、(?P<from>…)（起章号，必需）、(?P<to>…)（止章号，可选；单章写法时允许缺省）；\n\
- 数字组只捕获阿拉伯数字；\n\
- 必须同时覆盖作者在这份蓝图里实际使用的区间分隔符写法（如全角～、半角~、半角-、全角－、—、–、到、至等，按蓝图实际写法来）；\n\
- 不支持反向引用与环视（lookahead/lookbehind），不得使用；\n\
- 输出格式：只输出一个 JSON 对象，第一个字符必须是 {，字段为 {\"regex\":\"…\",\"note\":\"一句话说明覆盖了哪些写法\"}；不要解释、不要代码块、不要正文。\n\n\
【续写蓝图原文】\n",
    );
    s.push_str(bp);
    if !extra.is_empty() {
        s.push_str("\n\n【上次输出未通过程序校验，请修正后重新只输出 JSON】\n");
        s.push_str(extra);
    }
    s
}

/// 让模型按蓝图写法生成章号正则：缓存命中零模型调用；未命中调模型（温度 0.1，最多 3 次，
/// 每次把具体失败原因连同上次输出回喂）；六条机械校验全过才采纳并落缓存。失败返回 None。
pub fn ensure_blueprint_regex(
    name: &str,
    bp: &str,
    progress: &mut dyn FnMut(&str, f64),
) -> Option<String> {
    if name.trim().is_empty() || bp.trim().is_empty() {
        return None;
    }
    if let Some(rx) = cached_blueprint_regex(name, bp) {
        return Some(rx);
    }
    progress("正在让模型按你的蓝图写法生成章号匹配正则…", 0.05);
    let system = "你是文本格式分析助手，只输出一个 JSON 对象，不输出任何解释、代码块标记或正文。";
    let mut last_snippet = String::new();
    let mut last_reason = "模型无输出";
    let req_txt = novel_requirements_read(name);
    for attempt in 0..3 {
        let extra = if attempt == 0 || last_snippet.is_empty() {
            String::new()
        } else {
            format!(
                "失败原因：{last_reason}。上一次输出（截断）：{}",
                first_n(&last_snippet, 600)
            )
        };
        let user = build_regex_prompt(bp, &extra, &req_txt);
        let out = match chat_semantic_auto(&user, system, MAX_OUT, 0.1) {
            Ok(c) => c.text.trim().to_string(),
            Err(e) => {
                let _ = e;
                last_snippet = String::new();
                last_reason = "模型调用失败";
                continue;
            }
        };
        last_snippet = out.clone();
        let Some(rx) = regex_from_model_out(&out) else {
            last_reason = "输出不是含regex字段的JSON对象";
            continue;
        };
        match check_blueprint_regex(bp, &rx) {
            Ok((hits, ranges)) => {
                let cache = json!({
                    "blueprint_sha256": sha256_hex(bp),
                    "regex": rx,
                    "group_from": "from",
                    "group_to": "to",
                    "group_no": "no",
                    "made_at": stamp_short(),
                    "hits": hits,
                    "ranges": ranges.iter().map(|(a, b)| json!([a, b])).collect::<Vec<_>>(),
                });
                let p = bp_regex_cache_path(name);
                if let Some(d) = p.parent() {
                    let _ = std::fs::create_dir_all(d);
                }
                if _write(&p, &cache.to_string()).is_err() {
                    act_log(
                        "小说工坊",
                        &format!("《{name}》蓝图切片正则缓存写入失败（第{attempt}次）"),
                    );
                    return None;
                }
                progress(
                    &format!("章号匹配正则已生成并通过校验（命中{hits}条）"),
                    0.15,
                );
                return Some(rx);
            }
            Err(reason) => {
                last_reason = reason;
            }
        }
    }
    act_log(
        "小说工坊",
        &format!("《{name}》蓝图切片正则生成失败（重试3次）：{last_reason}；已回退内置章号正则"),
    );
    None
}

/// 用模型正则在蓝图的每条编号阶段行（含续行）上抠章号区间：阶段序号→区间列表。
/// 纯函数（不调模型、不读盘），模型正则没命中的阶段返回空区间列表，由调用方回退。
pub fn stage_ranges_by_model(bp: &str, rx: &str) -> Vec<(usize, Vec<(i64, i64)>)> {
    let Ok(re) = Regex::new(rx) else {
        return Vec::new();
    };
    let head_re = stage_head_re();
    let mut out: Vec<(usize, Vec<(i64, i64)>)> = Vec::new();
    let mut cur: Option<(usize, Vec<String>)> = None;
    let flush = |cur: &mut Option<(usize, Vec<String>)>,
                 out: &mut Vec<(usize, Vec<(i64, i64)>)>| {
        if let Some((no, acc)) = cur.take() {
            out.push((no, collect_model_ranges(&re, &acc.join("\n"))));
        }
    };
    for ln in stage_section_lines(bp) {
        if let Some(c) = head_re.captures(&ln) {
            flush(&mut cur, &mut out);
            let no: usize = c
                .get(1)
                .and_then(|m| m.as_str().parse().ok())
                .unwrap_or(out.len() + 1);
            cur = Some((no, vec![ln.trim_end().to_string()]));
            continue;
        }
        if ln.trim().is_empty() {
            flush(&mut cur, &mut out);
            continue;
        }
        if let Some((_, acc)) = cur.as_mut() {
            acc.push(ln.trim_end().to_string());
        }
    }
    flush(&mut cur, &mut out);
    out
}

/// 单条阶段文本上抠区间：from 必需、to 缺省取 from；无效条目跳过（口径与校验函数一致）。
fn collect_model_ranges(re: &Regex, txt: &str) -> Vec<(i64, i64)> {
    let mut out: Vec<(i64, i64)> = Vec::new();
    for c in re.captures_iter(txt) {
        let Some(f) = c
            .name("from")
            .and_then(|m| m.as_str().trim().parse::<i64>().ok())
        else {
            continue;
        };
        if f <= 0 {
            continue;
        }
        let t = c
            .name("to")
            .and_then(|m| m.as_str().trim().parse::<i64>().ok())
            .unwrap_or(f);
        if t < f {
            continue;
        }
        out.push((f, t));
    }
    out.sort_by_key(|x| (x.0, x.1));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const BP5: &str = "关键阶段：\n1. 阶段A：地点A｜人物甲｜事件A｜结果A｜第16～25章\n2. 阶段B：地点B｜人物乙｜事件B｜结果B｜第26-30章\n3. 阶段C：地点C｜人物丙｜事件C｜结果C｜第31到35章\n4. 阶段D：地点D｜人物丁｜事件D｜结果D｜第36至40章\n5. 阶段E：地点E｜人物戊｜事件E｜结果E｜第41章\n建议总章数：50\n";

    /// 手写「模型正则」：命名组 + 全半角分隔符全覆盖。
    const MODEL_RX: &str = r"第\s*(?P<from>\d+)(?:\s*[-~～—–－―到至]\s*(?P<to>\d+))?\s*章";

    #[test]
    fn 模型正则五条阶段区间全抠对且序号对() {
        let got = stage_ranges_by_model(BP5, MODEL_RX);
        assert_eq!(got.len(), 5);
        assert_eq!(got[0].0, 1);
        assert_eq!(got[0].1, vec![(16, 25)]);
        assert_eq!(got[1].0, 2);
        assert_eq!(got[1].1, vec![(26, 30)]);
        assert_eq!(got[2].0, 3);
        assert_eq!(got[2].1, vec![(31, 35)]);
        assert_eq!(got[3].0, 4);
        assert_eq!(got[3].1, vec![(36, 40)]);
        assert_eq!(got[4].0, 5);
        assert_eq!(got[4].1, vec![(41, 41)], "单章写法 to 缺省取 from");
    }

    #[test]
    fn 校验六条硬门全实现() {
        // 1) 编译失败
        assert_eq!(
            check_blueprint_regex(BP5, r"第(?P<from>\d+").unwrap_err(),
            "正则编译失败"
        );
        // 2) 缺 from 组
        assert_eq!(
            check_blueprint_regex(BP5, r"第\s*(\d+)\s*章").unwrap_err(),
            "缺from命名组"
        );
        // 3) 命中 0 条
        assert_eq!(
            check_blueprint_regex(BP5, r"页\s*(?P<from>\d+)码").unwrap_err(),
            "命中0条"
        );
        // 4) 数字越界（to < from）
        let bad = "关键阶段：\n1. 第30-20章\n";
        assert_eq!(
            check_blueprint_regex(bad, MODEL_RX).unwrap_err(),
            "数字越界"
        );
        // 5) 超出建议总章数
        let over = "关键阶段：\n1. 第16～25章\n建议总章数：20\n";
        assert_eq!(
            check_blueprint_regex(over, MODEL_RX).unwrap_err(),
            "超出建议总章数"
        );
        // 6) 超长
        let long = format!(r"第(?P<from>\d+){}章", "a".repeat(2000));
        assert_eq!(check_blueprint_regex(BP5, &long).unwrap_err(), "正则超长");
        // 通过样例
        let (hits, ranges) = check_blueprint_regex(BP5, MODEL_RX).unwrap();
        assert_eq!(hits, 5);
        assert_eq!(ranges.first(), Some(&(16, 25)));
    }

    #[test]
    fn 缓存按蓝图sha实时失效() {
        let sha = sha256_hex(BP5);
        assert!(sha.len() == 64);
        assert!(bp_regex_cache_valid(&sha, BP5));
        assert!(!bp_regex_cache_valid(&sha, "关键阶段：\n1. 改了一字\n"));
        assert!(!bp_regex_cache_valid("", BP5));
        // 无书名一律视为无缓存，不读盘不调模型
        assert!(cached_blueprint_regex("", BP5).is_none());
        assert!(cached_blueprint_regex("不存在的书甲", "").is_none());
    }

    #[test]
    fn 模型输出抠取只认JSON对象() {
        assert_eq!(
            regex_from_model_out("{\"regex\":\"abc\",\"note\":\"x\"}").as_deref(),
            Some("abc")
        );
        assert_eq!(
            regex_from_model_out("前置废话 {\"regex\":\"abc\"} 后置废话").as_deref(),
            Some("abc")
        );
        assert!(regex_from_model_out("没有花括号").is_none());
        assert!(regex_from_model_out("{\"note\":\"缺regex\"}").is_none());
        assert!(regex_from_model_out("{\"regex\":\"  \"}").is_none());
    }

    #[test]
    fn 阶段合并模型命中优先未命中留内置() {
        let mut stages = vec![
            BlueprintStage {
                no: 1,
                raw: String::new(),
                ranges: vec![(1, 3)],
                anchor: StageAnchor::Chapter,
            },
            BlueprintStage {
                no: 2,
                raw: String::new(),
                ranges: vec![(4, 6)],
                anchor: StageAnchor::Chapter,
            },
        ];
        let mapped = vec![(1usize, vec![(10, 12i64)]), (2usize, vec![])];
        apply_model_ranges(&mut stages, &mapped);
        assert_eq!(stages[0].ranges, vec![(10, 12)], "模型命中覆盖内置");
        assert_eq!(stages[1].ranges, vec![(4, 6)], "模型没命中保留内置兜底");
    }
}
