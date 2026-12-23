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
fn guarded_cast_step<F>(label: &str, f: F) -> (bool, String)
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
/// ScanClean＝段2（扫建/清洗人物表，跑完停关系闸）；ModelChain＝段3（七模型步＋入库＋收尾）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CastPhase {
    All,
    ScanClean,
    ModelChain,
}

/// 分段导入的暂停语义：结果消息以此前缀开头＝任务正常结束、等人改表后点 ▶ 续跑；
/// 前缀后是停住的闸名（gate_cast＝人物闸／gate_relations＝关系闸）。
pub const IMPORT_PAUSE_PREFIX: &str = "PAUSED:";

/// 闸名 → 进度区文案（core 与界面共用，别处不再抄一份）。
pub fn import_gate_label(stage: &str) -> &'static str {
    match stage {
        "gate_cast" => "已暂停：请修改人物表/人物状态卡，改完点 ▶ 继续",
        "gate_relations" => "已暂停：请修改关系表，改完点 ▶ 继续",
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

/// 写断点 `{stage,name,src_path,gates,no_cache,saved_at}`：no_cache 只作段2 空表清理的判据
/// （段1 勾了「忽略缓存」＝旧表已挪进历史）；段3 一律视同 false——续跑轮绝不再挪用户改过的表。
fn write_import_gate(name: &str, stage: &str, src_path: &str, no_cache: bool) {
    let v = json!({
        "stage": stage,
        "name": name,
        "src_path": src_path,
        "gates": true,
        "no_cache": no_cache,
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
    progress: &mut dyn FnMut(&str, f64),
) -> String {
    write_import_gate(name, stage, src_path, no_cache);
    progress(import_gate_label(stage), 0.62);
    format!("{IMPORT_PAUSE_PREFIX}{stage}")
}

/// 在 `_with_cast_in_import` 之前拦人物闸：没勾选分段＝放行（返回 None，走整本一口气）。
fn cast_gate_or_pause(
    gates: bool,
    name: &str,
    path: &str,
    no_cache: bool,
    progress: &mut dyn FnMut(&str, f64),
) -> Option<(bool, String)> {
    gates.then(|| {
        (
            true,
            pause_at_gate(name, "gate_cast", path, no_cache, progress),
        )
    })
}

/// 段2 完成后的关系闸由 `pause_at_gate` 落闸；扫描失败/取消不落闸（断点留人物闸可重试）。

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
        )
    }));
    match res {
        Ok(s) => s,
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
) -> String {
    if cur_port() == 0 {
        // 段2 没服务可扫：直接落关系闸（服务起来后点 ▶ 续段3）；段3/整本维持原早退。
        if phase == CastPhase::ScanClean {
            return pause_at_gate(name, "gate_relations", path, false, progress);
        }
        return msg;
    }
    // 工坊这本书的人物表存在书目录里；拿不到书目录就没表可建（不回落到文笔库那份）。
    // 用**不迁移**入口：导入自己会扫建表，绝不能把文笔库旧表（可能带错年龄）复制进来。
    let Some((store, anchor)) = novel_cast_store_local(name) else {
        if phase == CastPhase::ScanClean {
            return pause_at_gate(name, "gate_relations", path, false, progress);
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
            "沿用已有（{} 人 / {} 条关系），没再整本扫，继续补档案和多轮完善",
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
            // 段2 到这就够了：机械清洗已落盘，模型核对留给关系闸之后。
            act_log(
                "小说工坊",
                &format!("《{name}》导入分段：人物表沿用并机械清洗完成，停在关系闸"),
            );
            return pause_at_gate(name, "gate_relations", path, false, progress);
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
            progress("人物关系表：正在按完整人物表复核现有关系…", 0.83);
            let (_, qmsg) = guarded_cast_step("按原文证据复核现有关系", || {
                crate::cast::novel_cast_audit_relations(
                    &novel_root(),
                    &store,
                    name,
                    pt,
                    &cur_model(),
                )
            });
            if !qmsg.is_empty() {
                notes.push(qmsg);
            }
            progress("人物关系表：正在按完整人物表补缺失关系…", 0.84);
            let (_, fmsg) = guarded_cast_step("按原文补缺失关系", || {
                crate::cast::novel_cast_fill_relations(
                    &novel_root(),
                    &store,
                    name,
                    pt,
                    &cur_model(),
                )
            });
            if !fmsg.is_empty() {
                notes.push(fmsg);
            }
            progress("人物关系表：正在多轮完善关系和称呼（2 轮）…", 0.86);
            let mut rprog = |st: &str, pc: f64| progress(st, 0.86 + 0.09 * pc.clamp(0.0, 1.0));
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
            progress("人物关系表：正在核对关系里的称呼…", 0.96);
            let (_, amsg) = guarded_cast_step("核对关系里的称呼", || {
                crate::cast::novel_cast_fill_calls(&novel_root(), &store, name, pt, &cur_model())
            });
            if !amsg.is_empty() {
                notes.push(amsg);
            }
            progress("人物关系表：正在自动补全空称呼…", 0.97);
            let mut iprog = |st: &str, pc: f64| progress(st, 0.97 + 0.025 * pc.clamp(0.0, 1.0));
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
            // 段2 收口：扫描＋机械清洗完成，落关系闸等人改表；模型链留给段3。
            act_log(
                "小说工坊",
                &format!("《{name}》导入分段：人物关系表扫描与机械清洗完成，停在关系闸（{cmsg}）"),
            );
            return pause_at_gate(name, "gate_relations", path, false, progress);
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
            progress("人物关系表：正在按完整人物表复核现有关系…", 0.675);
            let (_, qmsg) = guarded_cast_step("按原文证据复核现有关系", || {
                crate::cast::novel_cast_audit_relations(
                    &novel_root(),
                    &store,
                    name,
                    pt,
                    &cur_model(),
                )
            });
            if !qmsg.is_empty() {
                cmsg = format!("{}；{}", cmsg, qmsg);
            }
            progress("人物关系表：正在按完整人物表补缺失关系…", 0.68);
            let (_, fmsg) = guarded_cast_step("按原文补缺失关系", || {
                crate::cast::novel_cast_fill_relations(
                    &novel_root(),
                    &store,
                    name,
                    pt,
                    &cur_model(),
                )
            });
            if !fmsg.is_empty() {
                cmsg = format!("{}；{}", cmsg, fmsg);
            }
            progress("人物关系表：正在多轮完善关系和称呼（2 轮）…", 0.71);
            let mut rprog = |st: &str, pc: f64| progress(st, 0.71 + 0.22 * pc.clamp(0.0, 1.0));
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
                cmsg = format!("{}；{}", cmsg, rnmsg);
            }
            progress("人物关系表：正在核对关系里的称呼…", 0.94);
            let (_, amsg) = guarded_cast_step("核对关系里的称呼", || {
                crate::cast::novel_cast_fill_calls(&novel_root(), &store, name, pt, &cur_model())
            });
            if !amsg.is_empty() {
                cmsg = format!("{}；{}", cmsg, amsg);
            }
            progress("人物关系表：正在自动补全空称呼…", 0.945);
            let mut iprog = |st: &str, pc: f64| progress(st, 0.945 + 0.035 * pc.clamp(0.0, 1.0));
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
                cmsg = format!("{}；{}", cmsg, imsg);
            }
            progress("人物关系表：正在入库…", 0.985);
        }
        // 导入收口打年龄锚：全表按当前故事日补锚点＋写 age_now（elapsed=0 时不改锚点原值，纯机械不碰模型）。
        let (age_notes, card_notes) =
            crate::cast::cast_age_sync_book(&novel_root(), &store, name, 0, None);
        if !age_notes.is_empty() || !card_notes.is_empty() {
            let mut seg: Vec<String> = Vec::new();
            if !age_notes.is_empty() {
                seg.push(format!(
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
                seg.push(format!(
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
            cmsg = format!("{}；年龄锚点：{}", cmsg, seg.join("；"));
        }
        act_log(
            "小说工坊",
            &format!("《{}》导入后建人物关系表：{}", name, cmsg),
        );
        return _timeline_import_tail(
            name,
            format!("{}\n人物关系表：{}", msg, cmsg),
            progress,
            stop,
        );
    }
    act_log(
        "小说工坊",
        &format!("《{}》导入后建人物关系表失败：{}", name, cmsg),
    );
    if phase == CastPhase::ScanClean {
        // 段2 扫描失败/被取消：不落关系闸，断点仍停在人物闸，▶ 可重试段2。
        return format!("{msg}\n⚠ 人物关系表没建成（{cmsg}）；断点仍停在人物闸，可点 ▶ 重试这一段");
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
        if let Some(ret) = cast_gate_or_pause(gates, &name, path, no_cache, progress) {
            return ret;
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
        let (ok, msg) =
            _novel_import_memory(&name, &parts, progress, "", cont, author_idea, blueprint_cb);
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
            let (_sb_ok, m) = novel_storyboard_decompose_book(&name, &mut adapt3, stop, true, None);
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
        if let Some(ret) = cast_gate_or_pause(gates, &name, path, no_cache, progress) {
            return ret;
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
    let (ok, msg) = novel_model_reread(
        &name,
        progress,
        stop,
        Some(&parts),
        Some(&titles),
        cont,
        author_idea,
        blueprint_cb,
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
    if let Some(ret) = cast_gate_or_pause(gates, &name, path, no_cache, progress) {
        return ret;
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
    );
    crate::novel::novel_import_temp_cleanup(&name);
    let _ = std::fs::remove_file(d.join(".导入中"));
    (true, out_msg)
}

/// QCK-293 分段导入续跑：读 `<书目录>/.导入进度.json` 按停住的闸续下一段。
/// stage=gate_cast → 段2（扫描＋机械清洗，停关系闸）；stage=gate_relations → 段3（模型链＋入库＋收口）。
/// 段3 从盘上重新 load 人物表——暂停期间用户手改必须以盘上为准；续跑轮 no_cache 视同已消费
/// （段1 已把旧表挪进历史，段3 绝不再挪）。取消/失败不清断点：下次 ▶ 从同一闸再续。
/// 不走「拒绝重导」守卫：那是整本导入入口的事，续跑不碰章节。
pub fn novel_import_resume(
    name: &str,
    progress: &mut dyn FnMut(&str, f64),
    stop: &dyn Fn() -> bool,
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
    let msg0 = format!("《{name}》分段导入续跑：");
    match stage.as_str() {
        "gate_cast" => {
            let out = _with_cast_in_import_guarded(
                name,
                &src,
                msg0,
                progress,
                stop,
                &genre,
                no_cache_rec,
                CastPhase::ScanClean,
            );
            if import_paused_stage(&out).is_some() {
                return (true, out);
            }
            (false, out)
        }
        "gate_relations" => {
            let out = _with_cast_in_import_guarded(
                name,
                &src,
                msg0,
                progress,
                stop,
                &genre,
                false,
                CastPhase::ModelChain,
            );
            let _ = std::fs::remove_file(&fp);
            let _ = std::fs::remove_file(d.join(".导入中"));
            crate::novel::novel_import_temp_cleanup(name);
            (true, out)
        }
        other => (
            false,
            format!("《{name}》暂停记录里的阶段不认识（{other}）；重新整本导入即可覆盖断点"),
        ),
    }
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

    // ---------------------------------------------------------------- QCK-293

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

    /// 勾选「分段导入」的整本入口（memory=false 走无服务出口分支，人物闸在三个出口都拦）。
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
        novel_import_resume(name, &mut prog, &stop)
    }

    fn gate_json(name: &str) -> Value {
        let t = std::fs::read_to_string(import_gate_file(name)).unwrap_or_default();
        serde_json::from_str(&t).unwrap_or_else(|_| json!({}))
    }

    /// 段1 跑完（切章已落盘）勾了分段＝停人物闸：断点写盘、.导入中 保留、返回暂停语义。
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
        assert!(d.join(".导入中").is_file(), "暂停时 .导入中 必须保留");
        assert!(
            std::fs::read_dir(d.join("章节"))
                .map(|it| it.count())
                .unwrap_or(0)
                > 0,
            "段1 的切章应已落盘"
        );
    }

    /// 人物闸点 ▶：段2 跑完（无服务＝机械退化）停关系闸，断点改写不清除。
    #[test]
    fn 分段导入人物闸续跑停在关系闸() {
        let (nr, _src) = pause_at_cast_gate("测试书贰", "gate-relations");
        let (ok, msg) = resume_gate("测试书贰");
        assert!(ok, "段2 停闸也算正常结束：{msg}");
        assert_eq!(msg, format!("{IMPORT_PAUSE_PREFIX}gate_relations"));
        assert_eq!(gate_json("测试书贰")["stage"], "gate_relations");
        assert!(
            nr.join("测试书贰/.导入中").is_file(),
            "关系闸时 .导入中 仍在"
        );
    }

    /// 关系闸再点 ▶：段3 收口，断点与 .导入中 一起删掉。
    #[test]
    fn 分段导入关系闸续跑完成清断点与导入中() {
        let (nr, _src) = pause_at_cast_gate("测试书叁", "gate-finish");
        let (ok, msg) = resume_gate("测试书叁");
        assert!(
            ok && msg == format!("{IMPORT_PAUSE_PREFIX}gate_relations"),
            "{msg}"
        );
        let (ok2, msg2) = resume_gate("测试书叁");
        assert!(ok2, "段3 收口该报成功：{msg2}");
        assert!(
            !msg2.starts_with(IMPORT_PAUSE_PREFIX),
            "段3 后不该再是暂停：{msg2}"
        );
        assert!(!import_gate_file("测试书叁").exists(), "完成后断点必须删");
        assert!(
            !nr.join("测试书叁/.导入中").exists(),
            "完成后 .导入中 必须删"
        );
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

    /// 暂停期间用户手改盘上人物表（加边＋加别名）：段3 续跑后改动必须原样在表里。
    #[test]
    fn 分段导入暂停期间改盘上人物表段三保留() {
        let (_nr, _src) = pause_at_cast_gate("测试书伍", "gate-edit");
        let (ok, msg) = resume_gate("测试书伍");
        assert!(
            ok && msg == format!("{IMPORT_PAUSE_PREFIX}gate_relations"),
            "{msg}"
        );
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
        let (ok2, msg2) = resume_gate("测试书伍");
        assert!(ok2, "段3 该正常收口：{msg2}");
        let after = crate::cast::load(&store, &anchor).expect("表还在盘上");
        assert_eq!(
            after["edges"].as_array().map(|a| a.len()).unwrap_or(0),
            2,
            "用户手加的边段3 之后必须还在：{after}"
        );
        assert!(
            after["people"][0]["aliases"]
                .as_array()
                .map(|a| a.iter().any(|x| x.as_str() == Some("甲爷")))
                .unwrap_or(false),
            "用户手加的别名同样不许丢：{after}"
        );
    }
}
