//! n08::with_cast_in_import
use super::*;

fn cast_panic_text(e: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = e.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = e.downcast_ref::<String>() {
        s.clone()
    } else {
        "未知内部错误".to_string()
    }
}

/// 人物表后处理的单步容错：模型/软件内部异常不让整本导入失败，记一条说明后继续下一步。
pub(crate) fn guarded_cast_step<F>(label: &str, f: F) -> (bool, String)
where
    F: FnOnce() -> (bool, String),
{
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(v) => v,
        Err(e) => (
            false,
            format!(
                "⚠ 人物关系表「{}」内部异常，软件已自动容错跳过该步并继续：{}",
                label,
                cast_panic_text(e)
            ),
        ),
    }
}

/// QCK-293 导入分段阶段：All＝三段一口气跑完（旧行为一字不变）；
/// QCK-295 改位后＋CHG-018 前移：ScanClean＝段1（memory=false 路：扫建/清洗人物表＋五步修补链，跑完停人物闸）；
/// ModelChain＝收尾段（模型链以盘上表为准，只做状态卡对账收尾；分镜与时间线由 novel_import_resume 接上）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CastPhase {
    All,
    ScanClean,
    ModelChain,
}

/// 分段导入的暂停语义：结果消息以此前缀开头＝任务正常结束、等人改表后点 ▶ 续跑；
/// 前缀后是停住的闸名（gate_cast＝人物闸：表已扫建并补称呼／gate_faction＝势力闸／
/// gate_items＝物品闸（CHG-017 三段核对）／gate_memory＝记忆闸：记忆卡已完成）。
pub const IMPORT_PAUSE_PREFIX: &str = "PAUSED:";

/// 闸名 → 进度区文案（core 与界面共用，别处不再抄一份）。
/// gate_relations 是 QCK-293 旧闸名，续跑兼容期内映射到记忆闸文案。
/// CHG-017 三段核对闸：新增 gate_faction（势力闸）与 gate_items（物品闸）。
pub fn import_gate_label(stage: &str) -> &'static str {
    match stage {
        "gate_cast" => "已暂停：人物表已提取并补称呼，暂停等你修改，改完点 ▶ 继续",
        "gate_faction" => "已暂停：势力表已提取，暂停等你核对，改完点 ▶ 继续",
        "gate_items" => "已暂停：物品账已提取，暂停等你核对，改完点 ▶ 继续",
        "gate_memory" => "已暂停：记忆卡已完成，暂停等你核对，改完点 ▶ 继续",
        "gate_relations" => "已暂停：记忆卡已完成，暂停等你核对，改完点 ▶ 继续",
        _ => "已暂停：改完点 ▶ 继续",
    }
}

/// 从结果消息里取暂停闸名：没暂停＝None。
pub fn import_paused_stage(msg: &str) -> Option<String> {
    msg.strip_prefix(IMPORT_PAUSE_PREFIX)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
}

/// 断点文件（书目录根，与 .导入中/时间线.json 同目录同惯例）。
pub fn import_gate_file(name: &str) -> PathBuf {
    _novel_dir(name).join(".导入进度.json")
}

/// QCK-295 断点续跑要用的段1 表单参数：随断点一起落盘，续跑线程据此重新分流记忆段。
/// 旧断点（QCK-293）没这些字段：读缺省 memory=false、reread=false、cont=true、author_idea=""。
#[derive(Clone, Debug)]
pub struct ImportGateCtx {
    pub memory: bool,
    pub reread: bool,
    pub cont: bool,
    pub author_idea: String,
    /// QCK-297：gate_memory 停闸相位——"cards"＝记忆卡刚落盘、蓝图确认未跑；"bp_done"＝QCK-336 新序
    /// 蓝图已确认（gate_faction/gate_items 断点携带，物品闸见 bp_done 才排计划收口）；空＝旧断点（尾巴已跑完）。
    pub mem_phase: String,
    /// 停卡轮模型顺带产出的续写蓝图原文（▶ 续跑 novel_memory_plan_tail 用）。
    pub bp_raw: String,
    /// 旧版兼容：模型只交【续写计划】段的原文。
    pub plan_raw: String,
}

impl Default for ImportGateCtx {
    fn default() -> Self {
        Self {
            memory: false,
            reread: false,
            cont: true,
            author_idea: String::new(),
            mem_phase: String::new(),
            bp_raw: String::new(),
            plan_raw: String::new(),
        }
    }
}

/// 写断点 `{stage,name,src_path,gates,no_cache,memory,reread,cont,author_idea,saved_at}`：
/// no_cache 只作扫描段空表清理的判据（段1 勾了「忽略缓存」＝旧表已挪进历史）；
/// 收尾段一律视同 false——续跑轮绝不再挪用户改过的表。
fn write_import_gate(name: &str, stage: &str, src_path: &str, no_cache: bool, ctx: &ImportGateCtx) {
    let v = json!({
        "stage": stage,
        "name": name,
        "src_path": src_path,
        "gates": true,
        "no_cache": no_cache,
        "memory": ctx.memory,
        "reread": ctx.reread,
        "cont": ctx.cont,
        "author_idea": ctx.author_idea,
        "mem_phase": ctx.mem_phase,
        "bp_raw": ctx.bp_raw,
        "plan_raw": ctx.plan_raw,
        "saved_at": now_ts(),
    });
    let _ = _write(&import_gate_file(name), &format!("{}\n", v.to_string()));
}

/// 落闸：写断点 → 播暂停文案 → 返回暂停标记消息（调用处直接 return）。
fn pause_at_gate(
    name: &str,
    stage: &str,
    src_path: &str,
    no_cache: bool,
    ctx: &ImportGateCtx,
    progress: &mut dyn FnMut(&str, f64),
) -> String {
    write_import_gate(name, stage, src_path, no_cache, ctx);
    // CHG-017 三段核对闸：进度按闸分段；记忆闸与其余阶段维持现值 0.62。
    let pct = match stage {
        "gate_faction" => 0.66,
        "gate_items" => 0.70,
        _ => 0.62,
    };
    progress(import_gate_label(stage), pct);
    format!("{IMPORT_PAUSE_PREFIX}{stage}")
}

/// CHG-018：停人物闸前的人物表修补链——按原文复核关系→补缺失关系→多轮完善（2轮）→
/// 核对称呼→补全空称呼，各以 guarded_cast_step 容错；port=0 也照样尝试（失败出口出说明）。
/// 状态卡对账（reconcile_card/fill_profiles）不在此链：它依赖人物状态.md，
/// 新导入段1时记忆段未跑、卡不存在，只能留在收尾段。
/// 用户在人物闸改表后新缺的称呼由写章后自动补称呼＋手动按钮兜底，收尾段不再重跑本链。
fn pre_gate_cast_repair(name: &str, progress: &mut dyn FnMut(&str, f64)) -> String {
    let Some((store, _anchor)) = novel_cast_store_local(name) else {
        return "没有人物表目录，人物修补跳过".to_string();
    };
    let pt = cur_port();
    let mut notes: Vec<String> = Vec::new();
    progress("人物关系表：正在按原文证据复核现有关系…", 0.08);
    let (_, qmsg) = guarded_cast_step("按原文证据复核现有关系", || {
        crate::cast::novel_cast_audit_relations(&novel_root(), &store, name, pt, &cur_model())
    });
    if !qmsg.is_empty() {
        notes.push(qmsg);
    }
    progress("人物关系表：正在按原文补缺失关系…", 0.14);
    let (_, fmsg) = guarded_cast_step("按原文补缺失关系", || {
        crate::cast::novel_cast_fill_relations(&novel_root(), &store, name, pt, &cur_model())
    });
    if !fmsg.is_empty() {
        notes.push(fmsg);
    }
    progress("人物关系表：正在多轮完善关系和称呼（2 轮）…", 0.20);
    let mut rprog = |st: &str, pc: f64| progress(st, 0.20 + 0.28 * pc.clamp(0.0, 1.0));
    let (_, rnmsg) = guarded_cast_step("多轮完善关系和称呼", || {
        crate::cast::novel_cast_refine_p(
            &novel_root(),
            &store,
            name,
            pt,
            &cur_model(),
            2,
            &mut rprog,
        )
    });
    if !rnmsg.is_empty() {
        notes.push(rnmsg);
    }
    progress("人物关系表：正在核对关系里的称呼…", 0.50);
    let (_, cmsg) = guarded_cast_step("核对关系里的称呼", || {
        crate::cast::novel_cast_fill_calls(&novel_root(), &store, name, pt, &cur_model())
    });
    if !cmsg.is_empty() {
        notes.push(cmsg);
    }
    progress("人物关系表：正在自动补全空称呼…", 0.52);
    let mut iprog = |st: &str, pc: f64| progress(st, 0.52 + 0.06 * pc.clamp(0.0, 1.0));
    let (_, imsg) = guarded_cast_step("自动补全空称呼", || {
        crate::cast::novel_cast_infer_calls(
            &novel_root(),
            &store,
            name,
            pt,
            &cur_model(),
            &mut iprog,
        )
    });
    if !imsg.is_empty() {
        notes.push(imsg);
    }
    // QCK-333 挂点 A：叙事角色推理（人物段）前移到人物闸暂停前——人物表与正文此时已落盘，
    // 用户停人物闸即可看/改「叙事角色」列；只跑 Roles（势力段留给势力闸后的 Facs 轮）。
    progress("人物表：正在推理叙事角色…", 0.58);
    let mut nprog = |st: &str, pc: f64| progress(st, 0.58 + 0.06 * pc.clamp(0.0, 1.0));
    let (_, nrmsg) = guarded_cast_step("推理叙事角色（人物段）", || {
        crate::cast::novel_cast_infer_roles(
            &novel_root(),
            &store,
            name,
            pt,
            &cur_model(),
            crate::cast::RoleInferMode::Roles,
            &mut nprog,
        )
    });
    if !nrmsg.is_empty() {
        notes.push(nrmsg);
    }
    // QCK-336：原第七步「装备槽位提取」已迁到记忆段前半（run_memory_front_segment）——
    // 槽位提取只认书目录 设定卡.md，而设定卡是记忆段四卡产物，段1 时必然不在盘、永远空跑。
    notes.join("；")
}

// ---------------------------------------------------------------- CHG-008 T-002 势力提取

/// 势力提取系统提示词（全脱敏通用口径）。
const FACTION_SYS: &str = "你是小说结构分析助手：只按给定原文判断，不编造、不脑补书外信息；输出一个 JSON 对象，不输出 JSON 以外的字。";

/// 势力提取分批提示词：只写通用判定规则（组织 vs 临时结伴交模型判、家族可作最小势力单元、
/// 没有就报无），绝不出现任何具体书名/人名/势力名/关系组合/剧情例子。
fn faction_scan_prompt(
    book_base: &str,
    people_block: &str,
    piece: &str,
    off: usize,
    end: usize,
    total: usize,
) -> String {
    format!(
        "任务：判断这本书有没有势力结构（门派、组织、家族、阵营、团体、国家等，是否算势力由你按原文判：\
正式组织算，临时结伴不算；家庭题材的书里，只要存在共同生活的家庭或家族，就一律计为最小势力单元并报「有」；确实没有就报「无」，绝不硬造）。\n\
已知人物表（人名（别称）身份）：\n{people_block}\n\
下面是《{book_base}》原文第 {off}～{end} 字（全书共 {total} 字）。只根据这段原文和已知人物表提取；\
名称、别称、类型、关系词一律用原文用词；「上级」只在原文明确写出从属/隶属时才填，拿不准留空；\
「章号」按这段里出现的章节标记填，标记不在这段就填 0；「原文」必须是这段里逐字出现的引句，没有就留空。\n\
{piece}\n\
只输出一个 JSON 对象：\n\
{{\"有势力结构\":\"有或无\",\"势力\":[{{\"名称\":\"\",\"别称\":\"\",\"类型\":\"\",\"上级\":\"\",\"描述\":\"\",\"原文\":\"\"}}],\
\"初始归属\":[{{\"人物\":\"\",\"势力\":\"\",\"加入或退出\":\"加入或退出\",\"章号\":0,\"原文\":\"\"}}],\
\"势力关系\":[{{\"甲\":\"\",\"乙\":\"\",\"关系\":\"\",\"原文\":\"\"}}],\"说明\":\"\"}}\n\
本段没检出势力结构时「有势力结构」填「无」，并在「说明」写一句依据。"
    )
}

/// 本块内部用的轻取数壳（cast 模块私有的 s/arr/i64_of 在这不可见）。
fn fac_str(v: &Value, k: &str) -> String {
    v.get(k).and_then(Value::as_str).unwrap_or("").to_string()
}
fn fac_arr<'a>(v: &'a Value, k: &str) -> &'a [Value] {
    v.get(k)
        .and_then(Value::as_array)
        .map(|a| a.as_slice())
        .unwrap_or(&[])
}
fn fac_i64(v: &Value, k: &str) -> i64 {
    v.get(k).and_then(Value::as_i64).unwrap_or(0)
}

/// 已知人物表块：人名（别称）身份，前 300 人封顶（防提示词爆量）。
fn faction_people_block(people: &[Value]) -> String {
    let mut lines: Vec<String> = Vec::new();
    for p in people.iter().take(300) {
        let nm = fac_str(p, "name");
        if nm.is_empty() {
            continue;
        }
        let als: Vec<String> = fac_arr(p, "aliases")
            .iter()
            .filter_map(Value::as_str)
            .map(|x| x.to_string())
            .collect();
        let ks: Vec<String> = fac_arr(p, "kinds")
            .iter()
            .filter_map(Value::as_str)
            .map(|x| x.to_string())
            .collect();
        lines.push(format!("{nm}（{}）{}", als.join("、"), ks.join("、")));
    }
    if lines.is_empty() {
        "（空）".to_string()
    } else {
        lines.join("\n")
    }
}

/// 势力提取整本跑（guarded_cast_step 内部体）：照 cast_scan 分批口径读原书 txt，
/// 逐批喂模型累积，收齐后走 faction.rs 纯函数建表并落盘。失败返回说明不落盘（▶ 可重试）。
fn faction_scan_run(
    path: &str,
    store: &std::path::Path,
    anchor: &std::path::Path,
    port: u16,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let cast_fn = crate::cast::cast_file(store, anchor);
    let Some(cur) = crate::cast::load_file(&cast_fn) else {
        return (false, "人物表还没落成文件，势力提取跳过".to_string());
    };
    let people = fac_arr(&cur, "people").to_vec();
    if people.is_empty() {
        return (true, "人物表没人物，势力提取没做".to_string());
    }
    let abspath_src = abspath(path);
    let src = Path::new(&abspath_src);
    let (text, _enc, _trunc) = match crate::novel::read_text_file(src, 40_000_000) {
        Ok(x) => x,
        Err(e) => return (false, format!("原书 txt 读不到：{e}")),
    };
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    if total == 0 {
        return (false, "原书 txt 是空的，势力提取跳过".to_string());
    }
    let ctx = env().ctx;
    let step = crate::style::chunk_chars(ctx).max(1);
    let base = src
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    let people_block = faction_people_block(&people);
    let mut acc = json!({"有势力结构":"无","势力":[],"初始归属":[],"势力关系":[],"说明":""});
    let mut notes: Vec<String> = Vec::new();
    let mut off = 0usize;
    while off < total {
        if stop() {
            return (false, "已取消，势力表没落盘（▶ 续跑可重试）".to_string());
        }
        let mut end = total.min(off + step);
        if end < total {
            let start = off + step / 2;
            'outer: for p in ['。', '！', '？', '…', '\n'] {
                if start < end {
                    if let Some(rel) = chars[start..end].iter().rposition(|c| *c == p) {
                        let i = start + rel;
                        if i > off {
                            end = i + 1;
                            break 'outer;
                        }
                    }
                }
            }
        }
        let pstart = off.saturating_sub(300);
        let piece: String = chars[pstart..end].iter().collect();
        let prompt = faction_scan_prompt(&base, &people_block, &piece, off, end, total);
        progress(
            &format!(
                "势力提取：{off}～{end} 字 / 共 {total} 字，已记 {} 个势力…",
                fac_arr(&acc, "势力").len()
            ),
            0.06 + 0.05 * ((end as f64 / total as f64).clamp(0.0, 1.0)),
        );
        let mt_raw = ctx as i64 - (step as f64 * 1.5) as i64 - 512;
        let max_tokens = 1024i64.max(mt_raw).min(16384) as u64;
        let r = match crate::novel::chat_opt(
            port,
            &prompt,
            FACTION_SYS,
            max_tokens,
            0.1,
            &cur_model(),
            crate::novel::ChatOpts {
                think: None,
                remote_think: None,
                top_p: None,
                top_k: None,
                presence_penalty: None,
            },
        ) {
            Ok(r) => r,
            Err(e) => {
                return (
                    false,
                    format!("第 {off} 字这块势力扫不动（{e}），表没落盘，▶ 续跑可重试"),
                );
            }
        };
        match crate::cast::faction_model_json(&r.text) {
            Some(got) => crate::cast::faction_merge_chunk(&mut acc, &got),
            None => notes.push(format!("第 {off} 字这块模型输出不是能认的 JSON，跳过这块")),
        }
        off = end;
    }
    // 累积 JSON → 势力表＋人物 affil 补丁（纯函数，机械校验全在 faction.rs）
    let (facs, mut warns) = crate::cast::faction_table_from_model(&acc, &text);
    let (new_people, awarns) = crate::cast::faction_affil_people(&acc, &people, &facs, &text);
    warns.extend(awarns);
    warns.extend(notes);
    // CHG-033 REQ-002：语义去重模型步——有疑似组→落未合并表＋pending，不写人物表（去重后才绑）；
    // 零组（含模型失败/不可认兜底）→照旧立刻绑定落盘（零回归）。
    // QCK-325：透传新归属人表＋现表边（含派生边口径）供去重步A与关系证据过滤。
    // 别名变量保 dedup_call 调用单行（qck 守卫钉字面量，rustfmt 折断即断）。
    let np = &new_people;
    let ce = crate::cast::all_edges(&cur);
    let nr = novel_root();
    let (dgroups, dnotes) = crate::cast::dedup_call(port, &facs, np, &ce, &base, &nr);
    warns.extend(dnotes);
    if !dgroups.is_empty() {
        if let Err(e) = crate::cast::pending_write(&cast_fn, &dgroups, Some(&json!(new_people))) {
            return (false, format!("势力去重提案落盘失败：{e}"));
        }
        if let Err(e) = crate::cast::faction_save(&cast_fn, &facs) {
            return (false, format!("势力表落盘失败：{e}"));
        }
        let mut dmsg = format!(
            "建了 {} 个势力，模型判出 {} 组疑似异名同势力；归属绑定没做，停在势力闸等去重确认",
            fac_arr(&facs, "factions").len(),
            dgroups.len()
        );
        if !warns.is_empty() {
            dmsg.push_str(&format!(
                "；核对说明 {} 条（前 3 条：{}）",
                warns.len(),
                warns.iter().take(3).cloned().collect::<Vec<_>>().join("；")
            ));
        }
        return (true, dmsg);
    }
    if new_people != people {
        let mut cv = cur.clone();
        cv["people"] = json!(new_people);
        if let Err(e) = crate::cast::save(store, anchor, &cv) {
            return (false, format!("势力归属写回人物表失败：{e}"));
        }
    }
    if let Err(e) = crate::cast::faction_save(&cast_fn, &facs) {
        return (false, format!("势力表落盘失败：{e}"));
    }
    let note = fac_str(&facs, "note");
    let say = if !note.trim().is_empty() {
        note
    } else {
        let affil_n = new_people
            .iter()
            .flat_map(|p| crate::cast::affil_events(p))
            .count();
        format!(
            "建了 {} 个势力、{} 条势力关系、{} 条归属事件",
            fac_arr(&facs, "factions").len(),
            fac_arr(&facs, "fedges").len(),
            affil_n
        )
    };
    let mut msg = say;
    if !warns.is_empty() {
        msg.push_str(&format!(
            "；核对说明 {} 条（前 3 条：{}）",
            warns.len(),
            warns.iter().take(3).cloned().collect::<Vec<_>>().join("；")
        ));
    }
    (true, msg)
}

