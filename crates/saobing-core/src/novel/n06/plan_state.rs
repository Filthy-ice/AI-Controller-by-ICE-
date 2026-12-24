//! n06::plan_state
//! 分批续排计划使用的临时记忆卡副本：只存在内存里，不写回正式记忆卡。
use super::*;

#[derive(Clone, Debug, Default)]
pub struct PlanTempCards {
    pub state: String,
    pub summary: String,
    pub plot: String,
    pub other: String,
    /// QCK-274：人物表临时副本（只存内存，绝不写盘；None＝这本书没建人物表）。
    pub cast: Option<Value>,
    /// CHG-012 REQ-005：物品账临时副本（只存内存，绝不写盘，收口随结构体释放；None＝没建物品账）。
    pub items: Option<Value>,
}

impl PlanTempCards {
    pub fn from_book(name: &str) -> Self {
        let d = _novel_dir(name);
        PlanTempCards {
            state: _read(&d.join("人物状态.md")),
            summary: _read(&d.join("前情摘要.md")),
            plot: _read(&d.join("故事线.md")),
            other: _read(&d.join("其他.md")),
            cast: crate::novel::novel_cast_temp_copy(name),
            items: crate::novel::novel_items_temp_copy(name),
        }
    }
}

fn strip_card_heading(raw: &str, key: &str) -> String {
    let mut txt = raw.trim().to_string();
    let headers = [
        format!("【{}】", key),
        format!("# {}", key),
        format!("## {}", key),
    ];
    for h in headers {
        if let Some(rest) = txt.strip_prefix(&h) {
            txt = rest
                .trim_start_matches([':', '：', '\n', '\r', ' ', '\t'])
                .trim()
                .to_string();
            break;
        }
    }
    txt
}

fn update_one_card(
    name: &str,
    key: &str,
    current: &str,
    rule: &str,
    batch: &str,
) -> Result<String, String> {
    let base = format!(
        "你是《{}》的章节计划临时记忆卡维护员。下面【当前临时{}】是上一批计划推进后的副本（只供排计划使用，不是正式卡），【本批新排章节计划】是刚确定的 10 章计划。\\n\\
请把本批计划里已经确定发生的事实更新进【{}】，输出更新后的完整{}正文（只输出正文，不要输出标题、解释、代码块）。\\n\\
规则：\\n\\
1. 只根据本批计划更新，不编造计划没写的事；旧卡与本批计划冲突时以本批计划为最新状态，但已经发生/已经确认的事实不能倒退或删除，同一事实不要重复堆叠；临时状态（如怀孕/受伤/在逃/昏迷/未确认）在本批终结后必须更新为终结后的最新状态，不得把已终结的临时状态继续保留为当前状态，已发生事实保留但状态字段要前进；\\n\\
2. {}；\\n\\
3. 保留所有已有条目里的关键既定事实和未终结内容，只做必要的更新/追加；输出不要截断。\\n\\
4. 持续/恒定事实（长期身份关系、不可逆事实、物件的拥有/持有本身与长期稳定的佩戴习惯等）没有明确改变交代时默认延续，计划没提到不等于改变或丢失，不得从卡上删掉；\\n\\
具体时刻的佩戴/持有状态属于可变属性，随场景/时段/活动按生活常理自然变化（戴上、脱下、放下、换上等，不限于所列），不需要改变交代；\\n\\
已有明确改变记录（取下/丢失/损坏/送人/换上等）时以最新明确状态为准，本批与之冲突才更新。\\n\\n\\
{}【当前临时{}】\\n{}\\n\\n【本批新排章节计划】\\n{}",
        // QCK-285：临时卡按本批计划前进，本书写作要求只作参照，不得据它提前落实后面章节的事实。
        name,
        key,
        key,
        key,
        rule,
        key,
        novel_requirements_ref_block(name),
        current,
        batch,
    );
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\\n\\n【上一次输出不合格：{}】请重新输出完整的{}正文，不要截断、不要漏内容。",
                base, last_err, key
            )
        };
        let r = match chat_semantic_auto(&q, SYS_PROMPT, MAX_OUT, 0.2) {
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
            last_err = "更新输出被截断（finish=length）".to_string();
            continue;
        }
        let body = strip_card_heading(&r.text, key);
        if body.is_empty() {
            last_err = format!("{}输出为空", key);
            continue;
        }
        return Ok(body);
    }
    Err(format!(
        "更新{}失败：{}",
        key,
        if last_err.is_empty() {
            "模型没有返回可用结果".to_string()
        } else {
            last_err
        }
    ))
}

