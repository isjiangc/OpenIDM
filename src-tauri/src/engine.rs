//! Real download engine: parallel ranged HTTP downloads, pause/resume, persistence.
//! All network work runs on a dedicated Tokio runtime; Tauri commands only
//! touch the synchronous methods on `DownloadEngine`.

use anyhow::{Result, anyhow, bail};
use chrono::Local;
use futures_util::StreamExt;
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_LENGTH, RANGE};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    fs::OpenOptions,
    io::{Seek, SeekFrom, Write},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tokio_util::sync::CancellationToken;
use url::Url;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskStatus {
    Queued,
    Downloading,
    Paused,
    Completed,
    Failed,
}

#[allow(dead_code)]
impl TaskStatus {
    pub fn label(self) -> &'static str {
        match self {
            TaskStatus::Queued => "等待中",
            TaskStatus::Downloading => "正在下载",
            TaskStatus::Paused => "已暂停",
            TaskStatus::Completed => "已完成",
            TaskStatus::Failed => "失败",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Segment {
    pub start: u64,
    pub end: u64,
    pub done: u64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct DownloadTask {
    pub id: String,
    pub url: String,
    pub name: String,
    pub dir: PathBuf,
    pub total: Option<u64>,
    pub connections: usize,
    pub status: TaskStatus,
    pub segments: Vec<Segment>,
    pub speed: f64,
    pub error: Option<String>,
    pub created_at: i64,
    pub finished_at: Option<i64>,
}

#[allow(dead_code)]
impl DownloadTask {
    pub fn downloaded(&self) -> u64 {
        self.segments.iter().map(|s| s.done).sum()
    }

    pub fn progress(&self) -> f64 {
        match self.total {
            Some(total) if total > 0 => (self.downloaded() as f64 / total as f64).clamp(0.0, 1.0),
            _ => 0.0,
        }
    }

    pub fn final_path(&self) -> PathBuf {
        self.dir.join(&self.name)
    }

    pub fn part_path(&self) -> PathBuf {
        self.dir.join(format!("{}.part", self.name))
    }
}

struct EngineInner {
    tasks: Vec<DownloadTask>,
    tokens: HashMap<String, CancellationToken>,
    /// 当前这一次下载运行的编号，避免暂停后旧任务收尾时覆盖新一轮状态
    runs: HashMap<String, u64>,
    /// 每个连接的最近一次速度及其采样时间，用于汇总总速度并让停滞连接归零
    speeds: HashMap<String, Vec<(f64, Instant)>>,
}

pub struct DownloadEngine {
    state: Arc<Mutex<EngineInner>>,
    runtime: tokio::runtime::Runtime,
    id_seq: AtomicU64,
    run_seq: AtomicU64,
}

impl DownloadEngine {
    pub fn new() -> Self {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(4)
            .thread_name("openidm-downloader")
            .enable_all()
            .build()
            .expect("failed to create download runtime");
        let engine = Self {
            state: Arc::new(Mutex::new(EngineInner {
                tasks: Vec::new(),
                tokens: HashMap::new(),
                runs: HashMap::new(),
                speeds: HashMap::new(),
            })),
            runtime,
            id_seq: AtomicU64::new(0),
            run_seq: AtomicU64::new(0),
        };
        engine.load();
        engine
    }

    fn home_dir() -> PathBuf {
        // Unix uses HOME, Windows normally only defines USERPROFILE
        for key in ["HOME", "USERPROFILE"] {
            if let Ok(value) = std::env::var(key) {
                if !value.is_empty() {
                    return PathBuf::from(value);
                }
            }
        }
        PathBuf::from(".")
    }

    pub fn data_dir() -> PathBuf {
        let path = Self::home_dir().join(".local/share/openidm");
        let _ = std::fs::create_dir_all(&path);
        path
    }

    fn state_file() -> PathBuf {
        Self::data_dir().join("tasks.json")
    }

    fn load(&self) {
        let Ok(text) = std::fs::read_to_string(Self::state_file()) else {
            return;
        };
        let Ok(mut tasks) = serde_json::from_str::<Vec<DownloadTask>>(&text) else {
            return;
        };
        for task in &mut tasks {
            if matches!(task.status, TaskStatus::Downloading | TaskStatus::Queued) {
                task.status = TaskStatus::Paused;
            }
            task.speed = 0.0;
        }
        self.state.lock().unwrap().tasks = tasks;
    }

    fn save(&self) {
        let tasks = self.state.lock().unwrap().tasks.clone();
        if let Ok(text) = serde_json::to_string_pretty(&tasks) {
            let _ = std::fs::write(Self::state_file(), text);
        }
    }

    pub fn default_download_dir() -> PathBuf {
        Self::home_dir().join("Downloads")
    }

    pub fn tasks(&self) -> Vec<DownloadTask> {
        self.state.lock().unwrap().tasks.clone()
    }

    pub fn add_task(&self, url_text: &str, dir: Option<PathBuf>, connections: usize) -> Result<String> {
        let url = Url::parse(url_text.trim())?;
        if !matches!(url.scheme(), "http" | "https") {
            bail!("仅支持 http/https 下载链接");
        }
        let dir = dir.unwrap_or_else(Self::default_download_dir);
        std::fs::create_dir_all(&dir)?;
        let id = format!(
            "{}-{}",
            SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis(),
            self.id_seq.fetch_add(1, Ordering::Relaxed)
        );
        let task = DownloadTask {
            id: id.clone(),
            url: url.to_string(),
            name: filename_from_url(&url),
            dir,
            total: None,
            connections: connections.clamp(1, 16),
            status: TaskStatus::Queued,
            segments: vec![Segment { start: 0, end: u64::MAX, done: 0 }],
            speed: 0.0,
            error: None,
            created_at: Local::now().timestamp(),
            finished_at: None,
        };
        self.state.lock().unwrap().tasks.push(task);
        self.save();
        Ok(id)
    }

    pub fn set_name(&self, id: &str, name: &str) {
        let name = sanitize_filename(name);
        let mut state = self.state.lock().unwrap();
        if let Some(task) = state.tasks.iter_mut().find(|t| t.id == id) {
            let old_part = task.part_path();
            let old_final = task.final_path();
            task.name = name;
            let new_part = task.part_path();
            let new_final = task.final_path();
            if old_part != new_part && old_part.exists() {
                let _ = std::fs::rename(old_part, new_part);
            }
            if old_final != new_final && old_final.exists() {
                let _ = std::fs::rename(old_final, new_final);
            }
        }
        drop(state);
        self.save();
    }

    pub fn start(&self, id: &str) {
        let run_id = self.run_seq.fetch_add(1, Ordering::Relaxed);
        let (task, token) = {
            let mut state = self.state.lock().unwrap();
            if !state.tasks.iter().any(|t| t.id == id) {
                return;
            }
            if state.tasks.iter().any(|t| {
                t.id == id && matches!(t.status, TaskStatus::Downloading | TaskStatus::Completed)
            }) {
                return;
            }
            let token = CancellationToken::new();
            state.tokens.insert(id.to_string(), token.clone());
            state.runs.insert(id.to_string(), run_id);
            state.speeds.remove(id);
            let task = state.tasks.iter_mut().find(|t| t.id == id).unwrap();
            task.status = TaskStatus::Downloading;
            task.error = None;
            task.speed = 0.0;
            (task.clone(), token)
        };
        let state = self.state.clone();
        self.runtime.spawn(async move {
            if let Err(err) = run_download(state, task, token, run_id).await {
                eprintln!("[OpenIDM] download error: {err:#}");
            }
        });
        self.save();
    }

    pub fn pause(&self, id: &str) {
        let mut state = self.state.lock().unwrap();
        if let Some(token) = state.tokens.remove(id) {
            token.cancel();
        }
        state.runs.remove(id);
        state.speeds.remove(id);
        if let Some(task) = state.tasks.iter_mut().find(|t| t.id == id) {
            if matches!(task.status, TaskStatus::Downloading | TaskStatus::Queued) {
                task.status = TaskStatus::Paused;
                task.speed = 0.0;
            }
        }
        drop(state);
        self.save();
    }

    pub fn resume(&self, id: &str) {
        let status = self
            .state
            .lock()
            .unwrap()
            .tasks
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.status);
        if matches!(status, Some(TaskStatus::Paused | TaskStatus::Failed | TaskStatus::Queued)) {
            self.start(id);
        }
    }

    pub fn retry(&self, id: &str) {
        {
            let mut state = self.state.lock().unwrap();
            if let Some(task) = state.tasks.iter_mut().find(|t| t.id == id) {
                task.status = TaskStatus::Queued;
                task.error = None;
            }
        }
        self.start(id);
    }

    pub fn start_all(&self) {
        for task in self.tasks() {
            if matches!(task.status, TaskStatus::Paused | TaskStatus::Failed | TaskStatus::Queued) {
                self.start(&task.id);
            }
        }
    }

    pub fn pause_all(&self) {
        let ids: Vec<String> = self
            .state
            .lock()
            .unwrap()
            .tasks
            .iter()
            .filter(|t| matches!(t.status, TaskStatus::Downloading | TaskStatus::Queued))
            .map(|t| t.id.clone())
            .collect();
        for id in ids {
            self.pause(&id);
        }
    }

    pub fn remove(&self, id: &str, delete_file: bool) {
        let task = {
            let mut state = self.state.lock().unwrap();
            if let Some(token) = state.tokens.remove(id) {
                token.cancel();
            }
            state.runs.remove(id);
            state.speeds.remove(id);
            let Some(pos) = state.tasks.iter().position(|t| t.id == id) else {
                return;
            };
            state.tasks.remove(pos)
        };
        let _ = std::fs::remove_file(task.part_path());
        if delete_file {
            let _ = std::fs::remove_file(task.final_path());
        }
        self.save();
    }

    pub fn clear_completed(&self) {
        let ids: Vec<String> = self
            .state
            .lock()
            .unwrap()
            .tasks
            .iter()
            .filter(|t| t.status == TaskStatus::Completed)
            .map(|t| t.id.clone())
            .collect();
        for id in ids {
            self.remove(&id, false);
        }
    }

    pub fn reveal(&self, id: &str) {
        let path = if id.is_empty() {
            Some(Self::default_download_dir())
        } else {
            self.state
                .lock()
                .unwrap()
                .tasks
                .iter()
                .find(|t| t.id == id)
                .map(|t| t.dir.clone())
        };
        if let Some(path) = path {
            open_path(&path);
        }
    }

    pub fn open_file(&self, id: &str) {
        let path = self
            .state
            .lock()
            .unwrap()
            .tasks
            .iter()
            .find(|t| t.status == TaskStatus::Completed && t.id == id)
            .map(|t| t.final_path());
        if let Some(path) = path {
            open_path(&path);
        }
    }
}

struct TotalProbe {
    total: u64,
    ranged: bool,
    filename: Option<String>,
}

/// 与近期 Chrome 稳定版一致的浏览器标识；旧 UA（如 OpenIDM/0.1）容易被站点当作爬虫拦截或限速。
const BROWSER_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/158.0.0.0 Safari/537.36";

/// 所有 HEAD / GET / Range 请求共用的客户端：浏览器式请求头 + 同源 Referer（兼容防盗链）。
/// 可用 OPENIDM_USER_AGENT 覆盖 UA 以适配特殊站点。
fn build_client(url: &str) -> Result<reqwest::Client> {
    use reqwest::header::{HeaderMap, HeaderValue};
    let mut headers = HeaderMap::new();
    headers.insert("accept", HeaderValue::from_static(
        "text/html,application/xhtml+xml,application/xml;q=0.9,image/avif,image/webp,*/*;q=0.8"));
    headers.insert("accept-language", HeaderValue::from_static("en-US,en;q=0.9"));
    headers.insert("sec-fetch-dest", HeaderValue::from_static("document"));
    headers.insert("sec-fetch-mode", HeaderValue::from_static("navigate"));
    headers.insert("sec-fetch-site", HeaderValue::from_static("none"));
    headers.insert("upgrade-insecure-requests", HeaderValue::from_static("1"));
    if let Ok(parsed) = Url::parse(url) {
        if let Some(host) = parsed.host_str() {
            let mut origin = format!("{}://{}", parsed.scheme(), host);
            if let Some(port) = parsed.port() {
                origin.push_str(&format!(":{port}"));
            }
            origin.push('/');
            if let Ok(value) = HeaderValue::from_str(&origin) {
                headers.insert("referer", value);
            }
        }
    }
    let ua = std::env::var("OPENIDM_USER_AGENT").unwrap_or_else(|_| BROWSER_UA.to_string());
    Ok(reqwest::Client::builder()
        .user_agent(ua)
        .default_headers(headers)
        .timeout(Duration::from_secs(60))
        .build()?)
}

async fn probe_total(client: &reqwest::Client, url: &str) -> Option<TotalProbe> {
    let response = client.get(url).header(RANGE, "bytes=0-0").send().await.ok()?;
    let filename = disposition_filename(response.headers());
    let partial = response.status() == reqwest::StatusCode::PARTIAL_CONTENT;
    let ranged = partial || response.headers()
        .get(reqwest::header::ACCEPT_RANGES)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("bytes"));
    let total = if partial {
        response.headers().get(reqwest::header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.rsplit('/').next())
            .and_then(|v| v.parse::<u64>().ok())
    } else {
        response.headers().get(CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u64>().ok())
    }?;
    if total == 0 { return None; }
    Some(TotalProbe { total, ranged, filename })
}

fn open_path(path: &Path) {
    #[cfg(target_os = "linux")]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    #[cfg(target_os = "macos")]
    let _ = std::process::Command::new("open").arg(path).spawn();
    #[cfg(target_os = "windows")]
    let _ = std::process::Command::new("explorer").arg(path).spawn();
}

fn is_current(state: &EngineInner, id: &str, run_id: u64) -> bool {
    state.runs.get(id) == Some(&run_id)
}

fn make_segments(total: u64, connections: usize) -> Vec<Segment> {
    if connections > 1 {
        let chunk = total / connections as u64;
        (0..connections)
            .map(|i| {
                let start = i as u64 * chunk;
                let end = if i + 1 == connections {
                    total.saturating_sub(1)
                } else {
                    start + chunk - 1
                };
                Segment { start, end, done: 0 }
            })
            .collect::<Vec<_>>()
    } else {
        vec![Segment { start: 0, end: u64::MAX, done: 0 }]
    }
}

async fn run_download(
    state: Arc<Mutex<EngineInner>>,
    mut task: DownloadTask,
    token: CancellationToken,
    run_id: u64,
) -> Result<()> {
    let client = build_client(&task.url)?;

    // task 是 start() 时的快照，segments.done 里保存着上次暂停时的进度
    let has_progress = task.downloaded() > 0;
    let head = client.head(&task.url).send().await.ok();
    let mut total = head
        .as_ref()
        .and_then(|r| r.headers().get(CONTENT_LENGTH))
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u64>().ok());
    let mut ranged = head
        .as_ref()
        .and_then(|r| r.headers().get(reqwest::header::ACCEPT_RANGES))
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("bytes"));
    let mut probed = head.is_some();

    // 只有全新任务才采用服务器给的文件名；续传必须沿用原来的 .part
    if !has_progress && task.total.is_none() {
        if let Some(head) = head.as_ref() {
            if let Some(name) = disposition_filename(head.headers()) {
                task.name = sanitize_filename(&name);
            }
        }
    }

    // HEAD 拿不到 Content-Length 时用 Range 探测，避免下载中进度条一直为 0
    if total.is_none() {
        if let Some(probe) = probe_total(&client, &task.url).await {
            total = Some(probe.total);
            ranged = ranged || probe.ranged;
            probed = true;
            if !has_progress && task.total.is_none() {
                if let Some(name) = probe.filename {
                    task.name = sanitize_filename(&name);
                }
            }
        }
    }
    // 探测失败时沿用上次的长度；没探测到任何信息但已有分段，就按原方式续传
    if total.is_none() {
        total = task.total;
    }
    let supports_ranges = if probed { ranged } else { has_progress };

    let connections = if supports_ranges && total.is_some_and(|t| t > 1024 * 1024) {
        task.connections
    } else {
        1
    };
    let total = total.unwrap_or(0);
    let same_total = if total > 0 {
        task.total == Some(total)
    } else {
        task.total.is_none()
    };
    // 复用已有分段 = 真正的断点续传；服务器不支持 Range 或文件长度变化时才从头开始
    let can_resume = has_progress
        && supports_ranges
        && same_total
        && task.segments.len() == connections.max(1);
    let segments = if can_resume {
        task.segments.iter().map(|s| {
            let length = s.end.saturating_sub(s.start).saturating_add(1);
            Segment { done: s.done.min(length), ..s.clone() }
        }).collect::<Vec<_>>()
    } else {
        if has_progress {
            eprintln!("[OpenIDM] cannot resume {}: restarting from byte 0", task.id);
        }
        make_segments(total, connections)
    };

    {
        let mut guard = state.lock().unwrap();
        if is_current(&guard, &task.id, run_id) {
            if let Some(real) = guard.tasks.iter_mut().find(|t| t.id == task.id) {
                real.name = task.name.clone();
                real.total = if total > 0 { Some(total) } else { None };
                real.segments = segments.clone();
                real.speed = 0.0;
            }
        }
    }

    let part = task.part_path();
    let file = OpenOptions::new().create(true).write(true).open(&part)?;
    // 只在需要扩展时 set_len；续传时不能截断已有的 .part
    if total > 0 && (!can_resume || file.metadata()?.len() < total) {
        file.set_len(total)?;
    }

    let mut handles = Vec::new();
    for (index, segment) in segments.into_iter().enumerate() {
        let length = segment.end.saturating_sub(segment.start).saturating_add(1);
        if segment.done >= length {
            continue; // 该段已下载完毕
        }
        let client = client.clone();
        let state = state.clone();
        let token = token.clone();
        let task_id = task.id.clone();
        let url = task.url.clone();
        let part = part.clone();
        handles.push(tokio::spawn(async move {
            download_segment(
                client, state, token, run_id, task_id, url, part, segment, total,
                supports_ranges, index,
            ).await
        }));
    }

    let ticker_state = state.clone();
    let ticker_id = task.id.clone();
    let ticker_token = token.clone();
    let ticker_run_id = run_id;
    let ticker = tokio::spawn(async move {
        loop {
            if ticker_token.is_cancelled() { break; }
            tokio::time::sleep(Duration::from_millis(400)).await;
            let now = Instant::now();
            let mut guard = ticker_state.lock().unwrap();
            if !is_current(&guard, &ticker_id, ticker_run_id) { break; }
            let speed = guard.speeds.get(&ticker_id)
                .map(|items| items.iter()
                    .filter(|(_, at)| now.duration_since(*at) < Duration::from_millis(1200))
                    .map(|(value, _)| *value).sum::<f64>())
                .unwrap_or(0.0);
            if let Some(real) = guard.tasks.iter_mut().find(|t| t.id == ticker_id) {
                real.speed = speed;
            }
        }
    });

    let results = futures_util::future::join_all(handles).await;
    ticker.abort();
    for result in results {
        if let Ok(Err(err)) = result {
            let mut guard = state.lock().unwrap();
            if is_current(&guard, &task.id, run_id) {
                guard.tokens.remove(&task.id);
                guard.runs.remove(&task.id);
                guard.speeds.remove(&task.id);
                if let Some(real) = guard.tasks.iter_mut().find(|t| t.id == task.id) {
                    real.status = TaskStatus::Failed;
                    real.error = Some(err.to_string());
                    real.speed = 0.0;
                }
                drop(guard);
                save_state(&state);
            }
            return Err(err);
        }
    }

    let still_current = is_current(&state.lock().unwrap(), &task.id, run_id);
    if token.is_cancelled() || !still_current {
        let mut guard = state.lock().unwrap();
        guard.speeds.remove(&task.id);
        if is_current(&guard, &task.id, run_id) {
            if let Some(real) = guard.tasks.iter_mut().find(|t| t.id == task.id) {
                real.status = TaskStatus::Paused;
                real.speed = 0.0;
            }
        }
        drop(guard);
        save_state(&state);
        return Ok(());
    }

    let final_path = task.final_path();
    if final_path.exists() {
        let _ = std::fs::remove_file(&final_path);
    }
    std::fs::rename(&part, &final_path)?;
    let mut guard = state.lock().unwrap();
    guard.tokens.remove(&task.id);
    guard.runs.remove(&task.id);
    guard.speeds.remove(&task.id);
    if let Some(real) = guard.tasks.iter_mut().find(|t| t.id == task.id) {
        real.status = TaskStatus::Completed;
        real.speed = 0.0;
        real.finished_at = Some(Local::now().timestamp());
        if real.total.is_none() {
            real.total = Some(real.downloaded());
        }
    }
    drop(guard);
    save_state(&state);
    Ok(())
}

