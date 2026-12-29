# parabolic-macos guide

These rules add to the [root guide](../../AGENTS.md).

AppKit through `objc2`, `objc2-foundation` and `objc2-app-kit`.

- `src/delegate.rs`: `AppDelegate` sets the menu, language and theme, and owns the window controllers. About is the standard AppKit panel (icon, name, version and `NSHumanReadableCopyright` from the bundle) with the translated description as its credits. `new` loads the language before anything translated is built and creates the main window; other windows are created on first use. The app stays running when its last window closes.
- `src/views/main.rs`: `MainWindowController` (window and toolbar). `check_for_updates` (the app menu through `AppDelegate`, and at launch when automatic checks are on) calls `app::check_for_updates` on a background thread. The window subtitle is "Preview" for a prerelease version (else empty), with "Checking for updates..." after it (`Preview | Checking for updates...`) during the check, and returns to the main thread with `dispatch2`. The window has a content view controller so it can present sheets, and shows What's New and View Debugging Information (Help menu, through `AppDelegate`) in a `MarkdownViewController` sheet. The debugging report is built on a background thread while a `LoadingViewController` sheet is up.
- `src/views/settings.rs`: `SettingsDialogController` (window, one toolbar tab per options group and resizing between them). In `src/views/settings/`, each tab is an `NSViewController` subclass in its own `<group>.rs`, with its action and delegate methods. A sheet that only one tab opens is a private class in that tab's module (`ArgumentsViewController` in `postprocessing.rs`, which lists the saved arguments beside the fields of the selected one; they save as they change, and a new one is listed at once and saved when core accepts it). Show sheets with `presentViewControllerAsSheet`, one at a time.
- `src/controls/settings.rs`: what the tabs share: `SettingsDialogControllerRow` and `settings_view`.
- `src/controls/number.rs`: `NumberControl`, a field with a stepper that sends its action when the value changes.
- `src/controls/loading.rs`: `LoadingViewController`, a sheet with a Please Wait heading, a spinner and a gray subtitle.
- `src/controls/markdown.rs`: `MarkdownViewController`, a sheet with a symbol, heading, subtitle and Markdown (adding block breaks, list markers and fonts from the presentation intents). It has a Done button and a Copy button when `copyable`, else an OK button.
- `src/controls/error.rs`: `ErrorAlert`, created with the error text and shown with `run`; used to report errors.
- A removal confirmation is an `NSAlert` shown as a sheet on the window or sheet that holds the item, with the action button first, then Cancel, and neither as the default button.
- Classes are declared with `define_class!`, and a class's instance variables are a struct named `Ivars` in the same file (`<Class>Ivars` for a private class that shares a module).
- Window frame and toolbar layout are saved by AppKit autosave names, not by `window::Options`.
- Inside `define_class!`, declare the protocol impls first (`NSObjectProtocol`, then delegates), then an `impl` with the class's own action methods. Rust methods go in a separate `impl` after the macro.
- A Rust method is named after its selector in snake_case (`themeChanged:` is `theme_changed`).
- `cargo fmt` does not format inside `define_class!`. After changing code in one, and before Clippy, format it with rustfmt through a temporary file, using a script kept outside the repository:
  - for each `define_class!(` block, put everything between the macro's parentheses inside `mod m {` and `}`, run `rustfmt --edition 2024` on that, then put the result back without the wrapper;
  - rustfmt leaves code it cannot fit unformatted without saying so, usually because of a long string, so swap strings over 60 characters for 60-character placeholders first and restore them afterwards;
  - check that only whitespace, commas, braces and semicolons changed, run `cargo fmt --all`, then recheck every `define_class!` block in the crate: no unindented code, and nothing over 100 characters except a string.
- A constructor takes `mtm: MainThreadMarker` and returns `Retained<Self>`. A class without instance variables has no `Ivars` and calls `set_ivars(())`.
- Views created on demand are `OnceCell<Retained<...>>` instance variables filled with `get_or_init`.
- Keep each `unsafe` block around a single call.
- Use `ns_string!` for literals (identifiers, key equivalents, symbol names) and `NSString::from_str(&translation::_g(...))` for translated text.
- Menus are built item by item in `AppDelegate`'s `applicationWillFinishLaunching:`, using the standard AppKit selectors where one exists.
- Use `…` (not `...`) on menu items that need more input, SF Symbols with an accessibility description for toolbar images, and a trailing colon on form labels (`"Theme:"`).
- A settings tab builds its view in `loadView`: it reads its options group, shows an error alert and passes no rows if that fails, and passes its settings to `settings_view` as `SettingsDialogControllerRow`s (control, form label, subtitle).
- `settings_view` builds every tab's `NSGridView`: 4 points between a control and its subtitle, 10 points between settings, and subtitles indented 22 points under a checkbox (a row without a label). Popup buttons and text fields are 250 points wide. An optional footer view sits in the bottom left corner. `selectTab:` resizes the window to the tab's fitting height, keeping its top edge and width.
- Setting subtitles end with a period.
- Change a saved option by chaining the load and the save (`config::x_options().and_then(...)`, returning `config::set_x_options(options)`), so both errors are handled once.
- A number setting is a `NumberControl`, which only takes values in its range. A tab with more than one text field of its own tells them apart by identifier.
- A setting that depends on a checkbox is disabled while it is off and sits with it: on the same row when there is one, else in rows indented 22 points below it (`SettingsDialogControllerRow::new_indented` for a checkbox).
- Toolbar items and settings tabs have a deliberate on-screen order: never alphabetize or otherwise reorder it unless asked. The allowed, default and selectable identifier lists follow that order. Alphabetize only their code (instance variables, `match` or `if` branches and methods), including inside `define_class!`.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under about 200 lines.
