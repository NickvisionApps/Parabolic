# parabolic-windows guide

These rules add to the [root guide](../../AGENTS.md).

WinUI 3 through `windows-reactor`. The build is self-contained: the Windows App Runtime is staged next to the executable and does not need to be installed.

- `src/views/`: `MainView` (title bar, navigation, Help menu, update check spinner, error and About dialogs, window placement and theme), `HomePage` and `SettingsPage`.
- Each view is a `Component` with its own `...Message` enum, handled in `update` and built in `view`.
- Slow work runs through `context.spawn_background`, returning a message. `MainView` checks app, Deno and yt-dlp updates this way, on startup when automatic checks are enabled and from the Help menu.
- Errors are shown through `Dialog::Error`.
- A component's file declares its `...Message` enum first, then the other types it needs, then the component struct. This order replaces the alphabetical type order.
- Message variants are named for the event that happened (`DialogClosed`, `NavigationPaneBackRequested`, `WindowPlacementChanged`) and, with their `match` arms, are alphabetized.
- A background task maps its `Result` straight to a message: the success variant carries the value and the error variant carries `error.to_string()`.
- Build the whole element tree inline in `view`, as builder chains, without helper functions for parts of it.
- Use `context.message(...)` for events without a value and `context.callback(...)` for events with one.
- `view` falls back with `unwrap_or_default()` when reading options; errors are reported from `create` and `update`.
- Menu item keys and navigation tags are lowercase strings (`"about"`, `"settings"`); separators are `"separator-1"`, `"separator-2"`.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under about 200 lines.
