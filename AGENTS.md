# Parabolic guide for agents

Parabolic (`org.nickvision.tubeconverter`) is a desktop frontend for yt-dlp that downloads web video and audio on Windows, macOS and Linux. It is a Rust Cargo workspace: a platform-independent library, one native front end per platform and a binary crate that starts the one for the target. Crates, resources, browser extensions and yt-dlp plugins add rules in their own `AGENTS.md`. When a rule here conflicts with what the surrounding code does, follow the code and point out the conflict.

## Repository

Before planning or changing code in a folder, read its guide.

- `Cargo.toml`: the workspace root. `[workspace.package]` holds the app version, the single source of truth for `app::VERSION`. `default-members` is `parabolic-app` and `parabolic-core`, so a plain `cargo build` builds only the current platform's front end. Clippy lint levels go in `[workspace.lints.clippy]`, which every crate inherits with `[lints]` `workspace = true`.
- `.cargo/config.toml`: static CRT for MSVC and, on macOS, the `cargo run` runner `resources/macos/bundle.sh` and `MACOSX_DEPLOYMENT_TARGET`, kept equal to `LSMinimumSystemVersion` in `Info.plist` and `--minimum-deployment-target` in `bundle.sh`.
- [`crates/parabolic-core`](crates/parabolic-core/AGENTS.md): the synchronous library with all app logic.
- [`crates/parabolic-app`](crates/parabolic-app/AGENTS.md): the binary crate, `build.rs`, runtime paths, packaging and CI. Also read its guide before changing `resources/`, `.github/workflows/` or the app version.
- [`crates/parabolic-linux`](crates/parabolic-linux/AGENTS.md), [`crates/parabolic-macos`](crates/parabolic-macos/AGENTS.md), [`crates/parabolic-windows`](crates/parabolic-windows/AGENTS.md): the native front ends.
- [`resources/`](resources/AGENTS.md): data files, never kept in `src/`: the changelog, translations (`po/`, translated through Weblate), yt-dlp plugins, per-platform packaging files and app icons.
- [`extension/`](extension/AGENTS.md): the Chrome and Firefox extensions, which send URLs to Parabolic through the `parabolic://` scheme.

## Front end GUIs

Core calls are synchronous, so a front end must not run slow ones (network, processes) on the UI thread.

- Keep app logic in `parabolic-core`; front ends only present it and call it.
- Match what the other front ends show and do, in each platform's own style. When it is unclear whether a difference is style or a mistake, or whether a change belongs on the others too, ask with the ask question tool first. Intended differences: Windows uses a plain dialog title and saves credentials from a dialog, while Linux and macOS dialogs keep an icon and save each field as it changes.
- Use what the platform provides first. Use another crate or your own code only when the platform has nothing for the job or the alternative is a real improvement, and say what that is.
- Views live in `src/views/`, a module per window or view. A dialog or pane tied to one view lives in its module; a large view may be split into submodules.
- Reusable pieces live in `src/controls/`. They may use `translation`, and include only generic dialogs that do not rely on app logic or settings.
- Name `.rs` files with one word, without underscores. Group controls by subject (`controls/icon.rs`), not a file per control.
- Show a loading dialog as soon as slow work starts, except keyring calls. Never time or delay a call or its dialog.
- Import core modules and call through them (`window::Options::load()`, `translation::_g("Help")`).
- Strings that name the app use the `AppName` context: `_p("AppName", "About Parabolic")`.
- Menu items, buttons and titles use title case.
- Write an ellipsis as `…`, never three periods. It ends a menu item or button that needs more input before it acts, and text describing work in progress, but not a title.
- A setting applies as soon as it changes: change and save its options with `configure` and show any error. There is no Save button.
- Say "Remove", not "Delete", for taking something out of the app. The exceptions are a system's standard Delete command (the macOS Edit menu) and a subtitle that explains a "Remove" setting without repeating its title.
- Ask for confirmation before permanently removing something the user made or collected, when it cannot be undone. Do not confirm what one click undoes, such as turning a setting off.
- A confirmation's title is a question naming the action (`"Remove Argument?"`), its text names the item, and its buttons are the action (`"Remove"`) and `"Cancel"`, never Yes, No or OK.
- A validation or error message takes no space until it shows.
- A search placeholder names what it searches.
- A failed add keeps what was typed.
- A constructed object that needs more setup before it is returned is named `this`.

