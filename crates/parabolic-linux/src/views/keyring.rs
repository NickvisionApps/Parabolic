pub mod credential;

use crate::{
    controls::error::PrbErrorDialog,
    helpers::traits::{PrbButtonExt, PrbImageExt},
    views::keyring::credential::PrbCredentialPage,
};
use adw::{
    glib::{self, Object, clone},
    prelude::*,
    subclass::prelude::*,
};
use parabolic_core::{
    keyring::{self, Credential},
    translation,
};
use std::cell::{Cell, RefCell};

pub mod imp {
    use super::*;

    #[derive(Debug, Default)]
    pub struct PrbKeyringDialog {
        credential_page: PrbCredentialPage,
        credentials: RefCell<Vec<Credential>>,
        list_stack: gtk::Stack,
        names: gtk::StringList,
        reloading: Cell<bool>,
        search_entry: gtk::SearchEntry,
        selection: gtk::SingleSelection,
        sidebar_view: adw::ToolbarView,
        split_view: adw::NavigationSplitView,
        stack: gtk::Stack,
    }

    impl PrbKeyringDialog {
        pub fn credential_page(&self) -> &PrbCredentialPage {
            &self.credential_page
        }

        pub fn credentials(&self) -> &RefCell<Vec<Credential>> {
            &self.credentials
        }

        pub fn list_stack(&self) -> &gtk::Stack {
            &self.list_stack
        }

        pub fn names(&self) -> &gtk::StringList {
            &self.names
        }

        pub fn is_reloading(&self) -> bool {
            self.reloading.get()
        }

        pub fn set_reloading(&self, value: bool) {
            self.reloading.set(value);
        }

        pub fn search_entry(&self) -> &gtk::SearchEntry {
            &self.search_entry
        }

        pub fn selection(&self) -> &gtk::SingleSelection {
            &self.selection
        }

        pub fn sidebar_view(&self) -> &adw::ToolbarView {
            &self.sidebar_view
        }

        pub fn split_view(&self) -> &adw::NavigationSplitView {
            &self.split_view
        }

        pub fn stack(&self) -> &gtk::Stack {
            &self.stack
        }
    }

    #[glib::object_subclass]
    impl ObjectSubclass for PrbKeyringDialog {
        type ParentType = adw::Dialog;
        type Type = super::PrbKeyringDialog;

        const NAME: &'static str = "PrbKeyringDialog";
    }

    impl AdwDialogImpl for PrbKeyringDialog {}

