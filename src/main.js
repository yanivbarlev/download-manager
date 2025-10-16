const { invoke } = window.__TAURI__.core;
const { listen } = window.__TAURI__.event;

// State management
const state = {
  downloads: {},
  activeTab: 'active'
};

// DOM elements
let elements = {};

// Initialize app
window.addEventListener("DOMContentLoaded", async () => {
  initializeElements();
  setupEventListeners();
  await loadDownloads();
  setupProgressListener();
});

function initializeElements() {
  elements = {
    addDownloadBtn: document.getElementById('add-download-btn'),
    addModal: document.getElementById('add-modal'),
    closeModalBtn: document.getElementById('close-modal'),
    cancelBtn: document.getElementById('cancel-btn'),
    addDownloadForm: document.getElementById('add-download-form'),
    urlInput: document.getElementById('url-input'),
    filenameInput: document.getElementById('filename-input'),
    tabs: document.querySelectorAll('.tab'),
    activeDownloads: document.getElementById('active-downloads'),
    completedDownloads: document.getElementById('completed-downloads'),
    activeEmpty: document.getElementById('active-empty'),
    completedEmpty: document.getElementById('completed-empty'),
    downloadTemplate: document.getElementById('download-template')
  };
}

function setupEventListeners() {
  // Modal controls
  elements.addDownloadBtn.addEventListener('click', openModal);
  elements.closeModalBtn.addEventListener('click', closeModal);
  elements.cancelBtn.addEventListener('click', closeModal);
  elements.addModal.addEventListener('click', (e) => {
    if (e.target === elements.addModal) closeModal();
  });

  // Form submission
  elements.addDownloadForm.addEventListener('submit', handleAddDownload);

  // Tab switching
  elements.tabs.forEach(tab => {
    tab.addEventListener('click', () => switchTab(tab.dataset.tab));
  });
}

// Modal functions
function openModal() {
  elements.addModal.classList.add('active');
  elements.urlInput.focus();
}

function closeModal() {
  elements.addModal.classList.remove('active');
  elements.addDownloadForm.reset();
}

// Add download
async function handleAddDownload(e) {
  e.preventDefault();

  const url = elements.urlInput.value.trim();
  const filename = elements.filenameInput.value.trim() || null;

  try {
    const download = await invoke('add_download', { url, filename });
    state.downloads[download.id] = download;
    renderDownload(download);
    updateEmptyStates();
    closeModal();

    // Auto-start the download
    await startDownload(download.id);
  } catch (error) {
    console.error('Failed to add download:', error);
    alert(`Failed to add download: ${error}`);
  }
}

// Load all downloads
async function loadDownloads() {
  try {
    const downloads = await invoke('get_all_downloads');
    downloads.forEach(download => {
      state.downloads[download.id] = download;
      renderDownload(download);
    });
    updateEmptyStates();
  } catch (error) {
    console.error('Failed to load downloads:', error);
  }
}

// Download control functions
async function startDownload(id) {
  try {
    await invoke('start_download', { id });
    const download = state.downloads[id];
    if (download) {
      download.status = 'Downloading';
      updateDownloadUI(id);
    }
  } catch (error) {
    console.error('Failed to start download:', error);
    alert(`Failed to start download: ${error}`);
  }
}

async function pauseDownload(id) {
  try {
    await invoke('pause_download', { id });
    const download = state.downloads[id];
    if (download) {
      download.status = 'Paused';
      updateDownloadUI(id);
    }
  } catch (error) {
    console.error('Failed to pause download:', error);
    alert(`Failed to pause download: ${error}`);
  }
}

async function resumeDownload(id) {
  try {
    await invoke('resume_download', { id });
    const download = state.downloads[id];
    if (download) {
      download.status = 'Downloading';
      updateDownloadUI(id);
    }
  } catch (error) {
    console.error('Failed to resume download:', error);
    alert(`Failed to resume download: ${error}`);
  }
}

