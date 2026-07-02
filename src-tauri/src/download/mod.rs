use crate::db::Database;
use futures_util::StreamExt;
use sha2::Digest;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use tauri::Emitter;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::sync::{mpsc, Mutex, Semaphore};

/// 下载错误类型枚举，用于区分不同类型的下载错误
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum DownloadErrorType {
    /// 网络连接错误（无法连接、DNS解析失败等）
    NetworkError,
    /// HTTP请求错误（4xx/5xx状态码）
    HttpError,
    /// 文件系统错误（无法创建/写入文件）
    FileError,
    /// 下载流错误（连接中断）
    StreamError,
    /// 文件校验错误（SHA-256不匹配）
    HashMismatch,
    /// 下载超时
    Timeout,
    /// 分片下载失败
    SegmentFailed,
    /// 文件合并失败
    MergeFailed,
    /// 未知错误
    Unknown,
}

impl DownloadErrorType {
    /// 获取用户友好的错误消息（中文）
    pub fn user_message(&self) -> &'static str {
        match self {
            Self::NetworkError => "网络连接失败，请检查网络设置后重试",
            Self::HttpError => "服务器响应错误，请稍后重试或更换下载源",
            Self::FileError => "文件保存失败，请检查磁盘空间和写入权限",
            Self::StreamError => "下载连接中断，请检查网络稳定性后重试",
            Self::HashMismatch => "文件校验失败，下载的文件可能已损坏，请重新下载",
            Self::Timeout => "下载超时，请检查网络连接后重试",
            Self::SegmentFailed => "部分分片下载失败，请重试或更换下载源",
            Self::MergeFailed => "文件合并失败，请重新下载",
            Self::Unknown => "下载遇到未知错误，请重试",
        }
    }

    /// 从错误消息推断错误类型
    pub fn from_error_message(msg: &str) -> Self {
        let msg_lower = msg.to_lowercase();
        if msg_lower.contains("请求失败") || msg_lower.contains("request failed") {
            Self::NetworkError
        } else if msg_lower.contains("无法创建文件") || msg_lower.contains("无法打开文件") 
            || msg_lower.contains("写入文件失败") || msg_lower.contains("cannot create") 
            || msg_lower.contains("cannot open") || msg_lower.contains("write failed") {
            Self::FileError
        } else if msg_lower.contains("下载流错误") || msg_lower.contains("stream error") {
            Self::StreamError
        } else if msg_lower.contains("校验失败") || msg_lower.contains("hash mismatch") 
            || msg_lower.contains("sha-256") {
            Self::HashMismatch
        } else if msg_lower.contains("超时") || msg_lower.contains("timeout") {
            Self::Timeout
        } else if msg_lower.contains("分片") || msg_lower.contains("segment") {
            Self::SegmentFailed
        } else if msg_lower.contains("合并") || msg_lower.contains("merge") 
            || msg_lower.contains("concatenate") {
            Self::MergeFailed
        } else {
            Self::Unknown
        }
    }
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DownloadProgress {
    pub task_id: String,
    pub downloaded: u64,
    pub total: u64,
    pub speed: f64,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_msg: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error_type: Option<DownloadErrorType>,
}

struct ActiveDownload {
    cancel_tx: mpsc::Sender<()>,
    pause_tx: mpsc::Sender<()>,
}

/// Drop guard to ensure done_counter is always incremented
/// when a segment worker exits (even on early returns or panics)
struct DoneGuard(Arc<AtomicUsize>);

impl Drop for DoneGuard {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }
}

/// Shared state for segmented download progress tracking
#[derive(Clone)]
struct SegmentedProgress {
    downloaded: Arc<Mutex<Vec<u64>>>,
    total: u64,
}

impl SegmentedProgress {
    fn new(segments: usize, total: u64) -> Self {
        Self {
            downloaded: Arc::new(Mutex::new(vec![0u64; segments])),
            total,
        }
    }

    async fn total_downloaded(&self) -> u64 {
        let segments = self.downloaded.lock().await;
        segments.iter().sum()
    }

    async fn set_segment(&self, idx: usize, downloaded: u64) {
        let mut segments = self.downloaded.lock().await;
        segments[idx] = downloaded;
    }
}

pub struct DownloadManager {
    active_downloads: HashMap<String, ActiveDownload>,
    download_dir: PathBuf,
    db: Arc<Mutex<Database>>,
    max_concurrent: u32,
    speed_limit: u64, // bytes per second, 0 = unlimited
    download_threads: u32,
    semaphore: Arc<Semaphore>,
    http_client: reqwest::Client,
}

impl DownloadManager {
    pub fn new(db: Arc<Mutex<Database>>) -> Self {
        // Load settings from DB (including download_dir)
        let (download_dir, max_concurrent, speed_limit, download_threads) = {
            let db = db.blocking_lock();
            let settings = db.get_settings().unwrap_or_default();
            let mut download_dir = dirs::download_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("application-installer");
            let mut max_concurrent = 5u32;
            let mut speed_limit = 0u64;
            let mut download_threads = 5u32;
            for (key, value) in settings {
                match key.as_str() {
                    "download_dir" => {
                        let dir = PathBuf::from(&value);
                        if dir.is_absolute() || value.starts_with("%") {
                            download_dir = dir;
                        }
                    }
                    "max_concurrent_downloads" => {
                        max_concurrent = value.parse().unwrap_or(3);
                    }
                    "download_speed_limit" => {
                        speed_limit = value.parse().unwrap_or(0);
                    }
                    "download_threads" => {
                        download_threads = value.parse().unwrap_or(3);
                    }
                    _ => {}
                }
            }
            (download_dir, max_concurrent, speed_limit, download_threads)
        };
        std::fs::create_dir_all(&download_dir).ok();

        let http_client = reqwest::Client::builder()
            .pool_max_idle_per_host(16)
            .tcp_keepalive(std::time::Duration::from_secs(30))
            .connect_timeout(std::time::Duration::from_secs(30))
            // 移除全局 timeout，因为它会中断正在进行的流式下载
            // 超时检测已在各个下载函数中通过 progress tracking 实现
            .http2_adaptive_window(true)
            .user_agent("ApplicationInstaller/1.0")
            .build()
            .expect("Failed to create HTTP client");
        DownloadManager {
            active_downloads: HashMap::new(),
            download_dir,
            db,
            max_concurrent,
            speed_limit,
            download_threads,
            semaphore: Arc::new(Semaphore::new(max_concurrent as usize)),
            http_client,
        }
    }

