# Technical Implementation Specification
## Lightweight Desktop Download Manager

**Document Type:** Technical Specification / Implementation Plan
**Target:** Claude Code (AI coding assistant)
**Skill Level Required:** Minimal - Claude Code handles all implementation

---

## Project Overview

Build a lightweight, cross-platform desktop download manager optimized for maximum installation completion rate.

**Business Goal:** Maximize completed installations (pay-per-install revenue model)

**Technical Constraints:**
- Installer size: ≤10MB
- Installation time: <30 seconds  
- No admin rights required
- First launch: <2 seconds
- Cross-platform: Windows, macOS, Linux

---

## Technology Stack

### Framework: Tauri 1.5+
**Rationale:** 
- Small bundle size (3-8MB typical)
- Cross-platform support
- Rust backend (performance + safety)
- Web frontend (HTML/CSS/JS - easy to build)
- Native installers for all platforms

### Backend: Rust
- **HTTP Client:** `reqwest` with streaming support
- **Async Runtime:** `tokio`
- **Serialization:** `serde` + `serde_json`
- **Database:** `rusqlite` (SQLite for persistence)
- **File I/O:** `tokio::fs`

### Frontend: Vanilla JavaScript
- **No frameworks** (React/Vue/Svelte add size)
- Plain HTML5 + CSS3 + ES6 JavaScript
- Modern CSS (Grid/Flexbox)
- Tauri IPC for backend communication

### Build Tools
- **Tauri CLI:** Latest stable
- **Rust:** 1.70+ (stable channel)
- **Node.js:** 18+ (for Tauri build tools)

---

## Project Structure

```
download-manager/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs                 # Entry point
│   │   ├── download_manager.rs     # Download engine
│   │   ├── download_task.rs        # Single download logic
│   │   ├── database.rs             # SQLite persistence
│   │   ├── commands.rs             # Tauri IPC commands
│   │   └── utils.rs                # Helper functions
│   ├── Cargo.toml                  # Rust dependencies
│   ├── tauri.conf.json             # Tauri configuration
│   └── icons/                      # App icons (all sizes)
├── src/
│   ├── index.html                  # Main UI
│   ├── styles.css                  # Styling
│   ├── app.js                      # Frontend logic
│   └── assets/
│       └── icons/                  # UI icons
├── package.json                    # Node dependencies
└── README.md                       # Documentation
```

---

## Implementation Plan

### PHASE 1: Project Setup

#### Task 1.1: Initialize Tauri Project
```bash
# Commands to run:
npm create tauri-app@latest

# Configuration when prompted:
- Project name: download-manager
- Choose package manager: npm
- Choose UI template: Vanilla
- Choose UI flavor: TypeScript? No (use JavaScript)
```

#### Task 1.2: Configure Tauri
**File:** `src-tauri/tauri.conf.json`

Key configurations:
```json
{
  "package": {
    "productName": "Download Manager",
    "version": "1.0.0"
  },
  "tauri": {
    "bundle": {
      "identifier": "com.downloadmanager.app",
      "targets": ["msi", "dmg", "deb", "appimage"],
      "icon": [
        "icons/32x32.png",
        "icons/128x128.png",
        "icons/128x128@2x.png",
        "icons/icon.icns",
        "icons/icon.ico"
      ],
      "windows": {
        "wix": {
          "language": "en-US"
        }
      }
    },
    "security": {
      "csp": "default-src 'self'; style-src 'self' 'unsafe-inline'"
    },
    "updater": {
      "active": false
    },
    "windows": [
      {
        "title": "Download Manager",
        "width": 900,
        "height": 600,
        "minWidth": 700,
        "minHeight": 500,
        "resizable": true,
        "fullscreen": false
      }
    ]
  }
}
```

#### Task 1.3: Add Rust Dependencies
**File:** `src-tauri/Cargo.toml`

