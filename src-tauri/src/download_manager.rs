use crate::database;
use crate::download_task::{download_file, Download, DownloadProgress, DownloadStatus, DownloadStatusEvent};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;
use tokio::task::JoinHandle;
use uuid::Uuid;

pub struct DownloadManager {
    db_path: String,
    active_downloads: Arc<RwLock<HashMap<String, JoinHandle<()>>>>,
    cancel_flags: Arc<RwLock<HashMap<String, Arc<RwLock<bool>>>>>,
    max_concurrent: usize,
    progress_callback: Arc<dyn Fn(DownloadProgress) + Send + Sync>,
    status_callback: Arc<dyn Fn(DownloadStatusEvent) + Send + Sync>,
}

impl DownloadManager {
    pub fn new(
        db_path: String,
        max_concurrent: usize,
        progress_callback: impl Fn(DownloadProgress) + Send + Sync + 'static,
        status_callback: impl Fn(DownloadStatusEvent) + Send + Sync + 'static,
    ) -> Self {
        Self {
            db_path,
            active_downloads: Arc::new(RwLock::new(HashMap::new())),
            cancel_flags: Arc::new(RwLock::new(HashMap::new())),
            max_concurrent,
            progress_callback: Arc::new(progress_callback),
            status_callback: Arc::new(status_callback),
        }
    }

    fn get_db_connection(&self) -> Result<rusqlite::Connection, String> {
        rusqlite::Connection::open(&self.db_path)
            .map_err(|e| format!("Failed to open database: {}", e))
    }

    /// Add a new download
    pub async fn add_download(&self, url: String, filename: Option<String>) -> Result<Download, String> {
        // Generate unique ID
        let id = Uuid::new_v4().to_string();

        // Determine filename
        let filename = filename.unwrap_or_else(|| {
            url.split('/')
                .last()
                .and_then(|s| {
                    let s = s.split('?').next().unwrap_or(s);
                    if s.is_empty() {
                        None
                    } else {
                        Some(s.to_string())
                    }
                })
                .unwrap_or_else(|| format!("download_{}", Uuid::new_v4()))
        });

        // Get download directory (user's Downloads folder)
        let download_dir = dirs::download_dir().unwrap_or_else(|| PathBuf::from("."));
        let file_path = download_dir.join(&filename);

        // Create download object
        let now = chrono::Utc::now().timestamp();
        let download = Download {
            id: id.clone(),
            url,
            filename,
            file_path: file_path.to_string_lossy().to_string(),
            total_size: None,
            downloaded_size: 0,
            status: DownloadStatus::Pending,
            created_at: now,
            updated_at: now,
            error_message: None,
        };

        // Save to database
        let conn = self.get_db_connection()?;
        database::insert_download(&conn, &download)
            .map_err(|e| format!("Failed to insert download: {}", e))?;

        Ok(download)
    }