    impl ObjectImpl for PrbKeyringDialog {
        fn constructed(&self) {
            self.parent_constructed();
            let this = self.obj().clone();
            let add_button = gtk::Button::with_flat_icon(
                "list-add-symbolic",
                &translation::_g("Add Credential"),
            );
            add_button.connect_clicked(clone!(
                #[weak]
                this,
                move |_| this.add_credential()
            ));
            let search_button = gtk::ToggleButton::builder()
                .icon_name("system-search-symbolic")
                .tooltip_text(translation::_g("Search"))
                .build();
            let search_bar = gtk::SearchBar::new();
            self.search_entry
                .set_placeholder_text(Some(&translation::_g("Search credentials…")));
            self.search_entry.set_hexpand(true);
            self.search_entry.connect_search_changed(clone!(
                #[weak]
                this,
                move |_| this.on_search_changed()
            ));
            search_bar.set_child(Some(&self.search_entry));
            search_bar.connect_entry(&self.search_entry);
            search_button
                .bind_property("active", &search_bar, "search-mode-enabled")
                .bidirectional()
                .build();
            let sidebar_header_bar = adw::HeaderBar::new();
            sidebar_header_bar.pack_start(&add_button);
            sidebar_header_bar.pack_end(&search_button);
            let factory = gtk::SignalListItemFactory::new();
            factory.connect_setup(clone!(
                #[weak]
                this,
                move |_, item| this.on_row_setup(item)
            ));
            factory.connect_bind(clone!(
                #[weak]
                this,
                move |_, item| this.on_row_bound(item)
            ));
            self.selection.set_autoselect(false);
            self.selection.set_can_unselect(true);
            self.selection.set_model(Some(&self.names));
            self.selection.connect_selected_item_notify(clone!(
                #[weak]
                this,
                move |_| this.on_credential_selected()
            ));
            let list_view = gtk::ListView::new(Some(self.selection.clone()), Some(factory));
            list_view.add_css_class("navigation-sidebar");
            list_view.connect_activate(clone!(
                #[weak]
                this,
                move |_, _| this.show_details()
            ));
            self.split_view
                .bind_property("collapsed", &list_view, "single-click-activate")
                .sync_create()
                .build();
            self.list_stack.add_named(
                &gtk::ScrolledWindow::builder()
                    .child(&list_view)
                    .hscrollbar_policy(gtk::PolicyType::Never)
                    .build(),
                Some("list"),
            );
            let no_results_page = adw::StatusPage::builder()
                .icon_name("edit-find-symbolic")
                .title(translation::_g("No Results Found"))
                .build();
            no_results_page.add_css_class("compact");
            self.list_stack
                .add_named(&no_results_page, Some("no-results"));
            self.sidebar_view.add_top_bar(&sidebar_header_bar);
            self.sidebar_view.add_top_bar(&search_bar);
            self.sidebar_view.set_content(Some(&self.list_stack));
            search_bar.set_key_capture_widget(Some(&self.sidebar_view));
            self.split_view.set_sidebar(Some(&adw::NavigationPage::new(
                &self.sidebar_view,
                &translation::_g("Keyring"),
            )));
            self.credential_page.connect_added(clone!(
                #[weak]
                this,
                move || this.on_credential_added()
            ));
            self.credential_page.connect_changed(clone!(
                #[weak]
                this,
                move || this.on_credential_changed()
            ));
            self.credential_page.connect_closed(clone!(
                #[weak]
                this,
                move || this.on_credential_closed()
            ));
            self.split_view.set_content(Some(&self.credential_page));
            self.split_view.set_max_sidebar_width(280.0);
            let empty_button = gtk::Button::with_label(&translation::_g("Add Credential"));
            empty_button.set_halign(gtk::Align::Center);
            empty_button.add_css_class("pill");
            empty_button.add_css_class("suggested-action");
            empty_button.connect_clicked(clone!(
                #[weak]
                this,
                move |_| this.add_credential()
            ));
            let empty_view = adw::ToolbarView::new();
            empty_view.add_top_bar(&adw::HeaderBar::new());
            empty_view.set_content(Some(
                &adw::StatusPage::builder()
                    .icon_name("dialog-password-symbolic")
                    .title(translation::_g("No Credentials"))
                    .child(&empty_button)
                    .build(),
            ));
            self.stack.add_named(&empty_view, Some("empty"));
            self.stack.add_named(&self.split_view, Some("credentials"));
            this.set_child(Some(&self.stack));
            this.set_title(&translation::_g("Keyring"));
            this.set_content_width(760);
            this.set_content_height(640);
            this.set_size_request(360, 200);
            let breakpoint = adw::Breakpoint::new(adw::BreakpointCondition::new_length(
                adw::BreakpointConditionLengthType::MaxWidth,
                560.0,
                adw::LengthUnit::Sp,
            ));
            breakpoint.add_setter(&self.split_view, "collapsed", Some(&true.to_value()));
            this.add_breakpoint(breakpoint);
        }
    }

    impl WidgetImpl for PrbKeyringDialog {}
}

glib::wrapper! {
    pub struct PrbKeyringDialog(ObjectSubclass<imp::PrbKeyringDialog>)
        @extends adw::Dialog, gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget, gtk::ShortcutManager;
}

impl PrbKeyringDialog {
    pub fn new(credentials: Vec<Credential>) -> Self {
        let this = Self::default();
        let first = credentials
            .first()
            .map(|credential| credential.name().to_owned());
        this.imp().credentials().replace(credentials);
        this.show_loaded(first.as_deref());
        this
    }

    fn add_credential(&self) {
        self.imp()
            .selection()
            .set_selected(gtk::INVALID_LIST_POSITION);
        self.imp().stack().set_visible_child_name("credentials");
        self.imp().split_view().set_show_content(true);
        self.imp().sidebar_view().set_sensitive(false);
        self.imp().credential_page().show_draft(
            self.imp()
                .credentials()
                .borrow()
                .iter()
                .map(|credential| credential.name().to_owned())
                .collect(),
        );
    }

    fn on_credential_added(&self) {
        self.imp().sidebar_view().set_sensitive(true);
        self.imp().search_entry().set_text("");
        self.reload(self.imp().credential_page().name().as_deref());
    }

    fn on_credential_changed(&self) {
        self.reload(self.imp().credential_page().name().as_deref());
    }

    fn on_credential_closed(&self) {
        self.imp().sidebar_view().set_sensitive(true);
        self.imp().split_view().set_show_content(false);
        self.reload(None);
    }

    fn on_credential_selected(&self) {
        if self.imp().is_reloading() {
            return;
        }
        if let Some(name) = self.selected_name() {
            self.show_credential(&name);
        }
    }

