# parabolic-macos guide

These rules add to the [root guide](../../AGENTS.md).

AppKit through `objc2`, `objc2-foundation` and `objc2-app-kit`.

- Match the other front ends' behavior in this platform's style. If unsure whether a difference is style or a mistake, or whether to change them too, use the ask question tool first: sheets here keep a symbol, Windows dialogs don't.
- `src/delegate.rs`: `AppDelegate` sets the menu, language and theme, and owns the window controllers. A prerelease version also has a Developer menu, whose items are alphabetical. About is the standard AppKit panel (icon, name, version and `NSHumanReadableCopyright` from the bundle) with the translated description as its credits. `new` loads the language before anything translated is built and creates the main window; other windows are created on first use. The app stays running when its last window closes.
- `src/views/main.rs`: `MainWindowController` (window and toolbar). The window subtitle is "Preview" for a prerelease version. `check_for_updates(requested)` checks on a background thread; only a requested check (the app menu) shows a spinner, an up-to-date alert or an error. The spinner is the `update` toolbar item, without glass. A found update opens its sheet; Download swaps in the progress screen, and closing the sheet cancels. A Parabolic update opens the DMG and quits. It shows What's New and View Debugging Information (Help menu, through `AppDelegate`) in a `MarkdownViewController` sheet. A finished dependency update shows an alert too. The debugging report is built on a background thread while a `LoadingViewController` sheet is up. At launch `AppDelegate` shows the legal disclaimer, a `MarkdownViewController` sheet, until its tour is completed, and What's New until this version's `Changelog` tour is completed by closing it.
- `src/views/settings.rs`: `SettingsDialogController` (window, one toolbar tab per options group and resizing between them). In `src/views/settings/`, each tab is an `NSViewController` subclass in its own `<group>.rs`, with its action and delegate methods. A sheet that only one tab opens is a private class in that tab's module (`ArgumentsViewController` in `postprocessing.rs`).
- `src/controls/settings.rs`: what the tabs share: `SettingsDialogControllerRow` and `settings_view`.
- `src/controls/number.rs`: `NumberControl`, a field with a stepper that sends its action when the value changes.
- `src/controls/loading.rs`: `LoadingViewController`, a progress sheet: an SF Symbol beside a title, a bar (indeterminate until `set_value`) and a description, optionally with Cancel.
- `src/controls/markdown.rs`: `MarkdownViewController`, a sheet with a symbol, heading, optional subtitle and Markdown (adding block breaks, list markers and fonts from the presentation intents). Only the button with the given title ends the sheet with `NSModalResponseOK`. `set_action` replaces its closing with an action.
- `src/controls/error.rs`: `ErrorAlert`, created with the error text and shown with `run`; used to report errors. It is a critical sheet on the main window, so it shows above any open sheet and `run` returns at once; with no main window, such as at launch, it is app-modal.
- A removal confirmation is an `NSAlert` shown as a sheet on the window or sheet that holds the item, with the action button first (with `hasDestructiveAction` set), then Cancel, and neither as the default button.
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
- Pass `self.mtm()` inline wherever a marker is needed; never store it in a local, except for a block or closure that needs a marker and cannot use `self` because it is moved (`let mtm = self.mtm();`, used only inside it).
- Use `ns_string!` for literals (identifiers, key equivalents, symbol names) and `NSString::from_str(&translation::_g(...))` for translated text.
- Menus are built item by item in `AppDelegate`'s `applicationWillFinishLaunching:`, using the standard AppKit selectors where one exists.
- Use SF Symbols with an accessibility description for toolbar images, and a trailing colon on form labels.
- A settings tab builds its view in `loadView`: it reads its options group, shows an error alert and passes no rows if that fails, and passes its settings to `settings_view` as `SettingsDialogControllerRow`s (control, form label, subtitle).
- `settings_view` builds every tab's `NSGridView`: 4 points between a control and its subtitle, 10 points between settings, and subtitles indented 22 points under a checkbox (a row without a label). Popup buttons and text fields are 250 points wide. An optional footer view sits in the bottom left corner. `selectTab:` resizes the window to the tab's fitting height, keeping its top edge and width.
- Setting subtitles end with a period.
- Change a saved option by chaining the load and the save (`config::x_options().and_then(...)`, returning `config::set_x_options(options)`), so both errors are handled once.
- A number setting is a `NumberControl`, which only takes values in its range. A tab with more than one text field of its own tells them apart by identifier.
- A setting that depends on a checkbox is disabled while it is off and sits with it: on the same row when there is one, else in rows indented 22 points below it (`SettingsDialogControllerRow::new_indented` for a checkbox).
- Toolbar items and settings tabs have a deliberate on-screen order: never alphabetize or otherwise reorder it unless asked. The allowed, default and selectable identifier lists follow that order. Alphabetize only their code (instance variables, `match` or `if` branches and methods), including inside `define_class!`.

## Windows and sheets

- A top-level window is managed by an `NSWindowController` subclass, which is also its window and toolbar delegate. The contents of a tab, pane or sheet are an `NSViewController` subclass.
- A window holds its delegate and window controller weakly, so something else must keep the controller alive (`AppDelegate` does). Call `setReleasedWhenClosed(false)` on a window that is shown again after closing.
- AppKit has no sheet class: a sheet is an `NSWindow` or `NSPanel` attached to another window. While one is up, it is the key window and its parent stays the main window.
- Open a sheet according to what presents it, and close it the matching way:
  - from a window controller, make the window with `NSWindow::windowWithContentViewController`, show it with `beginSheet` and close it with `endSheet` (the sheet's own buttons call `endSheet` on its `sheetParent`);
  - from a view controller, show it with `presentViewControllerAsSheet` and close it with `dismissViewController` on the presenter (the sheet's own buttons reach it through `presentingViewController`).
- Follow Apple's [Human Interface Guidelines for sheets](https://developer.apple.com/design/human-interface-guidelines/sheets):
  - show one sheet at a time by letting them queue: call `beginSheet` even while another is up, never skip a sheet by checking `attachedSheet`, and AppKit presents each after the ones before it close (`endSheet` also removes a queued one);
  - when one sheet leads to another, close the first before showing the second;
  - let people use other windows while a sheet is up: attach it to its window, and keep app-modal `runModal` for when there is no window;
  - bring the parent window to the front when opening a sheet (`showWindow` before a menu command opens one);
  - use a panel instead of a sheet when people need to give input repeatedly and watch the results.
- Information sheets use a large symbol and extra-large buttons; progress sheets use an icon beside the bar and regular buttons.
- A sheet that only shows information, such as What's New, is dismissed with a `"Done"` button, never `"OK"`.
- A sheet's closing buttons sit at the bottom right, Cancel left of the default; others, such as Copy, at the bottom left.
- `ErrorAlert` and removal confirmations are alerts, not sheets of content, and may show over an open sheet.
- A menu item without a target sends its action along the responder chain (first responder and its superviews, window, window controller, window delegate, `NSApplication`, `AppDelegate`). Set a target and action on toolbar items and controls.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
