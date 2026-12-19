//! saobing-cli：命令行侧（与旧版 llama-console.py / style-cli.py / llama-ctx-probe.py 对应的能力）。

use saobing_core::novel::{self, rt};
use saobing_core::paths::Paths;
use saobing_core::{bench, scan, srv, store, style};
use std::collections::HashSet;
use std::io::Read;
use std::path::{Path, PathBuf};

fn arg_val(args: &[String], flag: &str) -> Option<String> {
    args.iter()
        .position(|a| a == flag)
        .and_then(|i| args.get(i + 1))
        .cloned()
}
fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}
fn arg_num<T: std::str::FromStr>(args: &[String], flag: &str) -> Option<T> {
    arg_val(args, flag).and_then(|v| v.parse().ok())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let sub = args.get(1).map(|s| s.as_str()).unwrap_or("");
    let p = Paths::detect();
    match sub {
        "models" => cmd_models(&p, &args),
        "scan" => cmd_scan(&p),
        "services" => {
            let rows = srv::server_status(&p);
            println!(
                "{}",
                serde_json::to_string_pretty(&rows).unwrap_or_default()
            );
        }
        "stop" => {
            let port: u16 = args.get(2).and_then(|s| s.parse().ok()).unwrap_or(0);
            if port == 0 {
                eprintln!("用法: saobing-cli stop <端口>");
                std::process::exit(1);
            }
            let (ok, msg) = srv::stop(&p, port);
            println!("{msg}");
            std::process::exit(if ok { 0 } else { 1 });
        }
        "engines" => cmd_engines(&p),
        "feasible" => cmd_feasible(&p, &args),
        "style" => cmd_style(&p, &args[2..]),
        "ctx-probe" => cmd_ctx_probe(&p, &args[2..]),
        _ => {
            println!("用法: saobing-cli <命令>");
            println!(
                "  models [--quant Q4_K_M] | scan | services | engines | feasible <模型> <ctx> [--engine E] [--cache C]"
            );
            println!(
                "  style status|tags|list [--tag T]|show --id ID|add|praise|harvest|search|block|check|delete ..."
            );
            println!("  ctx-probe --path <模型> [--status <文件>] [--no-restore]");
        }
    }
}

fn cmd_models(p: &Paths, args: &[String]) {
    let items = scan::scan_home(p);
    let (st, note) = store::load_state(&p.state());
    if let Some(n) = note {
        eprintln!("{n}");
    }
    let running: HashSet<u16> = st.servers.values().map(|r| r.port).collect();
    let pref = arg_val(args, "--quant");
    let rows = scan::model_list(&items, &running, pref.as_deref());
    println!(
        "{}",
        serde_json::to_string_pretty(&rows).unwrap_or_default()
    );
}

fn cmd_scan(p: &Paths) {
    let items = scan::scan_home(p);
    for it in &items {
        println!(
            "{}\t{}\t{}\tusable={} intermediate={} basalt={} strata={}",
            it.group, it.file, it.size, it.usable, it.intermediate, it.basalt_pack, it.strata_pack
        );
    }
}

fn cmd_engines(p: &Paths) {
    let home = &p.home;
    let kb = srv::kobold_state_at(home);
    let strata = srv::strata_state_at(home);
    let obj = serde_json::json!({
        "llama_bin": srv::llama_bin_at(home).display().to_string(),
        "llama_bin_qwen4": srv::llama_bin_qwen4_at(home).display().to_string(),
        "basalt_bin": srv::basalt_bin_at(home),
        "kobold": kb,
        "strata": strata,
        "comfy_pid": srv::comfy_pid(home),
        "wallpaper_pids": srv::wallpaper_pids(),
    });
    println!("{}", serde_json::to_string_pretty(&obj).unwrap_or_default());
}

fn cmd_feasible(p: &Paths, args: &[String]) {
    let path = args.get(2).map(PathBuf::from).unwrap_or_default();
    let ctx: u64 = args.get(3).and_then(|s| s.parse().ok()).unwrap_or(8192);
    let engine = arg_val(args, "--engine").unwrap_or_else(|| "llama".into());
    let cache = arg_val(args, "--cache").unwrap_or_else(|| "f16".into());
    let fe = srv::engine_feasible(p, &engine, &path, ctx, &cache, None, 4096);
    println!("{}", serde_json::to_string_pretty(&fe).unwrap_or_default());
}

