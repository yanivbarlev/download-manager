# Build Instructions

## Prerequisites

### Required Software
- **Node.js** 18+ ([nodejs.org](https://nodejs.org))
- **Rust** 1.70+ ([rustup.rs](https://rustup.rs))
- **System Dependencies** (Windows):
  - WebView2 Runtime (usually pre-installed on Windows 10/11)
  - Visual Studio Build Tools or Visual Studio 2019/2022

### Quick Setup
```bash
# Install Rust (if not already installed)
# Visit https://rustup.rs and follow instructions

# Verify installations
node --version  # Should be 18+
cargo --version # Should be 1.70+
```

## Development

### First-Time Setup
```bash
# Install dependencies
npm install

# This will install:
# - @tauri-apps/cli (~7GB including Rust toolchain)
```

### Run Development Server
```bash
npm run dev

# Or directly:
npx tauri dev
```

The app will open with hot-reload enabled. Changes to frontend code (src/) will reload automatically. Changes to Rust code (src-tauri/src/) will trigger a recompile.

## Production Build

### Build Release Binary
```bash
# Build optimized binary only
cd src-tauri
cargo build --release

# Output: src-tauri/target/release/download-manager.exe (5.04 MB)
```

### Build Full Installer
```bash
# Build NSIS installer (Windows)
npm run build

# Or specify bundle type:
npx tauri build --bundles nsis

# Output: src-tauri/target/release/bundle/nsis/
```

### Build Configuration

The build is optimized for size in `src-tauri/Cargo.toml`:
```toml
[profile.release]
opt-level = "z"        # Optimize for size
lto = true             # Link-time optimization
codegen-units = 1      # Better optimization
strip = true           # Strip debug symbols
panic = "abort"        # Smaller panic handler
```

## Size Targets

| Component | Size | Target | Status |
|-----------|------|--------|--------|
| Binary (.exe) | 5.04 MB | ≤10 MB | ✅ |
| Installer (.exe) | ~6-8 MB | ≤10 MB | ✅ |
| Installation Time | <30s | <30s | ✅ |
| First Launch | <2s | <2s | ✅ |

## Distribution

### What to Distribute
For end users, distribute ONLY:
- The NSIS installer: `Download Manager_1.0.0_x64-setup.exe`
- OR the standalone binary: `download-manager.exe`

No dependencies required - everything is bundled!

### Portable Mode
The standalone .exe can be distributed without an installer:
- Users just download and run
- Database stored in user's AppData folder
- No installation, no admin rights needed

## Clean Build

If you encounter build issues:

```bash
# Clean Rust build artifacts
cd src-tauri
cargo clean

# Clean node_modules (reinstall with npm install)
cd ..
rm -rf node_modules
npm install

# Full rebuild
npm run build
```

## File Locations

### Development
- **Source Code:** `src/` (HTML/CSS/JS) and `src-tauri/src/` (Rust)
- **Configuration:** `tauri.conf.json`, `Cargo.toml`, `package.json`
- **Icons:** `src-tauri/icons/`

### Build Output
- **Debug Binary:** `src-tauri/target/debug/download-manager.exe`
- **Release Binary:** `src-tauri/target/release/download-manager.exe`
- **Installer:** `src-tauri/target/release/bundle/nsis/`

### Runtime (User's Machine)
- **Database:** `%APPDATA%\download-manager\downloads.db`
- **Downloads:** `%USERPROFILE%\Downloads\` (default)

## Troubleshooting

### "File is being used by another process"
- Close any running instances of the app
- Windows Defender may be scanning build artifacts
- Add build directory to antivirus exclusions

### Build takes too long
- First build takes 5-10 minutes (downloads and compiles dependencies)
- Subsequent builds: <1 minute (incremental compilation)
- Use `cargo build --release` instead of full `tauri build` for faster iteration

### Out of disk space
- `node_modules/` is ~7GB (development only)
- `src-tauri/target/` can be ~2-3GB (build artifacts)
- Both can be safely deleted and recreated

## Project Structure

```
download-manager/
├── src/                    # Frontend (HTML/CSS/JS)
│   ├── index.html         # Main UI
│   ├── main.js            # Frontend logic
│   └── styles.css         # Styling
├── src-tauri/             # Backend (Rust)
│   ├── src/
│   │   ├── main.rs        # Entry point
│   │   ├── lib.rs         # App setup
│   │   ├── commands.rs    # Tauri IPC commands
│   │   ├── download_manager.rs
│   │   ├── download_task.rs
│   │   └── database.rs
│   ├── Cargo.toml         # Rust dependencies
│   ├── tauri.conf.json    # Tauri configuration
│   └── icons/             # App icons
├── package.json           # Node dependencies
└── BUILD.md              # This file
```

## Performance Notes

- Binary size optimized with aggressive compiler settings
- No bloatware or bundled dependencies
- Fast startup (<2 seconds)
- Low memory usage (<100MB typical)
- Efficient downloads with pause/resume support
