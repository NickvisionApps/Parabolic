from yt_dlp.downloader import http
from yt_dlp.networking import Request
from yt_dlp.utils.networking import HTTPHeaderDict


class _ParabolicResumeRequest(Request):
    def __init__(self, url, data=None, headers=None, **kwargs):
        super().__init__(url, data, HTTPHeaderDict(headers or {}), **kwargs)


# HttpFD adds Range to the request's headers, which are its own, so the retry after a 416 sends it again
# https://github.com/yt-dlp/yt-dlp/issues/12994
http.Request = _ParabolicResumeRequest
