# Testing the Download Manager Backend

## Quick Start

The backend is now complete and ready for testing! Here's how to start the app:

### Run the Development Server

```bash
npm run dev
```

This will:
1. Start the Tauri development server
2. Open a window with the app
3. Hot reload when you make changes

## Current State

**Backend:** ✅ Fully implemented and compiled
**Frontend:** ⚠️ Default Tauri template (needs Phase 3 implementation)

## What You Can Do Now

### Option 1: Test Backend via Browser Console

Once you run `npm run dev`, open the browser DevTools console and test the backend commands:

```javascript
// Add a download
const download = await window.__TAURI__.tauri.invoke('add_download', {
  url: 'https://speed.hetzner.de/100MB.bin',  // 100MB test file
  filename: 'test-file.bin'
});
console.log('Added:', download);

// Start the download
await window.__TAURI__.tauri.invoke('start_download', { id: download.id });

// Get all downloads
const all = await window.__TAURI__.tauri.invoke('get_all_downloads');
console.log('All downloads:', all);

// Pause download
await window.__TAURI__.tauri.invoke('pause_download', { id: download.id });

// Resume download
await window.__TAURI__.tauri.invoke('resume_download', { id: download.id });

// Cancel download
await window.__TAURI__.tauri.invoke('cancel_download', { id: download.id });

// Delete download
await window.__TAURI__.tauri.invoke('delete_download', { id: download.id });
```

### Option 2: Check the Console Output

When downloads are active, you'll see progress updates in the terminal:

```
Download progress: DownloadProgress {
  id: "abc-123",
  downloaded: 1048576,
  total: Some(5242880),
  speed: 524288,
  eta: Some(8)
}
```

### Option 3: Inspect the Database

You can open the SQLite database directly to verify downloads are being saved:

**Windows:**
```bash
sqlite3 "$APPDATA/download-manager/downloads.db"
```

**macOS/Linux:**
```bash
sqlite3 ~/Library/Application\ Support/download-manager/downloads.db
```

Then run:
```sql
.tables
SELECT * FROM downloads;
```

## Test Files (Safe URLs)

Here are some good test files for different sizes:

- **1MB:** `https://speed.hetzner.de/1MB.bin`
- **10MB:** `https://speed.hetzner.de/10MB.bin`
- **100MB:** `https://speed.hetzner.de/100MB.bin`
- **1GB:** `https://speed.hetzner.de/1GB.bin` (for stress testing)

## Expected Behavior

### Add Download
- Creates database entry
- Status: "Pending"
- Filename auto-detected from URL
- Returns download object with ID

### Start Download
- Changes status to "Downloading"
- Begins HTTP streaming
- Emits progress every 500ms
- Saves to Downloads folder

### Pause Download
- Stops download gracefully
- Saves current progress
- Status: "Paused"
- Partial file kept

### Resume Download
- Continues from last byte
- Uses HTTP Range headers
- Status: "Downloading"

### Cancel Download
- Stops download
- Deletes partial file
- Status: "Cancelled"

### Concurrent Downloads
- Max 3 at a time
- 4th download will error until slot opens

## Troubleshooting

### "Failed to create HTTP client"
- Check internet connection
- Verify URL is accessible

### "Server does not support resume"
- Some servers don't support Range headers
- Download will restart from beginning

### "Maximum concurrent downloads reached"
- Wait for a download to finish
- Or cancel one download to free up a slot

### Database errors
- Check folder permissions
- Ensure `AppData/Roaming` (Windows) or `~/Library/Application Support` (macOS) is writable

## Ready for Phase 3!

Once you're satisfied with backend testing, we can proceed to Phase 3: Frontend UI implementation.

This will include:
- Modern download manager UI
- Real-time progress bars
- Pause/resume/cancel buttons
- Download list with tabs (Active/Completed)
- Settings panel

---

**Happy Testing!** 🚀
