//! 功能提示词模板：可编辑周边提示词，固定占位符由程序插入数据；本地/远程模板分开。

use serde_json::{Value, json};
use std::path::{Component, Path, PathBuf};

pub struct PromptSpec {
    pub id: &'static str,
    pub name: &'static str,
    pub file: &'static str,
    pub placeholders: &'static [&'static str],
    pub default_text: &'static str,
    pub note: &'static str,
}

pub const PROMPTS: &[PromptSpec] = &[
    PromptSpec {
        id: "plan_from_blueprint",
        name: "全书计划（按续写蓝图）",
        file: "plan_from_blueprint.md",
        placeholders: &[
            "name",
            "blueprint",
            "state_cards",
            "last_tail",
            "archive",
            "plan_fmt",
            "continuity_plan",
        ],
        default_text: include_str!("prompt_defaults/plan_from_blueprint.md"),
        note: "按续写蓝图生成全书计划/章节计划；占位符由程序插入，必须保留。",
    },
    PromptSpec {
        id: "plan_extend",
        name: "细化章节计划",
        file: "plan_extend.md",
        placeholders: &[
            "intro",
            "last_state",
            "state_cards",
            "cast",
            "summary",
            "blueprint",
            "archive",
            "plan_sections",
            "written_rows",
            "anchor",
            "total_rule",
        ],
        default_text: include_str!("prompt_defaults/plan_extend.md"),
        note: "从已排/已写章往后续排章节计划；占位符由程序插入，必须保留。",
    },
    PromptSpec {
        id: "plan_calibrate",
        name: "校准大纲",
        file: "plan_calibrate.md",
        placeholders: &[
            "name",
            "full_plan",
            "written_chapters",
            "state",
            "cast",
            "last_tail",
            "summary",
            "plot",
            "blueprint",
            "written_rows",
            "volumes",
            "boundaries",
            "have_next",
            "future_rows",
            "continuity_plan",
        ],
        default_text: include_str!("prompt_defaults/plan_calibrate.md"),
        note: "对照已写章节校准分卷说明与未写计划行；占位符由程序插入，必须保留。",
    },
    PromptSpec {
        id: "detail_volume",
        name: "细化本卷",
        file: "detail_volume.md",
        placeholders: &[
            "name",
            "vol_idx",
            "full_plan",
            "vol_desc",
            "last_tail",
            "prev_plan",
            "state",
            "cast",
            "summary",
            "plot",
            "blueprint",
            "archive",
            "fixed_rows",
            "existing_rows",
            "free_rows",
            "range_a",
            "range_b",
            "todo_rows",
            "vol_total",
            "written_in_vol",
            "todo_count",
            "vol_beats_max",
            "cont_source",
            "thicken_block",
            "continuity_plan",
        ],
        default_text: include_str!("prompt_defaults/detail_volume.md"),
        note: "把一卷说明细化成章计划（需先拆节拍）；占位符由程序插入，必须保留。",
    },
    PromptSpec {
        id: "detail_volume_confirmed",
        name: "细化本卷（按确认节拍）",
        file: "detail_volume_confirmed.md",
        placeholders: &[
            "name",
            "vol_idx",
            "full_plan",
            "vol_desc",
            "last_tail",
            "prev_plan",
            "state",
            "cast",
            "summary",
            "plot",
            "blueprint",
            "archive",
            "fixed_rows",
            "existing_rows",
            "free_rows",
            "beats",
            "range_a",
            "range_b",
            "todo_rows",
            "thicken_block",
            "continuity_plan",
        ],
        default_text: include_str!("prompt_defaults/detail_volume_confirmed.md"),
        note: "按用户确认过的节拍排章计划；占位符由程序插入，必须保留。",
    },
    PromptSpec {
        id: "write_chapter",
        name: "写下一章",
        file: "write_chapter.md",
        placeholders: &[
            "name",
            "n",
            "setting_card",
            "state",
            "cast",
            "summary",
            "plot",
            "blueprint",
            "archive",
            "facts",
            "retrieval",
            "foreshadow",
            "prev",
            "timeline",
            "end_anchor",
            "outline_hint",
            "cs_block",
            "scene_block",
            "ask_block",
            "note_block",
            "refs",
            "names",
            "skill",
            "words",
            "words_cap",
            "reg_line",
            "rule7",
            "en_line",
        ],
        default_text: include_str!("prompt_defaults/write_chapter.md"),
        note: "写下一章主提示词；记忆卡/计划/摘要等由程序插入，占位符不可改。",
    },
];

