# parabolic-macos guide

These rules add to the [root guide](../../AGENTS.md).

AppKit through `objc2` 0.6, `objc2-foundation`, `objc2-app-kit`, `block2` 0.6 and `dispatch2` 0.3.

Match what the other front ends show and do, but in this platform's own style, which may differ. When it is unclear whether a difference is platform style or a mistake, or whether a change here should be made on them too, ask with the ask question tool before changing anything: information and progress sheets here keep a symbol, while Windows dialogs use a plain title.

Choose what the platform provides (AppKit, Foundation and the other macOS frameworks) first. Use another crate or your own code only when the platform has nothing for the job or the alternative is a real improvement, and say what the improvement is.

## Module map

- `src/delegate.rs`: `AppDelegate` builds the menu, applies the language and theme, owns the window controllers and runs the launch flow (legal disclaimer, What's New, update check). Developer menu items (prerelease only) are alphabetical. The app stays running when its last window closes. `new` loads the language first; build nothing translated before it.
- `src/views/main.rs`: `MainWindowController`, the main window, its toolbar, the update flow and the main window's sheets. Only an update check the user asked for reports progress, "no update" or an error.
- `src/views/settings.rs`: `SettingsDialogController`, one toolbar tab per options group. Each tab is an `NSViewController` subclass in `src/views/settings/<group>.rs`, and a sheet only that tab opens is a private class there.
- `src/controls/settings.rs`: `SettingsDialogControllerRow` and `settings_view`, which lay out every tab. `settings_view` stays a function rather than an `…Ext` method: it is a control with its own row type, not an addition to `NSView`.
- `src/controls/number.rs`: `NumberControl`, a field with a stepper for a number in a range.
- `src/controls/loading.rs`: `LoadingViewController`, the progress sheet, indeterminate until `set_value`. Work that needs it runs through `run_blocking`.
- `src/controls/icon.rs`: `IconPicker`, a button that picks an SF Symbol from a searchable popover and sends `iconSelected:` up the responder chain.
- `src/views/keyring.rs`: `KeyringViewController`, the credential list sheet, with `CredentialViewController` (`src/views/keyring/credential.rs`) as its detail pane.
- `src/controls/markdown.rs`: `MarkdownViewController`, the sheet for Markdown. Only its titled button ends the sheet with `NSModalResponseOK`; `set_action` replaces that closing with an action.
- `src/helpers/traits.rs`: `…Ext` traits for toolkit types (`DispatchQueueExt` runs background work): `NSButtonExt` builds a checkbox in a given state, `NSControlExt` sets a control's target and action, `NSMenuExt` adds a submenu, `NSPopUpButtonExt` builds a pop-up listing an enum's `VARIANTS` and reads the selected one. Constraints are not wrapped in one: write a fixed width as its `widthAnchor()` chain at each view. This is an exception to the root rule on shared control setup.
- `src/controls/error.rs`: `ErrorAlert`, which reports every error. `run` takes the window to attach to and returns at once; with `None` it is app-modal. In `loadView` and what it calls, fall back to the main window: the view is in no window yet.

## Classes

- Declare classes with `define_class!`. Instance variables are a struct named `Ivars` in the same file (`<Class>Ivars` for a private class sharing a module). A class without any has no `Ivars` and calls `set_ivars(())`.
- Inside `define_class!`, declare the protocol impls first (`NSObjectProtocol`, then delegates), then an `impl` with the class's action methods. Rust methods go in a separate `impl` after the macro.
- Name a Rust method after its selector in snake_case. A command's selector says what it does (`showAbout:` is `show_about`); any other names the event, and its method adds `on_` (`themeChanged:` is `on_theme_changed`).
- Each selector is handled in its own action method, even if it is short or used once, an exception to the root rule on single-use helpers. An action that covers several jobs, such as a segmented control's buttons, only picks one, each in its own method (`add_argument`). Code that finishes work a method started stays inline in its completion block or main-queue closure, never in a method of its own.
- A constructor takes `mtm: MainThreadMarker` and returns `Retained<Self>`.
- Views created on demand are `OnceCell<Retained<...>>` instance variables filled with `get_or_init`.
- Keep each `unsafe` block around a single call.
- Pass `self.mtm()` inline; store it only for a moved closure that cannot use `self`.
- Use `ns_string!` for literals (identifiers, key equivalents, symbol names) and `NSString::from_str(&translation::_g(...))` for translated text.
- `cargo fmt` does not format inside `define_class!`. After changing code in one, and before Clippy, format it with rustfmt through a temporary file, using a script kept outside the repository:
  - for each `define_class!(` block, put everything between the macro's parentheses inside `mod m {` and `}`, run `rustfmt --edition 2024` on that, then put the result back without the wrapper;
  - rustfmt silently leaves code it cannot fit, usually because of a long string, so swap strings over 60 characters for 60-character placeholders first and restore them afterwards;
  - check that only whitespace, commas, braces and semicolons changed, run `cargo fmt --all`, then recheck every `define_class!` block in the crate: no unindented code, and nothing over 100 characters except a string.

## Menus, toolbars and settings

- Build menus item by item in `applicationWillFinishLaunching:`, with the standard AppKit selectors where one exists.
- App features such as Keyring go in the Tools menu, between View and Window, not in the app menu.
- A menu item without a target sends its action along the responder chain up to `AppDelegate`. Set a target and action on toolbar items and controls.
- Toolbar images are SF Symbols with an accessibility description. Form labels end with a colon, and setting subtitles with a period.
- Toolbar items and settings tabs have a deliberate on-screen order: never reorder it unless asked. The allowed, default and selectable identifier lists follow it; alphabetize only their code.
- A tab reads its options in `loadView`; if that fails it shows an error and passes `settings_view` no rows.
- Save a change with `configure`, so load and save errors are handled once.
- A setting that depends on a checkbox is disabled while it is off and sits with it: on the same row when there is one, else in indented rows below it (`SettingsDialogControllerRow::new_indented` for a checkbox).
- A tab with more than one text field of its own tells them apart by identifier.
- Window frame and toolbar layout are saved by AppKit autosave names, not by `window::Options`.

## Windows and sheets

- A top-level window is managed by an `NSWindowController` subclass, which is also its window and toolbar delegate. The contents of a tab, pane or sheet are an `NSViewController` subclass.
- A window holds its delegate and window controller weakly, so something else must keep the controller alive. Call `setReleasedWhenClosed(false)` on a window that is shown again after closing.
- A sheet is an `NSWindow` attached to another window. While one is up, it is the key window and its parent stays the main window.
- Open a sheet according to what presents it, and close it the matching way:
  - from a window controller: `NSWindow::windowWithContentViewController`, `beginSheet` and `endSheet` (the sheet's own buttons call `endSheet` on its `sheetParent`);
  - from a view controller: `presentViewControllerAsSheet` and `dismissViewController` on the presenter (the sheet's buttons reach it through `presentingViewController`).
- Follow Apple's [Human Interface Guidelines for sheets](https://developer.apple.com/design/human-interface-guidelines/sheets):
  - let sheets queue: call `beginSheet` even while another is up and never skip one by checking `attachedSheet`;
  - when one sheet leads to another, close the first before showing the second;
  - attach a sheet to its window so others stay usable, and use `runModal` only when there is no window;
  - bring the parent window forward when a menu command opens a sheet;
  - use a panel instead when people need to give input repeatedly and watch the results.
- Information sheets use a large symbol and extra-large buttons; progress sheets use an icon beside the bar and regular buttons.
- A sheet that only shows information is dismissed with `"Done"`, never `"OK"`.
- A sheet field's placeholder is an example of its format, else "Required" or "Optional". A required one also calls `setAccessibilityRequired`. A missing value gets no message: disable the default button until the required fields hold more than spaces. A wrong value, such as a name already taken, shows a message with a period as it is typed, disabling that button. The Arguments and Keyring sheets save as they change: Done stays enabled for a blank draft, which it discards, and the Add segment is disabled while a draft is open.
- A list-and-detail sheet looks like the Arguments sheet: a heading and description without a symbol, the list, the form in an `NSBox`, disabled while nothing is selected, and one row of buttons.
- A sheet's closing buttons sit at the bottom right, Cancel left of the default; others, such as Copy, at the bottom left.
- A removal confirmation is an `NSAlert` sheet on the window or sheet holding the item: the action button first (with `hasDestructiveAction`), then Cancel, neither the default. Alerts may show over an open sheet.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