Add to `[dependencies]`:
```toml
tauri = { version = "1.5", features = ["shell-open"] }
serde = { version = "1.0", features = ["derive"] }
serde_json = "1.0"
tokio = { version = "1.35", features = ["full"] }
reqwest = { version = "0.11", features = ["stream"] }
rusqlite = { version = "0.30", features = ["bundled"] }
futures = "0.3"
uuid = { version = "1.6", features = ["v4", "serde"] }
chrono = { version = "0.4", features = ["serde"] }
```

**Acceptance Criteria:**
- Project compiles: `cargo build` in src-tauri/ succeeds
- Dev server runs: `npm run tauri dev` opens window
- No errors in console

---

### PHASE 2: Backend - Download Engine

#### Task 2.1: Database Schema
**File:** `src-tauri/src/database.rs`

Create SQLite schema:
```sql
CREATE TABLE IF NOT EXISTS downloads (
    id TEXT PRIMARY KEY,
    url TEXT NOT NULL,
    filename TEXT NOT NULL,
    file_path TEXT NOT NULL,
    total_size INTEGER,
    downloaded_size INTEGER DEFAULT 0,
    status TEXT NOT NULL,  -- 'pending', 'downloading', 'paused', 'completed', 'failed', 'cancelled'
    created_at INTEGER NOT NULL,
    updated_at INTEGER NOT NULL,
    error_message TEXT
);
```

**Functions to implement:**
- `init_database() -> Result<Connection>`
- `insert_download(download: &Download) -> Result<()>`
- `update_download(id: &str, download: &Download) -> Result<()>`
- `get_download(id: &str) -> Result<Download>`
- `get_all_downloads() -> Result<Vec<Download>>`
- `delete_download(id: &str) -> Result<()>`

#### Task 2.2: Download Task Structure
**File:** `src-tauri/src/download_task.rs`

Define data structures:
```rust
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

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum DownloadStatus {
    Pending,
    Downloading,
    Paused,
    Completed,
    Failed,
    Cancelled,
}
```

**Functions to implement:**
```rust
// Start downloading a file
async fn download_file(
    download: &mut Download,
    tx: mpsc::Sender<DownloadProgress>
) -> Result<(), Error>

// Support pause by storing byte range
// Support resume using HTTP Range header

// Progress reporting structure
pub struct DownloadProgress {
    pub id: String,
    pub downloaded: u64,
    pub total: Option<u64>,
    pub speed: u64,  // bytes per second
    pub eta: Option<u64>,  // seconds remaining
}
```

**Key Implementation Details:**
- Use `reqwest::Client` with connection pooling
- Check for `Accept-Ranges: bytes` header support
- Use `Range: bytes=START-END` header for resume
- Stream response body: `response.bytes_stream()`
- Write chunks to file using `tokio::fs::File`
- Update progress every 500ms (not every chunk)
- Handle network errors with retry logic (max 3 retries)

#### Task 2.3: Download Manager
**File:** `src-tauri/src/download_manager.rs`

Core manager that orchestrates downloads:
```rust
pub struct DownloadManager {
    active_downloads: Arc<Mutex<HashMap<String, JoinHandle<()>>>>,
    database: Arc<Mutex<Connection>>,
    max_concurrent: usize,
}

impl DownloadManager {
    pub fn new(max_concurrent: usize) -> Self
    
    pub async fn add_download(
        &self,
        url: String,
        save_path: String
    ) -> Result<Download, Error>
    
    pub async fn start_download(&self, id: String) -> Result<(), Error>
    
    pub async fn pause_download(&self, id: String) -> Result<(), Error>
    
    pub async fn resume_download(&self, id: String) -> Result<(), Error>
    
    pub async fn cancel_download(&self, id: String) -> Result<(), Error>
    
    pub async fn get_all_downloads(&self) -> Result<Vec<Download>, Error>
    
    pub async fn delete_download(&self, id: String) -> Result<(), Error>
}
```

