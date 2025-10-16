use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::PathBuf;
use std::time::Instant;
use tokio::fs::File;
use tokio::io::AsyncWriteExt;

/// Represents a single download
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Download {
    pub id: String,
    pub url: String,
    pub filename: String,
    pub file_path: String,
    pub total_size: Option<u64>,
    pub downloaded_size: u64,
    pub status: DownloadStatus,
    pub created_at: i64,
    pub updated_at: i64,
    pub error_message: Option<String>,
}

/// Download status enum
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DownloadStatus {
    Pending,
    Downloading,
    Paused,
    Completed,
    Failed,
    Cancelled,
}

impl DownloadStatus {
    pub fn from_string(s: &str) -> Self {
        match s {
            "Pending" => DownloadStatus::Pending,
            "Downloading" => DownloadStatus::Downloading,
            "Paused" => DownloadStatus::Paused,
            "Completed" => DownloadStatus::Completed,
            "Failed" => DownloadStatus::Failed,
            "Cancelled" => DownloadStatus::Cancelled,
            _ => DownloadStatus::Pending,
        }
    }
}

impl fmt::Display for DownloadStatus {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            DownloadStatus::Pending => write!(f, "Pending"),
            DownloadStatus::Downloading => write!(f, "Downloading"),
            DownloadStatus::Paused => write!(f, "Paused"),
            DownloadStatus::Completed => write!(f, "Completed"),
            DownloadStatus::Failed => write!(f, "Failed"),
            DownloadStatus::Cancelled => write!(f, "Cancelled"),
        }
    }
}

/// Progress information for a download
#[derive(Debug, Clone, Serialize)]
pub struct DownloadProgress {
    pub id: String,
    pub downloaded: u64,
    pub total: Option<u64>,
    pub speed: u64,        // bytes per second
    pub eta: Option<u64>,  // seconds remaining
}

/// Status change event
#[derive(Debug, Clone, Serialize)]
pub struct DownloadStatusEvent {
    pub id: String,
    pub status: String,
    pub error: Option<String>,
}

/// Download a file with progress tracking
pub async fn download_file(
    download: &mut Download,
    should_cancel: std::sync::Arc<tokio::sync::RwLock<bool>>,
    progress_callback: impl Fn(DownloadProgress) + Send + 'static,
) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("Failed to create HTTP client: {}", e))?;

    // Check if we're resuming a download
    let start_byte = download.downloaded_size;

    // Build request with Range header if resuming
    let mut request = client.get(&download.url);
    if start_byte > 0 {
        request = request.header("Range", format!("bytes={}-", start_byte));
    }

    // Send request
    let response = request
        .send()
        .await
        .map_err(|e| format!("Failed to send request: {}", e))?;

    // Check if server supports range requests
    let supports_resume = response.status() == 206 || start_byte == 0;
    if start_byte > 0 && !supports_resume {
        return Err("Server does not support resume".to_string());
    }

    // Get total size from Content-Length header
    if download.total_size.is_none() {
        if let Some(content_length) = response.content_length() {
            download.total_size = Some(content_length + start_byte);
        }
    }

    // Open file for writing (append mode if resuming)
    let path = PathBuf::from(&download.file_path);
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| format!("Failed to create directory: {}", e))?;
    }

    let mut file = if start_byte > 0 {
        File::options()
            .append(true)
            .open(&path)
            .await
            .map_err(|e| format!("Failed to open file: {}", e))?
    } else {
        File::create(&path)
            .await
            .map_err(|e| format!("Failed to create file: {}", e))?
    };

    // Download with progress tracking
    let mut stream = response.bytes_stream();
    let mut downloaded = download.downloaded_size;
    let mut last_update = Instant::now();
    let mut last_downloaded = downloaded;

    use futures::StreamExt;

    while let Some(chunk_result) = stream.next().await {
        // Check if download should be cancelled
        if *should_cancel.read().await {
            return Err("Download cancelled".to_string());
        }

        let chunk = chunk_result.map_err(|e| format!("Failed to read chunk: {}", e))?;

        file.write_all(&chunk)
            .await
            .map_err(|e| format!("Failed to write to file: {}", e))?;

        downloaded += chunk.len() as u64;
        download.downloaded_size = downloaded;

        // Update progress every 500ms
        if last_update.elapsed().as_millis() >= 500 {
            let elapsed_secs = last_update.elapsed().as_secs_f64();
            let bytes_since_last = downloaded - last_downloaded;
            let speed = if elapsed_secs > 0.0 {
                (bytes_since_last as f64 / elapsed_secs) as u64
            } else {
                0
            };

            let eta = if let Some(total) = download.total_size {
                if speed > 0 {
                    Some((total - downloaded) / speed)
                } else {
                    None
                }
            } else {
                None
            };

            progress_callback(DownloadProgress {
                id: download.id.clone(),
                downloaded,
                total: download.total_size,
                speed,
                eta,
            });

            last_update = Instant::now();
            last_downloaded = downloaded;
        }
    }

    // Flush file to disk
    file.flush()
        .await
        .map_err(|e| format!("Failed to flush file: {}", e))?;

    // Send final progress update
    progress_callback(DownloadProgress {
        id: download.id.clone(),
        downloaded,
        total: download.total_size,
        speed: 0,
        eta: Some(0),
    });

    Ok(())
}
