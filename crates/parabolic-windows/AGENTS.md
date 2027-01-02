# parabolic-windows guide

These rules add to the [root guide](../../AGENTS.md).

WinUI 3 through `windows-reactor` and `windows-pickers`. Keep `parabolic-app`'s `windows-reactor-setup` build dependency on the `windows-reactor` version. The build is self-contained, with the Windows App Runtime staged next to the executable.

## Module map

- `src/controls/error.rs`: `ErrorDialog`, which shows every error and handles Report a Bug. Attach it with `.error_dialog(…)`.
- `src/controls/icon.rs`: `IconPicker`, a button that picks a glyph from `resources/windows/glyphs.txt` (a code and name per line) in a searchable flyout.
- `src/controls/loading.rs`: `LoadingDialog`, a spinner, or a progress bar once `progress` is above 0.
- `src/controls/markdown.rs`: `MarkdownLabel`, Markdown as native text, and `MarkdownDialog`, which scrolls it under a title and description.
- `src/controls/settings.rs`: `SettingsLayout`, `SettingsCard` and `SettingsExpander`, adapted from [reactor-settings-controls](https://github.com/luojunyuan/reactor-settings-controls).
- `src/controls/status.rs`: `StatusPage`, a centered icon, title, subtitle and content for empty states.
- `src/helpers/traits.rs`: extension traits on `windows-reactor` types.
- `src/views/home.rs`: `HomePage`.
- `src/views/keyring.rs`: `KeyringPage`, a card per credential, added and edited in a dialog.
- `src/views/main.rs`: `MainView`, the window, title bar, navigation, menus (Developer for prerelease only, items alphabetical), dialogs, info bar, update flow and tours. The legal disclaimer is attached to the `NavigationView` so other dialogs cannot replace it. Only an update check from Help shows a spinner, "No Update Available" or an error.
- `src/views/settings.rs`: `SettingsPage`, an inner `NavigationView` with a component per options group in `settings/<group>.rs` (the translation group is `language.rs`, as `translation` is the core module), which holds its own dialogs.

## Components

- Each view is a `Component` with a `...Message` enum, handled in `update` and built in `view`.
- `update` only matches and calls a method per message, passing its values and `context` if needed, even for one line. Name a command's method after what it does (`add_argument` for `AddRequested`), else `on_` and the variant (`on_dialog_closed`). A message covering several actions, such as a menu key, is matched in `update`, each arm calling its own method. A single-step arm stays inline, as does work that does not use `self` (`unused_self`), and an empty one stays `{}`.
- Inline a private method with one caller, even one taking `self`, unless `update` calls it to handle a message or it is a step of a parser.
- A control in `src/controls/` is a struct with private fields, `new()` returning `Self::default()`, a chained setter per property, `view()` and a `From` impl calling it, never a free function returning an element.
- Elements are builder chains, so the root rule on shared setup does not apply to repeated properties, such as an icon button's glyph, name and tooltip. A trait is for logic, such as `ComboBoxExt` listing `VARIANTS`.
- `view` draws the whole page as one nested chain, even when that repeats a piece. Only a page or component with its own state is drawn separately. Keep `let` for data, and for builders that change conditionally. A one-off piece is not a control unless generic.
- rustfmt silently skips a view block with an overlong string, and `--check` still passes. After changing views, and before Clippy, format them with a script kept outside the repository:
  - swap strings over 60 characters for 60-character placeholders, run `rustfmt --edition 2024` and restore them;
  - for a block still too deep, such as the legal disclaimer, copy back only that block formatted with 50-character placeholders, or only `view` formatted with `max_width=140` and other widths at 100-width values (`KeyringPage`);
  - run `cargo fmt --all`, then check only whitespace, commas, braces and semicolons changed.
- Use `context.message(...)` for events without a value and `context.callback(...)` for ones with.
- Name message variants for what happened (`DialogClosed`).
- Run slow work with `context.spawn_background`, or for a non-`Send` message a thread ending in `context.completion().complete_with`. Map its `Result` to a message: the value or `Report::from(&error)`.
- A setting view reads its options in `view` with `unwrap_or_default()` and reports load errors from `create` and `update`. Setting methods call `configure`; `on_dialog_closed` only clears the error, so a failing load's dialog can close.
- Menu item keys and navigation tags are lowercase (`"about"`); separators are `"separator-1"`.

## Dialogs and buttons

- WinUI throws if a second `ContentDialog` opens in a window. `windows-reactor` queues `content_dialog` dialogs, so never call `ShowAsync`.
- A footer button leading to another screen sets a new `MainViewDialog` variant, reopening the dialog. A found update and errors wait for open dialogs.
- A removal confirmation has the action as primary, and Cancel as the default close button.
- A dialog field's placeholder is an example, else "Enter a …". A required header ends with ` *` and disables the primary button until filled with more than spaces, with no message. Check a value such as a taken name on click: keep the dialog open with a message, ending in a period, until it changes. `windows-reactor` cannot cancel a close, so keep the dialog declared open and it shows again.
- Give scrolled dialog content a 16 px right margin for the scroll bar.
- Buttons are a 16 px `FontIcon` with a translated tooltip and matching `automation_name`, not text, unless asked. `ContentDialog` buttons use text.

## Pages

- A page of the user's items, such as `KeyringPage`, is a title, search box, Add button and a `SettingsCard` per item (icon, dates, Edit and Remove with `E738`, never a trash can). Items are added and edited in a `ContentDialog`, which a failed add reopens. It fills the width, left-aligned.
- A page's Add button is accent, with a plus glyph, "Add" and an "Add …" tooltip.
- An empty or unmatched page shows a `StatusPage`, with the Add button when nothing was added.
- A password box keeps WinUI's reveal button; one that starts filled in has an eye button instead.
- A field's button sits to its right, 32 px like the field.

## Settings layout

Follow Microsoft's [forms](https://learn.microsoft.com/windows/apps/design/controls/forms), [app settings](https://learn.microsoft.com/windows/apps/design/app-settings/guidelines-for-app-settings) and [toggle switch](https://learn.microsoft.com/windows/apps/design/controls/toggles) guidance, not the macOS layout.

- Each setting is a `SettingsCard` with its label as header; dialog controls use their own `header`. Titles have no colon, and subtitles end with a period.
- A card's `toggle` is disabled with it and named after its header. A `NumberBox` in a card sets its own name, and `is_enabled` when the card does.
- A switch with dependents is a `SettingsExpander`, open while on.
- Disable rather than hide a setting that does not apply.
- An editable list is a `SettingsExpander` with Add in its header and Edit and Remove per item, sharing a `ContentDialog` with Cancel and Add or Save.
- Keep the default On and Off labels, translated.
- Cards sit 4 px apart, centered with their title up to 1000 px. Pass `content_alignment` the value `MainView` derives from the window width, so cards stack when narrow.
- Never reorder the inner navigation items unless asked.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
