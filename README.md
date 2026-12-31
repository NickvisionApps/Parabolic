<div align="center">

<img src="resources/org.nickvision.tubeconverter.svg" alt="Parabolic icon" width="128" height="128">

# Parabolic

### *A powerful yt-dlp frontend*

[![Translation status](https://hosted.weblate.org/widgets/nickvision-tube-converter/-/app/svg-badge.svg)](https://hosted.weblate.org/engage/nickvision-tube-converter/)
[![Powered by Weblate](https://img.shields.io/badge/Powered%20by-Weblate-blue?style=flat-square)](https://weblate.org/en/)

[Features](#-features) •
[Installation](#-installation) •
[Screenshots](#-screenshots) •
[Building](#-building) •
[Contributing](#-contributing)

</div>

## ✨ Features

<table>
<tr>
<td width="50%">

### 🌐 Versatile Downloads
Powerful frontend for **yt-dlp** with support for [hundreds of sites](https://github.com/yt-dlp/yt-dlp/blob/master/supportedsites.md)

### 🎵 Multiple Formats
Download in **mp4**, **webm**, **mp3**, **opus**, **flac**, and **wav**

</td>
<td width="50%">

### ⚡ Concurrent Downloads
Run **multiple downloads** at the same time

### 📝 Complete Metadata
Support for downloading **metadata** and **video subtitles**

</td>
</tr>
</table>

## ⚖️ Legal Copyright Disclaimer

> [!CAUTION]
> Videos on YouTube and other sites may be subject to DMCA protection. The authors of Parabolic do not endorse, and are not responsible for, the use of this application in means that will violate these laws.

## 📥 Installation

### Choose your platform

<table>
<tr>
<td width="25%">

#### Linux

<a href='https://flathub.org/apps/details/org.nickvision.tubeconverter'>
<img width='200' alt='Download on Flathub' src='https://flathub.org/api/badge?locale=en'/>
</a>

</td>
<td width="25%">

#### Windows

<a href="https://github.com/NickvisionApps/Parabolic/releases">
<img width='180' alt="Download from Releases" src="https://upload.wikimedia.org/wikipedia/commons/e/e2/Windows_logo_and_wordmark_-_2021.svg"/>
</a>

Download the latest version from **Releases**

</td>
<td width="25%">

#### macOS

<a href="https://github.com/NickvisionApps/Parabolic/releases">
<img width='80' alt="Download from Releases" src="https://upload.wikimedia.org/wikipedia/commons/thumb/8/84/Apple_Computer_Logo_rainbow.svg/250px-Apple_Computer_Logo_rainbow.svg.png"/>
</a>

Download the latest version from **Releases**

</td>
<td width="25%">

#### Browser Extensions

[![get-the-addon](extension/resources/firefox.png)](https://addons.mozilla.org/en-US/firefox/addon/parabolic/)

**Chrome:** See [extension folder](https://github.com/NickvisionApps/Parabolic/tree/main/extension) for manual installation instructions

</td>
</tr>
</table>

### 🌍 Translation Status

<div align="center">

[![Translation Status](https://hosted.weblate.org/widget/nickvision-tube-converter/multi-auto.svg)](https://hosted.weblate.org/engage/nickvision-tube-converter/)

**Help us translate Parabolic!** [Click here to contribute](https://hosted.weblate.org/projects/nickvision-tube-converter/)

</div>

## 💬 Chat & Community

<div align="center">

Join our community on Matrix!

<a href='https://matrix.to/#/#nickvision:matrix.org'>
<img width='160' alt='Join our room' src='https://user-images.githubusercontent.com/17648453/196094077-c896527d-af6d-4b43-a5d8-e34a00ffd8f6.png'/>
</a>

</div>

## 🤝 Contributing

We'd love your contribution! See [**CONTRIBUTING.md**](CONTRIBUTING.md) for details on:

- 🐛 How to report bugs
- 💡 How to suggest new features
- 🔧 How to contribute code
- 📖 How to improve documentation

## 📸 Screenshots

<details>
<summary><b>🧩 Chrome Extension</b></summary>

<br>

| Options Page | Right Click Menu |
|:---:|:---:|
| ![Options Page](extension/resources/Options.png) | ![Right Click Menu](extension/resources/ChromiumContextMenu.png) |

https://github.com/user-attachments/assets/9bd47723-8623-4e47-8e69-d21ac68bdef8

</details>

<details>
<summary><b>🦊 Firefox Extension</b></summary>

<br>

| Options Page | Right Click Menu |
|:---:|:---:|
| ![Options Page](extension/resources/Options.png) | ![Right Click Menu](extension/resources/FirefoxContextMenu.png) |

https://github.com/user-attachments/assets/866cc587-e9c9-4cc0-bb81-e628e9fc2373

</details>

## 🔨 Building

Parabolic is written in Rust, with a shared core library and a native user interface for each platform: Windows, macOS and Linux.

### 📦 Dependencies

Besides the stable [Rust](https://www.rust-lang.org/tools/install) toolchain, the following system dependencies are required:

- [gettext](https://www.gnu.org/software/gettext/)
  - Can be installed on Windows using `msys2`
  - Can be installed on macOS using `brew install gettext`
- A platform toolchain
  - Windows: Visual Studio Build Tools with the "Desktop development with C++" workload
  - macOS: Xcode 26 or later
  - Linux: a C compiler and the GTK 4, libadwaita and GLib development files

See [CONTRIBUTING.md](CONTRIBUTING.md#prerequisites) for details.

### 🏗️ Build Process

Once all dependencies are available on the system, simply run:

```bash
cargo run
```

## 📜 Code of Conduct

This project follows the [**GNOME Code of Conduct**](https://conduct.gnome.org/).

We expect all participants to treat each other with respect and contribute to a welcoming and inclusive community.

## 🤖 AI Usage Disclaimer

The Nickvision community can and does develop this project with the help of [Claude](https://claude.com/product/claude-code) AI. Development is directed and tested by humans, and the human author of the code, pull request or issue takes full responsibility for the published and committed code and for releases.

The repository contains detailed [AGENTS.md](AGENTS.md) and [CONTRIBUTING.md](CONTRIBUTING.md) files that define the code architecture and code style. They must be strictly followed. Contributions are checked against them, and pull requests that do not follow them will be rejected. Straight "vibe coded slop" is not allowed.
