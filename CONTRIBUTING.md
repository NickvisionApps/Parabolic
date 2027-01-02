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
- [AI/LLM Policy](#aillm-policy)
- [I Want To Contribute](#i-want-to-contribute)
  - [Reporting Bugs](#reporting-bugs)
  - [Error Codes](#error-codes)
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

## AI/LLM Policy

AI/LLM tools can be used with this project, but restrictions apply for contributing to this project.

The Nickvision community can and does develop this project with the help of [Claude](https://claude.com/product/claude-code) AI. Development is directed and tested by humans, and the human author of the code, pull request or issue takes full responsibility for the published and committed code and for releases.

Summary:

* All communication must be human-written. Documentation may be AI-written.
* The human is responsible for what the AI does and must be able to explain it.
* Private AI use is permitted when the output is not shared.
* The `AGENTS.md` files and style guides must be followed.

Detailed:

* **The `AGENTS.md` files and style guides must be followed.**
    [AGENTS.md](AGENTS.md), the `AGENTS.md` files in the crate and other folders, and [CONTRIBUTING.md](CONTRIBUTING.md#styleguides) define the code architecture and code style.
    They must be strictly followed, whether or not you use AI.
    Contributions are checked against them, and pull requests that do not follow them will be rejected.
    Straight "vibe coded slop" is not allowed.

* **Any communication must be written by a human.**
    This includes anything that is intended for human consumption.
    Some examples are issues and PRs, commit messages, or security reports.
    Documentation is the exception and may be written with AI.
* **You are responsible for anything the AI agent is doing.**
    Ensure AI-generated code, contributions, and actions comply with applicable laws and rules, such as intellectual property rights.

    You must be able to explain both the code and the reasoning behind its design choices.
* **The AI is not an author.**
    Do not include the AI as author or co-author.
* **"Private usage" is permitted.**
    If the AI output is used solely by the contributor, then usage is generally allowed.
    This includes any local usage, like asking the AI questions about the codebase, summarizing content, or using AIs to perform a code review of your code before opening a PR.

A failure to comply with the AI/LLM policy may result in closure of any issue or PR without comment.

## I Want To Contribute

### Legal Notice
When contributing to this project, you must agree that you have the necessary rights to the content you contribute, that you take full responsibility for it, including any part created with the help of AI tools (see [AI/LLM Policy](#aillm-policy)), and that it may be provided under the project [license](LICENSE).

### Reporting Bugs

#### Before Submitting a Bug Report

A good bug report shouldn't leave others needing to chase you up for more information. Therefore, we ask that you investigate carefully, collect necessary information and describe the issue in detail in your report. Please complete the following steps in advanced to help us fix any potential bug as fast as possible:

- Make sure that you are using the latest released stable version.
- Determine if your bug is really a bug and not an error on your side. If you are looking for support, you might want to check [this section](#i-have-a-question).
- See if other users have experienced (and potentially already solved) the same issue you are having, check if there is not already a bug report existing for your bug or error in both the [Discussions](https://github.com/NickvisionApps/Parabolic/discussions) and [Issues](https://github.com/NickvisionApps/Parabolic/issues) sections.
- Collect information about the bug:
  - Debug information provided by the application
    - Copy the information from one of these places and paste it in your issue:
      - Windows: Help button → View Debugging Information
      - macOS: Help menu → View Debugging Information
      - Linux: Main Menu → About Parabolic → Troubleshooting → Debugging Information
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

### Error Codes

Every error the app shows has one of these codes. An error's details and full report carry the technical reason. Keep this table in step with `parabolic-core`.

| Code | Message | Why it occurs | Shows "Report a Bug" |
| --- | --- | --- | --- |
| ARG-001 | Enter the arguments. | A custom argument is saved with no arguments | No |
| ARG-002 | Enter a name for the argument. | A custom argument is saved with no name | No |
| ARG-003 | An argument with that name already exists. | A custom argument is saved with a name already in use | No |
| ARG-004 | An argument with that name does not exist. | The custom argument being edited or removed no longer exists | Yes |
| DB-001 | The app's database version is incompatible with this release. | The database was last used by a newer version of the app | Yes |
| DENO-001 | The Deno download's zip archive is damaged. | The Deno download has no regular `deno` file in its archive | Yes |
| DEP-001 | A tool the app needs stopped with an error. | A tool exits with an error when asked for its version | Yes |
| DEP-002 | A tool the app needs reported an unreadable version. | A tool reports a version that cannot be parsed | Yes |
| DEP-003 | A tool the app needs did not report its version. | A tool prints no version | Yes |
| DISC-001 | yt-dlp could not discover media at this address. | yt-dlp fails on a link | Yes |
| DISC-002 | yt-dlp could not parse media at this address. | yt-dlp succeeds but returns no media data | Yes |
| DISC-003 | The batch file has no links. | A batch file has no links | No |
| DL-001 | yt-dlp could not download the media. | yt-dlp exits with an error while downloading | Yes |
| DL-002 | A file with this name already exists and replacing files is turned off. | The file already exists and overwriting is off | No |
| HIST-001 | This item is no longer in the history. | The history item being read or removed no longer exists | Yes |
| HTTP-001 | Could not connect. Check your internet connection and proxy. | A request cannot connect or times out | No |
| HTTP-002 | A request to a website failed. | A request fails for any other reason | Yes |
| IO-001 | The app does not have permission to use a file or folder. | The system denies access to a file or folder | No |
| IO-002 | There is not enough free disk space. | The disk is full | No |
| IO-003 | A file or folder could not be read or saved. | Any other file or folder failure | Yes |
| JSON-001 | Some data was not in the expected format. | JSON, such as a release list or saved settings, cannot be parsed | Yes |
| KEY-001 | Enter a name for the credential. | A credential is saved with an empty name | No |
| KEY-002 | Enter a password for the credential. | A credential is saved with an empty password | No |
| KEY-003 | A credential with that name already exists. | A credential is saved with a name already in use | No |
| KEY-004 | This credential no longer exists. | The credential being saved or removed no longer exists | Yes |
| M3U-001 | A playlist file cannot be made for this file type. | A download with a generic file type is added to a playlist file | Yes |
| M3U-002 | A file could not be added to the playlist file. | A file path cannot be written to a playlist file | Yes |
| M3U-003 | Some files could not be added to the playlist file. | Two or more files cannot be added to a playlist file | Yes |
| OS-001 | Your system could not complete this action. | A platform action fails, such as a file picker, the clipboard or opening a disk image | Yes |
| PROC-001 | The action was cancelled. | A running task or update download is cancelled | No |
| REC-001 | This download to recover could not be found. | The unfinished download being removed no longer exists | Yes |
| SQL-001 | The app's saved data could not be read or changed. | The database fails, such as when it is read-only | Yes |
| TEXT-001 | Some text could not be read. | A tool's version output is not valid UTF-8 | Yes |
| UPD-001 | The folder for temporary files could not be found. | The system gives no cache folder for an update | Yes |
| UPD-002 | The folder for app data could not be found. | The system gives no data folder for a yt-dlp or Deno update | Yes |
| UPD-003 | The downloaded update is damaged. Try again. | A downloaded update does not match its checksum | Yes |
| UPD-004 | Updates could not be looked up. | The repository to check for updates is invalid or unknown | Yes |
| UPD-005 | The update cannot be checked for damage, so it was not used. | A release has no SHA-256 checksum | Yes |
| VAULT-001 | Your system's password storage could not be used. | The system password store fails | Yes |
| VER-001 | A version number could not be read. | The saved "What's New" version cannot be parsed | Yes |
| VID-001 | A video height is not valid. | A resolution has a height that is not a number | Yes |
| VID-002 | A video resolution is not valid. | A resolution is not in a recognized format | Yes |
| VID-003 | A video width is not valid. | A resolution has a width that is not a number | Yes |
| ZIP-001 | A downloaded archive could not be opened. | The Deno download cannot be unzipped | Yes |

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

Parabolic shows the language chosen in its settings. When the setting is left to follow the system, Parabolic uses the first of the `LC_ALL`, `LC_MESSAGES` and `LANG` environment variables that is set, falling back to the system's language. You can pick the language in the app's settings, or test a translation from the terminal without changing your system's language:

- Linux and macOS:

  ```bash
  LANG=de_DE.UTF-8 cargo run
  ```

- Windows (PowerShell):

  ```powershell
  $env:LANG = "de"; cargo run
  ```

Once all changes to your translation file are made, commit these changes and create a pull request to the project.

### Your First Code Contribution

#### Project Structure

Parabolic is written in [Rust](https://www.rust-lang.org). All of its logic lives in one shared library, and each platform has its own native user interface on top of it:

| Platform | Crate | User interface |
|---|---|---|
| Windows | `parabolic-windows` | [WinUI 3](https://learn.microsoft.com/windows/apps/winui/winui3/), through [windows-reactor](https://crates.io/crates/windows-reactor) |
| macOS | `parabolic-macos` | [AppKit](https://developer.apple.com/documentation/appkit), through [objc2](https://github.com/madsmtm/objc2) |
| Linux | `parabolic-linux` | Native Linux user interface |

The repository is a [Cargo workspace](https://doc.rust-lang.org/cargo/reference/workspaces.html) split up into the following folders:

##### crates/parabolic-core

A library containing all of the platform-independent logic of the app:

- `migrations` => SQL migrations for Parabolic's SQLite database, registered in `src/database.rs` and applied with [rusqlite](https://github.com/rusqlite/rusqlite).
- `src/download.rs`, `discovery.rs`, `ytdlp.rs`, `process.rs`, `aria2.rs`, `ffmpeg.rs`, `deno.rs`, etc... => Discovering media and downloading it with yt-dlp, and locating and updating its dependencies.
- `src/config.rs`, `history.rs`, `keyring.rs`, `recovery.rs`, `database.rs` => Persisting the app's configuration, download history, credentials and recoverable downloads.
- `src/translation.rs` => Loading translations and formatting translated messages.
- `src/app.rs` => Information about the app (id, name, version, repository, etc...), app updates and how it was deployed (Flatpak, AppImage, macOS app bundle, etc...).
- `src/debug.rs` => The debugging report that users paste into bug reports.

##### crates/parabolic-macros

The `Configure` derive for `parabolic-core`'s options and the `HumanError` derive that gives each of its errors a code and description.

##### crates/parabolic-app

The `parabolic` executable. It starts the user interface of the platform it is built for. Its `build.rs` extracts the translatable messages, compiles the translations and copies the yt-dlp plugins next to the executable. On Linux it also compiles the app's resources there, and on Windows it copies the icon and places the Windows App Runtime there.

##### crates/parabolic-windows, parabolic-macos and parabolic-linux

The user interface of each platform. They use `parabolic-core` for all of their data and logic, so logic that is not specific to a platform belongs in `parabolic-core`.

##### resources

Files used to build and package the app:

- `po` => The translation files (see [Providing Translations](#providing-translations)).
- `yt-dlp-plugins` => yt-dlp plugins that are shipped with the app.
- `linux` => The desktop entry, AppStream metadata, icons and their GResource list, Flatpak manifest and its generated sources.
- `macos` => The `Info.plist` template, the Icon Composer files and `bundle.sh`, which wraps the executable into `Parabolic.app`.
- `windows` => The Inno Setup script for the Windows installer.
- The app's icons and default thumbnail.

##### extension

The browser extensions for Chrome and Firefox, which send URLs from the browser to Parabolic.

#### Prerequisites

All platforms require:

- The stable [Rust](https://www.rust-lang.org/tools/install) toolchain, installed with `rustup`
- [gettext](https://www.gnu.org/software/gettext/), which provides the `xgettext`, `msgmerge` and `msgfmt` tools used to build translations

Each platform also requires the following:

##### Windows

- [Visual Studio](https://visualstudio.microsoft.com/downloads/) or the Visual Studio Build Tools with the **Desktop development with C++** workload
- An internet connection for the first build, which downloads the [Windows App Runtime](https://learn.microsoft.com/windows/apps/windows-app-sdk/) that is shipped with the app
- gettext, which can be installed with [MSYS2](https://www.msys2.org) (`pacman -S mingw-w64-x86_64-gettext-tools`, or `mingw-w64-clang-aarch64-gettext-tools` on ARM64). Add the matching MSYS2 `bin` folder to your `PATH`.

##### macOS

- [Xcode](https://developer.apple.com/xcode/) 26 or later (the Command Line Tools alone cannot compile the app icon)
- gettext, which can be installed with [Homebrew](https://brew.sh) (`brew install gettext`)

##### Linux

- A C compiler, gettext and the development files of GTK 4.22, libadwaita 1.9 and GLib:
  - Debian/Ubuntu:

    ```bash
    sudo apt install build-essential gettext libadwaita-1-dev libglib2.0-dev libgtk-4-dev pkg-config
    ```

  - Fedora:

    ```bash
    sudo dnf install gcc gettext glib2-devel gtk4-devel libadwaita-devel pkgconf-pkg-config
    ```

#### Building and Running

Once all prerequisites are installed, run the app from the root of the repository with:

```bash
cargo run
```

On macOS, this wraps the executable into `target/debug/Parabolic.app` (using `resources/macos/bundle.sh`) and launches the app bundle.

To build an optimized release instead, run:

```bash
cargo build --release
```

The `parabolic` executable, along with its `locale` and `plugins` folders, is placed in `target/debug` or `target/release`. On Linux, `org.nickvision.tubeconverter.gresource` is placed there too. On Windows, `icon.ico` and the Windows App Runtime files are placed there and must stay next to the executable.

Parabolic downloads with [yt-dlp](https://github.com/yt-dlp/yt-dlp), [FFmpeg](https://ffmpeg.org), [aria2](https://aria2.github.io) and [Deno](https://deno.com). The app looks for FFmpeg and aria2 next to its executable and then on your `PATH`. For yt-dlp and Deno, it searches the user data directory first, then next to its executable and on your `PATH`.

#### Before Opening a Pull Request

Please make sure your changes are formatted and free of warnings:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
```

Clippy only checks the code built for your platform. If you changed another platform's user interface, please check it on that platform. Don't add `--workspace`, as the user interfaces of other platforms won't build on yours.

#### Packaging

You don't need to package the app to contribute, but these are the files used to create the app's releases.

- **Flatpak**: `resources/linux/org.nickvision.tubeconverter.json` can be built with [flatpak-builder](https://docs.flatpak.org/en/latest/flatpak-builder.html):

  ```bash
  flatpak-builder --user --install --force-clean build-dir resources/linux/org.nickvision.tubeconverter.json
  ```

  The Flatpak builds offline, so the Sources workflow regenerates `resources/linux/cargo-sources.json` and `resources/linux/python3-modules.json`.
- **Windows**: after a release build, place `yt-dlp.exe`, `aria2c.exe`, `ffmpeg.exe`, `ffprobe.exe`, `ffplay.exe` and `deno.exe` in `resources/windows` and compile the installer with [Inno Setup](https://jrsoftware.org/isinfo.php):

  ```powershell
  iscc /DMyAppArch=x64 resources\windows\setup.iss
  ```

- **macOS and AppImage**: the `.dmg` and `.AppImage` are produced by the macOS and Linux workflows in `.github/workflows`.

## Styleguides

Parabolic's code is formatted with [rustfmt](https://github.com/rust-lang/rustfmt) and must be free of [Clippy](https://github.com/rust-lang/rust-clippy) warnings. Beyond that, please follow the conventions of the code around your change:

- Don't add comments, including doc comments. Prefer clear names instead.
- Don't insert blank lines between statements or control-flow blocks inside functions.
- Extract a function to share real logic, not to shorten another. Clippy rejects a private function with one caller, so write it at the caller. Don't add a variable that only renames a simple value.
- Inline a private method that has one caller. Separate per-platform `cfg` versions of a function are fine.
- When several results come from the same items, build them all in one loop instead of going over the items once for each.
- Don't write a private function that only reads a module's const or static. Read it where you use it, however many places that is.
- A function that works mainly on one of our own structs or enums is a method of that type, not a free function that takes it. A module's entry points, such as `download::run`, stay free.
- Add unit tests for logic in `parabolic-core`, run with `cargo test`.
- Declare every module as `pub mod`.
- Write one `use` per crate, grouping its paths (`use std::{env, path::PathBuf};`).
- Give each module in `parabolic-core` that can fail its own `Error` enum derived with [thiserror](https://github.com/dtolnay/thiserror) and `HumanError`. Error messages are lowercase with no trailing punctuation; each variant also gets a code and a plain-language description.
- Wrap direct rusqlite errors in a transparent `Sqlite(#[from] rusqlite::Error)` variant, separately from errors returned by `database::connect()`.
- Construct persisted records from SQLite rows with a private `from_row` constructor on the record type, shared by single-record and list queries.
- Keep struct fields private and expose them through getters (`name()`) and setters (`set_name(...)`), which are always `pub`, as are `from_*` constructors.
- Put default values in `impl Default` and have `new()` return `Self::default()`.
- Declare consts, type aliases, enums, structs, `impl` blocks and functions in that order. Consts never go in an `impl` block, except those a trait requires. A private value only one function uses is a `const` inside that function, not at module level.
- Order declarations within each group, struct fields, enum variants, `match` arms and methods alphabetically, with `new()` first and each setter directly after its getter.
- Use the constants in `app.rs` instead of hard-coding the app's id, name or version, and `app::DEPLOYMENT_MODE` to find files shipped with the app.
- Make every string shown to the user translatable with the functions in `translation.rs`.
- Don't block the user interface thread with slow work, such as network requests or running processes.
- Declare shared dependency versions once, as `major.minor`, in the root `Cargo.toml`'s `[workspace.dependencies]`, keeping the entries alphabetized. Crates only used by one user interface are declared in that crate's `Cargo.toml`.
- Number new database migrations sequentially and register each with `include_str!` at the end of the migration array in `database.rs`. Never edit an applied migration; add a new file for each schema change.

## Join The Project Team

<a href='https://matrix.to/#/#nickvision:matrix.org'><img width='140' alt='Join our room' src='https://user-images.githubusercontent.com/17648453/196094077-c896527d-af6d-4b43-a5d8-e34a00ffd8f6.png'/></a>

## Attribution
This guide was based on a template by [contributing-gen](https://github.com/bttger/contributing-gen).