/// CHG-008 T-002：势力提取（CHG-017 起挂在续跑 gate_cast 闸后）。绝不阻断落闸：
/// 无服务/扫描失败只出说明文案（进活动日志），▶ 续跑可重试；势力表已建过（factions
/// 或 note 非空）→ 跳过不重扫（QCK-298 first-version-wins），删文件或重新提取才重扫。
fn extract_factions(
    name: &str,
    path: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> String {
    let Some((store, anchor)) = novel_cast_store_local(name) else {
        return "没有人物表目录，势力提取跳过".to_string();
    };
    let cast_fn = crate::cast::cast_file(&store, &anchor);
    // CHG-033：去重提案未决→不重扫不覆盖，直接等确认（幂等，保护未决提案）。
    if crate::cast::pending_load(&cast_fn).is_some() {
        return "势力去重提案还没处理：没再整本重扫，先在『人物·势力』页处理确认（合并或全部拒绝）"
            .to_string();
    }
    if crate::cast::faction_file(&cast_fn).is_file() {
        let (fac, fwarns) = crate::cast::faction_load(&cast_fn);
        if crate::cast::faction_built(&fac) {
            return "势力表已建过，没再整本扫".to_string();
        }
        if !fwarns.is_empty() {
            // 文件形状不对（比如 kind 串了）：按没建过处理，警告进日志后重扫覆盖。
            act_log(
                "小说工坊",
                &format!("《{name}》势力表读取：{}", fwarns.join("；")),
            );
        }
    }
    let port = cur_port();
    if port == 0 {
        return "没起模型服务，势力提取没做（▶ 续跑会再试）".to_string();
    }
    let (_, msg) = guarded_cast_step("势力提取", || {
        faction_scan_run(path, &store, &anchor, port, progress, stop)
    });
    msg
}

/// CHG-033 T-003：手动势力语义去重扫描（job 体）：只判不写人物表/势力表，
/// 有疑似组→写 pending（仅 groups，无 new_people）等确认；已有未决提案不覆盖（幂等）。
pub fn novel_faction_dedup_scan(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let Some((store, anchor)) = novel_cast_store_local(name) else {
        return (false, "没有人物表目录，去重扫描没做".to_string());
    };
    let cast_fn = crate::cast::cast_file(&store, &anchor);
    if crate::cast::pending_load(&cast_fn).is_some() {
        return (
            true,
            "已有没处理的势力去重提案，不覆盖：先处理待确认再重扫".to_string(),
        );
    }
    let (facs, _) = crate::cast::faction_load(&cast_fn);
    let fac_n = fac_arr(&facs, "factions")
        .iter()
        .filter(|f| !fac_str(f, "name").trim().is_empty())
        .count();
    if !crate::cast::faction_file(&cast_fn).is_file() || fac_n == 0 {
        return (false, "还没建势力表".to_string());
    }
    if fac_n < 2 {
        return (true, "势力不足两个，无需去重".to_string());
    }
    if stop() {
        return (false, "已取消，去重提案没写".to_string());
    }
    let port = cur_port();
    if port == 0 {
        return (false, "没起模型服务，去重扫描没做".to_string());
    }
    progress("势力去重：模型正在核对疑似异名同势力…", 0.2);
    // QCK-325：手动扫描 load 人物表透传 people＋边（含派生边口径），只透传不加判断。
    let cast =
        crate::cast::load_file(&cast_fn).unwrap_or_else(|| json!({"people": [], "edges": []}));
    let cp = fac_arr(&cast, "people").to_vec();
    let ce = crate::cast::all_edges(&cast);
    let (groups, notes) = crate::cast::dedup_call(port, &facs, &cp, &ce, name, &novel_root());
    if groups.is_empty() {
        let mut msg = "去重扫描完成：没判出疑似重复势力".to_string();
        if !notes.is_empty() {
            msg.push_str(&format!(
                "；核对说明：{}",
                notes.iter().take(3).cloned().collect::<Vec<_>>().join("；")
            ));
        }
        return (true, msg);
    }
    if let Err(e) = crate::cast::pending_write(&cast_fn, &groups, None) {
        return (false, format!("势力去重提案落盘失败：{e}"));
    }
    progress("势力去重：提案已写入，等作者确认", 0.9);
    let mut msg = format!(
        "判出 {} 组疑似重复势力，去重确认已就位（归属绑定没动）",
        groups.len()
    );
    if !notes.is_empty() {
        msg.push_str(&format!(
            "；核对说明：{}",
            notes.iter().take(3).cloned().collect::<Vec<_>>().join("；")
        ));
    }
    (true, msg)
}

/// CHG-012 T-002：物品提取（CHG-017 起挂在续跑 gate_faction 闸后）。绝不阻断落闸：
/// 无服务/扫描失败只出说明文案（进活动日志），▶ 续跑可重试；物品账已建过（items 或 note
/// 非空）→ 跳过不重扫（first-version-wins 同势力表），删文件或重新提取才重扫。
/// 落新闸 gate_items（三段核对闸之一）。
fn extract_items(
    name: &str,
    path: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> String {
    let Some((store, anchor)) = novel_cast_store_local(name) else {
        return "没有人物表目录，物品提取跳过".to_string();
    };
    let cast_fn = crate::cast::cast_file(&store, &anchor);
    if crate::cast::items_file(&cast_fn).is_file() {
        let (its, iwarns) = crate::cast::items_load(&cast_fn);
        if crate::cast::items_built(&its) {
            return "物品账已建过，没再整本扫".to_string();
        }
        if !iwarns.is_empty() {
            // 文件形状不对（比如 kind 串了）：按没建过处理，警告进日志后重扫覆盖。
            act_log(
                "小说工坊",
                &format!("《{name}》物品账读取：{}", iwarns.join("；")),
            );
        }
    }
    let port = cur_port();
    if port == 0 {
        return "没起模型服务，物品提取没做（▶ 续跑会再试）".to_string();
    }
    let (_, msg) = guarded_cast_step("物品提取", || {
        item_scan_run(name, path, &store, &anchor, port, progress, stop)
    });
    msg
}

/// 物品提取分批提示词：只写通用判定规则（名册/身体部位也算物品交模型按原文判、
/// 有没有成账的结构交模型判、没有就报无），绝不出现任何具体书名/人名/物品名/剧情例子。
fn item_scan_prompt(
    book_base: &str,
    people_block: &str,
    faction_block: &str,
    slot_block: &str,
    piece: &str,
    off: usize,
    end: usize,
    total: usize,
) -> String {
    format!(
        "任务：判断这本书有没有值得单独记的物品账（器物、装备、消耗品、多人组合名册、身体部位\
都算物品；是否有值得建账的结构由你按原文判，确实没有就报「无」，绝不硬造）。\n\
已知人物表（人名（别称）身份）：\n{people_block}\n\
已知势力表（势力名）：\n{faction_block}\n\
已知装备槽位（槽位名词表，可能为空）：\n{slot_block}\n\
下面是《{book_base}》原文第 {off}～{end} 字（全书共 {total} 字）。只根据这段原文和已知表提取；\
名称、类目、状态、所在一律优先用原文用词（词表对不上也没关系，软件会机械落回）；\
「持有者」是现在拿着/使用/佩戴这个物品的人物（可多个，照人物表标准名或别称填）；\\
「槽位」：这件物品如果按原文挂在某个装备槽位上，从上面已知装备槽位词表里照抄一个填，\
词表里没有或它不是槽位物品就留空，绝不自己发明槽位名；\
「归属人」是这件东西最终归谁（人物或势力），暂时持有（如借用、代管）不算归属人，填法：\
「归属人」填名字、「归属人类型」填「人物」或「势力」，判不出就留空；\
「定位」按对全书剧情的重要性填：贯穿／重要／普通／可有可无；「排名」只给贯穿级的重点器物填，\
其余留 0；「章号」按这段里出现的章节标记填，不在这段就填 0；「首现章」「首现日」填这件物品全书\
最早出现的章号/故事日，只抄原文里明确写得出、可判定的，判不出就留空或填 0，绝不许编；\
「原文」必须是这段里逐字出现的\
引句，没有就留空。\n\
{piece}\n\
只输出一个 JSON 对象：\n\
{{\"有物品结构\":\"有或无\",\"物品清单\":[{{\"名称\":\"\",\"类目\":\"\",\"品级\":\"\",\"数量\":0,\"状态\":\"\",\"所在\":\"\",\"槽位\":\"\",\"持有者\":\"\",\"归属人\":\"\",\"归属人类型\":\"\",\"描述\":\"\",\"定位\":\"\",\"排名\":0,\"首现章\":0,\"首现日\":0,\"原文\":\"\"}}],\"说明\":\"\"}}\n\
本段没检出物品账结构时「有物品结构」填「无」，并在「说明」写一句依据。"
    )
}

/// 物品提取整本跑（guarded_cast_step 内部体）：照 faction_scan_run 分批口径读原书 txt，
/// 逐批喂模型累积，收齐后走 items.rs 纯函数建表并落盘。失败返回说明不落盘（▶ 可重试）。
fn item_scan_run(
    name: &str,
    path: &str,
    store: &std::path::Path,
    anchor: &std::path::Path,
    port: u16,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> (bool, String) {
    let cast_fn = crate::cast::cast_file(store, anchor);
    let Some(cur) = crate::cast::load_file(&cast_fn) else {
        return (false, "人物表还没落成文件，物品提取跳过".to_string());
    };
    let people = fac_arr(&cur, "people").to_vec();
    if people.is_empty() {
        return (true, "人物表没人物，物品提取没做".to_string());
    }
    let (facs, _) = crate::cast::faction_load(&cast_fn);
    let abspath_src = abspath(path);
    let src = Path::new(&abspath_src);
    let (text, _enc, _trunc) = match crate::novel::read_text_file(src, 40_000_000) {
        Ok(x) => x,
        Err(e) => return (false, format!("原书 txt 读不到：{e}")),
    };
    let chars: Vec<char> = text.chars().collect();
    let total = chars.len();
    if total == 0 {
        return (false, "原书 txt 是空的，物品提取跳过".to_string());
    }
    let ctx = env().ctx;
    let step = crate::style::chunk_chars(ctx).max(1);
    let base = src
        .file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_default();
    let people_block = faction_people_block(&people);
    let faction_names: Vec<String> = fac_arr(&facs, "factions")
        .iter()
        .map(|f| fac_str(f, "name"))
        .filter(|x| !x.is_empty())
        .collect();
    let faction_block = if faction_names.is_empty() {
        "（空）".to_string()
    } else {
        faction_names.join("、")
    };
    // QCK-334 搭便车：物品扫注入书级槽位词表，让模型照抄「槽位」注记。
    let (sl_tab, _swarns) = crate::cast::slots_load(&cast_fn);
    let slot_names: Vec<String> = fac_arr(&sl_tab, "slots")
        .iter()
        .map(|x| fac_str(x, "name"))
        .filter(|x| !x.is_empty())
        .collect();
    let slot_block = if slot_names.is_empty() {
        "（空）".to_string()
    } else {
        slot_names.join("、")
    };
    let mut acc = json!({"有物品结构":"无","物品清单":[],"说明":""});
    let mut notes: Vec<String> = Vec::new();
    let mut off = 0usize;
    while off < total {
        if stop() {
            return (false, "已取消，物品账没落盘（▶ 续跑可重试）".to_string());
        }
        let mut end = total.min(off + step);
        if end < total {
            let start = off + step / 2;
            'outer: for p in ['。', '！', '？', '…', '\n'] {
                if start < end {
                    if let Some(rel) = chars[start..end].iter().rposition(|c| *c == p) {
                        let i = start + rel;
                        if i > off {
                            end = i + 1;
                            break 'outer;
                        }
                    }
                }
            }
        }
        let pstart = off.saturating_sub(300);
        let piece: String = chars[pstart..end].iter().collect();
        let prompt = item_scan_prompt(
            &base,
            &people_block,
            &faction_block,
            &slot_block,
            &piece,
            off,
            end,
            total,
        );
        progress(
            &format!(
                "物品提取：{off}～{end} 字 / 共 {total} 字，已记 {} 件物品…",
                fac_arr(&acc, "物品清单").len()
            ),
            0.11 + 0.05 * ((end as f64 / total as f64).clamp(0.0, 1.0)),
        );
        let mt_raw = ctx as i64 - (step as f64 * 1.5) as i64 - 512;
        let max_tokens = 1024i64.max(mt_raw).min(16384) as u64;
        let r = match crate::novel::chat_opt(
            port,
            &prompt,
            FACTION_SYS,
            max_tokens,
            0.1,
            &cur_model(),
            crate::novel::ChatOpts {
                think: None,
                remote_think: None,
                top_p: None,
                top_k: None,
                presence_penalty: None,
            },
        ) {
            Ok(r) => r,
            Err(e) => {
                return (
                    false,
                    format!("第 {off} 字这块物品扫不动（{e}），账没落盘，▶ 续跑可重试"),
                );
            }
        };
        match crate::cast::item_model_json(&r.text) {
            Some(got) => crate::cast::items_merge_chunk(&mut acc, &got),
            None => notes.push(format!("第 {off} 字这块模型输出不是能认的 JSON，跳过这块")),
        }
        off = end;
    }
    // 累积 JSON → 物品账（纯函数，词表落回/owner 校验/排名补序全在 items.rs）
    let (mut its, mut warns) = crate::cast::build_items_table(&acc, &cur, &facs, &text);
    warns.extend(notes);
    // QCK-326：建账后自动语义去重（判断全归模型，代码只做机械并账；账行数≥2 才跑）。
    // 整段失败降级＝现状行为：账照落、闸照停，绝不阻断（guarded_cast_step 口径内）。
    let dedup_say = {
        let item_rows = fac_arr(&its, "items").to_vec();
        if item_rows.len() < 2 {
            None
        } else {
            progress("物品去重：模型正在核对疑似异名同物…", 0.14);
            let (dgroups, dwarns) =
                crate::cast::item_dedup_call(port, &item_rows, name, &novel_root());
            warns.extend(dwarns);
            if dgroups.is_empty() {
                None
            } else {
                // 先落未并账版供 snap 留底，再机械并账重落（留底失败＝不并，保现状）。
                if let Err(e) = crate::cast::items_save(&cast_fn, &its) {
                    warns.push(format!("物品去重留底前置落盘失败（{e}），本轮不去重"));
                    None
                } else {
                    let ifp = crate::cast::items_file(&cast_fn);
                    let (snap_ok, snap_msg, _) =
                        crate::cast::snap_save(&ifp, "物品去重合并前自动留底");
                    if !snap_ok {
                        warns.push(format!("物品去重留底失败（{snap_msg}），本轮不并账"));
                        None
                    } else {
                        let (mrows, n_merged) = crate::cast::merge_item_groups(item_rows, &dgroups);
                        if n_merged == 0 {
                            None
                        } else {
                            its["items"] = json!(mrows);
                            warns.extend(crate::cast::item_fix_ranks(&mut its));
                            if let Err(e) = crate::cast::items_save(&cast_fn, &its) {
                                warns.push(format!(
                                    "物品去重并账落盘失败（{e}），账保留留底前版本口径"
                                ));
                                None
                            } else {
                                Some(format!("物品去重：并了 {n_merged} 组疑似异名同物"))
                            }
                        }
                    }
                }
            }
        }
    };
    if let Err(e) = crate::cast::items_save(&cast_fn, &its) {
        return (false, format!("物品账落盘失败：{e}"));
    }
    // QCK-334：建账收尾机械生成初始占用快照（导入只产 occ 与 unknown，empty 留给写后链与手改）。
    warns.extend(crate::cast::slots_occ_sync(&cast_fn));
    let note = fac_str(&its, "note");
    let say = if !note.trim().is_empty() {
        note
    } else {
        format!("建了 {} 件物品", fac_arr(&its, "items").len())
    };
    let mut msg = say;
    if let Some(say) = dedup_say {
        msg.push_str(&format!("；{say}"));
    }
    if !warns.is_empty() {
        msg.push_str(&format!(
            "；核对说明 {} 条（前 3 条：{}）",
            warns.len(),
            warns.iter().take(3).cloned().collect::<Vec<_>>().join("；")
        ));
    }
    (true, msg)
}

/// CHG-008 T-002：导入收口（打年龄锚同处）——affil 事件缺 day 的按章号从时间线补 day
/// （`cast_chapter_story_day` 同款机械口径）；没时间线/没章号 → day 继续缺省（推导按章序兜底）。
fn anchor_affil_days(name: &str) -> String {
    let Some((store, anchor)) = novel_cast_store_local(name) else {
        return String::new();
    };
    let cast_fn = crate::cast::cast_file(&store, &anchor);
    let Some(mut cv) = crate::cast::load_file(&cast_fn) else {
        return String::new();
    };
    let mut pending = 0usize;
    for p in fac_arr(&cv, "people") {
        for ev in crate::cast::affil_events(p) {
            if fac_i64(&ev, "day") <= 0 && fac_i64(&ev, "no") > 0 {
                pending += 1;
            }
        }
    }
    if pending == 0 {
        return String::new();
    }
    let d = crate::novel::book_dir(&novel_root(), name);
    let raw = crate::novel::read(&d.join(crate::novel::TIMELINE_FILE));
    let Ok(v) = serde_json::from_str::<Value>(raw.trim()) else {
        return format!("没有可读时间线，{pending} 条归属事件的故事日先缺省");
    };
    let tl = crate::novel::timeline_normalize(v);
    let cur_day = crate::cast::cast_story_clock(&novel_root(), name)
        .map(|(dd, _)| dd)
        .unwrap_or(0);
    let mut filled = 0usize;
    if let Some(ppl) = cv.get_mut("people").and_then(Value::as_array_mut) {
        for p in ppl.iter_mut() {
            let Some(evs) = p.get_mut("affil").and_then(Value::as_array_mut) else {
                continue;
            };
            for ev in evs.iter_mut() {
                if ev.get("day").and_then(Value::as_i64).unwrap_or(0) > 0 {
                    continue;
                }
                let no = ev.get("no").and_then(Value::as_i64).unwrap_or(0);
                if no <= 0 {
                    continue;
                }
                ev["day"] = json!(crate::cast::cast_chapter_story_day(&tl, no, cur_day));
                filled += 1;
            }
        }
    }
    if filled == 0 {
        return format!("时间线对不上章号，{pending} 条归属事件的故事日先缺省");
    }
    let _ = crate::cast::save(&store, &anchor, &cv);
    format!("归属事件补故事日 {filled} 条（待补 {pending} 条）")
}

/// 人物表锚定收口（年龄锚＋归属补日）：两步都依赖时间线故事钟，必须在时间线重建之后跑（模块内聚，整块后置）。
/// QCK-323：原 _with_cast_in_import 内联块（打年龄锚＋归属补日）整块搬入，措辞不变。
fn cast_anchor_tail(name: &str) -> String {
    let mut seg: Vec<String> = Vec::new();
    if let Some((store, _anchor)) = novel_cast_store_local(name) {
        let (age_notes, card_notes) =
            crate::cast::cast_age_sync_book(&novel_root(), &store, name, 0, None);
        if !age_notes.is_empty() || !card_notes.is_empty() {
            let mut s: Vec<String> = Vec::new();
            if !age_notes.is_empty() {
                s.push(format!(
                    "年龄推进 {} 人（{}）",
                    age_notes.len(),
                    age_notes
                        .iter()
                        .take(4)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("；")
                ));
            }
            if !card_notes.is_empty() {
                s.push(format!(
                    "状态卡年龄同步 {} 处（{}）",
                    card_notes.len(),
                    card_notes
                        .iter()
                        .take(4)
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("；")
                ));
            }
            seg.push(format!("年龄锚点：{}", s.join("；")));
        }
    }
    let dmsg = anchor_affil_days(name);
    if !dmsg.is_empty() {
        seg.push(format!("归属补日：{}", dmsg));
    }
    seg.join("；")
}

/// QCK-295：ScanClean（段1 无记忆路的扫建段）完成后由 `pause_at_gate("gate_cast")` 落人物闸；
/// 扫描失败/取消不落新闸（先落的 gate_cast 断点保留，▶ 可重试这一段）。

/// `_with_cast_in_import` 的 panic 容错壳：按当前阶段收口，内部异常不让整本导入失败。
fn _with_cast_in_import_guarded(
    name: &str,
    path: &str,
    msg: String,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    genre: &str,
    no_cache: bool,
    phase: CastPhase,
    gate_ctx: &ImportGateCtx,
) -> String {
    let base_msg = msg.clone();
    let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        _with_cast_in_import(
            name,
            path,
            msg,
            &mut *progress,
            stop,
            genre,
            no_cache,
            phase,
            gate_ctx,
        )
    }));
    match res {
        Ok(s) => {
            // QCK-333 挂点 C：gates=false 全跑路收尾兜底（修 QCK-331 已知缺口）。生产 CastPhase::All
            // 仅 novel_import 的三处 gates=false 完成入口进本 wrapper——gates=true 段路收尾走
            // _timeline_import_tail 不经 wrapper、测试直调 _with_cast_in_import 也不经 wrapper，
            // 故此单点不会重复打段路。只 act_log：不改返回消息、失败不阻断；Err（panic）臂不跑。
            if phase == CastPhase::All {
                if let Some((cstore, _)) = novel_cast_store_local(name) {
                    progress("导入收尾：推理叙事角色与主要势力…", 0.96);
                    let cpt = cur_port();
                    let mut cprog =
                        |st: &str, pc: f64| progress(st, 0.96 + 0.03 * pc.clamp(0.0, 1.0));
                    let (_ok, cmsg) =
                        guarded_cast_step("推理叙事角色与主要势力", || {
                            crate::cast::novel_cast_infer_roles(
                                &novel_root(),
                                &cstore,
                                name,
                                cpt,
                                &cur_model(),
                                crate::cast::RoleInferMode::Both,
                                &mut cprog,
                            )
                        });
                    if !cmsg.is_empty() {
                        act_log(
                            "小说工坊",
                            &format!("《{name}》导入（无断点全跑）：叙事角色推理——{cmsg}"),
                        );
                    }
                }
            }
            s
        }
        Err(e) => {
            let why = cast_panic_text(e);
            let line = format!(
                "《{}》导入：人物关系表阶段内部异常，软件已自动容错继续完成导入：{}",
                name, why
            );
            act_log("小说工坊", &line);
            let warn = format!(
                "{}\n⚠ 人物关系表阶段内部异常，软件已自动容错继续完成导入：{}；关系表可在导入后再点「清洗」补一次",
                base_msg, why
            );
            _timeline_import_tail(name, warn, progress, stop)
        }
    }
}

// ---------------------------------------------------------------- 8510

/// 旧版 `novel_import` 里的嵌套 `_with_cast`：导入完顺手把人物表接上。
/// `no_cache`＝用户勾了「忽略缓存，重新提取」：
/// 已有表里有人也不再沿用，整本重扫重建（旧表**先挪进历史**＝可还原，工坊位在这期间没有表）。
pub(super) fn _with_cast_in_import(
    name: &str,
    path: &str,
    msg: String,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    genre: &str,
    no_cache: bool,
    phase: CastPhase,
    gate_ctx: &ImportGateCtx,
) -> String {
    if cur_port() == 0 {
        // QCK-295 段1 没服务可扫：CHG-018 修补链照尝试（失败出说明），再落人物闸（服务起来后点 ▶ 重扫）。
        if phase == CastPhase::ScanClean {
            let cn = pre_gate_cast_repair(name, progress);
            if !cn.is_empty() {
                act_log(
                    "小说工坊",
                    &format!("《{name}》导入分段：段1 人物修补尝试——{cn}"),
                );
            }
            // CHG-017：段1 只落人物闸，势力/物品提取移到续跑各自闸（三段核对）。
            return pause_at_gate(name, "gate_cast", path, false, gate_ctx, progress);
        }
        return msg;
    }
    // 工坊这本书的人物表存在书目录里；拿不到书目录就没表可建（不回落到文笔库那份）。
    // 用**不迁移**入口：导入自己会扫建表，绝不能把文笔库旧表（可能带错年龄）复制进来。
    let Some((store, anchor)) = novel_cast_store_local(name) else {
        if phase == CastPhase::ScanClean {
            // CHG-017：段1 只落人物闸；没目录时续跑的 extract 自落说明。
            return pause_at_gate(name, "gate_cast", path, false, gate_ctx, progress);
        }
        return msg;
    };
    let (a0, have) = novel_cast_load_local(name);
    // 勾了「忽略缓存」＝这张旧表本轮作废：先**挪**进历史（不是复制、不是删除），
    // 重扫期间工坊位置就没有表，也不会拿旧表顶替；没勾才沿用老规矩留一份历史拷贝。
    // 段3（ModelChain）不动表位：留底/挪表都在段1/段2 消费过，用户暂停期间的手改必须原样进模型链。
    let mut stash_msg = String::new();
    if no_cache && phase != CastPhase::ModelChain {
        if let Some(ap) = a0.as_ref() {
            if let Some(note) = crate::cast::workshop::stash_for_rebuild(&store, ap, name) {
                stash_msg = note;
            }
        }
    } else if a0.is_some() && phase != CastPhase::ModelChain {
        // 导入之前那张表留一份（没有表就留个空档）。
        let empty = json!({});
        let h = have.as_ref().unwrap_or(&empty);
        let _ = cast_hist_save(name, h, "import");
    }
    let people_n = have
        .as_ref()
        .and_then(|h| h.get("people"))
        .and_then(Value::as_array)
        .map(|a| a.len())
        .unwrap_or(0);
    if people_n > 0 && !no_cache && phase != CastPhase::ModelChain {
        let edges_n = have
            .as_ref()
            .and_then(|h| h.get("edges"))
            .and_then(Value::as_array)
            .map(|a| a.len())
            .unwrap_or(0);
        let mut say = format!(
            "沿用已有（{} 人 / {} 条关系），没再整本扫，继续按状态卡对账补档案",
            people_n, edges_n
        );
        let mut notes: Vec<String> = Vec::new();
        let card_txt =
            crate::novel::read(&crate::novel::book_dir(&novel_root(), name).join("人物状态.md"));
        if let (Some(a0p), Some(cur0)) = (a0.as_ref(), have.as_ref()) {
            let mut c = cur0.clone();
            c = crate::cast::fill_sex_from_card(&c, &card_txt);
            let (pm, c2) = crate::cast::fill_profile_from_card(&c, &card_txt);
            c = c2;
            if !pm.is_empty() {
                notes.extend(pm);
            }
            let _ = crate::cast::save(&store, a0p, &c);
        }
        if phase == CastPhase::ScanClean {
            // QCK-295 段1 收口：沿用＋机械清洗完成，CHG-018 立刻跑修补链，然后停人物闸等人改表（模型链留给续跑）。
            // CHG-017：段1 只落人物闸，势力/物品提取移到续跑各自闸。
            let cn = pre_gate_cast_repair(name, progress);
            act_log(
                "小说工坊",
                &format!(
                    "《{name}》导入分段：人物表沿用并机械清洗＋补称呼完成，停在人物闸{}",
                    if cn.is_empty() {
                        String::new()
                    } else {
                        format!("（{cn}）")
                    }
                ),
            );
            return pause_at_gate(name, "gate_cast", path, false, gate_ctx, progress);
        }
        let pt = cur_port();
        if pt != 0 {
            progress("人物关系表：正在用人物状态卡对账关系和档案…", 0.80);
            let (_, rmsg) = guarded_cast_step("用人物状态卡对账关系", || {
                crate::cast::novel_cast_reconcile_card(
                    &novel_root(),
                    &store,
                    name,
                    pt,
                    &cur_model(),
                )
            });
            if !rmsg.is_empty() {
                notes.push(rmsg);
            }
            progress("人物关系表：正在按状态卡/蓝图补全年龄性别…", 0.825);
            let mut pprog = |st: &str, pc: f64| progress(st, 0.825 + 0.01 * pc.clamp(0.0, 1.0));
            let (_, pfmsg) = guarded_cast_step("按状态卡/蓝图补全年龄性别", || {
                crate::cast::novel_cast_fill_profiles(
                    &novel_root(),
                    &store,
                    name,
                    pt,
                    &cur_model(),
                    &mut pprog,
                )
            });
            if !pfmsg.is_empty() {
                notes.push(pfmsg);
            }
            // CHG-018：文本类修补链（复核/补关系/多轮完善/核对称呼/补称呼）已前移到段1 停闸前，收尾只留状态卡对账。
        }
        if !notes.is_empty() {
            say += &format!("；{}", notes.join("；"));
        }
        act_log(
            "小说工坊",
            &format!("《{}》导入：人物表已有，{}", name, say),
        );
        return _timeline_import_tail(
            name,
            format!("{}\n人物关系表：{}", msg, say),
            progress,
            stop,
        );
    }
    // 勾了「忽略缓存」且原表里有人：旧表已挪进历史（可还原），本轮整本重扫建新表。
    let rescanned = no_cache && people_n > 0 && phase != CastPhase::ModelChain;
    let stash_say = if stash_msg.is_empty() {
        "忽略缓存：旧表已挪进历史（可还原），本轮整本重扫建新表".to_string()
    } else {
        format!("忽略缓存：{stash_msg}；本轮整本重扫建新表")
    };
    if rescanned {
        progress(&format!("{stash_say}…"), 0.54);
    }
    let (cok, mut cmsg) = if phase == CastPhase::ModelChain {
        // 段3：不再扫描清洗，人物表以盘上为准（函数入口刚 load 过，暂停期间的手改都在盘上）。
        progress("人物关系表：按盘上人物表开始模型核对（分段续跑）…", 0.62);
        (
            true,
            "分段续跑：关系表模型核对（以盘上人物表为准）".to_string(),
        )
    } else {
        progress(
            "正在建人物关系表（写作时按表锁人名和辈分；整本书再过一遍）…",
            0.54,
        );
        let mut adapt = |s2: &str, f: f64| {
            progress(
                &format!("建人物关系表：{}", s2),
                0.54 + 0.085 * 1.0f64.min(f),
            )
        };
        // 都按续扫走：勾「忽略缓存」时旧表已挪进历史，这里是**空表**，resume=true 就是整本扫建；
        // 蓝图前那段预扫（ensure_import_cast_for_blueprint）已经扫过的话，这里只补完剩下的轮次，不重复烧模型。
        let (resume, merge) = (true, true);
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            novel_cast_scan(
                name,
                Path::new(&abspath(path)),
                &mut adapt,
                stop,
                resume,
                merge,
                None,
                genre.trim(),
            )
        })) {
            Ok((a, b, _)) => (a, b),
            Err(e) => (
                false,
                format!(
                    "⚠ 建人物关系表内部异常，软件已自动容错继续：{}",
                    cast_panic_text(e)
                ),
            ),
        }
    };
    if rescanned {
        cmsg = format!("{stash_say}；{cmsg}");
    }
    // 补口 B：no_cache 轮扫完/中断/失败后，如果工坊位只剩一张 0 人 0 关系的空档
    // （扫描过程在中断和失败出口也会落盘），把它清掉——界面应显示「无表」引导而不是「0 人」。
    // 旧内容早已挪进历史，删这张空档不丢东西；补性别只会改已有人的字段，不会增人，先清后补都安全。
    if no_cache && phase != CastPhase::ModelChain {
        let fp = crate::cast::cast_file(&store, &anchor);
        if fp.is_file() {
            let cur = crate::cast::load_file(&fp).unwrap_or_else(|| json!({}));
            let people_n = cur
                .get("people")
                .and_then(Value::as_array)
                .map(|a| a.len())
                .unwrap_or(0);
            let edges_n = cur
                .get("edges")
                .and_then(Value::as_array)
                .map(|a| a.len())
                .unwrap_or(0);
            if people_n == 0 && edges_n == 0 && std::fs::remove_file(&fp).is_ok() {
                let hist_note = if rescanned {
                    "；旧表在历史「重扫前主表」可还原"
                } else {
                    ""
                };
                cmsg = format!("{cmsg}。重扫没产出人物，空表已清掉{hist_note}");
            }
        }
    }
    if cok {
        // 把人物状态卡里的性别补进人物表并落盘（read_table 只在内存补）；段3 不再动表位。
        if phase != CastPhase::ModelChain {
            if let (_fp, Some(c_opt)) = crate::cast::workshop::read_table(&store, &anchor, name) {
                if c_opt.is_object() {
                    let _ = crate::cast::save(&store, &anchor, &c_opt);
                }
            }
        }
        if phase == CastPhase::ScanClean {
            // QCK-295 段1 收口：扫描＋机械清洗完成，CHG-018 立刻跑修补链，落人物闸等人改表；模型链留给续跑。
            // CHG-017：段1 只落人物闸，势力/物品提取移到续跑各自闸。
            let cn = pre_gate_cast_repair(name, progress);
            act_log(
                "小说工坊",
                &format!(
                    "《{name}》导入分段：人物关系表扫描与机械清洗＋补称呼完成，停在人物闸（{cmsg}{}）",
                    if cn.is_empty() {
                        String::new()
                    } else {
                        format!("；补称呼：{cn}")
                    }
                ),
            );
            return pause_at_gate(name, "gate_cast", path, false, gate_ctx, progress);
        }
        // 导入建表后用人物状态卡对账补关系（与写章后对账同一套）
        let pt = cur_port();
        if pt != 0 {
            progress("人物关系表：正在用人物状态卡对账关系…", 0.63);
            let (_, rmsg) = guarded_cast_step("用人物状态卡对账关系", || {
                crate::cast::novel_cast_reconcile_card(
                    &novel_root(),
                    &store,
                    name,
                    pt,
                    &cur_model(),
                )
            });
            if !rmsg.is_empty() {
                cmsg = format!("{}；卡对账：{}", cmsg, rmsg);
            }
            progress("人物关系表：正在按状态卡/蓝图补全年龄性别…", 0.665);
            let mut pprog = |st: &str, pc: f64| progress(st, 0.665 + 0.02 * pc.clamp(0.0, 1.0));
            let (_, pfmsg) = guarded_cast_step("按状态卡/蓝图补全年龄性别", || {
                crate::cast::novel_cast_fill_profiles(
                    &novel_root(),
                    &store,
                    name,
                    pt,
                    &cur_model(),
                    &mut pprog,
                )
            });
            if !pfmsg.is_empty() {
                cmsg = format!("{}；{}", cmsg, pfmsg);
            }
            // CHG-018：文本类修补链已前移到段1 停闸前，收尾只留状态卡对账两步。
            progress("人物关系表：正在入库…", 0.985);
        }
        act_log(
            "小说工坊",
            &format!("《{}》导入后建人物关系表：{}", name, cmsg),
        );
        if phase == CastPhase::ModelChain {
            // QCK-295 收尾段不在链内跑时间线：resume 按"分镜（新指纹重拆）→时间线→删断点"接上。
            // QCK-323：锚定收口同样推迟——由 finish_segmented_import 在时间线之后跑 cast_anchor_tail。
            return format!("{}\n人物关系表：{}", msg, cmsg);
        }
        let out = _timeline_import_tail(
            name,
            format!("{}\n人物关系表：{}", msg, cmsg),
            progress,
            stop,
        );
        let am = cast_anchor_tail(name);
        if am.is_empty() {
            return out;
        }
        return format!("{}\n{}", out, am);
    }
    act_log(
        "小说工坊",
        &format!("《{}》导入后建人物关系表失败：{}", name, cmsg),
    );
    if phase == CastPhase::ScanClean {
        // QCK-295 段1 扫描失败/被取消：不落新闸也不删旧闸（出口 a 已先落 gate_cast 断点），▶ 可重试这一段。
        return format!("{msg}\n⚠ 人物关系表没建成（{cmsg}）；断点停在人物闸，可点 ▶ 重试这一段");
    }
    _timeline_import_tail(
        name,
        format!(
            "{}\n⚠ 人物关系表没建成（{}）；文笔库 → 人物表 可以单独补建",
            msg, cmsg
        ),
        progress,
        stop,
    )
}

