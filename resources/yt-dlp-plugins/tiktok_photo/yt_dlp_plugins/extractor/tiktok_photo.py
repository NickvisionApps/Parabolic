from yt_dlp.extractor.common import InfoExtractor
from yt_dlp.extractor.tiktok import TikTokIE


class TikTokPhotoIE(InfoExtractor):
    _VALID_URL = r'https?://(?:www\.)?tiktok\.com/(?P<user>@[^/?#]*)/photo/(?P<id>\d+)'

    def _real_extract(self, url):
        # yt-dlp does not support photo posts, but their /video/ URL gives the audio
        user, video_id = self._match_valid_url(url).group('user', 'id')
        return self.url_result(f'https://www.tiktok.com/{user}/video/{video_id}', TikTokIE, video_id)
