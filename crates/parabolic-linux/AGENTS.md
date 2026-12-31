# parabolic-linux guide

These rules add to the [root guide](../../AGENTS.md).

GTK 4 and libadwaita through the `gtk4` and `libadwaita` crates (imported as `gtk` and `adw`, versions 0.11 and 0.9, with `isolang` 2.4), targeting GNOME 50 (GTK 4.22, libadwaita 1.9). The interface is written in Rust only: no Blueprint or `.ui` files (`build.rs` extracts translations from `.rs` files).

Match what the other front ends show and do, but in this platform's own style, which may differ. When it is unclear whether a difference is platform style or a mistake, or whether a change here should be made on them too, ask with the ask question tool before changing anything: dialogs here keep an icon, while Windows dialogs use a plain title.

Choose what the platform provides (GTK, libadwaita, GLib and `gio`) first. Use another crate or your own code only when the platform has nothing for the job or the alternative is a real improvement, and say what the improvement is.

## Module map

- `src/application.rs`: `PrbApplication`, the app-wide actions and accelerators.
- `src/views/main.rs`: `PrbMainWindow`, the window, main menu, Keyboard Shortcuts (add each new app shortcut to it), About, update flow and tours. Only an update check from the menu shows a spinner, "No Update Available" or an error.
- `src/views/preferences.rs`: `PrbPreferencesDialog`, one `adw::PreferencesPage` subclass per tab in `src/views/preferences/<tab>.rs`. A dialog only one tab opens lives in that module. A setting saves as it changes. An enum combo row uses `set_variants()` and `selected_variant()`. A combo row with a long subtitle calls `unellipsize()` before its model is set, or its selected value is cut off. Set no content width or height on the preferences dialog: libadwaita's defaults size it, as in most GNOME apps.
- `src/helpers/traits.rs`: extension traits for platform widgets, named `Prb<Widget>Ext` (`PrbComboRowExt`, since libadwaita has its own `ComboRowExt`).
- `src/controls/error.rs`: `PrbErrorDialog`, which shows every error.
- `src/controls/loading.rs`: `PrbLoadingDialog`, for waits that need a dialog: a spinner, or a progress bar once `set_fraction` is called. `connect_cancel` adds a Cancel button to the header bar, which Esc also triggers; without it there is no button and Esc does nothing. Work that needs it runs through `run_blocking`.
- `src/controls/icon.rs`: `PrbIconRow`, a row that picks a symbolic icon from a searchable popover.
- `src/views/keyring.rs`: `PrbKeyringDialog`, the credential list, with `PrbCredentialPage` (`src/views/keyring/credential.rs`) beside it to edit one or add a new one.
- `src/controls/markdown.rs`: `PrbMarkdownDialog`, Markdown with one action button in the header bar, for release notes. A `cancellable` one also has Cancel, which takes the focus, and no default widget; `set_link` adds a link below the text. Its labels hold no links, only that `gtk::LinkButton`: GTK 4.22 crashes when a dialog with a link in a label closes while a screen reader is reading it. `appstream` keeps only the tags `adw::AboutDialog` accepts.

## Widgets and subclassing

- For every control, use libadwaita's if it has one, else GTK's, and write a custom one only when neither does.
- Never reach into a toolkit widget's internals, such as by walking its child tree or relying on its private page tags or template layout. When the public API cannot do something, ask with the ask question tool before working around it.
- For appearance and state, use one of libadwaita's [style classes](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/style-classes.html) before adding widgets, text or CSS. A prerelease window has the `devel` class, never a "Preview" subtitle, and About shows the `-devel` app icon.
- Name every subclass with the `Prb` prefix, both its Rust types and its `NAME`. File and module names have no prefix.
- A subclass lives in one file: `glib::wrapper!` for `PrbFoo`, and an inline `pub mod imp` holding its own `PrbFoo` struct, its `ObjectSubclass` and the overridden methods, as GNOME Circle apps do. Never put `imp` in a separate file.
- All imports go at the top of the file, combined into one `use` per crate. `pub mod imp` has only `use super::*;`.
- Windows subclass `adw::ApplicationWindow`, never `gtk::ApplicationWindow`.
- Define window actions in `class_init` with `install_action`.
- Run slow core calls in `gio::spawn_blocking`, awaited from `glib::spawn_future_local`.
- A signal or action closure only calls a method, passing what it needs. Name the method for a command (a click or activation) after what it does, matching the action's name where there is one (`quit`, `add_argument`), and one for a change or a finished step `on_` and the event (`on_theme_selected`, `on_closed`). A closure that is already a single call stays. Write a `glib::spawn_future_local` block's code inside it, both the waiting and what follows, never in an async method of its own. Each handler gets its own method, even if it is short or used once, an exception to the root rule on single-use helpers.

