//! ctx 实测跑分。逐档口径抄 `~/llama-ctx-probe.py`（括号里是它的行号），不自创：
//! 爬阶梯→每档真发一条请求→过一档写一档档→测前腾显存、测后按原样恢复服务。

use crate::Paths;
use crate::gguf::GgufHeader;
use crate::gpu;
use crate::meta::{self, CtxPoint};
use crate::srv::{self, Engine, StartSpec};
use crate::store::{self, CtxProfile, FailPoint, RestoreTarget};
use serde::{Deserialize, Serialize};
use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// 探活端口（probe:23）。跟正常服务端口分开，恢复时才知道哪个该留。
pub const PROBE_PORT: u16 = 8099;
/// 阶梯（probe:24）。
pub const LADDER: [u64; 12] = [
    2048, 4096, 8192, 16384, 24576, 32768, 49152, 65536, 98304, 131072, 196608, 262144,
];
/// 就绪等待上限（probe:25）。
pub const READY_TIMEOUT: Duration = Duration::from_secs(150);
/// 只读日志尾部，绝不整份读（probe:94）。
const LOG_TAIL: u64 = 65536;

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Status {
    pub path: String,
    pub stage: String,
    pub ctx: u64,
    pub ok: bool,
    pub done: bool,
    pub max: u64,
    pub rec: u64,
    pub error: String,
    #[serde(default)]
    pub ok_points: Vec<CtxPoint>,
    #[serde(default)]
    pub fail: Vec<FailPoint>,
    pub started: u64,
    pub updated: u64,
    pub was_running: Vec<RestoreTarget>,
    pub restored: Vec<serde_json::Value>,
    pub log: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub rec: CtxProfile,
    pub status: Status,
    pub exit: i32,
}

/// 跑分器。`status_path` 每步原子写，界面轮询它就能显示进度。
pub struct Bench<'a> {
    pub paths: &'a Paths,
    pub status_path: PathBuf,
    pub no_restore: bool,
    /// 显存里有别人的进程时默认拒绝实测（测出来的是被挤低的假上限）。
    pub allow_foreign: bool,
}

