use crate::{
    application::PrbApplication,
    controls::{
        error::PrbErrorDialog,
        loading::PrbLoadingDialog,
        markdown::{self, PrbMarkdownDialog},
    },
    views::{keyring::PrbKeyringDialog, preferences::PrbPreferencesDialog},
};
use adw::{
    glib::{self, Object, clone},
    gtk::gio,
    prelude::*,
    subclass::prelude::*,
};
use num_traits::ToPrimitive;
use parabolic_core::{
    app,
    config::Configure,
    debug, keyring,
    process::CancellationToken,
    tours::{self, Tour},
    translation, update,
};
use std::{env, fs, io, os::unix::fs::PermissionsExt, path::PathBuf};

pub mod imp {
    use crate::controls::error::PrbErrorDialog;
    use adw::{glib, gtk::gio, prelude::*, subclass::prelude::*};
    use parabolic_core::{
        app,
        config::Configure,
        deno, translation,
        window::{self, WindowGeometry},
        ytdlp,
    };
    use std::cell::Cell;

    #[derive(Debug, Default)]
    pub struct PrbMainWindow {
        checking_for_updates: Cell<bool>,
        spinner: adw::Spinner,
        toast_overlay: adw::ToastOverlay,
        update_requested: Cell<bool>,
    }

    impl PrbMainWindow {
        pub const fn is_checking_for_updates(&self) -> bool {
            self.checking_for_updates.get()
        }

        pub fn set_checking_for_updates(&self, value: bool) {
            self.checking_for_updates.set(value);
        }

        pub const fn spinner(&self) -> &adw::Spinner {
            &self.spinner
        }

        pub const fn toast_overlay(&self) -> &adw::ToastOverlay {
            &self.toast_overlay
        }

        pub const fn is_update_requested(&self) -> bool {
            self.update_requested.get()
        }

