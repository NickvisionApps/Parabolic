function showError(tabId, message) {
  browser.action.setBadgeBackgroundColor({ tabId, color: '#e63a3f' });
  browser.action.setBadgeText({ tabId, text: '!' });
  browser.action.setTitle({ tabId, title: message });
}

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
  const schemeUrl = processedUrl.replace(/^https?:\/\//, 'parabolic://');
  browser.action.setBadgeText({ tabId: tab.id, text: '' });
  browser.action.setTitle({ tabId: tab.id, title: 'Parabolic Extension' });
  browser.tabs.update(tab.id, { url: schemeUrl });
}

function createContextMenu() {
  browser.contextMenus.create({
    id: "openParabolicLink",
    title: "Open link in Parabolic",
    contexts: ["link", "page"]
  });
}

function removeContextMenu() {
  browser.contextMenus.remove("openParabolicLink");
}

browser.runtime.onInstalled.addListener(() => {
  browser.storage.sync.get('showContextMenu', (result) => {
    if (result.showContextMenu !== false) {
      createContextMenu();
    }
  });
});

browser.storage.onChanged.addListener((changes, namespace) => {
  if (namespace === 'sync' && changes.showContextMenu) {
    if (changes.showContextMenu.newValue) {
      createContextMenu();
    } else {
      removeContextMenu();
    }
  }
});

browser.contextMenus.onClicked.addListener((info, tab) => {
  if (info.menuItemId === "openParabolicLink") {
    openParabolicUrl(info.linkUrl || info.pageUrl, tab);
  }
});

browser.action.onClicked.addListener((tab) => {
  openParabolicUrl(tab.url, tab);
});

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

browser.runtime.onMessage.addListener((message, sender) => {
  if (message.type === "openCurrentPage") {
    openParabolicUrl(sender.tab.url, sender.tab);
  }
});

browser.webRequest.onBeforeRequest.addListener(async (details) => {
  if (details.tabId < 0) {
    return;
  }
  const tab = await browser.tabs.get(details.tabId);
  await browser.storage.session.set({
    [`stream-${details.tabId}`]: {
      video: videoKey(tab.url),
      manifest: details.url.replace(/([?&]format=dash)&.*$/, '$1')
    }
  });
}, { urls: ['*://*.svc.ms/transform/videomanifest*'] });