impl<'a> Bench<'a> {
    pub fn new(paths: &'a Paths) -> Bench<'a> {
        Bench {
            paths,
            status_path: paths.cache().join("ctx-probe.status.json"),
            no_restore: false,
            allow_foreign: false,
        }
    }

    fn say(&self, st: &mut Status, stage: &str, log: &Path) {
        st.stage = stage.to_string();
        st.updated = now();
        let _ = store::write_json(&self.status_path, st);
        let line = format!("{} {}", clock(), stage);
        println!("{line}");
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(log)
        {
            let _ = f.write_all(format!("{line}\n").as_bytes());
        }
    }

    /// 停掉所有被本软件记录的服务腾显存（probe:54-59）。
    fn stop_all(&self) {
        let state = store::load_state(&self.paths.state()).0;
        let ports: Vec<u16> = state.servers.values().map(|s| s.port).collect();
        if ports.is_empty() {
            return;
        }
        for port in &ports {
            let _ = srv::stop(self.paths, *port);
        }
        std::thread::sleep(Duration::from_secs(2));
    }

    /// 只收测试端口，别把恢复回去的正常服务也一起停掉（probe:61-66）。
    fn stop_probe(&self) {
        let state = store::load_state(&self.paths.state()).0;
        if state.servers.contains_key(&PROBE_PORT.to_string()) {
            let _ = srv::stop(self.paths, PROBE_PORT);
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    /// 就绪判据是 `/v1/models` 里 `data` 非空，不是 `/health`（probe:69-79）。
    fn wait_ready(&self, port: u16, cancel: &dyn Fn() -> bool) -> (bool, f64) {
        let t0 = Instant::now();
        while t0.elapsed() < READY_TIMEOUT {
            if cancel() {
                return (false, t0.elapsed().as_secs_f64());
            }
            if let Ok((200, body)) = srv::http_get(port, "/v1/models", 3000) {
                let has = serde_json::from_str::<serde_json::Value>(&body)
                    .ok()
                    .and_then(|v| {
                        v.get("data")
                            .and_then(|d| d.as_array())
                            .map(|a| !a.is_empty())
                    })
                    .unwrap_or(false);
                if has {
                    return (true, t0.elapsed().as_secs_f64());
                }
            }
            std::thread::sleep(Duration::from_secs(1));
        }
        (false, t0.elapsed().as_secs_f64())
    }

    pub fn run(&self, model: &Path) -> Report {
        self.run_with(model, &|| false)
    }

    /// `cancel` 每次轮询问一次：界面点"停止测试"要能中途收手并把服务恢复回去。
    pub fn run_with(&self, model: &Path, cancel: &dyn Fn() -> bool) -> Report {
        let log = self.paths.logs().join("ctx-probe.log");
        let mut st = Status {
            path: model.to_string_lossy().into_owned(),
            stage: "启动".into(),
            started: now(),
            updated: now(),
            log: log.to_string_lossy().into_owned(),
            ..Default::default()
        };
        let stem = model
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();

        if !model.is_file() {
            st.done = true;
            st.error = "文件不存在".into();
            self.say(&mut st, &format!("文件不存在：{}", model.display()), &log);
            return Report {
                rec: blank(&stem, model),
                status: st,
                exit: 1,
            };
        }
        let m = match GgufHeader::parse(model).map(|h| meta::Meta::from_header(&h)) {
            Ok(Some(m)) => m,
            Ok(None) => {
                st.done = true;
                st.error = "不是可识别的 GGUF".into();
                self.say(
                    &mut st,
                    "不是可识别的 GGUF（头里没有 general.architecture）",
                    &log,
                );
                return Report {
                    rec: blank(&stem, model),
                    status: st,
                    exit: 1,
                };
            }
            Err(e) => {
                st.done = true;
                st.error = "不是可识别的 GGUF".into();
                self.say(&mut st, &format!("不是可识别的 GGUF：{e}"), &log);
                return Report {
                    rec: blank(&stem, model),
                    status: st,
                    exit: 1,
                };
            }
        };
        let size = std::fs::metadata(model).map(|f| f.len()).unwrap_or(0);
        let train = m.train_ctx;
        let total_mib = gpu::probe().gpus.first().map(|g| g.total_mib).unwrap_or(0);
        self.say(
            &mut st,
            &format!(
                "准备实测 {stem}（权重 {:.2} GiB，训练 ctx {}）",
                size as f64 / 1024f64.powi(3),
                if train == 0 {
                    "?".to_string()
                } else {
                    train.to_string()
                }
            ),
            &log,
        );

        // 测前腾显存，先记下原样以便恢复（probe:145-154）
        let state = store::load_state(&self.paths.state()).0;
        let prev: Vec<RestoreTarget> = state.servers.values().map(RestoreTarget::from).collect();
        st.was_running = prev.clone();
        if !prev.is_empty() {
            let list = prev
                .iter()
                .map(|p| format!(":{}", p.port))
                .collect::<Vec<_>>()
                .join(", ");
            self.say(
                &mut st,
                &format!("先停掉 {} 个正在跑的服务腾显存：{list}", prev.len()),
                &log,
            );
            self.stop_all();
        }

        let mut rec = blank(&stem, model);
        rec.train_ctx = train;
        rec.size_gib = ((size as f64 / 1024f64.powi(3)) * 100.0).round() / 100.0;
        rec.tested = stamp();

        // 阈值 512 MiB：bge-m3 编码器那种常驻的零头（实测 218 MiB）不该挡住跑分，
        // 真正会测歪的是另一个模型服务或 ComfyUI 占的大块。占着的零头照旧在下面的数字里体现。
        // 别人（旧版界面、ComfyUI）还占着显存时，测出来的是被挤低的假上限：
        // 本机实测邻居占 9.5 GiB，3b 的档案从 98304 掉到 32768。宁可拒绝，也不静默记进档案。
        let foreign: Vec<srv::Tenant> = srv::gpu_tenants()
            .into_iter()
            .filter(|t| t.pid != std::process::id() && t.mib >= 512)
            .collect();
        if !foreign.is_empty() && !self.allow_foreign {
            let list = foreign
                .iter()
                .map(|t| format!("{} MiB（pid {} {}）", t.mib, t.pid, t.name))
                .collect::<Vec<_>>()
                .join("、");
            rec.note = format!(
                "显存里还有别人的进程：{list}。先停掉再测，否则上限偏低；确认要照测就加 --allow-foreign。"
            );
            st.done = true;
            st.error = "显存被占用".into();
            self.say(&mut st, &rec.note, &log);
            // 拒测不写档案：这是当时的机器状态，不是这个模型的属性，写进去会盖掉上一次的真实测。
            self.restore(&prev, &mut st, &log, cancel);
            self.stop_probe();
            return Report {
                rec,
                status: st,
                exit: 5,
            };
        }

        // 探不到显卡（nvidia-smi 缺失/驱动异常）时不能把 0 当总显存，更不能用 0 覆盖旧档案
        if total_mib == 0 {
            rec.note = "探不到显卡，未测".into();
            st.done = true;
            st.error = rec.note.clone();
            self.say(&mut st, &rec.note, &log);
            self.restore(&prev, &mut st, &log, cancel);
            self.stop_probe();
            return Report {
                rec,
                status: st,
                exit: 4,
            };
        }

        // 权重 + 固定开销就已超总显存：一档都不用试（probe:160-166）
        if size / (1024 * 1024) + meta::OVERHEAD_BYTES / (1024 * 1024) > total_mib {
            rec.note = format!(
                "权重 {:.1} GiB + 计算开销 1.3 GiB 已超过 {:.1} GiB 总显存，任何 ctx 都跑不起来",
                size as f64 / 1024f64.powi(3),
                total_mib as f64 / 1024.0
            );
            st.done = true;
            st.error = "装不下".into();
            self.say(&mut st, &rec.note, &log);
            let _ = store::profile_set(&self.paths.ctx_profiles(), &stem, &rec);
            self.restore(&prev, &mut st, &log, cancel);
            self.stop_probe();
            return Report {
                rec,
                status: st,
                exit: 2,
            };
        }

        let ladder: Vec<u64> = LADDER
            .iter()
            .copied()
            .filter(|c| train == 0 || *c <= train)
            .collect();
        let mut cancelled = false;
        for (i, ctx) in ladder.iter().enumerate() {
            self.stop_all();
            let free = gpu::probe().gpus.first().map(|g| g.free_mib()).unwrap_or(0);
            let pr = meta::predict(size, &m, *ctx);
            // 去掉 1.6 GiB 安全余量去逼近真实上限，否则测出来的是保守值不是极限（probe:173-178）
            if pr.total > free * 1024 * 1024 + reserve_bytes() {
                rec.note = format!(
                    "ctx {ctx} 预估 {:.1} GiB 超过可用 {:.1} GiB，停止上探",
                    pr.total as f64 / 1024f64.powi(3),
                    free as f64 / 1024.0
                );
                st.ctx = *ctx;
                self.say(&mut st, &rec.note, &log);
                break;
            }
            st.ctx = *ctx;
            let spent = now().saturating_sub(st.started);
            self.say(
                &mut st,
                &format!(
                    "第 {}/{} 档：ctx {ctx} 启动中（已用 {spent} 秒）",
                    i + 1,
                    ladder.len()
                ),
                &log,
            );
            let mut spec = StartSpec::new(model.to_path_buf(), PROBE_PORT, *ctx, srv::NGL_ALL);
            spec.cache = Some("f16".into());
            spec.engine = Some(Engine::Llama.key().into());
            spec.alias = stem.clone();
            spec.force = true;
            // force=true：正常启动的显存闸门留给界面，跑分就是要逼近真实上限（probe:181）
            let started = match srv::start(self.paths, &spec) {
                Ok(s) => s,
                Err(e) => {
                    let f = FailPoint {
                        ctx: *ctx,
                        why: e.clone(),
                    };
                    rec.fail.push(f.clone());
                    st.fail.push(f);
                    self.say(&mut st, &format!("ctx {ctx} 启动被拒：{e}"), &log);
                    break;
                }
            };
            let (ready, secs) = self.wait_ready(PROBE_PORT, cancel);
            if !ready && cancel() {
                cancelled = true;
                rec.note = "已取消实测（未写档案）".into();
                self.say(&mut st, &rec.note, &log);
                self.stop_all();
                break;
            }
            if !ready {
                // 「起不来」有两种：装不下 / 这个 GGUF 这台服务读不了——
                // 一律报成"超出显存"会让人去删显存，其实该换的是文件或 llama.cpp 版本。
                let err = load_error(&self.log_of_probe());
                let why = if err.is_empty() {
                    format!("超出显存（{secs:.0} 秒内未就绪）")
                } else {
                    format!("模型加载失败：{err}")
                };
                let f = FailPoint {
                    ctx: *ctx,
                    why: why.clone(),
                };
                rec.fail.push(f.clone());
                st.fail.push(f);
                self.say(
                    &mut st,
                    &format!("ctx {ctx} 未就绪（{secs:.0} 秒）→ {why}"),
                    &log,
                );
                self.stop_all();
                break;
            }
            let vram = srv::process_vram_mib(started.record.pid);
            self.say(
                &mut st,
                &format!("ctx {ctx} 已就绪（{secs:.0} 秒，{vram} MiB），试发一条请求"),
                &log,
            );
            match ask(PROBE_PORT, &stem) {
                Ok(out) => {
                    let left = gpu::probe().gpus.first().map(|g| g.free_mib()).unwrap_or(0);
                    rec.ok.push(CtxPoint {
                        ctx: *ctx,
                        vram_mib: vram,
                        load_s: (secs * 10.0).round() / 10.0,
                        free_after_mib: left,
                        out: out.chars().take(24).collect(),
                        cache: Some("f16".into()),
                    });
                    st.ok_points.push(rec.ok.last().unwrap().clone());
                    rec.max = rec.max.max(*ctx);
                    st.max = *ctx;
                    self.say(&mut st, &format!("ctx {ctx} 通过：显存 {vram} MiB，加载 {secs:.1} 秒，剩余 {left} MiB，出字 {:?}", rec.ok.last().map(|o| o.out.clone()).unwrap_or_default()), &log);
                    // 取消时不再写盘覆盖旧档案
                    if cancel() {
                        cancelled = true;
                        rec.note = "已取消实测（未写档案）".into();
                        self.say(&mut st, &rec.note, &log);
                        self.stop_all();
                        break;
                    }
                    // 过一档写一档：中途崩了前面的结果还在（probe:212）
                    let _ = store::profile_set(&self.paths.ctx_profiles(), &stem, &rec);
                    if left < 1024 {
                        rec.note =
                            format!("ctx {ctx} 时剩余显存不足 1 GiB（ComfyUI 还要用），停止上探");
                        self.say(&mut st, &rec.note, &log);
                        break;
                    }
                }
                Err(e) => {
                    let why = format!("推理失败：{e}");
                    let f = FailPoint {
                        ctx: *ctx,
                        why: why.clone(),
                    };
                    rec.fail.push(f.clone());
                    st.fail.push(f);
                    self.say(&mut st, &format!("ctx {ctx} 就绪但{why}"), &log);
                    self.stop_all();
                    break;
                }
            }
        }

        self.stop_all();
        let oks: Vec<u64> = rec.ok.iter().map(|o| o.ctx).collect();
        if oks.is_empty() && !rec.fail.is_empty() && rec.note.is_empty() {
            rec.note = rec.fail.last().map(|f| f.why.clone()).unwrap_or_default();
        }
        // 推荐值：能接创作就要 16384；否则取不超过 16384 的最大实测档（probe:222-224）
        rec.rec = if oks.contains(&16384) {
            16384
        } else if let Some(mx) = oks.iter().copied().filter(|c| *c <= 16384).max() {
            mx
        } else {
            oks.last().copied().unwrap_or(0)
        };
        rec.max = oks.iter().copied().max().unwrap_or(0);
        if rec.rec > 0 {
            rec.rec_vram_mib = rec.ok.iter().find(|o| o.ctx == rec.rec).map(|o| o.vram_mib);
        }
        if !cancelled {
            let _ = store::profile_set(&self.paths.ctx_profiles(), &stem, &rec);
        }
        if cancelled {
            st.ok = false;
            st.done = true;
            st.error = "已取消".into();
        } else {
            st.ok = rec.rec > 0;
        }
        st.max = rec.max;
        st.rec = rec.rec;
        if cancelled {
            self.say(&mut st, &rec.note, &log);
        } else {
            self.say(
                &mut st,
                &format!(
                    "实测完成：最大 ctx {}，推荐 ctx {}",
                    cn(rec.max),
                    cn(rec.rec)
                ),
                &log,
            );
        }
        self.restore(&prev, &mut st, &log, cancel);
        let left = gpu::probe().gpus.first().map(|g| g.free_mib()).unwrap_or(0);
        let residue: Vec<String> = store::load_state(&self.paths.state())
            .0
            .servers
            .keys()
            .cloned()
            .collect();
        st.done = true;
        self.say(
            &mut st,
            &format!(
                "收尾：空闲显存 {left} MiB，残留服务 {}",
                if residue.is_empty() {
                    "无".to_string()
                } else {
                    residue.join(",")
                }
            ),
            &log,
        );
        self.stop_probe();
        let exit = if st.ok { 0 } else { 3 };
        Report {
            rec,
            status: st,
            exit,
        }
    }

    fn log_of_probe(&self) -> PathBuf {
        self.paths.logs().join(format!("srv-{PROBE_PORT}.log"))
    }

    /// 测完把原服务按原样起回去，一个都不漏（probe:112-126）。
    /// `ngl` 为 0 时按旧版一样抬成 99（`int(s.get("ngl") or 99)`）：编码器的档案会被起回显卡，
    /// 这是旧版既有行为，先保持一致，别在这里顺手改。
    fn restore(
        &self,
        prev: &[RestoreTarget],
        st: &mut Status,
        log: &Path,
        cancel: &dyn Fn() -> bool,
    ) {
        if self.no_restore || prev.is_empty() {
            return;
        }
        for t in prev {
            let mut spec = StartSpec::new(
                t.path.clone(),
                t.port,
                t.ctx,
                if t.ngl == 0 {
                    srv::NGL_ALL
                } else {
                    t.ngl as i64
                },
            );
            spec.cache = Some(t.cache.clone());
            spec.engine = Some(Engine::parse(&t.engine).key().into());
            spec.alias = t.alias.clone();
            match srv::start(self.paths, &spec) {
                Ok(_) => {
                    let (ready, _) = self.wait_ready(t.port, cancel);
                    self.say(
                        st,
                        &format!(
                            "恢复测试前在跑的服务 :{} → {}",
                            t.port,
                            if ready {
                                "已就绪"
                            } else {
                                "已启动，但还没就绪"
                            }
                        ),
                        log,
                    );
                    st.restored
                        .push(serde_json::json!({"port": t.port, "ok": true}));
                }
                Err(e) => {
                    self.say(
                        st,
                        &format!("恢复测试前在跑的服务 :{} 失败：{e}", t.port),
                        log,
                    );
                    st.restored
                        .push(serde_json::json!({"port": t.port, "ok": false, "msg": e}));
                }
            }
        }
    }
}

fn blank(stem: &str, model: &Path) -> CtxProfile {
    CtxProfile {
        key: stem.to_string(),
        file: model
            .file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default(),
        train_ctx: 0,
        size_gib: 0.0,
        ok: Vec::new(),
        fail: Vec::new(),
        max: 0,
        rec: 0,
        note: String::new(),
        tested: String::new(),
        rec_vram_mib: None,
    }
}

/// 1.6 GiB 的保守余量，字节（probe:174 用的 `RESERVE_BYTES`）。
fn reserve_bytes() -> u64 {
    srv::RESERVE_BYTES
}

/// 端口活着不等于能出字：真发一条最小请求（probe:82-90）。
pub fn ask(port: u16, model: &str) -> Result<String, String> {
    let body = serde_json::json!({
        "model": model,
        "messages": [{"role": "user", "content": "hi"}],
        "max_tokens": 8,
        "chat_template_kwargs": {"enable_thinking": false},
    });
    let (status, text) = srv::http_post(port, "/v1/chat/completions", &body, 120_000)?;
    if status != 200 {
        return Err(format!("HTTP {status} {}", clip(text.trim(), 120)));
    }
    let v: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| format!("回的 JSON 读不懂：{e} {}", clip(text.trim(), 120)))?;
    Ok(v.get("choices")
        .and_then(|c| c.get(0))
        .and_then(|c| c.get("message"))
        .and_then(|m| m.get("content"))
        .and_then(|c| c.as_str())
        .unwrap_or("")
        .to_string())
}

/// 从测试服务的日志尾巴捞真正的加载错误，只读最后 64 KB（probe:93-109）。
pub fn load_error(log: &Path) -> String {
    let len = match std::fs::metadata(log) {
        Ok(m) => m.len(),
        Err(_) => return String::new(),
    };
    let start = len.saturating_sub(LOG_TAIL);
    let mut f = match std::fs::File::open(log) {
        Ok(f) => f,
        Err(_) => return String::new(),
    };
    if f.seek(SeekFrom::Start(start)).is_err() {
        return String::new();
    }
    let mut bytes = Vec::new();
    if f.read_to_end(&mut bytes).is_err() {
        return String::new();
    }
    let text = String::from_utf8_lossy(&bytes).into_owned();
    for line in text.lines().rev() {
        if line.contains("error loading model")
            || line.contains("unknown model architecture")
            || line.contains("unsupported")
            || line.contains("failed to load model")
        {
            let cut = line.rsplit(" E ").next().unwrap_or(line);
            return clip(cut.trim(), 220);
        }
    }
    String::new()
}

fn clip(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

fn cn(v: u64) -> String {
    if v == 0 {
        "无".to_string()
    } else {
        v.to_string()
    }
}

pub(crate) fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

/// 秒 → civil 日期（Howard Hinnant 的 days_from_civil 逆运算，不拉时区库）。
pub(crate) fn civil(epoch: i64) -> (i64, i64, i64, i64, i64, i64) {
    let secs = epoch.rem_euclid(86400);
    let days = epoch.div_euclid(86400) + 719_468;
    let era = if days >= 0 { days } else { days - 146_096 } / 146_097;
    let doe = days.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mo <= 2 { y + 1 } else { y };
    (y, mo, d, secs / 3600, (secs / 60) % 60, secs % 60)
}

fn stamp() -> String {
    let (y, mo, d, h, mi, s) = civil(now() as i64);
    format!("{y:04}-{mo:02}-{d:02} {h:02}:{mi:02}:{s:02}")
}

fn clock() -> String {
    let (_, _, _, h, mi, s) = civil(now() as i64);
    format!("{h:02}:{mi:02}:{s:02}")
}