async fn download_segment(
    client: reqwest::Client,
    state: Arc<Mutex<EngineInner>>,
    token: CancellationToken,
    run_id: u64,
    task_id: String,
    url: String,
    part: PathBuf,
    segment: Segment,
    total: u64,
    ranged: bool,
    index: usize,
) -> Result<()> {
    let mut file = OpenOptions::new().write(true).open(&part)?;
    let mut cursor = segment.start + segment.done;
    file.seek(SeekFrom::Start(cursor))?;

    let mut request = client.get(&url);
    if ranged {
        let range = if segment.end == u64::MAX || segment.end >= total {
            format!("bytes={}-", cursor)
        } else {
            format!("bytes={}-{}", cursor, segment.end)
        };
        request = request.header(RANGE, range);
    }
    let response = request.send().await?;
    if !response.status().is_success() {
        return Err(anyhow!("服务器返回 HTTP {}", response.status()));
    }
    if ranged && response.status() != reqwest::StatusCode::PARTIAL_CONTENT {
        bail!("服务器忽略了 Range 请求（HTTP {}），无法按顺序续传", response.status());
    }
    let mut stream = response.bytes_stream();
    let mut tick = Instant::now();
    let mut bytes_in_tick = 0u64;

    while let Some(chunk) = stream.next().await {
        if token.is_cancelled() {
            break;
        }
        let chunk = chunk?;
        if token.is_cancelled() {
            break;
        }
        file.write_all(&chunk)?;
        cursor += chunk.len() as u64;
        bytes_in_tick += chunk.len() as u64;
        let mut notify = false;
        {
            let mut guard = state.lock().unwrap();
            let current = is_current(&guard, &task_id, run_id);
            if current {
                if let Some(task) = guard.tasks.iter_mut().find(|t| t.id == task_id) {
                    if let Some(seg) = task.segments.iter_mut().find(|s| s.start == segment.start) {
                        seg.done = cursor - segment.start;
                    }
                }
            }
            if !current { continue; }
            if tick.elapsed() >= Duration::from_millis(400) {
                let sample = bytes_in_tick as f64 / tick.elapsed().as_secs_f64();
                let now = Instant::now();
                let items = guard.speeds.entry(task_id.clone()).or_default();
                if items.len() <= index { items.resize(index + 1, (0.0, now)); }
                items[index] = (sample, now);
                let total_speed: f64 = items.iter()
                    .filter(|(_, at)| now.duration_since(*at) < Duration::from_millis(1200))
                    .map(|(value, _)| *value).sum();
                if let Some(task) = guard.tasks.iter_mut().find(|t| t.id == task_id) {
                    task.speed = total_speed;
                }
                bytes_in_tick = 0;
                tick = now;
                notify = true;
            }
        }
        if notify {
            save_state(&state);
        }
    }
    let _ = file.flush();

    {
        let mut guard = state.lock().unwrap();
        let now = Instant::now();
        let total_speed: f64 = if let Some(items) = guard.speeds.get_mut(&task_id) {
            if index < items.len() { items[index] = (0.0, now); }
            items.iter().filter(|(_, at)| now.duration_since(*at) < Duration::from_millis(1200))
                .map(|(value, _)| *value).sum()
        } else { 0.0 };
        if is_current(&guard, &task_id, run_id) {
            if let Some(task) = guard.tasks.iter_mut().find(|t| t.id == task_id) {
                task.speed = total_speed;
            }
        }
    }

    if total == 0 {
        let mut guard = state.lock().unwrap();
        if is_current(&guard, &task_id, run_id) {
            if let Some(task) = guard.tasks.iter_mut().find(|t| t.id == task_id) {
                if let Some(seg) = task.segments.iter_mut().find(|s| s.start == segment.start) {
                    seg.done = cursor - segment.start;
                }
            }
        }
        drop(guard);
        save_state(&state);
    }
    Ok(())
}

