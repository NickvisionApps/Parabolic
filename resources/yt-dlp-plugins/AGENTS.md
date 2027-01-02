# yt-dlp plugins guide

These rules add to the [root guide](../../AGENTS.md).

## Layout and loading

- Each plugin is a folder holding a `yt_dlp_plugins` namespace package: `<plugin>/yt_dlp_plugins/<extractor|postprocessor>/<module>.py`.
- yt-dlp finds classes by suffix: extractors end in `IE` and postprocessors in `PP`. Do not use relative imports.
- `crates/parabolic-app/build.rs` copies this folder, without `AGENTS.md` and `README.md`, to `target/<profile>/plugins`, and packaging takes it from there. `parabolic-core/src/ytdlp.rs` passes that folder to yt-dlp with `--plugin-dir`.
- A postprocessor runs only when yt-dlp is passed `--use-postprocessor <name>`. An extractor needs no argument: plugin extractors are matched before yt-dlp's own, so it takes over every URL it matches, on every platform.

## Plugins

- `bilibili_prefix`: Parabolic's own extractor, which redirects BiliBili URLs with a prefix such as `/en/video/` to `/video/`.
- `dearrow`: the `DeArrow` postprocessor, which replaces YouTube titles with community ones from https://sponsor.ajay.app (data under CC BY-NC-SA 4.0). `discovery.rs` runs it when `discovery::Options::use_dearrow` is on. It comes from https://github.com/QuantumWarpCode/yt-dlp-dearrow.
- `forbidden_chunks`: Parabolic's own patch of yt-dlp's HTTP downloader, so that a download rejected with HTTP 403 twice is tried again in 1 MiB chunks (https://github.com/NickvisionApps/Parabolic/issues/1978). It is in `extractor` only to be loaded without an argument.
- `gaia_languages`: Parabolic's own override of yt-dlp's Gaia extractor, which adds the formats of every audio language from `mediaUrls.byLang`; yt-dlp reads only the English manifest.
- `remove_source_data`: Parabolic's own postprocessor, which removes comment, description, URL and encoder tags from finished files, with `mutagen` where it can and ffmpeg otherwise. `download.rs` runs it when `postprocessing::Options::remove_source_data` is on.
- `resume_range`: Parabolic's own patch of yt-dlp's HTTP downloader, so that resuming a file the server rejects with HTTP 416 starts over instead of failing (https://github.com/yt-dlp/yt-dlp/issues/12994). It is in `extractor` only to be loaded without an argument.
- `soundcloud_titles`: Parabolic's own override of yt-dlp's SoundCloud set and playlist extractors, which adds track titles to flat playlists; yt-dlp leaves them out.
- `srt_fix`: a postprocessor that removes the duplicated lines from auto-generated SRT subtitles. It comes from `yt_dlp_plugins/postprocessor/srt_fix.py` in https://github.com/bindestriche/srt_fix. Our copy also has the "very short subtitle" fix that upstream made only in `simplesrt.py`; keep it when updating.
- `tiktok_photo`: Parabolic's own extractor, which redirects TikTok `/photo/` URLs to `/video/`, which yields the post's audio.

## Adding and updating

- Before adding a plugin, check that neither yt-dlp nor a published plugin already does the job.
- Sites yt-dlp already supports are best fixed in yt-dlp, but a plugin may override a built-in extractor when Parabolic needs the fix before yt-dlp has it. Subclass the built-in extractor with `plugin_name='parabolic'`, start the class name with `_` and change only what is broken. Remove the override once yt-dlp has the fix. An override cannot widen `_VALID_URL`, because compiled yt-dlp builds match with their own precompiled pattern; to accept more URLs, add an extractor that redirects them with `url_result`.
- List every plugin's source in `README.md` and in this guide.
- Update a plugin against the plugin file in its upstream repository. Upstream may fix other copies of the same code (`srt_fix` also has `simplesrt.py` for its command line tool) without changing the plugin, so check those too and ask before porting a fix.
- Remove a plugin, and the code that passes its arguments, once yt-dlp does the same job.
- These are Python files from other projects: keep their structure and comments so they stay comparable with upstream. The Rust style rules do not apply to them.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
