# parabolic-windows guide

These rules add to the [root guide](../../AGENTS.md).

WinUI 3 through `windows-reactor`. The build is self-contained: the Windows App Runtime is staged next to the executable and does not need to be installed.

- Match what the other front ends show and do, but in this platform's own style, which may differ. When it is unclear whether a difference is platform style or a mistake, or whether a change here should be made on them too, ask with the ask question tool before changing anything: dialogs here use the plain `ContentDialog` title without an icon, while Linux and macOS dialogs keep one.
- `src/views/`: `main.rs` has `MainView` (title bar, navigation, Help menu, Developer menu for prerelease versions with alphabetical items, update check spinner, update and download dialogs and info bar for being up to date and for finished dependency updates, error, changelog, About, loading and debugging information dialogs (the debugging report is built with `context.spawn_background` behind a `LoadingDialog`), window placement and theme; the startup legal disclaimer is attached to the `NavigationView`, apart from the other dialogs, so they cannot replace it; What's New also opens at launch, queued with it, until this version's `Changelog` tour is completed by closing it), `home.rs` has `HomePage` and `settings.rs` has `SettingsPage`.
- `src/views/settings.rs`: `SettingsPage`, an inner left `NavigationView` with one component per options group in `src/views/settings/<group>.rs`. A dialog only one group opens is a private component in that module (`ArgumentsView` in `postprocessing.rs`). Each group view passes its page title and settings cards to `SettingsLayout`.
- `src/controls/settings.rs`: `SettingsLayout` (a settings page's title and scrolling column of cards), and `SettingsCard` and `SettingsExpander`, adapted from [reactor-settings-controls](https://github.com/luojunyuan/reactor-settings-controls).
- `src/controls/loading.rs`: `loading::LoadingDialog`, a dialog with the native `ContentDialog` title over an optional description and a spinner. `progress` above 0 shows a `ProgressBar` instead and `cancellable` adds Cancel.
- `src/controls/error.rs`: `error::ErrorDialog`, used to show errors.
- `src/controls/markdown.rs`: `markdown::MarkdownLabel`, which shows Markdown (headings, paragraphs, lists, bold, italic and links) as native text, such as the changelog, and `markdown::MarkdownDialog`, the native title and an optional description pinned above scrolled Markdown, used for What's New, available updates and debugging information. Give other scrolled content a 16 px right margin so the scroll bar does not cover it.
- Always implement a new `windows-reactor` control in `src/controls/` this way, as `SettingsCard`, `MarkdownLabel` and `ErrorDialog` do, never as a free function that returns an element: a struct with private fields, `new()` returning `Self::default()`, a chained setter per property, `view()` building the element and a `From` impl that calls `view()`.
- The inner navigation items have a deliberate on-screen order: never reorder them unless asked.
- Setting titles have no trailing colon, and subtitles end with a period.
- A setting view reads its options group in `view`, and `update` chains the load and the save so both errors are handled once. `DialogClosed` only clears the error, so a dialog for a load that keeps failing can be closed.
- Each view is a `Component` with its own `...Message` enum, handled in `update` and built in `view`.
- Slow work runs through `context.spawn_background`, returning a message. `MainView` calls `app::check_for_updates` this way, on startup when automatic checks are enabled and from the Help menu. Only a check from the Help menu shows the spinner, the up-to-date info bar or an error. A Parabolic update starts the installer and closes the window.
- WinUI throws if a second `ContentDialog` is opened while one is open in a window. `windows-reactor` 0.101 queues the dialogs set with `content_dialog`, so two may be open in the element tree; never call `ShowAsync` yourself. A footer button that leads to another screen sets a new `Dialog` variant, and the dialog reopens. A found update waits for any open dialog.
- Errors are shown through `error::ErrorDialog`.
- A button shows a `FontIcon` glyph at 16 px with a translated tooltip and the same `automation_name`, not text, unless a text button is asked for. `ContentDialog` buttons use text.
- Message variants are named for the event that happened (`DialogClosed`, `NavigationPaneBackRequested`, `WindowPlacementChanged`) and, with their `match` arms, are alphabetized.
- A background task maps its `Result` straight to a message: the success variant carries the value and the error variant carries `error.to_string()`.
- Build the whole element tree inline in `view`, as builder chains, without helper functions or local variables for parts of it. Reusable controls in `src/controls/` are the exception.
- Use `context.message(...)` for events without a value and `context.callback(...)` for events with one.
- `view` falls back with `unwrap_or_default()` when reading options; errors are reported from `create` and `update`.
- Menu item keys and navigation tags are lowercase strings (`"about"`, `"settings"`); separators are `"separator-1"`, `"separator-2"`.

## Settings layout guidelines

Settings pages follow Microsoft's [forms](https://learn.microsoft.com/windows/apps/design/controls/forms), [app settings](https://learn.microsoft.com/windows/apps/design/app-settings/guidelines-for-app-settings) and [toggle switch](https://learn.microsoft.com/windows/apps/design/controls/toggles) guidance, not the macOS layout.

- A setting's label is its card's header. Controls in dialogs use their own `header`.
- Settings cards sit 4 px apart, as in Windows Settings. Page titles use the title text size (28 px, semibold).
- Disable a setting that does not apply, rather than hiding it.
- An editable list is a `SettingsExpander` with an Add button in its header and Edit and Remove buttons on each item. Adding and editing share a `ContentDialog` with Cancel and an Add or Save button.
- A removal confirmation is a `ContentDialog` with the action as the primary button, Cancel as the close button and the close button as the default.
- Keep the default On and Off toggle labels, translated.
- Each setting is a `SettingsCard`, and a switch with dependent settings is a `SettingsExpander` that is open while it is on. The title and cards are centered at up to 1000 px.
- Pass `content_alignment` the value `MainView` derives from the window width, so cards stack in a narrow window.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
