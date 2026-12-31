use crate::views::main::PrbMainWindow;
use adw::{
    glib::{self, Object},
    gtk::gio::{self, ActionEntry, ApplicationFlags},
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::{
    app,
    config::Configure,
    window::{self, Theme},
};

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbApplication;

    #[glib::object_subclass]
    impl ObjectSubclass for PrbApplication {
        type ParentType = adw::Application;
        type Type = super::PrbApplication;

        const NAME: &'static str = "PrbApplication";
    }

    impl AdwApplicationImpl for PrbApplication {}

    impl ApplicationImpl for PrbApplication {
        fn activate(&self) {
            match self.obj().active_window() {
                Some(window) => window.present(),
                None => PrbMainWindow::new(&self.obj()).present(),
            }
        }

        fn open(&self, _files: &[gio::File], _hint: &str) {
            self.activate();
        }

        fn startup(&self) {
            self.parent_startup();
            if let Ok(options) = window::Options::load() {
                adw::StyleManager::default().set_color_scheme(match options.theme() {
                    Theme::Dark => adw::ColorScheme::ForceDark,
                    Theme::Light => adw::ColorScheme::ForceLight,
                    Theme::System => adw::ColorScheme::Default,
                });
            }
            self.obj().add_action_entries([ActionEntry::builder("quit")
                .activate(|application: &super::PrbApplication, _, _| application.quit())
                .build()]);
            self.obj()
                .set_accels_for_action("app.quit", &["<Control>q"]);
            self.obj().set_accels_for_action("win.about", &["F1"]);
            self.obj()
                .set_accels_for_action("win.keyboard-shortcuts", &["<Control>question"]);
            self.obj()
                .set_accels_for_action("win.keyring", &["<Control>k"]);
            self.obj()
                .set_accels_for_action("win.preferences", &["<Control>comma"]);
            self.obj()
                .set_accels_for_action("window.close", &["<Control>w"]);
        }
    }

    impl GtkApplicationImpl for PrbApplication {}

    impl ObjectImpl for PrbApplication {}
}

glib::wrapper! {
    pub struct PrbApplication(ObjectSubclass<imp::PrbApplication>)
        @extends adw::Application, gtk::Application, gio::Application,
        @implements gio::ActionGroup, gio::ActionMap;
}

impl PrbApplication {
    pub fn new() -> Self {
        Self::default()
    }

    fn quit(&self) {
        for window in self.windows() {
            window.close();
        }
    }
}

impl Default for PrbApplication {
    fn default() -> Self {
        Object::builder()
            .property("application-id", app::ID)
            .property("flags", ApplicationFlags::HANDLES_OPEN)
            .build()
    }
}
