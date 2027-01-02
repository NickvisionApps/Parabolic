[![Rust](https://img.shields.io/badge/Rust-000000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/github/license/NickvisionApps/Parabolic?label=License)](LICENSE)
[![Latest release](https://img.shields.io/github/v/release/NickvisionApps/Parabolic?label=Release)](https://github.com/NickvisionApps/Parabolic/releases/latest)
[![Translation status](https://img.shields.io/weblate/progress/nickvision-tube-converter?server=https%3A%2F%2Fhosted.weblate.org&label=Translated)](https://hosted.weblate.org/engage/nickvision-tube-converter/)
[![Flathub installs](https://img.shields.io/flathub/downloads/org.nickvision.tubeconverter?label=Flathub%20installs)](https://flathub.org/apps/details/org.nickvision.tubeconverter)
[![GitHub downloads](https://img.shields.io/github/downloads/NickvisionApps/Parabolic/total?label=GitHub%20downloads)](https://github.com/NickvisionApps/Parabolic/releases)

<img src="resources/org.nickvision.tubeconverter.svg" alt="Parabolic icon" width="128" height="128">

# Parabolic

**Download video and audio from the web on Linux, Windows and macOS**

[Features](#-features) •
[Install](#-install) •
[Screenshots](#-screenshots) •
[Translate](#-translate) •
[Build](#-build) •
[Contribute](#-contribute)

Parabolic is an easy-to-use app for [yt-dlp](https://github.com/yt-dlp/yt-dlp). Give it a link, choose what you want and download.

## ⚖️ Legal Copyright Disclaimer

> [!CAUTION]
> Videos on YouTube and other sites may be subject to DMCA protection. The authors of Parabolic do not endorse, and are not responsible for, the use of this application in means that will violate these laws.

## ✨ Features

- 🌐 Download from [hundreds of sites](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md)
- 🎵 Save video as mp4, webm, mkv, mov or avi, and audio as mp3, m4a, opus, flac, wav or ogg
- 📃 Download playlists, or many links at once from a batch file
- ⚡ Run several downloads at once, with an optional speed limit and aria2 support
- 📝 Embed metadata, subtitles, chapters and thumbnails
- ✂️ Download only part of a video, or skip sponsored segments with SponsorBlock
- 🍪 Use cookies from your browser or a file, or a saved username and password, for sites that need a sign-in
- 🧩 Built-in yt-dlp plugins fix problems on some sites and add DeArrow titles
- 🛠️ Add your own yt-dlp arguments or use a proxy
- 🖥️ Native interface on each platform: GTK/libadwaita (Linux), WinUI 3 (Windows) and AppKit (macOS)

## 📥 Install

### Linux

<a href="https://flathub.org/apps/details/org.nickvision.tubeconverter">
<img width="200" alt="Get it on Flathub" src="https://flathub.org/api/badge?locale=en">
</a>

<a href="https://github.com/NickvisionApps/Parabolic/releases/latest">
<img width="200" alt="Get AppImage" src="https://raw.githubusercontent.com/srevinsaju/get-appimage/master/static/badges/get-appimage-branding-blue.png">
</a>

### Windows

<a href="https://github.com/NickvisionApps/Parabolic/releases/latest">
<img width="180" alt="Download for Windows" src="https://upload.wikimedia.org/wikipedia/commons/e/e2/Windows_logo_and_wordmark_-_2021.svg">
</a>

Download from **Releases**

### macOS

<a href="https://github.com/NickvisionApps/Parabolic/releases/latest">
<img width="80" alt="Download for macOS" src="https://upload.wikimedia.org/wikipedia/commons/thumb/8/84/Apple_Computer_Logo_rainbow.svg/250px-Apple_Computer_Logo_rainbow.svg.png">
</a>

Download from **Releases**

### Browser extensions

Send links from your browser straight to Parabolic.

<a href="https://addons.mozilla.org/en-US/firefox/addon/parabolic/">
<img alt="Get the Firefox add-on" src="extension/resources/firefox.png">
</a>

**Chrome:** [install manually from the extension folder](extension)

## 📸 Screenshots

<details>
<summary><b>🧩 Chrome Extension</b></summary>

<br>

| Options Page | Right Click Menu |
|:---|:---|
| ![Options Page](extension/resources/Options.png) | ![Right Click Menu](extension/resources/ChromiumContextMenu.png) |

https://github.com/user-attachments/assets/9bd47723-8623-4e47-8e69-d21ac68bdef8

</details>

<details>
<summary><b>🦊 Firefox Extension</b></summary>

<br>

| Options Page | Right Click Menu |
|:---|:---|
| ![Options Page](extension/resources/Options.png) | ![Right Click Menu](extension/resources/FirefoxContextMenu.png) |

https://github.com/user-attachments/assets/866cc587-e9c9-4cc0-bb81-e628e9fc2373

</details>

## 🌍 Translate

Help bring Parabolic to your language on [Weblate](https://hosted.weblate.org/engage/nickvision-tube-converter/).

[![Translation status by language](https://hosted.weblate.org/widget/nickvision-tube-converter/app/matrix-auto.svg)](https://hosted.weblate.org/engage/nickvision-tube-converter/)

## 🔨 Build

Parabolic is written in Rust, with a shared core library and a native interface for each platform.

You need:

- The stable [Rust](https://www.rust-lang.org/tools/install) toolchain
- [gettext](https://www.gnu.org/software/gettext/) (`msys2` on Windows, `brew install gettext` on macOS)
- A platform toolchain:
  - **Linux:** a C compiler and the GTK 4, libadwaita and GLib development files
  - **Windows:** Visual Studio Build Tools with the "Desktop development with C++" workload
  - **macOS:** Xcode 26 or later

Then run:

```bash
cargo run
```

See [CONTRIBUTING.md](CONTRIBUTING.md#prerequisites) for details.

## 🤝 Contribute

Bug reports, ideas, code and documentation are all welcome. Start with [CONTRIBUTING.md](CONTRIBUTING.md).

Want to chat? Join us on [Matrix](https://matrix.to/#/#nickvision:matrix.org).

### Code of Conduct

We follow the [GNOME Code of Conduct](https://conduct.gnome.org/). Please treat everyone with respect.

### AI/LLM policy

The Nickvision community develops this project with the help of [Claude](https://claude.com/product/claude-code) AI. Development is directed and tested by humans, who take full responsibility for what is published and released.

If you use AI to contribute:

- Write all communication yourself. Documentation may be AI-written.
- You are responsible for what the AI does and must be able to explain it.
- Private AI use is fine when the output is not shared.
- Follow the `AGENTS.md` files and style guides.

Read the [full policy](CONTRIBUTING.md#aillm-policy) before contributing. Issues and pull requests that do not follow it may be closed without comment.