For API use and app structure, look at Rust GNOME Circle apps such as [Fragments](https://gitlab.gnome.org/World/Fragments) and [Shortwave](https://gitlab.gnome.org/World/Shortwave), checked against the crate versions in `Cargo.toml`.

## GNOME Human Interface Guidelines

Follow the [HIG](https://developer.gnome.org/hig/) for wording and presentation. Capitalization of titles, buttons and menu items and the ellipsis character are in the root guide.

- Explanations, check box, radio button and text field labels and dialog bodies use sentence capitalization.
- An ellipsis goes on a label only when the action needs more input first, so not on Preferences or About.
- The main menu is a primary menu at the end of the header bar, in sections. Its last section is only the HIG's standard items (Preferences, Keyboard Shortcuts, Help, About); others go above. Never reorder its items unless asked.
- Developer tools are never in the main menu: prerelease versions add their own menu button to the left of it (items alphabetical).
- Window header bar buttons show a flat icon and have a tooltip, with no destructive style, Remove (`user-trash-symbolic`) included.
- A new item drafted beside its list has Cancel and Add in the content header bar, as in GNOME Contacts: the sidebar is insensitive and Esc cancels until one is used.
- An empty search or selection shows a status page, never a blank area: `compact` in a sidebar or popover.
- Report finished work with an `adw::Toast`, not a dialog. A toast is one short line, because long text is cut off: say "No Update Available", not that the app is on the latest version, and "{0} was updated to {1}" with no word such as "version" before the number.
- Offer undo or a confirmation for a destructive action.
- Settings and short static lists are boxed lists (`adw::PreferencesGroup` rows), with at most two controls in a row. Large or changing data uses a list view.
- Windows work down to 360 × 200.
- A dialog that shows an action and its details before it happens is an action dialog: a header bar with Cancel first (start) and the action (end), no window buttons, and a specific imperative verb. Messages and confirmations are `adw::AlertDialog`.
- Return never starts an action that is irreversible, destructive or inconvenient, including a download that replaces a file: set no default widget and focus Cancel, because Return activates the focused widget. Esc cancels.
- A view has at most one suggested or destructive button.
- Use `pill` only for a primary text button in open space.
- Outside header bars a button has an icon or a label, not both. Buttons side by side are the same width, and a window uses at most two widths.
- Make a button insensitive rather than showing an error after a click.
- Show a validation message only for an entered value that is wrong, such as a name already taken, in the title of its entry row as it is typed ("Name (Already Exists)"), with the `error` style class on the row and no separate label. A required row's title ends with "(Required)", and it calls `mark_required`. A missing value gets no message: the insensitive button covers it, and a message would appear before its field is reached.
- An entry row's title is its placeholder: add no other.
- Open a dialog only for a user action. The launch tours and the automatic update prompt are the exceptions.

## Icons

- Bundle only the icons the code uses: add an icon with its first use and remove it with its last. The app's own icons, symbolic included, are always bundled.
- Use a symbolic icon from the installed Adwaita theme. An AppImage borrows that theme from the host, which may lack it, so when GTK itself does not ship a suitable icon, bundle it: take it from [adwaita-icon-theme](https://gitlab.gnome.org/GNOME/adwaita-icon-theme), else the [Icon Development Kit](https://gitlab.gnome.org/Teams/Design/icon-development-kit) (CC0), put it in `resources/linux/icons/` and list it alphabetically in `resources/linux/org.nickvision.tubeconverter.gresource.xml`.

## Verification

After a major change (code, dependencies, resources or packaging), on Linux, say when either of these could not be run:

- The Flatpak builds: `flatpak-builder --user --install-deps-from=flathub --force-clean target/flatpak resources/linux/org.nickvision.tubeconverter.json`. It builds offline, so after `Cargo.lock` changes first regenerate `resources/linux/cargo-sources.json` with `flatpak-cargo-generator.py` from [flatpak-builder-tools](https://github.com/flatpak/flatpak-builder-tools).
- The AppImage builds and starts: run the `AppDir` and `AppImage` steps of `.github/workflows/linux.yml` on Ubuntu 26.04 (in a container on other distributions).

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