**Concurrency Logic:**
- Maintain queue of pending downloads
- When slot available (< max_concurrent), start next download
- Use `tokio::spawn` for each download task
- Store `JoinHandle` to control tasks

#### Task 2.4: Tauri Commands (IPC Bridge)
**File:** `src-tauri/src/commands.rs`

Create Tauri commands that frontend can call:
```rust
#[tauri::command]
async fn add_download(
    url: String,
    filename: String,
    state: State<'_, AppState>
) -> Result<Download, String>

#[tauri::command]
async fn start_download(
    id: String,
    state: State<'_, AppState>
) -> Result<(), String>

#[tauri::command]
async fn pause_download(
    id: String,
    state: State<'_, AppState>
) -> Result<(), String>

#[tauri::command]
async fn resume_download(
    id: String,
    state: State<'_, AppState>
) -> Result<(), String>

#[tauri::command]
async fn cancel_download(
    id: String,
    state: State<'_, AppState>
) -> Result<(), String>

#[tauri::command]
async fn get_all_downloads(
    state: State<'_, AppState>
) -> Result<Vec<Download>, String>

#[tauri::command]
async fn delete_download(
    id: String,
    state: State<'_, AppState>
) -> Result<(), String>

#[tauri::command]
async fn open_file_location(file_path: String) -> Result<(), String>
```

#### Task 2.5: Main Application Setup
**File:** `src-tauri/src/main.rs`

Wire everything together:
```rust
use tauri::Manager;

pub struct AppState {
    download_manager: Arc<DownloadManager>,
}

fn main() {
    // Initialize database
    let db = database::init_database().expect("Failed to init database");
    
    // Create download manager
    let manager = DownloadManager::new(3); // Max 3 concurrent downloads
    
    // Create app state
    let state = AppState {
        download_manager: Arc::new(manager),
    };
    
    tauri::Builder::default()
        .manage(state)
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
        .setup(|app| {
            // Setup progress event emitter
            let app_handle = app.handle();
            // Spawn task to emit progress updates
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

**Acceptance Criteria:**
- All Rust code compiles without errors
- Can add download (URL → database)
- Can start/pause/resume/cancel downloads
- Progress updates work
- Downloads persist across app restart
- Multiple concurrent downloads work

---

### PHASE 3: Frontend - User Interface

#### Task 3.1: HTML Structure
**File:** `src/index.html`

```html
<!DOCTYPE html>
<html lang="en">
<head>
    <meta charset="UTF-8">
    <meta name="viewport" content="width=device-width, initial-scale=1.0">
    <title>Download Manager</title>
    <link rel="stylesheet" href="styles.css">
</head>
<body>
    <!-- Header -->
    <header class="header">
        <h1>Download Manager</h1>
        <div class="header-actions">
            <button id="add-download-btn" class="btn-primary">
                + Add Download
            </button>
            <button id="settings-btn" class="btn-icon">⚙️</button>
        </div>
    </header>

    <!-- Main Content -->
    <main class="main-content">
        <!-- Tabs -->
        <div class="tabs">
            <button class="tab active" data-tab="active">Active</button>
            <button class="tab" data-tab="completed">Completed</button>
        </div>

        <!-- Download List -->
        <div class="download-list" id="download-list">
            <!-- Downloads will be inserted here dynamically -->
        </div>

        <!-- Empty State -->
        <div class="empty-state" id="empty-state">
            <p>No downloads yet</p>
            <button class="btn-secondary" onclick="document.getElementById('add-download-btn').click()">
                Add Your First Download
            </button>
        </div>
    </main>

    <!-- Add Download Modal -->
    <div class="modal" id="add-download-modal">
        <div class="modal-content">
            <h2>Add Download</h2>
            <form id="add-download-form">
                <div class="form-group">
                    <label>URL</label>
                    <input type="url" id="download-url" required placeholder="https://example.com/file.zip">
                </div>
                <div class="form-group">
                    <label>Filename</label>
                    <input type="text" id="download-filename" placeholder="Auto-detected from URL">
                </div>
                <div class="form-actions">
                    <button type="button" class="btn-secondary" id="cancel-modal">Cancel</button>
                    <button type="submit" class="btn-primary">Add Download</button>
                </div>
            </form>
        </div>
    </div>

    <!-- Settings Modal -->
    <div class="modal" id="settings-modal">
        <div class="modal-content">
            <h2>Settings</h2>
            <div class="form-group">
                <label>Download Directory</label>
                <input type="text" id="download-dir" readonly>
                <button class="btn-secondary">Choose Folder</button>
            </div>
            <div class="form-group">
                <label>Max Concurrent Downloads</label>
                <select id="max-concurrent">
                    <option value="1">1</option>
                    <option value="2">2</option>
                    <option value="3" selected>3</option>
                    <option value="4">4</option>
                    <option value="5">5</option>
                </select>
            </div>
            <div class="form-actions">
                <button class="btn-primary" id="close-settings">Close</button>
            </div>
        </div>
    </div>

    <script src="app.js"></script>
