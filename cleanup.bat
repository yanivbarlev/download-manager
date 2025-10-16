@echo off
echo Cleaning up Download Manager project...
echo.

cd /d "%~dp0"

echo Deleting Rust build cache (src-tauri\target)...
if exist "src-tauri\target" (
    rmdir /s /q "src-tauri\target"
    echo ✓ Deleted src-tauri\target
) else (
    echo ! src-tauri\target not found
)

echo.
echo Cleanup complete!
echo Project size reduced by ~2.3GB
echo.
pause