## Workflow

### Planning

- Re-read this file and the guides involved before planning or writing code in every task; they change between tasks.
- Make only the change that was asked for. A bug or build fix gets the smallest change that fixes it: no renames, refactors or unrelated cleanups.
- Ask instead of guessing, especially about API specs and other external details, and ask before acting on design decisions, extra fixes and confirmations.
- Before changing, moving or inlining code, work out what it leaves behind (pass-through types, getters and parameters, needless helpers, unused variants and imports, stale guide text). Suggest these cleanups up front with the ask question tool and complete the approved ones in the same change.
- Plans contain the complete code for every file they create or change. Settle open questions first, then apply the code exactly as approved.
- Never run `git commit` or `git push`; leave every change uncommitted for review.
- In cloud sessions, finish with one patch file; never open a PR.
- Follow the [AI/LLM policy](CONTRIBUTING.md#aillm-policy): never write issues, PRs, commit messages, review replies or security reports, and never add an AI as author or co-author. Documentation is fine.
- Write unit tests only in `parabolic-core`, and run them with `cargo test`. Run commands to check behavior, such as yt-dlp with our plugins.

### Verification

- `cargo build` / `cargo run` from the root. On macOS the runner bundles the binary into `target/<profile>/Parabolic.app` and launches it (`PARABOLIC_BUNDLE_ONLY=1` only bundles); test binaries run directly.
- gettext (`xgettext`, `msgmerge`, `msgfmt`) must be on `PATH` (MSYS2 on Windows, Homebrew on macOS).
- After every code change, run `cargo fmt --all` and then `cargo clippy --all-targets -- -D warnings`, and fix every error and warning. Do not pass `--workspace`: front ends compile only on their own platform. Say which changed code Clippy could not check.
- After every change, look for dead code it leaves behind (search for callers: Clippy misses unused `pub` items), review the diff and report the findings.
- Check the new code against every rule in this file and the guides of the folders changed.
- Check review comments and subagent or research findings against the code, and against the docs for the crate version in `Cargo.toml`, before acting on or reporting them. Say when one is wrong or only partly right.
- Never state what the compiler needs (annotations, lifetimes, clones, bounds) without verifying it with Clippy or rust-analyzer; if unverified, say so.
- Before adding a derive or trait impl, search for an existing `impl Trait for Type`, such as a hand-written `Deserialize`.

## Code

### Style

- No comments in code, including doc comments. The yt-dlp plugins keep their upstream comments.
- No blank lines between statements or control-flow blocks inside functions.
- Extract a function for a separate job or to share real logic, never to wrap a line or two or only to shorten its caller. Define helpers at module scope, not as named local closures.
- Do not write a private function that only reads a module's const or static, even with many callers: read it where it is used.
- A function that works mainly on one of our own structs or enums is a method of that type, not a free function that takes it. A module's entry points, such as `download::run`, stay free.
- Inline a private helper that is a single expression, at every caller. Getters, setters and trait impls are exempt.
- Inline a private function with one caller when it does the work the caller is named for, such as the filtering and comparing in a check for updates or the copying in a download, however long the caller gets. Keep it when it does a separate job, even as one part of the caller's: writing a credential's database row apart from its keyring secret, or adding the folders of one kind of install (`add_snap_roots`). A helper its caller uses several times with different conditions, such as a filter that takes a closure, is not shared logic or a separate job: inline it at each call, as a function whose behavior changes per call does no one job, and writing a short fallback twice is clearer than passing the difference in.
- Do not separate twice: when a function does little more than call another that nothing else calls, inline the second into it. Front-end event handlers, trait impls and the getters and setters the field rule requires are exempt. A helper for a distinct job, such as building a value that the caller caches, is no exception. Per-platform `cfg` versions of a function are.
- Write alerts and dialogs at each call site (a failed setting save goes through the traits' `configure`), but put setup shared by many system controls in an extension trait.
- Add to a toolkit type with an extension trait in `src/helpers/traits.rs`, not a free function or an empty struct, named `<Type>Ext` ([RFC 445](https://rust-lang.github.io/rfcs/0445-extension-trait-conventions.html); add `Prb` if the toolkit has that name).
- Name other traits with a verb, else a noun, then an adjective, without suffixes such as `-able`; a trait with one main method may share its name ([RFC 344](https://rust-lang.github.io/rfcs/0344-conventions-galore.html)).
- No variable that only renames a simple value. One used once must name a step, fix the order or flatten a long expression.
- Write procedural code: build a result one statement at a time, in its final order, appending to it directly. Do not nest `match` blocks or `else if` chains inside a collection literal, a struct literal or a `format!` argument (bind the value first; one `if`/`else` between two fixed values is fine), or fill a `Vec` only to join it. A nested `format!` is fine.
- Go over a collection once: when several results come from the same items, such as filtering, setting flags and splitting them into groups, do it all in one loop instead of a chain of separate `filter`, `any` and `partition` passes with temporary lists.
- Write fixed items out explicitly, such as a report's lines and their queries; plain lines may share a `format!`. Do not loop over a hardcoded array of labels and values.
- Do not construct and destructure tuples of collections to combine them; build one collection in the desired order.
- Do not `match` a tuple of conditions to write out every combination. Choose the base value with one `if`/`else`, then apply each modifier in its own `if`, so every string appears once.
- Represent distinct priorities or phases with enum variants, not magic numbers; use an explicit sequence when their order matters.
- Follow the structure, formatting and naming of the code around the change.
- When a branch decides which object a statement acts on, call it inside each branch of an `if`/`else`, not on an `if` expression such as `(if cond { a } else { b }).call()`. An `if` expression is fine for choosing a value.
- Give a `match` pattern one arm with its condition in an `if` inside, never a guarded arm plus a second arm for the same pattern. A guard is fine when what it rejects falls through to a catch-all that also covers other patterns.
- Only a type's own `impl` blocks read or write its fields directly. Everything else, including module functions in the same file, uses getters and setters, adding one if missing. `from_*` constructors, getters and setters are always `pub`.
- A `CancellationToken` parameter is always last. Create one with `CancellationToken::new()` when kept in a `let`, and with `CancellationToken::default()` when passed straight to a call.

### Modules

- Declare every module as `pub mod`, in `lib.rs` or the parent module's file (`views.rs`, not `views/mod.rs`). No `pub use` or `pub(crate)`.
- Write one `use` per crate, grouping its paths: `use rusqlite::{Connection, params};`.
- Never pass the app id, name, version or repository as parameters, except to the generic repository updater. Use the constants in `app` (`app::ID`, `app::VERSION`, ...).

### Layout

- Declare named types at module scope, never inside functions or blocks.
- Name a private type that only serves one other type after it (`FooState` for `Foo`), so it sorts next to its owner.
- Declare a module's items in this order: consts, type aliases, enums, structs, `impl` blocks, then functions. Alphabetize within each group, with no exceptions, including `Error` enums.
- Declare consts at the top of their module, never in an `impl` block, except those a trait requires, such as `Configure::KEY`. A private value only one function uses is a `const` inside that function, not at module level.
- `impl` blocks follow the order of their types. An inherent `impl` comes before that type's trait impls.
- Public functions come before private ones, each group alphabetized.
- Alphabetize struct fields, enum variants and the matching `match` arms.
- In an `impl` block: `new()`, then `from_*` constructors, then other static constructors (`best_audio`), then methods, each group alphabetized. A setter directly follows its getter.
- Never make a struct field `pub`, even on a plain data struct: add an `impl` with getters (`name()`) and, where needed, setters (`set_name`). Take `impl Into<String>` / `impl Into<PathBuf>` for owned parameters, but plain `Option<String>` where callers pass `None`.

### Constructors and derives

- Put defaults in `impl Default` or `#[derive(Default)]`, and have an argumentless `new()` return `Self::default()`, never the reverse.
- Read persisted settings when needed with `Configure::load` instead of keeping updated copies. Cached derived data reloads when settings change, except the translation catalog, which loads on first use, so a new language applies after a restart.
- Serialized options use `#[serde(default, rename_all = "camelCase")]`, without field renames or legacy PascalCase aliases.
- Serialized enums are integers, never variant names: derive `serde_repr`'s `Serialize_repr` and `Deserialize_repr` with the smallest `#[repr]` that fits (`u8`, then `u16`; signed only for negative values, as in `history::Length`). The value is the discriminant, so append variants or give explicit values, and never reorder.
- Every struct and enum derives `Debug`. Value enums (no or only `Copy` payloads) derive `Debug, Clone, Copy, PartialEq, Eq`. Add other derives only when needed, and remove them with their last use.
- Order derives `Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize, VariantArray`.

### Errors

- Give each core module that can fail its own `thiserror` `Error` enum. Never use `String` errors or `.map_err(|e| e.to_string())`.
- Wrap other modules' and crates' errors with `#[error(transparent)]` and `#[from]`.
- Error messages are lowercase with no trailing punctuation.
- Write `Result<T, io::Error>`, not `io::Result<T>`.
- Front ends convert errors to text only to show them.

### Types

- Write a turbofish only when nothing else fixes the type, not when a return type, `match` arm, other branch, `try_join!` or format argument does.
- Keep it when the value is used before anything fixes its type: a field access, index or method call on it, a `for` loop over a `collect`, or a comparison that accepts several types.

### Dependencies

- Declare shared dependencies once, alphabetized, in `[workspace.dependencies]`; crates use `{ workspace = true }` and add their own features. A toolkit crate used by one front end is declared there, and front ends are path dependencies under `parabolic-app`'s target tables.
- Use the `windows` crate, not `windows-sys`.

### Resources and translations

- Resolve shipped files (locale, plugins) through `app::DEPLOYMENT_MODE`, never a bare `current_exe()` lookup, except `icon.ico`, which the Windows front end reads from next to the executable.
- Every string a front end shows, except a command example, goes through the `translation` functions.
- Number placeholders in translated strings (`{0}`, `{0:.2f}`), never `{}`, so translators can reorder them.
- `build.rs` extracts translations with the keywords `_g _n _p _pn _f _fn _fp _fpn`. Add new translation functions there.
- Give a setting a subtitle only when the feature is unclear to people who do not know yt-dlp. It says what the setting does:
  - in one short sentence (two at most) of plain everyday words, in sentence case, starting with a verb where possible;
  - without repeating the title or explaining jargon with jargon (a tool name may follow the plain words, as in "such as yt-dlp nightly builds");
  - with the app's own word for an action ("discover", not "load") and the same shape as similar settings;
  - saying "a file" when no particular file is meant;
  - naming everything it affects, and what happens when it cannot apply, checked against the code.

## yt-dlp plugins

Read [their guide](resources/yt-dlp-plugins/AGENTS.md) before adding, changing, updating or removing one.

- Fix what yt-dlp gets wrong for a site with a plugin, not Rust: a URL its extractor does not accept, missing formats or metadata, or a file needing postprocessing. Do not rewrite site URLs in `network::normalize_url` or match yt-dlp's error text to retry in `discovery`.
- Change Rust for Parabolic's own behavior: the arguments it passes to yt-dlp, how it reads the output, the input it accepts, its settings and its UI. Prefer an existing yt-dlp argument to a plugin.

## Upkeep

- Keep this file, the other guides and `CONTRIBUTING.md` current: in the same change, update every affected description and rule and remove outdated ones.
- Keep this file under 20,000 characters and each other guide under 10,000, aiming for 2,000 to spare, counted with `wc -c`. Check after editing a guide. When one is over, move crate-specific content to its guide or cut what the code already says.
- A guide holds rules, where things live and the reasons the code cannot show. Do not describe what a function, `match` or list already says.
- A module map entry says what the module owns in one or two sentences, plus any rule or trap a caller must know. List entries alphabetically.
- When a change makes an entry longer, first see whether the addition belongs, and replace old text rather than adding to it.