/// 用模型把一批已生成的章节计划滚进临时记忆卡副本；按卡分别更新，失败返回 Err（旧副本保持不动）。
pub fn update_plan_temp_cards(
    name: &str,
    cards: &mut PlanTempCards,
    batch_lines: &[String],
) -> Result<(), String> {
    if batch_lines.is_empty() {
        return Ok(());
    }
    let batch = batch_lines
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n");

    let new_state = update_one_card(
        name,
        "人物状态",
        &cards.state,
        "人物状态：保留所有已有的人物块、旧状态里的关键既定事实和未终结状态，把本批发生的变化更新成当前状态/位置/关系/目标；已终结的临时状态要前进到终结后的状态，不得继续当作当前状态",
        &batch,
    )?;
    let new_summary = update_one_card(
        name,
        "前情摘要",
        &cards.summary,
        "前情摘要：按时间顺序累计已排剧情，保留关键既定事实、未解决线索和人物变化，不要丢掉旧摘要里的关键事实",
        &batch,
    )?;
    let new_plot = update_one_card(
        name,
        "故事线",
        &cards.plot,
        "故事线：更新主线进度/已发生/在跑的线索/下一章接点，保留未回收线索",
        &batch,
    )?;
    let new_other = if cards.other.trim().is_empty() {
        cards.other.clone()
    } else {
        update_one_card(
            name,
            "其他",
            &cards.other,
            "其他：保留有用信息并补充本批新增；没有就保持（暂无）",
            &batch,
        )
        .unwrap_or_else(|_| cards.other.clone())
    };

    cards.state = new_state;
    cards.summary = new_summary;
    cards.plot = new_plot;
    cards.other = new_other;
    Ok(())
}

/// QCK-274：把模型给出的年龄补丁机械合并进人物表临时副本：按姓名/别名精确匹配，
/// 数字「只增不减」守卫；不覆盖 age 锚点、不新增人、不动其他字段。返回 (接受数, 驳回数)。
pub fn merge_temp_cast_age_updates(cast: &mut Value, updates: &[Value]) -> (usize, usize) {
    let mut accepted = 0usize;
    let mut rejected = 0usize;
    let Some(ppl) = cast.get_mut("people").and_then(Value::as_array_mut) else {
        return (0, updates.len());
    };
    for upd in updates {
        let want = upd
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        let new_txt = upd
            .get("age_now")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if want.is_empty() || new_txt.is_empty() {
            rejected += 1;
            continue;
        }
        let hit = ppl.iter_mut().find(|p| {
            let n = p.get("name").and_then(Value::as_str).unwrap_or("").trim();
            if n == want {
                return true;
            }
            p.get("aliases")
                .and_then(Value::as_array)
                .map(|a| a.iter().any(|x| x.as_str().unwrap_or("").trim() == want))
                .unwrap_or(false)
        });
        let Some(p) = hit else {
            rejected += 1;
            continue;
        };
        let mut cur = p
            .get("age_now")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if cur.is_empty() {
            cur = p
                .get("age")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
        }
        let Some(new_n) = cast_mod::cast_age_value_num(&new_txt) else {
            rejected += 1;
            continue;
        };
        if let Some(cur_n) = cast_mod::cast_age_value_num(&cur) {
            if new_n < cur_n {
                rejected += 1;
                continue;
            }
        }
        p["age_now"] = json!(new_txt);
        if let Some(anchor_n) = p
            .get("age")
            .and_then(Value::as_str)
            .and_then(|a| cast_mod::cast_age_value_num(a))
        {
            p["age_years"] = json!(new_n - anchor_n);
        }
        accepted += 1;
    }
    (accepted, rejected)
}

