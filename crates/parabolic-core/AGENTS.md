# parabolic-core guide

These rules add to the [root guide](../../AGENTS.md).

## Module map

- `app`: constants, deployment mode and checking for and downloading updates (on Linux only an AppImage checks for Parabolic itself). `COPYRIGHT` matches `NSHumanReadableCopyright` in the macOS `Info.plist`.
- `aria2`, `postprocessing`: aria2, postprocessor and embedding options.
- `audio`, `file`, `subtitle`, `video`: media types. Their `Display` output is translated, and resolution parsing accepts English and translated best/worst labels.
- `batch`: reads `.txt` files of URLs with optional folders and filenames, separated by `|`.
- `config`: app settings, one JSON value per options struct under a snake_case key; a missing key gives the default. A new `Configure` type derives it with a key no other uses (see the macro guide).
- `cookies`: browsers and `--cookies-from-browser`.
- `database`: the SQLite file `parabolic.db` and its migrations, in `migrations/`.
- `debug`: `report()`, pasted into bug reports, so redact any new secret setting there. It runs the tools: call it off the UI thread.
- `dependencies`, `deno`, `ffmpeg`: find the tools, as `aria2` does, and read their versions. yt-dlp and Deno use the downloaded copy unless the bundled or `PATH` one is newer; the chosen path is cached until an update or its file is gone. `dependencies::install` moves the old file aside on Windows, because a running one can't be overwritten.
- `discovery`: runs yt-dlp on a URL or batch file and returns the media it offers. `use_dearrow` is a discovery option because DeArrow only changes the suggested title.
- `download`: download entries, their options and `run`. Shortening a filename keeps a trailing ` [id]`, which tells items with the same title apart. SponsorBlock is skipped for a time frame, as its times refer to the full video. aria2c is not used with a SOCKS proxy, which it does not support. Output templates are absolute and escaped, because yt-dlp expands `$`, `%` and environment variables in them; `$$` does not escape.
- `error`: the `HumanError` trait every `Error` implements, the `Report` a dialog shows and the prefilled GitHub issue, whose field names are the `id`s in `.github/ISSUE_TEMPLATE/bug.yml`. Error descriptions are UI text that lives in core. Error details are redacted with `human::Privacy::redact_home`.
- `history`: download history. Reads and writes prune expired records; saving options does not.
- `human`: translated, readable text for bitrates, sizes, speeds, ETAs and times, and `redact_home` for text people share. `time` is also the format ffmpeg receives.
- `keyring`: credentials, with metadata in the database and passwords in the system keyring. `all` reads every password, empty when missing, so front ends run it off the UI thread behind a loading dialog. The UUID `id` keys both, so a rename leaves the keyring alone. Write the keyring first and restore it if the database write fails. `update` takes the previous value and touches the keyring only when the password changed, so front ends call it on the UI thread as other fields change. Save a name only once its field is left or entered, or half-typed names are stored. `add`, a password change and `remove` can prompt the user: run them off the UI thread, disabling what they change, then call `all` again on that thread. `validate` holds the checks of `add` and `update`; front ends call it rather than compare names. An icon is the platform's own name for it (Adwaita icon, SF Symbol or glyph code), empty for the default.
- `m3u`: writes playlists.
- `network`: proxy, cookies, the shared HTTP client and URL cleanup. Every request uses `blocking_http_client()`, and requests and yt-dlp both use `proxy_url()`. `system_proxy_url()` returns only what reqwest would not read itself, from `gio` on Linux, `objc2-system-configuration` on macOS and `windows-registry` on Windows. Front ends validate URLs with `normalize_url`.
- `process`: runs a process with line callbacks and cancellation. A lone `\r` also ends a line, as aria2c on Windows ends its progress with nothing else. On Windows it waits for the children of a program that ends by itself; cancelling or Parabolic dying kills them all.
- `recovery`: unfinished downloads. `all` fills in their credentials with one `keyring::all` call, made only when a record needs one, so run it like `keyring::all`.
- `thumbnail`: fetches and caches thumbnails, with an embedded fallback. PNG and JPEG pass through. WebP, GIF and SVG become PNG because a system may lack their decoders. SVG images cannot load external files.
- `tours`: which tours the user completed, in which app version. Each `Tour` discriminant is its database key.
- `translation`: the gettext catalog and `_g`-style functions. The catalog loads on first use and never reloads; if the settings cannot be read, it follows the system language. Codes are BCP 47 (`pt-BR`); only `.po` names, `LINGUAS` and locale folders use gettext's `_`.
- `update`: update options, `Component` and verified, cancellable downloads of GitHub release assets, for Linux, macOS and Windows on aarch64 and x86_64 only. A new `Component` needs its owner mapped in `check_for_updates`.
- `window`: theme and window geometry.
- `ytdlp`: the yt-dlp executable, its updates, arguments and progress lines, and YouTube language codes. The user's argument string stays last so it can override the rest. Windows passes `--encoding utf-8` so non-ASCII text survives the pipe. A nightly is offered over the same date's stable release, which semver sorts higher. Cookies add the `web_embedded` player client, as logged-in clients can omit subtitles; join other `youtube:` extractor arguments into that argument. `mark_outdated()` here and in `deno` makes checks offer the latest release until it is installed or the app restarts.

