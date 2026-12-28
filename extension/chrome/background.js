// Import shared utilities
importScripts('utils.js');

// Longest link Chrome reliably passes to an external application
const MAX_LINK_LENGTH = 2048;

// Function to show an error on the extension icon
function showError(tabId, message) {
  chrome.action.setBadgeBackgroundColor({ tabId, color: '#e63a3f' });
  chrome.action.setBadgeText({ tabId, text: '!' });
  chrome.action.setTitle({ tabId, title: message });
}

// Function to format the URL and open the scheme link
async function openParabolicUrl(url, tab) {
  const settings = await chrome.storage.sync.get(['trimPlaylist']);
  const key = `stream-${tab.id}`;
  const stream = (await chrome.storage.session.get(key))[key];
  let processedUrl = url;
  if (stream && url === tab.url && stream.video === videoKey(url)) {
    processedUrl = stream.manifest;
  } else if (settings.trimPlaylist) {
    processedUrl = trimPlaylistFromUrl(url);
  }
  if (!/^https?:\/\//.test(processedUrl)) {
    showError(tab.id, 'Parabolic can only open web pages and links.');
    return;
  }
  // Replace "https://" or "http://" with the scheme
  const schemeUrl = processedUrl.replace(/^https?:\/\//, 'parabolic://');
  if (schemeUrl.length > MAX_LINK_LENGTH) {
    showError(tab.id, 'This link is too long to send to Parabolic.');
    return;
  }
  chrome.action.setBadgeText({ tabId: tab.id, text: '' });
  chrome.action.setTitle({ tabId: tab.id, title: 'Parabolic Extension' });
  chrome.tabs.update(tab.id, { url: schemeUrl });
}

// Function to create the context menu item
function createContextMenu() {
  chrome.contextMenus.create({
    id: "openParabolicLink",
    title: "Open link in Parabolic",
    contexts: ["link", "page"]
  });
}

// Function to remove the context menu item
function removeContextMenu() {
  chrome.contextMenus.remove("openParabolicLink");
}

// Initialize context menu based on stored settings
chrome.runtime.onInstalled.addListener(() => {
  chrome.storage.sync.get('showContextMenu', (result) => {
    if (result.showContextMenu !== false) {
      createContextMenu();
    }
  });
});

// Listen for changes in storage to update the context menu
chrome.storage.onChanged.addListener((changes, namespace) => {
  if (namespace === 'sync' && changes.showContextMenu) {
    if (changes.showContextMenu.newValue) {
      createContextMenu();
    } else {
      removeContextMenu();
    }
  }
});

// Listener for context menu: Open link in Parabolic clicks
chrome.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId === "openParabolicLink") {
    // If the right click was on a link, use the link's URL.
    // Otherwise, use the current tab's URL.
    openParabolicUrl(info.linkUrl || info.pageUrl, tab);
  }
});

// Listener for action (Extension icon) clicks
chrome.action.onClicked.addListener((tab) => {
  // Use the current tab's URL for the action button
  openParabolicUrl(tab.url, tab);
});

// Listener for Keyboard shorcut command(Alt+P, Alt+O)
chrome.commands.onCommand.addListener((command) => {
  if (command === "open-parabolic-current-tab") {
    chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
      if (tabs.length > 0) {
        openParabolicUrl(tabs[0].url, tabs[0]);
      }
    });
  };
  if (command === "open-parabolic-options") {
    chrome.runtime.openOptionsPage();
  }
});

// Listener for the Parabolic button on YouTube
chrome.runtime.onMessage.addListener((message, sender) => {
  if (message.type === "openCurrentPage") {
    openParabolicUrl(sender.tab.url, sender.tab);
  }
});

// Remember the latest Microsoft Stream manifest requested by each tab
chrome.webRequest.onBeforeRequest.addListener(async (details) => {
  if (details.tabId < 0) {
    return;
  }
  const tab = await chrome.tabs.get(details.tabId);
  await chrome.storage.session.set({
    [`stream-${details.tabId}`]: {
      video: videoKey(tab.url),
      // Anything after format=dash only selects a part of the stream
      manifest: details.url.replace(/([?&]format=dash)&.*$/, '$1')
    }
  });
}, { urls: ['*://*.svc.ms/transform/videomanifest*'] });
