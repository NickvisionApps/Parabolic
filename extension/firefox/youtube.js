// Adds a Parabolic button next to the Subscribe button of YouTube videos
let showButton = false;

function updateButton() {
  const existing = document.getElementById('parabolic-button');
  if (!showButton) {
    existing?.remove();
    return;
  }
  const owner = document.querySelector('ytd-watch-metadata #owner');
  if (existing || !owner) {
    return;
  }
  const button = document.createElement('button');
  button.id = 'parabolic-button';
  button.type = 'button';
  button.textContent = 'Parabolic';
  button.title = 'Open in Parabolic';
  const dark = document.documentElement.hasAttribute('dark');
  button.style.cssText = 'margin-left:8px;height:36px;padding:0 16px;border:none;border-radius:18px;cursor:pointer;font:500 14px Roboto,Arial,sans-serif;' +
    (dark ? 'background:#f1f1f1;color:#0f0f0f;' : 'background:#0f0f0f;color:#fff;');
  button.addEventListener('click', () => browser.runtime.sendMessage({ type: 'openCurrentPage' }));
  owner.append(button);
}

browser.storage.sync.get(['showYouTubeButton']).then((settings) => {
  showButton = settings.showYouTubeButton !== false;
  updateButton();
});

browser.storage.onChanged.addListener((changes, namespace) => {
  if (namespace === 'sync' && changes.showYouTubeButton) {
    showButton = changes.showYouTubeButton.newValue;
    updateButton();
  }
});

// YouTube builds and replaces its pages without reloading them
new MutationObserver(updateButton).observe(document.documentElement, { childList: true, subtree: true });