pub fn placeholder_desc(name: &str) -> &'static str {
    match name {
        "name" => "书名",
        "blueprint" => "续写蓝图（作者确认的结局/人物成长/后续走向）",
        "state_cards" => "设定卡 + 人物状态 + 前情摘要 + 故事线",
        "last_tail" => "上一章正文结尾（最高优先级事实）",
        "archive" => "已归档的阶段摘要（早期章节回顾）",
        "plan_fmt" => "全书计划与章节计划的输出格式说明",
        "intro" => "续排任务说明（已写到第几章、从第几章往后排）",
        "last_state" => "上一章正文结尾 + 当前人物状态",
        "cast" => "人物关系与称呼表（本节相关人物）",
        "summary" => "前情摘要",
        "plan_sections" => "全书计划 + 最近章节计划段",
        "written_rows" => "已写章节的计划行（事实，不许改）",
        "anchor" => "最近几章计划行（接着这几行往下排）",
        "total_rule" => "总章数、结局、分卷规则与格式说明",
        "full_plan" => "全书计划与章节计划全文",
        "written_chapters" => "最近已写章节摘要（最近 8 章）",
        "state" => "人物当前状态",
        "plot" => "故事线",
        "volumes" => "分卷说明列表",
        "boundaries" => "卷界衔接对照（上一卷最后一行 / 下一卷第一行）",
        "have_next" => "要校准的起始章号",
        "future_rows" => "待校准的未写章节计划行",
        "vol_idx" => "当前卷号",
        "vol_desc" => "这一卷的说明",
        "prev_plan" => "上一卷的章计划行",
        "fixed_rows" => "本卷前后已固定/已排的计划行",
        "existing_rows" => "本卷已有计划行（只加厚，不改原事件/章名/钩子）",
        "free_rows" => "本卷空着待补的章号",
        "range_a" => "本卷待处理起始章号",
        "range_b" => "本卷待处理结束章号",
        "todo_rows" => "本卷还没写、待细化的章号",
        "vol_total" => "本卷总章数",
        "written_in_vol" => "本卷已写章数",
        "todo_count" => "本卷待细化章数",
        "vol_beats_max" => "本卷建议拆出的节拍上限",
        "cont_source" => "本卷开头要接续的依据（上一章正文结尾/计划）",
        "thicken_block" => "已有章加厚时的分镜/事件参考块",
        "continuity_plan" => {
            "连续性统一口径（章节计划版）：持续事实默认延续、可变属性按场景自然变化"
        }
        "beats" => "用户确认过的本卷节拍",
        "n" => "当前要写的章号",
        "setting_card" => "设定卡（世界观与长期设定）",
        "facts" => "已发生事实、物品资源与时间线卡",
        "retrieval" => "跨章检索到的相关原文片段",
        "foreshadow" => "还挂着未回收的伏笔",
        "prev" => "上一章全文（接续与文风依据）",
        "timeline" => "最近章节时间线",
        "end_anchor" => "收尾锚点（本章要落到的结局/钩子）",
        "outline_hint" => "本章计划与分镜要点提示",
        "cs_block" => "大纲常识/事实校对提醒（有问题时才注入）",
        "scene_block" => "本章分场表（逐场写什么、人物情绪变化）",
        "ask_block" => "上一轮写前问答的补充要求",
        "note_block" => "本章附加要求（最高优先级）",
        "refs" => "文笔参考片段（只学用词和句子节奏）",
        "names" => "人名池（新出场人物起名用）",
        "skill" => "写作技能内容（写作技能.md / 远程版）",
        "words" => "本章目标字数",
        "words_cap" => "本章字数硬上限",
        "reg_line" => "内容/平台规范规则行",
        "rule7" => "额外写作规则编号衔接（有文笔参考时追加）",
        "en_line" => "输出语言/格式要求行",
        _ => "程序插入的固定内容",
    }
}

pub fn spec(id: &str) -> Option<&'static PromptSpec> {
    PROMPTS.iter().find(|p| p.id == id)
}

