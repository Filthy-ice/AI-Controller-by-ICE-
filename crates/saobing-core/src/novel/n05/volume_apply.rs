//! n05::volume_apply
use super::*;

/// 旧版 `novel_detail_volume_apply`：应用细化结果：只写这一卷还没写的章的行；可选替换卷说明正文；先整份 大纲.md 留底。

pub fn novel_detail_volume_apply(name: &str, data: Option<&Value>) -> (usize, String) {
    let empty = json!({});
    let data_v: &Value = data.unwrap_or(&empty);
    let mut rows: Vec<Value> = arr_values(&data_v["rows"]);
    if rows.is_empty() {
        return (0, "没有要写的计划行".to_string());
    }
    let d = _novel_dir(name);
    let nos: Vec<i64> = novel_chapters(name)
        .iter()
        .filter_map(|c| novel_chapter_no(c).map(|x| x as i64))
        .collect();
    let have = nos.iter().copied().max().unwrap_or(0);
    rows.retain(|x| v_i64(&x["no"]) > have);
    if rows.is_empty() {
        return (0, "这些章都已经写完了，正文不动，计划也不改".to_string());
    }
    let bak_dir = d.join("回收站").join("修改前").join("记忆卡");
    let _ = std::fs::create_dir_all(&bak_dir);
    let ts = stamp_short();
    let _ = _write(
        &bak_dir.join(format!("大纲.{}.md", ts)),
        &format!("{}\n", novel_outline_read(name)),
    );
    let mut vhit = 0usize;
    if !data_v.get("vol_new").map(|v| v.is_null()).unwrap_or(true) {
        let txt = novel_outline_read(name);
        let vols = _plan_volume_lines(&txt);
        let idx_v = &data_v["vol_idx"];
        let idx_ok = if idx_v.is_i64() || idx_v.is_u64() {
            let idx = v_i64(idx_v);
            if idx >= 0 && (idx as usize) < vols.len() {
                Some(idx as usize)
            } else {
                None
            }
        } else {
            None
        };
        if let Some(idx) = idx_ok {
            let (head, _old) = _plan_volume_split(&vols[idx]);
            let new_txt = format!("{}{}", head, v_str(&data_v["vol_new"]));
            if let Some(t2) = _plan_volume_replace(&txt, idx as i64, &new_txt) {
                if let Err(e) = novel_outline_write(name, &t2) {
                    return (0, format!("细化本卷写回大纲失败：{e}"));
                }
                vhit = 1;
            }
        }
    }
    let mut lines_map: BTreeMap<i64, String> = BTreeMap::new();
    for x in &rows {
        lines_map.insert(v_i64(&x["no"]), v_str(&x["line"]).to_string());
    }
    let hits = novel_plan_set_lines(name, &lines_map);
    let vol_shown = v_i64(&data_v["vol_idx"]) + 1;
    act_log(
        "小说工坊",
        &format!(
            "《{}》细化第 {} 卷：写 {} 章计划{}",
            name,
            vol_shown,
            hits,
            if vhit != 0 { "，补厚卷说明" } else { "" }
        ),
    );
    (
        hits,
        format!(
            "细化本卷：{} 章计划已写入{}（原大纲留底在 回收站/修改前/记忆卡/）",
            hits,
            if vhit != 0 {
                "，卷说明已补厚"
            } else {
                ""
            }
        ),
    )
}

pub(super) fn arr_values(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}