/// QCK-274：让模型判断本批故事时间里谁年龄确实向前推进（受控 JSON 补丁），机械合并进人物表临时副本，
/// 并记下 plan_as_of_no。返回 (推进数, 驳回数)；两次尝试都失败返回 Err，调用方保留旧副本。只改内存，不写盘。
pub fn update_plan_temp_cast(
    name: &str,
    cast: &mut Value,
    batch_lines: &[String],
    as_of_no: u64,
) -> Result<(usize, usize), String> {
    if batch_lines.is_empty() {
        cast["plan_as_of_no"] = json!(as_of_no);
        return Ok((0, 0));
    }
    let mut roster: Vec<String> = Vec::new();
    if let Some(ppl) = cast.get("people").and_then(Value::as_array) {
        for p in ppl {
            let n = p.get("name").and_then(Value::as_str).unwrap_or("").trim();
            if n.is_empty() {
                continue;
            }
            let mut sex = p
                .get("sex")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if sex.is_empty() {
                sex = "（未知）".to_string();
            }
            let mut age = p
                .get("age")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if age.is_empty() {
                age = "（未记）".to_string();
            }
            let mut now = p
                .get("age_now")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string();
            if now.is_empty() {
                now = age.clone();
            }
            let mut ks: Vec<String> = p
                .get("kinds")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|x| x.as_str())
                        .map(|k| k.trim().to_string())
                        .filter(|k| !k.is_empty())
                        .collect()
                })
                .unwrap_or_default();
            if ks.is_empty() {
                let k = p
                    .get("kind")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if !k.is_empty() {
                    ks.push(k);
                }
            }
            let kind = if ks.is_empty() {
                "（无）".to_string()
            } else {
                ks.join("、")
            };
            roster.push(format!("{n}｜{sex}｜{age}｜{now}｜{kind}"));
        }
    }
    let batch = batch_lines
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    let base = format!(
        "你是《{}》章节计划的年龄维护员。下面【人物名册】是人物表临时副本（当前年龄＝截至已排章节的推进值），【本批章节计划】是刚排好的一批章节。请判断本批故事时间里谁的年龄确实向前推进了。\n\
规则：\n\
1. 只输出 JSON 数组，第一个字符必须是 [，不要解释、不要代码块；\n\
2. 只列本批故事时间里年龄确实向前推进的人；每人一项，格式 {{\"name\":\"标准姓名\",\"age_now\":\"N岁\"}}，name 必须照抄名册里的标准姓名；\n\
3. age_now 是截至本批末尾的年龄，只能比名册里的当前年龄大或相等，不得减小；拿不准就不列；\n\
4. 没有年龄变化就输出 []。\n\n\
{}【人物名册】（标准姓名｜性别｜出场年龄｜当前年龄｜身份）\n{}\n\n【本批章节计划】\n{}",
        name,
        // QCK-285：年龄只按本批计划推进的事实算，写作要求在此只作参照，不据它提前给人物加龄。
        novel_requirements_ref_block(name),
        if roster.is_empty() {
            "（空）".to_string()
        } else {
            roster.join("\n")
        },
        batch
    );
    let mut last_err = String::new();
    for attempt in 0..2 {
        let q = if attempt == 0 {
            base.clone()
        } else {
            format!(
                "{}\n\n【上一次输出不合格：{}】请重新只输出 JSON 数组，第一个字符必须是 [。",
                base, last_err
            )
        };
        let r = match chat_semantic_auto(&q, SYS_PROMPT, MAX_OUT, 0.2) {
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
            last_err = "年龄补丁输出被截断（finish=length）".to_string();
            continue;
        }
        let mut txt = r.text.trim().to_string();
        if txt.starts_with("```") {
            txt = txt
                .trim_start_matches('`')
                .trim_start_matches("json")
                .trim_start()
                .to_string();
            if let Some(pos) = txt.rfind("```") {
                txt.truncate(pos);
            }
        }
        let (Some(lo), Some(hi)) = (txt.find('['), txt.rfind(']')) else {
            last_err = "输出里找不到 JSON 数组".to_string();
            continue;
        };
        if hi < lo {
            last_err = "输出里的 [ ] 顺序不对".to_string();
            continue;
        }
        let updates: Vec<Value> = match serde_json::from_str::<Vec<Value>>(&txt[lo..=hi]) {
            Ok(v) => v,
            Err(e) => {
                last_err = format!("JSON 解析失败：{}", e);
                continue;
            }
        };
        let (accepted, rejected) = merge_temp_cast_age_updates(cast, &updates);
        cast["plan_as_of_no"] = json!(as_of_no);
        act_log(
            "小说工坊",
            &format!(
                "《{}》人物表临时副本更新（截至第{}章）：推进{}人年龄，驳回{}条",
                name, as_of_no, accepted, rejected
            ),
        );
        return Ok((accepted, rejected));
    }
    Err(if last_err.is_empty() {
        "模型没有返回可用结果".to_string()
    } else {
        format!("更新人物表临时副本失败：{}", last_err)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn 构造人物表() -> Value {
        json!({"people": [
            {"name": "人物甲", "sex": "男", "age": "18岁", "age_now": "18岁", "age_years": 0, "aliases": [], "kinds": ["学生"]},
            {"name": "人物乙", "sex": "女", "age": "20岁", "age_now": "", "aliases": ["乙二哥"], "kinds": []}
        ]})
    }

    #[test]
    fn 临时状态终结措辞守卫() {
        let src = include_str!("plan_state.rs");
        assert!(
            src.contains("已终结的临时状态"),
            "记忆卡更新规则缺「已终结的临时状态」措辞"
        );
        assert!(
            src.contains("状态字段要前进"),
            "规则1缺临时状态终结后的状态前进短句"
        );
        assert!(
            src.contains("要前进到终结后的状态，不得继续当作当前状态"),
            "人物状态 rule 缺终结状态前进同义短句"
        );
    }

    #[test]
    fn 年龄合并_前向接受且锚点不动与岁数重算() {
        let mut cast = 构造人物表();
        let (acc, rej) =
            merge_temp_cast_age_updates(&mut cast, &[json!({"name": "人物甲", "age_now": "19岁"})]);
        assert_eq!((acc, rej), (1, 0));
        let p = &cast["people"][0];
        assert_eq!(p["age_now"], "19岁");
        assert_eq!(p["age"], "18岁", "age 锚点不许被补丁覆盖");
        assert_eq!(p["age_years"], 1, "age_years 应重算为 19-18");
    }

    #[test]
    fn 年龄合并_相等接受倒退驳回() {
        let mut cast = 构造人物表();
        let (acc, rej) =
            merge_temp_cast_age_updates(&mut cast, &[json!({"name": "人物甲", "age_now": "18岁"})]);
        assert_eq!((acc, rej), (1, 0), "等于当前年龄允许（单调不减）");
        let (acc2, rej2) =
            merge_temp_cast_age_updates(&mut cast, &[json!({"name": "人物甲", "age_now": "17岁"})]);
        assert_eq!((acc2, rej2), (0, 1), "倒退必须驳回");
        assert_eq!(cast["people"][0]["age_now"], "18岁");
    }

    #[test]
    fn 年龄合并_别名匹配且空当前值退回锚点() {
        let mut cast = 构造人物表();
        let (acc, rej) =
            merge_temp_cast_age_updates(&mut cast, &[json!({"name": "乙二哥", "age_now": "21岁"})]);
        assert_eq!((acc, rej), (1, 0), "别名必须能匹配到本人");
        assert_eq!(cast["people"][1]["age_now"], "21岁");
        assert_eq!(
            cast["people"][1]["age_years"], 1,
            "age_now 为空时按 age 锚点做单调比较与重算"
        );
    }

    #[test]
    fn 年龄合并_未知姓名跳过且空数组无操作() {
        let mut cast = 构造人物表();
        let before = cast.clone();
        let (acc, rej) = merge_temp_cast_age_updates(
            &mut cast,
            &[json!({"name": "路人名丁", "age_now": "30岁"})],
        );
        assert_eq!((acc, rej), (0, 1), "名册外的人不许凭空加");
        let (acc2, rej2) = merge_temp_cast_age_updates(&mut cast, &[]);
        assert_eq!((acc2, rej2), (0, 0));
        assert_eq!(cast, before, "未知姓名与空数组都不得改动副本");
    }

    #[test]
    fn 年龄补丁提示词单调规则字面守卫() {
        let src = include_str!("plan_state.rs");
        assert!(
            src.contains("第一个字符必须是 ["),
            "年龄补丁提示词缺「第一个字符」输出格式字面"
        );
        assert!(
            src.contains("只能比名册里的当前年龄大或相等"),
            "年龄补丁提示词缺「只能」单调规则字面"
        );
    }

    #[test]
    fn 年龄副本更新失败路径不写盘结构守卫() {
        let src = include_str!("plan_state.rs");
        let seg = src
            .split("pub fn update_plan_temp_cast")
            .nth(1)
            .and_then(|x| x.split("#[cfg(test)]").next())
            .unwrap_or_default();
        assert!(!seg.is_empty(), "没找到 update_plan_temp_cast 函数体");
        for forbidden in ["_write(", "fs::write", "File::create", "std::fs"] {
            assert!(
                !seg.contains(forbidden),
                "update_plan_temp_cast 出现落盘调用「{forbidden}」：临时副本必须只存内存"
            );
        }
    }

    #[test]
    fn 临时副本注入与滚动接线守卫() {
        let ext = include_str!("novel_extend_outline.rs");
        assert!(
            ext.matches("novel_cast_block_temp").count() >= 2,
            "临时副本没接进生成与校对两侧（novel_cast_block_temp <2 处）"
        );
        assert!(
            ext.matches("update_plan_temp_cast").count() >= 2,
            "年龄副本没接进每批更新与续排重建（update_plan_temp_cast <2 处）"
        );
    }
}

#[cfg(test)]
mod book_req_tests {
    use super::*;
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};

    const REQ_TEXT: &str = "人物甲之后不得黑化\n事件A的真相只能由人物乙揭晓";

    /// 记录型假 llama-server：把每个请求原文收进 rec，回一段固定卡片正文。
    fn recording_server(content: &'static str) -> (u16, Arc<Mutex<Vec<String>>>) {
        let rec: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let payload =
            json!({"choices": [{"message": {"content": content}, "finish_reason": "stop"}]})
                .to_string();
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            payload.len(),
            payload
        );
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        let sink = rec.clone();
        std::thread::spawn(move || {
            for stream in l.incoming() {
                let Ok(mut s) = stream else { break };
                let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
                let mut buf: Vec<u8> = Vec::new();
                let mut tmp = [0u8; 8192];
                loop {
                    let n = s.read(&mut tmp).unwrap_or(0);
                    if n == 0 {
                        break;
                    }
                    buf.extend_from_slice(&tmp[..n]);
                    if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&buf[..p]).to_ascii_lowercase();
                        let need: usize = head
                            .lines()
                            .find_map(|x| x.strip_prefix("content-length:"))
                            .and_then(|v| v.trim().parse().ok())
                            .unwrap_or(0);
                        if buf.len() >= p + 4 + need {
                            break;
                        }
                    }
                }
                sink.lock()
                    .unwrap()
                    .push(String::from_utf8_lossy(&buf).to_string());
                let _ = s.write_all(resp.as_bytes());
                let _ = s.flush();
            }
        });
        (port, rec)
    }

    /// 跑一趟临时卡更新：write_req 决定是否落 requirements 文件，返回模型收到的请求原文。
    fn card_run(tag: &str, write_req: bool) -> Vec<String> {
        let name = "测试书甲";
        let root = std::env::temp_dir().join(format!(
            "sb-qck285c-{}-{}-{:?}",
            tag,
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("小说").join(name)).unwrap();
        if write_req {
            std::fs::write(
                root.join("小说").join(name).join(NOVEL_REQUIREMENTS_FILE),
                REQ_TEXT,
            )
            .unwrap();
        }
        let (port, rec) =
            recording_server("# 人物状态\n## 人物甲\n- 状态：[进行中] 事件A（第11章）\n");
        crate::novel::set_env(crate::novel::Env {
            home: root.clone(),
            novel_root: root.join("小说"),
            style_root: root.join("文笔库"),
            logs_dir: root.join("日志"),
            port,
            model: "假模型".to_string(),
            ctx: 8192,
        });
        let _ = update_one_card(
            name,
            "人物状态",
            "## 人物甲\n- 状态：[进行中] 事件A（第10章）\n",
            "只按本批计划更新",
            "第11章 阶段A收束11｜事件：1.人物甲做事件A",
        );
        let bodies = rec.lock().unwrap().clone();
        let _ = std::fs::remove_dir_all(&root);
        bodies
    }

    /// QCK-285 REQ-006：临时人物状态卡是「按本批计划更新已有事实」，
    /// 本书写作要求只能以参照形态进提示词（带原文、带『仅供参照』，不带硬约束措辞）。
    #[test]
    fn book_requirements_ref_block_in_temp_card_prompt() {
        let bodies = card_run("card", true);
        assert!(!bodies.is_empty(), "临时卡更新应向模型发请求");
        let joined = bodies.join("\n");
        assert!(
            joined.contains("人物甲之后不得黑化"),
            "临时卡提示词应含要求原文：{}",
            first_n(&joined, 120)
        );
        assert!(joined.contains("仅供参照"), "临时卡提示词应以参照形态注入");
        assert!(
            joined.contains("你是《测试书甲》的章节计划临时记忆卡维护员"),
            "书名占位必须仍是书名（插入参照块后实参顺序不能错位）"
        );
        assert!(
            !joined.contains("【本书必须遵守的硬性要求"),
            "临时卡是记录趟，不得吃硬约束块"
        );
    }

    /// 要求文件不存在（多数存量书）时，提示词必须与注入改动前逐字一致。
    #[test]
    fn book_requirements_empty_file_keeps_temp_card_prompt_unchanged() {
        let strip = |bodies: &[String]| -> String {
            bodies
                .iter()
                .map(|b| b.splitn(2, "\r\n\r\n").nth(1).unwrap_or(b).to_string())
                .collect::<Vec<_>>()
                .join("\n")
        };
        let with = card_run("empty-a", false);
        let again = card_run("empty-b", false);
        assert!(!with.is_empty() && !again.is_empty());
        assert!(
            !with.join("\n").contains("本书写作要求"),
            "空要求时提示词里不该出现任何要求块字样"
        );
        assert_eq!(
            strip(&with),
            strip(&again),
            "同一输入两次请求体必须完全一致（空块等同没注入）"
        );
    }
}