        pub fn set_update_requested(&self, value: bool) {
            self.update_requested.set(value);
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PrbMainWindow {
        type ParentType = adw::ApplicationWindow;
        type Type = super::PrbMainWindow;

        const NAME: &'static str = "PrbMainWindow";

        fn class_init(klass: &mut Self::Class) {
            klass.install_action("win.about", None, |window, _, _| window.show_about());
            klass.install_action("win.check-for-updates", None, |window, _, _| {
                window.check_for_updates(true);
            });
            klass.install_action("win.keyboard-shortcuts", None, |window, _, _| {
                window.show_keyboard_shortcuts();
            });
            klass.install_action("win.keyring", None, |window, _, _| window.show_keyring());
            klass.install_action("win.mark-deno-outdated", None, |_, _, _| {
                deno::mark_outdated();
            });
            klass.install_action("win.mark-ytdlp-outdated", None, |_, _, _| {
                ytdlp::mark_outdated();
            });
            klass.install_action("win.preferences", None, |window, _, _| {
                window.show_preferences();
            });
            klass.install_action("win.reset-tours", None, |window, _, _| window.reset_tours());
        }
    }

    impl AdwApplicationWindowImpl for PrbMainWindow {}

    impl ApplicationWindowImpl for PrbMainWindow {}

    impl ObjectImpl for PrbMainWindow {
        fn constructed(&self) {
            self.parent_constructed();
            let menu = gio::Menu::new();
            let update_section = gio::Menu::new();
            update_section.append(
                Some(&translation::_g("Check for Updates")),
                Some("win.check-for-updates"),
            );
            menu.append_section(None, &update_section);
            let tools_section = gio::Menu::new();
            tools_section.append(Some(&translation::_g("Keyring")), Some("win.keyring"));
            menu.append_section(None, &tools_section);
            let application_section = gio::Menu::new();
            application_section.append(
                Some(&translation::_g("Preferences")),
                Some("win.preferences"),
            );
            application_section.append(
                Some(&translation::_g("Keyboard Shortcuts")),
                Some("win.keyboard-shortcuts"),
            );
            application_section.append(
                Some(&translation::_p("AppName", "About Parabolic")),
                Some("win.about"),
            );
            menu.append_section(None, &application_section);
            let header_bar = adw::HeaderBar::new();
            header_bar.set_title_widget(Some(&adw::WindowTitle::new(
                &translation::_p("AppName", "Parabolic"),
                "",
            )));
            header_bar.pack_end(
                &gtk::MenuButton::builder()
                    .icon_name("open-menu-symbolic")
                    .menu_model(&menu)
                    .primary(true)
                    .tooltip_text(translation::_g("Main Menu"))
                    .build(),
            );
            if !app::VERSION.pre.is_empty() {
                self.obj().add_css_class("devel");
                let developer_menu = gio::Menu::new();
                developer_menu.append(
                    Some(&translation::_g("Mark Deno as Outdated")),
                    Some("win.mark-deno-outdated"),
                );
                developer_menu.append(
                    Some(&translation::_g("Mark yt-dlp as Outdated")),
                    Some("win.mark-ytdlp-outdated"),
                );
                developer_menu.append(
                    Some(&translation::_g("Reset Tours")),
                    Some("win.reset-tours"),
                );
                header_bar.pack_end(
                    &gtk::MenuButton::builder()
                        .icon_name("wrench-symbolic")
                        .menu_model(&developer_menu)
                        .tooltip_text(translation::_g("Developer Menu"))
                        .build(),
                );
            }
            self.spinner.set_visible(false);
            header_bar.pack_end(&self.spinner);
            let toolbar_view = adw::ToolbarView::new();
            toolbar_view.add_top_bar(&header_bar);
            toolbar_view.set_content(Some(&self.toast_overlay));
            self.obj().set_content(Some(&toolbar_view));
            self.obj()
                .set_title(Some(&translation::_p("AppName", "Parabolic")));
            self.obj().set_size_request(360, 200);
            match window::Options::load() {
                Ok(options) => {
                    self.obj()
                        .set_default_size(options.geometry().width(), options.geometry().height());
                    self.obj().set_maximized(options.geometry().is_maximized());
                }
                Err(error) => PrbErrorDialog::new(&error).present(Some(&*self.obj())),
            }
        }
    }

    impl WidgetImpl for PrbMainWindow {}

    impl WindowImpl for PrbMainWindow {
        fn close_request(&self) -> glib::Propagation {
            window::Options::configure(|options| {
                options.set_geometry(WindowGeometry::new(
                    self.obj().default_width(),
                    self.obj().default_height(),
                    self.obj().is_maximized(),
                ));
            })
            .ok();
            self.parent_close_request()
        }
    }
}

glib::wrapper! {
    pub struct PrbMainWindow(ObjectSubclass<imp::PrbMainWindow>)
        @extends adw::ApplicationWindow, gtk::ApplicationWindow, gtk::Window, gtk::Widget,
        @implements gio::ActionGroup, gio::ActionMap, gtk::Accessible, gtk::Buildable,
            gtk::ConstraintTarget, gtk::Native, gtk::Root, gtk::ShortcutManager;
}

impl PrbMainWindow {
    pub fn new(application: &PrbApplication) -> Self {
        let this: Self = Object::builder()
            .property("application", application)
            .build();
        glib::spawn_future_local(clone!(
            #[weak]
            this,
            async move {
                match Tour::LegalDisclaimer.is_completed() {
                    Ok(true) => {}
                    Ok(false) => {
                        let dialog = adw::AlertDialog::new(
                            Some(&translation::_g("Legal Copyright Disclaimer")),
                            Some(&format!(
                                "{}\n\n{}",
                                translation::_p(
                                    "AppName",
                                    "Videos on YouTube and other sites may be subject to DMCA protection. The authors of Parabolic do not endorse, and are not responsible for, the use of this application in means that will violate these laws.",
                                ),
                                translation::_f(
                                    "Clicking \u{201C}{0}\u{201D} is your acceptance to this disclaimer.",
                                    &[&translation::_g("I understand")],
                                ),
                            )),
                        );
                        dialog.add_response("understand", &translation::_g("I understand"));
                        dialog.set_default_response(Some("understand"));
                        dialog.set_response_appearance(
                            "understand",
                            adw::ResponseAppearance::Suggested,
                        );
                        if dialog.choose_future(Some(&this)).await == "understand"
                            && let Err(error) = Tour::LegalDisclaimer.complete()
                        {
                            PrbErrorDialog::new(&error).present(Some(&this));
                        }
                    }
                    Err(error) => PrbErrorDialog::new(&error).present(Some(&this)),
                }
                match Tour::Changelog.is_completed_for_version() {
                    Ok(true) => {}
                    Ok(false) => {
                        PrbMarkdownDialog::new(
                            &if app::VERSION.pre.is_empty() {
                                app::ID.to_owned()
                            } else {
                                format!("{}-devel", app::ID)
                            },
                            &translation::_g("What's New?"),
                            &translation::_f("Version {0}", &[&*app::VERSION]),
                            app::CHANGELOG,
                            &translation::_g("Done"),
                            false,
                        )
                        .choose(&this)
                        .await
                        .ok();
                        if let Err(error) = Tour::Changelog.complete() {
                            PrbErrorDialog::new(&error).present(Some(&this));
                        }
                    }
                    Err(error) => PrbErrorDialog::new(&error).present(Some(&this)),
                }
                match update::Options::load() {
                    Ok(options) => {
                        if options.automatically_check_for_updates() {
                            this.check_for_updates(false);
                        }
                    }
                    Err(error) => PrbErrorDialog::new(&error).present(Some(&this)),
                }
            }
        ));
        this
    }