## Data and ordering

- Persistence functions open their own connection with `database::connect()`; callers never pass one.
- Build what a row holds with a `pub fn from_row` returning `rusqlite::Result<Self>`, shared by all its queries. An unknown stored value is an error. Do not implement `FromSql` or filter rows after `query_map`.
- An enum column stores its discriminant: give explicit values and never change them. Do not seed rows for what an enum lists; a missing row means the default.
- Persistence modules expose only what they need of `save` / `save_all`, `all`, `clear`, `get(key)` and `remove(key)` (both `NotFound` when there is no row) and `remove_all(&[key])`. Bulk operations start no transaction for an empty slice. `keyring` has `add` and `update` in place of `save`, and both reject a taken name.
- Each persistence `Error` has `Sqlite(#[from] rusqlite::Error)` for rusqlite errors and `Database` for `database::connect()`.
- For a schema change, add the next numbered file in `migrations/` and register it with `include_str!` at the end of the array in `connect` (`database.rs`). Never edit an applied migration or add a migration table (`PRAGMA user_version` tracks them).
- Secrets never reach the database or serialized JSON: passwords use `#[serde(skip_serializing)]`. Use rusqlite's `serde_json` support for JSON in `TEXT` columns.
- `ytdlp::Media`, `Format` and `Thumbnail` describe yt-dlp's media JSON. Every field uses `serde_with`'s `DefaultOnError`, with `VecSkipError` inside it for lists, so one odd value cannot fail a discovery.
- Order results where they're produced (`ORDER BY`, or `sort_by` when setting or loading a list). Don't add `impl Ord` unless something sorts with it.
- Shared caches and HTTP clients are a `static LazyLock` inside the function that uses them, except the translation catalog, which several share.
- An enum's `Display` lists every variant, with no `Debug` output, so renaming a variant cannot change what users see.
- An enum offered as choices derives strum's `VariantArray`, or implements it when a choice is for one platform, and front ends use its `VARIANTS`. Declare it in the order shown, not alphabetically.

## Errors and serialization

- Serialized options use `#[serde(default, rename_all = "camelCase")]`, without field renames or legacy PascalCase aliases.
- Serialized enums are integers, never variant names: derive `serde_repr`'s `Serialize_repr` and `Deserialize_repr` with the smallest `#[repr]` that fits (`u8`, then `u16`; signed only for negative values, as in `history::Length`). The value is the discriminant, so append variants or give explicit values, and never reorder.
- Give each module that can fail its own `Error` enum deriving `thiserror::Error` and `HumanError`. Never use `String` errors or `.map_err(|e| e.to_string())`.
- Wrap other modules' and crates' errors with `#[error(transparent)]` and `#[from]`.
- Error messages are lowercase with no trailing punctuation.

## Processes and callbacks

- Run every process synchronously through `process::run`, which uses `process-wrap` (`std`) to group the process tree and hide windows. Add `KillOnDrop` last: wrappers apply in order, so dropping the child then kills the whole tree.
- Pass the executable separately from its arguments, and keep yt-dlp's arguments as `OsString`.
- Type callback parameters with a `pub type XyzCallback = dyn Fn(...)` alias in the module that calls them, bounded only as needed: nothing on the caller's thread (`update::ProgressCallback`), `Sync` from other threads (`process::OutputCallback`). Take `&XyzCallback` or `Option<&XyzCallback>`, boxing when needed. Give the alias a lifetime when callers pass borrowing closures, and leave it out of parameter types. Take `impl Fn`, `FnMut` or `FnOnce` where needed (`config::Configure`).

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
