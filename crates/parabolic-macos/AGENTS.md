# parabolic-macos guide

These rules add to the [root guide](../../AGENTS.md).

AppKit through the `objc2` crates, `block2` and `dispatch2`.

## Module map

- `src/controls/error.rs`: `ErrorAlert`, which reports every error and handles Report a Bug. `run` returns at once, and is app-modal without a window. In `loadView` and what it calls, pass the main window: the view is in no window yet.
- `src/controls/icon.rs`: `IconPicker`, a button that picks an SF Symbol from a searchable popover and sends `iconSelected:` up the responder chain.
- `src/controls/loading.rs`: `LoadingViewController`, the progress sheet, indeterminate until `set_value`. Work that needs it runs through `run_blocking`.
- `src/controls/markdown.rs`: `MarkdownViewController`, the Markdown sheet. Only its titled button ends it with `NSModalResponseOK`; `set_action` replaces that with an action.
- `src/controls/number.rs`: `NumberControl`, a field with a stepper for a number in a range.
- `src/controls/settings.rs`: `SettingsDialogControllerRow` and `settings_view`, which lay out every tab. `settings_view` is a function, not an `…Ext` method, as it is a control with its own row type.
- `src/delegate.rs`: `AppDelegate` builds the menu, applies the language and theme, owns the window controllers and runs the launch flow. Developer items (prerelease only) are alphabetical. The app keeps running when its last window closes. `new` loads the language first; build nothing translated before it.
- `src/helpers/traits.rs`: `…Ext` traits for toolkit types. Constraints are an exception to the root rule on shared setup: write a fixed width as its `widthAnchor()` chain at each view.
- `src/views/keyring.rs`: `KeyringViewController`, the credential list sheet, with `CredentialViewController` as its detail pane.
- `src/views/main.rs`: `MainWindowController`, the main window, its toolbar, update flow and sheets. Only a requested update check reports progress, "no update" or an error.
- `src/views/settings.rs`: `SettingsDialogController`, one toolbar tab per options group, each an `NSViewController` in `settings/<group>.rs` (the translation group is `language.rs`, as `translation` is the core module) that holds its own sheets.

## Classes

- Declare classes with `define_class!`, with instance variables in a struct `Ivars` (`<Class>Ivars` for a private class sharing a module). A class without any calls `set_ivars(())`.
- Inside `define_class!`, declare protocol impls first (`NSObjectProtocol`, then delegates), then an `impl` of action methods. Rust methods go in an `impl` after the macro.
- Name a Rust method after its selector in snake_case. A command's selector says what it does (`showAbout:` is `show_about`); any other names the event, and its method adds `on_` (`themeChanged:` is `on_theme_changed`).
- Each selector is handled in its own method inside `define_class!`, with no second method behind it. It calls a Rust method only when that method has other callers. A `method_id` method cannot use `return` or `?`, so build its `Option` as one expression. One covering several jobs, such as a segmented control's, only picks one, each in its own method (`add_argument`). Completion blocks stay in the method that started the work.
- Inline a private method with one caller, even one taking `self`, unless it is a job such an action picks or a step of a parser.
- A constructor takes `mtm: MainThreadMarker` and returns `Retained<Self>`.
- A private class made in one place is allocated there, without a `new` (`single_call_fn`).
- Views created on demand are `OnceCell<Retained<...>>` instance variables.
- Keep each `unsafe` block around a single call.
- Pass `self.mtm()` inline; store it only for a moved closure that cannot use `self`.
- Use `ns_string!` for literals and `NSString::from_str(&translation::_g(...))` for translated text.
- `cargo fmt` skips `define_class!`. After changing one, and before Clippy, format it with a script kept outside the repository:
  - wrap each macro's contents in `mod m {}`, run `rustfmt --edition 2024` and unwrap;
  - rustfmt silently leaves code it cannot fit, so swap strings over 60 characters for 60-character placeholders and restore them;
  - check only whitespace, commas, braces and semicolons changed, run `cargo fmt --all`, then check every block is indented with nothing over 100 characters except strings.

## Menus, toolbars and settings

- Build menus item by item in `applicationWillFinishLaunching:`, with standard AppKit selectors where they exist.
- App features such as Keyring go in the Tools menu, between View and Window.
- A menu item without a target reaches `AppDelegate` through the responder chain. Set a target and action on toolbar items and controls.
- Toolbar images are SF Symbols with an accessibility description. Form labels end with a colon, and setting subtitles with a period.
- Never reorder toolbar items or settings tabs unless asked. Identifier lists follow the on-screen order.
- A tab reads its options in `loadView`; on failure it shows an error and passes `settings_view` no rows.
- Save a change with `configure`.
- A setting that depends on a checkbox is disabled while it is off, on the same row or in indented rows below (`new_indented`).
- A tab with several text fields tells them apart by identifier.
- AppKit autosave names save the window frame and toolbar layout, not `window::Options`.

## Windows and sheets

- A top-level window has an `NSWindowController` subclass as its window and toolbar delegate; a tab, pane or sheet's content is an `NSViewController` subclass.
- A window holds its delegate and controller weakly, so keep the controller alive. Call `setReleasedWhenClosed(false)` on a window shown again.
- From a window controller, open a sheet with `windowWithContentViewController` and `beginSheet`, closing it with `endSheet` on its `sheetParent`. From a view controller, use `presentViewControllerAsSheet` and `dismissViewController` on the `presentingViewController`.
- Follow Apple's [sheet guidelines](https://developer.apple.com/design/human-interface-guidelines/sheets):
  - attach a sheet to its window so others stay usable, and alerts may show over one;
  - let sheets queue: never skip one by checking `attachedSheet`;
  - close a sheet before showing the one it leads to;
  - use `runModal` only when there is no window;
  - bring the parent forward when a menu command opens a sheet;
  - use a panel for repeated input with visible results.
- Information sheets use a large symbol and extra-large buttons; progress sheets an icon beside the bar and regular buttons.
- An information-only sheet is dismissed with `"Done"`, never `"OK"`.
- A field's placeholder is an example, else "Required" or "Optional". A required one calls `setAccessibilityRequired`, and disables the default button until filled with more than spaces, with no message. A wrong value, such as a taken name, shows a message with a period as typed and disables that button.
- The Arguments and Keyring sheets save as they change: Done stays enabled for a blank draft, which it discards, and Add is disabled while a draft is open.
- A list-and-detail sheet follows Arguments: heading and description without a symbol, list, form in an `NSBox` disabled with no selection, and one button row.
- Closing buttons sit bottom right, Cancel left of the default; others bottom left.
- A removal confirmation is an `NSAlert` sheet on the holding window or sheet: the action first (with `hasDestructiveAction`), then Cancel, neither default.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