    fn check_for_updates(&self, requested: bool) {
        if requested {
            self.imp().set_update_requested(true);
            self.imp().spinner().set_visible(true);
        }
        if self.imp().is_checking_for_updates() {
            return;
        }
        self.imp().set_checking_for_updates(true);
        glib::spawn_future_local(clone!(
            #[weak(rename_to = this)]
            self,
            async move {
                let result = gio::spawn_blocking(app::check_for_updates)
                    .await
                    .expect("the update check panicked");
                let requested = this.imp().is_update_requested();
                this.imp().set_checking_for_updates(false);
                this.imp().set_update_requested(false);
                this.imp().spinner().set_visible(false);
                match result {
                    Ok(Some(release)) => {
                        let mut message = if release.component() == update::Component::App {
                            translation::_f("Version {0}", &[release.version()])
                        } else {
                            translation::_f(
                                "A dependency has an update available to version {0}.",
                                &[release.version()],
                            )
                        };
                        if release.is_prerelease() {
                            message = translation::_f("Preview | {0}", &[&message]);
                        }
                        if release.component() == update::Component::App {
                            message += "\n\n";
                            message += &translation::_p(
                                "AppName",
                                "Save your work before downloading. When the download finishes, Parabolic will replace itself and close.",
                            );
                        }
                        let dialog = PrbMarkdownDialog::new(
                            "software-update-available-symbolic",
                            &release.component().to_string(),
                            &message,
                            release.changelog(),
                            &translation::_g("Download"),
                            true,
                        );
                        dialog.set_link(&translation::_g("View on GitHub"), release.release_url());
                        if dialog.choose(&this).await.unwrap_or_default() {
                            let dialog = PrbLoadingDialog::new(
                                "folder-download-symbolic",
                                &if release.component() == update::Component::App {
                                    translation::_p("AppName", "Updating Parabolic")
                                } else {
                                    translation::_f(
                                        "Updating {0}",
                                        &[&release.component().to_string()],
                                    )
                                },
                                &translation::_g("Downloading the new version\u{2026}"),
                            );
                            let token = CancellationToken::new();
                            dialog.connect_cancel(clone!(
                                #[strong]
                                token,
                                move || token.cancel()
                            ));
                            let progress = glib::SendWeakRef::from(dialog.downgrade());
                            dialog.present(Some(&this));
                            let result = gio::spawn_blocking(clone!(
                                #[strong]
                                release,
                                #[strong]
                                token,
                                move || {
                                    app::download_update(
                                        &release,
                                        &move |value| {
                                            let progress = progress.clone();
                                            glib::idle_add_once(move || {
                                                if let Some(dialog) = progress.upgrade() {
                                                    dialog.set_fraction(
                                                        value.to_f64().unwrap_or_default() / 100.0,
                                                    );
                                                }
                                            });
                                        },
                                        &token,
                                    )
                                }
                            ))
                            .await
                            .expect("the update download panicked");
                            dialog.force_close();
                            if !token.is_cancelled() {
                                match result {
                                    Ok(path) => {
                                        if release.component() == update::Component::App {
                                            match gio::spawn_blocking(move || {
                                                let target = PathBuf::from(
                                                    env::var_os("APPIMAGE")
                                                        .ok_or(io::ErrorKind::NotFound)?,
                                                );
                                                let staged = target.with_added_extension("part");
                                                fs::copy(path, &staged)?;
                                                fs::set_permissions(
                                                    &staged,
                                                    fs::Permissions::from_mode(0o755),
                                                )?;
                                                fs::rename(staged, target)
                                            })
                                            .await
                                            .expect("installing the update panicked")
                                            {
                                                Ok(()) => this.close(),
                                                Err(error) => {
                                                    PrbErrorDialog::new(&error)
                                                        .present(Some(&this));
                                                }
                                            }
                                        } else {
                                            this.imp().toast_overlay().add_toast(
                                                adw::Toast::builder()
                                                    .title(&translation::_f(
                                                        "{0} was updated to {1}",
                                                        &[
                                                            &release.component().to_string(),
                                                            release.version(),
                                                        ],
                                                    ))
                                                    .use_markup(false)
                                                    .build(),
                                            );
                                        }
                                    }
                                    Err(error) => PrbErrorDialog::new(&error).present(Some(&this)),
                                }
                            }
                        }
                    }
                    Ok(None) => {
                        if requested {
                            this.imp().toast_overlay().add_toast(
                                adw::Toast::builder()
                                    .title(&translation::_g("No Update Available"))
                                    .use_markup(false)
                                    .build(),
                            );
                        }
                    }
                    Err(error) => {
                        if requested {
                            PrbErrorDialog::new(&error).present(Some(&this));
                        }
                    }
                }
            }
        ));
    }