fn cmd_ctx_probe(p: &Paths, args: &[String]) {
    let model = arg_val(args, "--path").unwrap_or_default();
    if model.is_empty() {
        eprintln!("用法: saobing-cli ctx-probe --path <模型> [--status <文件>] [--no-restore]");
        std::process::exit(1);
    }
    let mut b = bench::Bench::new(p);
    if let Some(st) = arg_val(args, "--status") {
        b.status_path = PathBuf::from(st);
    }
    b.no_restore = has_flag(args, "--no-restore");
    b.allow_foreign = has_flag(args, "--allow-foreign");
    let rep = b.run(Path::new(&model));
    println!("推荐 ctx：{}（最大 {}）", rep.rec.rec, rep.rec.max);
    if !rep.status.error.is_empty() {
        eprintln!("错误：{}", rep.status.error);
    }
    std::process::exit(rep.exit);
}

fn novel_root_of(p: &Paths) -> std::path::PathBuf {
    let (prefs, _) = store::load_prefs(&p.prefs());
    prefs
        .rest
        .get("novel_root")
        .and_then(|v| v.as_str())
        .filter(|s| !s.is_empty() && std::path::Path::new(s).is_dir())
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| p.home.join("小说"))
}

fn set_env_for(p: &Paths, port: u16, model: &str, ctx: u64) {
    rt::set_env(rt::Env {
        home: p.home.clone(),
        novel_root: novel_root_of(p),
        style_root: style::default_root(p),
        logs_dir: p.logs(),
        port,
        model: model.to_string(),
        ctx,
    });
}

fn pick_server(p: &Paths, port_opt: Option<u16>) -> Result<(u16, String, u64), String> {
    let rows = srv::server_status(p);
    if let Some(pt) = port_opt {
        if let Some(r) = rows.iter().find(|r| r.rec.port == pt && r.ready) {
            return Ok((
                r.rec.port,
                if r.rec.file.is_empty() {
                    "local".into()
                } else {
                    r.rec.file.clone()
                },
                r.rec.ctx,
            ));
        }
        return Err(format!(
            "端口 {pt} 上没有就绪的模型服务，先在控制器「模型服务」页运行一个"
        ));
    }
    if let Some(r) = rows
        .iter()
        .find(|r| r.ready && !r.rec.multimodal)
        .or_else(|| rows.iter().find(|r| r.ready))
    {
        return Ok((
            r.rec.port,
            if r.rec.file.is_empty() {
                "local".into()
            } else {
                r.rec.file.clone()
            },
            r.rec.ctx,
        ));
    }
    Err("没有可用的文本模型：先在控制器「模型服务」页运行一个（ctx 建议 16384 以上）".into())
}

fn read_input(args: &[String]) -> Result<(String, String), String> {
    if let Some(f) = arg_val(args, "--file") {
        let path = Path::new(&f);
        if !path.is_file() {
            return Err(format!("找不到文件：{f}"));
        }
        let (txt, _enc, _trunc) = novel::read_text_file(path, 10_000_000)?;
        return Ok((txt, f));
    }
    if let Some(t) = arg_val(args, "--text") {
        if t == "-" {
            let mut buf = String::new();
            std::io::stdin()
                .read_to_string(&mut buf)
                .map_err(|e| e.to_string())?;
            return Ok((buf.trim().to_string(), "标准输入".into()));
        }
        return Ok((t.trim().to_string(), "命令行传入".into()));
    }
    let mut buf = String::new();
    std::io::stdin()
        .read_to_string(&mut buf)
        .map_err(|e| e.to_string())?;
    if buf.trim().is_empty() {
        return Err("要么给 --text（- 表示读标准输入），要么给 --file".into());
    }
    Ok((buf.trim().to_string(), "标准输入".into()))
}

