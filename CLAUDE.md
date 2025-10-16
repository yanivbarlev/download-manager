# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

A lightweight, cross-platform desktop download manager built with Tauri (Rust backend + HTML/CSS/JS frontend). The project is optimized for maximum installation completion rates with a pay-per-install revenue model.

**Critical Business Constraints:**
- Installer size: ≤10MB
- Installation time: <30 seconds
- No admin rights required
- First launch: <2 seconds
- Installation completion rate target: >85%

## Technology Stack

- **Framework:** Tauri 1.5+
- **Backend:** Rust with tokio (async runtime), reqwest (HTTP client), rusqlite (SQLite persistence)
- **Frontend:** Vanilla JavaScript (no frameworks to minimize size)
- **Build:** Tauri CLI, Rust 1.70+, Node.js 18+

## Project Structure

```
download-manager/
├── src-tauri/              # Rust backend
│   ├── src/
│   │   ├── main.rs         # Entry point & app setup
│   │   ├── download_manager.rs  # Download orchestration
│   │   ├── download_task.rs     # Single download logic
│   │   ├── database.rs          # SQLite persistence
│   │   ├── commands.rs          # Tauri IPC commands
│   │   └── utils.rs             # Helper functions
│   ├── Cargo.toml          # Rust dependencies
│   ├── tauri.conf.json     # Tauri configuration
│   └── icons/              # App icons (all sizes)
├── src/                    # Frontend
│   ├── index.html          # Main UI
│   ├── styles.css          # Styling
│   ├── app.js              # Frontend logic
│   └── assets/             # UI icons/assets
└── package.json            # Node dependencies
```

## Development Commands

### Development
```bash
npm run tauri dev       # Run in development mode with hot reload
cargo build             # Build Rust backend only (in src-tauri/)
npm run build           # Build frontend only
```

### Production Build
```bash
npm run tauri build     # Build production installer for current platform
                        # Output: src-tauri/target/release/bundle/
```

### Testing & Quality
```bash
cargo test              # Run Rust tests (in src-tauri/)
cargo clippy            # Lint Rust code
cargo fmt               # Format Rust code
cargo check             # Check for errors without full build
npm run tauri info      # Show system info and configuration
```

### Size Verification
```bash
# Check installer size (must be ≤10MB)
ls -lh src-tauri/target/release/bundle/
```

## Architecture Overview

### Backend Architecture (Rust)

**Download Flow:**
1. User adds download via frontend → `add_download` command
2. Download entry created in SQLite database
3. `DownloadManager` queues download (max 3 concurrent)
4. `DownloadTask` spawned as tokio task
5. HTTP streaming with reqwest, chunks written to disk
6. Progress updates emitted every 500ms via Tauri events
7. State persisted to database on changes

**Key Components:**
- **DownloadManager:** Orchestrates concurrent downloads, manages queue
- **DownloadTask:** Handles single download with pause/resume (HTTP Range headers)
- **Database:** SQLite for persistence across app restarts
- **Commands:** Tauri IPC bridge between frontend and backend

**Download States:** pending, downloading, paused, completed, failed, cancelled

### Frontend Architecture (Vanilla JS)

**UI Structure:**
- Header with "Add Download" button
- Tab system: Active downloads / Completed downloads
- Download list with progress bars, speed, ETA
- Modal dialogs for adding downloads and settings

**Communication:**
- Frontend calls backend via Tauri's `invoke()` API
- Backend pushes progress updates via Tauri events (`listen()`)
- Real-time UI updates without polling

## Critical Implementation Details

### Size Optimization (Priority: CRITICAL)
The installer must be ≤10MB to meet business goals. Configuration in `Cargo.toml`:
```toml
[profile.release]
opt-level = "z"        # Optimize for size
lto = true             # Link-time optimization
codegen-units = 1      # Better optimization
strip = true           # Strip debug symbols
panic = "abort"        # Smaller panic handler
```

### Installation Configuration
Located in `src-tauri/tauri.conf.json`:
- `installMode: "currentUser"` - No admin rights required (Windows)
- Bundle targets: msi, nsis, dmg, deb, appimage
- Code signing must be configured for production to avoid security warnings

### Download Resume Support
Critical for user experience. Implementation in `download_task.rs`:
- Check server support via `Accept-Ranges: bytes` header
- Store downloaded byte count in database
- Resume using `Range: bytes=START-END` HTTP header
- Retry on network errors (max 3 attempts)

