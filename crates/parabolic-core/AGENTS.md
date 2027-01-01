# parabolic-core guide

These rules add to the [root guide](../../AGENTS.md).

## Module map

- `app`: constants, deployment mode, checking for and downloading any update (Parabolic, yt-dlp or Deno; on Linux only an AppImage checks for Parabolic itself) and the debugging report. `COPYRIGHT` matches `NSHumanReadableCopyright` in the macOS `Info.plist`. `CHANGELOG` is included from `resources/CHANGELOG.md`. `debugging_information()` is pasted into bug reports, so redact any new secret setting there. It runs the tools: call it off the UI thread.
- `config`: app settings, one JSON value per options struct under a snake_case key. A missing key gives the default. A type's module implements `Configure` for it. Give a new config a `KEY` no other type uses, searching for `const KEY` first: nothing checks it, and types sharing a key overwrite each other. Saving translation options reloads the catalog. Old `config.json` files are not imported.
- `window`: theme, window geometry and sidebar state.
- `tours`: which tours the user has completed, and the app version that completed each. Each `Tour` discriminant is its database key.
- `translation`: the gettext catalog and `_g`-style functions. Front ends call `use_user_language()` at startup and refresh displayed strings after a language change. Codes are BCP 47 (`pt-BR`) everywhere; only `.po` file names, `LINGUAS` and locale folders use gettext's `_`.
- `database`: the SQLite file `parabolic.db` and its migrations.
- `keyring`: credentials, with metadata in the database and passwords in the system keyring, so `all` leaves passwords empty. Each has a UUID `id`, its key in both stores, so a rename leaves the keyring alone. `add` and `update` write the keyring first, outside any database transaction, and undo it if the database write fails. Create one with `add` and change it with `update`, which keeps the stored password when given an empty one. `get`, `add`, `remove` and an `update` with a password can prompt the user, so front ends run them off the UI thread with no loading dialog, disabling what they change until done. An icon is the platform's own name for it (Adwaita icon, SF Symbol or glyph code), empty for the default.
- `history`: download history. Reads and writes prune expired records; saving options does not.
- `recovery`: unfinished downloads. `get(id)` resolves the password, `all()` does not.
- `discovery`: runs yt-dlp on a URL or batch file and returns the media it offers. `use_dearrow` is a discovery option because DeArrow only changes the suggested title.
- `download`: download entries, their options and `run`. SponsorBlock is skipped for a time frame because its segment times refer to the full video. aria2c is not used with a SOCKS proxy, which it does not support. Output templates are absolute and escaped, because yt-dlp expands `$`, `%` and environment variables in them; `$$` does not escape.
- `ytdlp`: the yt-dlp executable, its updates, arguments and progress lines, and YouTube language codes. The user's argument string stays last so it can override the others. Windows passes `--encoding utf-8` so non-ASCII text survives the pipe. A nightly is offered over the stable release of the same date, which semver would sort after it. Cookies add the `web_embedded` player client, because logged-in clients can omit subtitles; other `youtube:` extractor arguments must be joined into that argument. `mark_outdated()` here and in `deno` makes checks offer the latest release until it is installed or the app restarts.
- `process`: runs a process with line callbacks and cancellation, killing leftover children.
- `network`: proxy, cookies, the shared HTTP client and URL cleanup. Every HTTP request uses `blocking_http_client()`; requests and yt-dlp both use `proxy_url()`. `system_proxy_url()` returns only what reqwest would not read itself. Front ends validate URLs with `normalize_url`. The system proxy comes from `gio` 0.22 on Linux, `objc2-system-configuration` and `objc2-core-foundation` 0.3 on macOS and `windows-registry` 0.101 on Windows.
- `postprocessing`, `aria2`: postprocessor, embedding and aria2 options.
- `file`, `audio`, `video`, `subtitle`: media types. Their `Display` output is translated, and resolution parsing accepts both English and translated best/worst labels.
- `cookies`: browsers and `--cookies-from-browser`.
- `thumbnail`: fetches and caches thumbnails, with an embedded fallback. WebP is converted to PNG because a system may lack a WebP decoder.
- `batch`: reads `.txt` files of URLs with optional folders and filenames, separated by `|`.
- `m3u`: writes `.m3u` playlists.
- `update`: update options and verified, cancellable downloads of GitHub release assets, for Linux, macOS and Windows on aarch64 and x86_64 only. Download progress is a whole percentage, reported only when it changes. A new `app::Component` needs its owner mapped in `check_for_updates`.
- `dependencies`, `ffmpeg`, `deno`, `aria2`: find the tools and read their versions. yt-dlp and Deno use the downloaded copy unless the bundled or `PATH` one is newer. The chosen path is cached until an update or until its file is gone. `dependencies::install` puts a downloaded tool in place; on Windows it moves the old file aside, because a running one can't be overwritten.