fn cmd_style(p: &Paths, args: &[String]) {
    let root = style::default_root(p);
    let sub = args.first().map(|s| s.as_str()).unwrap_or("");
    let rest = if args.len() > 1 { &args[1..] } else { &[] };
    let code = match sub {
        "status" => style_status(p, &root),
        "tags" => {
            let tags = style::tags_all(&root);
            for (t, n) in &tags {
                println!("{:<24} {} 条", t, n);
            }
            if style::index(&root).is_empty() {
                println!("（库是空的）");
            }
            0
        }
        "list" => {
            let tag = arg_val(rest, "--tag");
            let rows = style::list(&root, tag.as_deref());
            if rows.is_empty() {
                println!(
                    "文笔库是空的（或没有这个标签的条目）。用 praise 存一段，或用 harvest 从一本小说里提取。"
                );
            } else {
                for r in &rows {
                    let tags = r.tags.join(" / ");
                    let why = if r.why.is_empty() {
                        "-".to_string()
                    } else {
                        r.why.chars().take(24).collect()
                    };
                    println!(
                        "{}\t{:<28}\t{} 字\t{}\t{}",
                        r.id,
                        tags.chars().take(28).collect::<String>(),
                        r.chars,
                        why,
                        if r.source.is_empty() { "-" } else { &r.source }
                    );
                }
            }
            0
        }
        "show" => {
            let id = arg_val(rest, "--id").unwrap_or_default();
            match style::get(&root, &id) {
                Some((row, text)) => {
                    println!("编号：{}", row.id);
                    println!("标签：{}", row.tags.join(" / "));
                    println!(
                        "好在哪：{}",
                        if row.why.is_empty() {
                            "未记录"
                        } else {
                            &row.why
                        }
                    );
                    println!(
                        "来源：{}",
                        if row.source.is_empty() {
                            "未记录"
                        } else {
                            &row.source
                        }
                    );
                    println!(
                        "文件：{}",
                        style::entries_dir(&root).join(&row.file).display()
                    );
                    println!("{}", "-".repeat(60));
                    println!("{text}");
                    0
                }
                None => {
                    eprintln!("失败：没有 {id} 这个条目，先跑 list 看看编号");
                    1
                }
            }
        }
        "add" | "praise" => style_add_or_praise(p, &root, sub == "praise", rest),
        "harvest" => style_harvest(p, &root, rest),
        "search" => {
            let query = arg_val(rest, "--query").unwrap_or_default();
            let limit: usize = arg_num(rest, "--limit").unwrap_or(3);
            let (hits, _mode) = style::search(&root, &query, limit);
            if hits.is_empty() {
                println!("没有匹配的条目。库里已有的标签：");
                for (t, n) in style::tags_all(&root).iter().take(20) {
                    println!("  · {t}（{n}）");
                }
            } else {
                for h in &hits {
                    println!(
                        "{}  匹配度 {:.2}  标签：{}",
                        h.row.id,
                        h.score,
                        h.row.tags.join(" / ")
                    );
                    println!(
                        "  好在哪：{}",
                        if h.row.why.is_empty() {
                            "-"
                        } else {
                            &h.row.why
                        }
                    );
                    let txt = style::entry_text(&root, &h.row).replace('\n', " ");
                    println!("  正文：{}", txt.chars().take(180).collect::<String>());
                    println!();
                }
            }
            0
        }
        "block" => {
            let query = arg_val(rest, "--query").unwrap_or_default();
            let limit: usize = arg_num(rest, "--limit").unwrap_or(2);
            let (blk, kept, _mode) = style::prompt_block(&root, &query, limit, 1500);
            if blk.is_empty() || kept.is_empty() {
                println!("（没有匹配的条目，写作时不会注入参考块）");
            } else {
                println!(
                    "命中 {} 条：{}",
                    kept.len(),
                    kept.iter()
                        .map(|r| r.id.as_str())
                        .collect::<Vec<_>>()
                        .join("、")
                );
                println!("{}", "-".repeat(60));
                println!("{blk}");
            }
            0
        }
        "check" => style_check(p, &root, rest),
        "delete" => {
            let id = arg_val(rest, "--id").unwrap_or_default();
            match style::delete(&root, &id) {
                Ok(msg) => {
                    println!("{msg}");
                    0
                }
                Err(e) => {
                    println!("{e}");
                    1
                }
            }
        }
        _ => {
            println!("用法: saobing-cli style <命令>");
            println!("  status | tags | list [--tag T] | show --id ID");
            println!("  add --text/--file --tags \"a,b\" --why W [--source S]");
            println!("  praise --text/--file [--hint H] [--tags ...] [--port P]");
            println!("  harvest --path F --aspect A [--chunk N] [--max N] [--fresh] [--port P]");
            println!("  search --query Q [--limit N] | block --query Q [--limit N]");
            println!("  check --file F [--book 书名] [--lib] [--against 文件] | delete --id ID");
            1
        }
    };
    std::process::exit(code);
}

