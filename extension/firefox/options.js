// Load saved settings when options opens
document.addEventListener('DOMContentLoaded', () => {
  browser.storage.sync.get(['trimPlaylist', 'showContextMenu', 'showYouTubeButton']).then((result) => {
    if (browser.runtime.lastError) {
      console.error('Storage error:', browser.runtime.lastError);
      return;
    }
    document.getElementById('trimPlaylist').checked = (result && result.trimPlaylist) || false;
    document.getElementById('contextMenuToggle').checked = (result && (typeof result.showContextMenu !== 'undefined' ? result.showContextMenu : true));
    document.getElementById('youTubeButtonToggle').checked = result.showYouTubeButton !== false;
  });
});

// Save/show Trim Playlist setting
document.getElementById('trimPlaylist').addEventListener('change', (e) => {
  browser.storage.sync.set({ trimPlaylist: e.target.checked });
});

// Save/show Context Menu setting
document.getElementById('contextMenuToggle').addEventListener('change', (e) => {
  browser.storage.sync.set({ showContextMenu: e.target.checked });
});

// Save/show YouTube button setting
document.getElementById('youTubeButtonToggle').addEventListener('change', (e) => {
  browser.storage.sync.set({ showYouTubeButton: e.target.checked });
});

// Show the version and the keyboard shortcuts as the browser has them
document.getElementById('version').textContent = `Version ${browser.runtime.getManifest().version}`;

browser.commands.getAll().then((commands) => {
  for (const command of commands.filter((command) => command.description)) {
    const row = document.createElement('div');
    row.className = 'row';
    const title = document.createElement('span');
    title.className = 'title';
    title.textContent = command.description.replace(/\.$/, '');
    const shortcut = document.createElement('kbd');
    shortcut.textContent = command.shortcut || 'Not set';
    row.append(title, shortcut);
    document.getElementById('shortcuts').append(row);
  }
});
