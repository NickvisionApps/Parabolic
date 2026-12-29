from yt_dlp.downloader import http
from yt_dlp.networking.exceptions import HTTPError

_real_download = http.HttpFD.real_download


# A download rejected with HTTP 403 is tried once more as it was, then in 1 MiB chunks
# https://github.com/NickvisionApps/Parabolic/issues/1978
def _parabolic_real_download(self, filename, info_dict):
    for message in ('Retrying', 'Retrying in 1 MiB chunks'):
        try:
            return _real_download(self, filename, info_dict)
        except HTTPError as err:
            if err.status != 403:
                raise
            self.to_screen(f'[download] Got HTTP Error 403. {message}')
    # The parameter overrides the chunk size an extractor asks for, such as YouTube's 10 MiB
    params = self.params
    self.params = {**params, 'http_chunk_size': 1 << 20}
    try:
        return _real_download(self, filename, info_dict)
    finally:
        self.params = params


http.HttpFD.real_download = _parabolic_real_download