    fn on_row_bound(&self, item: &Object) {
        if let Some(item) = item.downcast_ref::<gtk::ListItem>()
            && let Some(name) = item.item().and_downcast::<gtk::StringObject>()
            && let Some(row) = item.child()
            && let Some(image) = row.first_child().and_downcast::<gtk::Image>()
            && let Some(labels) = row.last_child()
            && let Some(name_label) = labels.first_child().and_downcast::<gtk::Label>()
            && let Some(username_label) = labels.last_child().and_downcast::<gtk::Label>()
            && let Some(credential) = self
                .imp()
                .credentials()
                .borrow()
                .iter()
                .find(|credential| credential.name() == name.string())
        {
            image.set_icon_name_or(credential.icon(), "dialog-password-symbolic");
            name_label.set_label(credential.name());
            username_label.set_label(credential.username());
            username_label.set_visible(!credential.username().is_empty());
        }
    }

    fn on_row_setup(&self, item: &Object) {
        if let Some(item) = item.downcast_ref::<gtk::ListItem>() {
            let image = gtk::Image::new();
            let name_label = gtk::Label::builder()
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .xalign(0.0)
                .build();
            let username_label = gtk::Label::builder()
                .ellipsize(gtk::pango::EllipsizeMode::End)
                .xalign(0.0)
                .build();
            username_label.add_css_class("caption");
            username_label.add_css_class("dimmed");
            let labels = gtk::Box::new(gtk::Orientation::Vertical, 2);
            labels.set_valign(gtk::Align::Center);
            labels.append(&name_label);
            labels.append(&username_label);
            let row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
            row.set_margin_bottom(6);
            row.set_margin_top(6);
            row.append(&image);
            row.append(&labels);
            item.set_child(Some(&row));
        }
    }

    fn on_search_changed(&self) {
        self.show_credentials(
            self.imp()
                .credential_page()
                .name()
                .or_else(|| self.selected_name())
                .as_deref(),
        );
    }

    fn reload(&self, selected_name: Option<&str>) {
        match keyring::all() {
            Ok(credentials) => {
                self.imp().credentials().replace(credentials);
            }
            Err(error) => {
                PrbErrorDialog::new(&error).present(Some(self));
            }
        }
        self.show_loaded(selected_name);
    }

    fn selected_name(&self) -> Option<String> {
        self.imp()
            .selection()
            .selected_item()
            .and_downcast::<gtk::StringObject>()
            .map(|item| item.string().to_string())
    }

    fn show_credential(&self, name: &str) {
        let credentials = self.imp().credentials().borrow();
        self.imp().credential_page().show_credential(
            credentials
                .iter()
                .find(|credential| credential.name() == name),
            credentials
                .iter()
                .filter(|credential| credential.name() != name)
                .map(|credential| credential.name().to_owned())
                .collect(),
        );
    }

    fn show_credentials(&self, selected_name: Option<&str>) {
        let mut names = Vec::new();
        for credential in self.imp().credentials().borrow().iter() {
            if credential.contains(&self.imp().search_entry().text()) {
                names.push(credential.name().to_owned());
            }
        }
        self.imp().set_reloading(true);
        self.imp().names().splice(
            0,
            self.imp().names().n_items(),
            &names.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        self.imp().selection().set_selected(
            names
                .iter()
                .position(|name| Some(name.as_str()) == selected_name)
                .map_or(gtk::INVALID_LIST_POSITION, |position| position as u32),
        );
        self.imp().set_reloading(false);
        self.imp().list_stack().set_visible_child_name(
            if names.is_empty() && !self.imp().search_entry().text().is_empty() {
                "no-results"
            } else {
                "list"
            },
        );
    }

    fn show_details(&self) {
        self.imp().split_view().set_show_content(true);
    }

    fn show_loaded(&self, selected_name: Option<&str>) {
        let name = selected_name
            .filter(|name| {
                self.imp()
                    .credentials()
                    .borrow()
                    .iter()
                    .any(|credential| credential.name() == *name)
            })
            .map(str::to_owned);
        self.imp().stack().set_visible_child_name(
            if self.imp().credentials().borrow().is_empty() {
                "empty"
            } else {
                "credentials"
            },
        );
        self.show_credentials(name.as_deref());
        match name {
            Some(name) => self.show_credential(&name),
            None => self
                .imp()
                .credential_page()
                .show_credential(None, Vec::new()),
        }
    }
}

impl Default for PrbKeyringDialog {
    fn default() -> Self {
        Object::new()
    }
}
