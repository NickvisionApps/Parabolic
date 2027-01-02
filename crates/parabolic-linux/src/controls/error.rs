use crate::controls::loading::PrbLoadingDialog;
use adw::{
    glib::{self, Object},
    gtk::{gio, pango},
    prelude::*,
};
use parabolic_core::{debug, error::Report, translation};

pub mod imp {
    use adw::{glib, subclass::prelude::*};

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
    pub fn new(report: impl Into<Report>) -> Self {
        let report = report.into();
        let this: Self = Object::builder()
            .property("heading", translation::_g("Error"))
            .property(
                "body",
                translation::_f("{0} (Code: {1})", &[&report.description(), &report.code()]),
            )
            .build();
        let details = gtk::Label::builder()
            .label(report.details())
            .selectable(true)
            .wrap(true)
            .wrap_mode(pango::WrapMode::WordChar)
            .xalign(0.0)
            .build();
        this.set_extra_child(Some(
            &gtk::Expander::builder()
                .label(translation::_g("View Details"))
                .child(&details)
                .build(),
        ));
        this.add_response("close", &translation::_g("OK"));
        this.set_default_response(Some("close"));
        if report.is_reportable() {
            this.add_response("report", &translation::_g("Report a Bug"));
            this.connect_response(Some("report"), move |_, _| {
                let Some(window) = gio::Application::default()
                    .and_downcast::<gtk::Application>()
                    .and_then(|application| application.active_window())
                else {
                    return;
                };
                let loading_dialog = PrbLoadingDialog::new(
                    "utilities-terminal-symbolic",
                    &translation::_g("Loading Debugging Information"),
                    &translation::_g("Scanning your environment\u{2026}"),
                );
                let report = report.clone();
                glib::spawn_future_local(async move {
                    loading_dialog.present(Some(&window));
                    let information = gio::spawn_blocking(debug::report)
                        .await
                        .expect("the debugging report panicked");
                    loading_dialog.force_close();
                    let issue = report.issue(&information);
                    if let Some(text) = issue.clipboard() {
                        window.clipboard().set_text(text);
                    }
                    gtk::UriLauncher::new(issue.url()).launch(
                        Some(&window),
                        gio::Cancellable::NONE,
                        |_| {},
                    );
                });
            });
        }
        this
    }
}
