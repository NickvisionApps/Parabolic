from yt_dlp.extractor.bilibili import BiliBiliIE
from yt_dlp.extractor.common import InfoExtractor


class BiliBiliPrefixIE(InfoExtractor):
    _VALID_URL = r'https?://(?:www\.)?bilibili\.com/[^/?#]+/(?P<id>video/[^#]+)'

    def _real_extract(self, url):
        # yt-dlp's BiliBili extractor does not match URLs such as /en/video/
        return self.url_result(f'https://www.bilibili.com/{self._match_id(url)}', BiliBiliIE)