fn remote_file_name(spec: &PromptSpec) -> String {
    spec.file.trim_end_matches(".md").to_string() + "-远程.md"
}

fn prompt_dir(root: &Path) -> PathBuf {
    root.join("提示词")
}

fn is_remote_model() -> bool {
    crate::novel::srv_info(crate::novel::cur_port()).engine == "remote"
}

pub fn ensure_defaults(root: &Path) -> Result<(), String> {
    let dir = prompt_dir(root);
    std::fs::create_dir_all(&dir).map_err(|e| format!("建提示词目录失败：{e}"))?;
    for sp in PROMPTS {
        for name in [sp.file.to_string(), remote_file_name(sp)] {
            let p = dir.join(&name);
            if !p.is_file() {
                std::fs::write(&p, sp.default_text)
                    .map_err(|e| format!("写默认提示词失败 {}：{e}", p.display()))?;
            }
        }
    }
    Ok(())
}

fn placeholder_tokens(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0usize;
    while i + 1 < bytes.len() {
        if bytes[i] == b'{' && bytes[i + 1] == b'{' {
            let start = i + 2;
            let mut j = start;
            while j + 1 < bytes.len() && !(bytes[j] == b'}' && bytes[j + 1] == b'}') {
                j += 1;
            }
            if j + 1 >= bytes.len() {
                return Err("存在未闭合的占位符 {{".to_string());
            }
            let name = text[start..j].trim();
            if name.is_empty()
                || !name
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                return Err(format!("占位符名字不合法：{{{{{}}}}}", name));
            }
            out.push(name.to_string());
            i = j + 2;
        } else if bytes[i] == b'}' && bytes[i + 1] == b'}' {
            return Err("存在多余的 }}".to_string());
        } else {
            i += 1;
        }
    }
    Ok(out)
}

pub fn validate_template(spec: &PromptSpec, text: &str) -> Result<(), String> {
    let toks = placeholder_tokens(text)?;
    let mut missing: Vec<&str> = Vec::new();
    for req in spec.placeholders {
        if !toks.iter().any(|t| t == req) {
            missing.push(req);
        }
    }
    if !missing.is_empty() {
        return Err(format!(
            "缺少必需占位符，无法保存：{}",
            missing
                .iter()
                .map(|x| format!("{{{{{x}}}}}"))
                .collect::<Vec<_>>()
                .join("、")
        ));
    }
    let mut unknown: Vec<String> = Vec::new();
    for t in &toks {
        if !spec.placeholders.iter().any(|p| p == t) && !unknown.contains(t) {
            unknown.push(t.clone());
        }
    }
    if !unknown.is_empty() {
        return Err(format!(
            "存在未定义占位符：{}",
            unknown
                .iter()
                .map(|x| format!("{{{{{x}}}}}"))
                .collect::<Vec<_>>()
                .join("、")
        ));
    }
    Ok(())
}

fn path_checked(root: &Path, path: &str) -> Result<(PathBuf, &'static PromptSpec), String> {
    let p = PathBuf::from(path);
    let dir = prompt_dir(root);
    if p.components().any(|c| matches!(c, Component::ParentDir)) || !p.starts_with(&dir) {
        return Err("只能操作提示词目录下的模板文件".to_string());
    }
    let fname = p.file_name().and_then(|x| x.to_str()).unwrap_or("");
    let sp = PROMPTS
        .iter()
        .find(|sp| sp.file == fname || remote_file_name(sp) == fname)
        .ok_or_else(|| "不是已注册的提示词模板文件".to_string())?;
    Ok((p, sp))
}