</body>
</html>
```

#### Task 3.2: CSS Styling
**File:** `src/styles.css`

Create modern, clean design:
```css
/* Design Requirements:
- Modern, professional look
- Clean, uncluttered interface
- Good contrast and readability
- Responsive layout
- Smooth animations
- Dark theme (easier on eyes)
*/

* {
    margin: 0;
    padding: 0;
    box-sizing: border-box;
}

:root {
    --primary-color: #3b82f6;
    --secondary-color: #6b7280;
    --success-color: #10b981;
    --danger-color: #ef4444;
    --warning-color: #f59e0b;
    
    --bg-primary: #1f2937;
    --bg-secondary: #111827;
    --bg-tertiary: #374151;
    
    --text-primary: #f9fafb;
    --text-secondary: #d1d5db;
    
    --border-color: #374151;
    --shadow: 0 4px 6px rgba(0, 0, 0, 0.3);
}

body {
    font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', sans-serif;
    background: var(--bg-primary);
    color: var(--text-primary);
    height: 100vh;
    display: flex;
    flex-direction: column;
}

/* Header */
.header {
    background: var(--bg-secondary);
    padding: 1rem 1.5rem;
    display: flex;
    justify-content: space-between;
    align-items: center;
    border-bottom: 1px solid var(--border-color);
}

.header h1 {
    font-size: 1.5rem;
    font-weight: 600;
}

.header-actions {
    display: flex;
    gap: 0.75rem;
}

/* Buttons */
.btn-primary {
    background: var(--primary-color);
    color: white;
    border: none;
    padding: 0.625rem 1.25rem;
    border-radius: 0.375rem;
    font-size: 0.875rem;
    font-weight: 500;
    cursor: pointer;
    transition: all 0.2s;
}

.btn-primary:hover {
    background: #2563eb;
    transform: translateY(-1px);
}

.btn-secondary {
    background: var(--bg-tertiary);
    color: var(--text-primary);
    border: 1px solid var(--border-color);
    padding: 0.625rem 1.25rem;
    border-radius: 0.375rem;
    font-size: 0.875rem;
    cursor: pointer;
    transition: all 0.2s;
}

/* Tabs */
.tabs {
    display: flex;
    gap: 0.5rem;
    padding: 1rem 1.5rem 0;
}

.tab {
    background: transparent;
    border: none;
    color: var(--text-secondary);
    padding: 0.5rem 1rem;
    cursor: pointer;
    border-bottom: 2px solid transparent;
    font-size: 0.875rem;
}

.tab.active {
    color: var(--primary-color);
    border-bottom-color: var(--primary-color);
}

/* Download List */
.download-list {
    padding: 1rem 1.5rem;
    flex: 1;
    overflow-y: auto;
}

