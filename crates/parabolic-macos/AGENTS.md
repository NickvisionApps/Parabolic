# parabolic-macos guide

These rules add to the [root guide](../../AGENTS.md).

AppKit through `objc2`, `objc2-foundation` and `objc2-app-kit`.

- `src/delegate.rs`: `AppDelegate` sets the menu, language and theme, and owns the window controllers, which are created on first use. The app stays running when its last window closes.
- `src/controls/menu.rs`: the main menu.
- `src/views/`: `MainWindowController` (window and toolbar) and `SettingsDialogController` (one toolbar tab per options group).
- `src/error.rs`: `show_error_alert`, used to report errors.
- Classes are declared with `define_class!`, and a class's instance variables are a struct named `Ivars` in the same file.
- Window frame and toolbar layout are saved by AppKit autosave names, not by `window::Options`.
- Inside `define_class!`, declare the protocol impls first (`NSObjectProtocol`, then delegates), then an `impl` with the class's own action methods. Rust methods go in a separate `impl` after the macro.
- A Rust method is named after its selector in snake_case (`themeChanged:` is `theme_changed`).
- rustfmt does not format the inside of `define_class!`, so format it by hand in rustfmt's style.
- A constructor takes `mtm: MainThreadMarker` and returns `Retained<Self>`. A class without instance variables has no `Ivars` and calls `set_ivars(())`.
- Views created on demand are `OnceCell<Retained<...>>` instance variables filled with `get_or_init`.
- Keep each `unsafe` block around a single call.
- Use `ns_string!` for literals (identifiers, key equivalents, symbol names) and `NSString::from_str(&translation::_g(...))` for translated text.
- Menus are built item by item in `set_main_menu`, using the standard AppKit selectors where one exists.
- Use `…` (not `...`) on menu items that need more input, SF Symbols with an accessibility description for toolbar images, and a trailing colon on form labels (`"Theme:"`).
- Settings tabs have one `<group>_tab_view_controller` method each. It reads its options group, shows an error alert and uses an empty `NSView` if that fails, and returns the view through `wrap_view`. Forms are `NSGridView` rows of label and control.
- In settings tabs, popup buttons and text fields are 250 points wide and grid rows are 10 points apart. `selectTab:` resizes the window to the tab's fitting height, keeping its top edge and width.
- Toolbar items and settings tabs have a deliberate on-screen order: never alphabetize or otherwise reorder it unless asked. The allowed, default and selectable identifier lists follow that order. Alphabetize only their code (instance variables, `match` or `if` branches and methods), including inside `define_class!`.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under about 200 lines.