## Changelog

`resources/CHANGELOG.md` is shown to users in What's New (`app::CHANGELOG`). Keep this layout and leave out empty sections:

- `## 🚀 Highlights`: a short paragraph on the release's biggest change.
- `## ✨ New`: each item is an action to try (`Paste links without `https://` in the Add Download dialog`). A new setting says that it is turned on and where (`by turning on DeArrow in Settings → Discovery`). Bundled tool updates go here, yt-dlp first.
- `## 💪 Improved`: each item starts with a title-case name, then reads on as one phrase (`Proxy Support by using ...`).
- `## 🛠️ Fixed`: plain items naming what was broken, under `### 📥 Downloads` and `### 🔍 Discovery`.
- Never bold anything in a list item. Emojis go on headings only. Never put a colon after an item's name. Use plain words, and drop an item that another line already covers.

## Data and ordering

- Persistence functions open their own connection with `database::connect()`. Callers never pass one.
- Build what a row holds, a record or an enum, with a private `from_row` constructor returning `rusqlite::Result<Self>`, shared by all of its queries. A stored value it does not know is an error. Do not implement `FromSql` or filter rows after `query_map`.
- An enum stored in a column is its integer discriminant: give it explicit values and never change them. Do not seed rows for what an enum already lists; a missing row means the default.
- Persistence modules expose only the operations they need: `add_or_update` / `add_or_update_all`, `all`, `clear`, `get(key)` (`NotFound`), `remove(key)` (`NotFound` when no row was deleted) and `remove_all(&[key])`. Bulk operations start no transaction for an empty slice. Each `Error` has `Sqlite(#[from] rusqlite::Error)` for direct rusqlite errors and `Database` for `database::connect()`. `keyring` has `add` and `update` in place of an upsert, because names must stay unique.
- For a schema change, add the next numbered file in `migrations/` and register it with `include_str!` at the end of the array in `database.rs`. Never edit an applied migration or add a migration table (`PRAGMA user_version` tracks them).
- Secrets never reach the database or serialized JSON: passwords use `#[serde(skip_serializing)]`. Use rusqlite's `serde_json` support for JSON in `TEXT` columns.
- Parse yt-dlp's discovery JSON with `from_ytdlp_json(&Value)` constructors, never a hand-written `Deserialize`. `Serialize`/`Deserialize` derives are for Parabolic's own storage, yt-dlp's progress JSON and cached release metadata, so the formats do not collide.
- Order results where they're produced (`ORDER BY`, or `sort_by` when setting or loading a list). Don't add `impl Ord` unless something sorts with it.
- Shared caches and HTTP clients live in a `static LazyLock` inside the function that uses them (see `thumbnail::image_bytes`), except the translation catalog shared by several functions.
- An enum's `Display` impl lists every variant: no `_` arm and no `Debug` output, so renaming a variant cannot change what users see.
- An enum offered as a list of choices derives strum's `VariantArray`, and front ends use its `VARIANTS`. Declare it in the order shown, not alphabetically.

## Processes

- Run every process synchronously through `process::run`, which uses `process-wrap` 11.1 (`std`).
  - It applies `ProcessGroup::leader()` on Unix, `PropagateThreadDeath` on Linux, `CreationFlags(CREATE_NO_WINDOW)` and `JobObject` on Windows, and `KillOnDrop`.
  - Add `KillOnDrop` last: wrappers apply in order, so dropping the child then kills the whole process tree.
  - Pass the executable separately from its arguments, and keep yt-dlp's arguments as `OsString`.

## Callbacks

- Type every callback parameter with a `pub type XyzCallback = dyn Fn(...)` alias in the module that calls it, with only the bounds the callee needs: none when it calls on the caller's thread (`update::ProgressCallback`), `Sync` when other threads call it (`process::OutputCallback`). Take it as `&XyzCallback` or `Option<&XyzCallback>`, boxing when needed. Give the alias a lifetime (`process::OutputCallback<'a>`) when callers pass a closure that borrows, and leave it out of parameter types: `&OutputCallback`, not `&OutputCallback<'_>`. Take an `impl Fn`, `impl FnMut` or `impl FnOnce` parameter instead where needed, such as `FnOnce` for a closure run once that moves or mutates what it captures (`config::Configure`).

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