.download-item {
    background: var(--bg-secondary);
    border: 1px solid var(--border-color);
    border-radius: 0.5rem;
    padding: 1rem;
    margin-bottom: 0.75rem;
}

.download-header {
    display: flex;
    justify-content: space-between;
    align-items: center;
    margin-bottom: 0.75rem;
}

.download-filename {
    font-weight: 500;
    font-size: 0.875rem;
}

.download-actions {
    display: flex;
    gap: 0.5rem;
}

.btn-icon {
    background: var(--bg-tertiary);
    border: none;
    color: var(--text-primary);
    width: 2rem;
    height: 2rem;
    border-radius: 0.25rem;
    cursor: pointer;
    font-size: 1rem;
}

/* Progress Bar */
.progress-bar {
    height: 0.5rem;
    background: var(--bg-tertiary);
    border-radius: 0.25rem;
    overflow: hidden;
    margin-bottom: 0.5rem;
}

.progress-fill {
    height: 100%;
    background: var(--primary-color);
    transition: width 0.3s;
}

.download-stats {
    display: flex;
    justify-content: space-between;
    font-size: 0.75rem;
    color: var(--text-secondary);
}

/* Modal */
.modal {
    display: none;
    position: fixed;
    top: 0;
    left: 0;
    right: 0;
    bottom: 0;
    background: rgba(0, 0, 0, 0.7);
    align-items: center;
    justify-content: center;
    z-index: 1000;
}

.modal.active {
    display: flex;
}

.modal-content {
    background: var(--bg-secondary);
    padding: 2rem;
    border-radius: 0.5rem;
    width: 90%;
    max-width: 500px;
    border: 1px solid var(--border-color);
}

.form-group {
    margin-bottom: 1rem;
}

.form-group label {
    display: block;
    margin-bottom: 0.5rem;
    font-size: 0.875rem;
    color: var(--text-secondary);
}

.form-group input,
.form-group select {
    width: 100%;
    padding: 0.625rem;
    background: var(--bg-tertiary);
    border: 1px solid var(--border-color);
    border-radius: 0.375rem;
    color: var(--text-primary);
    font-size: 0.875rem;
}

.form-actions {
    display: flex;
    gap: 0.75rem;
    justify-content: flex-end;
    margin-top: 1.5rem;
}

/* Empty State */
.empty-state {
    display: none;
    text-align: center;
    padding: 3rem;
    color: var(--text-secondary);
}

.empty-state.show {
    display: block;
}
```

#### Task 3.3: JavaScript Application Logic
**File:** `src/app.js`

```javascript
const { invoke } = window.__TAURI__.tauri;
const { listen } = window.__TAURI__.event;

// Application State
let downloads = [];
let currentTab = 'active';

// Initialize app
document.addEventListener('DOMContentLoaded', async () => {
    await loadDownloads();
    setupEventListeners();
    setupProgressListener();
});

// Load all downloads from backend
async function loadDownloads() {
    try {
        downloads = await invoke('get_all_downloads');
        renderDownloads();
    } catch (error) {
        console.error('Failed to load downloads:', error);
    }
}

// Render downloads based on current tab
function renderDownloads() {
    const container = document.getElementById('download-list');
    const emptyState = document.getElementById('empty-state');
    
    const filtered = downloads.filter(d => {
        if (currentTab === 'active') {
            return ['pending', 'downloading', 'paused'].includes(d.status);
        } else {
            return ['completed', 'failed', 'cancelled'].includes(d.status);
        }
    });
    
    if (filtered.length === 0) {
        container.innerHTML = '';
        emptyState.classList.add('show');
        return;
    }
    
    emptyState.classList.remove('show');
    container.innerHTML = filtered.map(d => createDownloadElement(d)).join('');
}

