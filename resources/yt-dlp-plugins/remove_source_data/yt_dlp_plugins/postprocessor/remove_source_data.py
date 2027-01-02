import os

from yt_dlp.dependencies import mutagen
from yt_dlp.postprocessor.ffmpeg import FFmpegPostProcessor
from yt_dlp.utils import prepend_extension

KEYS = ('comment', 'description', 'encoded-by', 'encoded_by', 'encodedby', 'encoder', 'purl', 'synopsis', 'url')
MP4_ATOMS = ('\xa9cmt', '\xa9enc', '\xa9too', 'desc', 'ldes', 'purl')
MUTAGEN_EXTS = ('.flac', '.m4a', '.mp3', '.mp4', '.ogg', '.opus')


class remove_source_dataPP(FFmpegPostProcessor):
    def run(self, info):
        chapters = (chapter.get('filepath') for chapter in info.get('chapters') or [])
        for path in (info.get('filepath'), *chapters):
            if not path or not os.path.isfile(path):
                continue
            self.to_screen(f'Removing source data from "{path}"')
            try:
                if not self._remove_with_mutagen(path):
                    self._remove_with_ffmpeg(path)
            except Exception as error:
                self.report_warning(f'Unable to remove source data: {error}')
        return [], info

    def _remove_with_ffmpeg(self, path):
        temp_path = prepend_extension(path, 'temp')
        options = [*self.stream_copy_opts()]
        for key in KEYS:
            options.extend(('-metadata', f'{key}='))
        self.run_ffmpeg(path, temp_path, options)
        os.replace(temp_path, path)

    def _remove_with_mutagen(self, path):
        extension = os.path.splitext(path)[1].lower()
        if not mutagen or extension not in MUTAGEN_EXTS:
            return False
        media = mutagen.File(path)
        if media is None:
            return False
        if media.tags is None:
            return True
        if extension == '.mp3':
            for frame_id in ('COMM', 'TENC', 'TSSE'):
                media.tags.delall(frame_id)
            for frame in media.tags.getall('TXXX'):
                if frame.desc.lower() in KEYS:
                    del media.tags[frame.HashKey]
        else:
            for key in list(media.tags.keys()):
                if key.lower() in KEYS or key in MP4_ATOMS or (
                        key.startswith('----:') and key.rsplit(':', 1)[-1].lower() in KEYS):
                    del media.tags[key]
        media.save()
        return True
