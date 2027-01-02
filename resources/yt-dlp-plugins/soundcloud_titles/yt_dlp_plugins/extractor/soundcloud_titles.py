from yt_dlp.extractor.soundcloud import SoundcloudPlaylistIE, SoundcloudSetIE
from yt_dlp.utils import traverse_obj


def _extract_titled_set(ie, extract_set, playlist, token):
    if ie.get_param('extract_flat') not in (True, 'in_playlist'):
        return extract_set(playlist, token)
    tracks = {str(track['id']): track for track in playlist.get('tracks') or []}
    stubs = [track_id for track_id, track in tracks.items() if not track.get('title')]
    query = {'playlistId': str(playlist['id']), 'playlistSecretToken': token} if token else {}
    # The API returns only the first few tracks of a set in full, and accepts 50 IDs a request
    for start in range(0, len(stubs), 50):
        for track in ie._call_api(
                ie._API_V2_BASE + 'tracks', str(playlist['id']), 'Downloading track titles',
                query={**query, 'ids': ','.join(stubs[start:start + 50])},
                headers=ie._HEADERS, fatal=False) or []:
            tracks[str(track['id'])] = track
    info = extract_set({**playlist, 'tracks': list(tracks.values())}, token)
    for entry in info['entries']:
        entry['title'] = traverse_obj(tracks, (entry['id'], 'title', {str}))
    return info


class _ParabolicSoundcloudPlaylistIE(SoundcloudPlaylistIE, plugin_name='parabolic'):
    def _extract_set(self, playlist, token=None):
        return _extract_titled_set(self, super()._extract_set, playlist, token)


class _ParabolicSoundcloudSetIE(SoundcloudSetIE, plugin_name='parabolic'):
    def _extract_set(self, playlist, token=None):
        return _extract_titled_set(self, super()._extract_set, playlist, token)