// Create HTML for single download
function createDownloadElement(download) {
    const percentage = download.total_size 
        ? Math.round((download.downloaded_size / download.total_size) * 100)
        : 0;
    
    const speed = formatSpeed(download.speed || 0);
    const downloaded = formatBytes(download.downloaded_size);
    const total = download.total_size ? formatBytes(download.total_size) : 'Unknown';
    
    return `
        <div class="download-item" data-id="${download.id}">
            <div class="download-header">
                <div class="download-filename">${download.filename}</div>
                <div class="download-actions">
                    ${getActionButtons(download)}
                </div>
            </div>
            <div class="progress-bar">
                <div class="progress-fill" style="width: ${percentage}%"></div>
            </div>
            <div class="download-stats">
                <span>${percentage}% • ${downloaded} / ${total}</span>
                <span>${speed}</span>
            </div>
        </div>
    `;
}

// Get action buttons based on download status
function getActionButtons(download) {
    switch(download.status) {
        case 'downloading':
            return `
                <button class="btn-icon" onclick="pauseDownload('${download.id}')">⏸️</button>
                <button class="btn-icon" onclick="cancelDownload('${download.id}')">❌</button>
            `;
        case 'paused':
            return `
                <button class="btn-icon" onclick="resumeDownload('${download.id}')">▶️</button>
                <button class="btn-icon" onclick="cancelDownload('${download.id}')">❌</button>
            `;
        case 'pending':
            return `
                <button class="btn-icon" onclick="startDownload('${download.id}')">▶️</button>
                <button class="btn-icon" onclick="cancelDownload('${download.id}')">❌</button>
            `;
        case 'completed':
            return `
                <button class="btn-icon" onclick="openFileLocation('${download.file_path}')">📁</button>
                <button class="btn-icon" onclick="deleteDownload('${download.id}')">🗑️</button>
            `;
        default:
            return `<button class="btn-icon" onclick="deleteDownload('${download.id}')">🗑️</button>`;
    }
}

// Event Listeners
function setupEventListeners() {
    // Add Download Button
    document.getElementById('add-download-btn').addEventListener('click', () => {
        document.getElementById('add-download-modal').classList.add('active');
    });
    
    // Cancel Modal
    document.getElementById('cancel-modal').addEventListener('click', () => {
        document.getElementById('add-download-modal').classList.remove('active');
    });
    
    // Add Download Form
    document.getElementById('add-download-form').addEventListener('submit', async (e) => {
        e.preventDefault();
        await addDownload();
    });
    
    // Tab Switching
    document.querySelectorAll('.tab').forEach(tab => {
        tab.addEventListener('click', () => {
            document.querySelectorAll('.tab').forEach(t => t.classList.remove('active'));
            tab.classList.add('active');
            currentTab = tab.dataset.tab;
            renderDownloads();
        });
    });
    
    // Settings Button
    document.getElementById('settings-btn').addEventListener('click', () => {
        document.getElementById('settings-modal').classList.add('active');
    });
    
    document.getElementById('close-settings').addEventListener('click', () => {
        document.getElementById('settings-modal').classList.remove('active');
    });
}

// Listen for progress updates from backend
async function setupProgressListener() {
    await listen('download-progress', (event) => {
        const progress = event.payload;
        updateDownloadProgress(progress);
    });
}

// Download Actions
async function addDownload() {
    const url = document.getElementById('download-url').value;
    let filename = document.getElementById('download-filename').value;
    
    if (!filename) {
        filename = url.split('/').pop() || 'download';
    }
    
    try {
        const download = await invoke('add_download', { url, filename });
        downloads.push(download);
        renderDownloads();
        
        // Close modal and reset form
        document.getElementById('add-download-modal').classList.remove('active');
        document.getElementById('add-download-form').reset();
        
        // Auto-start download
        await startDownload(download.id);
    } catch (error) {
        alert('Failed to add download: ' + error);
    }
}