    fn reset_tours(&self) {
        if let Err(error) = tours::clear_all() {
            PrbErrorDialog::new(&error).present(Some(self));
        }
    }

    fn show_about(&self) {
        let dialog = adw::AboutDialog::builder()
            .application_icon(if app::VERSION.pre.is_empty() {
                app::ID.to_owned()
            } else {
                format!("{}-devel", app::ID)
            })
            .application_name(translation::_p("AppName", "Parabolic"))
            .comments(app::description())
            .copyright(app::COPYRIGHT)
            .debug_info_filename("parabolic-debugging-information.md")
            .developer_name("Nickvision")
            .issue_url(app::ISSUES_URL)
            .license_type(gtk::License::MitX11)
            .release_notes(markdown::appstream(app::CHANGELOG))
            .release_notes_version(app::VERSION.to_string())
            .translator_credits(translation::_g("translator-credits"))
            .version(app::VERSION.to_string())
            .build();
        dialog.add_link(&translation::_g("GitHub Repository"), app::REPO_URL);
        dialog.add_link(&translation::_g("Discussions"), app::DISCUSSIONS_URL);
        let loading_dialog = PrbLoadingDialog::new(
            "utilities-terminal-symbolic",
            &translation::_g("Loading Debugging Information"),
            &translation::_g("Scanning your environment\u{2026}"),
        );
        glib::spawn_future_local(clone!(
            #[weak(rename_to = this)]
            self,
            async move {
                loading_dialog.present(Some(&this));
                let report = gio::spawn_blocking(debug::report)
                    .await
                    .expect("the debugging report panicked");
                loading_dialog.force_close();
                dialog.set_debug_info(&report);
                dialog.present(Some(&this));
            }
        ));
    }

    fn show_keyboard_shortcuts(&self) {
        let section = adw::ShortcutsSection::new(Some(&translation::_p("Shortcut", "Application")));
        section.add(adw::ShortcutsItem::from_action(
            &translation::_g("Keyring"),
            "win.keyring",
        ));
        section.add(adw::ShortcutsItem::from_action(
            &translation::_g("Preferences"),
            "win.preferences",
        ));
        section.add(adw::ShortcutsItem::from_action(
            &translation::_g("Keyboard Shortcuts"),
            "win.keyboard-shortcuts",
        ));
        section.add(adw::ShortcutsItem::from_action(
            &translation::_p("AppName", "About Parabolic"),
            "win.about",
        ));
        section.add(adw::ShortcutsItem::from_action(
            &translation::_g("Close Window"),
            "window.close",
        ));
        section.add(adw::ShortcutsItem::from_action(
            &translation::_g("Quit"),
            "app.quit",
        ));
        let dialog = adw::ShortcutsDialog::new();
        dialog.add(section);
        dialog.present(Some(self));
    }

    fn show_keyring(&self) {
        let loading_dialog = PrbLoadingDialog::new(
            "dialog-password-symbolic",
            &translation::_g("Loading Keyring"),
            &translation::_g("Reading your saved passwords\u{2026}"),
        );
        glib::spawn_future_local(clone!(
            #[weak(rename_to = this)]
            self,
            async move {
                loading_dialog.present(Some(&this));
                let credentials = gio::spawn_blocking(keyring::all)
                    .await
                    .expect("the keyring load panicked");
                loading_dialog.force_close();
                match credentials {
                    Ok(credentials) => PrbKeyringDialog::new(credentials).present(Some(&this)),
                    Err(error) => PrbErrorDialog::new(&error).present(Some(&this)),
                }
            }
        ));
    }

    fn show_preferences(&self) {
        PrbPreferencesDialog::new().present(Some(self));
    }
}
