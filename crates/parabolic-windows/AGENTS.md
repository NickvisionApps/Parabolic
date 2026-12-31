# parabolic-windows guide

These rules add to the [root guide](../../AGENTS.md).

WinUI 3 through `windows-reactor` and `windows-pickers` 0.101. `parabolic-app` has `windows-reactor-setup` as a build dependency: keep it on the same version as `windows-reactor`. The build is self-contained: the Windows App Runtime is staged next to the executable and does not need to be installed.

Match what the other front ends show and do, but in this platform's own style, which may differ. When it is unclear whether a difference is platform style or a mistake, or whether a change here should be made on them too, ask with the ask question tool before changing anything: dialogs here use the plain `ContentDialog` title, while Linux and macOS dialogs keep an icon. Credentials are saved from a dialog here, and as each field changes on Linux and macOS.

Choose what the platform provides (WinUI, `windows-reactor` and the Windows APIs) first. Use another crate or your own code only when the platform has nothing for the job or the alternative is a real improvement, and say what the improvement is.

## Module map

- `src/views/main.rs`: `MainView`, the window, title bar, navigation, menus (Developer menu for prerelease versions only, items alphabetical), dialogs, info bar, update flow and tours. The legal disclaimer is attached to the `NavigationView`, apart from the other dialogs, so they cannot replace it. Only an update check from the Help menu shows a spinner, "No Update Available" or an error.
- `src/views/home.rs`: `HomePage`.
- `src/views/settings.rs`: `SettingsPage`, an inner `NavigationView` with one component per options group in `src/views/settings/<group>.rs`. A dialog only one group opens is private to that module.
- `src/helpers/traits.rs`: extension traits on `windows-reactor` types.
- `src/controls/settings.rs`: `SettingsLayout` (a page's title and scrolling column of cards), `SettingsCard` and `SettingsExpander`, adapted from [reactor-settings-controls](https://github.com/luojunyuan/reactor-settings-controls).
- `src/controls/loading.rs`: `LoadingDialog`, a spinner, or a progress bar once `progress` is above 0.
- `src/views/keyring.rs`: `KeyringPage`, a card per credential, added and edited in a dialog.
- `src/controls/status.rs`: `StatusPage`, a centered icon, title, subtitle and content of any width, for empty states.
- `src/controls/icon.rs`: `IconPicker`, a button that picks one of the glyphs in `resources/windows/glyphs.txt` (a code and a name per line) from a searchable flyout.
- `src/controls/error.rs`: `ErrorDialog`, which shows every error.
- `src/controls/markdown.rs`: `MarkdownLabel`, Markdown as native text, and `MarkdownDialog`, which scrolls it under the title and description.

## Components

- Each view is a `Component` with its own `...Message` enum, handled in `update` and built in `view`.
- `update` only matches the message and calls its method, passing its values, and `context` only if needed. Name the method for a command (a `...Requested` or `...Cleared` variant from a button) after what it does (`add_argument` for `AddRequested`), and any other `on_` and the variant (`on_dialog_closed` for `DialogClosed`). A message that covers several actions, such as a menu's `...ItemClicked` key or the dialog that `DialogClosed` closed, is matched in `update` itself, each arm calling its own method (`open_issues`). An arm that is already a single step, such as opening a dialog, stays inline. Each handler gets its own method, even if it is one line, an exception to the root rule on single-use helpers. An arm with nothing to do stays `{}`.
- A new control in `src/controls/` is a struct with private fields, `new()` returning `Self::default()`, a chained setter per property, `view()` building the element and a `From` impl that calls `view()`, never a free function that returns an element.
- `windows-reactor` elements are builder-chain declarations, not objects set up step by step, so the root rule putting shared control setup in an extension trait does not apply to repeated properties, such as an icon button's glyph, name and tooltip: write them at each element. A trait is for logic, such as `ComboBoxExt` listing an enum's `VARIANTS`.
- Build the whole element tree inline in `view`, without helper functions or local variables for parts of it. A one-off piece of a view is not a control unless generic.
- rustfmt silently leaves a view block unformatted when a string is too long for its line, and `cargo fmt --check` still passes. After changing views, and before Clippy, format them through a script kept outside the repository:
  - for each `.rs` file, swap strings over 60 characters for 60-character placeholders, run `rustfmt --edition 2024` on the result and restore them (shorter placeholders join calls that the real strings keep wrapped);
  - after changing a block too deep for that, such as `MainView`'s legal disclaimer, copy back only that block, formatted with 50-character placeholders, or only `view`, formatted with `max_width=140` and other widths at their 100 values (the `KeyringPage` dialog);
  - run `cargo fmt --all`, then check that only whitespace, commas, braces and semicolons changed and that lines over 100 characters are only such strings and blocks.
- Use `context.message(...)` for events without a value and `context.callback(...)` for events with one.
- Name message variants for the event that happened (`DialogClosed`, `WindowPlacementChanged`).
- The root guide's Layout rules apply to every view enum, `...Message`, `...Dialog` and the rest: alphabetize the variants and the matching `match` arms, and put a new one in its place, not at the end.
- Run slow work with `context.spawn_background`, or for a non-`Send` message a thread ending in `context.completion().complete_with`. Map its `Result` straight to a message: the value, or `error.to_string()`.
- A setting view reads its options group in `view`, falling back with `unwrap_or_default()`, and reports load errors from `create` and `update`. Each setting's method calls `configure`, which returns load and save errors together, and `on_dialog_closed` only clears the error, so a dialog for a load that keeps failing can be closed.
- Menu item keys and navigation tags are lowercase strings (`"about"`); separators are `"separator-1"`, `"separator-2"`.

## Dialogs and buttons

- WinUI throws if a second `ContentDialog` is opened while one is open in a window. `windows-reactor` 0.101 queues the dialogs set with `content_dialog`, so two may be in the element tree; never call `ShowAsync` yourself.
- A footer button that leads to another screen sets a new `MainViewDialog` variant, and the dialog reopens. A found update waits for any open dialog.
- A removal confirmation has the action as the primary button, Cancel as the close button and the close button as the default.
- Each text field in a dialog has a placeholder: an example of its format, else "Enter a …". A required field's header ends with ` *`. A missing value gets no message: disable the primary button until the required fields hold more than spaces. Check a filled-in value, such as a name already taken, when the button is clicked: the dialog stays open with a message, ending in a period, until the value changes. `windows-reactor` 0.101 cannot cancel a close: keep the dialog declared open and it shows again.
- Give scrolled dialog content a 16 px right margin so the scroll bar does not cover it.
- A button shows a 16 px `FontIcon` glyph with a translated tooltip and the same `automation_name`, not text, unless a text button is asked for. `ContentDialog` buttons use text.

## Pages

- A page of the user's own items, such as `KeyringPage`, is a title, a search box, an Add button and a `SettingsCard` per item with an icon, its dates, then Edit and Remove (`E738`, never a trash can), not a list beside a form. Items are added and edited in a `ContentDialog`, which a failed add reopens. The page fills the width, left-aligned, unlike settings pages.
- A page's Add button is accent, with a plus glyph, "Add" and an "Add …" tooltip.
- A page with nothing to list, or no search match, shows a `StatusPage`, with that Add button when nothing was added yet.
- A password box keeps its built-in reveal button, which WinUI shows only as a password is typed into an empty box. One that starts filled in, as when editing, has an eye button instead.
- A button for a field sits to its right, 32 px like the field.

## Settings layout

Follow Microsoft's [forms](https://learn.microsoft.com/windows/apps/design/controls/forms), [app settings](https://learn.microsoft.com/windows/apps/design/app-settings/guidelines-for-app-settings) and [toggle switch](https://learn.microsoft.com/windows/apps/design/controls/toggles) guidance, not the macOS layout.

- A card's on/off switch is `toggle(is_on, callback)`, which names it after the header and disables it with the card.
- Each setting is a `SettingsCard` with its label as the header; controls in dialogs use their own `header`. Titles have no trailing colon, and subtitles end with a period.
- A switch with dependent settings is a `SettingsExpander` that is open while it is on.
- Disable a setting that does not apply, rather than hiding it.
- An editable list is a `SettingsExpander` with an Add button in its header and Edit and Remove buttons on each item. Adding and editing share a `ContentDialog` with Cancel and an Add or Save button.
- Keep the default On and Off toggle labels, translated.
- Cards sit 4 px apart, centered with their title at up to 1000 px. Pass `content_alignment` the value `MainView` derives from the window width, so cards stack in a narrow window.
- The inner navigation items have a deliberate on-screen order: never reorder them unless asked.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