async function startDownload(id) {
    try {
        await invoke('start_download', { id });
        await loadDownloads();
    } catch (error) {
        alert('Failed to start download: ' + error);
    }
}

async function pauseDownload(id) {
    try {
        await invoke('pause_download', { id });
        await loadDownloads();
    } catch (error) {
        alert('Failed to pause download: ' + error);
    }
}

async function resumeDownload(id) {
    try {
        await invoke('resume_download', { id });
        await loadDownloads();
    } catch (error) {
        alert('Failed to resume download: ' + error);
    }
}

async function cancelDownload(id) {
    if (!confirm('Cancel this download?')) return;
    
    try {
        await invoke('cancel_download', { id });
        await loadDownloads();
    } catch (error) {
        alert('Failed to cancel download: ' + error);
    }
}

async function deleteDownload(id) {
    if (!confirm('Delete this download?')) return;
    
    try {
        await invoke('delete_download', { id });
        downloads = downloads.filter(d => d.id !== id);
        renderDownloads();
    } catch (error) {
        alert('Failed to delete download: ' + error);
    }
}

async function openFileLocation(filePath) {
    try {
        await invoke('open_file_location', { filePath });
    } catch (error) {
        alert('Failed to open file location: ' + error);
    }
}

// Update progress in real-time
function updateDownloadProgress(progress) {
    const download = downloads.find(d => d.id === progress.id);
    if (download) {
        download.downloaded_size = progress.downloaded;
        download.total_size = progress.total;
        download.speed = progress.speed;
        renderDownloads();
    }
}

// Utility Functions
function formatBytes(bytes) {
    if (bytes === 0) return '0 B';
    const k = 1024;
    const sizes = ['B', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));
    return Math.round(bytes / Math.pow(k, i) * 100) / 100 + ' ' + sizes[i];
}

function formatSpeed(bytesPerSecond) {
    return formatBytes(bytesPerSecond) + '/s';
}
```

**Acceptance Criteria:**
- UI loads without errors
- Can add downloads via modal
- Downloads appear in list
- Progress updates in real-time
- Can pause/resume/cancel downloads
- Tabs switch correctly
- Settings modal opens/closes
- UI is clean and professional

---

### PHASE 4: Installer Configuration

#### Task 4.1: Create App Icons
Create icons in multiple sizes:
- 32x32.png
- 128x128.png
- 128x128@2x.png (256x256)
- icon.icns (macOS)
- icon.ico (Windows)

Place in `src-tauri/icons/`

**Simple icon design:** Download arrow in circle

#### Task 4.2: Optimize Build Size
**File:** `src-tauri/Cargo.toml`

Add optimization profile:
```toml
[profile.release]
opt-level = "z"     # Optimize for size
lto = true          # Link-time optimization
codegen-units = 1   # Better optimization
strip = true        # Strip symbols
panic = "abort"     # Smaller panic handler
```

#### Task 4.3: Configure Installers
**File:** `src-tauri/tauri.conf.json`

Fine-tune for each platform:
```json
{
  "tauri": {
    "bundle": {
      "active": true,
      "targets": ["msi", "nsis", "dmg", "deb", "appimage"],
      "identifier": "com.downloadmanager.app",
      "icon": [...],
      "resources": [],
      "externalBin": [],
      "copyright": "",
      "category": "Utility",
      "shortDescription": "Lightweight download manager",
      "longDescription": "A fast, simple download manager for managing your downloads with pause/resume support.",
      "windows": {
        "certificateThumbprint": null,
        "digestAlgorithm": "sha256",
        "timestampUrl": "",
        "wix": {
          "language": "en-US",
          "template": null
        },
        "nsis": {
          "installerIcon": "icons/icon.ico",
          "headerImage": null,
          "sidebarImage": null,
          "installMode": "currentUser"
        }
      },
      "macOS": {
        "minimumSystemVersion": "10.13",
        "frameworks": [],
        "entitlements": null,
        "license": null
      },
      "deb": {
        "depends": []
      }
    }
  }
}
```

**Key settings:**
- `installMode: "currentUser"` - No admin rights required (Windows)
- `minimumSystemVersion` - Support older Macs
- Small icon files only

#### Task 4.4: Build Production Bundle
```bash
# Build for current platform
npm run tauri build

