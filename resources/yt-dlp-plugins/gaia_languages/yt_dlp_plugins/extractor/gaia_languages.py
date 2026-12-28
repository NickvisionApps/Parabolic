from yt_dlp.extractor.gaia import GaiaIE


class _ParabolicGaiaIE(GaiaIE, plugin_name='parabolic'):
    def _download_json(self, url_or_request, video_id, *args, **kwargs):
        data = super()._download_json(url_or_request, video_id, *args, **kwargs)
        if str(url_or_request).startswith('https://brooklyn.gaia.com/media/'):
            self._media_urls = data['mediaUrls']
        return data

    def _real_extract(self, url):
        info = super()._real_extract(url)
        formats = []
        # Gaia serves each dub as its own manifest and labels the audio of all of them "en"
        for language, m3u8_url in (self._media_urls.get('byLang') or {}).items():
            for media_format in self._extract_m3u8_formats(
                    m3u8_url, info['id'], 'mp4', m3u8_id=language, fatal=False):
                formats.append({
                    **media_format,
                    'language': language,
                    'language_preference': 1 if language == self._media_urls.get('language') else -1,
                })
        if formats:
            info['formats'] = formats
        return info
