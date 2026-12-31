use adw::{
    glib::{self, Object},
    gtk::gio,
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::translation;

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbLoadingDialog {
        header_bar: adw::HeaderBar,
        progress_bar: gtk::ProgressBar,
        spinner: adw::Spinner,
        status_page: adw::StatusPage,
    }

    impl PrbLoadingDialog {
        pub fn header_bar(&self) -> &adw::HeaderBar {
            &self.header_bar
        }

        pub fn progress_bar(&self) -> &gtk::ProgressBar {
            &self.progress_bar
        }

        pub fn spinner(&self) -> &adw::Spinner {
            &self.spinner
        }

        pub fn status_page(&self) -> &adw::StatusPage {
            &self.status_page
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PrbLoadingDialog {
        type ParentType = adw::Dialog;
        type Type = super::PrbLoadingDialog;

        const NAME: &'static str = "PrbLoadingDialog";
    }

    impl AdwDialogImpl for PrbLoadingDialog {}

    impl ObjectImpl for PrbLoadingDialog {
        fn constructed(&self) {
            self.parent_constructed();
            self.progress_bar.set_margin_end(24);
            self.progress_bar.set_margin_start(24);
            self.progress_bar.set_visible(false);
            self.spinner.set_halign(gtk::Align::Center);
            self.spinner.set_size_request(32, 32);
            let content = gtk::Box::new(gtk::Orientation::Vertical, 0);
            content.append(&self.spinner);
            content.append(&self.progress_bar);
            self.status_page.set_child(Some(&content));
            self.status_page.add_css_class("compact");
            self.header_bar.set_show_end_title_buttons(false);
            self.header_bar.set_show_start_title_buttons(false);
            self.header_bar.set_show_title(false);
            let toolbar_view = adw::ToolbarView::new();
            toolbar_view.add_top_bar(&self.header_bar);
            toolbar_view.set_content(Some(&self.status_page));
            self.obj().set_child(Some(&toolbar_view));
        }
    }

    impl WidgetImpl for PrbLoadingDialog {}
}

glib::wrapper! {
    pub struct PrbLoadingDialog(ObjectSubclass<imp::PrbLoadingDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl PrbLoadingDialog {
    pub fn new(icon_name: &str, title: &str, description: &str) -> Self {
        let this: Self = Object::builder()
            .property("title", title)
            .property("can-close", false)
            .property("content-width", 470)
            .build();
        this.imp().status_page().set_icon_name(Some(icon_name));
        this.imp().status_page().set_title(title);
        this.imp().status_page().set_description(Some(description));
        this
    }

    fn cancel(&self, callback: &impl Fn()) {
        callback();
        self.force_close();
    }

    pub fn connect_cancel(&self, callback: impl Fn() + 'static) {
        self.connect_close_attempt(move |dialog| dialog.cancel(&callback));
        let cancel_button = gtk::Button::with_label(&translation::_g("Cancel"));
        cancel_button.connect_clicked(glib::clone!(
            #[weak(rename_to = this)]
            self,
            move |_| {
                this.close();
            }
        ));
        self.imp().header_bar().pack_start(&cancel_button);
    }

    pub async fn run_blocking<T: Send + 'static>(
        &self,
        parent: &impl IsA<gtk::Widget>,
        work: impl FnOnce() -> T + Send + 'static,
    ) -> T {
        self.present(Some(parent));
        let result = gio::spawn_blocking(work).await;
        self.force_close();
        result.expect("the background work panicked")
    }

    pub fn set_fraction(&self, value: f64) {
        self.imp().spinner().set_visible(false);
        self.imp().progress_bar().set_visible(true);
        self.imp().progress_bar().set_fraction(value);
    }
}