# Output locations:
# Windows: src-tauri/target/release/bundle/
# macOS: src-tauri/target/release/bundle/
# Linux: src-tauri/target/release/bundle/
```

**Check installer size:**
```bash
# Should be under 10MB
ls -lh src-tauri/target/release/bundle/
```

**Acceptance Criteria:**
- Installer size ≤10MB
- Installs without admin rights
- App launches after install
- All features work
- Uninstaller present

---

### PHASE 5: Testing & Optimization

#### Task 5.1: Create Test Plan
Test on clean VMs:

**Windows:**
1. Download installer
2. Run without admin rights
3. Verify installation time (<30s)
4. Launch app
5. Add test download: `https://releases.ubuntu.com/20.04/ubuntu-20.04.6-desktop-amd64.iso` (3.6GB)
6. Test pause/resume
7. Complete download
8. Verify file integrity
9. Test uninstaller

**macOS:**
1. Open DMG
2. Drag to Applications
3. Launch (verify no Gatekeeper warning if signed)
4. Repeat download tests

**Linux:**
1. Install AppImage (no installation required)
2. Make executable: `chmod +x *.AppImage`
3. Run: `./DownloadManager.AppImage`
4. Repeat download tests

#### Task 5.2: Performance Testing
Measure:
- Installer size: `ls -lh [installer]`
- Installation time: Stopwatch
- First launch time: Stopwatch
- Memory usage: Task Manager / Activity Monitor
- Download speed: Compare with browser
- Resume reliability: Test network interruption

#### Task 5.3: Bug Fixes
Common issues to check:
- Download doesn't resume correctly
- UI freezes during download
- Progress bar not updating
- App crashes on network error
- File corruption on pause/resume
- Cannot cancel downloading file

Fix iteratively with Claude Code.

**Acceptance Criteria:**
- All tests pass
- No critical bugs
- Performance targets met
- Installer size ≤10MB
- Installation time <30s
- First launch <2s

---

## Final Deliverables

1. **Source Code**
   - Complete Tauri project
   - All Rust and JavaScript code
   - Configuration files
   - Icons and assets

2. **Installers**
   - Windows: `.msi` or `.exe` (NSIS)
   - macOS: `.dmg`
   - Linux: `.AppImage`, `.deb`

3. **Documentation**
   - README.md with build instructions
   - User guide (basic usage)
   - Troubleshooting guide

4. **Metrics**
   - Installer sizes (should be <10MB)
   - Installation times
   - Performance benchmarks

---

## Success Criteria Summary

| Metric | Target | Critical |
|--------|--------|----------|
| Installer size | ≤10MB | YES |
| Installation time | <30s | YES |
| Admin rights required | NO | YES |
| First launch time | <2s | YES |
| Add download | Works | YES |
| Pause/Resume | Works | YES |
| Multiple downloads | Works | YES |
| Download persistence | Works | NO |
| UI quality | Professional | YES |
| Cross-platform | Win/Mac/Linux | NO |

---

## Command Reference

```bash
# Development
npm run tauri dev         # Run in development mode
cargo build              # Build Rust backend only
npm run build            # Build frontend only

# Production
npm run tauri build      # Build production installer
cargo build --release    # Build optimized Rust binary

# Testing
cargo test               # Run Rust tests
cargo clippy             # Lint Rust code
cargo fmt                # Format Rust code

# Debugging
cargo check              # Check for errors without building
npm run tauri info       # Show system info
```

---
## End of Specification

This document contains everything needed to build the download manager. Follow phases sequentially, test thoroughly, and optimize for installation completion rate.