fn save_state(state: &Arc<Mutex<EngineInner>>) {
    let tasks = state.lock().unwrap().tasks.clone();
    if let Ok(text) = serde_json::to_string_pretty(&tasks) {
        let _ = std::fs::write(DownloadEngine::data_dir().join("tasks.json"), text);
    }
}

fn disposition_filename(headers: &reqwest::header::HeaderMap) -> Option<String> {
    let value = headers.get(CONTENT_DISPOSITION)?.to_str().ok()?;
    if let Some(pos) = value.find("filename*=UTF-8''") {
        let raw = &value[pos + "filename*=UTF-8''".len()..];
        let raw = raw.split(';').next().unwrap_or(raw).trim().trim_matches('"');
        return Some(percent_decode(raw));
    }
    if let Some(pos) = value.find("filename=") {
        let raw = &value[pos + "filename=".len()..];
        let raw = raw.split(';').next().unwrap_or(raw).trim().trim_matches('"');
        return Some(raw.to_string());
    }
    None
}

fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(a), Some(b)) = (hex(bytes[i + 1]), hex(bytes[i + 2])) {
                out.push(a * 16 + b);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn hex(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn filename_from_url(url: &Url) -> String {
    let raw = url
        .path_segments()
        .and_then(|segments| segments.filter(|s| !s.is_empty()).last())
        .unwrap_or("download");
    let name = percent_decode(raw);
    if name.trim().is_empty() { "download".into() } else { name }
}

pub fn sanitize_filename(name: &str) -> String {
    let name = Path::new(name)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| name.to_string());
    let cleaned: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\n' | '\r' => '_',
            _ => c,
        })
        .collect();
    if cleaned.trim().is_empty() { "download".into() } else { cleaned }
}

#[allow(dead_code)]
pub fn format_bytes(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 {
        format!("{} {}", value as u64, UNITS[unit])
    } else {
        format!("{:.1} {}", value, UNITS[unit])
    }
}

#[allow(dead_code)]
pub fn format_speed(bytes_per_second: f64) -> String {
    if bytes_per_second <= 0.0 {
        "0 KB/s".into()
    } else {
        format!("{}/s", format_bytes(bytes_per_second as u64))
    }
}

#[allow(dead_code)]
pub fn format_eta(task: &DownloadTask) -> String {
    if task.status != TaskStatus::Downloading || task.speed <= 0.0 {
        return "--".into();
    }
    let Some(total) = task.total else {
        return "--".into();
    };
    let remaining = total.saturating_sub(task.downloaded());
    let secs = (remaining as f64 / task.speed).round() as u64;
    if secs >= 3600 {
        format!("{}小时{}分", secs / 3600, (secs % 3600) / 60)
    } else if secs >= 60 {
        format!("{}分{}秒", secs / 60, secs % 60)
    } else {
        format!("{}秒", secs)
    }
}
