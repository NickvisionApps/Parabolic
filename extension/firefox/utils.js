function isYouTubeHost(hostname) {
  const host = hostname.toLowerCase();
  return host === 'youtube.com' ||
         host === 'www.youtube.com' ||
         host === 'm.youtube.com' ||
         host === 'music.youtube.com' ||
         host === 'youtu.be' ||
         host === 'www.youtu.be';
}

function trimPlaylistFromUrl(url) {
  try {
    const urlObj = new URL(url);
    if (isYouTubeHost(urlObj.hostname)) {
      urlObj.searchParams.delete('list');
      urlObj.searchParams.delete('index');
      return urlObj.toString();
    }
  } catch (e) {
  }
  return url;
}

function videoKey(url) {
  try {
    const urlObj = new URL(url);
    return urlObj.origin + urlObj.pathname + (urlObj.searchParams.get('id') || urlObj.searchParams.get('UniqueId') || '');
  } catch (e) {
    return '';
  }
}
