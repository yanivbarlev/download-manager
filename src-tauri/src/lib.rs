mod database;
mod download_task;
mod download_manager;
mod commands;

use commands::AppState;
use download_manager::DownloadManager;
use std::sync::Arc;
use tauri::{Emitter, Manager};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Initialize database (create tables if they don't exist)
    let _db_conn = database::init_database()
        .expect("Failed to initialize database");

    // Get database path
    let mut db_path = dirs::data_dir().unwrap_or_else(|| std::path::PathBuf::from("."));
    db_path.push("download-manager");
    std::fs::create_dir_all(&db_path).ok();
    db_path.push("downloads.db");

    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(move |app| {
            let app_handle_progress = app.handle().clone();
            let app_handle_status = app.handle().clone();

            // Create download manager with callbacks that emit Tauri events
            let download_manager = DownloadManager::new(
                db_path.to_string_lossy().to_string(),
                3, // Max 3 concurrent downloads
                move |progress| {
                    // Emit progress event to frontend
                    let _ = app_handle_progress.emit("download-progress", &progress);
                },
                move |status_event| {
                    // Emit status change event to frontend
                    let _ = app_handle_status.emit("download-status", &status_event);
                },
            );

            // Create app state
            let state = AppState {
                download_manager: Arc::new(download_manager),
            };

            app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::add_download,
            commands::start_download,
            commands::pause_download,
            commands::resume_download,
            commands::cancel_download,
            commands::get_all_downloads,
            commands::delete_download,
            commands::open_file_location,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
