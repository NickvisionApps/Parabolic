// Function to show an error on the extension icon
function showError(tabId, message) {
  browser.action.setBadgeBackgroundColor({ tabId, color: '#e63a3f' });
  browser.action.setBadgeText({ tabId, text: '!' });
  browser.action.setTitle({ tabId, title: message });
}

// Function to format the URL and open the scheme link
async function openParabolicUrl(url, tab) {
  const settings = await browser.storage.sync.get(['trimPlaylist']);
  const key = `stream-${tab.id}`;
  const stream = (await browser.storage.session.get(key))[key];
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
  browser.action.setBadgeText({ tabId: tab.id, text: '' });
  browser.action.setTitle({ tabId: tab.id, title: 'Parabolic Extension' });
  browser.tabs.update(tab.id, { url: schemeUrl });
}

// Function to create the context menu item
function createContextMenu() {
  browser.contextMenus.create({
    id: "openParabolicLink",
    title: "Open link in Parabolic",
    contexts: ["link", "page"]
  });
}

// Function to remove the context menu item
function removeContextMenu() {
  browser.contextMenus.remove("openParabolicLink");
}

// Initialize context menu based on stored settings
browser.runtime.onInstalled.addListener(() => {
  browser.storage.sync.get('showContextMenu', (result) => {
    if (result.showContextMenu !== false) {
      createContextMenu();
    }
  });
});

// Listen for changes in storage to update the context menu
browser.storage.onChanged.addListener((changes, namespace) => {
  if (namespace === 'sync' && changes.showContextMenu) {
    if (changes.showContextMenu.newValue) {
      createContextMenu();
    } else {
      removeContextMenu();
    }
  }
});

// Listener for context menu: Open link in Parabolic clicks
browser.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId === "openParabolicLink") {
    // If the right click was on a link, use the link's URL.
    // Otherwise, use the current tab's URL.
    openParabolicUrl(info.linkUrl || info.pageUrl, tab);
  }
});

// Listener for action (Extension icon) clicks
browser.action.onClicked.addListener((tab) => {
  // Use the current tab's URL for the action button
  openParabolicUrl(tab.url, tab);
});

// Listener for Keyboard shorcut command(Alt+P, Alt+O)
browser.commands.onCommand.addListener((command) => {
  if (command === "open-parabolic-current-tab") {
    browser.tabs.query({ active: true, currentWindow: true }, (tabs) => {
      if (tabs.length > 0) {
        openParabolicUrl(tabs[0].url, tabs[0]);
      }
    });
  };
  if (command === "open-parabolic-options") {
    browser.runtime.openOptionsPage();
  }
});

// Listener for the Parabolic button on YouTube
browser.runtime.onMessage.addListener((message, sender) => {
  if (message.type === "openCurrentPage") {
    openParabolicUrl(sender.tab.url, sender.tab);
  }
});

// Remember the latest Microsoft Stream manifest requested by each tab
browser.webRequest.onBeforeRequest.addListener(async (details) => {
  if (details.tabId < 0) {
    return;
  }
  const tab = await browser.tabs.get(details.tabId);
  await browser.storage.session.set({
    [`stream-${details.tabId}`]: {
      video: videoKey(tab.url),
      // Anything after format=dash only selects a part of the stream
      manifest: details.url.replace(/([?&]format=dash)&.*$/, '$1')
    }
  });
}, { urls: ['*://*.svc.ms/transform/videomanifest*'] });
