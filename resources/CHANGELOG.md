## 🚀 Highlights
Parabolic has been **rewritten in Rust**, with a native interface for each platform (Windows, macOS, and Linux). The new app comes with a brand new icon, a download arrow dropping into parabolic curves over a warm red gradient. Unfortunately, your configuration and credentials will need to be set up again because the new version stores them in an incompatible way.

## ✨ New
- Download media with yt-dlp 2026.12.12
- Get community-made YouTube titles by turning on DeArrow in Settings → Discovery
- Download styled YouTube subtitles by choosing SRV3 or TTML as the preferred subtitle format in Settings → Discovery
- Discover playlists faster by turning on Flatten Playlists in Settings → Discovery
- Use your Safari sign-ins on macOS by choosing Safari for Cookies from Browser in Settings → Network
- Paste links without `https://` in the Add Download dialog
- Process files with FFmpeg 9.1

## 💪 Improved
- Credential Storage by saving sign-ins directly to your system keyring
- Proxy Support by using your system proxy when you don't set one in Parabolic
- Discovery Progress with yt-dlp activity, warnings and playlist item counts
- YouTube Translations of titles and chapters using the closest supported language
- Download Speed by enforcing sleep delays only on YouTube videos
- Cookie Detection by scanning more browser paths across platforms
- Error Messages by explaining them in plain words, with a code, their details and a button to report a bug

## 🛠️ Fixed
### 📥 Downloads
- "Too many requests" errors with auto-generated subtitles, by waiting longer between them
- "Requested format is not available" in playlists
- "HTTP Error 403: Forbidden", by retrying in smaller chunks
- "Requested range not satisfiable" when resuming
- File path too long errors
- Start and end times being ignored (SponsorBlock is skipped when they're set)
- Using aria2 with a SOCKS proxy
- Audio thumbnail cropping errors
- Browser impersonation on Flatpak

### 🔍 Discovery
- Channel tabs and nested playlists showing as single items
- TikTok photo posts (you can now download their audio)
- Only English audio for Gaia videos
- Missing YouTube subtitles when using cookies
- Some Facebook videos failing with "cannot parse data"
- Custom arguments such as `--list-formats`
- Infinite discoveries on Windows with some WebP thumbnails