pub fn list_files(root: &Path) -> Vec<Value> {
    let _ = ensure_defaults(root);
    let dir = prompt_dir(root);
    let mut out = Vec::new();
    for sp in PROMPTS {
        for (remote, file) in [(false, sp.file.to_string()), (true, remote_file_name(sp))] {
            let p = dir.join(&file);
            let exists = p.is_file();
            let chars = if exists {
                std::fs::read_to_string(&p)
                    .map(|t| t.chars().count())
                    .unwrap_or(0)
            } else {
                0
            };
            out.push(json!({
                "scope": "软件",
                "book": "",
                "model": if remote { "远程模型" } else { "本地模型" },
                "kind": "功能提示词",
                "name": sp.name,
                "id": sp.id,
                "file": file,
                "path": p.display().to_string(),
                "exists": exists,
                "chars": chars,
                "remote": remote,
                "placeholders": sp.placeholders,
                "placeholder_items": sp.placeholders.iter().map(|p| json!({"name": p, "desc": placeholder_desc(p)})).collect::<Vec<_>>(),
                "note": if remote { format!("{} 远程版默认未针对远程模型调试，请自行修改；占位符必须原样保留。", sp.note) } else { format!("{} 占位符必须原样保留。", sp.note) },
            }));
        }
    }
    out
}

pub fn read_file(root: &Path, path: &str) -> Result<String, String> {
    let (p, _) = path_checked(root, path)?;
    if !p.is_file() {
        return Ok(String::new());
    }
    std::fs::read_to_string(&p).map_err(|e| format!("读提示词失败：{e}"))
}

pub fn write_file(root: &Path, path: &str, text: &str) -> Result<String, String> {
    let (p, sp) = path_checked(root, path)?;
    validate_template(sp, text)?;
    if let Some(par) = p.parent() {
        std::fs::create_dir_all(par).map_err(|e| format!("建目录失败：{e}"))?;
    }
    std::fs::write(&p, text).map_err(|e| format!("保存失败：{e}"))?;
    Ok(format!(
        "已保存 {}（{} 字）",
        p.display(),
        text.chars().count()
    ))
}

pub fn render(root: &Path, id: &str, vars: &[(&str, String)]) -> String {
    let sp = match spec(id) {
        Some(s) => s,
        None => return String::new(),
    };
    let file = if is_remote_model() {
        remote_file_name(sp)
    } else {
        sp.file.to_string()
    };
    let p = prompt_dir(root).join(&file);
    let mut text = sp.default_text.to_string();
    if p.is_file() {
        if let Ok(t) = std::fs::read_to_string(&p) {
            if validate_template(sp, &t).is_ok() {
                text = t;
            }
        }
    }
    for name in sp.placeholders {
        let val = vars
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .unwrap_or_default();
        text = text.replace(&format!("{{{{{name}}}}}"), &val);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_validate_placeholders() {
        for sp in PROMPTS {
            if let Err(e) = validate_template(sp, sp.default_text) {
                panic!("{} 默认模板占位符不合格：{e}", sp.id);
            }
        }
    }

    #[test]
    fn every_placeholder_has_description() {
        for sp in PROMPTS {
            for p in sp.placeholders {
                let d = placeholder_desc(p);
                assert_ne!(
                    d, "程序插入的固定内容",
                    "{} 的占位符 {} 缺少含义说明",
                    sp.id, p
                );
            }
        }
    }

    #[test]
    fn missing_or_unknown_placeholder_rejected() {
        let sp = spec("plan_from_blueprint").unwrap();
        let bad = sp.default_text.replace("{{name}}", "某本书");
        assert!(
            validate_template(sp, &bad)
                .unwrap_err()
                .contains("缺少必需占位符")
        );
        let unk = format!("{}{{{{not_a_real_placeholder}}}}", sp.default_text);
        assert!(
            validate_template(sp, &unk)
                .unwrap_err()
                .contains("未定义占位符")
        );
    }

    #[test]
    fn 细化与续排时间规则统一要求推进年龄() {
        for id in ["detail_volume", "detail_volume_confirmed", "plan_extend"] {
            let sp = PROMPTS.iter().find(|x| x.id == id).expect(id);
            assert!(
                sp.default_text.contains("按故事时间推进人物年龄"),
                "{id} 的时间规则没写推进年龄"
            );
            assert!(
                !sp.default_text.contains("沿用续写蓝图时间跨度和人物年龄"),
                "{id} 仍写着只沿用年龄"
            );
        }
        let vol = include_str!("novel/n05/volume.rs");
        assert!(
            vol.contains("并按故事时间推进人物年龄"),
            "细化本卷的代码内兜底时间规则没写推进年龄"
        );
        assert!(
            !vol.contains("沿用续写蓝图时间跨度和人物年龄"),
            "细化本卷的代码内兜底时间规则仍写着只沿用年龄"
        );
    }
}