fn style_status(p: &Paths, root: &Path) -> i32 {
    match pick_server(p, None) {
        Ok((port, model, ctx)) => println!("模型服务：{}（端口 {}，ctx {}）", model, port, ctx),
        Err(_) => println!("模型服务：无（praise / harvest 需要一个在跑的文本模型）"),
    }
    println!("文笔库：{}", root.display());
    let rows = style::index(root);
    println!("条目数：{}", rows.len());
    if !rows.is_empty() {
        println!("标签分布：");
        for (t, n) in style::tags_all(root).into_iter().take(15) {
            println!("  · {:<20} {} 条", t, n);
        }
        let mut src: Vec<(String, usize)> = Vec::new();
        for r in &rows {
            let k = if r.source.contains('第') {
                "文件提取".to_string()
            } else if r.source.is_empty() {
                "未记录".to_string()
            } else {
                r.source.clone()
            };
            match src.iter_mut().find(|(a, _)| *a == k) {
                Some((_, n)) => *n += 1,
                None => src.push((k, 1)),
            }
        }
        src.sort();
        println!(
            "来源：{}",
            src.iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect::<Vec<_>>()
                .join("、")
        );
    }
    let ck = root.join(style::SUB_CKPT);
    if let Ok(rd) = std::fs::read_dir(&ck) {
        let n = rd
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().ends_with(".json"))
            .count();
        if n > 0 {
            println!("未读完的提取任务：{n} 个（再跑一次同样的 harvest 命令会接着读）");
        }
    }
    0
}

fn style_add_or_praise(p: &Paths, root: &Path, praise: bool, args: &[String]) -> i32 {
    let (text, src) = match read_input(args) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("失败：{e}");
            return 1;
        }
    };
    let source = arg_val(args, "--source").unwrap_or(src);
    let mut tags_str = arg_val(args, "--tags");
    let mut why = arg_val(args, "--why").unwrap_or_default();
    if praise {
        let port_opt: Option<u16> = arg_num(args, "--port");
        let (port, model, ctx) = match pick_server(p, port_opt) {
            Ok(x) => x,
            Err(e) => {
                eprintln!("失败：{e}");
                return 1;
            }
        };
        set_env_for(p, port, &model, ctx);
        if style::norm(&text).chars().count() < 30 {
            eprintln!("失败：这段太短（不足 30 字），没什么可参考的");
            return 1;
        }
        if tags_str.is_none() {
            println!("[ 20%] 正在让模型看这段好在哪、该打什么标签…");
            let hint = arg_val(args, "--hint").unwrap_or_default();
            match style::tag_passage(port, &model, &text, &hint) {
                Ok((ts, w)) if !ts.is_empty() => {
                    println!("自动标签：{}", ts.join(" / "));
                    println!(
                        "好在哪：{}",
                        if w.is_empty() {
                            "（模型没说）"
                        } else {
                            &w
                        }
                    );
                    tags_str = Some(ts.join(","));
                    if !w.is_empty() {
                        why = w;
                    }
                }
                _ => {
                    eprintln!(
                        "失败：模型没给出标签。可以用 --tags 自己指定，例如 --tags \"霸总犯傻,反差萌\""
                    );
                    return 1;
                }
            }
        }
        if let Some(hint) = arg_val(args, "--hint") {
            if arg_val(args, "--why").is_none() {
                let prefix = if why.is_empty() {
                    String::new()
                } else {
                    format!("{why}；")
                };
                why = format!("{prefix}用户评价：{hint}")
                    .chars()
                    .take(80)
                    .collect();
            }
        }
    }
    let tags = style::split_tags(&[tags_str.unwrap_or_default()]);
    if tags.is_empty() {
        eprintln!("失败：没有标签（用 --tags \"标签1,标签2\"）");
        return 1;
    }
    let opts = style::AddOpts {
        why,
        source,
        vec: true,
        ..Default::default()
    };
    match style::add_ex(root, &text, &tags, &opts) {
        Ok(id) => {
            if let Some((row, _)) = style::get(root, &id) {
                if praise {
                    println!("已存进文笔库：{}（{} 字）", id, row.chars);
                    println!(
                        "文件：{}",
                        style::entries_dir(root).join(&row.file).display()
                    );
                    println!("以后写到同类内容会自动把它当技法参考注进提示词，并且做查重。");
                } else {
                    println!(
                        "已存为 {}：标签 {}｜{} 字",
                        id,
                        row.tags.join(" / "),
                        row.chars
                    );
                }
            } else {
                println!("已存为 {id}");
            }
            0
        }
        Err(e) => {
            eprintln!("失败：{e}");
            1
        }
    }
}