### Error Handling
Zero-tolerance for installation and runtime errors:
- Pre-flight checks before download (disk space, permissions)
- Graceful network error handling with retries
- All errors logged and reported to user with actionable messages
- Database transactions to prevent corruption

## Performance Targets

| Metric | Target | Critical |
|--------|--------|----------|
| Installer size | ≤10MB | YES |
| Installation time | <30s | YES |
| First launch time | <2s | YES |
| Memory usage | <100MB | NO |
| Download resume | Works reliably | YES |

## Testing Checklist

Test on clean VMs for each platform:
1. Download installer (measure download time)
2. Install without admin rights (measure install time)
3. Launch app (measure startup time)
4. Add test download (use large file: Ubuntu ISO ~3.6GB)
5. Test pause/resume functionality
6. Test cancel functionality
7. Complete download and verify file integrity
8. Test multiple concurrent downloads
9. Restart app and verify downloads persist
10. Test uninstaller

## Anti-Patterns to Avoid

Based on the PRD, these will kill installation completion rates:
- ❌ Adding any bundled software or toolbars
- ❌ Requiring admin rights
- ❌ Slow installation (>60s)
- ❌ Large installer (>15MB)
- ❌ Complex multi-step installers
- ❌ Account creation requirements
- ❌ Security warnings (must code sign)

## Known Constraints

- Running in `-dangerously-skip-permissions` mode - be careful with file operations
- Windows platform: Use backslashes in paths or use path normalization
- Must use system default download directory (typically ~/Downloads)
- No external API calls during installation process

## Development Phase Status

Based on project files, the project is in **Phase 0** (specification complete, implementation not started). Follow the implementation phases in order:
1. Project Setup (Tauri initialization)
2. Backend - Download Engine
3. Frontend - User Interface
4. Installer Configuration
5. Testing & Optimization

Refer to `Technical Implementation Specification.md` for detailed implementation tasks.

## NSIS Installer Configuration (Thank-You Page)

**Current Version:** 1.0.3

**Installer Location:** `src-tauri/target/release/bundle/nsis/Download Manager_[VERSION]_x64-setup.exe`

**Installer Size:** ~2.2MB (well under 10MB target)

### Thank-You Page Implementation

**Configuration:**
- Hook file: `src-tauri/nsis/installer.nsh`
- Thank-you page URL: `https://www.eguidesearches.com/thankyou-downloadmanager.html`
- Configuration in `tauri.conf.json`: `"installerHooks": "nsis/installer.nsh"`

**How it works:**
- Uses `NSIS_HOOK_POSTINSTALL` macro to execute during installation
- Creates a temporary VBScript file in `%TEMP%\open-thankyou.vbs`
- VBScript waits 3 seconds, then opens the thank-you page in default browser
- Delay ensures installer finishes and closes before browser opens
- This prevents browser from stealing focus from the installer finish page

**Critical Lessons Learned:**

1. **`installerHooks` must point to a FILE, not a directory**
   - ❌ Wrong: `"installerHooks": "nsis"`
   - ✅ Correct: `"installerHooks": "nsis/installer.nsh"`

2. **Supported NSIS hooks in Tauri v2:**
   - `NSIS_HOOK_PREINSTALL` - Runs before copying files
   - `NSIS_HOOK_POSTINSTALL` - Runs after copying files (use this for thank-you page)
   - `NSIS_HOOK_PREUNINSTALL` - Runs before uninstalling
   - `NSIS_HOOK_POSTUNINSTALL` - Runs after uninstalling

3. **Timing the thank-you page:**
   - Opening URL directly during `POSTINSTALL` causes browser to steal focus
   - Solution: Use VBScript with 3-second delay to open after installer closes
   - VBScript runs asynchronously and doesn't block installer

4. **Windows file locks during builds:**
   - Multiple rapid builds can cause `os error 32` (file in use)
   - Solution: Run `cargo clean` in `src-tauri/` directory
   - Alternative: Restart PC (clears all file locks)

### Build Commands

**Production build:**
```bash
npm run tauri build
# Output: src-tauri/target/release/bundle/nsis/Download Manager_[VERSION]_x64-setup.exe
```

**Clear build locks:**
```bash
cd src-tauri && cargo clean
```

**Update version:**
Edit `tauri.conf.json` line 4: `"version": "X.Y.Z"`
