# parabolic-linux guide

These rules add to the [root guide](../../AGENTS.md).

GTK 4 and libadwaita through the `gtk4` and `libadwaita` crates (imported as `gtk` and `adw`), targeting GNOME 50 (GTK 4.22, libadwaita 1.9). The interface is written in Rust only: no Blueprint or `.ui` files (`build.rs` extracts translations from `.rs` files).

- Match what the other front ends show and do, but in this platform's own style, which may differ. When it is unclear whether a difference is platform style or a mistake, or whether a change here should be made on them too, ask with the ask question tool before changing anything: dialogs here keep an icon, while Windows dialogs use a plain title.
- `src/application.rs`: `PrbApplication`, an `adw::Application` subclass with the app-wide actions and accelerators.
- `src/controls/error.rs`: `PrbErrorDialog`, an `adw::AlertDialog` subclass. Every error shown to the user goes through it.
- `src/controls/loading.rs`: `PrbLoadingDialog`, an `adw::Dialog` holding a compact `adw::StatusPage` (icon, title, description) in a toolbar view. It shows a centered `adw::Spinner` while progress is unknown and a progress bar once `set_fraction` is called; `connect_cancel` shows the close button, which cancels (no separate Cancel button). Use it for every wait, and `force_close` it.
- `src/controls/markdown.rs`: `PrbMarkdownDialog`, a compact `adw::StatusPage` (icon, title, description, Markdown, links included, as a wrapped label) in a toolbar view with one action button, for an update's release notes.
- `src/views/main.rs`: `PrbMainWindow`, an `adw::ApplicationWindow` subclass with the main menu, Keyboard Shortcuts (add each new app shortcut to it), About (release notes come from `markdown::appstream`, which keeps only the tags `adw::AboutDialog` accepts), the update flow and the tours: at launch the legal disclaimer until "I understand" is chosen, then What's New (the About dialog opened on its `whatsnew` page, falling back to its main page) until this version's `Changelog` tour is completed by closing it, then the automatic update check. A Parabolic update replaces the file at `$APPIMAGE` and closes the app. Only a check from the menu shows a spinner, "No Update Available" or an error.

## Verification

- On Linux, after a major change (code, dependencies, resources or packaging), also check that the Flatpak builds: `flatpak-builder --user --install-deps-from=flathub --force-clean target/flatpak resources/linux/org.nickvision.tubeconverter.json`. Say when it could not be run.
- Also check that the AppImage builds and starts, running the `AppDir` and `AppImage` steps of `.github/workflows/linux.yml` on Ubuntu 26.04 (in a container on other distributions). Say when it could not be run.
- The Flatpak build is offline: after `Cargo.lock` changes, `resources/linux/cargo-sources.json` must be regenerated with `flatpak-cargo-generator.py` from [flatpak-builder-tools](https://github.com/flatpak/flatpak-builder-tools) before that build.

## References

For API use and app structure, look at GNOME Circle apps written in Rust, such as [Fragments](https://gitlab.gnome.org/World/Fragments) and [Shortwave](https://gitlab.gnome.org/World/Shortwave). Check what they do against the crate versions in `Cargo.toml`.

## Widgets and subclassing

- For every control, use libadwaita's if it has one, else GTK's, and write a custom one only when neither does.
- For appearance and state, check libadwaita's [style classes](https://gnome.pages.gitlab.gnome.org/libadwaita/doc/main/style-classes.html) first, then use one instead of extra widgets, text or CSS. A prerelease window has the `devel` class, never a "Preview" subtitle, and About shows the `-devel` app icon.
- Name every subclass with the `Prb` prefix, both its Rust types and its `NAME` (`PrbLoadingDialog`). File and module names have no prefix.
- A subclass lives in one file: `glib::wrapper!` for `PrbFoo`, and an inline `pub mod imp` holding its own `PrbFoo` struct, its `ObjectSubclass` and the overridden methods, as GNOME Circle apps do. Never put `imp` in a separate file.
- All imports go at the top of the file, combined into one `use` per crate. `pub mod imp` has only `use super::*;`.
- Windows subclass `adw::ApplicationWindow`, never `gtk::ApplicationWindow`.
- Define window actions in `class_init` with `install_action`.
- Slow core calls run in `gio::spawn_blocking`, awaited from `glib::spawn_future_local`.

## GNOME Human Interface Guidelines

Follow the [HIG](https://developer.gnome.org/hig/) for wording and presentation. Capitalization of titles, buttons and menu items and the ellipsis character are in the root guide.

- Explanations, check box, radio button and text field labels and dialog bodies use sentence capitalization.
- An ellipsis goes on a label only when the action needs more input first, so not on Preferences or About.
- The main menu is a primary menu (`open-menu-symbolic`) at the end of the header bar, in sections: Check for Updates; Preferences, Keyboard Shortcuts and About Parabolic. Never reorder them unless asked.
- Developer tools are never in the main menu: prerelease versions add a `wrench-symbolic` menu button to the left of it (items alphabetical).
- Header bar buttons show an icon and have a tooltip.
- Bundle only the icons the code uses: add an icon with its first use and remove it with its last. The app's own icons, symbolic included, are always bundled.
- Use a symbolic icon from the installed Adwaita theme. An AppImage borrows that theme from the host, which may lack it, so when GTK itself does not ship a suitable icon, take it from the [adwaita-icon-theme repository](https://gitlab.gnome.org/GNOME/adwaita-icon-theme), else from the [Icon Development Kit](https://gitlab.gnome.org/Teams/Design/icon-development-kit) (CC0), put it in `resources/linux/icons/` and list it (alphabetically) in `resources/linux/org.nickvision.tubeconverter.gresource.xml`, which the `parabolic-app` build script compiles, app icons included. Browse them with Icon Library; see the HIG's [UI icons](https://developer.gnome.org/hig/guidelines/ui-icons.html).
- Report finished work with an `adw::Toast`, not a dialog. Errors use `PrbErrorDialog`.
- A toast is one short line, because long text is cut off: say "No Update Available", not that the app is on the latest version, and "{0} was updated to {1}" with no word such as "version" before the number.
- Offer undo or a confirmation for a destructive action.
- Settings and short static lists are boxed lists (`adw::PreferencesGroup` rows), with at most two controls in a row. Large or changing data uses a list view.
- Windows work down to 360 × 200.

## Upkeep

- Always keep this file current: update or remove affected guidance in the same change that affects it.
- Keep this file under 10,000 characters. The root guide's Upkeep says what belongs in a guide.