async function cancelDownload(id) {
  try {
    await invoke('cancel_download', { id });
    const download = state.downloads[id];
    if (download) {
      download.status = 'Cancelled';
      updateDownloadUI(id);
    }
  } catch (error) {
    console.error('Failed to cancel download:', error);
    alert(`Failed to cancel download: ${error}`);
  }
}

async function deleteDownload(id) {
  if (!confirm('Are you sure you want to delete this download?')) {
    return;
  }

  try {
    await invoke('delete_download', { id });
    delete state.downloads[id];
    const element = document.querySelector(`[data-id="${id}"]`);
    if (element) element.remove();
    updateEmptyStates();
  } catch (error) {
    console.error('Failed to delete download:', error);
    alert(`Failed to delete download: ${error}`);
  }
}

async function openFileLocation(id) {
  try {
    await invoke('open_file_location', { id });
  } catch (error) {
    console.error('Failed to open file location:', error);
    alert(`Failed to open file location: ${error}`);
  }
}

// Listen for progress updates
async function setupProgressListener() {
  await listen('download-progress', (event) => {
    const progress = event.payload;
    const download = state.downloads[progress.id];

    if (download) {
      download.downloaded_bytes = progress.downloaded;
      download.total_bytes = progress.total;

      // Update progress display
      updateDownloadProgress(progress.id, progress);
    }
  });

  // Listen for status changes
  await listen('download-status', (event) => {
    const { id, status, error } = event.payload;
    const download = state.downloads[id];

    if (download) {
      download.status = status;
      if (error) download.error_message = error;
      updateDownloadUI(id);

      // Move to completed tab if finished
      if (status === 'Completed' || status === 'Failed' || status === 'Cancelled') {
        const element = document.querySelector(`[data-id="${id}"]`);
        if (element && state.activeTab === 'active') {
          element.remove();
          renderDownload(download);
          updateEmptyStates();
        }
      }
    }
  });
}

// Render download item
function renderDownload(download) {
  const isCompleted = ['Completed', 'Failed', 'Cancelled'].includes(download.status);
  const container = isCompleted ? elements.completedDownloads : elements.activeDownloads;

  // Check if already rendered
  const existing = document.querySelector(`[data-id="${download.id}"]`);
  if (existing) {
    updateDownloadUI(download.id);
    return;
  }

  const template = elements.downloadTemplate.content.cloneNode(true);
  const item = template.querySelector('.download-item');

  item.dataset.id = download.id;
  item.querySelector('.download-filename').textContent = download.filename;
  item.querySelector('.download-url').textContent = download.url;

  // Setup control buttons
  const startBtn = item.querySelector('.start-btn');
  const pauseBtn = item.querySelector('.pause-btn');
  const resumeBtn = item.querySelector('.resume-btn');
  const cancelBtn = item.querySelector('.cancel-btn');
  const deleteBtn = item.querySelector('.delete-btn');
  const openBtn = item.querySelector('.open-btn');

  startBtn.addEventListener('click', () => startDownload(download.id));
  pauseBtn.addEventListener('click', () => pauseDownload(download.id));
  resumeBtn.addEventListener('click', () => resumeDownload(download.id));
  cancelBtn.addEventListener('click', () => cancelDownload(download.id));
  deleteBtn.addEventListener('click', () => deleteDownload(download.id));
  openBtn.addEventListener('click', () => openFileLocation(download.id));

  container.appendChild(item);
  updateDownloadUI(download.id);
}

