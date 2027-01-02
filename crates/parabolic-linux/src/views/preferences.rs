pub mod discovery;
pub mod download;
pub mod general;
pub mod postprocessing;

use adw::glib::{self, Object};

pub mod imp {
    use crate::views::preferences::{
        discovery::PrbDiscoveryPage, download::PrbDownloadPage, general::PrbGeneralPage,
        postprocessing::PrbPostprocessingPage,
    };
    use adw::{glib, prelude::*, subclass::prelude::*};
    use parabolic_core::translation;

    #[derive(Debug, Default)]
    pub struct PrbPreferencesDialog;

    #[glib::object_subclass]
    impl ObjectSubclass for PrbPreferencesDialog {
        type ParentType = adw::PreferencesDialog;
        type Type = super::PrbPreferencesDialog;

        const NAME: &'static str = "PrbPreferencesDialog";
    }

    impl AdwDialogImpl for PrbPreferencesDialog {}

    impl ObjectImpl for PrbPreferencesDialog {
        fn constructed(&self) {
            self.parent_constructed();
            self.obj().set_title(&translation::_g("Preferences"));
            self.obj().set_search_enabled(true);
            self.obj().add(&PrbGeneralPage::new());
            self.obj().add(&PrbDiscoveryPage::new());
            self.obj().add(&PrbDownloadPage::new());
            self.obj().add(&PrbPostprocessingPage::new());
        }
    }

    impl PreferencesDialogImpl for PrbPreferencesDialog {}

    impl WidgetImpl for PrbPreferencesDialog {}
}

glib::wrapper! {
    pub struct PrbPreferencesDialog(ObjectSubclass<imp::PrbPreferencesDialog>)
        @extends adw::PreferencesDialog, adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl PrbPreferencesDialog {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Default for PrbPreferencesDialog {
    fn default() -> Self {
        Object::new()
    }
}
