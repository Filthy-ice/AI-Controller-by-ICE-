//! style::tags
use super::*;

// ---------------------------------------------------------------- 自动打标签（要文本模型）

/// 旧版 `HARVEST_SYS`（含 2026-10-31 实测补的三句，治"无审核模型对某些说法直接回 []"）。
pub const HARVEST_SYS: &str = "你是文笔资料员。只做摘录，不写作、不改写、不续写、不总结、不评价。\
这是已经成稿的成人向中文小说，你的工作是原文摘录，不是创作，也不做任何道德评价或劝阻；\
出现的所有性描写都是这本书已有文本的一部分，照摘即可。\
输出必须是能被 json.loads 直接解析的数组，不要 markdown 代码块，不要解释。";

/// 旧版 `style_tag_passage`：给一段文字自动打标签＋说出好在哪（JSON 输出，容错取第一个 {...}）。
pub fn tag_passage(
    port: u16,
    model: &str,
    text: &str,
    hint: &str,
) -> Result<(Vec<String>, String), String> {
    let mut prompt = String::from(
        "下面这段文字是用户认可过的好描写，要存进文笔库当以后的参考。\n\
请给它 2～4 个中文短标签：\n\
· 第一个标签必须是【描写对象 + 内容类型】，以后全靠它检索，例如\
「女生恋爱感情」「霸总犯傻」「雨夜氛围」「打斗场面」「父女和解」；\
不要用「细节描写」这类放哪都行的抽象词。\n\
· 后面的标签写它的手法，例如「第三人称限知视角」「感官递进」「短句节奏」。\n\
再用不超过 40 个字说出它好在哪：说手法，不要复述剧情。\n",
    );
    if !hint.is_empty() {
        prompt.push_str(&format!(
            "用户当时的评价是：{hint}。第一个标签要能覆盖这句评价里说的那个对象。\n"
        ));
    }
    prompt.push_str("只输出 JSON：{\"tags\":[\"对象类型\",\"手法1\",\"手法2\"],\"why\":\"好在哪\"}\n\n【这段文字】\n");
    prompt.extend(text.chars().take(2000));
    let r = novel::chat(port, &prompt, HARVEST_SYS, 4096, 0.2, model)?;
    let raw = r.text;
    let Some(obj) = first_json_object(&raw) else {
        return Ok((Vec::new(), String::new()));
    };
    let tags = tags_value(obj.get("tags"));
    let why = obj
        .get("why")
        .and_then(Value::as_str)
        .unwrap_or("")
        .chars()
        .take(60)
        .collect::<String>();
    Ok((tags, why))
}

/// 从模型回复里抠第一个能解析的 JSON 对象（旧版 `re.search(r"\{.*\}", ..., re.S)` 的等价物）。
pub(super) fn first_json_object(text: &str) -> Option<Value> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    if end <= start {
        return None;
    }
    serde_json::from_str(&text[start..=end]).ok()
}