// Update download UI based on status
function updateDownloadUI(id) {
  const download = state.downloads[id];
  if (!download) return;

  const item = document.querySelector(`[data-id="${id}"]`);
  if (!item) return;

  const startBtn = item.querySelector('.start-btn');
  const pauseBtn = item.querySelector('.pause-btn');
  const resumeBtn = item.querySelector('.resume-btn');
  const cancelBtn = item.querySelector('.cancel-btn');
  const deleteBtn = item.querySelector('.delete-btn');
  const openBtn = item.querySelector('.open-btn');
  const statusBadge = item.querySelector('.status-badge');
  const errorMessage = item.querySelector('.error-message');

  // Hide all buttons first
  startBtn.style.display = 'none';
  pauseBtn.style.display = 'none';
  resumeBtn.style.display = 'none';
  cancelBtn.style.display = 'none';
  openBtn.style.display = 'none';

  // Update status badge
  statusBadge.className = 'status-badge ' + download.status.toLowerCase();
  statusBadge.textContent = download.status;

  // Show appropriate buttons based on status
  switch (download.status) {
    case 'Pending':
      startBtn.style.display = 'inline-block';
      deleteBtn.style.display = 'inline-block';
      break;
    case 'Downloading':
      pauseBtn.style.display = 'inline-block';
      cancelBtn.style.display = 'inline-block';
      break;
    case 'Paused':
      resumeBtn.style.display = 'inline-block';
      cancelBtn.style.display = 'inline-block';
      deleteBtn.style.display = 'inline-block';
      break;
    case 'Completed':
      openBtn.style.display = 'inline-block';
      deleteBtn.style.display = 'inline-block';
      break;
    case 'Failed':
    case 'Cancelled':
      deleteBtn.style.display = 'inline-block';
      break;
  }

  // Show error message if any
  if (download.error_message) {
    errorMessage.textContent = download.error_message;
    errorMessage.style.display = 'block';
  } else {
    errorMessage.style.display = 'none';
  }

  // Update progress
  updateDownloadProgress(id, {
    downloaded: download.downloaded_bytes,
    total: download.total_bytes
  });
}

// Update download progress display
function updateDownloadProgress(id, progress) {
  const item = document.querySelector(`[data-id="${id}"]`);
  if (!item) return;

  const progressFill = item.querySelector('.progress-fill');
  const progressText = item.querySelector('.progress-text');
  const sizeText = item.querySelector('.size-text');
  const speedText = item.querySelector('.speed-text');
  const etaText = item.querySelector('.eta-text');

  const downloaded = progress.downloaded || 0;
  const total = progress.total || 0;
  const speed = progress.speed || 0;
  const eta = progress.eta || null;

  // Update progress bar
  if (total > 0) {
    const percentage = (downloaded / total) * 100;
    progressFill.style.width = `${percentage}%`;
    progressText.textContent = `${percentage.toFixed(1)}%`;
  } else {
    progressFill.style.width = '0%';
    progressText.textContent = '0%';
  }

  // Update size
  sizeText.textContent = `${formatBytes(downloaded)} / ${formatBytes(total)}`;

  // Update speed
  speedText.textContent = speed > 0 ? `${formatBytes(speed)}/s` : '--';

  // Update ETA
  if (eta !== null && eta > 0) {
    etaText.textContent = formatTime(eta);
  } else {
    etaText.textContent = '--';
  }
}

// Tab switching
function switchTab(tabName) {
  state.activeTab = tabName;

  // Update tab buttons
  elements.tabs.forEach(tab => {
    if (tab.dataset.tab === tabName) {
      tab.classList.add('active');
    } else {
      tab.classList.remove('active');
    }
  });

  // Update tab content
  document.getElementById('active-tab').classList.toggle('active', tabName === 'active');
  document.getElementById('completed-tab').classList.toggle('active', tabName === 'completed');
}

// Update empty states
function updateEmptyStates() {
  const activeCount = elements.activeDownloads.children.length;
  const completedCount = elements.completedDownloads.children.length;

  elements.activeEmpty.style.display = activeCount === 0 ? 'block' : 'none';
  elements.completedEmpty.style.display = completedCount === 0 ? 'block' : 'none';
}

// Utility functions
function formatBytes(bytes) {
  if (bytes === 0) return '0 B';
  const k = 1024;
  const sizes = ['B', 'KB', 'MB', 'GB'];
  const i = Math.floor(Math.log(bytes) / Math.log(k));
  return parseFloat((bytes / Math.pow(k, i)).toFixed(2)) + ' ' + sizes[i];
}

function formatTime(seconds) {
  if (seconds < 60) return `${seconds}s`;
  if (seconds < 3600) return `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
  const hours = Math.floor(seconds / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  return `${hours}h ${minutes}m`;
}