    pub fn set_download_dir(&mut self, dir: PathBuf) {
        self.download_dir = dir;
        std::fs::create_dir_all(&self.download_dir).ok();
    }

    pub fn get_download_dir(&self) -> &PathBuf {
        &self.download_dir
    }

    pub fn set_max_concurrent(&mut self, max: u32) {
        self.max_concurrent = max;
        self.semaphore = Arc::new(Semaphore::new(max as usize));
    }

    pub fn set_speed_limit(&mut self, limit: u64) {
        self.speed_limit = limit;
    }

    pub fn set_download_threads(&mut self, threads: u32) {
        self.download_threads = threads.clamp(1, 16);
    }

    /// Emit a progress event immediately so the frontend sees initial state without delay
    async fn emit_initial_progress(
        app_handle: &tauri::AppHandle,
        task_id: &str,
        downloaded: u64,
        total: u64,
        status: &str,
        error_msg: Option<String>,
    ) {
        let _ = app_handle.emit(
            "download-progress",
            DownloadProgress {
                task_id: task_id.to_string(),
                downloaded,
                total,
                speed: 0.0,
                status: status.to_string(),
                error_msg,
                error_type: None,
            },
        );
    }

    /// Check if server supports Range requests by sending a HEAD request
    async fn check_range_support(client: &reqwest::Client, url: &str) -> (bool, Option<u64>) {
        match client.head(url).send().await {
            Ok(resp) => {
                let content_length = resp.content_length();
                let accept_ranges = resp
                    .headers()
                    .get("accept-ranges")
                    .and_then(|v| v.to_str().ok())
                    .unwrap_or("")
                    .contains("bytes");
                (accept_ranges && content_length.is_some(), content_length)
            }
            Err(e) => {
                log::warn!("HEAD request failed for range check: {}", e);
                (false, None)
            }
        }
    }

    pub async fn start_download(
        &mut self,
        task_id: String,
        url: String,
        file_name: String,
        app_handle: tauri::AppHandle,
    ) -> Result<(), String> {
        let (cancel_tx, mut cancel_rx) = mpsc::channel::<()>(1);
        let (pause_tx, mut pause_rx) = mpsc::channel::<()>(1);
        let file_path = self.download_dir.join(&file_name);
        let db = self.db.clone();
        let semaphore = self.semaphore.clone();
        let speed_limit = self.speed_limit;
        let client = self.http_client.clone();
        let download_threads = self.download_threads;

        self.active_downloads.insert(
            task_id.clone(),
            ActiveDownload {
                cancel_tx,
                pause_tx,
            },
        );

        let task_id_clone = task_id.clone();
        let url_clone = url.clone();

        tokio::spawn(async move {
            // Wait for semaphore permit (concurrent download limit)
            let _permit = semaphore.acquire().await.unwrap();

            // Emit initial progress immediately so UI shows the task as downloading
            Self::emit_initial_progress(&app_handle, &task_id_clone, 0, 0, "downloading", None)
                .await;

            // Check file exists for resume
            let mut downloaded: u64 = 0;
            let mut existing_part_sizes: Vec<u64> = Vec::new();
            let file_exists = file_path.exists();
            if file_exists {
                if let Ok(metadata) = tokio::fs::metadata(&file_path).await {
                    downloaded = metadata.len();
                }
            }

            // For resume from paused segmented download: check existing part files
            // and record their sizes so the segmented downloader can adjust ranges.
            let mut resume_segmented = false;
            if download_threads > 1 {
                let mut total_parts: u64 = 0;
                for i in 0..download_threads as usize {
                    let part_path =
                        std::path::PathBuf::from(format!("{}.part.{}", file_path.display(), i));
                    if part_path.exists() {
                        if let Ok(metadata) = tokio::fs::metadata(&part_path).await {
                            let part_size = metadata.len();
                            existing_part_sizes.push(part_size);
                            total_parts += part_size;
                        } else {
                            existing_part_sizes.push(0);
                        }
                    } else {
                        existing_part_sizes.push(0);
                    }
                }
                if total_parts > 0 {
                    log::info!(
                        "Resuming segmented download from part files: {} bytes total",
                        total_parts
                    );
                    downloaded = total_parts;
                    resume_segmented = true;
                }
            }

            // First, check if we can use segmented download (reqwest HTTP Range).
            let supports_range;
            let content_length;
            if resume_segmented || (downloaded == 0 && download_threads > 1) {
                let result = Self::check_range_support(&client, &url_clone).await;
                supports_range = result.0;
                content_length = result.1;
            } else {
                supports_range = false;
                content_length = None;
            }

            if supports_range {
                if let Some(total_size) = content_length {
                    // Immediately save the actual file size to DB
                    Self::update_db_progress(&db, &task_id_clone, downloaded, total_size).await;
                    // Only use segmented download for files > 10MB
                    if total_size > 1 * 1024 * 1024 {
                        Self::start_segmented_download(
                            &task_id_clone,
                            &url_clone,
                            &file_path,
                            total_size,
                            download_threads as usize,
                            speed_limit,
                            &client,
                            &app_handle,
                            &db,
                            &mut cancel_rx,
                            &mut pause_rx,
                            if resume_segmented {
                                Some(&existing_part_sizes)
                            } else {
                                None
                            },
                        )
                        .await;
                        return;
                    }
                }
            }

            // If resuming from part files but segmented not used, concatenate then single-download
            if resume_segmented {
                log::info!("Concatenating part files for single-threaded resume");
                let concat_result =
                    Self::concatenate_parts(&file_path, download_threads as usize, 0, None).await;
                if let Err(e) = concat_result {
                    log::error!("Failed to concatenate part files for resume: {}", e);
                    downloaded = 0;
                }
            }

            // Fall through to single-threaded reqwest download
            Self::start_single_download(
                &task_id_clone,
                &url_clone,
                &file_path,
                downloaded,
                speed_limit,
                &client,
                &app_handle,
                &db,
                &mut cancel_rx,
                &mut pause_rx,
            )
            .await;
        });

        Ok(())
    }

