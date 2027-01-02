# parabolic-app guide

These rules add to the [root guide](../../AGENTS.md).

## Build script

- `crates/parabolic-app/build.rs`, when the crates, translations, plugins, icons or Linux resources change:
  - runs `xgettext --language=C++` over copies of every `crates/*/src/**/*.rs` in `OUT_DIR` (the Rust parser misses method calls; C++ cannot read Rust's `\u{…}`, so `build.rs` decodes the ones it lists in the copies; add any new one there), with the keywords `_g _n:1,2 _p:1c,2 _pn:1c,2,3 _f _fn:1,2 _fp:1c,2 _fpn:1c,2,3`;
  - replaces `resources/po/parabolic.pot` and runs `msgmerge --update` on every `.po` only when the extracted messages changed (ignoring `POT-Creation-Date`);
  - compiles each `LINGUAS` language with `msgfmt` into `target/<profile>/locale/<lang>/LC_MESSAGES/parabolic.mo`;
  - copies `resources/yt-dlp-plugins` (without `AGENTS.md` and `README.md`) to `target/<profile>/plugins`;
  - on Linux, compiles `resources/linux/org.nickvision.tubeconverter.gresource.xml` with `glib-compile-resources` into `target/<profile>/org.nickvision.tubeconverter.gresource`, which `parabolic-linux` loads at startup;
  - on Windows, copies `resources/org.nickvision.tubeconverter.ico` (`-devel.ico` for a prerelease version) to `target/<profile>/icon.ico` (the Windows front end and the installer's shortcuts use it from next to the executable), embeds the same icon and the app's name in the executable with `winresource`, and calls `windows_reactor_setup::as_self_contained()`, which stages the Windows App Runtime into `target/<profile>` and embeds its manifest in the executable. The first build downloads it from nuget.org with `curl.exe` and `tar.exe` and caches it in `%LOCALAPPDATA%\windows-reactor-setup`.

## Runtime paths

Files shipped with the app are resolved from the executable's directory `<exe>` according to `app::DEPLOYMENT_MODE`:

| Mode | Translations | yt-dlp plugins | Linux `.gresource` |
|---|---|---|---|
| `AppImage`, `Flatpak` | `<exe>/../share/locale` | `<exe>/../share/org.nickvision.tubeconverter/plugins` | `<exe>/../share/org.nickvision.tubeconverter` |
| `Local`, `Wsl` | `<exe>/locale` | `<exe>/plugins` | `<exe>` |
| `MacOsBundle` | `<exe>/../Resources/locale` | `<exe>/../Resources/plugins` | — |

ffmpeg and aria2c are searched next to the executable and then on `PATH`; yt-dlp and deno search the user data directory first, then next to the executable and on `PATH`.

## Packaging and CI

- `format.yml`: `cargo fmt --check`, and `cargo clippy --all-targets --locked -- -D warnings` on Linux, macOS and Windows, which checks `parabolic-core`, `parabolic-app` and that platform's front end.
- Every download is a fixed version checked against its SHA-256 (the GTK plugin and flatpak-pip-generator are pinned by commit), so a version change updates its checksum too.
- `linux.yml`: AppImages `NickvisionParabolic-{x64,arm64}.AppImage`, built on Ubuntu 26.04 (GTK 4.22, libadwaita 1.9): x64 on `ubuntu-latest`, arm64 on `ubuntu-26.04-arm`. `linuxdeploy` and its GTK plugin bundle the libraries before yt-dlp, ffmpeg, deno and a static aria2c are added, so it does not patch those binaries. The GTK plugin's `GTK_THEME` and `GDK_BACKEND` overrides are removed, so the app follows the system theme and runs natively on Wayland. The bundled glibc requirement is that of Ubuntu 26.04.
- `macos.yml`: `bundle.sh` (which fills `@VERSION@` and, from `resources/po/LINGUAS`, `@LOCALIZATIONS@` in `Info.plist`) plus yt-dlp, deno, ffmpeg and aria2c (with dylibbundler), ad-hoc signed, as `NickvisionParabolic-{x64,arm64}.dmg`. `bundle.sh` compiles the icon with `actool`, so it needs Xcode 26 or later; the runners are `macos-latest` and `macos-26-intel`.
- `windows.yml`: `iscc /DMyAppArch=<arch> setup.iss` with the downloaded tools in `resources/windows/`, as `NickvisionParabolicSetup-{x64,arm64}.exe`. The installer ships everything in `target/release` except Cargo's build directories and files, which includes the staged Windows App Runtime and `icon.ico`. It installs into `{app}\Release` and wipes only that folder, so a shared `{app}` is safe; `UninstallLogMode=overwrite` drops the whole-`{app}` wipe older installers logged.
- `flatpak.yml`: builds the manifest on the GNOME 50 runtime as `org.nickvision.tubeconverter.{x86_64,aarch64}.flatpak`. The Flatpak build is offline and installs to FHS paths under `/app`.
- `sources.yml`: when `Cargo.lock`, `linux.yml`, `sources.yml` or `python3-modules.json` changes, runs `cargo update`, regenerates `resources/linux/cargo-sources.json` and `python3-modules.json` (for the yt-dlp version in `linux.yml`) and commits them to the pull request, or opens one. `python3-modules.json` uses `--prefer-wheels=curl_cffi`, because building `curl_cffi` from source downloads `libcurl-impersonate`, which the offline build cannot do. It also sets `PYTHONHASHSEED`, because the generator writes the extras of `yt-dlp[...]` in set order, which otherwise changes between runs.
- `release.yml`: started by hand with a tag (`2027.1.0`, a `-` makes it a prerelease) and changelog text (`\n` for new lines); creates the tag, builds every platform and publishes the release. `app.rs` matches the asset names above and `update.rs` reads the tag as the version, so keep them in sync.
- `spelling.yml`: codespell.
- Bundled tool versions (yt-dlp, deno, ffmpeg, aria2) are set in the workflows and the Flatpak manifest; bump them in all places together.
- The app version lives in the root `Cargo.toml`, `resources/windows/setup.iss` (`MyAppVersion`) and the metainfo `<releases>`; bump them together.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
