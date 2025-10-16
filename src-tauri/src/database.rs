use rusqlite::{Connection, Result};
use std::path::PathBuf;

use crate::download_task::{Download, DownloadStatus};

/// Initialize the database connection and create tables if they don't exist
pub fn init_database() -> Result<Connection> {
    let db_path = get_database_path();
    let conn = Connection::open(db_path)?;

    // Create downloads table
    conn.execute(
        "CREATE TABLE IF NOT EXISTS downloads (
            id TEXT PRIMARY KEY,
            url TEXT NOT NULL,
            filename TEXT NOT NULL,
            file_path TEXT NOT NULL,
            total_size INTEGER,
            downloaded_size INTEGER DEFAULT 0,
            status TEXT NOT NULL,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            error_message TEXT
        )",
        [],
    )?;

    Ok(conn)
}

/// Get the path to the database file
fn get_database_path() -> PathBuf {
    let mut path = dirs::data_dir().unwrap_or_else(|| PathBuf::from("."));
    path.push("download-manager");
    std::fs::create_dir_all(&path).ok();
    path.push("downloads.db");
    path
}

/// Insert a new download into the database
pub fn insert_download(conn: &Connection, download: &Download) -> Result<()> {
    conn.execute(
        "INSERT INTO downloads (id, url, filename, file_path, total_size, downloaded_size, status, created_at, updated_at, error_message)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        rusqlite::params![
            download.id,
            download.url,
            download.filename,
            download.file_path,
            download.total_size,
            download.downloaded_size,
            download.status.to_string(),
            download.created_at,
            download.updated_at,
            download.error_message,
        ],
    )?;
    Ok(())
}

/// Update an existing download in the database
pub fn update_download(conn: &Connection, download: &Download) -> Result<()> {
    conn.execute(
        "UPDATE downloads SET
            url = ?2,
            filename = ?3,
            file_path = ?4,
            total_size = ?5,
            downloaded_size = ?6,
            status = ?7,
            updated_at = ?8,
            error_message = ?9
         WHERE id = ?1",
        rusqlite::params![
            download.id,
            download.url,
            download.filename,
            download.file_path,
            download.total_size,
            download.downloaded_size,
            download.status.to_string(),
            download.updated_at,
            download.error_message,
        ],
    )?;
    Ok(())
}

/// Get a download by ID
pub fn get_download(conn: &Connection, id: &str) -> Result<Download> {
    let mut stmt = conn.prepare(
        "SELECT id, url, filename, file_path, total_size, downloaded_size, status, created_at, updated_at, error_message
         FROM downloads WHERE id = ?1"
    )?;

    let download = stmt.query_row([id], |row| {
        Ok(Download {
            id: row.get(0)?,
            url: row.get(1)?,
            filename: row.get(2)?,
            file_path: row.get(3)?,
            total_size: row.get(4)?,
            downloaded_size: row.get(5)?,
            status: DownloadStatus::from_string(&row.get::<_, String>(6)?),
            created_at: row.get(7)?,
            updated_at: row.get(8)?,
            error_message: row.get(9)?,
        })
    })?;

    Ok(download)
}

/// Get all downloads from the database
pub fn get_all_downloads(conn: &Connection) -> Result<Vec<Download>> {
    let mut stmt = conn.prepare(
        "SELECT id, url, filename, file_path, total_size, downloaded_size, status, created_at, updated_at, error_message
         FROM downloads ORDER BY created_at DESC"
    )?;

    let downloads = stmt.query_map([], |row| {
        Ok(Download {
            id: row.get(0)?,
            url: row.get(1)?,
            filename: row.get(2)?,
            file_path: row.get(3)?,
            total_size: row.get(4)?,
            downloaded_size: row.get(5)?,
            status: DownloadStatus::from_string(&row.get::<_, String>(6)?),
            created_at: row.get(7)?,
            updated_at: row.get(8)?,
            error_message: row.get(9)?,
        })
    })?
    .collect::<Result<Vec<_>>>()?;

    Ok(downloads)
}

/// Delete a download from the database
pub fn delete_download(conn: &Connection, id: &str) -> Result<()> {
    conn.execute("DELETE FROM downloads WHERE id = ?1", [id])?;
    Ok(())
}