pub(super) fn _timeline_import_tail(
    name: &str,
    msg: String,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
) -> String {
    if cur_port() == 0 || stop() {
        return msg;
    }
    let mut p2 = |st: &str, pc: f64| {
        progress(
            &format!("时间线：{}", st),
            0.985 + 0.01 * pc.clamp(0.0, 1.0),
        );
    };
    let (ok, m) = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        novel_timeline_rebuild(name, &mut p2, stop)
    })) {
        Ok(v) => v,
        Err(e) => (
            false,
            format!(
                "⚠ 时间线阶段内部异常，软件已自动容错继续：{}",
                cast_panic_text(e)
            ),
        ),
    };
    if ok {
        format!("{}\n时间线：{}", msg, m)
    } else {
        format!("{}\n⚠ 时间线没建成：{}", msg, m)
    }
}

/// 在生成续写蓝图前，先把原书人物表+关系表拆出来作为人物事实注入蓝图提示词。
fn ensure_import_cast_for_blueprint(
    name: &str,
    path: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    genre: &str,
    no_cache: bool,
) {
    // 蓝图前的这段也走**不迁移**入口：只认工坊自己已有的表。
    let Some((store, _anchor)) = novel_cast_store_local(name) else {
        return;
    };
    let (_, have) = novel_cast_load_local(name);
    let has_people = have
        .as_ref()
        .and_then(|v| v.get("people"))
        .and_then(Value::as_array)
        .map(|a| !a.is_empty())
        .unwrap_or(false);
    if has_people {
        // 勾了「忽略缓存」：随后整本重扫从零重建，旧表这次复核的结果一定被盖掉，别白烧一次模型。
        if no_cache {
            progress("忽略缓存：跳过旧表复核，随后整本重建…", 0.04);
            return;
        }
        if cur_port() != 0 && !stop() {
            progress("正在按原文证据复核已有原书人物关系表…", 0.04);
            let _ = crate::cast::novel_cast_audit_relations(
                &novel_root(),
                &store,
                name,
                cur_port(),
                &cur_model(),
            );
        }
        return;
    }
    if cur_port() == 0 || stop() {
        return;
    }
    let src = novel_meta(name)
        .get("src")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| abspath(path));
    if !Path::new(&src).is_file() {
        progress(
            &format!(
                "原书 txt 不在（{src}），蓝图这次没有人物事实注入；人物表不会拿旧表顶替，\
要建表就在人物表页点「给这本书建人物表…」并填对原书路径"
            ),
            0.045,
        );
        return;
    }
    progress("正在先提取原书人物表与关系表（供续写蓝图使用）…", 0.045);
    let mut adapt = |s2: &str, pc: f64| {
        progress(
            &format!("预提取人物关系表：{}", s2),
            0.045 + 0.02 * pc.clamp(0.0, 1.0),
        )
    };
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _ = novel_cast_scan(
            name,
            Path::new(&src),
            &mut adapt,
            stop,
            true,
            true,
            None,
            genre.trim(),
        );
    }));
    if cur_port() != 0 && !stop() {
        progress("正在按原文证据复核人物关系表…", 0.06);
        let _ = crate::cast::novel_cast_audit_relations(
            &novel_root(),
            &store,
            name,
            cur_port(),
            &cur_model(),
        );
    }
}