    /// Start a download
    pub async fn start_download(&self, id: String) -> Result<(), String> {
        // Check if already downloading
        let active = self.active_downloads.read().await;
        if active.contains_key(&id) {
            return Err("Download already active".to_string());
        }
        drop(active);

        // Check concurrent limit
        let active_count = self.active_downloads.read().await.len();
        if active_count >= self.max_concurrent {
            return Err(format!("Maximum concurrent downloads ({}) reached", self.max_concurrent));
        }

        // Get download from database
        let conn = self.get_db_connection()?;
        let mut download = database::get_download(&conn, &id)
            .map_err(|e| format!("Failed to get download: {}", e))?;

        // Update status to downloading
        download.status = DownloadStatus::Downloading;
        download.updated_at = chrono::Utc::now().timestamp();

        database::update_download(&conn, &download)
            .map_err(|e| format!("Failed to update download: {}", e))?;

        // Create cancel flag
        let cancel_flag = Arc::new(RwLock::new(false));
        self.cancel_flags.write().await.insert(id.clone(), cancel_flag.clone());

        // Spawn download task
        let db_path = self.db_path.clone();
        let progress_callback = self.progress_callback.clone();
        let status_callback = self.status_callback.clone();
        let cancel_flags = self.cancel_flags.clone();
        let active_downloads = self.active_downloads.clone();

        let handle = tokio::spawn(async move {
            let result = download_file(&mut download, cancel_flag, move |progress| {
                progress_callback(progress);
            })
            .await;

            // Update download status based on result
            download.updated_at = chrono::Utc::now().timestamp();
            match result {
                Ok(_) => {
                    download.status = DownloadStatus::Completed;
                    download.error_message = None;
                }
                Err(e) => {
                    if e.contains("cancelled") {
                        download.status = DownloadStatus::Cancelled;
                    } else {
                        download.status = DownloadStatus::Failed;
                    }
                    download.error_message = Some(e);
                }
            }

            // Emit status change event
            status_callback(DownloadStatusEvent {
                id: download.id.clone(),
                status: download.status.to_string(),
                error: download.error_message.clone(),
            });

            // Save final state to database
            if let Ok(conn) = rusqlite::Connection::open(&db_path) {
                let _ = database::update_download(&conn, &download);
            }

            // Clean up
            cancel_flags.write().await.remove(&download.id);
            active_downloads.write().await.remove(&download.id);
        });

        // Store handle
        self.active_downloads.write().await.insert(id, handle);

        Ok(())
    }

    /// Pause a download
    pub async fn pause_download(&self, id: String) -> Result<(), String> {
        // Set cancel flag
        if let Some(cancel_flag) = self.cancel_flags.read().await.get(&id) {
            *cancel_flag.write().await = true;
        }

        // Wait for task to finish
        if let Some(handle) = self.active_downloads.write().await.remove(&id) {
            let _ = handle.await;
        }

        // Update status in database
        let conn = self.get_db_connection()?;
        let mut download = database::get_download(&conn, &id)
            .map_err(|e| format!("Failed to get download: {}", e))?;

        download.status = DownloadStatus::Paused;
        download.updated_at = chrono::Utc::now().timestamp();
        database::update_download(&conn, &download)
            .map_err(|e| format!("Failed to update download: {}", e))?;

        Ok(())
    }

    /// Resume a paused download
    pub async fn resume_download(&self, id: String) -> Result<(), String> {
        self.start_download(id).await
    }

    /// Cancel a download
    pub async fn cancel_download(&self, id: String) -> Result<(), String> {
        // Set cancel flag
        if let Some(cancel_flag) = self.cancel_flags.read().await.get(&id) {
            *cancel_flag.write().await = true;
        }

        // Wait for task to finish
        if let Some(handle) = self.active_downloads.write().await.remove(&id) {
            let _ = handle.await;
        }

        // Update status in database
        let conn = self.get_db_connection()?;
        let mut download = database::get_download(&conn, &id)
            .map_err(|e| format!("Failed to get download: {}", e))?;

        download.status = DownloadStatus::Cancelled;
        download.updated_at = chrono::Utc::now().timestamp();
        database::update_download(&conn, &download)
            .map_err(|e| format!("Failed to update download: {}", e))?;

        // Delete partial file if it exists
        let _ = tokio::fs::remove_file(&download.file_path).await;

        Ok(())
    }

    /// Get all downloads
    pub async fn get_all_downloads(&self) -> Result<Vec<Download>, String> {
        let conn = self.get_db_connection()?;
        database::get_all_downloads(&conn)
            .map_err(|e| format!("Failed to get downloads: {}", e))
    }

    /// Delete a download
    pub async fn delete_download(&self, id: String) -> Result<(), String> {
        // Cancel if active
        if self.active_downloads.read().await.contains_key(&id) {
            self.cancel_download(id.clone()).await?;
        }

        // Delete from database
        let conn = self.get_db_connection()?;
        database::delete_download(&conn, &id)
            .map_err(|e| format!("Failed to delete download: {}", e))?;

        Ok(())
    }
}
