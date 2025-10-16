use crate::download_manager::DownloadManager;
use crate::download_task::Download;
use std::sync::Arc;
use tauri::State;

pub struct AppState {
    pub download_manager: Arc<DownloadManager>,
}

#[tauri::command]
pub async fn add_download(
    url: String,
    filename: Option<String>,
    state: State<'_, AppState>,
) -> Result<Download, String> {
    state.download_manager.add_download(url, filename).await
}

#[tauri::command]
pub async fn start_download(id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.download_manager.start_download(id).await
}

#[tauri::command]
pub async fn pause_download(id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.download_manager.pause_download(id).await
}

#[tauri::command]
pub async fn resume_download(id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.download_manager.resume_download(id).await
}

#[tauri::command]
pub async fn cancel_download(id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.download_manager.cancel_download(id).await
}

#[tauri::command]
pub async fn get_all_downloads(state: State<'_, AppState>) -> Result<Vec<Download>, String> {
    state.download_manager.get_all_downloads().await
}

#[tauri::command]
pub async fn delete_download(id: String, state: State<'_, AppState>) -> Result<(), String> {
    state.download_manager.delete_download(id).await
}

#[tauri::command]
pub async fn open_file_location(id: String, state: State<'_, AppState>) -> Result<(), String> {
    use std::path::Path;

    // Get download from database to get file path
    let downloads = state.download_manager.get_all_downloads().await?;
    let download = downloads.iter().find(|d| d.id == id)
        .ok_or_else(|| "Download not found".to_string())?;

    let path = Path::new(&download.file_path);

    if let Some(parent) = path.parent() {
        #[cfg(target_os = "windows")]
        {
            std::process::Command::new("explorer")
                .arg(parent)
                .spawn()
                .map_err(|e| format!("Failed to open folder: {}", e))?;
        }

        #[cfg(target_os = "macos")]
        {
            std::process::Command::new("open")
                .arg(parent)
                .spawn()
                .map_err(|e| format!("Failed to open folder: {}", e))?;
        }

        #[cfg(target_os = "linux")]
        {
            std::process::Command::new("xdg-open")
                .arg(parent)
                .spawn()
                .map_err(|e| format!("Failed to open folder: {}", e))?;
        }

        Ok(())
    } else {
        Err("Invalid file path".to_string())
    }
}