/// 旧版 `novel_import`：把一本现成的小说导入工坊当自己的书：切章落盘 ＋ 反推长期记忆。
#[allow(clippy::too_many_arguments)]
pub fn novel_import(
    path: &str,
    name: Option<&str>,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    memory: bool,
    reread: bool,
    genre: &str,
    cont: bool,
    author_idea: &str,
    blueprint_cb: Option<BlueprintCb>,
    styleprofile: bool,
    style_cb: Option<StyleCb>,
    requirements: &str,
    allow_same_day: bool,
    no_cache: bool,
    gates: bool,
) -> (bool, String) {
    if !Path::new(path).is_file() {
        return (false, format!("没有 {} 这个文件", path));
    }
    let given = name.map(|s| s.trim().to_string()).unwrap_or_default();
    let raw_name = if given.is_empty() {
        Path::new(path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        given
    };
    let clean_re = Regex::new(r#"[/\\:*?"<>|]"#).unwrap();
    let name: String = clean_re
        .replace_all(&raw_name, "")
        .chars()
        .take(40)
        .collect();
    if name.is_empty() {
        return (false, "书名取不出来，自己填一个".to_string());
    }
    // 勾选「忽略缓存」＝本次导入内三类缓存一律读不到（仍照常写盘＋登记归属）；
    // 守卫必须在第一次缓存读之前建立，且不能写成 `let _ =`（那会立刻 Drop 掉，开关等于没生效）。
    let _ignore_cache = if no_cache {
        Some(ignore_cache_guard())
    } else {
        None
    };
    let d = _novel_dir(&name);
    let exist_chs = novel_chapters(&name);
    if !exist_chs.is_empty() {
        return (
            false,
            format!(
                "《{}》已经有 {} 章了。换个书名，或先把那本移到回收站",
                name,
                exist_chs.len()
            ),
        );
    }
    // 补口 A：勾了「忽略缓存」，在动原文之前就先把旧工坊主表（连同保存点）挪进历史。
    // 放在「拒绝重导」之后：拒绝时一个字节都不碰旧表。
    // 若放到人物表步里才挪，切章/提料/文风弹窗任一环节取消或失败，旧表就原封不动继续被界面显示。
    if no_cache {
        if let Some((store, anchor)) = novel_cast_store_local(&name) {
            if let Some(note) = crate::cast::workshop::stash_for_rebuild(&store, &anchor, &name) {
                act_log("小说工坊", &format!("《{}》导入（忽略缓存）：{note}", name));
                progress(
                    "忽略缓存：旧人物表已挪进历史（可还原），重扫完成前人物表页显示无表",
                    0.003,
                );
            }
        }
    }
    let made_dir = !d.exists();
    let base_name = file_name_of(Path::new(path));
    progress(&format!("正在读《{}》…", base_name), 0.002);
    let (text, enc, truncated) = match read_text_file(Path::new(path), 40_000_000) {
        Ok(x) => x,
        Err(e) => return (false, e),
    };
    if ch_len(&text) < 200 {
        return (
            false,
            format!(
                "只读出 {} 字（识别为 {} 编码），不像一本小说",
                ch_len(&text),
                enc
            ),
        );
    }
    let (parts, style_opt) = match load_split_cache(&text, 4000) {
        Some((p, st)) => {
            // 命中也登记归属：历史无归属的缓存被这本书用到一次就挂到书名上，之后删书能自动清。
            note_cache_owner("split", &split_cache_key(&text, 4000), &name, path);
            progress("复用已切好的章节缓存…", 0.002);
            (p, st)
        }
        None => {
            let (p, st) = novel_split_chapters(&text, 4000);
            if !p.is_empty() && save_split_cache(&text, 4000, &p, &st) {
                note_cache_owner("split", &split_cache_key(&text, 4000), &name, path);
            }
            (p, st)
        }
    };
    if parts.is_empty() {
        return (false, format!("切不出章节：全文才 {} 字", ch_len(&text)));
    }
    let style = style_opt.unwrap_or_default();
    let style_or = if style.is_empty() {
        "段落边界"
    } else {
        style.as_str()
    };
    let titles: Vec<String> = parts
        .iter()
        .enumerate()
        .map(|(i, (t, _b))| {
            let h = novel_head_title(t);
            if h.is_empty() {
                format!("第{}章", i + 1)
            } else {
                h
            }
        })
        .collect();
    let _ = std::fs::create_dir_all(d.join("章节"));
    if !requirements.trim().is_empty() {
        let _ = novel_requirements_save(&name, requirements);
    }
    if made_dir {
        let _ = _write(&d.join(".导入中"), &format!("{}\n", now_ts()));
    }

    // 本次新建的书没做完：直接彻底删除，不留半本书也不进回收站
    let drop_half = || -> String {
        if !made_dir {
            return String::new();
        }
        match std::fs::remove_dir_all(&d) {
            Ok(()) => "；没做完的部分已彻底删除（不进回收站）".to_string(),
            Err(_) => String::new(),
        }
    };

    let safe_re = Regex::new(r#"[/\\:*?"<>|\s]"#).unwrap();
    for (i, ((_title, body), short)) in parts.iter().zip(titles.iter()).enumerate() {
        let n = i + 1;
        if stop() {
            return (false, format!("已取消：切到第 {} 章{}", i, drop_half()));
        }
        let safe: String = safe_re.replace_all(short, "").chars().take(40).collect();
        let safe = if safe.is_empty() {
            "正文".to_string()
        } else {
            safe
        };
        if let Err(e) = _write(
            &d.join("章节").join(format!("第{:03}章·{}.md", n, safe)),
            &format!("{}\n", body),
        ) {
            return (false, format!("写第 {} 章失败：{}{}", n, e, drop_half()));
        }
        if n % 10 == 0 || n == parts.len() {
            progress(
                &format!("切章中：{} / {}…", n, parts.len()),
                0.002 + 0.008 * n as f64 / parts.len() as f64,
            );
        }
    }
    let toc_init = titles
        .iter()
        .enumerate()
        .map(|(i, t)| format!("第{}章：{}", i + 1, t))
        .collect::<Vec<_>>()
        .join("\n");
    let _ = novel_outline_write(
        &name,
        &format!(
            "# 大纲\n\n这本是从《{}》导入的：原书 {} 章（按{}切的），续写从第 {} 章开始。\n\n\
【原书目录】\n{}\n",
            base_name,
            parts.len(),
            style_or,
            parts.len() + 1,
            toc_init
        ),
    );
    let meta = json!({
        "name": name,
        "genre": genre.trim(),
        "imported": true,
        "src": abspath(path),
        "idea": format!("导入自 {}（{} 编码，{} 字，{} 章，按{}切）", base_name, enc, ch_len(&text), parts.len(), style_or),
        "author_idea": author_idea.trim(),
        "allow_same_day_start": allow_same_day,
        "created": now_ts(),
        "history": []
    });
    let _ = _novel_save_meta(&name, &meta);
    let g = genre.trim();
    act_log(
        "小说工坊",
        &format!(
            "导入《{}》：{} 字 → {} 章（来源 {}，编码 {}，按{}切{}）{}",
            name,
            ch_len(&text),
            parts.len(),
            path,
            enc,
            style_or,
            if g.is_empty() {
                String::new()
            } else {
                format!("，类型「{}」", g)
            },
            if truncated {
                "；截断了，只导入前面部分"
            } else {
                ""
            }
        ),
    );
    let ph = "导入的书还没生成长期记忆。选中这本，点「让模型重读全书」让模型逐章读一遍补上\
（设定卡、人物状态、伏笔清单、每章一行摘要和章名一次做完）；\
或者直接点「写下一章」，它至少能靠结尾几章接着写。";
    for fn_ in ["设定卡.md", "人物状态.md", "前情摘要.md", "故事线.md"] {
        let p = d.join(fn_);
        if !p.exists() {
            let key = fn_.trim_end_matches(".md");
            let _ = _write(&p, &format!("# {}\n\n{}\n", key, ph));
        }
    }
    let srv_on = cur_port() != 0;
    let mut style_msg = String::new();
    if styleprofile && srv_on {
        let (sok, smsg) = {
            let mut sprite = |st: &str, pc: f64| progress(st, 0.011 + 0.035 * pc.clamp(0.0, 1.0));
            novel_style_profile_confirm(&name, &mut sprite, style_cb)
        };
        if !sok && smsg.contains("已取消") {
            return (false, format!("{}{}", smsg, drop_half()));
        }
        style_msg = if sok {
            format!("\n{}", smsg)
        } else {
            format!("\n⚠ 文笔和文风：{}", smsg)
        };
    }
    if memory && srv_on {
        ensure_import_cast_for_blueprint(&name, path, progress, stop, genre, no_cache);
        if gates {
            // QCK-295 暂停点一（记忆路）：预扫建表＋复核完成＝人物表第一次齐全，
            // 立刻跑修补链（CHG-018），停人物闸等人改表——势力/物品/记忆段留给续跑逐闸推进（CHG-017 三段核对闸）。
            let cn = pre_gate_cast_repair(&name, progress);
            act_log(
                "小说工坊",
                &format!(
                    "《{name}》导入分段：人物表已建并完成修补（复核关系/补关系/多轮完善/核对称呼/补称呼），停在人物闸{}",
                    if cn.is_empty() {
                        String::new()
                    } else {
                        format!("（{cn}）")
                    }
                ),
            );
            let ctx = ImportGateCtx {
                memory: true,
                reread,
                cont,
                author_idea: author_idea.trim().to_string(),
                ..Default::default()
            };
            return (
                true,
                pause_at_gate(&name, "gate_cast", path, no_cache, &ctx, progress),
            );
        }
    }
    if !(memory && srv_on) {
        let msg = format!(
            "《{}》导入完成：{} 字 → {} 章（按{}切），在 {}\n{}{}",
            name,
            ch_len(&text),
            parts.len(),
            style_or,
            d.display(),
            if !srv_on {
                ph
            } else {
                "没让模型生成记忆（没指定服务）"
            },
            style_msg
        );
        if gates {
            // QCK-295 暂停点一（无记忆路，含 port=0 勾了记忆的路）：先落人物闸断点（扫描失败也能 ▶ 重试），
            // 段1 内扫建/沿用清洗＋补称呼后停在人物闸；续跑因 memory=false 直接进模型链收口。
            // memory=true 但当时没服务：断点记 memory=true，服务起来后 ▶ 先扫表再跑记忆段。
            let ctx = ImportGateCtx {
                memory,
                reread,
                cont,
                author_idea: author_idea.trim().to_string(),
                ..Default::default()
            };
            write_import_gate(&name, "gate_cast", path, no_cache, &ctx);
            let out = _with_cast_in_import_guarded(
                &name,
                path,
                msg,
                progress,
                stop,
                genre,
                no_cache,
                CastPhase::ScanClean,
                &ctx,
            );
            return (true, out);
        }
        let out_msg = _with_cast_in_import_guarded(
            &name,
            path,
            msg,
            progress,
            stop,
            genre,
            no_cache,
            CastPhase::All,
            &ImportGateCtx::default(),
        );
        crate::novel::novel_import_temp_cleanup(&name);
        let _ = std::fs::remove_file(d.join(".导入中"));
        return (true, out_msg);
    }
    if !reread {
        // 老路子留着：只反推四张卡 + 逐章补摘要，不动章名、不出场表和伏笔清单。
        progress(
            &format!(
                "切好了 {} 章，正在让模型读原文生成设定卡 / 人物状态 / 故事线…",
                parts.len()
            ),
            0.05,
        );
        let (ok, msg, _, _) = _novel_import_memory(
            &name,
            &parts,
            progress,
            "",
            cont,
            author_idea,
            blueprint_cb,
            false,
        );
        if !ok && msg.contains("已取消") {
            return (false, format!("{}{}", msg, drop_half()));
        }
        act_log(
            "小说工坊",
            &format!(
                "《{}》导入后的长期记忆：{}（{}）",
                name,
                msg,
                if ok { "成功" } else { "失败" }
            ),
        );
        progress("长期记忆好了，正在给每一章补一行摘要…", 0.38);
        let mut adapt = |s2: &str, f: f64| progress(s2, 0.38 + 0.10 * f);
        let (_sok, smsg) =
            novel_import_summaries(&name, &parts, &titles, &mut adapt, stop, NOVEL_SUM_PATHS);
        // 拆已有章节的场景表：老路子导入的末尾也拆。拆不成不算导入失败。
        let mut sb_msg = String::new();
        if !stop() {
            let mut adapt3 =
                |t: &str, f: f64| progress(&format!("拆解场景：{}", t), 0.48 + 0.06 * f);
            // QCK-298：导入内补漏遍，只拆从没拆过的章，拆过的不看指纹不重拆。
            let (_sb_ok, m) =
                novel_storyboard_decompose_book(&name, &mut adapt3, stop, true, true, None);
            sb_msg = m;
        }
        let mut msg0 = format!(
            "《{}》导入完成：{} 字 → {} 章（按{}切），在 {}\n长期记忆：{}{}\n{}{}",
            name,
            ch_len(&text),
            parts.len(),
            style_or,
            d.display(),
            msg,
            if ok {
                String::new()
            } else {
                "\n卡里先放着占位说明，可以点「重压记忆」再来一次".to_string()
            },
            smsg,
            style_msg
        );
        if !sb_msg.is_empty() {
            msg0.push_str(&format!("\n场景表：{}", sb_msg));
        }
        let out_msg = _with_cast_in_import_guarded(
            &name,
            path,
            msg0,
            progress,
            stop,
            genre,
            no_cache,
            CastPhase::All,
            &ImportGateCtx::default(),
        );
        crate::novel::novel_import_temp_cleanup(&name);
        let _ = std::fs::remove_file(d.join(".导入中"));
        return (true, out_msg);
    }
    progress(
        &format!(
            "切好了 {} 章，正在让模型逐章读一遍（多线程提料 → 混总 → 拆成记忆卡）…",
            parts.len()
        ),
        0.01,
    );
    let (ok, msg, _, _) = novel_model_reread(
        &name,
        progress,
        stop,
        Some(&parts),
        Some(&titles),
        cont,
        author_idea,
        blueprint_cb,
        false,
    );
    if !ok && msg.contains("已取消") {
        return (false, format!("{}{}", msg, drop_half()));
    }
    act_log(
        "小说工坊",
        &format!(
            "《{}》导入后交给模型重读：{}",
            name,
            if ok { "成功" } else { "有缺" }
        ),
    );
    let msg0 = format!(
        "《{}》导入完成：{} 字 → {} 章（按{}切），在 {}\n{}{}",
        name,
        ch_len(&text),
        parts.len(),
        style_or,
        d.display(),
        msg,
        style_msg
    );
    let out_msg = _with_cast_in_import_guarded(
        &name,
        path,
        msg0,
        progress,
        stop,
        genre,
        no_cache,
        CastPhase::All,
        &ImportGateCtx::default(),
    );
    crate::novel::novel_import_temp_cleanup(&name);
    let _ = std::fs::remove_file(d.join(".导入中"));
    (true, out_msg)
}

/// QCK-336 ▶1：记忆段前半整块（自原 "gate_items" memory 分支逐字搬迁，写卡/摘要逻辑零增删）——
/// 段1 没建表先扫补 → 按 reread 分流写四卡（cards_only=true，只到"卡落盘＋逐章摘要"）→
/// 非 reread 路补逐章摘要 → 装备槽位提取新挂点（设定卡此时已落盘，词表供段3 物品注记用；
/// guarded 容错，失败只记说明绝不阻断落闸）→ 蓝图/计划原文随断点存盘，停记忆闸（mem_phase=cards）。
/// 新序 gate_cast 记忆路与老断点 gate_items（memory=true、cards 相位未跑）都调本函数等效推进；
/// 扫表补建与四卡写入各函数既有幂等，重复续跑不重烧模型。
fn run_memory_front_segment(
    name: &str,
    src: &str,
    genre: &str,
    msg0: &str,
    no_cache_rec: bool,
    ctx: &ImportGateCtx,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    blueprint_cb: Option<BlueprintCb>,
) -> (bool, String) {
    let has_people = novel_cast_load_local(name)
        .1
        .as_ref()
        .and_then(|h| h.get("people"))
        .and_then(Value::as_array)
        .map(|a| !a.is_empty())
        .unwrap_or(false);
    if !has_people {
        if cur_port() == 0 {
            return (
                false,
                format!("《{name}》人物表还没扫建、记忆段也要用模型：先把文本模型服务起好，再点 ▶"),
            );
        }
        let pre = _with_cast_in_import_guarded(
            name,
            src,
            msg0.to_string(),
            progress,
            stop,
            genre,
            no_cache_rec,
            CastPhase::ScanClean,
            ctx,
        );
        if import_paused_stage(&pre).is_none() {
            return (false, pre);
        }
    }
    if cur_port() == 0 {
        return (
            false,
            format!("《{name}》要跑记忆段但没有可用的文本模型服务：起好服务再点 ▶"),
        );
    }
    // QCK-297 缺陷B：记忆段拆两截——本轮只到"四张卡落盘＋逐章摘要"，蓝图确认留给
    // 下一次 ▶（gate_memory cards 分支的 novel_memory_blueprint_confirm）；模型顺带产出的
    // 蓝图/计划原文随断点存盘，排计划留到物品闸后（novel_memory_plan_build）。
    let (bp_raw, plan_raw);
    if ctx.reread {
        // parts=None：模型重读自己从盘上章节重建（章名沿用段1 落盘的文件名）。
        let (ok, m, bpr, plr) = novel_model_reread(
            name,
            progress,
            stop,
            None,
            None,
            ctx.cont,
            &ctx.author_idea,
            blueprint_cb,
            true,
        );
        bp_raw = bpr;
        plan_raw = plr;
        if !ok && m.contains("已取消") {
            return (false, m);
        }
    } else {
        let chs = novel_chapters(name);
        if chs.is_empty() {
            return (false, format!("《{name}》章节不在了，记忆段没得跑"));
        }
        let mut parts: Vec<(String, String)> = Vec::new();
        let mut titles: Vec<String> = Vec::new();
        for p in &chs {
            let stem = file_stem_of(p);
            titles.push(
                stem.split_once('·')
                    .map(|(_, b)| b.to_string())
                    .unwrap_or_default(),
            );
            parts.push((stem, _read(p)));
        }
        let (ok, m, bpr, plr) = _novel_import_memory(
            name,
            &parts,
            progress,
            "",
            ctx.cont,
            &ctx.author_idea,
            blueprint_cb,
            true,
        );
        bp_raw = bpr;
        plan_raw = plr;
        if !ok && m.contains("已取消") {
            return (false, m);
        }
        let mut adapt = |s2: &str, f: f64| progress(s2, 0.30 + 0.10 * f);
        let (_sok, _smsg) =
            novel_import_summaries(name, &parts, &titles, &mut adapt, stop, NOVEL_SUM_PATHS);
    }
    // QCK-336 新挂点：装备槽位表提取（②＋③ 一步）——设定卡＋人物摘要一轮模型调用，
    // man 行不覆盖；设定卡＝本段四卡产物，此刻已在盘上（段1 旧挂点永远空跑的 bug 根除）；
    // port 已检过，guarded_cast_step 容错出说明，绝不阻断落闸。
    progress("槽位表：正在从设定提取装备槽位…", 0.60);
    if let Some((store, _anchor)) = novel_cast_store_local(name) {
        let pt = cur_port();
        let mut sprog = |st: &str, pc: f64| progress(st, 0.60 + 0.02 * pc.clamp(0.0, 1.0));
        let (_, slmsg) = guarded_cast_step("提取装备槽位", || {
            crate::cast::novel_cast_extract_slots(
                &novel_root(),
                &store,
                name,
                pt,
                &cur_model(),
                &mut sprog,
            )
        });
        if !slmsg.is_empty() {
            act_log(
                "小说工坊",
                &format!("《{name}》导入：装备槽位提取——{slmsg}"),
            );
        }
    }
    let ctx2 = ImportGateCtx {
        mem_phase: "cards".to_string(),
        bp_raw,
        plan_raw,
        ..ctx.clone()
    };
    (
        true,
        pause_at_gate(name, "gate_memory", src, false, &ctx2, progress),
    )
}

/// QCK-295 分段导入续跑：读 `<书目录>/.导入进度.json` 按停住的闸续下一段。
/// QCK-336 闸序重排（新五段）：stage=gate_cast（memory=true）→ 记忆段前半 → 停 gate_memory（cards）；
/// stage=gate_memory（mem_phase=cards）→ 蓝图确认（tail 前半，取消保断点）→ 势力提取 → 停 gate_faction（bp_done）；
/// stage=gate_faction → 物品提取（幂等，槽位词表此时非空）→ 停 gate_items；
/// stage=gate_items（mem_phase=bp_done）→ 排章节计划（tail 后半）→ 收口；
/// memory=false 保持现行序：gate_cast→势力→gate_faction→物品→gate_items→收口。
/// 老断点兼容：stage=gate_items（memory=true、无 bp_done）＝旧版记忆段未跑，等效跑记忆段前半停 gate_memory；
/// stage=gate_memory（旧版无 mem_phase）/stage=gate_relations＝尾巴已跑完，直接收口；
/// 未知 stage 保留友好提示且不清断点。▶ 次数不变（4 次），闸名与进度按闸映射不变。
/// 段3/收口从盘上重新 load 人物表与各记忆卡——暂停期间用户手改必须以盘上为准（各读取点均为现读盘，无内存缓存）；
/// 续跑轮 no_cache 视为已消费（段1 已把旧表挪进历史），收口链绝不再挪。取消/失败不清断点：下次 ▶ 从同一闸再续。
/// 不走「拒绝重导」守卫：那是整本导入入口的事，续跑不重切章节。
pub fn novel_import_resume(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    blueprint_cb: Option<BlueprintCb>,
    power_dims_cb: Option<PowerDimsCb<'_>>,
) -> (bool, String) {
    let d = _novel_dir(name);
    let fp = import_gate_file(name);
    let Ok(txt) = std::fs::read_to_string(&fp) else {
        return (false, format!("《{name}》没有暂停中的导入"));
    };
    let v: Value = serde_json::from_str(&txt).unwrap_or_else(|_| json!({}));
    let stage = v
        .get("stage")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let src = v
        .get("src_path")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string())
        .unwrap_or_else(|| {
            novel_meta(name)
                .get("src")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string()
        });
    let genre = novel_meta(name)
        .get("genre")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let no_cache_rec = v.get("no_cache").and_then(Value::as_bool).unwrap_or(false);
    // 旧断点没有这些字段：memory 缺省 false（＝记忆段已跑/没有），cont 缺省 true。
    let memory = v.get("memory").and_then(Value::as_bool).unwrap_or(false);
    let reread = v.get("reread").and_then(Value::as_bool).unwrap_or(false);
    let cont = v.get("cont").and_then(Value::as_bool).unwrap_or(true);
    let author_idea = v
        .get("author_idea")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    // QCK-297：旧断点没有这三字段——mem_phase 缺省空＝尾巴已跑完（直接收口，兼容 QCK-295 语义）。
    let mem_phase = v
        .get("mem_phase")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let bp_raw = v
        .get("bp_raw")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let plan_raw = v
        .get("plan_raw")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let ctx = ImportGateCtx {
        memory,
        reread,
        cont,
        author_idea: author_idea.clone(),
        mem_phase,
        bp_raw,
        plan_raw,
    };
    let mut msg0 = format!("《{name}》分段导入续跑：");
    match stage.as_str() {
        // QCK-336 ▶1（新序）：人物闸续跑记忆路＝先跑记忆段前半（四卡＋摘要＋槽位提取），停记忆闸。
        "gate_cast" if memory => run_memory_front_segment(
            name,
            &src,
            &genre,
            &msg0,
            no_cache_rec,
            &ctx,
            progress,
            stop,
            blueprint_cb,
        ),
        // CHG-017 闸二（memory=false 无记忆路照旧）：人物闸后跑势力提取（幂等），停势力闸等核对。
        "gate_cast" => {
            let fnote = extract_factions(name, &src, progress, stop);
            act_log(
                "小说工坊",
                &format!("《{name}》导入分段：段2 势力提取——{fnote}"),
            );
            (
                true,
                pause_at_gate(name, "gate_faction", &src, false, &ctx, progress),
            )
        }
        // CHG-017 闸三：势力闸后跑物品提取（幂等），停物品闸等核对。
        "gate_faction" => {
            // CHG-033：去重提案未决→拒续跑，停在势力闸等确认（不跑物品提取）。
            if let Some((store, anchor)) = novel_cast_store_local(name) {
                if crate::cast::pending_load(&crate::cast::cast_file(&store, &anchor)).is_some() {
                    return (
                        false,
                        "势力去重确认还没处理：先在『人物·势力』页点去重确认（或全部拒绝），再 ▶ 继续".to_string(),
                    );
                }
            }
            // QCK-333：叙事角色（nrole）已在人物闸前跑过（挂点 A），本闸后只补主要势力 important
            // 空缺——势力表刚被用户核对落定，时机正确；空势力表早退不调模型。guarded 容错，
            // 失败不阻断导入；每条分段导入完成路径必过本闸一次（gates=false 全跑路不经此闸，
            // 其兜底轮在收尾 wrapper 挂点 C）。
            if let Some((rstore, _)) = novel_cast_store_local(name) {
                let rpt = cur_port();
                let mut rp = |st: &str, pc: f64| progress(st, 0.67 + 0.02 * pc.clamp(0.0, 1.0));
                let (_rok, rmsg) = guarded_cast_step("推理主要势力", || {
                    crate::cast::novel_cast_infer_roles(
                        &novel_root(),
                        &rstore,
                        name,
                        rpt,
                        &cur_model(),
                        crate::cast::RoleInferMode::Facs,
                        &mut rp,
                    )
                });
                if !rmsg.is_empty() {
                    act_log("小说工坊", &format!("《{name}》导入：主要势力推理——{rmsg}"));
                }
            }
            let inote = extract_items(name, &src, progress, stop);
            act_log(
                "小说工坊",
                &format!("《{name}》导入分段：段3 物品提取——{inote}"),
            );
            (
                true,
                pause_at_gate(name, "gate_items", &src, false, &ctx, progress),
            )
        }
        "gate_memory" if ctx.mem_phase == "cards" => {
            // QCK-336 ▶2（新序）：蓝图确认（tail 拆出的前半）——取消＝断点原样保留（仍 cards），
            // 下次 ▶ 重试确认；确认后相位改写 bp_done 随断点存盘，势力提取（幂等）→ 停势力闸。
            let (tok, tmsgs) = novel_memory_blueprint_confirm(
                name,
                &ctx.bp_raw,
                cont,
                &author_idea,
                blueprint_cb,
                progress,
            );
            if !tok {
                return (false, format!("{}{}", msg0, tmsgs.join("；")));
            }
            if !tmsgs.is_empty() {
                msg0.push_str(&format!("续写蓝图：{}；", tmsgs.join("；")));
            }
            let fnote = extract_factions(name, &src, progress, stop);
            act_log(
                "小说工坊",
                &format!("《{name}》导入分段：势力提取——{fnote}"),
            );
            let ctx2 = ImportGateCtx {
                mem_phase: "bp_done".to_string(),
                ..ctx.clone()
            };
            (
                true,
                pause_at_gate(name, "gate_faction", &src, false, &ctx2, progress),
            )
        }
        "gate_items" if memory && ctx.mem_phase != "bp_done" => {
            // QCK-336 老断点兼容：旧序的 gate_items（memory=true、cards 相位未跑）＝记忆段还没跑，
            // 按新序等效推进——记忆段前半（扫表/四卡均幂等，已建跳过不重烧模型）→ 停记忆闸。
            run_memory_front_segment(
                name,
                &src,
                &genre,
                &msg0,
                no_cache_rec,
                &ctx,
                progress,
                stop,
                blueprint_cb,
            )
        }
        "gate_items" if ctx.mem_phase == "bp_done" => {
            // QCK-336 ▶4（新序）：排章节计划（tail 拆出的后半，蓝图确认产物以盘上为凭）→ 收口；
            // 排计划失败＝断点停在 gate_items 可重试（finish 不跑、断点不删）。
            let parts_len = novel_chapters(name).len();
            let (tok, tmsgs) = novel_memory_plan_build(
                name,
                parts_len,
                &ctx.bp_raw,
                &ctx.plan_raw,
                cont,
                progress,
            );
            if !tok {
                return (false, format!("{}{}", msg0, tmsgs.join("；")));
            }
            if !tmsgs.is_empty() {
                msg0.push_str(&format!("续写计划：{}；", tmsgs.join("；")));
            }
            finish_segmented_import(
                name,
                &src,
                &genre,
                msg0,
                progress,
                stop,
                &fp,
                &d,
                &ctx,
                power_dims_cb,
            )
        }
        "gate_items" | "gate_memory" | "gate_relations" => {
            // 其余合法闸位＝尾巴已跑完的收口语义（现行不变）：memory=false 的 gate_cast→势力→物品链
            // 在上方各自分支处理，落到这里的是 gate_items（memory=false 或旧版无相位）、
            // gate_memory（旧版无 mem_phase）、gate_relations（QCK-293 语义记忆段已完成）——直接模型链收口。
            finish_segmented_import(
                name,
                &src,
                &genre,
                msg0,
                progress,
                stop,
                &fp,
                &d,
                &ctx,
                power_dims_cb,
            )
        }
        other => (
            false,
            format!("《{name}》暂停记录里的阶段不认识（{other}）；重新整本导入即可覆盖断点"),
        ),
    }
}

/// CHG-030 导入收口实力维度作者确认回调（与 ask_power_dimensions 弹窗同款签名）。
pub type PowerDimsCb<'a> = &'a dyn Fn(&Value) -> Option<Value>;

/// QCK-295 收口段：人物表模型链（ModelChain：不 stash、不重扫、以盘上表为准）→
/// 分镜按新指纹只重拆过期章（用户改表/改状态卡→指纹变→重拆）→ 已写章任务单反推 → 实力提取
/// （CHG-030：维度弹窗确认→提取，guarded 不阻断）→ 时间线 → 删断点与 .导入中。
fn finish_segmented_import(
    name: &str,
    src: &str,
    genre: &str,
    msg0: String,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
    fp: &Path,
    d: &Path,
    ctx: &ImportGateCtx,
    power_dims_cb: Option<PowerDimsCb<'_>>,
) -> (bool, String) {
    let out = _with_cast_in_import_guarded(
        name,
        src,
        msg0,
        progress,
        stop,
        genre,
        false,
        CastPhase::ModelChain,
        ctx,
    );
    let mut out = out;
    if cur_port() != 0 && !stop() {
        let mut adapt = |t: &str, f: f64| progress(&format!("拆解场景：{}", t), 0.93 + 0.03 * f);
        // QCK-298：导入收口补漏遍，只拆从没拆过的章。
        let (_sb_ok, m) = novel_storyboard_decompose_book(name, &mut adapt, stop, true, true, None);
        if !m.is_empty() {
            out = format!("{}\n场景表：{}", out, m);
        }
    }
    if cur_port() != 0 && !stop() {
        let mut wp =
            |t: &str, f: f64| progress(&format!("反推已写章任务单：{}", t), 0.96 + 0.01 * f);
        // CHG-026：收口尾巴按分镜/摘要反推已写章任务单写进【已写计划】。guarded＝绝不阻断收口：
        // 失败/内部异常只记说明，断点照删（已写章任务单可后补，不卡导入）。
        let (_wp_ok, wp_msg) = guarded_cast_step("已写章任务单反推", || {
            written_plan_extract(name, false, &mut wp, stop)
        });
        if !wp_msg.is_empty() {
            out = format!("{}\n已写章任务单：{}", out, wp_msg);
        }
    }
    if cur_port() != 0 && !stop() {
        // CHG-030：收口尾巴自动跑实力提取（维度提议→弹窗确认→提取），force=false 幂等：
        // 已有维度跳过提议、体系与计划 sha 一致跳过提取，不覆盖用户手改。guarded＝绝不阻断收口：
        // 取消/判无/失败/内部异常只记说明，断点照删（实力体系可在书内「实力」页签后补，不卡导入）。
        let (_pw_ok, pw_msg) = guarded_cast_step("实力体系提取", || {
            // 文案用 power_dimensions/power_extract 内部既有「实力体系：…」口径，外层只映射 pct。
            let mut pd = |t: &str, f: f64| progress(t, 0.97 + 0.01 * f);
            let (d_ok, d_msg) =
                crate::novel::power_dimensions(name, false, &mut pd, stop, power_dims_cb);
            if !d_ok {
                return (false, d_msg);
            }
            let have_dims = crate::novel::power_load(name)["dimensions"]
                .as_array()
                .map(|a| !a.is_empty())
                .unwrap_or(false);
            if !have_dims {
                return (true, d_msg);
            }
            let (e_ok, e_msg) = crate::novel::power_extract(name, false, &mut pd, stop);
            (e_ok, format!("{}；{}", d_msg, e_msg))
        });
        if !pw_msg.is_empty() {
            out = format!("{}\n实力体系：{}", out, pw_msg);
        }
    }
    let out = _timeline_import_tail(name, out, progress, stop);
    let am = cast_anchor_tail(name);
    let out = if am.is_empty() {
        out
    } else {
        format!("{}\n{}", out, am)
    };
    let _ = std::fs::remove_file(fp);
    let _ = std::fs::remove_file(d.join(".导入中"));
    crate::novel::novel_import_temp_cleanup(name);
    (true, out)
}

#[cfg(test)]
mod guard_tests {
    use super::*;

    #[test]
    fn cast_step_panic_is_caught_and_returns_note() {
        let (ok, msg) = guarded_cast_step("测试步骤", || panic!("boom"));
        assert!(!ok);
        assert!(msg.contains("内部异常"), "{msg}");
        assert!(msg.contains("boom"), "{msg}");
    }

    /// CHG-030 守卫②：实力步闭包 panic 被 guarded_cast_step 捕获，只出说明不炸收口。
    #[test]
    fn 实力步内部异常被捕获只记说明() {
        let (ok, msg) = guarded_cast_step("实力体系提取", || panic!("boom"));
        assert!(!ok);
        assert!(msg.contains("实力体系提取"), "{msg}");
        assert!(msg.contains("内部异常"), "{msg}");
        assert!(msg.contains("boom"), "{msg}");
    }

    /// CHG-030 守卫③：势力扫描提示词家庭口径改「一律」确定性措辞；旧「可以」口径全源码树 0 命中。
    #[test]
    fn 势力家庭口径一律措辞且旧措辞零命中() {
        let src = include_str!("with_cast_in_import.rs");
        assert!(
            src.contains("只要存在共同生活的家庭或家族，就一律计为最小势力单元并报「有」"),
            "faction_scan_prompt 必须含新口径措辞"
        );
        // 字面量拆分书写，避免本测试自身包含完整旧措辞触发全树扫描自引用（faction.rs 专名守卫同款手法）
        let old_phrase = concat!("可以", "作为最小势力单元");
        assert!(!src.contains(old_phrase), "本文件不得残留旧「可以」口径");
        // 全树（本 crate 全部源码）0 命中：旧措辞一字不差扫过 src/ 下所有 .rs
        let mut stack = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
        let mut hits: Vec<String> = Vec::new();
        while let Some(dir) = stack.pop() {
            let Ok(rd) = std::fs::read_dir(&dir) else {
                continue;
            };
            for ent in rd.flatten() {
                let p = ent.path();
                if p.is_dir() {
                    stack.push(p);
                } else if p.extension().and_then(|e| e.to_str()) == Some("rs") {
                    if let Ok(t) = std::fs::read_to_string(&p) {
                        if t.contains(old_phrase) {
                            hits.push(p.display().to_string());
                        }
                    }
                }
            }
        }
        assert!(hits.is_empty(), "旧措辞残留：{hits:?}");
    }

    /// CHG-030 守卫①：port=1（没有可用服务）时收口段实力步秒败只记说明——
    /// 不阻断收口、断点照删、确认弹窗不触发（模型步先死）、实力体系文件不落盘。
    #[test]
    fn 收口实力步无服务只记说明不阻断() {
        let (nr, src) = pause_at_cast_gate("测试书卯", "pw-nosvc");
        patch_gate("测试书卯", json!({"stage": "gate_relations"}));
        env_at(&nr, src.parent().unwrap());
        let seen: std::rc::Rc<std::cell::RefCell<usize>> = Default::default();
        let seen2 = seen.clone();
        let pd_cb = move |_data: &Value| -> Option<Value> {
            *seen2.borrow_mut() += 1;
            None
        };
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        let (ok, msg) = novel_import_resume("测试书卯", &mut prog, &stop, None, Some(&pd_cb));
        assert!(ok, "实力步失败不该阻断收口：{msg}");
        assert!(
            !msg.starts_with(IMPORT_PAUSE_PREFIX),
            "收口不该再暂停：{msg}"
        );
        assert!(
            msg.contains("实力体系："),
            "收口消息必须含实力步说明：{msg}"
        );
        assert_eq!(*seen.borrow(), 0, "模型步没走到确认弹窗");
        assert!(
            !nr.join("测试书卯/实力体系.json").exists(),
            "失败不落实力文件"
        );
        assert!(!import_gate_file("测试书卯").exists(), "收口必须删断点");
    }

    // ---------------------------------------------------------------- QCK-253

    fn fresh(tag: &str) -> (PathBuf, PathBuf) {
        let d = std::env::temp_dir().join(format!(
            "sb-nocache-{}-{:?}-{tag}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&d);
        let nr = d.join("小说");
        let sr = d.join("文笔库");
        std::fs::create_dir_all(&nr).unwrap();
        std::fs::create_dir_all(&sr).unwrap();
        (nr, sr)
    }

    /// port=1：盘上没有这个服务，任何一次模型调用都会立刻失败——测试只走不落网络的分支。
    fn env_at(nr: &Path, sr: &Path) {
        crate::novel::set_env(crate::novel::Env {
            home: nr.parent().unwrap().to_path_buf(),
            novel_root: nr.to_path_buf(),
            style_root: sr.to_path_buf(),
            logs_dir: nr.join("日志"),
            port: 1,
            model: "无服务".to_string(),
            ctx: 8192,
        });
    }

    fn demo_cast() -> Value {
        json!({
            "people": [
                {"name": "人物甲", "sex": "女", "age": "20岁", "aliases": [], "kinds": [], "n": 1},
                {"name": "人物乙", "sex": "女", "age": "22岁", "aliases": [], "kinds": [], "n": 1}
            ],
            "edges": [
                {"a": "人物甲", "ar": "姐姐", "b": "人物乙", "br": "妹妹", "rel": "姐妹", "n": 1, "aa": []}
            ]
        })
    }

    fn meta_with_src(d: &Path, name: &str, src: &Path) {
        std::fs::write(
            d.join("novel.json"),
            json!({"name": name, "src": src.display().to_string()}).to_string(),
        )
        .unwrap();
    }

    /// 勾「忽略缓存」重导入：旧表连保存点先挪进历史，本轮整本重扫；重扫被取消时工坊位保持无旧表内容。
    #[test]
    fn 忽略缓存重导先挪旧表进历史且取消后不沿用旧表() {
        let (nr, sr) = fresh("import-stash");
        env_at(&nr, &sr);
        let d = nr.join("测试书甲");
        std::fs::create_dir_all(&d).unwrap();
        let src = sr.join("导入原书巳.txt");
        std::fs::write(&src, "第一章 甲遇见了乙。\n".repeat(8)).unwrap();
        meta_with_src(&d, "测试书甲", &src);
        // 文笔库那张素材表：本单之后工坊重导既不该读它也不该动它
        let sf = crate::cast::save(&sr, &src, &demo_cast()).unwrap();
        let style_before = std::fs::read(&sf).unwrap();
        let (store, anchor) = novel_cast_store_local("测试书甲").expect("书目录在就有钥匙");
        let wf = crate::cast::save(&store, &anchor, &demo_cast()).unwrap();
        let (ok, m, _ts) = crate::cast::snap_save(&wf, "改前");
        assert!(ok, "{m}");
        let mut lines: Vec<String> = Vec::new();
        let mut prog = |st: &str, _f: f64| lines.push(st.to_string());
        let stop = || true; // 一上来就取消：重扫没跑成
        let out = _with_cast_in_import(
            "测试书甲",
            &src.display().to_string(),
            "导入完成".to_string(),
            &mut prog,
            &stop,
            "",
            true,
            CastPhase::All,
            &ImportGateCtx::default(),
        );
        assert!(out.contains("忽略缓存"), "{out}");
        assert!(out.contains("挪进历史"), "{out}");
        assert!(out.contains("2 人 / 1 条关系"), "{out}");
        let rows = crate::cast::hist_list(&store, &anchor);
        let hit = rows
            .iter()
            .find(|(lb, _, _)| lb == "重扫前主表")
            .expect("旧表要在历史界面里列得到");
        assert_eq!(
            crate::cast::load_file(&hit.2)
                .and_then(|v| v.get("people").and_then(Value::as_array).map(|a| a.len()))
                .unwrap_or(0),
            2,
            "历史里那份正是旧主表"
        );
        let note_txt =
            std::fs::read_to_string(crate::cast::hist_root(&store, &anchor).join("还原说明.txt"))
                .unwrap();
        assert!(
            note_txt.contains("mv \""),
            "还原说明要给 mv 命令：{note_txt}"
        );
        let n_now = crate::cast::load(&store, &anchor)
            .and_then(|v| v.get("people").and_then(Value::as_array).map(|a| a.len()))
            .unwrap_or(0);
        assert_eq!(n_now, 0, "取消后工坊位不许留旧表内容");
        assert!(!crate::cast::snap_root(&wf).exists(), "保存点也一起挪走了");
        assert_eq!(
            std::fs::read(&sf).unwrap(),
            style_before,
            "文笔库那张一个字节都不许动"
        );
    }

    /// 没勾「忽略缓存」＝沿用老规矩：旧表留在原地，只在历史里存一份拷贝。
    #[test]
    fn 没勾忽略缓存时旧表留在原地只存历史拷贝() {
        let (nr, sr) = fresh("keep-cache");
        env_at(&nr, &sr);
        let d = nr.join("测试书乙");
        std::fs::create_dir_all(&d).unwrap();
        let src = sr.join("导入原书未.txt");
        std::fs::write(&src, "第一章 甲遇见了乙。\n".repeat(8)).unwrap();
        meta_with_src(&d, "测试书乙", &src);
        let (store, anchor) = novel_cast_store_local("测试书乙").unwrap();
        let wf = crate::cast::save(&store, &anchor, &demo_cast()).unwrap();
        let mut prog = |_st: &str, _f: f64| {};
        // stop 立刻为真：沿用分支里的模型步骤全部跳过，只看留底这一步
        let stop = || true;
        let _ = _with_cast_in_import(
            "测试书乙",
            &src.display().to_string(),
            "导入完成".to_string(),
            &mut prog,
            &stop,
            "",
            false,
            CastPhase::All,
            &ImportGateCtx::default(),
        );
        assert!(wf.is_file(), "没勾就别挪走旧表");
        assert_eq!(
            crate::cast::load(&store, &anchor)
                .and_then(|v| v.get("people").and_then(Value::as_array).map(|a| a.len()))
                .unwrap_or(0),
            2
        );
        assert!(
            crate::cast::hist_list(&store, &anchor)
                .iter()
                .any(|(lb, _, _)| lb == "import"),
            "沿用时仍按老规矩留 import 历史拷贝"
        );
        assert!(
            !crate::cast::hist_list(&store, &anchor)
                .iter()
                .any(|(lb, _, _)| lb == "重扫前主表"),
            "没勾不许挪表"
        );
    }

    /// 蓝图前那段预扫：原书 txt 不在时给显式提示，且不把文笔库旧表复制进工坊顶替。
    #[test]
    fn 预扫在原书txt不在时给显式提示且不顶替旧表() {
        let (nr, sr) = fresh("prescan-missing");
        env_at(&nr, &sr);
        let d = nr.join("测试书丙");
        std::fs::create_dir_all(&d).unwrap();
        let gone = sr.join("没了的原书申.txt"); // 故意不存在
        meta_with_src(&d, "测试书丙", &gone);
        crate::cast::save(&sr, &gone, &demo_cast()).unwrap();
        let (store, anchor) = novel_cast_store_local("测试书丙").unwrap();
        let mut lines: Vec<String> = Vec::new();
        let mut prog = |st: &str, _f: f64| lines.push(st.to_string());
        let stop = || false;
        ensure_import_cast_for_blueprint(
            "测试书丙",
            &gone.display().to_string(),
            &mut prog,
            &stop,
            "",
            false,
        );
        assert!(
            lines.iter().any(|l| {
                l.contains("原书 txt 不在")
                    && l.contains("不会拿旧表顶替")
                    && l.contains("人物事实注入")
            }),
            "要有一句显式提示：{lines:?}"
        );
        assert!(
            !crate::cast::cast_file(&store, &anchor).is_file(),
            "工坊位仍是没表，不是文笔库那张"
        );
        assert!(!d.join(".人物").exists(), "预扫也不该顺手造出 `.人物/`");
    }

    fn import_body_text() -> String {
        let mut body = String::new();
        for k in 1..=8 {
            body.push_str(&format!(
                "第{}章\n人物甲和人物乙在测试场景里说话{}。{}\n",
                k,
                k,
                "这段是测试正文，用来凑够切章与字数判定。".repeat(3)
            ));
        }
        body
    }

    /// V-006 补口 A：勾「忽略缓存」后，导入在切章阶段就被取消（更早于人物表步），
    /// 旧主表连保存点也已经在刚进导入时就挪进历史——取消后工坊位没有旧表可显示。
    #[test]
    fn 忽略缓存导入在切章前取消旧表也已挪进历史() {
        let (nr, sr) = fresh("import-stash-early");
        env_at(&nr, &sr);
        let d = nr.join("测试书丁");
        std::fs::create_dir_all(&d).unwrap();
        let src = sr.join("导入原书戌.txt");
        std::fs::write(&src, import_body_text()).unwrap();
        meta_with_src(&d, "测试书丁", &src);
        let (store, anchor) = novel_cast_store_local("测试书丁").unwrap();
        let wf = crate::cast::save(&store, &anchor, &demo_cast()).unwrap();
        let (ok, m, _ts) = crate::cast::snap_save(&wf, "改前");
        assert!(ok, "{m}");
        assert!(crate::cast::snap_root(&wf).is_dir());
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || true; // 切章第一步就取消，根本走不到人物表步
        let (ok, msg) = novel_import(
            &src.display().to_string(),
            Some("测试书丁"),
            &mut prog,
            &stop,
            false,
            false,
            "",
            false,
            "",
            None,
            false,
            None,
            "",
            false,
            true,
            false,
        );
        assert!(!ok, "本该被取消：{msg}");
        assert!(msg.contains("已取消"), "{msg}");
        assert!(
            !crate::cast::cast_file(&store, &anchor).is_file(),
            "取消后主表位必须无文件"
        );
        let rows = crate::cast::hist_list(&store, &anchor);
        assert!(
            rows.iter().any(|(lb, _, _)| lb == "重扫前主表"),
            "历史里要列得到挪走的旧表：{rows:?}"
        );
        let hr = crate::cast::hist_root(&store, &anchor);
        let snap_moved = std::fs::read_dir(&hr)
            .map(|it| {
                it.filter_map(Result::ok)
                    .any(|e| e.file_name().to_string_lossy().starts_with("保存点."))
            })
            .unwrap_or(false);
        assert!(snap_moved, "保存点整树也要在历史里");
        assert!(!crate::cast::snap_root(&wf).exists(), "原位不留保存点");
    }

    /// V-007 补口 B：no_cache 重扫失败/没产出时，扫描过程落的 0 人空档被清掉，
    /// 界面回到「无表」引导，消息里说明旧表在历史可还原。
    #[test]
    fn 忽略缓存重扫失败后不留零人空档() {
        let (nr, sr) = fresh("rescan-empty-gap");
        env_at(&nr, &sr);
        let d = nr.join("测试书戊");
        std::fs::create_dir_all(&d).unwrap();
        let src = sr.join("导入原书亥.txt");
        std::fs::write(&src, import_body_text()).unwrap();
        meta_with_src(&d, "测试书戊", &src);
        let (store, anchor) = novel_cast_store_local("测试书戊").unwrap();
        crate::cast::save(&store, &anchor, &demo_cast()).unwrap();
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false; // 不取消：走 port=1 无服务 → 扫描失败出口（该出口会落 0 人表）
        let out = _with_cast_in_import(
            "测试书戊",
            &src.display().to_string(),
            "导入完成".to_string(),
            &mut prog,
            &stop,
            "",
            true,
            CastPhase::All,
            &ImportGateCtx::default(),
        );
        assert!(out.contains("空表已清掉"), "{out}");
        assert!(out.contains("重扫前主表"), "{out}");
        assert!(
            !crate::cast::cast_file(&store, &anchor).is_file(),
            "本轮产生的 0 人空档不该留在主表位"
        );
        assert!(
            crate::cast::hist_list(&store, &anchor)
                .iter()
                .any(|(lb, _, _)| lb == "重扫前主表"),
            "旧表仍在历史里可还原"
        );
    }

    /// 没勾「忽略缓存」的重导被「已经有 N 章」拒绝：旧表连保存点原封不动，也不进历史。
    #[test]
    fn 沿缓存重导被拒时旧表原封不动() {
        let (nr, sr) = fresh("keep-cache-reject");
        env_at(&nr, &sr);
        let d = nr.join("测试书己");
        std::fs::create_dir_all(d.join("章节")).unwrap();
        std::fs::write(d.join("章节").join("第001章·测试.md"), "正文一段。\n").unwrap();
        let src = sr.join("导入原书庚.txt");
        std::fs::write(&src, import_body_text()).unwrap();
        meta_with_src(&d, "测试书己", &src);
        let (store, anchor) = novel_cast_store_local("测试书己").unwrap();
        let wf = crate::cast::save(&store, &anchor, &demo_cast()).unwrap();
        let (ok, m, _ts) = crate::cast::snap_save(&wf, "改前");
        assert!(ok, "{m}");
        let before = std::fs::read(&wf).unwrap();
        let snap_before = crate::cast::snap_root(&wf);
        assert!(snap_before.is_dir());
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        let (ok, msg) = novel_import(
            &src.display().to_string(),
            Some("测试书己"),
            &mut prog,
            &stop,
            false,
            false,
            "",
            false,
            "",
            None,
            false,
            None,
            "",
            false,
            false,
            false,
        );
        assert!(!ok, "本该被拒：{msg}");
        assert!(msg.contains("已经有 1 章"), "{msg}");
        assert_eq!(std::fs::read(&wf).unwrap(), before, "旧表一个字节都不许动");
        assert!(snap_before.is_dir(), "保存点也原封不动");
        assert!(
            !crate::cast::hist_list(&store, &anchor)
                .iter()
                .any(|(lb, _, _)| lb == "重扫前主表"),
            "被拒时不许挪表进历史"
        );
    }

    // ------------------------------------------------ QCK-293/295 分段闸（295 改位后语义）

    /// port=0：没有模型服务，人物表链只走机械/退化出口——分段闸的收口行为全在这条路上可测。
    fn env_zero(nr: &Path, sr: &Path) {
        crate::novel::set_env(crate::novel::Env {
            home: nr.parent().unwrap().to_path_buf(),
            novel_root: nr.to_path_buf(),
            style_root: sr.to_path_buf(),
            logs_dir: nr.join("日志"),
            port: 0,
            model: "无服务".to_string(),
            ctx: 8192,
        });
    }

    /// 勾选「分段导入」的整本入口（memory=false 走无服务出口分支，段1 内扫建＋补称呼后停人物闸）。
    fn gated_import(name: &str, src: &Path) -> (bool, String) {
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        novel_import(
            &src.display().to_string(),
            Some(name),
            &mut prog,
            &stop,
            false,
            false,
            "",
            false,
            "",
            None,
            false,
            None,
            "",
            false,
            false,
            true,
        )
    }

    /// 布一段1 停人物闸的地，返回（作品根，原书路径）。
    fn pause_at_cast_gate(name: &str, tag: &str) -> (PathBuf, PathBuf) {
        let (nr, sr) = fresh(tag);
        env_zero(&nr, &sr);
        let src = sr.join(format!("导入原书{tag}.txt"));
        std::fs::write(&src, import_body_text()).unwrap();
        let (ok, msg) = gated_import(name, &src);
        assert!(ok, "段1 本该正常停闸：{msg}");
        assert_eq!(msg, format!("{IMPORT_PAUSE_PREFIX}gate_cast"));
        (nr, src)
    }

    fn resume_gate(name: &str) -> (bool, String) {
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        novel_import_resume(name, &mut prog, &stop, None, None)
    }

    fn gate_json(name: &str) -> Value {
        let t = std::fs::read_to_string(import_gate_file(name)).unwrap_or_default();
        serde_json::from_str(&t).unwrap_or_else(|_| json!({}))
    }

    /// 改写断点 JSON 的若干字段（模拟旧版断点或另一闸位）。
    fn patch_gate(name: &str, patch: Value) {
        let mut j = gate_json(name);
        if let (Some(o), Some(pm)) = (j.as_object_mut(), patch.as_object()) {
            for (k, v) in pm {
                o.insert(k.clone(), v.clone());
            }
        }
        std::fs::write(import_gate_file(name), format!("{}\n", j.to_string())).unwrap();
    }

    /// 段1 跑完（切章已落盘）勾了分段＝停人物闸：断点写盘（含续跑上下文）、.导入中 保留、返回暂停语义。
    #[test]
    fn 分段导入停在人物闸断点与导入中俱在() {
        let (nr, _src) = pause_at_cast_gate("测试书壹", "gate-cast");
        let d = nr.join("测试书壹");
        let j = gate_json("测试书壹");
        assert_eq!(j["stage"], "gate_cast", "断点必须记人物闸：{j}");
        assert_eq!(j["name"], "测试书壹");
        assert_eq!(j["gates"], true);
        assert!(j["src_path"].is_string(), "断点要记原书路径：{j}");
        assert!(
            j["saved_at"].is_number() || j["saved_at"].is_string(),
            "断点要记时间：{j}"
        );
        // QCK-295 续跑上下文随断点落盘
        assert_eq!(
            j["memory"], false,
            "memory=false 路断点必须记 memory=false：{j}"
        );
        assert!(j["reread"].is_boolean(), "断点要记 reread：{j}");
        assert!(j["cont"].is_boolean(), "断点要记 cont：{j}");
        assert!(j["author_idea"].is_string(), "断点要记 author_idea：{j}");
        assert!(d.join(".导入中").is_file(), "暂停时 .导入中 必须保留");
        assert!(
            std::fs::read_dir(d.join("章节"))
                .map(|it| it.count())
                .unwrap_or(0)
                > 0,
            "段1 的切章应已落盘"
        );
    }

    /// CHG-018 修补链前移：五步修补必须在停人物闸之前按序被尝试（port=0 也走尝试出口出说明）。
    #[test]
    fn 分段导入段1修补链先于停人物闸() {
        let (nr, sr) = fresh("gate-calls-order");
        env_zero(&nr, &sr);
        let src = sr.join("导入原书补称呼.txt");
        std::fs::write(&src, import_body_text()).unwrap();
        let mut lines: Vec<String> = Vec::new();
        let mut prog = |st: &str, _f: f64| lines.push(st.to_string());
        let stop = || false;
        let (ok, msg) = novel_import(
            &src.display().to_string(),
            Some("测试书庚"),
            &mut prog,
            &stop,
            false,
            false,
            "",
            false,
            "",
            None,
            false,
            None,
            "",
            false,
            false,
            true,
        );
        assert!(ok, "段1 本该正常停闸：{msg}");
        assert_eq!(msg, format!("{IMPORT_PAUSE_PREFIX}gate_cast"));
        let pause_i = lines
            .iter()
            .position(|l| l.contains("已暂停"))
            .expect("停闸必须播暂停文案");
        let marks = [
            "复核现有关系",
            "补缺失关系",
            "多轮完善关系和称呼",
            "核对关系里的称呼",
            "自动补全空称呼",
        ];
        let mut prev = usize::MAX;
        for m in marks {
            let i = lines
                .iter()
                .position(|l| l.contains(m))
                .unwrap_or_else(|| panic!("段1 修补链缺步骤标记「{m}」：{lines:?}"));
            assert!(i < pause_i, "修补链步骤「{m}」必须落在停闸之前：{lines:?}");
            if prev != usize::MAX {
                assert!(prev < i, "修补链五步必须按序（「{m}」错位）：{lines:?}");
            }
            prev = i;
        }
        // QCK-336：第七步删除后段1 不许再播槽位进度文案（挂点已迁记忆段前半）。
        let slot_prog = ["槽位表：正在从设定提取", "装备槽位"].concat();
        assert!(
            lines.iter().all(|l| !l.contains(&slot_prog)),
            "段1 不该再有槽位提取步骤：{lines:?}"
        );
    }

    /// CHG-017：memory=false 的 gate_cast 续跑＝逐闸推进（人物闸→势力闸→物品闸→模型链收口删断点）。
    #[test]
    fn 分段导入人物闸无记忆续跑走满三闸收口() {
        let (nr, _src) = pause_at_cast_gate("测试书贰", "gate-nomem");
        let (ok1, msg1) = resume_gate("测试书贰");
        assert!(ok1, "人物闸续跑该停势力闸：{msg1}");
        assert_eq!(msg1, format!("{IMPORT_PAUSE_PREFIX}gate_faction"), "{msg1}");
        assert_eq!(gate_json("测试书贰")["stage"], "gate_faction");
        let (ok2, msg2) = resume_gate("测试书贰");
        assert!(ok2, "势力闸续跑该停物品闸：{msg2}");
        assert_eq!(msg2, format!("{IMPORT_PAUSE_PREFIX}gate_items"), "{msg2}");
        assert_eq!(gate_json("测试书贰")["stage"], "gate_items");
        let (ok, msg) = resume_gate("测试书贰");
        assert!(ok, "无记忆路物品闸后收口该报成功：{msg}");
        assert!(
            !msg.starts_with(IMPORT_PAUSE_PREFIX),
            "物品闸后不该再停：{msg}"
        );
        assert!(!import_gate_file("测试书贰").exists(), "收口必须删断点");
        assert!(!nr.join("测试书贰/.导入中").exists(), "收口必须删 .导入中");
    }

    /// gate_memory 断点续跑＝人物表模型链收口，断点与 .导入中 一起删掉。
    #[test]
    fn 分段导入记忆闸续跑完成清断点与导入中() {
        let (nr, _src) = pause_at_cast_gate("测试书叁", "gate-memory");
        patch_gate("测试书叁", json!({"stage": "gate_memory"}));
        let (ok, msg) = resume_gate("测试书叁");
        assert!(ok, "记忆闸收口该报成功：{msg}");
        assert!(
            !msg.starts_with(IMPORT_PAUSE_PREFIX),
            "收口后不该再是暂停：{msg}"
        );
        assert!(!import_gate_file("测试书叁").exists(), "完成后断点必须删");
        assert!(
            !nr.join("测试书叁/.导入中").exists(),
            "完成后 .导入中 必须删"
        );
    }

    /// QCK-295 断点兼容：旧版 stage=gate_relations（无 memory 字段）按记忆闸接续收口，不重烧记忆段。
    #[test]
    fn 旧版关系闸断点按记忆闸接续收口() {
        let (_nr, _src) = pause_at_cast_gate("测试书柒", "legacy-relations");
        patch_gate("测试书柒", json!({"stage": "gate_relations"}));
        let (ok, msg) = resume_gate("测试书柒");
        assert!(ok, "旧 gate_relations 断点应正常收口：{msg}");
        assert!(
            !msg.contains("gate_memory") && !msg.starts_with(IMPORT_PAUSE_PREFIX),
            "收口不该再暂停：{msg}"
        );
        assert!(!import_gate_file("测试书柒").exists(), "旧断点收口后必须删");
    }

    /// CHG-017 断点兼容：旧版无 memory 字段的 gate_cast ＝多按两次 ▶ 走满三闸收口（不特判）。
    #[test]
    fn 旧版人物闸断点缺记忆字段走满三闸收口() {
        let (_nr, _src) = pause_at_cast_gate("测试书癸", "legacy-cast");
        let mut j = gate_json("测试书癸");
        if let Some(o) = j.as_object_mut() {
            o.remove("memory");
            o.remove("reread");
            o.remove("cont");
            o.remove("author_idea");
        }
        std::fs::write(import_gate_file("测试书癸"), format!("{}\n", j.to_string())).unwrap();
        let (ok1, msg1) = resume_gate("测试书癸");
        assert!(ok1, "旧 gate_cast 断点该正常停势力闸：{msg1}");
        assert_eq!(msg1, format!("{IMPORT_PAUSE_PREFIX}gate_faction"));
        let (ok2, msg2) = resume_gate("测试书癸");
        assert!(ok2, "势力闸该正常停物品闸：{msg2}");
        assert_eq!(msg2, format!("{IMPORT_PAUSE_PREFIX}gate_items"));
        let (ok, msg) = resume_gate("测试书癸");
        assert!(ok, "旧版 gate_cast 断点三闸后应直接收口：{msg}");
        assert!(!msg.starts_with(IMPORT_PAUSE_PREFIX), "不该再暂停：{msg}");
        assert!(!import_gate_file("测试书癸").exists(), "旧断点收口后必须删");
    }

    /// CHG-017 REQ-002 验收②：旧 gate_cast 断点＋势力/物品表已建——extract 两路均"已建过跳过"、
    /// 逐闸推进不重扫（盘上表一个字节不动），进度按闸分段（势力 0.66／物品 0.70）。
    #[test]
    fn 旧人物闸断点表已建两跳跳过不重扫() {
        let (nr, _src0) = pause_at_cast_gate("测试书寅", "legacy-built");
        let (store, anchor) = novel_cast_store_local("测试书寅").unwrap();
        let cast_fn = crate::cast::cast_file(&store, &anchor);
        let fp = crate::cast::faction_save(
            &cast_fn,
            &json!({"factions": [], "note": "哨兵：势力表已建"}),
        )
        .unwrap();
        let ip =
            crate::cast::items_save(&cast_fn, &json!({"items": [], "note": "哨兵：物品账已建"}))
                .unwrap();
        let fac_before = std::fs::read(&fp).unwrap();
        let items_before = std::fs::read(&ip).unwrap();
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        let note_f = extract_factions("测试书寅", "", &mut prog, &stop);
        assert!(
            note_f.contains("已建过，没再整本扫"),
            "势力提取应跳过：{note_f}"
        );
        let note_i = extract_items("测试书寅", "", &mut prog, &stop);
        assert!(
            note_i.contains("已建过，没再整本扫"),
            "物品提取应跳过：{note_i}"
        );
        let mut lines: Vec<(String, f64)> = Vec::new();
        let mut prog2 = |st: &str, f: f64| lines.push((st.to_string(), f));
        let (ok1, msg1) = novel_import_resume("测试书寅", &mut prog2, &stop, None, None);
        assert!(
            ok1 && msg1 == format!("{IMPORT_PAUSE_PREFIX}gate_faction"),
            "{msg1}"
        );
        let (ok2, msg2) = novel_import_resume("测试书寅", &mut prog2, &stop, None, None);
        assert!(
            ok2 && msg2 == format!("{IMPORT_PAUSE_PREFIX}gate_items"),
            "{msg2}"
        );
        let (ok3, msg3) = novel_import_resume("测试书寅", &mut prog2, &stop, None, None);
        assert!(ok3, "旧断点走满三闸后该收口：{msg3}");
        assert!(
            !msg3.starts_with(IMPORT_PAUSE_PREFIX),
            "收口不该再暂停：{msg3}"
        );
        assert_eq!(
            std::fs::read(&fp).unwrap(),
            fac_before,
            "势力表不许被重扫覆盖"
        );
        assert_eq!(
            std::fs::read(&ip).unwrap(),
            items_before,
            "物品账不许被重扫覆盖"
        );
        let pause_lines: Vec<&(String, f64)> = lines
            .iter()
            .filter(|(st, _)| st.contains("已暂停"))
            .collect();
        assert_eq!(pause_lines.len(), 2, "两轮暂停各播一条：{lines:?}");
        assert!(
            (pause_lines[0].1 - 0.66).abs() < 1e-9,
            "势力闸进度应为 0.66：{:?}",
            pause_lines[0]
        );
        assert!(
            (pause_lines[1].1 - 0.70).abs() < 1e-9,
            "物品闸进度应为 0.70：{:?}",
            pause_lines[1]
        );
        let _ = nr;
    }

    /// 不认识的中断阶段：友好报错且必须保留断点（重导或手改后可再续）。
    #[test]
    fn 未知暂停阶段报错且保留断点() {
        let (_nr, _src) = pause_at_cast_gate("测试书壬", "legacy-unknown");
        patch_gate("测试书壬", json!({"stage": "gate_something_else"}));
        let (ok, msg) = resume_gate("测试书壬");
        assert!(!ok, "未知阶段必须报错：{msg}");
        assert!(msg.contains("不认识"), "{msg}");
        assert!(import_gate_file("测试书壬").exists(), "未知阶段不许清断点");
    }

    /// 暂停期间用户手改盘上人物表（加边＋加别名）：续跑收口一律以盘上改动为准。
    #[test]
    fn 分段导入暂停期间改盘上人物表收口保留() {
        let (_nr, _src) = pause_at_cast_gate("测试书伍", "gate-edit");
        let (store, anchor) = novel_cast_store_local("测试书伍").expect("书目录在就有钥匙");
        let mut c = demo_cast();
        c["edges"]
            .as_array_mut()
            .unwrap()
            .push(json!({"a": "人物乙", "ar": "师父", "b": "人物甲", "br": "徒弟", "rel": "师徒", "n": 1, "aa": []}));
        c["people"][0]["aliases"]
            .as_array_mut()
            .unwrap()
            .push(json!("甲爷"));
        crate::cast::save(&store, &anchor, &c).unwrap();
        // CHG-017：人物闸后先走势力闸、物品闸，第三跳才收口。
        let (ok1, _m1) = resume_gate("测试书伍");
        assert!(ok1, "该停势力闸");
        let (ok2, _m2) = resume_gate("测试书伍");
        assert!(ok2, "该停物品闸");
        let (ok3, msg2) = resume_gate("测试书伍");
        assert!(ok3, "收口该正常完成：{msg2}");
        assert!(
            !msg2.starts_with(IMPORT_PAUSE_PREFIX),
            "收口不该再暂停：{msg2}"
        );
        let after = crate::cast::load(&store, &anchor).expect("表还在盘上");
        assert_eq!(
            after["edges"].as_array().map(|a| a.len()).unwrap_or(0),
            2,
            "用户手加的边收口之后必须还在：{after}"
        );
        assert!(
            after["people"][0]["aliases"]
                .as_array()
                .map(|a| a.iter().any(|x| x.as_str() == Some("甲爷")))
                .unwrap_or(false),
            "用户手加的别名同样不许丢：{after}"
        );
    }

    /// QCK-336 新序：记忆路 gate_cast 断点在 port=0 续跑＝立刻进记忆段前半，
    /// 没服务友好报错且保留断点（闸位不前进，不起扫表也不落记忆闸）。
    #[test]
    fn 记忆路断点没服务时续跑保留断点() {
        let (_nr, _src) = pause_at_cast_gate("测试书甲贰", "mem-no-srv");
        patch_gate("测试书甲贰", json!({"memory": true, "reread": false}));
        let (ok, msg) = resume_gate("测试书甲贰");
        assert!(!ok, "没服务必须报错：{msg}");
        assert!(msg.contains("服务"), "要提示起服务：{msg}");
        assert_eq!(
            gate_json("测试书甲贰")["stage"],
            "gate_cast",
            "新序记忆段前移后报错轮闸位应停在人物闸"
        );
        assert!(import_gate_file("测试书甲贰").exists(), "报错轮不许清断点");
    }

    /// QCK-336 新序闸位链（REQ-001 验收①全链）：记忆路 gate_cast 断点续跑走满
    /// 人物闸→记忆闸→势力闸→物品闸→收口：port=1 模型步全失败也停 gate_memory(cards)；
    /// ▶2 蓝图确认（空蓝图无事可做）＋势力提取→停 gate_faction(bp_done)；▶3 物品→gate_items；
    /// ▶4 排计划→收口删断点。▶ 次数不变（4 次）。
    #[test]
    fn 记忆路断点续跑停记忆闸再收口() {
        let (nr, sr) = fresh("gate-memory-route");
        env_zero(&nr, &sr);
        let src = sr.join("导入原书记.txt");
        std::fs::write(&src, import_body_text()).unwrap();
        let (ok, msg) = gated_import("测试书辛", &src);
        assert!(
            ok && msg == format!("{IMPORT_PAUSE_PREFIX}gate_cast"),
            "{msg}"
        );
        let (store, anchor) = novel_cast_store_local("测试书辛").unwrap();
        crate::cast::save(&store, &anchor, &demo_cast()).unwrap();
        patch_gate("测试书辛", json!({"memory": true, "reread": false}));
        env_at(&nr, &sr); // port=1：模型调用秒败，但闸位分流按有服务走
        let dir_of = |name: &str| -> Vec<String> {
            let mut v: Vec<String> = std::fs::read_dir(nr.join(name))
                .unwrap()
                .filter_map(|e| Some(e.ok()?.file_name().to_string_lossy().into_owned()))
                .collect();
            v.sort();
            v
        };
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        let before = dir_of("测试书辛");
        let (ok1, msg1) = novel_import_resume("测试书辛", &mut prog, &stop, None, None);
        assert!(
            ok1 && msg1 == format!("{IMPORT_PAUSE_PREFIX}gate_memory"),
            "新序第一跳该停记忆闸：{msg1}"
        );
        let gj = gate_json("测试书辛");
        assert_eq!(gj["stage"], "gate_memory");
        // QCK-297：停闸必须落在"卡已落盘、尾巴未跑"相位。
        assert_eq!(
            gj["mem_phase"], "cards",
            "停闸相位断点必须记 mem_phase=cards：{gj}"
        );
        assert!(
            gj["bp_raw"].as_str().unwrap_or("").is_empty(),
            "port=1 模型秒败不该有蓝图原文：{gj}"
        );
        assert!(
            !nr.join("测试书辛/续写蓝图.md").exists(),
            "停卡轮不许跑蓝图确认尾巴"
        );
        let after = dir_of("测试书辛");
        assert_eq!(
            after, before,
            "停闸轮盘上文件集不许变（槽位提取模型失败不落盘）：before={before:?} after={after:?}"
        );
        let (ok2, msg2) = novel_import_resume("测试书辛", &mut prog, &stop, None, None);
        assert!(
            ok2 && msg2 == format!("{IMPORT_PAUSE_PREFIX}gate_faction"),
            "▶2 蓝图确认＋势力提取后该停势力闸：{msg2}"
        );
        assert_eq!(
            gate_json("测试书辛")["mem_phase"],
            "bp_done",
            "确认后相位必须改写 bp_done：{}",
            gate_json("测试书辛")
        );
        let (ok3, msg3) = novel_import_resume("测试书辛", &mut prog, &stop, None, None);
        assert!(
            ok3 && msg3 == format!("{IMPORT_PAUSE_PREFIX}gate_items"),
            "▶3 物品提取后该停物品闸：{msg3}"
        );
        let (ok4, msg4) = novel_import_resume("测试书辛", &mut prog, &stop, None, None);
        assert!(ok4, "▶4 排计划后应收口：{msg4}");
        assert!(
            !msg4.starts_with(IMPORT_PAUSE_PREFIX),
            "收口不该再暂停：{msg4}"
        );
        assert!(!import_gate_file("测试书辛").exists(), "收口必须删断点");
    }

    /// QCK-297/QCK-336：gate_memory(mem_phase=cards) 续跑＝先补蓝图确认（tail 前半）→势力提取→
    /// 停 gate_faction(bp_done)；确认回调必须被走到，落盘蓝图源自断点 bp_raw（port=1 模型步走失败
    /// 兜底仍不 fail）；▶3 物品→gate_items；▶4 排计划→收口删断点。
    #[test]
    fn 记忆闸卡停续跑补完蓝图确认再收口() {
        let (nr, src) = pause_at_cast_gate("测试书丑", "cards-tail");
        let (store, anchor) = novel_cast_store_local("测试书丑").unwrap();
        crate::cast::save(&store, &anchor, &demo_cast()).unwrap();
        patch_gate(
            "测试书丑",
            json!({"stage": "gate_memory", "memory": true, "reread": false, "cont": true,
                   "mem_phase": "cards",
                   "bp_raw": "已完结：否\n结局走向：事件A收尾\n建议总章数：30\n", "plan_raw": ""}),
        );
        env_at(&nr, src.parent().unwrap());
        let seen: std::rc::Rc<std::cell::RefCell<Vec<String>>> = Default::default();
        let seen2 = seen.clone();
        let bp_cb = |d: &str, _i: &str| {
            seen2.borrow_mut().push(d.to_string());
            Some(d.to_string())
        };
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        let (ok, msg) = novel_import_resume("测试书丑", &mut prog, &stop, Some(&bp_cb), None);
        assert!(ok, "蓝图确认＋势力提取应成功停势力闸：{msg}");
        assert_eq!(msg, format!("{IMPORT_PAUSE_PREFIX}gate_faction"), "{msg}");
        assert_eq!(seen.borrow().len(), 1, "蓝图确认回调必须被确认段走到一次");
        assert!(
            seen.borrow()[0].contains("事件A收尾"),
            "确认稿应来自断点 bp_raw：{}",
            seen.borrow()[0]
        );
        let bp = std::fs::read_to_string(nr.join("测试书丑/续写蓝图.md")).unwrap_or_default();
        assert!(bp.contains("已完结：否"), "蓝图应由断点 bp_raw 落盘：{bp}");
        assert_eq!(
            gate_json("测试书丑")["mem_phase"],
            "bp_done",
            "确认成功必须改写相位：{}",
            gate_json("测试书丑")
        );
        let (ok2, msg2) = novel_import_resume("测试书丑", &mut prog, &stop, Some(&bp_cb), None);
        assert!(
            ok2 && msg2 == format!("{IMPORT_PAUSE_PREFIX}gate_items"),
            "{msg2}"
        );
        assert_eq!(
            seen.borrow().len(),
            1,
            "相位 bp_done 后不得再走确认段：{}",
            gate_json("测试书丑")
        );
        let (ok3, msg3) = novel_import_resume("测试书丑", &mut prog, &stop, Some(&bp_cb), None);
        assert!(ok3, "物品闸排计划后应收口：{msg3}");
        assert!(
            !msg3.starts_with(IMPORT_PAUSE_PREFIX),
            "收口不该再暂停：{msg3}"
        );
        assert!(!import_gate_file("测试书丑").exists(), "收口必须删断点");
    }

    /// QCK-336（REQ-002）：蓝图确认取消＝断点原样保留（仍 gate_memory/cards），
    /// 蓝图不落盘、闸位不前进，下次 ▶ 重走确认。
    #[test]
    fn 记忆闸蓝图确认取消断点原样保留() {
        let (nr, src) = pause_at_cast_gate("测试书甲伍", "cards-cancel");
        let (store, anchor) = novel_cast_store_local("测试书甲伍").unwrap();
        crate::cast::save(&store, &anchor, &demo_cast()).unwrap();
        patch_gate(
            "测试书甲伍",
            json!({"stage": "gate_memory", "memory": true, "reread": false, "cont": true,
                   "mem_phase": "cards",
                   "bp_raw": "已完结：否\n结局走向：事件A收尾\n建议总章数：30\n", "plan_raw": ""}),
        );
        env_at(&nr, src.parent().unwrap());
        let seen: std::rc::Rc<std::cell::RefCell<usize>> = Default::default();
        let seen2 = seen.clone();
        let bp_cb = |_d: &str, _i: &str| {
            *seen2.borrow_mut() += 1;
            None // 作者点取消
        };
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        let (ok, msg) = novel_import_resume("测试书甲伍", &mut prog, &stop, Some(&bp_cb), None);
        assert!(!ok, "取消必须报错返回：{msg}");
        assert!(msg.contains("已取消"), "消息必须写明取消：{msg}");
        assert_eq!(seen.borrow().clone(), 1, "确认回调必须被走到一次");
        let gj = gate_json("测试书甲伍");
        assert_eq!(gj["stage"], "gate_memory", "取消轮闸位不前进：{gj}");
        assert_eq!(gj["mem_phase"], "cards", "取消轮相位原样保留：{gj}");
        assert!(
            !nr.join("测试书甲伍/续写蓝图.md").exists(),
            "取消不许落蓝图"
        );
        assert!(import_gate_file("测试书甲伍").exists(), "取消不许清断点");
    }

    /// QCK-336（REQ-004）：旧序 gate_items（memory=true、无相位记号）老断点＝按新序等效推进——
    /// 记忆段前半（幂等）→停 gate_memory(cards)→确认→gate_faction(bp_done)→gate_items→排计划收口。
    #[test]
    fn 老断点物品闸记忆路按新序等效推进() {
        let (nr, sr) = fresh("legacy-items-mem");
        env_zero(&nr, &sr);
        let src = sr.join("导入原书老巳.txt");
        std::fs::write(&src, import_body_text()).unwrap();
        let (ok, msg) = gated_import("测试书巳", &src);
        assert!(
            ok && msg == format!("{IMPORT_PAUSE_PREFIX}gate_cast"),
            "{msg}"
        );
        let (store, anchor) = novel_cast_store_local("测试书巳").unwrap();
        crate::cast::save(&store, &anchor, &demo_cast()).unwrap();
        patch_gate(
            "测试书巳",
            json!({"stage": "gate_items", "memory": true, "reread": false}),
        );
        env_at(&nr, &sr);
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        let (ok1, msg1) = novel_import_resume("测试书巳", &mut prog, &stop, None, None);
        assert!(
            ok1 && msg1 == format!("{IMPORT_PAUSE_PREFIX}gate_memory"),
            "旧 gate_items(memory) 断点该等效跑记忆段前半停记忆闸：{msg1}"
        );
        assert_eq!(gate_json("测试书巳")["mem_phase"], "cards");
        let (ok2, msg2) = novel_import_resume("测试书巳", &mut prog, &stop, None, None);
        assert!(
            ok2 && msg2 == format!("{IMPORT_PAUSE_PREFIX}gate_faction"),
            "{msg2}"
        );
        assert_eq!(gate_json("测试书巳")["mem_phase"], "bp_done");
        let (ok3, msg3) = novel_import_resume("测试书巳", &mut prog, &stop, None, None);
        assert!(
            ok3 && msg3 == format!("{IMPORT_PAUSE_PREFIX}gate_items"),
            "{msg3}"
        );
        let (ok4, msg4) = novel_import_resume("测试书巳", &mut prog, &stop, None, None);
        assert!(ok4, "四跳后该收口：{msg4}");
        assert!(!msg4.starts_with(IMPORT_PAUSE_PREFIX), "{msg4}");
        assert!(!import_gate_file("测试书巳").exists(), "收口必须删断点");
    }

    /// 没勾分段＝旧行为：一次跑完，全程不落断点。
    #[test]
    fn 分段导入不勾选时全程无断点一次跑完() {
        let (nr, sr) = fresh("gate-off");
        env_zero(&nr, &sr);
        let src = sr.join("导入原书gate-off.txt");
        std::fs::write(&src, import_body_text()).unwrap();
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        let (ok, msg) = novel_import(
            &src.display().to_string(),
            Some("测试书肆"),
            &mut prog,
            &stop,
            false,
            false,
            "",
            false,
            "",
            None,
            false,
            None,
            "",
            false,
            false,
            false,
        );
        assert!(ok, "不勾选时该一次跑完：{msg}");
        assert!(msg.contains("导入完成"), "旧出口消息不变：{msg}");
        assert!(
            !msg.starts_with(IMPORT_PAUSE_PREFIX),
            "不勾选不许有暂停语义：{msg}"
        );
        assert!(
            !import_gate_file("测试书肆").exists(),
            "不勾选全程不许落断点"
        );
        assert!(
            !nr.join("测试书肆/.导入中").exists(),
            "一次跑完 .导入中 照旧删除"
        );
    }
    /// CHG-018 源码守卫：旧两步补称呼函数零残留，新修补链恰 1 定义＋4 调用点。
    #[test]
    fn chg018_src_guard修补链迁移到位() {
        let src = include_str!("./with_cast_in_import.rs");
        // 字面量拆分构造，防守卫测试自身污染计数。
        let old_fn = ["supplement", "_cast_calls"].concat();
        assert!(!src.contains(&old_fn), "supplement 旧函数必须零残留");
        let new_fn = ["pre_gate_cast_", "repair("].concat();
        assert_eq!(
            src.matches(&new_fn).count(),
            5,
            "pre_gate_cast_repair 必须恰 1 定义＋4 调用"
        );
    }

    /// QCK-334：物品扫描提示词必须带槽位词表行、槽位规则句与「槽位」输出键。
    #[test]
    fn qck334_item_scan_prompt带槽位词表与槽位键() {
        let q = item_scan_prompt(
            "测试书",
            "甲（大甲）剑客",
            "势力A",
            "右手、背袋",
            "正文片段",
            0,
            100,
            200,
        );
        assert!(
            q.contains("已知装备槽位（槽位名词表，可能为空）：\n右手、背袋"),
            "词表行必须在：{q}"
        );
        assert!(
            q.contains("从上面已知装备槽位词表里照抄一个填"),
            "照抄规则句必须在"
        );
        assert!(q.contains("\"槽位\":\"\""), "JSON 模板必须带槽位键：{q}");
    }

    /// QCK-334/QCK-336 源码守卫：槽位提取挂点已迁到记忆段前半（run_memory_front_segment），
    /// 段1 修补链零残留；三处写后跟调在案；既有守卫字面量不漂移。
    #[test]
    fn qck334_src_guard槽位挂点与写后跟调到位() {
        let src = include_str!("./with_cast_in_import.rs");
        // 字面量拆分构造，防守卫测试自身污染计数。
        let label = ["guarded_cast_step(\"提取装备", "槽位\""].concat();
        let prog_lit = ["槽位表：正在从设定提取", "装备槽位"].concat();
        assert_eq!(
            src.matches(&label).count(),
            1,
            "提取标签恰 1 处（记忆段前半挂点）"
        );
        assert_eq!(
            src.matches(&prog_lit).count(),
            1,
            "进度文案恰 1 处（记忆段前半挂点）"
        );
        // QCK-336：挂点必须在记忆段前半函数体内、停记忆闸之前，且段1 修补链不留残。
        let mf = src
            .find("fn run_memory_front_segment")
            .expect("记忆段前半函数在");
        let mf_seg = &src[mf..mf
            + src[mf..]
                .find("fn novel_import_resume")
                .expect("resume 紧随其后")];
        assert!(
            mf_seg.contains(&label) && mf_seg.contains(&prog_lit),
            "槽位挂点必须迁到记忆段前半（设定卡落盘后、停闸前）"
        );
        let pause_at = mf_seg
            .find("pause_at_gate(name, \"gate_memory\"")
            .expect("记忆段前半必须停记忆闸");
        let label_at = mf_seg.find(&label).expect("挂点在记忆段前半");
        assert!(label_at < pause_at, "槽位提取必须落在停记忆闸之前");
        let pg = src
            .find("fn pre_gate_cast_repair")
            .expect("pre_gate_cast_repair 定义在");
        let pg_seg = &src[pg..pg + src[pg..].find("notes.join").expect("notes.join 收尾在")];
        assert!(
            !pg_seg.contains(&label) && !pg_seg.contains(&prog_lit),
            "段1 修补链第七步必须删除（设定卡此时不在盘上，永远空跑）"
        );
        let sync = ["slots_occ", "_sync("].concat();
        assert!(src.matches(&sync).count() >= 1, "建账收尾必须跟调占用重算");
        let fail_pat = ["物品账落盘失", "败"].concat();
        let run = src
            .split("fn item_scan_run")
            .nth(1)
            .expect("item_scan_run 在")
            .split(&fail_pat)
            .nth(1)
            .expect("终局落盘段在");
        let head: String = run.chars().take(1500).collect();
        assert!(
            head.contains(&sync),
            "occ_sync 必须紧跟终局 items_save 成功之后"
        );
        let guard = include_str!("../../cast/items_guard.rs");
        assert_eq!(
            guard.matches(&sync).count(),
            2,
            "items_guard 两处写后跟调（级联＋单独落账）"
        );
        let recon = include_str!("../../cast/reconcile.rs");
        assert_eq!(recon.matches(&sync).count(), 1, "reconcile 一处写后跟调");
    }

    /// QCK-333 源码守卫：三挂点 mode 到位——挂点 A（pre_gate_cast_repair 含 Roles 轮）、
    /// 挂点 B（gate_faction 分支含 Facs 轮＋label）、挂点 C（wrapper Ok 臂含 All 条件＋Both 轮，
    /// Err 臂不跑）；全文件各 mode 调用实参恰一次，防挂点漂移。
    #[test]
    fn qck333_src_guard三挂点mode到位() {
        let src = include_str!("./with_cast_in_import.rs");
        // 字面量拆分构造，防守卫测试自身污染计数。
        let roles_call = ["RoleInferMode::", "Roles"].concat();
        let facs_call = ["RoleInferMode::", "Facs"].concat();
        let both_call = ["RoleInferMode::", "Both"].concat();
        let all_cond = ["phase == CastPhase::", "All"].concat();
        assert_eq!(
            src.matches(&roles_call).count(),
            1,
            "Roles 轮恰 1 处（挂点 A）"
        );
        assert_eq!(
            src.matches(&facs_call).count(),
            1,
            "Facs 轮恰 1 处（挂点 B）"
        );
        assert_eq!(
            src.matches(&both_call).count(),
            1,
            "Both 轮恰 1 处（挂点 C）"
        );
        assert_eq!(
            src.matches(&all_cond).count(),
            1,
            "All 条件恰 1 处（挂点 C）"
        );
        // 挂点 A 在 pre_gate_cast_repair 体内、notes.join 之前。
        let pg = src
            .find("fn pre_gate_cast_repair")
            .expect("pre_gate_cast_repair 定义在");
        let pg_seg = &src[pg..pg + src[pg..].find("notes.join").expect("notes.join 收尾在")];
        assert!(
            pg_seg.contains(&roles_call),
            "挂点 A Roles 轮必须在人物修补链内"
        );
        // 挂点 B 在 gate_faction 分支、extract_items 之前。
        let gf_pat = ["\"", "gate_faction", "\" =>"].concat();
        let gf = src.find(&gf_pat).expect("gate_faction 分支在");
        let gf_seg = &src[gf..gf
            + src[gf..]
                .find("extract_items(name")
                .expect("extract_items 紧随其后")];
        assert!(gf_seg.contains(&facs_call), "挂点 B 必须跑 Facs");
        let fac_label = ["推理主要势", "力"].concat();
        assert!(
            gf_seg.contains(&fac_label),
            "挂点 B label 必须是推理主要势力"
        );
        // 挂点 C 在 wrapper 的 Ok 臂（Err 臂起点之前），Err 臂不得含 Both 轮。
        let wr = src
            .find("fn _with_cast_in_import_guarded")
            .expect("guarded wrapper 在");
        let wr_ok_end = src[wr..]
            .find("_timeline_import_tail(name, warn")
            .expect("Err 臂收口在");
        let wr_ok = &src[wr..wr + wr_ok_end];
        assert!(
            wr_ok.contains(&all_cond) && wr_ok.contains(&both_call),
            "挂点 C 必须在 Ok 臂且限 phase==All"
        );
        // Err（panic）臂不跑 Both 轮：由上方 both_call 全文件恰 1 处＋本断言（唯一一处在 Ok 臂）共同保证。
    }

    /// CHG-018 源码守卫：收尾段两变体只留状态卡对账，文本类修补五步调用不得残留。
    #[test]
    fn chg018_src_guard收尾段无文本修补() {
        let src = include_str!("./with_cast_in_import.rs");
        let forbidden = [
            "novel_cast_audit_relations(",
            "novel_cast_fill_relations(",
            "novel_cast_refine_p(",
            "novel_cast_fill_calls(",
            "novel_cast_infer_calls(",
        ];
        let regions = [
            (
                "progress(\"人物关系表：正在用人物状态卡对账关系和档案…\", 0.80)",
                "》导入：人物表已有",
            ),
            (
                "progress(\"人物关系表：正在用人物状态卡对账关系…\", 0.63)",
                "progress(\"人物关系表：正在入库…\", 0.985)",
            ),
        ];
        for (i, (a, b)) in regions.iter().enumerate() {
            let st = src
                .find(a)
                .unwrap_or_else(|| panic!("收尾段{i} 起始锚点丢失"));
            let en = src[st..]
                .find(b)
                .map(|k| st + k)
                .unwrap_or_else(|| panic!("收尾段{i} 结束锚点丢失"));
            let region = &src[st..en];
            for f in forbidden {
                assert!(!region.contains(f), "收尾段{i} 残留文本类修补调用 {f}");
            }
            assert!(
                region.contains("novel_cast_reconcile_card")
                    && region.contains("novel_cast_fill_profiles"),
                "收尾段{i} 必须保留状态卡对账两步"
            );
        }
    }

    /// CHG-033 REQ-002：势力闸上挂着去重提案时——续跑拒收（停在势力闸）、
    /// 势力步重跑不整本重扫（幂等）、清提案后续照常推进物品闸。
    #[test]
    fn 势力去重提案未决拒续跑与重跑幂等() {
        let (_nr, _src) = pause_at_cast_gate("测试书亥", "chg033-pending");
        let mut prog = |_st: &str, _f: f64| {};
        let stop = || false;
        let (ok1, msg1) = resume_gate("测试书亥");
        assert!(
            ok1 && msg1 == format!("{IMPORT_PAUSE_PREFIX}gate_faction"),
            "{msg1}"
        );
        let (store, anchor) = novel_cast_store_local("测试书亥").unwrap();
        let cast_fn = crate::cast::cast_file(&store, &anchor);
        crate::cast::pending_write(
            &cast_fn,
            &[crate::cast::DedupGroup {
                std: "势力甲".into(),
                merged: vec!["势力乙".into()],
                why: "夹具".into(),
            }],
            None,
        )
        .unwrap();
        let (ok2, msg2) = resume_gate("测试书亥");
        assert!(!ok2, "pending 在时本该被拒：{msg2}");
        assert!(msg2.contains("势力去重确认还没处理"), "{msg2}");
        assert_eq!(
            gate_json("测试书亥")["stage"],
            "gate_faction",
            "拒续跑必须原地留势力闸"
        );
        // 势力步重跑：不整本重扫不覆盖提案（port=0 下若无 pending 门会先报没建过/没服务）。
        let note = extract_factions("测试书亥", "", &mut prog, &stop);
        assert!(note.contains("势力去重提案还没处理"), "{note}");
        assert!(!note.contains("没起模型服务"), "重跑不许再走扫描体：{note}");
        assert!(
            crate::cast::pending_load(&cast_fn).is_some(),
            "重跑不许动提案"
        );
        // 清提案后续跑正常推进（闸不是死锁）。
        crate::cast::pending_clear(&cast_fn).unwrap();
        let (ok3, msg3) = resume_gate("测试书亥");
        assert!(
            ok3 && msg3 == format!("{IMPORT_PAUSE_PREFIX}gate_items"),
            "{msg3}"
        );
    }

    /// CHG-033 REQ-002：有疑似组＝建表后先判再绑；无 gates 全关路径不过势力步——
    /// 停闸点唯一（resume 的 gate_cast 分支无条件 pause_at_gate），源码顺序机械守卫。
    #[test]
    fn 去重判定排在归属写回之前且停闸点唯一() {
        let src = include_str!("with_cast_in_import.rs");
        let run_at = src
            .find("let (dgroups, dnotes) = crate::cast::dedup_call(")
            .expect("faction_scan_run 必须挂去重模型步");
        let bind_at = src
            .find("if new_people != people {")
            .expect("零组绑定落盘段必须在");
        assert!(run_at < bind_at, "去重判定必须排在归属写回之前");
        assert!(
            src.contains("停在势力闸等去重确认"),
            "有组出口必须写明停势力闸语义"
        );
        let refuse_at = src
            .find("势力去重确认还没处理：先在『人物·势力』页点去重确认（或全部拒绝），再 ▶ 继续")
            .expect("gate_faction 续跑拒收文案必须在");
        assert!(refuse_at > bind_at, "拒收分支在 gate_faction 续跑处");
    }

    /// QCK-326 源码守卫：物品去重必须挂在 item_scan_run 建账后、终局落盘前；
    /// gate_items 幂等跳过与停闸文案不动（账已建过路径根本进不了扫描体，不重去重）。
    #[test]
    fn qck326_src_guard物品去重挂点次序() {
        let src = include_str!("with_cast_in_import.rs");
        let fn_at = src
            .find("fn item_scan_run(")
            .expect("item_scan_run 扫描体必须在");
        let build_at = src
            .find("build_items_table(&acc, &cur, &facs, &text)")
            .expect("建账调用必须在");
        let dedup_at = src
            .find("crate::cast::item_dedup_call(")
            .expect("物品去重模型步必须挂在扫描体");
        let save_at = src.find("物品账落盘失败").expect("终局落盘出口必须在");
        assert!(
            fn_at < build_at && build_at < dedup_at && dedup_at < save_at,
            "去重必须排在建账之后、终局落盘之前"
        );
        // 幂等跳过与闸文案零改动（账已建过直接 return，不进扫描体，自然不重去重）。
        assert!(
            src.contains("物品账已建过，没再整本扫"),
            "items_run 幂等跳过口径必须原样在"
        );
        assert!(
            src.contains("已暂停：物品账已提取，暂停等你核对，改完点 ▶ 继续"),
            "gate_items 闸文案必须原样在"
        );
        // 并账前必须有 snap 留底；留底失败走"不并账"降级。
        assert!(
            src.contains("物品去重合并前自动留底")
                && src.contains("留底失败（{snap_msg}），本轮不并账"),
            "snap 留底与失败降级口径必须在"
        );
    }
}