    /// Single-threaded download using reqwest with progress reporting
    async fn start_single_download(
        task_id: &str,
        url: &str,
        file_path: &std::path::Path,
        mut downloaded: u64,
        speed_limit: u64,
        client: &reqwest::Client,
        app_handle: &tauri::AppHandle,
        db: &Arc<Mutex<Database>>,
        cancel_rx: &mut mpsc::Receiver<()>,
        pause_rx: &mut mpsc::Receiver<()>,
    ) {
        let task_id_clone = task_id.to_string();
        let max_retries = 5;
        let mut retry_count = 0;

        // Emit initial progress immediately so UI shows we are downloading
        Self::emit_initial_progress(
            app_handle,
            task_id,
            downloaded,
            downloaded.max(1),
            "downloading",
            None,
        )
        .await;

        'retry_loop: loop {
            retry_count += 1;
            if retry_count > max_retries {
                log::error!("Single download exceeded max retries ({}) for task: {}", max_retries, task_id);
                let err_details = format!("下载失败: 已重试 {} 次仍失败，请检查网络后重试", max_retries);
                Self::emit_error_with_type(db, app_handle, &task_id_clone, &err_details, DownloadErrorType::NetworkError, downloaded, 0).await;
                return;
            }

            if retry_count > 1 {
                log::info!("Retrying single download (attempt {}/{}) for task: {}", retry_count, max_retries, task_id);
                tokio::time::sleep(std::time::Duration::from_secs(2)).await;
            }

            // Build request with Range header for resume
            let mut request = client.get(url);
            if downloaded > 0 {
                request = request.header("Range", format!("bytes={}-", downloaded));
            }

            let response = match request.send().await {
                Ok(resp) => {
                    // If server returns 200 instead of 206, restart from beginning
                    if resp.status() == reqwest::StatusCode::OK && downloaded > 0 {
                        downloaded = 0;
                    }
                    resp
                }
                Err(e) => {
                    log::error!("Failed to start download (attempt {}): {} for {}", retry_count, e, file_path.display());
                    continue 'retry_loop; // 重试而不是直接失败
                }
            };

            let content_length = response.content_length().unwrap_or(0);
            let total_size = if downloaded > 0 {
                downloaded + content_length
            } else {
                content_length
            };

            // Immediately save the actual file size to DB
            Self::update_db_progress(db, task_id, downloaded, total_size).await;

            // Open file in append mode for resume, or create new
            let mut file = if downloaded > 0 {
                match tokio::fs::OpenOptions::new()
                    .append(true)
                    .open(file_path)
                    .await
                {
                    Ok(f) => f,
                    Err(e) => {
                        let err_details =
                            format!("无法打开文件续传: {} (文件: {})", e, file_path.display());
                        Self::emit_error(
                            db,
                            app_handle,
                            &task_id_clone,
                            &err_details,
                            downloaded,
                            total_size,
                        )
                        .await;
                        return;
                    }
                }
            } else {
                match tokio::fs::File::create(file_path).await {
                    Ok(f) => f,
                    Err(e) => {
                        let err_details =
                            format!("无法创建文件: {} (路径: {})", e, file_path.display());
                        Self::emit_error(db, app_handle, &task_id_clone, &err_details, 0, 0).await;
                        return;
                    }
                }
            };

            let mut stream = response.bytes_stream();
            let mut last_instant = std::time::Instant::now();
            let mut last_downloaded = downloaded;
            let mut last_db_update = std::time::Instant::now();
            let mut bytes_this_second: u64 = 0;
            let mut second_start = std::time::Instant::now();
            loop {
                tokio::select! {
                    chunk = stream.next() => {
                        match chunk {
                            Some(Ok(bytes)) => {
                                // Speed limiting
                                if speed_limit > 0 {
                                    bytes_this_second += bytes.len() as u64;
                                    if bytes_this_second >= speed_limit {
                                        let elapsed = second_start.elapsed().as_secs_f64();
                                        if elapsed < 1.0 {
                                            let sleep_duration = std::time::Duration::from_secs_f64(1.0 - elapsed);
                                            tokio::time::sleep(sleep_duration).await;
                                        }
                                        bytes_this_second = 0;
                                        second_start = std::time::Instant::now();
                                    }
                                }

                                if let Err(e) = file.write_all(&bytes).await {
                                    let err_details = format!("写入文件失败: {} (任务: {})", e, task_id);
                                    Self::emit_error(db, app_handle, &task_id_clone, &err_details, downloaded, total_size).await;
                                    return;
                                }
                                downloaded += bytes.len() as u64;

                                let elapsed = last_instant.elapsed().as_secs_f64();
                                if elapsed >= 0.5 {
                                    let speed = (downloaded - last_downloaded) as f64 / elapsed;
                                    last_instant = std::time::Instant::now();
                                    last_downloaded = downloaded;

                                    let _ = app_handle.emit("download-progress", DownloadProgress {
                                        task_id: task_id_clone.clone(),
                                        downloaded,
                                        total: total_size,
                                        speed,
                                        status: "downloading".to_string(),
                                        error_msg: None,
                                        error_type: None,
                                    });

                                    // Update DB less frequently (every 2 seconds)
                                    if last_db_update.elapsed().as_secs_f64() >= 2.0 {
                                        last_db_update = std::time::Instant::now();
                                        Self::update_db_progress(db, task_id, downloaded, total_size).await;
                                    }
                                }
                            }
                            Some(Err(e)) => {
                                log::error!("Download stream error (attempt {}): {} (task: {})", retry_count, e, task_id);
                                // 刷新文件以便下次重试时可以追加
                                if let Err(e) = file.flush().await {
                                    log::error!("Failed to flush file before retry: {}", e);
                                }
                                drop(file);
                                continue 'retry_loop;
                            }
                            None => {
                                // Stream ended — download completed
                                log::info!("Download completed: {}", task_id);

                                // Flush and close the file before verification
                                if let Err(e) = file.flush().await {
                                    log::error!("Failed to flush file: {}", e);
                                }
                                drop(file);

                                // Get actual file size from disk if Content-Length was unknown
                                let actual_total = if total_size == 0 {
                                    match tokio::fs::metadata(file_path).await {
                                        Ok(metadata) => metadata.len(),
                                        Err(_) => downloaded,
                                    }
                                } else {
                                    total_size
                                };

                                // Verify file hash if set
                                match Self::verify_file_hash(db, task_id, file_path).await {
                                    Ok(()) => {
                                        let _ = app_handle.emit("download-progress", DownloadProgress {
                                            task_id: task_id_clone.clone(),
                                            downloaded: actual_total,
                                            total: actual_total,
                                            speed: 0.0,
                                            status: "completed".to_string(),
                                            error_msg: None,
                                            error_type: None,
                                        });
                                        Self::update_db_progress(db, task_id, actual_total, actual_total).await;
                                        Self::update_db_status(db, task_id, "completed").await;
                                        Self::update_app_file_size_from_task(db, task_id, actual_total as i64).await;
                                    }
                                    Err(err_details) => {
                                        Self::emit_error(db, app_handle, &task_id_clone, &err_details, actual_total, actual_total).await;
                                    }
                                }
                                return;
                            }
                        }
                    }
                    _ = cancel_rx.recv() => {
                        log::info!("Download cancelled: {}", task_id);
                        let _ = app_handle.emit("download-progress", DownloadProgress {
                            task_id: task_id_clone.clone(),
                            downloaded,
                            total: total_size,
                            speed: 0.0,
                            status: "cancelled".to_string(),
                            error_msg: None,
                            error_type: None,
                        });
                        return;
                    }
                    _ = pause_rx.recv() => {
                        log::info!("Download paused: {}", task_id);
                        Self::update_db_progress(db, task_id, downloaded, total_size).await;
                        let _ = app_handle.emit("download-progress", DownloadProgress {
                            task_id: task_id_clone.clone(),
                            downloaded,
                            total: total_size,
                            speed: 0.0,
                            status: "paused".to_string(),
                            error_msg: None,
                            error_type: None,
                        });
                        Self::update_db_status(db, task_id, "paused").await;
                        return;
                    }
                }
            }
        }
    }

    /// Segmented multi-threaded download using HTTP Range requests (reqwest).
    /// If `existing_part_sizes` is provided, each segment's range is adjusted
    /// to continue downloading from where it left off (resume).
    async fn start_segmented_download(
        task_id: &str,
        url: &str,
        file_path: &std::path::Path,
        total_size: u64,
        num_threads: usize,
        speed_limit: u64,
        client: &reqwest::Client,
        app_handle: &tauri::AppHandle,
        db: &Arc<Mutex<Database>>,
        cancel_rx: &mut mpsc::Receiver<()>,
        pause_rx: &mut mpsc::Receiver<()>,
        existing_part_sizes: Option<&[u64]>,
    ) {
        let task_id = task_id.to_string();

        // Emit initial progress immediately so UI shows the task as downloading
        Self::emit_initial_progress(app_handle, &task_id, 0, total_size, "downloading", None).await;

        // Calculate segment boundaries
        let segment_size = total_size / num_threads as u64;
        let segments: Vec<(u64, u64)> = (0..num_threads)
            .map(|i| {
                let start = i as u64 * segment_size;
                let end = if i == num_threads - 1 {
                    total_size - 1
                } else {
                    (i as u64 + 1) * segment_size - 1
                };
                (start, end)
            })
            .collect();

        let progress = SegmentedProgress::new(num_threads, total_size);
        let is_cancelled = Arc::new(AtomicBool::new(false));
        let is_paused = Arc::new(AtomicBool::new(false));
        let speed_limit_per_segment = if speed_limit > 0 {
            speed_limit / num_threads as u64
        } else {
            0
        };

        let done_counter = Arc::new(AtomicUsize::new(0));
        let mut handles = Vec::new();
        let has_errors = Arc::new(AtomicBool::new(false));

        for (idx, (start, end)) in segments.iter().enumerate() {
            let url = url.to_string();
            let client = client.clone();
            let part_path =
                std::path::PathBuf::from(format!("{}.part.{}", file_path.display(), idx));
            let progress = progress.clone();
            let is_cancelled = Arc::clone(&is_cancelled);
            let is_paused = Arc::clone(&is_paused);
            let done_counter = Arc::clone(&done_counter);
            let has_errors = Arc::clone(&has_errors);
            let range_start = *start;
            let range_end = *end;

            // Determine initial offset for this segment (resume from existing part file)
            let initial_segment_offset = existing_part_sizes
                .and_then(|sizes| sizes.get(idx).copied())
                .unwrap_or(0);

            let handle = tokio::spawn(async move {
                // DoneGuard ensures counter is always incremented on exit
                let _guard = DoneGuard(done_counter.clone());

                let mut downloaded: u64 = initial_segment_offset;
                let max_retries = 5;
                let mut retry_count = 0;
                let mut segment_success = false;

                loop {
                    retry_count += 1;
                    if retry_count > max_retries {
                        log::error!("Segment {} exceeded max retries ({})", idx, max_retries);
                        has_errors.store(true, Ordering::Relaxed);
                        break;
                    }
                    if is_cancelled.load(Ordering::Relaxed) {
                        return;
                    }

                    while is_paused.load(Ordering::Relaxed) {
                        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                        if is_cancelled.load(Ordering::Relaxed) {
                            return;
                        }
                    }

                    let current_start = range_start + downloaded;
                    if current_start > range_end {
                        segment_success = true;
                        break;
                    }

                    // If we already have some data from this segment (resume), open part file in append mode
                    let request = client
                        .get(&url)
                        .header("Range", format!("bytes={}-{}", current_start, range_end));

                    let response = match request.send().await {
                        Ok(r) => r,
                        Err(e) => {
                            log::error!("Segment {} request failed: {}", idx, e);
                            tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                            continue;
                        }
                    };

                    if !response.status().is_success()
                        && response.status() != reqwest::StatusCode::PARTIAL_CONTENT
                    {
                        log::error!("Segment {} returned status: {}", idx, response.status());
                        tokio::time::sleep(std::time::Duration::from_secs(2)).await;
                        continue;
                    }

                    let mut file = if downloaded > 0 && part_path.exists() {
                        match tokio::fs::OpenOptions::new()
                            .append(true)
                            .open(&part_path)
                            .await
                        {
                            Ok(f) => f,
                            Err(e) => {
                                log::error!("Failed to open part file {} for append: {}", idx, e);
                                has_errors.store(true, Ordering::Relaxed);
                                return;
                            }
                        }
                    } else {
                        match tokio::fs::File::create(&part_path).await {
                            Ok(f) => f,
                            Err(e) => {
                                log::error!("Failed to create part file {}: {}", idx, e);
                                has_errors.store(true, Ordering::Relaxed);
                                return;
                            }
                        }
                    };

                    let mut stream = response.bytes_stream();
                    let mut bytes_this_second: u64 = 0;
                    let mut second_start = std::time::Instant::now();
                    // Track whether the stream ended without error (natural end)
                    let mut stream_ended_ok = true;

                    while let Some(chunk_result) = stream.next().await {
                        if is_cancelled.load(Ordering::Relaxed) {
                            return;
                        }

                        while is_paused.load(Ordering::Relaxed) {
                            tokio::time::sleep(std::time::Duration::from_millis(200)).await;
                            if is_cancelled.load(Ordering::Relaxed) {
                                return;
                            }
                        }

                        match chunk_result {
                            Ok(bytes) => {
                                if speed_limit_per_segment > 0 {
                                    bytes_this_second += bytes.len() as u64;
                                    if bytes_this_second >= speed_limit_per_segment {
                                        let elapsed = second_start.elapsed().as_secs_f64();
                                        if elapsed < 1.0 {
                                            tokio::time::sleep(std::time::Duration::from_secs_f64(
                                                1.0 - elapsed,
                                            ))
                                            .await;
                                        }
                                        bytes_this_second = 0;
                                        second_start = std::time::Instant::now();
                                    }
                                }

                                if let Err(e) = file.write_all(&bytes).await {
                                    log::error!("Failed to write segment {}: {}", idx, e);
                                    has_errors.store(true, Ordering::Relaxed);
                                    return;
                                }
                                downloaded += bytes.len() as u64;
                                progress.set_segment(idx, downloaded).await;
                            }
                            Err(e) => {
                                log::error!("Segment {} stream error: {}", idx, e);
                                stream_ended_ok = false;
                                break;
                            }
                        }
                    }

                    // If the stream ended naturally (no error), the server has no more
                    // data for this range — consider the segment complete.
                    if stream_ended_ok {
                        segment_success = true;
                        break;
                    }

                    // If a stream error occurred but we got all the expected bytes,
                    // also consider the segment complete.
                    if downloaded >= (range_end - range_start + 1) {
                        segment_success = true;
                        break;
                    }

                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                }

                if segment_success {
                    log::info!(
                        "Segment {} completed successfully ({} bytes)",
                        idx,
                        downloaded
                    );
                } else {
                    log::error!("Segment {} failed ({} bytes downloaded)", idx, downloaded);
                }
            });

            handles.push(handle);
        }

        let abort_handles: Vec<tokio::task::AbortHandle> =
            handles.iter().map(|h| h.abort_handle()).collect();

        // Coordinator: emit progress updates
        let coord_cancelled = Arc::clone(&is_cancelled);
        let coord_paused = Arc::clone(&is_paused);
        let coord_progress = progress.clone();
        let coord_task_id = task_id.clone();
        let coord_app_handle = app_handle.clone();
        let coord_db = db.clone();

        let coordinator = tokio::spawn(async move {
            let mut last_instant = std::time::Instant::now();
            let mut last_downloaded: u64 = 0;
            let mut last_db_update = std::time::Instant::now();

            loop {
                if coord_cancelled.load(Ordering::Relaxed) {
                    return;
                }
                if coord_paused.load(Ordering::Relaxed) {
                    return; // 暂停时立即停止 coordinator
                }

                tokio::time::sleep(std::time::Duration::from_millis(500)).await;

                let downloaded = coord_progress.total_downloaded().await;
                let elapsed = last_instant.elapsed().as_secs_f64();

                if elapsed >= 0.5 {
                    let speed = if elapsed > 0.0 {
                        (downloaded - last_downloaded) as f64 / elapsed
                    } else {
                        0.0
                    };
                    last_instant = std::time::Instant::now();
                    last_downloaded = downloaded;

                    let status = if coord_paused.load(Ordering::Relaxed) {
                        "paused"
                    } else {
                        "downloading"
                    };

                    let _ = coord_app_handle.emit(
                        "download-progress",
                        DownloadProgress {
                            task_id: coord_task_id.clone(),
                            downloaded,
                            total: coord_progress.total,
                            speed,
                            status: status.to_string(),
                            error_msg: None,
                            error_type: None,
                        },
                    );

                    if last_db_update.elapsed().as_secs_f64() >= 2.0 {
                        last_db_update = std::time::Instant::now();
                        Self::update_db_progress(
                            &coord_db,
                            &coord_task_id,
                            downloaded,
                            coord_progress.total,
                        )
                        .await;
                    }
                }
            }
        });

        // Wait for cancellation, pause, or completion
        loop {
            tokio::select! {
                _ = cancel_rx.recv() => {
                    // Fix: If all workers already finished naturally, skip cancel and
                    // let the completion branch handle it.
                    if done_counter.load(Ordering::Relaxed) >= num_threads {
                        log::info!("Cancel requested but all segments already done, proceeding to completion: {}", task_id);
                        continue;
                    }
                    is_cancelled.store(true, Ordering::Relaxed);
                    log::info!("Segmented download cancelled: {}", task_id);
                    coordinator.abort();
                    for ah in &abort_handles {
                        ah.abort();
                    }
                    // Clean up part files
                    for i in 0..num_threads {
                        let part_path = std::path::PathBuf::from(format!("{}.part.{}", file_path.display(), i));
                        let _ = tokio::fs::remove_file(&part_path).await;
                    }
                    let _ = app_handle.emit("download-progress", DownloadProgress {
                        task_id: task_id.clone(),
                        downloaded: 0,
                        total: total_size,
                        speed: 0.0,
                        status: "cancelled".to_string(),
                        error_msg: None,
                        error_type: None,
                    });
                    return;
                }
                _ = pause_rx.recv() => {
                    // Fix: If all workers already finished naturally (done_counter >= num_threads),
                    // do NOT pause — instead let the completion branch handle it.
                    // This prevents a race where pause arrives simultaneously with natural completion.
                    if done_counter.load(Ordering::Relaxed) >= num_threads {
                        log::info!("Pause requested but all segments already done, proceeding to completion: {}", task_id);
                        continue;
                    }
                    is_paused.store(true, Ordering::Relaxed);
                    log::info!("Segmented download paused: {}", task_id);
                    // Save current progress and leave part files intact
                    let total_dl = progress.total_downloaded().await;
                    Self::update_db_progress(db, &task_id, total_dl, total_size).await;
                    let _ = app_handle.emit("download-progress", DownloadProgress {
                        task_id: task_id.clone(),
                        downloaded: total_dl,
                        total: total_size,
                        speed: 0.0,
                        status: "paused".to_string(),
                        error_msg: None,
                        error_type: None,
                    });
                    Self::update_db_status(db, &task_id, "paused").await;
                    // Signal workers to stop via flags + abort handles
                    coordinator.abort();
                    for ah in &abort_handles {
                        ah.abort();
                    }
                    return;
                }
                _ = {
                    async {
                        // FIX 1: Use ONLY done_counter for completion detection.
                        // Do NOT check abort_handles.is_finished() to avoid race conditions
                        // where abort during pause/cancel triggers the completion path.
                        let mut last_progress_time = std::time::Instant::now();
                        let mut last_downloaded_val = 0u64;

                        loop {
                            if done_counter.load(Ordering::Relaxed) >= num_threads {
                                break;
                            }

                            tokio::time::sleep(std::time::Duration::from_millis(500)).await;

                            // Timeout detection
                            let elapsed_since_last_check = last_progress_time.elapsed().as_secs();
                            if elapsed_since_last_check >= 5 {
                                let current_downloaded = progress.total_downloaded().await;
                                if current_downloaded > last_downloaded_val {
                                    last_downloaded_val = current_downloaded;
                                    last_progress_time = std::time::Instant::now();
                                } else if elapsed_since_last_check >= 180 {
                                    log::warn!(
                                        "Segmented download timeout: no progress for 180s (done: {}/{})",
                                        done_counter.load(Ordering::Relaxed),
                                        num_threads
                                    );
                                    break;
                                }
                            }
                        }
                    }
                } => {
                    // FIX 1: If pause or cancel was triggered, do NOT proceed with completion.
                    // This handles the race where aborted tasks' DoneGuards fire, making
                    // done_counter reach num_threads simultaneously with pause/cancel handling.
                    if is_paused.load(Ordering::Relaxed) || is_cancelled.load(Ordering::Relaxed) {
                        return;
                    }

                    let total_downloaded = progress.total_downloaded().await;
                    let any_errors = has_errors.load(Ordering::Relaxed);

                    if any_errors || total_downloaded < total_size {
                        let err_details = if any_errors {
                            format!(
                                "部分分片下载失败: 仅下载 {} / {} bytes",
                                total_downloaded, total_size
                            )
                        } else {
                            format!(
                                "下载超时: 共 {} / {} bytes，请检查网络连接后重试",
                                total_downloaded, total_size
                            )
                        };
                        coordinator.abort();
                        for ah in &abort_handles {
                            ah.abort();
                        }
                        Self::emit_error(db, app_handle, &task_id, &err_details, total_downloaded, total_size).await;
                        return;
                    }

                    log::info!("All segments downloaded, concatenating: {}", task_id);

                    coordinator.abort();

                    let _ = app_handle.emit("download-progress", DownloadProgress {
                        task_id: task_id.clone(),
                        downloaded: total_size,
                        total: total_size,
                        speed: 0.0,
                        status: "processing".to_string(),
                        error_msg: None,
                        error_type: None,
                    });

                    // Concatenate part files into final file
                    // Pass app_handle + task_id so concatenate_parts can emit progress events
                    match Self::concatenate_parts(file_path, num_threads, total_size, Some((app_handle, &task_id))).await {
                        Ok(_) => {
                            log::info!("All segments concatenated, verifying file hash: {}", task_id);

                            // Emit progress to indicate verification phase
                            let _ = app_handle.emit("download-progress", DownloadProgress {
                                task_id: task_id.clone(),
                                downloaded: total_size,
                                total: total_size,
                                speed: 0.0,
                                status: "processing".to_string(),
                                error_msg: None,
                                error_type: None,
                            });

                            match Self::verify_file_hash(db, &task_id, file_path).await {
                                Ok(()) => {
                                    let _ = app_handle.emit("download-progress", DownloadProgress {
                                        task_id: task_id.clone(),
                                        downloaded: total_size,
                                        total: total_size,
                                        speed: 0.0,
                                        status: "completed".to_string(),
                                        error_msg: None,
                                        error_type: None,
                                    });
                                    Self::update_db_progress(db, &task_id, total_size, total_size).await;
                                    Self::update_db_status(db, &task_id, "completed").await;
                                    Self::update_app_file_size_from_task(db, &task_id, total_size as i64).await;
                                }
                                Err(err_details) => {
                                    Self::emit_error(db, app_handle, &task_id, &err_details, total_size, total_size).await;
                                }
                            }
                        }
                        Err(e) => {
                            let err_details = format!("合并文件失败: {} (任务: {})", e, task_id);
                            Self::emit_error(db, app_handle, &task_id, &err_details, 0, total_size).await;
                        }
                    }
                    return;
                }
            }
        }
    }

    /// Concatenate all part files into the final file and remove parts
    async fn concatenate_parts(
        file_path: &std::path::Path,
        num_threads: usize,
        total_size: u64,
        progress_emitter: Option<(&tauri::AppHandle, &str)>,
    ) -> Result<(), String> {
        let mut final_file = tokio::fs::File::create(file_path)
            .await
            .map_err(|e| format!("无法创建最终文件: {}", e))?;

        for i in 0..num_threads {
            let part_path = std::path::PathBuf::from(format!("{}.part.{}", file_path.display(), i));
            if !part_path.exists() {
                return Err(format!("分段文件 {} 不存在: {}", i, part_path.display()));
            }

            let mut part_file = tokio::fs::File::open(&part_path)
                .await
                .map_err(|e| format!("无法打开分段文件 {}: {}", i, e))?;

            let copied = tokio::io::copy(&mut part_file, &mut final_file)
                .await
                .map_err(|e| format!("合并分段 {} 失败: {}", i, e))?;

            log::info!("Concatenated part {} ({} bytes)", i, copied);

            // Flush part file and close before deleting
            part_file
                .flush()
                .await
                .map_err(|e| format!("刷新分段文件 {} 失败: {}", i, e))?;
            drop(part_file);
            tokio::fs::remove_file(&part_path)
                .await
                .map_err(|e| format!("删除分段文件 {} 失败: {}", i, e))?;

            // Emit progress after each part to keep the UI alive during concatenation
            if let Some((app_handle, task_id)) = progress_emitter {
                let _ = app_handle.emit(
                    "download-progress",
                    DownloadProgress {
                        task_id: task_id.to_string(),
                        downloaded: total_size,
                        total: total_size,
                        speed: 0.0,
                        status: "processing".to_string(),
                        error_msg: None,
                        error_type: None,
                    },
                );
            }
        }

        // Flush and sync the final file to ensure all data is on disk
        final_file
            .flush()
            .await
            .map_err(|e| format!("刷新最终文件失败: {}", e))?;
        final_file
            .sync_all()
            .await
            .map_err(|e| format!("同步最终文件失败: {}", e))?;
        drop(final_file);

        // Verify the final file exists and has the expected size (skip check if total_size is 0)
        if total_size > 0 {
            let metadata = std::fs::metadata(file_path)
                .map_err(|e| format!("无法读取最终文件元数据: {}", e))?;
            let actual_size = metadata.len();
            if actual_size != total_size {
                return Err(format!(
                    "最终文件大小不匹配: 期望 {} bytes, 实际 {} bytes",
                    total_size, actual_size
                ));
            }
            log::info!(
                "Final file size verified: {} bytes (expected {})",
                actual_size,
                total_size
            );
        }

        // Small delay to ensure OS flushes are fully complete
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;

        Ok(())
    }

    /// Emit a failed progress event and update DB error in one call
    async fn emit_error(
        db: &Arc<Mutex<Database>>,
        app_handle: &tauri::AppHandle,
        task_id: &str,
        error_msg: &str,
        downloaded: u64,
        total: u64,
    ) {
        let error_type = DownloadErrorType::from_error_message(error_msg);
        Self::emit_error_with_type(db, app_handle, task_id, error_msg, error_type, downloaded, total).await;
    }

    /// Emit a failed progress event with explicit error type
    async fn emit_error_with_type(
        db: &Arc<Mutex<Database>>,
        app_handle: &tauri::AppHandle,
        task_id: &str,
        error_msg: &str,
        error_type: DownloadErrorType,
        downloaded: u64,
        total: u64,
    ) {
        log::error!("Download error [{}]: {} (task: {})", error_type.user_message(), error_msg, task_id);
        Self::update_db_error(db, task_id, error_msg).await;
        let _ = app_handle.emit(
            "download-progress",
            DownloadProgress {
                task_id: task_id.to_string(),
                downloaded,
                total,
                speed: 0.0,
                status: "failed".to_string(),
                error_msg: Some(error_msg.to_string()),
                error_type: Some(error_type),
            },
        );
    }

    async fn update_db_status(db: &Arc<Mutex<Database>>, task_id: &str, status: &str) {
        let db = db.lock().await;
        let _ = db.update_download_task_status(task_id, status);
    }

    async fn update_db_error(db: &Arc<Mutex<Database>>, task_id: &str, error_message: &str) {
        let db = db.lock().await;
        let _ = db.update_download_task_error(task_id, error_message);
    }

    async fn update_app_file_size_from_task(
        db: &Arc<Mutex<Database>>,
        task_id: &str,
        file_size: i64,
    ) {
        let db = db.lock().await;
        if let Ok(Some(task)) = db.get_download_task_by_id(task_id) {
            let _ = db.update_app_file_size(&task.app_id, file_size);
        }
    }

    async fn update_db_progress(
        db: &Arc<Mutex<Database>>,
        task_id: &str,
        downloaded: u64,
        total: u64,
    ) {
        let db = db.lock().await;
        let _ = db.update_download_task_progress(task_id, downloaded as i64, total as i64);
    }

    /// Verify downloaded file's SHA-256 hash against the app's stored file_hash
    async fn verify_file_hash(
        db: &Arc<Mutex<Database>>,
        task_id: &str,
        file_path: &std::path::Path,
    ) -> Result<(), String> {
        let db = db.lock().await;
        let task = db
            .get_download_task_by_id(task_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "任务未找到".to_string())?;

        let app = db
            .get_app_by_id(&task.app_id)
            .map_err(|e| e.to_string())?
            .ok_or_else(|| "应用未找到".to_string())?;

        let expected_hash = match app.file_hash {
            Some(ref hash) if !hash.is_empty() => hash.clone(),
            _ => return Ok(()), // No hash to verify against
        };
        drop(db);

        let mut file = tokio::fs::File::open(file_path)
            .await
            .map_err(|e| format!("无法打开文件进行校验: {}", e))?;

        let mut hasher = sha2::Sha256::new();
        let mut buffer = [0u8; 8192];
        loop {
            let n = file
                .read(&mut buffer)
                .await
                .map_err(|e| format!("读取文件进行校验失败: {}", e))?;
            if n == 0 {
                break;
            }
            hasher.update(&buffer[..n]);
        }

        let hash_result = hasher.finalize();
        let hash_hex = hex::encode(hash_result);

        if hash_hex.to_lowercase() == expected_hash.to_lowercase() {
            log::info!("File hash verified successfully for task {}", task_id);
            Ok(())
        } else {
            log::error!(
                "File hash mismatch for task {}: expected={}, actual={}",
                task_id,
                expected_hash,
                hash_hex
            );
            Err(format!(
                "文件校验失败: 文件的 SHA-256 哈希值与预期不匹配。下载的文件可能已损坏，请重新下载。"
            ))
        }
    }

    pub async fn pause_download(&mut self, task_id: &str) -> Result<(), String> {
        // Use get() instead of remove() to avoid dropping cancel_tx
        // which would trigger cancel_rx.recv() and cancel the download
        if let Some(active) = self.active_downloads.get(task_id) {
            let _ = active.pause_tx.send(()).await;
        }
        Ok(())
    }

    pub async fn cancel_download(&mut self, task_id: &str) -> Result<(), String> {
        if let Some(active) = self.active_downloads.remove(task_id) {
            let _ = active.cancel_tx.send(()).await;
        }
        Ok(())
    }

    pub fn has_active_downloads(&self) -> bool {
        !self.active_downloads.is_empty()
    }

    pub async fn cancel_all_downloads(&mut self) -> Vec<String> {
        let ids: Vec<String> = self.active_downloads.keys().cloned().collect();
        for id in &ids {
            if let Some(active) = self.active_downloads.remove(id) {
                let _ = active.cancel_tx.send(()).await;
            }
        }
        ids
    }

    pub async fn pause_all_downloads(&mut self) -> Vec<String> {
        let ids: Vec<String> = self.active_downloads.keys().cloned().collect();
        for id in &ids {
            if let Some(active) = self.active_downloads.remove(id) {
                let _ = active.pause_tx.send(()).await;
            }
        }
        ids
    }

    // NOTE: curl subprocess-based download functions have been removed.
    // All downloads now use reqwest with HTTP Range for multi-threaded segmented downloads,
    // which is faster and more reliable than spawning curl subprocesses.
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_download_progress_serialization() {
        let progress = DownloadProgress {
            task_id: "task-1".to_string(),
            downloaded: 1024,
            total: 4096,
            speed: 512.0,
            status: "downloading".to_string(),
            error_msg: None,
            error_type: None,
        };

        let serialized = serde_json::to_string(&progress).unwrap();
        assert!(serialized.contains("\"task_id\":\"task-1\""));
        assert!(serialized.contains("\"downloaded\":1024"));
        assert!(serialized.contains("\"total\":4096"));
        assert!(serialized.contains("\"speed\":512.0"));
        assert!(serialized.contains("\"status\":\"downloading\""));
    }

    #[test]
    fn test_download_progress_deserialization() {
        let json = r#"{
                "task_id": "task-2",
                "downloaded": 2048,
                "total": 8192,
                "speed": 1024.0,
                "status": "completed"
            }"#;

        let progress: DownloadProgress = serde_json::from_str(json).unwrap();
        assert_eq!(progress.task_id, "task-2");
        assert_eq!(progress.downloaded, 2048);
        assert_eq!(progress.total, 8192);
        assert_eq!(progress.speed, 1024.0);
        assert_eq!(progress.status, "completed");
    }

    #[test]
    fn test_download_progress_zero_values() {
        let progress = DownloadProgress {
            task_id: "task-3".to_string(),
            downloaded: 0,
            total: 0,
            speed: 0.0,
            status: "pending".to_string(),
            error_msg: None,
            error_type: None,
        };

        assert_eq!(progress.downloaded, 0);
        assert_eq!(progress.total, 0);
        assert_eq!(progress.speed, 0.0);
    }

    #[test]
    fn test_download_progress_different_statuses() {
        let statuses = [
            "pending",
            "downloading",
            "paused",
            "completed",
            "failed",
            "cancelled",
        ];

        for status in statuses {
            let progress = DownloadProgress {
                task_id: format!("task-{}", status),
                downloaded: 0,
                total: 100,
                speed: 0.0,
                status: status.to_string(),
                error_msg: None,
                error_type: None,
            };

            assert_eq!(progress.status, *status);
        }
    }
}