fn style_harvest(p: &Paths, root: &Path, args: &[String]) -> i32 {
    let path_s = arg_val(args, "--path").unwrap_or_default();
    let aspect = arg_val(args, "--aspect").unwrap_or_default();
    if path_s.is_empty() || aspect.is_empty() {
        eprintln!("失败：要 --path <txt> 和 --aspect <想要的描写类型>");
        return 1;
    }
    let path = PathBuf::from(&path_s);
    if !path.is_file() {
        eprintln!("失败：找不到文件：{path_s}");
        return 1;
    }
    let port_opt: Option<u16> = arg_num(args, "--port");
    let (port, model, ctx) = match pick_server(p, port_opt) {
        Ok(x) => x,
        Err(e) => {
            eprintln!("失败：{e}");
            return 1;
        }
    };
    set_env_for(p, port, &model, ctx);
    let size = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
    let chunk = arg_num::<usize>(args, "--chunk").unwrap_or(0);
    let maxe = arg_num::<usize>(args, "--max").unwrap_or(60);
    let resume = !has_flag(args, "--fresh");
    println!("文件：{}（{:.1} MB）", path_s, size as f64 / 1048576.0);
    println!("要提取的描写类型：{aspect}");
    println!(
        "模型：{}（端口 {}，ctx {}）→ 每块约 {} 字",
        model,
        port,
        ctx,
        if chunk > 0 {
            chunk
        } else {
            style::chunk_chars(ctx)
        }
    );
    let mut prog = |stage: &str, frac: f64| println!("[{:3}%] {}", (frac * 100.0) as i64, stage);
    let stop = || false;
    let opts = style::HarvestOpts {
        aspect: &aspect,
        chunk_chars: chunk,
        max_entries: maxe,
        resume,
        vec: true,
    };
    let rep = style::harvest(root, &path, &opts, port, &model, ctx, &mut prog, &stop);
    println!("{}", rep.message);
    let ok = rep.outcome != style::HarvestOutcome::Failed;
    if ok {
        let t = style::split_tags(&[aspect.clone()]);
        if let Some(first) = t.first() {
            println!("看看摘到了什么：saobing-cli style list --tag {first}");
        }
    }
    if ok { 0 } else { 1 }
}

fn style_check(p: &Paths, root: &Path, args: &[String]) -> i32 {
    let file = arg_val(args, "--file").unwrap_or_default();
    let path = Path::new(&file);
    if !path.is_file() {
        eprintln!("失败：找不到文件：{file}");
        return 1;
    }
    let new = match novel::read_text_file(path, 10_000_000) {
        Ok((t, _, _)) => t,
        Err(e) => {
            eprintln!("失败：{e}");
            return 1;
        }
    };
    let mut olds: Vec<String> = Vec::new();
    let mut label: Vec<String> = Vec::new();
    if let Some(book) = arg_val(args, "--book") {
        let chs = style::book_texts(&novel_root_of(p), &book);
        label.push(format!("《{book}》{} 章", chs.len()));
        olds.extend(chs);
    }
    if has_flag(args, "--lib") {
        let texts = style::lib_texts(root);
        label.push(format!("文笔库 {} 条", texts.len()));
        olds.extend(texts);
    }
    if let Some(against) = arg_val(args, "--against") {
        let ap = Path::new(&against);
        if !ap.is_file() {
            eprintln!("失败：找不到对照文件：{against}");
            return 1;
        }
        if let Ok((t, _, _)) = novel::read_text_file(ap, 10_000_000) {
            olds.push(t);
            label.push(
                ap.file_name()
                    .map(|x| x.to_string_lossy().into_owned())
                    .unwrap_or_else(|| against.clone()),
            );
        }
    }
    if olds.is_empty() {
        eprintln!("失败：要跟什么比？至少给一个：--book 书名 / --lib / --against 文件");
        return 1;
    }
    let (chars, ov, frags, over) = style::check(&new, &olds);
    println!("新文字：{chars} 字");
    println!("对照：{}", label.join("、"));
    println!(
        "重复率：{:.3}%（阈值 {:.1}%，12 字滑窗）→ {}",
        ov * 100.0,
        style::MAX_OVERLAP * 100.0,
        if over {
            "超过阈值，该改"
        } else {
            "在正常范围内"
        }
    );
    for (i, f) in frags.iter().enumerate() {
        let s = f.replace('\n', " ");
        println!(
            "  雷同 {}：{}",
            i + 1,
            s.chars().take(120).collect::<String>()
        );
    }
    if over { 2 } else { 0 }
}
