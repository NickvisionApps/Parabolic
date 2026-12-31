use adw::{
    glib::{self, Object},
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::translation;
use std::fmt::Display;

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbErrorDialog;

    #[glib::object_subclass]
    impl ObjectSubclass for PrbErrorDialog {
        type ParentType = adw::AlertDialog;
        type Type = super::PrbErrorDialog;

        const NAME: &'static str = "PrbErrorDialog";
    }

    impl AdwAlertDialogImpl for PrbErrorDialog {}

    impl AdwDialogImpl for PrbErrorDialog {}

    impl ObjectImpl for PrbErrorDialog {}

    impl WidgetImpl for PrbErrorDialog {}
}

glib::wrapper! {
    pub struct PrbErrorDialog(ObjectSubclass<imp::PrbErrorDialog>)
        @extends adw::AlertDialog, adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl PrbErrorDialog {
    pub fn new(error: &impl Display) -> Self {
        let this: Self = Object::builder()
            .property("heading", translation::_g("Error"))
            .property("body", error.to_string())
            .build();
        this.add_response("close", &translation::_g("OK"));
        this
    }
}
