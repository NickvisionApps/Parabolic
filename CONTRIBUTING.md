# Contributing to Nickvision Parabolic

First off, thanks for taking the time to contribute! ❤️

All types of contributions are encouraged and valued. See the [Table of Contents](#table-of-contents) for different ways to help and details about how this project handles them. Please make sure to read the relevant section before making your contribution. It will make it a lot easier for us maintainers and smooth out the experience for all involved. The community looks forward to your contributions. 🎉

> And if you like the project, but just don't have time to contribute, that's fine. There are other easy ways to support the project and show your appreciation, which we would also be very happy about:
> - Star the project
> - Post about it
> - Reference this project in your project's readme
> - [Sponsor](https://github.com/sponsors/nlogozzo) the lead developer

## Table of Contents

- [I Have a Question](#i-have-a-question)
- [I Want To Contribute](#i-want-to-contribute)
  - [Reporting Bugs](#reporting-bugs)
  - [Suggesting Enhancements/New Features](#suggesting-enhancements)
  - [Providing Translations](#providing-translations)
    - [Via Weblate](#via-weblate)
    - [Manually](#manually)
    - [Testing a Translation](#testing-a-translation)
  - [Your First Code Contribution](#your-first-code-contribution)
    - [Project Structure](#project-structure)
    - [Prerequisites](#prerequisites)
    - [Building and Running](#building-and-running)
    - [Before Opening a Pull Request](#before-opening-a-pull-request)
    - [Packaging](#packaging)
- [Styleguides](#styleguides)
- [Join The Project Team](#join-the-project-team)

## I Have a Question

Before you ask a question, it is best to search for existing [Discussions](https://github.com/NickvisionApps/Parabolic/discussions) and [Issues](https://github.com/NickvisionApps/Parabolic/issues) that might help you.

In case you have found a suitable existing issue/discussion and still need clarification, you can write your question in said post. It is also advisable to search the internet for answers first to common error messages.

If you then still feel the need to ask a question and need clarification, we recommend the following:

- Open a [Discussion](https://github.com/NickvisionApps/Parabolic/discussions).
- Provide as much context as you can about what you're running into.
- Provide project and platform versions (Windows, macOS, Linux distro, etc...), depending on what seems relevant.

We will then take care of the question as soon as possible and convert it to a proper issue, if needed.

## I Want To Contribute

### Legal Notice
When contributing to this project, you must agree that you have authored 100% of the content and/or that you have the necessary rights to the content and that the content you contribute may be provided under the project [license](LICENSE).

### Reporting Bugs

#### Before Submitting a Bug Report

A good bug report shouldn't leave others needing to chase you up for more information. Therefore, we ask that you investigate carefully, collect necessary information and describe the issue in detail in your report. Please complete the following steps in advanced to help us fix any potential bug as fast as possible:

- Make sure that you are using the latest released stable version.
- Determine if your bug is really a bug and not an error on your side. If you are looking for support, you might want to check [this section](#i-have-a-question).
- See if other users have experienced (and potentially already solved) the same issue you are having, check if there is not already a bug report existing for your bug or error in both the [Discussions](https://github.com/NickvisionApps/Parabolic/discussions) and [Issues](https://github.com/NickvisionApps/Parabolic/issues) sections.
- Collect information about the bug:
  - Debug information provided by the application
    - Open About Parabolic → Debugging Information and copy the information to the clipboard to paste in your issue.
  - Stack trace (Traceback)
    - Including any error messages thrown by the application
    - You may need to start the application via the terminal/console to receive an error message for a crash.
  - OS, Platform and Version (Distro, Kernel Version, x64/ARM64, etc...)
  - Your input and the output to the application
    - i.e. Steps you took to produce the crash and/or attach any files you may have opened within the app that caused a crash
  - Can you reliably reproduce the issue? And can you also reproduce it with older versions?

#### How Do I Submit a Good Bug Report?

You must never report security related issues, vulnerabilities and bugs (including sensitive information) to the issue tracker nor elsewhere in public. Instead, sensitive issues must be reported and handled via email to <nlogozzo225@gmail.com>.

We use GitHub issues to track bugs and errors. If you run into an issue with the project:

- Open a [new Issue](https://github.com/NickvisionApps/Parabolic/issues/new) and explain the behavior you are experiencing and what you expect to happen.
- Please provide as much context as possible and describe the *reproduction steps* that someone else can follow to recreate the issue on their own system. For good bug reports you should isolate the problem and create a reduced test case.
- Provide the information you collected in the previous section.

Once it has been opened:

- The project team will label the issue accordingly.
- A team member will try to reproduce the issue with your provided steps. If there are no reproduction steps or no obvious way to reproduce the issue, the team will ask you for those steps.
    - Bugs that are not able to be reproduced will not be addressed until they are reproduced. Therefore, it is important to include steps to speed up the fixing process.

### Suggesting Enhancements

This section guides you through submitting an enhancement suggestion for Nickvision Parabolic, **including completely new features and minor improvements to existing functionality**. Following these guidelines will help maintainers and the community in understanding your suggestion and finding related suggestions.

#### Before Submitting an Enhancement

- Make sure that you are using the latest released version.
- Perform a search through [Discussions](https://github.com/NickvisionApps/Parabolic/discussions) and [Issues](https://github.com/NickvisionApps/Parabolic/issues) to see if the enhancement has already been suggested. If it has, add a comment to the existing issue instead of opening a new one.
- Find out whether your idea fits with the scope and aims of the project. It's up to you to make a strong case to convince the project's developers of the merits of this feature. Keep in mind that we want features that will be useful to the majority of our users and not just a small subset.

#### How Do I Submit a Good Enhancement Suggestion?

Enhancement suggestions are tracked as [GitHub issues](https://github.com/NickvisionApps/Parabolic/issues).

- Use a **clear and descriptive title** for the issue to identify the suggestion.
- Provide a **step-by-step description of the suggested enhancement** in as many details as possible.
    - For enhancements to existing functionality, **describe the current behavior** and **explain which behavior you expected to see instead** and why. At this point you can also tell which alternatives do not work for you.
    - For completely new features, **describe what you would like to see from this new feature** in terms of **both functionality and design**. Providing mockups, even if in sketch format, greatly help the team envision what you would like to see.
- **Explain why this enhancement would be useful** to most Parabolic users. You may also want to point out similar projects of other platforms and their solutions to serve as inspiration.

### Providing Translations

Everyone is welcome to translate this app into their native or known languages, so that the application is accessible to everyone.

#### Via Weblate

Parabolic is available to translate on [Weblate](https://hosted.weblate.org/engage/nickvision-tube-converter/)! This is the easiest way to contribute a translation, as no development tools are required.

#### Manually

Parabolic uses [gettext](https://www.gnu.org/software/gettext/manual/gettext.html#PO-Files) for translations. All translation files live in the `resources/po` folder:

- `parabolic.pot` => The template containing every translatable message in the app. It is generated automatically, so never edit it by hand.
- `<lang_code>.po` => The translation for a single language, which can be edited in your favourite `*.po` file editor (or any plain text editor).
- `LINGUAS` => The list of language codes that are built into the app, one per line.

To start translating the app, fork the repository and clone it locally.

To improve an existing translation, edit the matching `<lang_code>.po` file.

To create a new translation:

1. Copy `parabolic.pot` and rename the copy to `<lang_code>.po`, where `<lang_code>` is the language code for your translation. Usually the code is two letters, but it can also be a specific locale code to differentiate between versions of the same language (for example, `pt` and `pt_BR`).
2. **Add the language code to the `LINGUAS` file**, keeping the file in alphabetical order.
3. Fill in the header of the new file (`Language`, `Plural-Forms`, etc...) and translate the English messages.

Some messages contain placeholders such as `{}` or `{0}`, which the app replaces with values at runtime. Keep every placeholder in your translation exactly as it appears in the original message.

Every build regenerates `parabolic.pot` and merges any new messages into every `.po` file. When you open your pull request, only include the changes to the file for your language.

#### Testing a Translation

To see your translation in action, [build and run the app](#building-and-running). Every build compiles the languages listed in `LINGUAS` into a `locale` folder next to the app's executable (`target/debug/locale/<lang_code>/LC_MESSAGES/parabolic.mo`, or `target/debug/Parabolic.app/Contents/Resources/locale` on macOS).

Parabolic shows the language chosen in its settings. When the setting is left to follow the system, Parabolic uses the first of the `LC_ALL`, `LC_MESSAGES` and `LANG` environment variables that is set, falling back to the system's language. This means you can test a translation without changing your system's language:

- Linux and macOS:

  ```bash
  LANG=de_DE.UTF-8 cargo run -p parabolic-gpui
  ```

- Windows (PowerShell):

  ```powershell
  $env:LANG = "de"; cargo run -p parabolic-gpui
  ```

Once all changes to your translation file are made, commit these changes and create a pull request to the project.

### Your First Code Contribution

#### Project Structure

Parabolic is written in [Rust](https://www.rust-lang.org) and its user interface is built with [GPUI](https://www.gpui.rs). With these technologies, Parabolic is built for Windows, macOS and Linux from a single shared codebase.

The repository is a [Cargo workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html) split up into the following folders:

##### crates/parabolic-core

A library containing all of the platform-independent logic of the app:

- `migrations` => SQL migrations for Parabolic's SQLite database, registered in `src/database.rs` and applied with [rusqlite](https://github.com/rusqlite/rusqlite).
- `src/download.rs`, `discovery.rs`, `ytdlp.rs`, `aria2.rs`, `ffmpeg.rs`, `deno.rs`, etc... => Discovering media and running downloads with yt-dlp and its dependencies.
- `src/config.rs`, `history.rs`, `keyring.rs`, `database.rs` => Persisting the app's configuration, download history and credentials.
- `src/translation.rs` => Loading translations and formatting translated messages.
- `src/app.rs` => Information about the app (id, name, version, repository, etc...) and how it was deployed (Flatpak, AppImage, macOS app bundle, etc...).

##### crates/parabolic-gpui

The desktop app. It contains the user interface and uses `parabolic-core` for all of its data and logic. Its `build.rs` extracts the translatable messages, compiles the translations and copies the yt-dlp plugins next to the executable.

##### resources

Files used to build and package the app:

- `po` => The translation files (see [Providing Translations](#providing-translations)).
- `yt-dlp-plugins` => yt-dlp plugins that are shipped with the app.
- `linux` => The desktop entry, AppStream metadata, Flatpak manifest and its generated sources.
- `macos` => The `Info.plist` template and `bundle.sh`, which wraps the executable into `Parabolic.app`.
- `windows` => The Inno Setup script for the Windows installer.
- `screenshots` => Screenshots of the app.
- The app's icons and banner.

##### extension

The browser extensions for Chrome and Firefox, which send URLs from the browser to Parabolic.

#### Prerequisites

All platforms require:

- The stable [Rust](https://www.rust-lang.org/tools/install) toolchain, installed with `rustup`
- [gettext](https://www.gnu.org/software/gettext/), which provides the `xgettext`, `msgmerge` and `msgfmt` tools used to build translations

Each platform also requires the following:

##### Windows

- [Visual Studio](https://visualstudio.microsoft.com/downloads/) or the Visual Studio Build Tools with the **Desktop development with C++** workload
- gettext, which can be installed with [MSYS2](https://www.msys2.org) (`pacman -S mingw-w64-x86_64-gettext-tools`, or `mingw-w64-clang-aarch64-gettext-tools` on ARM64). Add the matching MSYS2 `bin` folder to your `PATH`.

##### macOS

- [Xcode](https://developer.apple.com/xcode/) (the full app, not only the Command Line Tools, as GPUI compiles Metal shaders)
- gettext, which can be installed with [Homebrew](https://brew.sh) (`brew install gettext`)

##### Linux

- A C compiler, `pkg-config`, gettext and the libraries GPUI depends on:
  - Debian/Ubuntu:

    ```bash
    sudo apt install build-essential pkg-config gettext libfontconfig-dev libwayland-dev libx11-xcb-dev libxcb-randr0-dev libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev
    ```

  - Fedora:

    ```bash
    sudo dnf install gcc pkgconf gettext fontconfig-devel wayland-devel libxcb-devel libxkbcommon-devel libxkbcommon-x11-devel
    ```

#### Building and Running

Once all prerequisites are installed, run the app from the root of the repository with:

```bash
cargo run -p parabolic-gpui
```

On macOS, this wraps the executable into `target/debug/Parabolic.app` (using `resources/macos/bundle.sh`) and launches the app bundle.

To build an optimized release instead, run:

```bash
cargo build --release -p parabolic-gpui
```

The `parabolic` executable, along with its `locale` and `plugins` folders, is placed in `target/debug` or `target/release`.

Parabolic downloads with [yt-dlp](https://github.com/yt-dlp/yt-dlp), [FFmpeg](https://ffmpeg.org), [aria2](https://aria2.github.io) and [Deno](https://deno.com). The app looks for FFmpeg and aria2 next to its executable and then on your `PATH`. For yt-dlp and Deno, it searches the user data directory first, then next to its executable and on your `PATH`.

#### Before Opening a Pull Request

Please make sure your changes pass the same checks that run on every pull request:

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
```

#### Packaging

You don't need to package the app to contribute, but these are the files used to create the app's releases:

- **Flatpak**: `resources/linux/org.nickvision.tubeconverter.json` can be built with [flatpak-builder](https://docs.flatpak.org/en/latest/flatpak-builder.html):

  ```bash
  flatpak-builder --user --install --force-clean build-dir resources/linux/org.nickvision.tubeconverter.json
  ```

  The Flatpak builds offline, so `resources/linux/cargo-sources.json` is regenerated by the Sources workflow whenever `Cargo.lock` changes.
- **Windows**: after a release build, place `yt-dlp.exe`, `aria2c.exe`, `ffmpeg.exe`, `ffprobe.exe`, `ffplay.exe` and `deno.exe` in `resources/windows` and compile the installer with [Inno Setup](https://jrsoftware.org/isinfo.php):

  ```powershell
  iscc /DMyAppArch=x64 resources\windows\setup.iss
  ```

- **macOS and AppImage**: the `.dmg` and `.AppImage` are produced by the macOS and Linux workflows in `.github/workflows`.

## Styleguides

Parabolic's code is formatted with [rustfmt](https://github.com/rust-lang/rustfmt) and must be free of [Clippy](https://github.com/rust-lang/rust-clippy) warnings. Beyond that, please follow the conventions of the code around your change:

- Don't add comments, including doc comments. Prefer clear names instead.
- Don't insert blank lines between statements or control-flow blocks inside functions.
- Don't extract a function or local variable that is only used once. Inline it at its only use instead.
- Declare every module as `pub mod` in `lib.rs`, without `pub use` re-exports.
- Write one `use` per crate, grouping its paths (`use std::{env, path::PathBuf};`).
- Give each module its own `Error` enum derived with [thiserror](https://github.com/dtolnay/thiserror). Error messages are lowercase with no trailing punctuation.
- Wrap direct rusqlite errors in a transparent `Sqlite(#[from] rusqlite::Error)` variant, separately from errors returned by `database::connect()`.
- Construct persisted records from SQLite rows with a private `from_row` constructor on the record type, shared by single-record and list queries.
- Keep struct fields private and expose them through getters (`name()`) and setters (`set_name(...)`).
- Put default values in `impl Default` and have `new()` return `Self::default()`.
- Order types, struct fields, enum variants, `match` arms and methods alphabetically, with `new()` first and each setter directly after its getter.
- Use the constants in `app.rs` instead of hard-coding the app's id, name or version, and `app::DEPLOYMENT_MODE` to find files shipped with the app.
- Declare dependency versions once, as `major.minor`, in the root `Cargo.toml`'s `[workspace.dependencies]`, keeping the entries alphabetized.
- Number new database migrations sequentially and register each with `include_str!` at the end of the migration array in `database.rs`. Never edit an applied migration; add a new file for each schema change.

## Join The Project Team

<a href='https://matrix.to/#/#nickvision:matrix.org'><img width='140' alt='Join our room' src='https://user-images.githubusercontent.com/17648453/196094077-c896527d-af6d-4b43-a5d8-e34a00ffd8f6.png'/></a>

## Attribution
This guide was based on a template by [contributing-gen](https://github.com/bttger/contributing-gen).
