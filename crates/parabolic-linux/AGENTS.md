# parabolic-linux guide

These rules add to the [root guide](../../AGENTS.md).

GTK 4 and libadwaita through `gtk4` and `libadwaita` (imported as `gtk` and `adw`), targeting GNOME 50 (GTK 4.22, libadwaita 1.9). The interface is Rust only, with no Blueprint or `.ui` files, because `build.rs` extracts translations from `.rs` files.

## Module map

- `src/application.rs`: `PrbApplication`, the app-wide actions and accelerators.
- `src/controls/error.rs`: `PrbErrorDialog`, which shows every error and handles Report a Bug.
- `src/controls/icon.rs`: `PrbIconRow`, a row that picks a symbolic icon from a searchable popover.
- `src/controls/loading.rs`: `PrbLoadingDialog`, a spinner, or a progress bar once `set_fraction` is called. Only `connect_cancel` adds a Cancel button and lets Esc cancel. A caller presents it, awaits `gio::spawn_blocking` and then calls `force_close`.
- `src/controls/markdown.rs`: `PrbMarkdownDialog`, for release notes, with one header bar action. A `cancellable` one also has Cancel, focused, and no default widget. Its labels hold no links, only the `set_link` `gtk::LinkButton`: GTK 4.22 crashes when a dialog with a link in a label closes while a screen reader reads it. `choose` presents it and returns a task to await, as `future_not_send` rejects an `async fn` that holds widgets. `appstream` keeps only the tags `adw::AboutDialog` accepts.
- `src/helpers/traits.rs`: extension traits, named `Prb<Widget>Ext` because libadwaita has its own `ComboRowExt`.
- `src/views/keyring.rs`: `PrbKeyringDialog`, the credential list, with `PrbCredentialPage` beside it to add or edit one.
- `src/views/main.rs`: `PrbMainWindow`, the window, main menu, Keyboard Shortcuts (add each new app shortcut), About, update flow and tours. Only an update check from the menu shows a spinner, "No Update Available" or an error.
- `src/views/preferences.rs`: `PrbPreferencesDialog`, one `adw::PreferencesPage` per tab in `preferences/<tab>.rs`, which also holds dialogs only that tab opens. Enum combo rows use `set_variants()` and `selected_variant()`. One with a long subtitle calls `unellipsize()` before its model is set, or its value is cut off. Set no content width or height: libadwaita's defaults size it.

## Widgets and subclassing

- Use libadwaita's control, else GTK's, and write a custom one only when neither exists.
- Never reach into a widget's internals, such as its child tree, private page tags or template layout. When the public API cannot do something, ask with the ask question tool before working around it.
- Use libadwaita's [style classes](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/style-classes.html) before adding widgets, text or CSS. A prerelease window has the `devel` class, never a "Preview" subtitle, and About shows the `-devel` icon.
- Prefix every subclass's Rust types and `NAME` with `Prb`; file and module names have no prefix.
- A subclass lives in one file: `glib::wrapper!` and an inline `pub mod imp` with its struct, `ObjectSubclass` and overrides. `imp` imports what it uses itself, as `wildcard_imports` rejects `use super::*;`, and names the wrapper `super::Prb…` where the `imp` struct shares its name.
- Windows subclass `adw::ApplicationWindow`, never `gtk::ApplicationWindow`.
- Define window actions in `class_init` with `install_action`.
- Run slow core calls in `gio::spawn_blocking`, awaited from `glib::spawn_future_local`.
- A signal or action closure only calls a method, even a one-line one, unless it is already a single call or a method would not use `self` (`unused_self`). Name a command's method after what it does, matching the action (`add_argument`), and a change or finished step's `on_` and the event (`on_closed`). Write a `glib::spawn_future_local` block's code inside it, never in an async method.
- Inline a private method with one caller, even one taking `self`, unless it is the method a signal, action or finished step calls or it is a step of a parser.

For API use and structure, look at Rust GNOME Circle apps such as [Fragments](https://gitlab.gnome.org/World/Fragments) and [Shortwave](https://gitlab.gnome.org/World/Shortwave), checked against the versions in `Cargo.toml`.

## GNOME Human Interface Guidelines

Follow the [HIG](https://developer.gnome.org/hig/).

- Explanations, check box, radio button and text field labels and dialog bodies use sentence capitalization.
- An ellipsis goes on a label only when the action needs more input, so not on Preferences or About.
- The main menu is a primary menu at the end of the header bar, in sections. Its last section is only the standard items (Preferences, Keyboard Shortcuts, Help, About). Never reorder items unless asked.
- Developer tools have their own menu button, prerelease only, left of the main menu (items alphabetical).
- Header bar buttons are flat icons with a tooltip and no destructive style, Remove (`user-trash-symbolic`) included.
- A new item drafted beside its list has Cancel and Add in the content header bar; the sidebar is insensitive and Esc cancels.
- An empty search or selection shows a status page (`compact` in a sidebar or popover).
- Report finished work with an `adw::Toast` of one short line, as long text is cut off ("No Update Available", "{0} was updated to {1}").
- Offer undo or a confirmation for a destructive action.
- Settings and short static lists are `adw::PreferencesGroup` rows with at most two controls each; large or changing data uses a list view.
- Windows work down to 360 × 200.
- A dialog that previews an action is an action dialog: Cancel first in the header bar, a specific verb at the end, no window buttons. Messages and confirmations are `adw::AlertDialog`.
- Return never starts an irreversible, destructive or inconvenient action, including a download that replaces a file: set no default widget and focus Cancel. Esc cancels.
- A view has at most one suggested or destructive button.
- Use `pill` only for a primary text button in open space.
- Outside header bars a button has an icon or a label, not both. Buttons side by side are the same width, and a window uses at most two widths.
- Make a button insensitive rather than showing an error after a click.
- Validate only an entered value that is wrong, such as a taken name, as it is typed, in the entry row's title ("Name (Already Exists)") with the `error` class. A required row's title ends with "(Required)" and calls `mark_required`; a missing value gets no message.
- An entry row's title is its only placeholder.
- Open a dialog only for a user action, except the launch tours and the automatic update prompt.

## Icons

- Bundle only the icons the code uses, adding and removing each with its use. The app's own icons are always bundled.
- Use a symbolic Adwaita icon. An AppImage borrows the host's theme, which may lack it, so bundle any suitable icon GTK does not ship: from [adwaita-icon-theme](https://gitlab.gnome.org/GNOME/adwaita-icon-theme), else the [Icon Development Kit](https://gitlab.gnome.org/Teams/Design/icon-development-kit), into `resources/linux/icons/`, listed alphabetically in the gresource XML.

## Verification

After a major change (code, dependencies, resources or packaging), on Linux, say when either could not be run:

- The Flatpak build: `flatpak-builder --user --install-deps-from=flathub --force-clean target/flatpak resources/linux/org.nickvision.tubeconverter.json`. It is offline, so after `Cargo.lock` changes first regenerate `cargo-sources.json` with `flatpak-cargo-generator.py` from [flatpak-builder-tools](https://github.com/flatpak/flatpak-builder-tools).
- The AppImage builds and starts: run the `AppDir` and `AppImage` steps of `linux.yml` on Ubuntu 26.04 (in a container elsewhere).

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
